//! Where in the story someone or something appears.

use super::{Act, Item, outdent, picture::Pictures, scene_count};
use crate::tree;
use crate::{
    cx::{Command, Cx, View},
    i18n::{count, tr},
    icons,
    theme::Theme,
    views::write::volume,
    widgets,
};
use eframe::egui::*;
use loom_core::{Book, Counts, NodeId, NodeKind, RelationKind, Rgb, SheetId, lang};
use std::collections::HashMap;

/// Scenes shown before "Show all".
const FEW: usize = 10;

#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub scene: NodeId,
    /// Place among all scenes of the book.
    at: usize,
    /// "1 · The Letter"
    chapter: String,
    /// Told from the point of view of this character.
    pov: bool,
}

/// One book of a series on the line of all scenes.
#[derive(Clone, Debug, PartialEq)]
struct Shelf {
    /// Its first scene.
    from: usize,
    number: String,
    title: String,
    color: Rgb,
}

#[derive(Clone, Debug, PartialEq)]
struct Bond {
    with: SheetId,
    kind: RelationKind,
    label: String,
    /// The other one is where the relation starts.
    incoming: bool,
}

/// Everything the page tells about the scenes of one item. Made once per change of the book.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Story {
    /// All scenes of the book in reading order.
    order: Vec<NodeId>,
    /// The books with scenes; none if there is only one book.
    books: Vec<Shelf>,
    pub seen: Vec<Seen>,
    words: usize,
    /// Who shares most scenes, with how many.
    company: Vec<(SheetId, usize)>,
    bonds: Vec<Bond>,
    /// Pages that carry the label.
    pub sheets: Vec<SheetId>,
}

impl Story {
    pub(super) fn of(book: &Book, counts: &mut Counts, item: Item) -> Self {
        let mut story = Self::default();
        let mut company: HashMap<SheetId, usize> = HashMap::new();
        let rows = tree::rows(book);
        let title = |at: usize| {
            let r = &rows[at];
            match (r.number, book.title_of(r.id).trim()) {
                (Some(n), title) if !title.is_empty() => format!("{n} · {title}"),
                _ => tree::name(book, r.id, r.number),
            }
        };
        for (i, r) in rows.iter().enumerate() {
            if r.kind == NodeKind::Volume && book.volumes().len() > 1 {
                story.books.retain(|b| b.from < story.order.len());
                story.books.push(Shelf {
                    from: story.order.len(),
                    number: r.number.map(|n| n.to_string()).unwrap_or_default(),
                    title: tree::name(book, r.id, r.number),
                    color: tree::color_of(book, r.id),
                });
            }
            if r.kind != NodeKind::Scene {
                continue;
            }
            let (id, n) = (r.id, book.node(r.id));
            let at = story.order.len();
            story.order.push(id);
            let (here, pov) = match item {
                Item::Sheet(s) => {
                    let pov = n.pov == Some(s);
                    (pov || n.characters.contains(&s) || n.place == Some(s), pov)
                }
                Item::Plotline(p) => (n.plotlines.contains(&p), false),
                Item::Label(l) => (n.labels.contains(&l), false),
            };
            if !here {
                continue;
            }
            story.words += counts.words(book, id);
            let chapter = tree::around(&rows, i, NodeKind::Chapter).map(title).unwrap_or_default();
            story.seen.push(Seen { scene: id, at, chapter, pov });
            for who in n.characters.iter().copied().chain(n.pov.filter(|p| !n.characters.contains(p))) {
                if Item::Sheet(who) != item && book.sheets.contains_key(&who) {
                    *company.entry(who).or_default() += 1;
                }
            }
        }
        story.books.retain(|b| b.from < story.order.len());
        let name = |id: &SheetId| book.sheets.get(id).map_or("", |s| s.name.as_str());
        story.company = company.into_iter().collect();
        story
            .company
            .sort_by(|a, b| b.1.cmp(&a.1).then_with(|| lang::compare(book.language, name(&a.0), name(&b.0))));
        match item {
            Item::Sheet(id) => {
                let touching = book.chart.relations.iter().filter(|r| r.from == id || r.to == id);
                let bond = |r: &loom_core::Relation| {
                    let incoming = r.to == id;
                    let with = if incoming { r.from } else { r.to };
                    Bond { with, kind: r.kind, label: r.label.trim().into(), incoming }
                };
                story.bonds = touching.map(bond).filter(|b| book.sheets.contains_key(&b.with)).collect();
                story.bonds.sort_by(|a, b| lang::compare(book.language, name(&a.with), name(&b.with)));
            }
            Item::Label(id) => {
                let with = book.sheets.iter().filter(|(_, s)| s.labels.contains(&id));
                story.sheets = with.map(|(id, _)| *id).collect();
                story.sheets.sort_by(|a, b| lang::compare(book.language, name(a), name(b)));
            }
            Item::Plotline(_) => {}
        }
        story
    }
    /// Which book a scene on the line is in.
    fn book_at(&self, at: usize) -> Option<usize> {
        self.books.iter().rposition(|b| b.from <= at)
    }
    pub fn has_company(&self) -> bool {
        !self.company.is_empty()
    }
}

