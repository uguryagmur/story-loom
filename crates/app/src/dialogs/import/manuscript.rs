//! What was found in a manuscript, and the small repairs before it goes into the book.

use super::{Added, count, footer};
use crate::{cx::Cx, i18n::tr, icons, theme::Theme, theme::serif, widgets};
use eframe::egui::{Layout as Flow, *};
use loom_core::{Book, Node, NodeId, NodeKind, Para, ParaKind, Text};
use loom_io::import::{Chapter, Manuscript};
use std::{collections::BTreeSet, sync::Arc};

const ROW: f32 = 32.0;

pub struct Plan {
    /// As it was read, to start over.
    read: Manuscript,
    title: String,
    author: String,
    chapters: Vec<Item>,
    changed: bool,
    /// The lines of the list; empty after a change.
    rows: Vec<Row>,
    rename: Option<Rename>,
}

struct Item {
    part: Option<String>,
    title: String,
    scenes: Vec<Piece>,
    keep: bool,
}
struct Piece {
    text: Text,
    words: usize,
    /// The first words.
    start: String,
}

enum Row {
    Part(usize),
    /// With "Chapter 3", if it counts.
    Chapter(usize, Option<String>),
    Scene(usize, usize),
}

struct Rename {
    item: usize,
    part: bool,
    value: String,
    fresh: bool,
}

#[derive(Clone, Copy)]
enum Act {
    Rename { item: usize, part: bool },
    Join(usize),
    Keep(usize),
}

impl Piece {
    fn new(text: Text) -> Self {
        let first = text.paras().iter().find(|p| !p.text.trim().is_empty());
        let start = match first {
            Some(p) => p.text.trim().chars().take(140).collect(),
            None if text.paras().iter().any(|p| matches!(p.kind, ParaKind::Image(_))) => tr("Picture").into(),
            None => tr("Empty").into(),
        };
        Self { words: text.word_count(), text, start }
    }
}

fn items(m: &Manuscript) -> Vec<Item> {
    let item = |c: &Chapter| Item {
        part: c.part.clone(),
        title: c.title.clone(),
        scenes: c.scenes.iter().cloned().map(Piece::new).collect(),
        keep: true,
    };
    m.chapters.iter().map(item).collect()
}

impl Plan {
    pub fn new(read: Manuscript) -> Self {
        Self {
            title: read.title.clone(),
            author: read.author.clone(),
            chapters: items(&read),
            read,
            changed: false,
            rows: vec![],
            rename: None,
        }
    }

    // --- repairs ---------------------------------------------------------------------------

    /// A part starts here, or one of the two is left out: then there is nothing to join.
    fn can_join(&self, i: usize) -> bool {
        i > 0 && self.chapters[i].part.is_none() && self.chapters[i].keep && self.chapters[i - 1].keep
    }
    /// The scenes go to the chapter before. The title stays as a heading in the text, because
    /// it may be a line of the story that only looked like a title.
    fn join(&mut self, i: usize) {
        if !self.can_join(i) {
            return;
        }
        let mut item = self.chapters.remove(i);
        if !item.title.trim().is_empty() {
            let heading = Arc::new(Para::of(ParaKind::Heading(1), item.title));
            let rest = item.scenes.first().map_or(&[][..], |s| s.text.paras());
            let text: Vec<Arc<Para>> = [&[heading], rest].concat();
            let first = Piece::new(text.into());
            match item.scenes.first_mut() {
                Some(scene) => *scene = first,
                None => item.scenes.push(first),
            }
        }
        self.chapters[i - 1].scenes.append(&mut item.scenes);
        self.touch();
    }
    fn touch(&mut self) {
        self.changed = true;
        self.rows.clear();
    }
    fn act(&mut self, act: Act) {
        match act {
            Act::Rename { item, part } => {
                let c = &self.chapters[item];
                let value = if part { c.part.clone().unwrap_or_default() } else { c.title.clone() };
                self.rename = Some(Rename { item, part, value, fresh: true });
            }
            Act::Join(i) => self.join(i),
            Act::Keep(i) => {
                self.chapters[i].keep = !self.chapters[i].keep;
                self.touch();
            }
        }
    }
    fn start_over(&mut self) {
        *self = Self::new(std::mem::take(&mut self.read));
    }
    /// Escape ends the input of a title and not the whole dialog.
    pub fn escape(&mut self) -> bool {
        self.rename.take().is_some()
    }

