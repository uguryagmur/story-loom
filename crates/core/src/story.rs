//! The whole project as one line: the scenes of all books from start to end, and the threads
//! that run through them. Made once per change; drawing only reads it.

use crate::{
    Book, Counts, Node, NodeId, NodeKind, PlotlineId, Rgb, SheetId, SheetKind, Span, Status, moment::Order,
};
use std::{collections::HashMap, ops::Range};

/// Something that runs through many scenes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ThreadId {
    Plotline(PlotlineId),
    Character(SheetId),
    Place(SheetId),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Thread {
    pub id: ThreadId,
    pub name: String,
    pub color: Rgb,
    /// Its scenes as positions on the line, in order.
    pub scenes: Vec<u32>,
}

/// One scene on the line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stitch {
    pub id: NodeId,
    /// Which book of the series, from 0.
    pub book: usize,
    pub words: u32,
    pub status: Status,
}

/// Neighbouring scenes of one book, part or chapter. In story order a book can be in several
/// stretches, because scenes of another one happen in between.
#[derive(Clone, Debug, PartialEq)]
pub struct Stretch {
    pub id: NodeId,
    pub scenes: Range<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Story {
    pub scenes: Vec<Stitch>,
    pub books: Vec<Stretch>,
    pub parts: Vec<Stretch>,
    pub chapters: Vec<Stretch>,
    /// In the order the author gave them.
    pub plotlines: Vec<Thread>,
    pub characters: Vec<Thread>,
    pub places: Vec<Thread>,
    /// Of every live scene: how many shown scenes come before it, and whether it is shown.
    at: HashMap<NodeId, (usize, bool)>,
}

impl Story {
    /// `shows` tells which books are on the line.
    pub fn new(book: &Book, order: Order, counts: &mut Counts, shows: impl Fn(NodeId) -> bool) -> Self {
        let mut s = Self::default();
        let up = parents(book);
        let volumes: HashMap<_, _> = book.volumes().iter().enumerate().map(|(i, v)| (*v, i)).collect();
        let mut threads: HashMap<ThreadId, Vec<u32>> = HashMap::new();
        for id in order.scenes(book) {
            let Some(up) = up.get(&id) else { continue };
            let i = s.scenes.len();
            let shown = shows(up.volume);
            s.at.insert(id, (i, shown));
            if !shown {
                continue;
            }
            let n = book.node(id);
            let words = counts.words(book, id) as u32;
            s.scenes.push(Stitch { id, book: volumes[&up.volume], words, status: n.status });
            extend(&mut s.books, Some(up.volume), i);
            extend(&mut s.parts, up.part, i);
            extend(&mut s.chapters, up.chapter, i);
            for thread in threads_of(n) {
                let scenes = threads.entry(thread).or_default();
                // The one who tells a scene may be listed among its characters, too.
                if scenes.last() != Some(&(i as u32)) {
                    scenes.push(i as u32);
                }
            }
        }
        let mut thread = |id, name: &str, color| {
            let scenes = threads.remove(&id).unwrap_or_default();
            Thread { id, name: name.into(), color, scenes }
        };
        s.plotlines =
            book.plotlines.iter().map(|(id, p)| thread(ThreadId::Plotline(*id), &p.name, p.color)).collect();
        for (id, sheet) in &book.sheets {
            match sheet.kind {
                SheetKind::Character => {
                    s.characters.push(thread(ThreadId::Character(*id), &sheet.name, sheet.color));
                }
                SheetKind::Place => s.places.push(thread(ThreadId::Place(*id), &sheet.name, sheet.color)),
                _ => {}
            }
        }
        s
    }

