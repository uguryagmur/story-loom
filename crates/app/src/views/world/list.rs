//! The list on the left: search, labels, and a card for every sheet.

use super::{Act, Item, NEW, Tab, picture::Pictures, scene_count, threads};
use crate::{
    cx::{Command, Cx},
    i18n::{count, tr},
    icons,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use loom_core::{Book, LabelId, Sheet, SheetKind, find::Words, lang};
use std::collections::{BTreeSet, HashMap};

const ROW: f32 = 60.0;

/// What the list was made from. It is made again when something of this changes.
struct Made {
    revision: u64,
    tab: Tab,
    query: String,
    labels: BTreeSet<LabelId>,
}

#[derive(Default)]
pub struct List {
    query: String,
    /// Only sheets with one of these.
    labels: BTreeSet<LabelId>,
    /// Everything of the tab, and what passes the filter, in order.
    all: Vec<Item>,
    shown: Vec<Item>,
    scenes: HashMap<Item, usize>,
    made: Option<Made>,
    /// The search field in the last frame.
    search: Option<Id>,
    /// Scroll position and height in the last frame.
    seen: (f32, f32),
    /// Brings the selected row into view.
    pub reveal: bool,
}

fn list_id() -> Id {
    Id::unique("world-list-keys")
}

/// In how many scenes everything is.
fn scenes(book: &Book) -> HashMap<Item, usize> {
    let mut out = HashMap::new();
    for id in book.scenes() {
        let n = book.node(id);
        let people = n.characters.iter().copied().chain(n.pov.filter(|p| !n.characters.contains(p)));
        let sheets = people.chain(n.place).map(Item::Sheet);
        let lines = n.plotlines.iter().map(|p| Item::Plotline(*p));
        for item in sheets.chain(lines).chain(n.labels.iter().map(|l| Item::Label(*l))) {
            *out.entry(item).or_default() += 1;
        }
    }
    out
}

/// The sheets of a kind, or all plotlines and then all labels, each in alphabetical order.
fn all(book: &Book, tab: Tab) -> Vec<Item> {
    let sorted = |mut items: Vec<(&str, Item)>| {
        items.sort_by(|a, b| lang::compare(book.language, a.0, b.0));
        items.into_iter().map(|i| i.1).collect::<Vec<_>>()
    };
    let Some(kind) = tab.kind() else {
        let lines = book.plotlines.iter().map(|(id, n)| (n.name.as_str(), Item::Plotline(*id))).collect();
        let labels = book.labels.iter().map(|(id, n)| (n.name.as_str(), Item::Label(*id))).collect();
        return [sorted(lines), sorted(labels)].concat();
    };
    let sheets = book.sheets.iter().filter(|(_, s)| s.kind == kind);
    sorted(sheets.map(|(id, s)| (s.name.as_str(), Item::Sheet(*id))).collect())
}

impl List {
    pub fn all(&self) -> &[Item] {
        &self.all
    }
    pub fn shown(&self) -> &[Item] {
        &self.shown
    }
    pub fn clear(&mut self) {
        self.query.clear();
        self.labels.clear();
    }

    pub fn refresh(&mut self, cx: &Cx, tab: Tab) {
        let same = |k: &Made| {
            (k.revision, k.tab) == (*cx.revision, tab) && k.query == self.query && k.labels == self.labels
        };
        if self.made.as_ref().is_some_and(same) {
            return;
        }
        let book = &*cx.book;
        self.labels.retain(|l| book.labels.contains_key(l));
        self.all = all(book, tab);
        self.scenes = scenes(book);
        let wanted = Words::new(&self.query, book.language);
        let has = |s: &str| wanted.are_in(s);
        let passes = |item: &Item| match item {
            Item::Sheet(id) => book.sheets.get(id).is_some_and(|s| {
                (self.labels.is_empty() || !self.labels.is_disjoint(&s.labels))
                    && (has(&s.name) || has(&s.tagline) || s.fields.iter().any(|f| has(&f.value)))
            }),
            _ => has(item.name(book)),
        };
        self.shown = self.all.iter().copied().filter(passes).collect();
        self.made = Some(Made {
            revision: *cx.revision,
            tab,
            query: self.query.clone(),
            labels: self.labels.clone(),
        });
    }

    // --- keyboard --------------------------------------------------------------------------

    pub fn keys(&mut self, ui: &mut Ui, selected: Option<Item>) -> Option<Act> {
        let focused = ui.memory(|m| m.focused());
        let searching = focused.is_some() && focused == self.search;
        if focused.is_some() && !searching && focused != Some(list_id()) {
            return None;
        }
        let press = |k| ui.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        if press(Key::Escape) {
            self.clear();
        }
        let at = selected.and_then(|s| self.shown.iter().position(|i| *i == s));
        let last = self.shown.len().saturating_sub(1);
        let mut go = None;
        if press(Key::ArrowDown) {
            go = Some(at.map_or(0, |i| (i + 1).min(last)));
        }
        if press(Key::ArrowUp) {
            go = Some(at.map_or(0, |i| i.saturating_sub(1)));
        }
        if searching {
            if press(Key::Enter) {
                ui.memory_mut(|m| m.request_focus(list_id()));
                go = go.or(Some(at.unwrap_or(0)));
            }
            return go.and_then(|i| self.shown.get(i)).map(|i| Act::Select(*i));
        }
        if press(Key::Home) {
            go = Some(0);
        }
        if press(Key::End) {
            go = Some(last);
        }
        if let Some(i) = go {
            return self.shown.get(i).map(|i| Act::Select(*i));
        }
        if press(Key::Enter) || press(Key::F2) {
            return selected.map(Act::Rename);
        }
        if focused.is_some()
            && (press(Key::Delete) || ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Backspace)))
        {
            return selected.map(Act::Remove);
        }
        // Typing searches: the field gets the keyboard before it looks at this frame's input.
        let types = |e: &Event| matches!(e, Event::Text(s) if !s.trim().is_empty());
        if let Some(id) = self.search.filter(|_| ui.input(|i| i.events.iter().any(types))) {
            let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
            let end = text::CCursor::new(self.query.chars().count());
            state.cursor.set_char_range(Some(text::CCursorRange::one(end)));
            state.store(ui.ctx(), id);
            ui.memory_mut(|m| m.request_focus(id));
        }
        None
    }

    // --- on screen -------------------------------------------------------------------------

    pub(super) fn ui(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        tab: Tab,
        selected: Option<Item>,
        pictures: &mut Pictures,
    ) -> Option<Act> {
        let t = cx.theme;
        let mut act = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let filter = tab != Tab::Threads;
            let room = ui.available_width() - if filter { 34.0 } else { 0.0 };
            ui.allocate_ui(vec2(room, 30.0), |ui| {
                let r = widgets::search(ui, &t, tr("Search##verb"), tr("Search##verb"), &mut self.query);
                self.search = Some(r.id);
            });
            if filter {
                self.label_menu(ui, cx);
            }
        });
        self.label_chips(ui, cx);

        let area = ui.available_rect_before_wrap();
        let keys = ui.interact(area, list_id(), Sense::focusable_noninteractive());
        keys.widget_info(|| {
            WidgetInfo::labeled(Role::List, true, tr("List##of characters, places or notes"))
        });
        if keys.has_focus() {
            let arrows = EventFilter { vertical_arrows: true, ..Default::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(keys.id, arrows));
        }
        let Some(kind) = tab.kind() else {
            return threads::list(ui, cx, &self.shown, &self.scenes, selected);
        };

        if !self.all.is_empty() {
            let n = self.shown.len();
            let (all, new) = match kind {
                SheetKind::Character => (count!(n, "{n} character", "{n} characters"), tr("New character")),
                SheetKind::Place => (count!(n, "{n} place", "{n} places"), tr("New place")),
                SheetKind::Note => (count!(n, "{n} note", "{n} notes"), tr("New note")),
            };
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                ui.label(widgets::text(all, 12.0, 450.0, t.muted));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::quiet_named(
                        ui,
                        &t,
                        icons::PLUS,
                        tr("New##button that adds one"),
                        new,
                        Some(NEW),
                    )
                    .clicked()
                    {
                        act = Some(Act::NewSheet(kind));
                    }
                    let find = tr("Find characters and places in the text");
                    if kind != SheetKind::Note
                        && widgets::icon_button(ui, &t, icons::WAND_SPARKLES, find, false).clicked()
                    {
                        cx.commands.push(Command::Names);
                    }
                });
            });
        }
        if self.shown.is_empty() {
            let words = if self.all.is_empty() { tr("Nothing here yet.") } else { tr("Nothing matches.") };
            ui.add_space(12.0);
            ui.vertical_centered(|ui| {
                ui.label(widgets::text(words, 13.0, 400.0, t.muted));
                let find = tr("Find them in the text");
                if self.all.is_empty()
                    && kind != SheetKind::Note
                    && widgets::quiet(ui, &t, icons::WAND_SPARKLES, find).clicked()
                {
                    cx.commands.push(Command::Names);
                }
            });
            return act;
        }

        let mut scroll = ScrollArea::vertical().id_salt(("world", tab as u8)).auto_shrink([false, false]);
        let at = selected.and_then(|s| self.shown.iter().position(|i| *i == s));
        if std::mem::take(&mut self.reveal)
            && let Some(at) = at
        {
            let (top, height) = (at as f32 * ROW, self.seen.1);
            if height > 0.0 && top < self.seen.0 {
                scroll = scroll.vertical_scroll_offset(top);
            } else if height > 0.0 && top + ROW > self.seen.0 + height {
                scroll = scroll.vertical_scroll_offset(top + ROW - height);
            }
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        let out = scroll.show_rows(ui, ROW, self.shown.len(), |ui, range| {
            for item in &self.shown[range] {
                act = self.row(ui, cx, *item, selected == Some(*item), pictures).or(act);
            }
        });
        self.seen = (out.state.clamped_offset().y, out.inner_rect.height());
        act
    }

    fn label_menu(&mut self, ui: &mut Ui, cx: &Cx) {
        let t = cx.theme;
        let on = !self.labels.is_empty();
        let r = widgets::icon_button(ui, &t, icons::TAG, tr("Filter by label"), on);
        widgets::menu(&r, 200.0, |ui| {
            if cx.book.labels.is_empty() {
                ui.set_max_width(210.0);
                let words = tr("There are no labels yet. Add them on a page, or under Threads.");
                ui.label(widgets::text(words, 12.5, 400.0, t.muted));
            }
            ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for item in all(cx.book, Tab::Threads) {
                    let Item::Label(id) = item else { continue };
                    let color = t.tint(item.color(cx.book));
                    let on = self.labels.contains(&id);
                    if widgets::menu_color(ui, &t, color, item.name(cx.book), on).clicked()
                        && !self.labels.remove(&id)
                    {
                        self.labels.insert(id);
                    }
                }
            });
        });
    }

    fn label_chips(&mut self, ui: &mut Ui, cx: &Cx) {
        if self.labels.is_empty() {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
            for id in self.labels.clone() {
                let item = Item::Label(id);
                let r = widgets::chip(ui, &cx.theme, item.name(cx.book), item.color(cx.book), true);
                if r.on_hover_text(tr("Click to remove")).clicked() {
                    self.labels.remove(&id);
                }
            }
        });
    }

    fn row(&self, ui: &mut Ui, cx: &Cx, item: Item, selected: bool, pictures: &mut Pictures) -> Option<Act> {
        let t = cx.theme;
        let Item::Sheet(id) = item else { return None };
        let sheet = cx.book.sheets.get(&id)?.clone();
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
        // Reached with the arrow keys, so that Tab does not stop at every card.
        let r = ui.interact(rect, Id::unique(("world-row", id)), Sense::CLICK);
        r.widget_info(|| WidgetInfo::selected(Role::ListItem, true, selected, item.name(cx.book)));
        let body = rect.shrink2(vec2(0.0, 1.5));
        if selected || r.hovered() || r.context_menu_opened() {
            ui.painter().rect_filled(body, 10.0, if selected { t.selection } else { t.hover });
        }
        let photo = Rect::from_center_size(pos2(body.left() + 29.0, body.center().y), vec2(42.0, 42.0));
        let radius = if sheet.kind == SheetKind::Character { 21.0 } else { 10.0 };
        pictures.paint(ui, cx, &sheet, photo, radius);

        let mut right = body.right() - 10.0;
        for l in sheet.labels.iter().filter_map(|l| cx.book.labels.get(l)).take(4) {
            let bar = Rect::from_center_size(pos2(right - 2.0, body.center().y), vec2(4.0, 15.0));
            ui.painter().rect_filled(bar, 2.0, t.tint(l.color));
            right -= 7.0;
        }
        let (left, y) = (photo.right() + 12.0, body.center().y);
        let room = right - left - 4.0;
        let color = if sheet.name.trim().is_empty() { t.muted } else { t.text };
        let name = widgets::line(ui, widgets::text(item.name(cx.book), 13.5, 600.0, color), room);
        let below = widgets::text(self.second_line(&sheet, item), 12.0, 400.0, t.muted);
        let cut = name.elided;
        if below.is_empty() {
            widgets::paint_line(ui, left, y, name);
        } else {
            widgets::paint_line(ui, left, y - 9.0, name);
            let below = widgets::line(ui, below, room);
            widgets::paint_line(ui, left, y + 10.0, below);
        }

        let act = menu(&r, &t, item);
        if r.clicked() {
            ui.memory_mut(|m| m.request_focus(list_id()));
        }
        let (clicked, twice) = (r.clicked(), r.double_clicked());
        if cut {
            r.on_hover_text(item.name(cx.book));
        }
        act.or(twice.then_some(Act::Rename(item))).or(clicked.then_some(Act::Select(item)))
    }

    /// The tagline, or how much of the story it is in.
    fn second_line(&self, sheet: &Sheet, item: Item) -> String {
        if !sheet.tagline.trim().is_empty() {
            return sheet.tagline.clone();
        }
        match self.scenes.get(&item) {
            Some(n) => scene_count(*n),
            None if sheet.kind == SheetKind::Note => String::new(),
            None => tr("In no scene yet").into(),
        }
    }
}