    fn kept(&self) -> impl Iterator<Item = &Item> {
        self.chapters.iter().filter(|c| c.keep)
    }

    // --- into the book ---------------------------------------------------------------------

    fn manuscript(&self) -> Manuscript {
        let mut out = Manuscript {
            title: self.title.trim().into(),
            author: self.author.trim().into(),
            images: self.read.images.clone(),
            comments: self.read.comments.clone(),
            ..Manuscript::default()
        };
        let mut part = None;
        for c in &self.chapters {
            // A part begins with its first chapter that is not left out.
            part = c.part.clone().or(part);
            if c.keep {
                out.chapters.push(Chapter {
                    part: part.take(),
                    title: c.title.trim().into(),
                    scenes: c.scenes.iter().map(|s| s.text.clone()).collect(),
                });
            }
        }
        out
    }

    /// Adds everything to the book in one step.
    pub fn apply(&self, cx: &mut Cx) -> Added {
        let new = self.manuscript();
        let scenes = new.chapters.iter().map(|c| c.scenes.len()).sum();
        let parts = new.chapters.iter().filter(|c| c.part.is_some()).count();
        let (chapters, words) =
            (new.chapters.len(), self.kept().flat_map(|c| &c.scenes).map(|s| s.words).sum());
        let volume = cx.volume();
        let nodes = cx.edit("import", |b| {
            let nodes = new.add_to_book(b, volume);
            if self.chapters.iter().any(|c| !c.keep) {
                drop_unused(b, &nodes, self.read.images.len(), self.read.comments.len());
            }
            nodes
        });
        let first =
            nodes.iter().find_map(|id| cx.book.scenes_in(*id).first().copied()).or(nodes.first().copied());
        Added { parts, chapters, scenes, words, first_node: first, ..Added::default() }
    }

    // --- the preview -----------------------------------------------------------------------

