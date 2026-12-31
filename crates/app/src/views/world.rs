//! Characters, places and notes, each on a page of its own, and the plotlines and labels.

mod fields;
mod list;
mod page;
pub mod picture;
mod remove;
mod story;
mod threads;

use crate::{
    cx::Cx,
    i18n::{count, msg, tr, within},
    icons,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use list::List;
use loom_core::{Book, CommentId, LabelId, Named, PlotlineId, Rgb, SheetId, SheetKind, Text};
use page::Page;
use picture::Pictures;
use std::{collections::BTreeMap, sync::Arc};

const NEW: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::N);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tab {
    #[default]
    Characters,
    Places,
    Notes,
    /// Plotlines and labels.
    Threads,
}

impl Tab {
    fn of(kind: SheetKind) -> Self {
        match kind {
            SheetKind::Character => Self::Characters,
            SheetKind::Place => Self::Places,
            SheetKind::Note => Self::Notes,
        }
    }
    fn kind(self) -> Option<SheetKind> {
        match self {
            Self::Characters => Some(SheetKind::Character),
            Self::Places => Some(SheetKind::Place),
            Self::Notes => Some(SheetKind::Note),
            Self::Threads => None,
        }
    }
}

/// What can be selected on the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Item {
    Sheet(SheetId),
    Plotline(PlotlineId),
    Label(LabelId),
}

impl Item {
    fn exists(self, book: &Book) -> bool {
        match self {
            Self::Sheet(id) => book.sheets.contains_key(&id),
            Self::Plotline(id) => book.plotlines.contains_key(&id),
            Self::Label(id) => book.labels.contains_key(&id),
        }
    }
    /// The name, or what stands for a missing one.
    fn name(self, book: &Book) -> &str {
        let name = match self {
            Self::Sheet(id) => book.sheets.get(&id).map(|s| &s.name),
            Self::Plotline(id) => book.plotlines.get(&id).map(|n| &n.name),
            Self::Label(id) => book.labels.get(&id).map(|n| &n.name),
        };
        name.map(|n| n.trim()).filter(|n| !n.is_empty()).unwrap_or(tr("Without a name"))
    }
    fn color(self, book: &Book) -> Rgb {
        match self {
            Self::Sheet(id) => book.sheets.get(&id).map(|s| s.color),
            Self::Plotline(id) => book.plotlines.get(&id).map(|n| n.color),
            Self::Label(id) => book.labels.get(&id).map(|n| n.color),
        }
        .unwrap_or_default()
    }
    fn named_mut(self, book: &mut Book) -> Option<&mut Named> {
        match self {
            Self::Sheet(_) => None,
            Self::Plotline(id) => book.plotlines.get_mut(&id),
            Self::Label(id) => book.labels.get_mut(&id),
        }
    }
}

/// What the author asked for somewhere on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Select(Item),
    Rename(Item),
    NewSheet(SheetKind),
    NewPlotline,
    NewLabel,
    Duplicate(SheetId),
    Remove(Item),
}

#[derive(Default)]
pub struct WorldView {
    tab: Tab,
    /// What was open last on the tabs with sheets.
    last: [Option<SheetId>; 3],
    thread: Option<Item>,
    /// `Nav::sheet` as this view left it. Another one means that something asked for a sheet.
    seen: Option<SheetId>,
    /// The sheet deleted last, to show it again when that is undone.
    removed: Option<SheetId>,
    asking: Option<Item>,
    list: List,
    page: Page,
    pictures: Pictures,
    /// The open book, to start afresh with another one.
    book: String,
}