    /// Where a scene is on the line, if its book is shown.
    pub fn position(&self, scene: NodeId) -> Option<usize> {
        self.at.get(&scene).filter(|at| at.1).map(|at| at.0)
    }
    /// The scenes that a span covers. An end that points to a deleted scene counts as open.
    /// `None` if it covers none of the shown scenes.
    pub fn covered(&self, span: &Span) -> Option<Range<usize>> {
        let end = |id: Option<NodeId>| id.and_then(|id| self.at.get(&id));
        let from = end(span.from).map_or(0, |at| at.0);
        let until = end(span.until).map_or(self.scenes.len(), |at| at.0 + usize::from(at.1));
        (from < until).then_some(from..until)
    }
    pub fn threads(&self) -> impl Iterator<Item = &Thread> {
        self.plotlines.iter().chain(&self.characters).chain(&self.places)
    }
    pub fn thread(&self, id: ThreadId) -> Option<&Thread> {
        self.threads().find(|t| t.id == id)
    }
    /// The stretch of `list` around a position.
    pub fn around(list: &[Stretch], at: usize) -> Option<&Stretch> {
        let next = list.partition_point(|s| s.scenes.end <= at);
        list.get(next).filter(|s| s.scenes.contains(&at))
    }
}

/// The threads a scene is part of. The one who tells it comes first.
fn threads_of(n: &Node) -> impl Iterator<Item = ThreadId> {
    let teller = n.pov.filter(|p| !n.characters.contains(p));
    let people = teller.into_iter().chain(n.characters.iter().copied()).map(ThreadId::Character);
    let lines = n.plotlines.iter().copied().map(ThreadId::Plotline);
    people.chain(lines).chain(n.place.map(ThreadId::Place))
}

#[derive(Clone, Copy)]
struct Up {
    volume: NodeId,
    part: Option<NodeId>,
    chapter: Option<NodeId>,
}

fn parents(book: &Book) -> HashMap<NodeId, Up> {
    let mut out = HashMap::new();
    for volume in book.volumes() {
        let mut up = Up { volume: *volume, part: None, chapter: None };
        let mut level = 0;
        for (depth, id) in book.walk_in(*volume) {
            // Whatever stands directly in the book ends the part before it.
            if depth == 0 {
                (up.part, up.chapter) = (None, None);
            }
            match book.node(id).kind {
                NodeKind::Part => (up.part, up.chapter) = (Some(id), None),
                NodeKind::Chapter => (up.chapter, level) = (Some(id), depth),
                NodeKind::Scene => {
                    // A scene beside a chapter instead of in it ends the chapter.
                    up.chapter = up.chapter.filter(|_| depth > level);
                    out.insert(id, up);
                }
                NodeKind::Volume => {}
            }
        }
    }
    out
}

fn extend(list: &mut Vec<Stretch>, id: Option<NodeId>, at: usize) {
    let Some(id) = id else { return };
    match list.last_mut().filter(|s| s.id == id && s.scenes.end == at) {
        Some(s) => s.scenes.end = at + 1,
        None => list.push(Stretch { id, scenes: at..at + 1 }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Language, Named};

    /// Two books: a part with a chapter of two scenes and a chapter of one; a chapter of two.
    fn series() -> (Book, [NodeId; 2], Vec<NodeId>) {
        let mut b = Book::new("Salt", "", Language::Turkish);
        let one = b.first();
        let first = b.children(one)[0];
        b.trash_node(first);
        let two = b.add_volume(1, "Ash");
        for c in b.children(two).to_vec() {
            b.trash_node(c);
        }
        let part = b.add_node(one, 9, NodeKind::Part, "I").unwrap();
        let mut scenes = vec![];
        for (up, n) in [(part, 2), (one, 1), (two, 2)] {
            let c = b.add_node(up, 9, NodeKind::Chapter, "").unwrap();
            scenes.extend((0..n).map(|_| b.add_node(c, 9, NodeKind::Scene, "").unwrap()));
        }
        (b, [one, two], scenes)
    }
    fn story(b: &Book, order: Order) -> Story {
        Story::new(b, order, &mut Counts::default(), |_| true)
    }
    fn runs(list: &[Stretch]) -> Vec<Range<usize>> {
        list.iter().map(|s| s.scenes.clone()).collect()
    }

    #[test]
    fn books_parts_and_chapters_lie_on_one_line() {
        let (b, volumes, scenes) = series();
        let s = story(&b, Order::Reading);
        assert_eq!(s.scenes.iter().map(|s| s.id).collect::<Vec<_>>(), scenes);
        assert_eq!(s.scenes.iter().map(|s| s.book).collect::<Vec<_>>(), [0, 0, 0, 1, 1]);
        assert_eq!(s.books.iter().map(|s| s.id).collect::<Vec<_>>(), volumes);
        assert_eq!(runs(&s.books), [0..3, 3..5]);
        assert_eq!(runs(&s.parts), vec![0..2]);
        assert_eq!(runs(&s.chapters), [0..2, 2..3, 3..5]);
        assert_eq!(Story::around(&s.chapters, 2).unwrap().scenes, 2..3);
        assert_eq!(Story::around(&s.parts, 2), None);
    }

    #[test]
    fn a_flashback_splits_a_book() {
        let (mut b, _, scenes) = series();
        b.move_in_story(scenes[4], 1);
        let s = story(&b, Order::Story);
        assert_eq!(runs(&s.books), [0..1, 1..2, 2..4, 4..5]);
        assert_eq!(s.position(scenes[4]), Some(1));
    }

    #[test]
    fn threads_hold_their_scenes_once() {
        let (mut b, _, scenes) = series();
        let who = b.add_sheet(SheetKind::Character, "Çağla");
        let place = b.add_sheet(SheetKind::Place, "Ada");
        let line: PlotlineId = b.new_id();
        b.plotlines.insert(line, Named { name: "Borç".into(), color: Rgb::nth(2) });
        let n = b.node_mut(scenes[0]);
        (n.pov, n.place) = (Some(who), Some(place));
        n.characters.insert(who);
        b.node_mut(scenes[3]).characters.insert(who);
        b.node_mut(scenes[4]).plotlines.insert(line);
        let s = story(&b, Order::Reading);
        assert_eq!(s.thread(ThreadId::Character(who)).unwrap().scenes, [0, 3]);
        assert_eq!(s.thread(ThreadId::Place(place)).unwrap().scenes, [0]);
        let thread = s.thread(ThreadId::Plotline(line)).unwrap();
        assert_eq!((thread.name.as_str(), &thread.scenes[..]), ("Borç", &[4][..]));
        assert_eq!(s.threads().count(), 3, "also those without scenes");
    }

    #[test]
    fn spans_are_cut_to_the_books_that_are_shown() {
        let (mut b, volumes, scenes) = series();
        let span = |from: Option<usize>, until: Option<usize>| Span {
            from: from.map(|i| scenes[i]),
            until: until.map(|i| scenes[i]),
        };
        let s = story(&b, Order::Reading);
        assert_eq!(s.covered(&span(Some(1), Some(3))), Some(1..4));
        assert_eq!(s.covered(&span(None, None)), Some(0..5));
        assert_eq!(s.covered(&span(Some(3), Some(1))), None, "ends before it starts");
        let second = Story::new(&b, Order::Reading, &mut Counts::default(), |v| v == volumes[1]);
        assert_eq!(runs(&second.books), vec![0..2]);
        assert_eq!(second.position(scenes[0]), None);
        assert_eq!(second.covered(&span(Some(1), Some(3))), Some(0..1));
        assert_eq!(second.covered(&span(Some(0), Some(2))), None);
        let first = Story::new(&b, Order::Reading, &mut Counts::default(), |v| v == volumes[0]);
        assert_eq!(first.covered(&span(Some(2), Some(4))), Some(2..3));
        assert_eq!(first.covered(&span(Some(3), None)), None);
        let open = span(Some(1), Some(3));
        b.trash_node(scenes[3]);
        assert_eq!(story(&b, Order::Reading).covered(&open), Some(1..4), "a deleted end is open");
    }

    #[test]
    fn a_project_without_scenes_has_an_empty_line() {
        let (mut b, _, scenes) = series();
        scenes.iter().for_each(|s| b.trash_node(*s));
        let s = story(&b, Order::Story);
        assert!(s.scenes.is_empty() && s.books.is_empty());
        assert_eq!(s.covered(&Span::default()), None);
    }
}