    /// Returns whether she wants to import it, or to go back.
    pub fn ui(&mut self, ui: &mut Ui, cx: &Cx, height: f32) -> Option<bool> {
        let t = cx.theme;
        let bottom = ui.cursor().top() + height;
        let fills = is_empty(cx.book);
        if fills {
            ui.columns(2, |ui| {
                // What the book is called already stays if nothing else is written here.
                let or = |own: &'_ str, hint| if own.is_empty() { hint } else { own.to_owned() };
                let info = &cx.book.volume(cx.book.first()).info;
                let title = or(&info.title, tr("Untitled book").into());
                let author = or(&info.author, tr("Your name").into());
                let fields =
                    [(tr("Title"), &title, &mut self.title), (tr("Author"), &author, &mut self.author)];
                for (ui, (name, hint, value)) in ui.iter_mut().zip(fields) {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.label(widgets::text(name, 11.5, 600.0, t.muted));
                    widgets::field(ui, name, hint, value);
                }
            });
        }
        self.facts(ui, cx.book, &t, fills);
        self.notes(ui, &t);
        if self.rows.is_empty() {
            self.rows = rows(&self.chapters, cx.book, fills);
        }
        let list = (bottom - ui.cursor().top() - super::FOOTER - 8.0).max(ROW * 2.0);
        let mut act = None;
        let frame = Frame::new().fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(10);
        frame.inner_margin(6).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            let rows = std::mem::take(&mut self.rows);
            let area = ScrollArea::vertical().max_height(list - 12.0).min_scrolled_height(list - 12.0);
            area.auto_shrink([false, false]).show_rows(ui, ROW, rows.len(), |ui, range| {
                for row in &rows[range] {
                    if let Some(a) = self.row(ui, &t, row) {
                        act = Some(a);
                    }
                }
            });
            self.rows = rows;
        });
        if let Some(act) = act {
            self.act(act);
        }

        let mut out = None;
        let any = self.kept().next().is_some();
        footer(ui, |ui| {
            ui.add_enabled_ui(any, |ui| {
                if widgets::primary(ui, &t, icons::IMPORT, tr("Import")).clicked() {
                    out = Some(true);
                }
            });
            if widgets::secondary(ui, &t, "", tr("Choose another file")).clicked() {
                out = Some(false);
            }
            if self.changed {
                ui.with_layout(Flow::left_to_right(Align::Max), |ui| {
                    if widgets::quiet(ui, &t, icons::ROTATE_CCW, tr("Undo my changes here")).clicked() {
                        self.start_over();
                    }
                });
            }
        });
        out
    }

    /// How much there is, and where it will go.
    fn facts(&self, ui: &mut Ui, book: &Book, t: &Theme, fills: bool) {
        let parts = self.manuscript_parts();
        let mut facts = vec![
            count(self.kept().flat_map(|c| &c.scenes).map(|s| s.words).sum(), tr("word"), tr("words")),
            count(self.kept().count(), tr("chapter"), tr("chapters")),
            count(self.kept().map(|c| c.scenes.len()).sum(), tr("scene"), tr("scenes")),
        ];
        if parts > 0 {
            facts.insert(1, count(parts, tr("part"), tr("parts")));
        }
        ui.label(widgets::text(facts.join("  ·  "), 14.0, 600.0, t.text));
        let there = book.walk().iter().filter(|(_, id)| book.node(*id).kind == NodeKind::Chapter).count();
        let place: String = match (fills, there) {
            (true, _) => tr("Your book is still empty, so this becomes the book.").into(),
            (false, 0) => tr("It goes after what is already in your book.").into(),
            (false, 1) => tr("It goes after the chapter that is already in your book.").into(),
            (false, n) => {
                format!("{} {n} {}", tr("It goes after the"), tr("chapters that are already in your book."))
            }
        };
        ui.add(Label::new(widgets::text(place, 13.0, 400.0, t.muted)).wrap());
    }
    fn manuscript_parts(&self) -> usize {
        let mut waits = false;
        let mut n = 0;
        for c in &self.chapters {
            waits |= c.part.is_some();
            n += usize::from(waits && c.keep);
            waits &= !c.keep;
        }
        n
    }

    fn notes(&self, ui: &mut Ui, t: &Theme) {
        if self.read.notes.is_empty() {
            return;
        }
        ScrollArea::vertical().id_salt("notes").max_height(58.0).auto_shrink([false, true]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            for note in &self.read.notes {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    ui.label(widgets::text(icons::INFO, 13.0, 400.0, t.accent));
                    ui.add(Label::new(widgets::text(note, 12.5, 400.0, t.muted)).wrap());
                });
            }
        });
    }

    fn row(&mut self, ui: &mut Ui, t: &Theme, row: &Row) -> Option<Act> {
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
        let y = rect.center().y;
        let (item, part) = match row {
            Row::Part(i) => (*i, true),
            Row::Chapter(i, _) => (*i, false),
            Row::Scene(i, s) => {
                let c = &self.chapters[*i];
                let scene = &c.scenes[*s];
                let color = if c.keep { t.muted } else { t.faint };
                let words = widgets::text(widgets::number(scene.words), 11.5, 400.0, t.faint);
                let words = widgets::line(ui, words, 80.0);
                let end = rect.right() - 12.0;
                let room = end - words.size().x - 16.0 - rect.left() - 44.0;
                widgets::paint_line(ui, end - words.size().x, y, words);
                let start = RichText::new(&scene.start).font(FontId::new(13.5, serif())).color(color);
                widgets::paint_line(ui, rect.left() + 44.0, y, widgets::line(ui, start, room));
                ui.painter().circle_filled(pos2(rect.left() + 32.0, y), 2.0, t.faint);
                return None;
            }
        };
        if r.hovered() {
            ui.painter().rect_filled(rect, 7.0, t.hover);
        }
        let mut act = None;
        let left = rect.left() + if part { 8.0 } else { 14.0 };
        let buttons = Rect::from_min_max(pos2(rect.right() - 104.0, rect.top()), rect.right_bottom());
        if self.rename.as_ref().is_some_and(|n| n.item == item && n.part == part) {
            let place = Rect::from_min_max(pos2(left - 6.0, rect.top()), pos2(buttons.left(), rect.bottom()));
            self.rename(&mut ui.new_child(UiBuilder::new().max_rect(place)));
            return None;
        }
        let c = &self.chapters[item];
        let name = if part { c.part.clone().unwrap_or_default() } else { c.title.clone() };
        let color = if c.keep || part { t.text } else { t.faint };
        let mut x = left;
        let number = match row {
            Row::Part(_) => Some(tr("Part").to_owned()),
            Row::Chapter(_, number) => number.clone(),
            Row::Scene(..) => None,
        };
        let shown = match (&number, name.is_empty()) {
            (Some(n), true) => n.clone(),
            (None, true) => tr("Chapter without a title").into(),
            _ => name,
        };
        if let Some(n) = number.filter(|n| *n != shown) {
            let color = if part { t.accent } else { t.muted };
            x = widgets::paint_line(ui, x, y, widgets::line(ui, widgets::text(n, 12.0, 500.0, color), 100.0));
            x += 10.0;
        }
        let title = if part {
            widgets::title(&shown, 15.5, color)
        } else {
            widgets::text(&shown, 13.5, 600.0, color)
        };
        let title = if c.keep || part { title } else { title.strikethrough() };
        widgets::paint_line(ui, x, y, widgets::line(ui, title, buttons.left() - 8.0 - x));
        r.widget_info(|| WidgetInfo::labeled(Role::Row, true, &shown));
        if r.double_clicked() {
            act = Some(Act::Rename { item, part });
        }
        let place = UiBuilder::new().max_rect(buttons).layout(Flow::right_to_left(Align::Center));
        let ui = &mut ui.new_child(place);
        ui.spacing_mut().item_spacing.x = 2.0;
        if !part {
            let (icon, hint) = if c.keep {
                (icons::EYE, tr("Leave this chapter out"))
            } else {
                (icons::EYE_OFF, tr("Take this chapter in again"))
            };
            if widgets::icon_button(ui, t, icon, hint, false).clicked() {
                act = Some(Act::Keep(item));
            }
            ui.add_enabled_ui(self.can_join(item), |ui| {
                let hint = tr("Join with the chapter before");
                if widgets::icon_button(ui, t, icons::ARROW_UP, hint, false).clicked() {
                    act = Some(Act::Join(item));
                }
            });
        }
        if widgets::icon_button(ui, t, icons::PENCIL, tr("Rename"), false).clicked() {
            act = Some(Act::Rename { item, part });
        }
        act
    }

    fn rename(&mut self, ui: &mut Ui) {
        let Some(rename) = &mut self.rename else { return };
        let r = widgets::field(ui, tr("New title"), tr("Without a title"), &mut rename.value);
        if std::mem::take(&mut rename.fresh) {
            r.request_focus();
            return;
        }
        if r.lost_focus() || !r.has_focus() {
            let Some(Rename { item, part, value, .. }) = self.rename.take() else { return };
            let value = value.trim().to_owned();
            let c = &mut self.chapters[item];
            let old = if part { c.part.clone().unwrap_or_default() } else { c.title.clone() };
            if value != old {
                if part {
                    c.part = Some(value);
                } else {
                    c.title = value;
                }
                self.touch();
            }
        }
    }
}

