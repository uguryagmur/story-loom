//! The row of filters above the board and the timeline.

pub(crate) mod pick;

use crate::{
    cx::Cx,
    i18n::{count, tr},
    icons,
    theme::Theme,
    widgets::{self, Choice, Pick},
};
use eframe::egui::{containers::menu::*, *};
use loom_core::{Book, Filter, Named, NodeId, Rgb, SavedFilter, SheetKind, Status, lang};
use std::{
    collections::{BTreeSet, HashSet},
    sync::Arc,
};

const GREY: Rgb = Rgb::PALETTE[9];

/// Shows and changes `filter`: search text, labels, keywords, status, characters, places and
/// plotlines, "Clear", and the saved filters of the book, which can be added and removed here.
/// Which scenes match is `Filter::matches`; [`matching`] remembers the answer.
pub fn ui(ui: &mut Ui, cx: &mut Cx, filter: &mut Filter) {
    let all = cx.book.story_order().len();
    row(ui, cx, filter, all, |found| found.len());
}

/// Like [`ui`], and counts only these scenes, for a view that shows a part of the story.
pub fn ui_among(ui: &mut Ui, cx: &mut Cx, filter: &mut Filter, scenes: &[NodeId]) {
    let among = |found: &HashSet<NodeId>| scenes.iter().filter(|s| found.contains(s)).count();
    row(ui, cx, filter, scenes.len(), among);
}

fn row(ui: &mut Ui, cx: &mut Cx, filter: &mut Filter, all: usize, count: impl Fn(&HashSet<NodeId>) -> usize) {
    let t = cx.theme;
    forget_deleted(cx.book, filter);
    let shown = count(&matching(ui.ctx(), cx, filter));
    let below = ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let hint = widgets::text(tr("Search scenes"), 13.0, 400.0, t.faint);
        let least = if ui.available_width() < 900.0 { 164.0 } else { 220.0 };
        // Beside the hint are the icon and the margins.
        let width = (widgets::line(ui, hint, f32::INFINITY).size().x.ceil() + 44.0).clamp(least, 260.0);
        ui.allocate_ui(vec2(width, 30.0), |ui| {
            widgets::search(ui, &t, tr("Search scenes"), tr("Search scenes"), &mut filter.text);
        });
        let label = tr("Filter##button that opens a menu of them");
        let width = dropdown_width(ui, label, 180.0);
        let add = widgets::dropdown(ui, &t, icons::FILTER, tr("Add a filter"), label, width);
        Popup::menu(&add).close_behavior(PopupCloseBehavior::CloseOnClickOutside).gap(4.0).show(|ui| {
            ui.set_min_width(180.0);
            ui.spacing_mut().item_spacing.y = 1.0;
            kinds(ui, cx, filter);
        });
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            saved(ui, cx, filter);
            if !filter.is_empty() && widgets::quiet(ui, &t, icons::X, tr("Clear##all filters")).clicked() {
                *filter = Filter::default();
            }
            let count = if filter.is_empty() {
                count!(all, "{n} scene", "{n} scenes")
            } else {
                let shown = widgets::number(shown);
                count!(all, "{shown} of {n} scene", "{shown} of {n} scenes", shown = shown)
            };
            let color = if filter.is_empty() { t.muted } else { t.accent };
            let line = widgets::line(ui, widgets::text(&count, 12.5, 500.0, color), 220.0);
            let (rect, r) = ui.allocate_exact_size(vec2(line.size().x + 8.0, 30.0), Sense::hover());
            r.widget_info(|| WidgetInfo::labeled(Role::Label, true, &count));
            widgets::paint_line(ui, rect.left() + 4.0, rect.center().y, line);

            let rest = ui.available_rect_before_wrap();
            if rest.width() < width_of_chips(ui, cx.book, filter).min(360.0) {
                return true;
            }
            let wrap = Layout::left_to_right(Align::Center).with_main_wrap(true);
            ui.scope_builder(UiBuilder::new().max_rect(rest).layout(wrap), |ui| {
                ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
                ui.set_row_height(30.0);
                chips(ui, cx.book, &t, filter);
            });
            false
        })
        .inner
    });
    // Little room beside the buttons: the chips have lines of their own.
    if below.inner {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
            chips(ui, cx.book, &t, filter);
        });
    }
}

