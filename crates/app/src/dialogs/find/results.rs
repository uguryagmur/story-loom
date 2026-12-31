//! The texts that were searched and the matches in them.

use crate::{
    editor::remarks::{order, scene_of},
    i18n::tr,
    icons,
    tree::{Titled, titles},
    views::publish::books::{Shelved, shelf},
};
use loom_core::{
    Book, Node, NodeId, Para, Pos, Sheet, SheetKind, Text, TextRef,
    find::{self, Query},
    lang,
};
use std::{collections::HashMap, ops::Range, sync::Arc};

/// A text that was searched, in the version that was searched.
pub enum Source {
    Scene(NodeId, Arc<Node>),
    Notes(NodeId, Arc<Node>),
    /// All of a sheet as one text.
    Sheet(loom_core::SheetId, Arc<Sheet>, Text),
}
impl Source {
    pub fn at(&self) -> TextRef {
        match self {
            Self::Scene(id, _) => TextRef::Scene(*id),
            Self::Notes(id, _) => TextRef::Notes(*id),
            Self::Sheet(id, ..) => TextRef::Sheet(*id),
        }
    }
    pub fn text(&self) -> &Text {
        match self {
            Self::Scene(_, n) => &n.text,
            Self::Notes(_, n) => &n.notes,
            Self::Sheet(_, _, t) => t,
        }
    }
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Scene(_, a), Self::Scene(_, b)) | (Self::Notes(_, a), Self::Notes(_, b)) => {
                Arc::ptr_eq(a, b)
            }
            (Self::Sheet(_, a, _), Self::Sheet(_, b, _)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

pub type Hit = (TextRef, Range<Pos>);

pub struct Searched {
    pub source: Source,
    /// In reading order, with the text each one is in: a scene has footnotes and cells.
    pub hits: Vec<Hit>,
    /// Number of matches in all texts before this one.
    pub before: usize,
}

pub enum Row {
    /// A book of the series, and the number of matches in it.
    Book(Shelved, usize),
    /// Characters, places and notes belong to all books.
    Series,
    Group(String),
    /// Index into the texts, and the title.
    Text(usize, String),
    /// Index into the texts and into its matches.
    Hit(usize, usize),
}
impl Row {
    pub fn height(&self) -> f32 {
        match self {
            Row::Book(..) | Row::Series => 42.0,
            Row::Group(_) => 32.0,
            Row::Text(..) => 28.0,
            Row::Hit(..) => 44.0,
        }
    }
}

#[derive(Default)]
pub struct Results {
    /// Every text in reading order, also those without a match.
    pub texts: Vec<Searched>,
    pub count: usize,
    /// What the list shows, each with its distance from the top.
    pub rows: Vec<(f32, Row)>,
    pub height: f32,
}

/// Name, tagline, fields and notes of a sheet, one below the other.
fn whole_sheet(s: &Sheet) -> Text {
    let lines = [&s.name, &s.tagline].into_iter().map(Para::plain);
    let fields = s.fields.iter().map(|f| Para::plain(format!("{}: {}", f.name, f.value)));
    lines.chain(fields).map(Arc::new).chain(s.notes.paras().iter().cloned()).collect::<Vec<_>>().into()
}

/// What to search.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Scope {
    /// Only this book of the series.
    pub only: Option<NodeId>,
    /// Notes, too, and the sheets if it is not about one book.
    pub more: bool,
}

/// The texts of one book of the project.
fn sources(book: &Book, volume: NodeId, more: bool) -> Vec<Source> {
    let mut out = vec![];
    let below = book.walk_in(volume).into_iter().map(|(_, id)| id);
    for id in std::iter::once(volume).chain(below) {
        let Some(n) = book.get(id) else { continue };
        if n.kind == loom_core::NodeKind::Scene {
            out.push(Source::Scene(id, n.clone()));
        }
        if more && !n.notes.is_empty() {
            out.push(Source::Notes(id, n.clone()));
        }
    }
    out
}
fn sheets(book: &Book) -> Vec<Source> {
    let mut sheets: Vec<_> = book.sheets.iter().collect();
    sheets.sort_by(|a, b| {
        a.1.kind.cmp(&b.1.kind).then_with(|| lang::compare(book.language, &a.1.name, &b.1.name))
    });
    sheets.into_iter().map(|(id, s)| Source::Sheet(*id, s.clone(), whole_sheet(s))).collect()
}