fn rows(chapters: &[Item], book: &Book, fills: bool) -> Vec<Row> {
    // The book decides which chapters count: "Prologue" does not.
    let mut probe = Book::new("", "", book.language);
    let place = probe.children(probe.first())[0];
    let mut counts = |title: &str| {
        probe.node_mut(place).title = title.into();
        probe.is_numbered(place)
    };
    let chapter = |id: &NodeId| book.node(*id).kind == NodeKind::Chapter && book.is_numbered(*id);
    let mut number = if fills { 0 } else { book.walk().iter().filter(|(_, id)| chapter(id)).count() };
    let mut out = vec![];
    for (i, c) in chapters.iter().enumerate() {
        if c.part.is_some() {
            out.push(Row::Part(i));
        }
        let label = (c.keep && counts(&c.title)).then(|| {
            number += 1;
            format!("{} {number}", tr("Chapter"))
        });
        out.push(Row::Chapter(i, label));
        if c.keep {
            out.extend((0..c.scenes.len()).map(|s| Row::Scene(i, s)));
        }
    }
    out
}

/// Whether nothing was written yet. The import then takes the place of the blank chapter.
fn is_empty(book: &Book) -> bool {
    book.walk().iter().all(|(_, id)| {
        let n = book.node(*id);
        *n == Node { kind: n.kind, children: n.children.clone(), ..Node::default() }
    })
}