fn scene_name(book: &Book, id: NodeId) -> &str {
    let title = book.get(id).map_or("", |n| n.title.trim());
    if title.is_empty() { tr("Untitled scene") } else { title }
}

fn figure(ui: &mut Ui, t: &Theme, number: usize, what: &str, room: f32) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add(Label::new(widgets::title(widgets::number(number), 22.0, t.text)).extend());
        ui.set_max_width(room);
        ui.label(widgets::text(what, 11.5, 450.0, t.muted));
    });
}

/// How much, where in the book, and the scenes themselves. `hint` stands there while there are none.
pub fn scenes(ui: &mut Ui, cx: &mut Cx, story: &Story, color: Color32, hint: &str, all: &mut bool) {
    let t = cx.theme;
    ui.label(widgets::title(tr("In the story"), 17.0, t.text));
    if story.seen.is_empty() {
        ui.label(widgets::text(hint, 13.0, 400.0, t.muted));
        return;
    }
    let pov = story.seen.iter().filter(|s| s.pov).count();
    let (scenes, words) = (story.seen.len(), story.words);
    let mut figures =
        vec![(scenes, count!(scenes, "scene##below a large number", "scenes##below a large number"))];
    if pov > 0 {
        let what = count!(
            pov,
            "as point of view##below a large number of scenes",
            "as point of view##below a large number of scenes"
        );
        figures.push((pov, what));
    }
    figures.push((words, volume::unit(cx.book.language, words)));
    let wide = |s: RichText| widgets::line(ui, s, f32::INFINITY).size().x.ceil() + 1.0;
    let label = |s: &str| wide(widgets::text(s, 11.5, 450.0, t.muted));
    let number = |n| wide(widgets::title(widgets::number(n), 22.0, t.text));
    let (count, room) = (figures.len() as f32, ui.available_width());
    let full: f32 = figures.iter().map(|f| label(&f.1).max(number(f.0))).sum();
    // Long words go into a second line where there is no room for all, but are never broken.
    let words = |s: &str| s.split_whitespace().map(label).fold(0.0, f32::max);
    let least: Vec<f32> = figures.iter().map(|f| words(&f.1).max(number(f.0))).collect();
    let tight = full + 26.0 * (count - 1.0) > room;
    let gap = if tight { 14.0 } else { 26.0 };
    let spare = ((room - gap * (count - 1.0) - least.iter().sum::<f32>()) / count).max(0.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for ((number, what), least) in figures.iter().zip(least) {
            figure(ui, &t, *number, what, if tight { least + spare } else { f32::INFINITY });
        }
    });
    ui.add_space(4.0);
    strip(ui, cx, story, color);
    let long = story.seen.len() > FEW + 2;
    if let ([first, .., last], true) = (&story.seen[..], long) {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.spacing_mut().interact_size.y = 24.0;
        let ends = [(tr("First##scene"), first), (tr("Last##scene"), last)];
        let label = |ui: &Ui, s: &str| widgets::line(ui, widgets::text(s, 12.0, 450.0, t.muted), 80.0);
        let width = ends.iter().map(|e| label(ui, e.0).size().x.ceil() + 6.0).fold(34.0, f32::max);
        for (what, seen) in ends {
            ui.horizontal(|ui| {
                let label = label(ui, what);
                let (rect, _) = ui.allocate_exact_size(vec2(width, 22.0), Sense::hover());
                widgets::paint_line(ui, rect.left(), rect.center().y, label);
                let name = widgets::text(scene_name(cx.book, seen.scene), 13.0, 500.0, t.text);
                let r = ui.add(Label::new(name).truncate().sense(Sense::click()));
                let r = r.on_hover_cursor(CursorIcon::PointingHand);
                r.widget_info(|| {
                    let label =
                        tr!("{label}: {value}", label = what, value = scene_name(cx.book, seen.scene));
                    WidgetInfo::labeled(Role::Link, true, label)
                });
                if r.hovered() {
                    ui.painter().hline(r.rect.x_range(), r.rect.bottom(), Stroke::new(1.0, t.accent));
                }
                if r.clicked() {
                    cx.commands.push(Command::Write(seen.scene));
                }
            });
        }
    }
    ui.add_space(8.0);

    let few = !*all && long;
    let shown = if few { &story.seen[..FEW] } else { &story.seen[..] };
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut chapter = "";
        let mut book = None;
        for s in shown {
            if story.book_at(s.at) != book {
                book = story.book_at(s.at);
                chapter = "";
                if let Some(b) = book.map(|b| &story.books[b]) {
                    book_line(ui, &t, b);
                }
            }
            if s.chapter != chapter {
                chapter = &s.chapter;
                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
                if ui.is_rect_visible(rect) {
                    let line = widgets::text(chapter, 12.0, 600.0, t.muted);
                    let line = widgets::line(ui, line, rect.width());
                    widgets::paint_line(ui, rect.left(), rect.center().y + 2.0, line);
                }
            }
            scene_row(ui, cx, s);
        }
    });
    if long {
        let label = if few {
            count!(story.seen.len(), "Show {n} scene", "Show all {n} scenes")
        } else {
            tr("Show fewer##scenes").into()
        };
        let icon = if few { icons::CHEVRON_DOWN } else { icons::CHEVRON_UP };
        if widgets::quiet(ui, &t, icon, &label).clicked() {
            *all = few;
        }
    }
}