/// The scenes of the manuscript that match. Looks through the texts only when the filter or
/// the book has changed, so it can be asked in every frame.
pub fn matching(ctx: &Context, cx: &Cx, filter: &Filter) -> Arc<HashSet<NodeId>> {
    #[derive(Clone)]
    struct Kept(String, u64, Filter, Arc<HashSet<NodeId>>);
    let id = Id::unique("filter-matches");
    let kept = ctx.data(|d| d.get_temp::<Arc<Kept>>(id));
    if let Some(k) = kept.filter(|k| k.0 == cx.book.uid && k.1 == *cx.revision && k.2 == *filter) {
        return k.3.clone();
    }
    let scenes = cx.book.story_order().iter().copied();
    let found = Arc::new(scenes.filter(|s| filter.matches(cx.book, *s)).collect::<HashSet<_>>());
    let kept = Kept(cx.book.uid.clone(), *cx.revision, filter.clone(), found.clone());
    ctx.data_mut(|d| d.insert_temp(id, Arc::new(kept)));
    found
}

/// Something deleted in the meantime can match nothing and would only hide every scene.
fn forget_deleted(book: &Book, f: &mut Filter) {
    f.labels.retain(|k| book.labels.contains_key(k));
    f.plotlines.retain(|k| book.plotlines.contains_key(k));
    f.characters.retain(|k| book.sheets.contains_key(k));
    f.places.retain(|k| book.sheets.contains_key(k));
}

// --- what is chosen ------------------------------------------------------------------------

fn chips(ui: &mut Ui, book: &Book, t: &Theme, f: &mut Filter) {
    f.statuses.retain(|s| !chip(ui, t, widgets::status_name(*s), GREY));
    f.plotlines.retain(|k| book.plotlines.get(k).is_none_or(|n| !chip(ui, t, &n.name, n.color)));
    f.labels.retain(|k| book.labels.get(k).is_none_or(|n| !chip(ui, t, &n.name, n.color)));
    for set in [&mut f.characters, &mut f.places] {
        set.retain(|k| book.sheets.get(k).is_none_or(|s| !chip(ui, t, &s.name, s.color)));
    }
    f.keywords.retain(|k| !chip(ui, t, k, GREY));
}
/// Returns whether it was removed.
fn chip(ui: &mut Ui, t: &Theme, name: &str, color: Rgb) -> bool {
    widgets::chip(ui, t, &short(name), color, true).on_hover_text(tr("Click to remove")).clicked()
}
fn short(name: &str) -> String {
    let name = if name.is_empty() { tr("Without a name") } else { name };
    let short: String = name.chars().take(26).collect();
    if short.len() < name.len() { format!("{}…", short.trim_end()) } else { short }
}
fn width_of_chips(ui: &Ui, book: &Book, f: &Filter) -> f32 {
    let statuses = f.statuses.iter().map(|s| widgets::status_name(*s));
    let plotlines = f.plotlines.iter().filter_map(|k| book.plotlines.get(k)).map(|n| n.name.as_str());
    let labels = f.labels.iter().filter_map(|k| book.labels.get(k)).map(|n| n.name.as_str());
    let sheets = f.characters.iter().chain(&f.places).filter_map(|k| book.sheets.get(k));
    let names = statuses.chain(plotlines).chain(labels).chain(sheets.map(|s| s.name.as_str()));
    let width = |name: &str| {
        let text = widgets::text(short(name), 12.0, 500.0, Color32::PLACEHOLDER);
        // Beside the name are the cross, the margins and the gap to the next.
        widgets::line(ui, text, f32::INFINITY).size().x + 44.0
    };
    names.chain(f.keywords.iter().map(String::as_str)).map(width).sum()
}