impl WorldView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.book != cx.book.uid {
            *self = Self { book: cx.book.uid.clone(), ..Self::default() };
        }
        self.pictures.collect(ui.ctx());
        self.follow(cx);
        let mut acts = vec![];
        acts.extend(self.keys(ui, cx));

        let t = cx.theme;
        let mut tab = self.tab;
        let wide = if ui.available_width() < 800.0 { 270.0 } else { 306.0 };
        widgets::side(&t, Panel::left("world-list"), wide).min_size(246.0).show(ui, |ui| {
            let tabs = [
                (Tab::Characters, tr("Characters##people in the story")),
                (Tab::Places, tr("Places##in the story")),
                (Tab::Notes, tr("Notes")),
                (Tab::Threads, tr("Threads##plotlines and labels")),
            ];
            ui.scope(|ui| widgets::tabs(ui, &t, &mut tab, &tabs));
            ui.add_space(2.0);
            acts.extend(self.list.ui(ui, cx, self.tab, self.selected(cx), &mut self.pictures));
        });
        CentralPanel::no_frame().frame(Frame::new().fill(t.bg)).show(ui, |ui| {
            acts.extend(match self.selected(cx) {
                Some(item) => self.page.ui(ui, cx, item, &mut self.pictures),
                None => {
                    let margin = Frame::new().inner_margin(Margin::symmetric(16, 0));
                    margin.show(ui, |ui| nothing(ui, &t, self.tab)).inner
                }
            });
        });
        for act in acts {
            self.act(cx, act);
        }
        if tab != self.tab {
            self.open_tab(cx, tab);
        }
        if let Some((item, yes)) = self.asking.and_then(|i| Some((i, remove::ask(ui.ctx(), cx, i)?))) {
            self.asking = None;
            if yes {
                self.remove(cx, item);
            }
        }
    }

    fn selected(&self, cx: &Cx) -> Option<Item> {
        match self.tab {
            Tab::Threads => self.thread,
            _ => cx.nav.sheet.map(Item::Sheet),
        }
        .filter(|i| i.exists(cx.book))
    }

    fn open_tab(&mut self, cx: &mut Cx, tab: Tab) {
        self.tab = tab;
        cx.nav.sheet = self.last.get(tab as usize).copied().flatten();
        self.seen = cx.nav.sheet;
        self.list.clear();
        self.list.reveal = true;
    }

    /// Goes to a sheet something asked for, and keeps the selection valid.
    fn follow(&mut self, cx: &mut Cx) {
        if self.removed.is_some_and(|id| cx.book.sheets.contains_key(&id)) {
            cx.nav.sheet = self.removed.take();
        }
        let asked = cx.nav.sheet.filter(|_| cx.nav.sheet != self.seen);
        if let Some((id, s)) = asked.and_then(|id| Some((id, cx.book.sheets.get(&id)?))) {
            self.tab = Tab::of(s.kind);
            self.list.refresh(cx, self.tab);
            if !self.list.shown().contains(&Item::Sheet(id)) {
                self.list.clear();
            }
            self.list.reveal = true;
        }
        self.list.refresh(cx, self.tab);
        let valid = self.selected(cx).is_some_and(|i| self.list.all().contains(&i));
        let first = self.list.all().first().copied();
        if self.tab == Tab::Threads {
            // Any sheet asked for from now on is a new wish, also the one that was open.
            cx.nav.sheet = None;
            if !valid {
                self.thread = first;
            }
        } else {
            if !valid {
                cx.nav.sheet = first.and_then(|i| if let Item::Sheet(id) = i { Some(id) } else { None });
            }
            self.last[self.tab as usize] = cx.nav.sheet;
        }
        self.seen = cx.nav.sheet;
    }

    /// Keys work while nothing else has the keyboard, and in the list and its search field.
    fn keys(&mut self, ui: &mut Ui, cx: &Cx) -> Option<Act> {
        if Popup::is_any_open(ui.ctx()) || ui.memory(|m| m.top_modal_layer().is_some()) {
            return None;
        }
        if ui.input_mut(|i| i.consume_shortcut(&NEW)) {
            return Some(self.tab.kind().map_or(Act::NewPlotline, Act::NewSheet));
        }
        self.list.keys(ui, self.selected(cx))
    }

    fn act(&mut self, cx: &mut Cx, act: Act) {
        match act {
            Act::Select(item) => self.select(cx, item),
            Act::Rename(item) => {
                self.select(cx, item);
                self.page.write_name = true;
            }
            Act::NewSheet(kind) => {
                let label = match kind {
                    SheetKind::Character => msg!("add character"),
                    SheetKind::Place => msg!("add place"),
                    SheetKind::Note => msg!("add note"),
                };
                let id = cx.edit(label, |b| b.add_sheet(kind, ""));
                self.added(cx, Item::Sheet(id));
            }
            Act::NewPlotline => {
                let id = cx.edit("add plotline", |b| {
                    let (id, color) = (b.new_id(), Rgb::nth(b.plotlines.len()));
                    b.plotlines.insert(id, Named { name: String::new(), color });
                    id
                });
                self.added(cx, Item::Plotline(id));
            }
            Act::NewLabel => {
                let id = cx.edit("add label", |b| {
                    let (id, color) = (b.new_id(), Rgb::nth(b.labels.len()));
                    b.labels.insert(id, Named { name: String::new(), color });
                    id
                });
                self.added(cx, Item::Label(id));
            }
            Act::Duplicate(id) => {
                if let Some(new) =
                    cx.edit("duplicate##undo, a page about a character or place", |b| duplicate(b, id))
                {
                    self.added(cx, Item::Sheet(new));
                }
            }
            Act::Remove(item) if remove::uses(cx.book, item).any() => self.asking = Some(item),
            Act::Remove(item) => self.remove(cx, item),
        }
    }

    fn select(&mut self, cx: &mut Cx, item: Item) {
        match item {
            // `follow` opens the right tab.
            Item::Sheet(id) => cx.nav.sheet = Some(id),
            _ => self.thread = Some(item),
        }
        self.list.reveal = true;
    }
    fn added(&mut self, cx: &mut Cx, item: Item) {
        self.list.clear();
        self.select(cx, item);
        self.page.write_name = true;
    }

    fn remove(&mut self, cx: &mut Cx, item: Item) {
        if !item.exists(cx.book) {
            return;
        }
        let shown = self.list.shown();
        let at = shown.iter().position(|i| *i == item);
        let next = at.and_then(|i| shown.get(i + 1).or(shown.get(i.checked_sub(1)?))).copied();
        let message = tr!("“{name}” was deleted. Undo brings it back.", name = item.name(cx.book));
        match item {
            Item::Sheet(id) => {
                let label = match cx.book.sheets.get(&id).map(|s| s.kind) {
                    Some(SheetKind::Place) => msg!("delete place"),
                    Some(SheetKind::Note) => msg!("delete note"),
                    _ => msg!("delete character"),
                };
                cx.edit(label, |b| b.remove_sheet(id));
                self.removed = Some(id);
            }
            Item::Plotline(id) => cx.edit("delete plotline", |b| b.remove_plotline(id)),
            Item::Label(id) => cx.edit("delete label", |b| b.remove_label(id)),
        }
        if let Some(next) = next {
            self.select(cx, next);
        }
        cx.say(message);
    }
}