/// The name of a book above its scenes.
fn book_line(ui: &mut Ui, t: &Theme, book: &Shelf) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let y = rect.center().y + 3.0;
    ui.painter().text(
        pos2(rect.left(), y),
        Align2::LEFT_CENTER,
        icons::BOOK_OPEN,
        FontId::proportional(13.0),
        t.tint(book.color),
    );
    let line = widgets::text(&book.title, 12.5, 600.0, t.tint(book.color));
    let line = widgets::line(ui, line, rect.width() - 18.0);
    widgets::paint_line(ui, rect.left() + 18.0, y, line);
}

fn scene_row(ui: &mut Ui, cx: &mut Cx, s: &Seen) {
    let t = cx.theme;
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let Some(node) = cx.book.get(s.scene) else { return };
    let name = scene_name(cx.book, s.scene);
    r.widget_info(|| WidgetInfo::labeled(Role::Link, true, name));
    if r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect.expand2(vec2(8.0, 0.0)), 7.0, t.hover);
    }
    let y = rect.center().y;
    widgets::status_dot(ui.painter(), &t, pos2(rect.left() + 5.0, y), node.status);
    let mut right = rect.right();
    if s.pov {
        let at = pos2(right - 8.0, y);
        ui.painter().text(at, Align2::CENTER_CENTER, icons::EYE, FontId::proportional(13.5), t.accent);
        let eye = Rect::from_center_size(at, vec2(24.0, 24.0));
        let eye = ui.interact(eye, r.id.with("pov"), Sense::hover());
        eye.widget_info(|| {
            WidgetInfo::labeled(
                Role::Image,
                true,
                tr!("{label}: {value}", label = tr("Point of view"), value = name),
            )
        });
        eye.on_hover_text(tr("Told from this point of view"));
        right -= 26.0;
    }
    let left = rect.left() + 18.0;
    let line = widgets::line(ui, widgets::text(name, 13.0, 450.0, t.text), right - left);
    widgets::paint_line(ui, left, y, line);
    let mut r = r.on_hover_cursor(CursorIcon::PointingHand);
    if !node.synopsis.is_empty() {
        r = r.on_hover_text(&node.synopsis);
    }
    if r.clicked() {
        cx.commands.push(Command::Write(s.scene));
    }
}