impl Results {
    /// Searches the texts that changed; with a new query, `self` has to be empty.
    pub fn update(&mut self, book: &Book, query: &Query, scope: Scope) {
        let mut old: HashMap<TextRef, Searched> =
            std::mem::take(&mut self.texts).into_iter().map(|s| (s.source.at(), s)).collect();
        (self.count, self.height) = (0, 0.0);
        self.rows.clear();
        if query.text.is_empty() {
            return;
        }
        let titles = titles(book);
        let mut find = |source: Source| {
            let hits = match old.remove(&source.at()) {
                Some(s) if s.source.same(&source) => s.hits,
                _ => match source.at() {
                    TextRef::Scene(id) => find::find_in_scene(book, id, query),
                    at => {
                        let hits = find::find(source.text(), query, book.language);
                        hits.into_iter().map(|h| (at, h)).collect()
                    }
                },
            };
            (source, hits)
        };
        let shelf = shelf(book);
        for shelved in shelf.iter().filter(|b| scope.only.is_none_or(|v| v == b.id)) {
            let found: Vec<_> = sources(book, shelved.id, scope.more).into_iter().map(&mut find).collect();
            let count = found.iter().map(|f| f.1.len()).sum();
            if shelf.len() > 1 && count > 0 {
                self.push(Row::Book(shelved.clone(), count));
            }
            self.add(found, &titles, shelved);
        }
        if scope.more && scope.only.is_none() {
            let found: Vec<_> = sheets(book).into_iter().map(&mut find).collect();
            if shelf.len() > 1 && found.iter().any(|f| !f.1.is_empty()) {
                self.push(Row::Series);
            }
            self.add(found, &titles, &shelf[0]);
        }
    }
    /// Lists the texts of one book with their matches.
    fn add(&mut self, found: Vec<Found>, titles: &HashMap<NodeId, Titled>, shelved: &Shelved) {
        let mut group = String::new();
        for (source, hits) in found {
            if !hits.is_empty() {
                let (up, title) = heading(&source, titles);
                if up != group {
                    group.clone_from(&up);
                    // The book itself is above already.
                    if up != shelved.name {
                        self.push(Row::Group(up));
                    }
                }
                self.push(Row::Text(self.texts.len(), title));
                for i in 0..hits.len() {
                    self.push(Row::Hit(self.texts.len(), i));
                }
            }
            let before = self.count;
            self.count += hits.len();
            self.texts.push(Searched { source, hits, before });
        }
    }
    fn push(&mut self, row: Row) {
        let height = row.height();
        self.rows.push((self.height, row));
        self.height += height;
    }

    pub fn get(&self, i: usize) -> Option<(TextRef, Range<Pos>)> {
        let s = &self.texts[self.texts.partition_point(|s| s.before <= i).checked_sub(1)?];
        s.hits.get(i - s.before).cloned()
    }
    pub fn index_of(&self, at: TextRef, range: &Range<Pos>) -> Option<usize> {
        let s = self.texts.iter().find(|s| s.source.at() == whole(at))?;
        Some(s.before + s.hits.iter().position(|h| h.0 == at && h.1.start == range.start)?)
    }
    /// The next match from a place on, or the last one before it. Goes round at the ends.
    pub fn from(&self, at: TextRef, range: &Range<Pos>, forward: bool) -> Option<usize> {
        let s = self.texts.iter().find(|s| s.source.at() == whole(at))?;
        let pos = if forward { range.end } else { range.start };
        let text = s.source.text();
        let here = order(text, at, pos);
        let i = s.before + s.hits.partition_point(|h| order(text, h.0, h.1.start) < here);
        self.around(if forward { i } else { i + self.count - 1 })
    }
    pub fn around(&self, i: usize) -> Option<usize> {
        (self.count > 0).then(|| i % self.count)
    }
    pub fn hits_in(&self, scene: NodeId) -> usize {
        self.texts.iter().find(|s| s.source.at() == TextRef::Scene(scene)).map_or(0, |s| s.hits.len())
    }
    /// The books of a series with matches.
    pub fn books(&self) -> Vec<&Shelved> {
        let books = self.rows.iter().filter_map(|(_, row)| match row {
            Row::Book(book, _) => Some(book),
            _ => None,
        });
        books.collect()
    }
    /// The scenes with matches and the number of matches in them.
    pub fn in_scenes(&self) -> (Vec<NodeId>, usize) {
        let (mut scenes, mut hits) = (vec![], 0);
        for s in self.texts.iter().filter(|s| !s.hits.is_empty()) {
            if let Source::Scene(id, _) = s.source {
                scenes.push(id);
                hits += s.hits.len();
            }
        }
        (scenes, hits)
    }
}

/// A text and its matches.
type Found = (Source, Vec<Hit>);

/// The text in which a footnote or cell is.
fn whole(at: TextRef) -> TextRef {
    scene_of(at).map_or(at, TextRef::Scene)
}

/// The chapter or kind of sheet above a text in the list, and its own title.
fn heading(source: &Source, titles: &HashMap<NodeId, Titled>) -> (String, String) {
    match source {
        Source::Scene(id, _) => {
            titles.get(id).map_or_else(Default::default, |t| (t.up.clone(), t.name.clone()))
        }
        Source::Notes(id, _) => {
            let (up, name) = titles.get(id).map_or_else(Default::default, |t| (t.up.clone(), t.name.clone()));
            (up, format!("{}  {} · {name}", icons::STICKY_NOTE, tr("Notes")))
        }
        Source::Sheet(_, s, _) => {
            let (kind, icon) = match s.kind {
                SheetKind::Character => (tr("Characters##people in the story"), icons::USER),
                SheetKind::Place => (tr("Places##in the story"), icons::MAP_PIN),
                SheetKind::Note => (tr("Notes"), icons::STICKY_NOTE),
            };
            let name = if s.name.is_empty() { tr("Without a name") } else { &s.name };
            (kind.into(), format!("{icon}  {name}"))
        }
    }
}

/// The words before a match, starting with a whole word, and the ones after it.
pub fn around(text: &str, hit: Range<usize>) -> (String, &str) {
    const BEFORE: usize = 26;
    const AFTER: usize = 120;
    let before = &text[..hit.start];
    let mut from = before.char_indices().rev().take(BEFORE).last().map_or(hit.start, |(i, _)| i);
    if from > 0 {
        from += before[from..].find(' ').map_or(0, |i| i + 1);
    }
    let after = &text[hit.end..];
    let to = after.char_indices().nth(AFTER).map_or(after.len(), |(i, _)| i);
    (format!("{}{}", if from > 0 { "… " } else { "" }, &before[from..]), &after[..to])
}