// --- what can be chosen --------------------------------------------------------------------

fn kinds(ui: &mut Ui, cx: &Cx, f: &mut Filter) {
    let (b, t) = (&*cx.book, &cx.theme);
    let sheets = |kind: SheetKind| {
        let of_kind = b.sheets.iter().filter(|(_, s)| s.kind == kind);
        of_kind.map(|(k, s)| Choice { key: *k, name: s.name.clone(), color: s.color }).collect()
    };
    submenu(ui, t, icons::CIRCLE_DOT, tr("Status##of a scene"), |ui| {
        ui.set_min_width(160.0);
        for s in Status::ALL {
            let on = f.statuses.contains(&s);
            let color = widgets::status_color(t, s);
            if widgets::menu_color(ui, t, color, widgets::status_name(s), on).clicked()
                && !f.statuses.remove(&s)
            {
                f.statuses.insert(s);
            }
        }
    });
    kind(ui, cx, icons::ROUTE, tr("Plotlines"), &mut f.plotlines, || named(b.plotlines.iter()));
    kind(ui, cx, icons::TAG, tr("Labels##coloured marks for scenes"), &mut f.labels, || {
        named(b.labels.iter())
    });
    kind(ui, cx, icons::USERS, tr("Characters##people in the story"), &mut f.characters, || {
        sheets(SheetKind::Character)
    });
    kind(ui, cx, icons::MAP_PIN, tr("Places##in the story"), &mut f.places, || sheets(SheetKind::Place));
    kind(ui, cx, icons::STAR, tr("Keywords"), &mut f.keywords, || {
        let scenes = b.scenes();
        let all: BTreeSet<&String> = scenes.iter().flat_map(|s| &b.node(*s).keywords).collect();
        all.into_iter().map(|k| Choice { key: k.clone(), name: k.clone(), color: GREY }).collect()
    });
    if !f.is_empty() {
        widgets::menu_line(ui, t);
        if widgets::menu_item(ui, t, icons::X, tr("Clear all filters"), None).clicked() {
            *f = Filter::default();
            ui.close();
        }
    }
}
fn named<'a, K: Copy + 'a>(all: impl Iterator<Item = (&'a K, &'a Named)>) -> Vec<Choice<K>> {
    all.map(|(key, n)| Choice { key: *key, name: n.name.clone(), color: n.color }).collect()
}

fn kind<K: Clone + Ord>(
    ui: &mut Ui,
    cx: &Cx,
    icon: &str,
    name: &str,
    set: &mut BTreeSet<K>,
    options: impl FnOnce() -> Vec<Choice<K>>,
) {
    submenu(ui, &cx.theme, icon, name, |ui| {
        let chosen: Vec<K> = set.iter().cloned().collect();
        match pick::list(ui, &cx.theme, name, cx.book.language, &options(), &chosen, false) {
            Some(Pick::Add(k)) => _ = set.insert(k),
            Some(Pick::Remove(k)) => _ = set.remove(&k),
            _ => {}
        }
    });
}

/// A line of a menu that opens another menu beside it, which stays open for several picks.
pub(crate) fn submenu(ui: &mut Ui, t: &Theme, icon: &str, name: &str, add: impl FnOnce(&mut Ui)) {
    let r = widgets::menu_item(ui, t, icon, name, None);
    let at = pos2(r.rect.right() - 12.0, r.rect.center().y);
    ui.painter().text(at, Align2::CENTER_CENTER, icons::CHEVRON_RIGHT, FontId::proportional(13.0), t.faint);
    let config = MenuConfig::new().close_behavior(PopupCloseBehavior::CloseOnClickOutside);
    SubMenu::new().config(config).show(ui, &r, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        add(ui);
    });
}

/// What the icon of a [`widgets::dropdown`] takes.
pub(crate) const DROPDOWN_ICON: f32 = 22.0;