/// The whole story as a row of marks, tall where this one appears, over the books of the series.
fn strip(ui: &mut Ui, cx: &mut Cx, story: &Story, color: Color32) {
    let t = cx.theme;
    let below = if story.books.is_empty() { 0.0 } else { 20.0 };
    let size = vec2(ui.available_width(), 30.0 + below);
    let (rect, r) = ui.allocate_exact_size(size, Sense::click());
    let count = story.order.len().max(1);
    let step = rect.width() / count as f32;
    // In a short book the marks stand apart instead of growing into blocks.
    let width = if step > 6.0 { (step - 2.0).min(12.0) } else { step.max(1.0) };
    let middle = |at: usize| rect.left() + step * (at as f32 + 0.5);
    let base = rect.bottom() - 2.0 - below;
    let line = Rect::from_min_max(pos2(rect.left(), base - 3.0), pos2(rect.right(), base));
    if story.books.is_empty() {
        ui.painter().rect_filled(line, 1.5, t.line);
    }
    for (i, b) in story.books.iter().enumerate() {
        let until = story.books.get(i + 1).map_or(count, |b| b.from);
        let x = |at: usize| rect.left() + step * at as f32;
        let part = Rect::from_x_y_ranges(x(b.from)..=x(until) - 2.0, line.y_range());
        ui.painter().rect_filled(part, 1.5, t.tint(b.color).gamma_multiply(0.45));
        let whole = widgets::line(ui, widgets::text(&b.title, 11.0, 500.0, t.muted), f32::INFINITY);
        let name = if whole.size().x < part.width() - 4.0 { &b.title } else { &b.number };
        let name = widgets::line(ui, widgets::text(name, 11.0, 500.0, t.muted), part.width().max(0.0));
        widgets::paint_line(ui, part.center().x - name.size().x / 2.0, base + 11.0, name);
    }
    let told = story.seen.iter().any(|s| s.pov);
    for s in &story.seen {
        let height = if s.pov { 25.0 } else { 15.0 };
        let bar = Rect::from_min_size(pos2(middle(s.at) - width / 2.0, base - height), vec2(width, height));
        let radius = (width / 2.0).min(3.0);
        ui.painter().rect_filled(
            bar,
            radius,
            if s.pov || !told { color } else { color.gamma_multiply(0.55) },
        );
    }
    r.widget_info(|| WidgetInfo::labeled(Role::Image, true, tr("Where in the book")));
    let Some(p) = r.hover_pos() else { return };
    let at = ((p.x - rect.left()) / step).max(0.0) as usize;
    let Some(id) = story.order.get(at.min(count - 1)).copied() else { return };
    ui.painter().circle_filled(pos2(middle(at.min(count - 1)), base - 1.5), 3.0, t.text);
    let r = r.on_hover_cursor(CursorIcon::PointingHand);
    let r = r.on_hover_text_at_pointer(scene_name(cx.book, id));
    if r.clicked() {
        cx.commands.push(Command::Write(id));
    }
}

