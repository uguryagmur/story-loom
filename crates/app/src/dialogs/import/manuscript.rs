//! What was found in a manuscript, and the small repairs before it goes into the book.

pub mod came;
mod list;

use super::{Added, footer, main_button};
use crate::{
    cx::Cx,
    i18n::{count, tr},
    icons,
    theme::Theme,
    tree,
    views::publish::books,
    views::write::volume::length,
    widgets,
};
use came::Came;
use eframe::egui::{Layout as Flow, *};
use list::rows;
use loom_core::{Book, Language, NOTE, Node, NodeId, NodeKind, Para, ParaKind, Text};
use loom_io::import::{Chapter, Manuscript};
use std::{collections::BTreeSet, sync::Arc};

const ROW: f32 = 32.0;

pub struct Plan {
    /// As it was read, to start over.
    read: Manuscript,
    /// The name of the file, for a book without a title.
    file: String,
    /// It becomes the next book of the series and does not go into the current one.
    next: bool,
    pub title: String,
    author: String,
    chapters: Vec<Item>,
    pub came: Came,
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
        let first = text.paras().iter().find_map(|p| {
            let mut words = p.text.replace(NOTE, "");
            if p.table.is_some() {
                words = p.readable().into_iter().find(|l| !l.trim().is_empty())?;
            }
            Some(words).filter(|w| !w.trim().is_empty())
        });
        let start = match first {
            Some(words) => words.trim().chars().take(140).collect(),
            None if text.paras().iter().any(|p| matches!(p.kind, ParaKind::Image(_))) => {
                tr("Picture##a scene that begins with one").into()
            }
            None => tr("Empty##a scene").into(),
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
    pub fn new(read: Manuscript, file: &str) -> Self {
        let chapters = items(&read);
        Self {
            file: file.trim().into(),
            next: false,
            title: read.title.clone(),
            author: read.author.clone(),
            came: Came::count(chapters.iter(), &read.comments),
            chapters,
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
        self.came = Came::count(self.kept(), &self.read.comments);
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
        let next = self.next;
        *self = Self::new(std::mem::take(&mut self.read), &self.file);
        self.next = next;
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

    /// What the book is called if nothing else is written: the title of the text or the file.
    pub fn stand_in(&self) -> &str {
        let title = self.read.title.trim();
        if title.is_empty() { &self.file } else { title }
    }

    /// Adds everything to a book of the project, or as a new one at the end of the series.
    pub fn add_to(&self, b: &mut Book, volume: Option<NodeId>) -> Added {
        let mut new = self.manuscript();
        let scenes = new.chapters.iter().map(|c| c.scenes.len()).sum();
        let parts = new.chapters.iter().filter(|c| c.part.is_some()).count();
        let (chapters, words) = (new.chapters.len(), self.words());
        let volume = volume.unwrap_or_else(|| {
            if new.title.is_empty() {
                new.title = self.stand_in().into();
            }
            b.add_volume(usize::MAX, &new.title)
        });
        let nodes = new.add_to_book(b, volume);
        if self.chapters.iter().any(|c| !c.keep) {
            drop_unused(b, &nodes, self.read.images.len(), self.read.comments.len());
        }
        let first = nodes.iter().find_map(|id| b.scenes_in(*id).first().copied()).or(nodes.first().copied());
        Added { parts, chapters, scenes, words, first_node: first, ..Added::default() }
    }

    /// Adds everything to the project in one step.
    pub fn apply(&self, cx: &mut Cx) -> Added {
        let now = cx.volume();
        let volume = (!self.next).then_some(now);
        let added = cx.edit("import", |b| self.add_to(b, volume));
        if self.next
            && let Some(new) = cx.book.volumes().last()
        {
            cx.open_volume(*new);
        }
        Added { books: usize::from(self.next), ..added }
    }

    pub fn words(&self) -> usize {
        self.kept().flat_map(|c| &c.scenes).map(|s| s.words).sum()
    }
    /// "61,204 words · 24 chapters · 60 scenes"
    pub fn size(&self, language: Language) -> String {
        let parts = self.manuscript_parts();
        let mut facts = vec![
            length(language, self.words()),
            count!(self.kept().count(), "{n} chapter", "{n} chapters"),
            count!(self.kept().map(|c| c.scenes.len()).sum(), "{n} scene", "{n} scenes"),
        ];
        if parts > 0 {
            facts.insert(1, count!(parts, "{n} part##of a book", "{n} parts##of a book"));
        }
        facts.join("  ·  ")
    }

    // --- the preview -----------------------------------------------------------------------

    /// Returns whether she wants to import it, or to go back.
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, height: f32) -> Option<bool> {
        let t = cx.theme;
        let bottom = ui.cursor().top() + height;
        self.place(ui, cx);
        let volume = cx.volume();
        let fills = self.next || is_empty(cx.book, volume);
        if fills {
            ui.columns(2, |ui| {
                // What the book is called already stays if nothing else is written here.
                let info = &cx.book.volume(volume).info;
                let title = match (self.next, info.title.as_str()) {
                    (true, _) => self.stand_in().to_owned(),
                    (false, "") => tr("Untitled book").into(),
                    (false, own) => own.into(),
                };
                let author =
                    if info.author.is_empty() { tr("Your name").into() } else { info.author.clone() };
                let fields =
                    [(tr("Title"), &title, &mut self.title), (tr("Author"), &author, &mut self.author)];
                for (ui, (name, hint, value)) in ui.iter_mut().zip(fields) {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.label(widgets::text(name, 11.5, 600.0, t.muted));
                    widgets::field(ui, name, hint, value);
                }
            });
        }
        ui.label(widgets::text(self.size(cx.book.language), 14.0, 600.0, t.text));
        self.came.ui(ui, &t);
        let place = self.destination(cx.book, volume, fills);
        ui.add(Label::new(widgets::text(place, 13.0, 400.0, t.muted)).wrap());
        self.notes(ui, &t);
        if self.rows.is_empty() {
            self.rows = rows(&self.chapters, cx.book, (!fills).then_some(volume));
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
                if main_button(ui, &t, icons::IMPORT, tr("Import##verb")).clicked() {
                    out = Some(true);
                }
            });
            if widgets::secondary(ui, &t, "", tr("Choose another file")).clicked() {
                out = Some(false);
            }
            if self.changed {
                ui.with_layout(Flow::left_to_right(Align::Center), |ui| {
                    if widgets::quiet(ui, &t, icons::ROTATE_CCW, tr("Undo my changes here")).clicked() {
                        self.start_over();
                    }
                });
            }
        });
        out
    }

    /// The choice between a book that is there and a new one. A blank project needs none.
    fn place(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let volume = cx.volume();
        if !cx.book.is_series() && is_empty(cx.book, volume) {
            return;
        }
        ui.horizontal(|ui| {
            let next = tr!("As book {n}##of a series", n = cx.book.volumes().len() + 1);
            let choices =
                [(false, icons::BOOK_OPEN, tr("Into this book")), (true, icons::LIBRARY, next.as_str())];
            let changed = widgets::choice(ui, &cx.theme, tr("Where it goes"), &mut self.next, &choices);
            if !self.next {
                ui.add_space(4.0);
                books::picker(ui, cx, ui.available_width().min(360.0));
            }
            if changed || cx.volume() != volume {
                self.rows.clear();
            }
        });
    }

    fn destination(&self, book: &Book, volume: NodeId, fills: bool) -> String {
        if self.next {
            return becomes(book, book.volumes().len() + 1);
        }
        let inside = |(_, id): &(usize, NodeId)| book.node(*id).kind == NodeKind::Chapter;
        let there = book.walk_in(volume).iter().filter(|n| inside(n)).count();
        if book.is_series() {
            let at = book.volumes().iter().position(|v| *v == volume).map(|i| i + 1);
            let name = tree::name(book, volume, at);
            return match (fills, there) {
                (true, _) => tr!("“{book}” is still empty, so this becomes the book.", book = name),
                (false, 0) => tr!("It goes after what is already in “{book}”.", book = name),
                (false, n) => count!(
                    n,
                    "It goes after the chapter that is already in “{book}”.",
                    "It goes after the {n} chapters that are already in “{book}”.",
                    book = name
                ),
            };
        }
        match (fills, there) {
            (true, _) => tr("Your book is still empty, so this becomes the book.").into(),
            (false, 0) => tr("It goes after what is already in your book.").into(),
            (false, n) => count!(
                n,
                "It goes after the chapter that is already in your book.",
                "It goes after the {n} chapters that are already in your book."
            ),
        }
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

    /// What came differently or not at all, as sentences.
    pub fn told(&self) -> impl Iterator<Item = String> {
        self.read.notes.iter().map(came::sentence)
    }

    fn notes(&self, ui: &mut Ui, t: &Theme) {
        if self.read.notes.is_empty() {
            return;
        }
        ScrollArea::vertical().id_salt("notes").max_height(58.0).auto_shrink([false, true]).show(ui, |ui| {
            came::notices(ui, t, &self.read.notes);
        });
    }
}