fn duplicate(book: &mut Book, id: SheetId) -> Option<SheetId> {
    let mut sheet = (**book.sheets.get(&id)?).clone();
    if !sheet.name.is_empty() {
        sheet.name = within(book.language, || tr!("{name} (copy)##name of a copied page", name = sheet.name));
    }
    own_comments(book, &mut sheet.notes);
    let new: SheetId = book.new_id();
    book.sheets.insert(new, Arc::new(sheet));
    Some(new)
}

/// Gives a copied text copies of its comments, so that both can change on their own.
fn own_comments(book: &mut Book, text: &mut Text) {
    let ids = text.paras().iter().flat_map(|p| &p.marks).filter_map(|m| m.format.comment);
    let mut copies: BTreeMap<CommentId, CommentId> = ids.map(|id| (id, id)).collect();
    for (old, new) in &mut copies {
        if let Some(c) = book.comments.get(old).cloned() {
            *new = book.new_id();
            book.comments.insert(*new, c);
        }
    }
    if !copies.is_empty() {
        text.format(text.start()..text.end(), |f| {
            f.comment = f.comment.map(|c| copies.get(&c).copied().unwrap_or(c));
        });
    }
}

/// The page while a tab is empty.
fn nothing(ui: &mut Ui, t: &Theme, tab: Tab) -> Option<Act> {
    let (icon, head, body, action, act) = match tab {
        Tab::Characters => (
            icons::USERS,
            tr("Nobody lives here yet"),
            tr(
                "Every character gets a page: a picture, a few facts, your notes, and the scenes they are in.",
            ),
            tr("New character"),
            Act::NewSheet(SheetKind::Character),
        ),
        Tab::Places => (
            icons::MAP_PIN,
            tr("Where does it happen?"),
            tr("Give every place a page with a picture, how it sounds and smells, and what happens there."),
            tr("New place"),
            Act::NewSheet(SheetKind::Place),
        ),
        Tab::Notes => (
            icons::STICKY_NOTE,
            tr("Room for everything else"),
            tr("Research, ideas, family trees, the rules of your world: a note holds what is not a scene."),
            tr("New note"),
            Act::NewSheet(SheetKind::Note),
        ),
        Tab::Threads => (
            icons::ROUTE,
            tr("What runs through the story?"),
            tr(
                "Plotlines are the strands you weave, such as a mystery or a romance. Labels mark anything you like.",
            ),
            tr("New plotline"),
            Act::NewPlotline,
        ),
    };
    widgets::empty(ui, t, icon, head, body, Some((icons::PLUS, action))).then_some(act)
}