/// Who shares the most scenes with a character, or is seen most in a place or on a plotline.
pub(super) fn company(
    ui: &mut Ui,
    cx: &Cx,
    story: &Story,
    pictures: &mut Pictures,
    head: &str,
) -> Option<Act> {
    let t = cx.theme;
    let mut act = None;
    ui.label(widgets::title(head, 17.0, t.text));
    ui.spacing_mut().item_spacing.y = 0.0;
    for (id, n) in story.company.iter().take(5) {
        act = person(ui, cx, pictures, *id, &scene_count(*n), "").or(act);
    }
    act
}

fn person(ui: &mut Ui, cx: &Cx, pictures: &mut Pictures, id: SheetId, more: &str, icon: &str) -> Option<Act> {
    let t = cx.theme;
    let sheet = cx.book.sheets.get(&id)?;
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    let name = Item::Sheet(id).name(cx.book);
    r.widget_info(|| WidgetInfo::labeled(Role::Link, true, format!("{name}, {more}")));
    if r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect.expand2(vec2(8.0, 0.0)), 8.0, t.hover);
    }
    let y = rect.center().y;
    let photo = Rect::from_center_size(pos2(rect.left() + 14.0, y), vec2(28.0, 28.0));
    pictures.paint(ui, cx, sheet, photo, 14.0);
    let more = if icon.is_empty() { more.to_owned() } else { format!("{icon}  {more}") };
    let more = widgets::line(ui, widgets::text(more, 12.0, 450.0, t.muted), rect.width() * 0.45);
    let right = rect.right() - more.size().x;
    widgets::paint_line(ui, right, y, more);
    let left = photo.right() + 10.0;
    let line = widgets::line(ui, widgets::text(name, 13.0, 500.0, t.text), right - left - 10.0);
    widgets::paint_line(ui, left, y, line);
    r.on_hover_cursor(CursorIcon::PointingHand).clicked().then_some(Act::Select(Item::Sheet(id)))
}

fn bond(b: &Bond) -> (&'static str, &str) {
    let (icon, name) = match b.kind {
        RelationKind::Family => (icons::HOUSE, tr("Family##kind of relation")),
        RelationKind::Love => (icons::HEART, tr("Love##kind of relation")),
        RelationKind::Friend => (icons::HANDSHAKE, tr("Friend##kind of relation")),
        RelationKind::Rival => (icons::SWORDS, tr("Rival##kind of relation")),
        RelationKind::Command if b.incoming => (icons::CROWN, tr("Gives the orders")),
        RelationKind::Command => (icons::CROWN, tr("Takes the orders")),
        RelationKind::Other => (icons::LINK_2, tr("Connected##some relation")),
    };
    (icon, if b.label.is_empty() { name } else { &b.label })
}