/// "It becomes book 3 of “The Salt Road Trilogy”."
fn becomes(book: &Book, number: usize) -> String {
    match book.title.trim() {
        _ if !book.is_series() => {
            tr!("It becomes book {n}. Your project is a series then.", n = number)
        }
        "" => tr!("It becomes book {n} of your series.", n = number),
        name => tr!("It becomes book {n} of “{series}”.", n = number, series = name),
    }
}

/// Whether nothing was written yet. The import then takes the place of the blank chapter.
pub fn is_empty(book: &Book, volume: NodeId) -> bool {
    book.walk_in(volume).iter().all(|(_, id)| {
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
        }
        notes.extend(came::comments_in(&book.node(scene).text));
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
        Plan::new(
            Manuscript {
                chapters: vec![
                    chapter(None, "Prolog", "Bir.".into()),
                    chapter(Some("I"), "Işık", vec![words, Para::of(ParaKind::Image(AssetId(0)), "")].into()),
                    chapter(None, "", "Üç.".into()),
                    chapter(None, "SON SÖZ MÜ", "Dört.".into()),
                ],
                images: vec![Image { name: "a".into(), mime: "image/png".into(), bytes: vec![1].into() }],
                comments: vec![Default::default()],
                ..Manuscript::default()
            },
            "Kitap 2",
        )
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
    fn what_came_along_is_counted_without_chapters_that_are_left_out() {
        let mut p = plan();
        assert_eq!(p.came, Came { comments: 1, ..Came::default() });
        let on = |id| Format { comment: Some(CommentId(id)), ..Format::default() };
        let (mut note, mut line) = (Para::default(), Para::plain("Ada"));
        note.push("Dipnot", on(0));
        line.push_note(Arc::new(vec![note].into()), Format::default());
        let mut table = loom_core::Table::new(1, 2);
        let mut cell = Para::default();
        cell.push("hücre", on(1));
        table.rows[0][1] = vec![cell].into();
        let from = Some(loom_core::Remark { author: "Can".into(), change: Some(loom_core::Edit::Inserted) });
        p.read.comments = vec![Default::default(), loom_core::Comment { from, ..Default::default() }];
        p.read.chapters[0].scenes = vec![vec![Para::table(table, "")].into(), vec![line].into()];
        let action = Para::of(ParaKind::Screen(loom_core::Screen::Action), "x");
        p.read.chapters[1].scenes = vec![vec![action].into()];
        p.start_over();
        let all = Came { screenplay: true, footnotes: 1, tables: 1, comments: 1, changes: 1 };
        assert_eq!(p.came, all);
        assert_eq!(
            p.chapters[0].scenes.iter().map(|s| s.start.as_str()).collect::<Vec<_>>(),
            ["| hücre", "Ada"]
        );
        // Comments in footnotes and tables stay, though a chapter is left out.
        p.act(Act::Keep(1));
        assert_eq!(p.came, Came { screenplay: false, ..all });
        let mut b = Book::new("", "", Language::Turkish);
        p.add_to(&mut b, None);
        b.check();
        assert_eq!(b.comments.len(), 2);
        p.act(Act::Keep(0));
        assert_eq!(p.came, Came::default());
    }

    #[test]
    fn numbers_go_on_from_the_book() {
        let mut b = Book::new("", "", Language::Turkish);
        let numbers = |b: &Book, after| -> Vec<Option<String>> {
            let label = |r| if let Row::Chapter(_, n) = r { Some(n) } else { None };
            rows(&plan().chapters, b, after).into_iter().filter_map(label).collect()
        };
        let named = |n: usize| Some(format!("Chapter {n}"));
        let volume = b.first();
        assert!(is_empty(&b, volume));
        assert_eq!(numbers(&b, None), [None, named(1), named(2), named(3)]);
        let first = b.scenes()[0];
        b.node_mut(first).synopsis = "Bir plan".into();
        assert!(!is_empty(&b, volume));
        assert_eq!(numbers(&b, Some(volume))[1], named(2));
    }

    #[test]
    fn a_new_book_goes_to_the_end_of_the_series() {
        let mut b = Book::new("Bir", "Işıl Şen", Language::Turkish);
        let mut p = plan();
        p.act(Act::Keep(1));
        let added = p.add_to(&mut b, None);
        let [one, two] = b.volumes()[..] else { panic!("two books") };
        assert_eq!((b.title_of(two), b.volume(two).info.author.as_str()), ("Kitap 2", "Işıl Şen"));
        assert_eq!((b.scenes_in(two).len(), added.chapters, added.words), (3, 3, 3));
        assert_eq!((b.scenes_in(one).len(), b.assets.len()), (1, 0));
        assert!(b.scenes_in(two).contains(&added.first_node.unwrap()));
        p.title = " Üçüncü ".into();
        p.add_to(&mut b, None);
        assert_eq!(b.title_of(b.volumes()[2]), "Üçüncü");
        b.check();
    }
}