// --- shared by the parts of the page -------------------------------------------------------

/// Text that looks printed until the pointer or the cursor is in it.
fn inline(
    ui: &mut Ui,
    t: &Theme,
    name: &str,
    value: &mut String,
    size: f32,
    more: impl for<'t> FnOnce(TextEdit<'t>) -> TextEdit<'t>,
) -> Response {
    let back = ui.painter().add(Shape::Noop);
    let role = Role::MultilineTextInput;
    let r = widgets::input(ui, value, Some(FontId::proportional(size)), true, |edit| {
        more(edit).frame(Frame::new().inner_margin(Margin::symmetric(8, 6))).desired_width(f32::INFINITY)
    });
    r.widget_info(|| WidgetInfo::labeled(role, true, name));
    let rect = r.rect;
    if r.has_focus() {
        let shape = epaint::RectShape::new(rect, 7.0, t.page, Stroke::new(1.0, t.accent), StrokeKind::Inside);
        ui.painter().set(back, shape);
    } else if r.hovered() {
        ui.painter().set(back, epaint::RectShape::filled(rect, 7.0, t.hover));
    }
    r
}

/// Starts `by` further left, so that text inside a frame lines up with the text above it,
/// without making the card around it wider.
fn outdent<R>(ui: &mut Ui, by: f32, layout: Layout, add: impl FnOnce(&mut Ui) -> R) -> R {
    let mut place = ui.available_rect_before_wrap();
    place.min.x -= by;
    if layout.is_horizontal() {
        place.max.y = place.min.y + ui.spacing().interact_size.y; // there is no middle of endless
    }
    let mut inner = ui.new_child(UiBuilder::new().max_rect(place).layout(layout));
    let out = add(&mut inner);
    let used = inner.min_rect();
    ui.advance_cursor_after_rect(used.with_min_x(used.left() + by));
    out
}

/// Puts what was typed into the book. Leaving the field ends the undo step.
fn typed(cx: &mut Cx, r: &Response, undo: &'static str, set: impl FnOnce(&mut Book)) {
    if r.changed() {
        cx.edit_run(undo, None, set);
    }
    if r.lost_focus() {
        cx.history.end_run();
    }
}

/// A name in one line; line breaks can only come from pasting.
fn one_line(value: &mut String) {
    if value.contains(['\n', '\r']) {
        *value = value.split(['\n', '\r']).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
    }
}

fn scene_count(n: usize) -> String {
    count!(n, "{n} scene", "{n} scenes")
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{Comment, Language, Pos};

    #[test]
    fn a_copy_has_its_own_comments() {
        let mut b = Book::new("", "", Language::Turkish);
        let id = b.add_sheet(SheetKind::Note, "Fikir");
        let comment: CommentId = b.new_id();
        b.comments.insert(comment, Comment { text: "Neden?".into(), ..Default::default() });
        let notes = &mut b.sheet_mut(id).unwrap().notes;
        *notes = "Işık söner".into();
        notes.format(Pos::new(0, 0)..Pos::new(0, 4), |f| f.comment = Some(comment));
        let copy = duplicate(&mut b, id).unwrap();
        let mark = |b: &Book, id| b.sheets[&id].notes.para(0).marks[0].format.comment.unwrap();
        assert_eq!(b.sheets[&copy].name, "Fikir (kopya)");
        assert_eq!(mark(&b, id), comment);
        assert_ne!(mark(&b, copy), comment);
        assert_eq!(b.comments[&mark(&b, copy)].text, "Neden?");
        b.check();
    }
}