/// The lines of the relations chart that touch this character.
pub(super) fn relations(ui: &mut Ui, cx: &mut Cx, story: &Story, pictures: &mut Pictures) -> Option<Act> {
    let t = cx.theme;
    let mut act = None;
    ui.label(widgets::title(tr("Relations##between characters"), 17.0, t.text));
    if story.bonds.is_empty() {
        let body = tr("Family, friends and rivals you draw on the relations chart are listed here.");
        ui.label(widgets::text(body, 13.0, 400.0, t.muted));
    }
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for b in &story.bonds {
            let (icon, words) = bond(b);
            act = person(ui, cx, pictures, b.with, words, icon).or(act);
        }
    });
    outdent(ui, 12.0, Layout::left_to_right(Align::Center), |ui| {
        if widgets::quiet(ui, &t, icons::WAYPOINTS, tr("Open the chart")).clicked() {
            cx.nav.view = View::Relations;
        }
    });
    act
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;

    fn named(b: &Book, name: &str) -> SheetId {
        *b.sheets.iter().find(|(_, s)| s.name == name).unwrap().0
    }

    #[test]
    fn a_character_with_scenes_company_and_relations() {
        let b = sample::book();
        let ela = named(&b, "Ela Tuna");
        let s = Story::of(&b, &mut Counts::default(), Item::Sheet(ela));
        let scenes = b.scenes();
        let seen: Vec<_> = s.seen.iter().map(|s| s.scene).collect();
        assert_eq!(seen, [0, 1, 2, 4, 6, 7].map(|i| scenes[i]), "in reading order");
        assert_eq!(s.seen.iter().filter(|s| s.pov).count(), 5);
        assert_eq!(
            (s.seen[0].chapter.as_str(), s.seen[3].chapter.as_str()),
            ("1 · The Letter", "3 · The Crossing")
        );
        let words: usize = seen.iter().map(|id| b.node(*id).text.word_count()).sum();
        assert_eq!(s.words, words);
        let company: Vec<_> = s.company.iter().map(|(id, n)| (b.sheets[id].name.as_str(), *n)).collect();
        assert_eq!(company, [("İlyas", 3), ("Suna Tuna", 3), ("Dr Holt", 1)]);
        let bonds: Vec<_> = s.bonds.iter().map(|b| (b.label.as_str(), b.incoming)).collect();
        assert_eq!(
            bonds,
            [("wants the map", true), ("trust", false), ("sisters", false), ("not speaking", true)]
        );
        assert!(s.books.is_empty(), "one book needs no name");
    }

    #[test]
    fn a_series_is_shown_book_by_book() {
        let mut b = sample::series();
        let ela = named(&b, "Ela Tuna");
        let of = |b: &Book| Story::of(b, &mut Counts::default(), Item::Sheet(ela));
        let s = of(&b);
        let from: Vec<_> = s.books.iter().map(|b| b.from).collect();
        let first = |v: &NodeId| s.order.iter().position(|id| b.scenes_in(*v).first() == Some(id)).unwrap();
        assert_eq!(from, b.volumes().iter().map(first).collect::<Vec<_>>());
        assert_eq!((s.book_at(from[1] - 1), s.book_at(from[1])), (Some(0), Some(1)));
        for id in b.scenes_in(b.volumes()[1]) {
            b.trash_node(id);
        }
        assert_eq!(of(&b).books.len(), 2, "a book without scenes has no place on the line");
    }

    #[test]
    fn places_plotlines_and_labels_have_scenes_too() {
        let mut b = sample::book();
        let find = |item| Story::of(&b, &mut Counts::default(), item).seen.len();
        assert_eq!(find(Item::Sheet(named(&sample::book(), "Open sea"))), 3);
        assert_eq!(find(Item::Plotline(*sample::book().plotlines.keys().next().unwrap())), 5);
        let clue = *b.labels.keys().next().unwrap();
        let ela = named(&b, "Ela Tuna");
        b.sheet_mut(ela).unwrap().labels.insert(clue);
        let s = Story::of(&b, &mut Counts::default(), Item::Label(clue));
        assert_eq!((s.seen.len(), s.sheets), (2, vec![ela]));
    }

    #[test]
    fn deleted_scenes_and_sheets_do_not_count() {
        let mut b = sample::book();
        let ela = named(&b, "Ela Tuna");
        let holt = named(&b, "Dr Holt");
        let first = b.scenes()[0];
        b.trash_node(first);
        b.sheets.remove(&holt);
        let s = Story::of(&b, &mut Counts::default(), Item::Sheet(ela));
        assert_eq!((s.seen.len(), s.company.len(), s.bonds.len()), (5, 2, 3));
    }
}