/// How wide a [`widgets::dropdown`] with an icon has to be to show its label, but no more than `most`.
pub(crate) fn dropdown_width(ui: &Ui, label: &str, most: f32) -> f32 {
    let text = widgets::text(label, 13.0, 500.0, Color32::PLACEHOLDER);
    (widgets::line(ui, text, f32::INFINITY).size().x.ceil() + 62.0).min(most)
}

// --- saved filters -------------------------------------------------------------------------

fn saved(ui: &mut Ui, cx: &mut Cx, filter: &mut Filter) {
    let t = cx.theme;
    let current = cx.book.filters.iter().find(|s| s.filter == *filter && !filter.is_empty());
    let label = current.map_or(tr("Saved##filters").into(), |s| s.name.clone());
    let width = dropdown_width(ui, &label, 170.0);
    let button = widgets::dropdown(ui, &t, icons::BOOKMARK, tr("Saved filters"), &label, width);
    let name_id = button.id.with("name");
    let menu = Popup::menu(&button).close_behavior(PopupCloseBehavior::CloseOnClickOutside).gap(4.0);
    let open = menu.show(|ui| {
        ui.set_width(250.0);
        ui.spacing_mut().item_spacing.y = 1.0;
        for s in cx.book.filters.clone() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let width = ui.available_width() - 32.0;
                let on = s.filter == *filter;
                let r = ui.allocate_ui(vec2(width, 30.0), |ui| {
                    widgets::menu_choice(ui, &t, icons::BOOKMARK, &s.name, on)
                });
                if r.inner.clicked() {
                    *filter = s.filter.clone();
                    ui.close();
                }
                let delete = tr!("Delete filter {name}", name = s.name);
                if widgets::icon_button(ui, &t, icons::TRASH_2, &delete, false).clicked() {
                    cx.edit("delete filter", |b| b.filters.retain(|f| f.id != s.id));
                    cx.say(tr("Filter deleted. Undo brings it back."));
                }
            });
        }
        if !cx.book.filters.is_empty() {
            widgets::menu_line(ui, &t);
        }
        if filter.is_empty() {
            ui.add_space(4.0);
            let hint =
                tr("Choose what to show with the search field and Filter, then save it here under a name.");
            // A menu would stretch the lines to its width.
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.label(widgets::text(hint, 12.5, 400.0, t.muted));
            });
            ui.add_space(4.0);
            return;
        }
        save_as(ui, cx, filter, name_id);
    });
    if open.is_none() {
        ui.data_mut(|d| d.remove::<String>(name_id));
    }
}

fn save_as(ui: &mut Ui, cx: &mut Cx, filter: &Filter, name_id: Id) {
    let t = cx.theme;
    let mut name = ui.data(|d| d.get_temp::<String>(name_id)).unwrap_or_default();
    widgets::section(ui, &t, tr("Save this filter"));
    ui.add_space(4.0);
    let r = widgets::field(ui, tr("Name of the filter"), tr("Name"), &mut name);
    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
    ui.add_space(6.0);
    let wanted = name.trim().to_owned();
    let same = |b: &Book, n: &str| lang::lower(b.language, n) == lang::lower(b.language, &wanted);
    let known = cx.book.filters.iter().any(|f| same(cx.book, &f.name));
    let label = if known { tr("Replace##the saved filter with this name") } else { tr("Save filter") };
    let clicked = ui.add_enabled_ui(!wanted.is_empty(), |ui| widgets::primary(ui, &t, "", label).clicked());
    ui.data_mut(|d| d.insert_temp(name_id, name));
    if !wanted.is_empty() && (enter || clicked.inner) {
        cx.edit("save filter", |b| {
            let language = b.language;
            let low = lang::lower(language, &wanted);
            match b.filters.iter_mut().find(|f| lang::lower(language, &f.name) == low) {
                Some(f) => f.filter = filter.clone(),
                None => {
                    let id = b.new_id();
                    b.filters.push(SavedFilter { id, name: wanted, filter: filter.clone() });
                }
            }
        });
        ui.close();
    }
}