/// Removes the newest pictures and comments that no text of these branches uses: they belong
/// to chapters that were left out.
fn drop_unused(book: &mut Book, nodes: &[NodeId], images: usize, comments: usize) {
    let (mut pictures, mut notes) = (BTreeSet::new(), BTreeSet::new());
    for scene in nodes.iter().flat_map(|id| book.scenes_in(*id)) {
        for p in book.node(scene).text.paras() {
            if let ParaKind::Image(id) = p.kind {
                pictures.insert(id);
            }
            notes.extend(p.marks.iter().filter_map(|m| m.format.comment));
        }
    }
    let new: Vec<_> = book.assets.keys().rev().take(images).copied().collect();
    new.iter().filter(|id| !pictures.contains(id)).for_each(|id| _ = book.assets.remove(id));
    let new: Vec<_> = book.comments.keys().rev().take(comments).copied().collect();
    new.iter().filter(|id| !notes.contains(id)).for_each(|id| _ = book.comments.remove(id));
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{AssetId, CommentId, Format, Language};
    use loom_io::import::Image;

    fn plan() -> Plan {
        let chapter = |part: Option<&str>, title: &str, text: Text| Chapter {
            part: part.map(Into::into),
            title: title.into(),
            scenes: vec![text],
        };
        let mut words = Para::default();
        words.push("Not.", Format { comment: Some(CommentId(0)), ..Format::default() });
        Plan::new(Manuscript {
            chapters: vec![
                chapter(None, "Prolog", "Bir.".into()),
                chapter(Some("I"), "Işık", vec![words, Para::of(ParaKind::Image(AssetId(0)), "")].into()),
                chapter(None, "", "Üç.".into()),
                chapter(None, "SON SÖZ MÜ", "Dört.".into()),
            ],
            images: vec![Image { name: "a".into(), mime: "image/png".into(), bytes: vec![1].into() }],
            comments: vec!["?".into()],
            ..Manuscript::default()
        })
    }
    fn into_book(plan: &Plan) -> Book {
        let mut b = Book::new("", "", Language::Turkish);
        let first = b.first();
        let nodes = plan.manuscript().add_to_book(&mut b, first);
        drop_unused(&mut b, &nodes, 1, 1);
        b.check();
        b
    }
    fn titles(b: &Book) -> Vec<String> {
        let title = |(depth, id): (usize, NodeId)| format!("{}{}", "-".repeat(depth), b.node(id).title);
        b.outline().into_iter().filter(|n| b.node(n.1).kind != NodeKind::Scene).map(title).collect()
    }

    #[test]
    fn joining_keeps_every_word() {
        let mut p = plan();
        p.join(0);
        p.join(1);
        assert_eq!(p.chapters.len(), 4, "not over the start of a part");
        p.join(3);
        p.join(2);
        let b = into_book(&p);
        assert_eq!(titles(&b), ["Prolog", "I", "-Işık"]);
        let last = &b.node(b.scenes()[3]).text;
        assert_eq!((last.plain().as_str(), last.para(0).kind), ("SON SÖZ MÜ\nDört.", ParaKind::Heading(1)));
        assert_eq!((b.assets.len(), b.comments.len()), (1, 1));
        p.start_over();
        assert!(p.chapters.len() == 4 && !p.changed);
    }

    #[test]
    fn a_part_starts_with_the_first_chapter_that_stays() {
        let mut p = plan();
        p.act(Act::Keep(1));
        assert!(!p.can_join(2));
        assert_eq!(p.manuscript_parts(), 1);
        let b = into_book(&p);
        assert_eq!(titles(&b), ["Prolog", "I", "-", "-SON SÖZ MÜ"]);
        assert!(b.assets.is_empty() && b.comments.is_empty(), "nothing of the left out chapter");
        p.act(Act::Keep(2));
        p.act(Act::Keep(3));
        assert_eq!(p.manuscript_parts(), 0);
        assert_eq!(titles(&into_book(&p)), ["Prolog"]);
    }

    #[test]
    fn numbers_go_on_from_the_book() {
        let mut b = Book::new("", "", Language::Turkish);
        let numbers = |b: &Book, fills| -> Vec<Option<String>> {
            let label = |r| if let Row::Chapter(_, n) = r { Some(n) } else { None };
            rows(&plan().chapters, b, fills).into_iter().filter_map(label).collect()
        };
        let named = |n: usize| Some(format!("Chapter {n}"));
        assert!(is_empty(&b));
        assert_eq!(numbers(&b, true), [None, named(1), named(2), named(3)]);
        let first = b.scenes()[0];
        b.node_mut(first).synopsis = "Bir plan".into();
        assert!(!is_empty(&b));
        assert_eq!(numbers(&b, false)[1], named(2));
    }
}