/// The menu of the right mouse button on a row.
pub(super) fn menu(r: &Response, t: &Theme, item: Item) -> Option<Act> {
    let mut act = None;
    Popup::context_menu(r).show(|ui| {
        ui.set_min_width(190.0);
        ui.spacing_mut().item_spacing.y = 1.0;
        let key = |key| Some(KeyboardShortcut::new(Modifiers::NONE, key));
        if widgets::menu_item(ui, t, icons::PENCIL, tr("Rename"), key(Key::F2)).clicked() {
            act = Some(Act::Rename(item));
        }
        act = more(ui, t, item).or(act);
    });
    act
}

/// What can be done with a whole sheet, plotline or label.
pub(super) fn more(ui: &mut Ui, t: &Theme, item: Item) -> Option<Act> {
    let mut act = None;
    if let Item::Sheet(id) = item
        && widgets::menu_item(ui, t, icons::COPY, tr("Duplicate##verb"), None).clicked()
    {
        act = Some(Act::Duplicate(id));
    }
    widgets::menu_line(ui, t);
    if widgets::menu_danger(ui, t, icons::TRASH_2, tr("Delete…##verb")).clicked() {
        act = Some(Act::Remove(item));
    }
    act
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::Language;

    #[test]
    fn names_are_in_turkish_order() {
        let mut b = Book::new("", "", Language::Turkish);
        for name in ["İlyas", "Çağla", "Işık", "Cem", "Zeynep", "Şule", "Suna"] {
            b.add_sheet(SheetKind::Character, name);
        }
        b.add_sheet(SheetKind::Place, "Ankara");
        let names: Vec<_> = all(&b, Tab::Characters).into_iter().map(|i| i.name(&b).to_owned()).collect();
        assert_eq!(names, ["Cem", "Çağla", "Işık", "İlyas", "Suna", "Şule", "Zeynep"]);
    }

    #[test]
    fn a_scene_counts_once_for_whoever_tells_it() {
        let mut b = Book::new("", "", Language::Turkish);
        let (scene, who) = (b.scenes()[0], b.add_sheet(SheetKind::Character, "Ela"));
        b.node_mut(scene).pov = Some(who);
        assert_eq!(scenes(&b)[&Item::Sheet(who)], 1);
        b.node_mut(scene).characters.insert(who);
        assert_eq!(scenes(&b)[&Item::Sheet(who)], 1);
    }
}
