//! The plot as a grid: scenes are columns; characters, plotlines or places are lanes.

use crate::{i18n::tr, playback::Line, tree};
use loom_core::{Book, LinkId, Node, NodeId, NodeKind, PlotlineId, Rgb, SheetId, SheetKind};
use std::{
    collections::{BTreeSet, HashMap},
    ops::Range,
    sync::Arc,
};

/// What the lanes stand for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum By {
    #[default]
    Characters,
    Plotlines,
    Places,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Key {
    Sheet(SheetId),
    Plotline(PlotlineId),
    /// The lane of the scenes that belong to no other.
    Without,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub key: Key,
    pub name: String,
    /// A quiet second line under the name.
    pub note: String,
    pub color: Rgb,
    /// Its scenes, as columns from left to right.
    pub columns: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub id: NodeId,
    /// Its lanes from top to bottom, at least one. The card is in the first.
    pub lanes: Vec<usize>,
}

/// A run of columns under one heading.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    pub columns: Range<usize>,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Thread {
    pub id: LinkId,
    pub from: usize,
    pub to: usize,
    pub note: String,
    /// The effect happens before its cause.
    pub wrong: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// The scenes and books it was made from.
    pub line: Arc<Line>,
    pub columns: Vec<Column>,
    pub lanes: Vec<Lane>,
    pub parts: Vec<Band>,
    pub chapters: Vec<Band>,
    pub dates: Vec<Band>,
    pub links: Vec<Thread>,
    at: HashMap<NodeId, usize>,
}

/// The title of a scene or what stands for it.
pub fn scene_name(n: &Node) -> &str {
    if n.title.trim().is_empty() { tr("Untitled scene") } else { &n.title }
}

/// Whether a scene belongs to a lane.
pub fn holds(n: &Node, key: Key) -> bool {
    match key {
        Key::Sheet(s) => n.pov == Some(s) || n.characters.contains(&s) || n.place == Some(s),
        Key::Plotline(p) => n.plotlines.contains(&p),
        Key::Without => false,
    }
}

impl Plan {
    pub fn new(book: &Book, line: &Arc<Line>, by: By) -> Self {
        let ids = &line.shown;
        let at: HashMap<_, _> = ids.iter().enumerate().map(|(i, id)| (*id, i)).collect();
        let keys = |id: &NodeId| -> Vec<Key> {
            let n = book.node(*id);
            match by {
                By::Characters => n.characters.iter().copied().chain(n.pov).map(Key::Sheet).collect(),
                By::Plotlines => n.plotlines.iter().copied().map(Key::Plotline).collect(),
                By::Places => n.place.into_iter().map(Key::Sheet).collect(),
            }
        };
        let mut lanes = lanes(book, by);
        if line.only.is_some() {
            // Who has scenes only in other books is not part of this one.
            let here: BTreeSet<Key> = ids.iter().flat_map(keys).collect();
            let elsewhere: BTreeSet<Key> = line.order.iter().flat_map(keys).collect();
            lanes.retain(|l| here.contains(&l.key) || !elsewhere.contains(&l.key));
        }
        let index: HashMap<_, _> = lanes.iter().enumerate().map(|(i, l)| (l.key, i)).collect();
        let mut columns: Vec<_> = ids
            .iter()
            .map(|id| {
                let mut lanes: Vec<_> = keys(id).iter().filter_map(|k| index.get(k).copied()).collect();
                lanes.sort_unstable();
                lanes.dedup();
                Column { id: *id, lanes }
            })
            .collect();
        if lanes.is_empty() || columns.iter().any(|c| c.lanes.is_empty()) {
            let last = lanes.len();
            columns.iter_mut().filter(|c| c.lanes.is_empty()).for_each(|c| c.lanes.push(last));
            let name = match by {
                By::Characters => tr("No character##scenes without one"),
                By::Plotlines => tr("No plotline##scenes without one"),
                By::Places => tr("No place##scenes without one"),
            };
            lanes.push(lane(Key::Without, name, "", Rgb::PALETTE[9]));
        }
        for (i, c) in columns.iter().enumerate() {
            c.lanes.iter().for_each(|l| lanes[*l].columns.push(i));
        }

        let above = headings(book);
        let of = |id: &NodeId| above.get(id).cloned().unwrap_or_default();
        let parts = bands(ids.iter().map(|id| of(id).0));
        let chapters = bands(ids.iter().map(|id| of(id).1));
        let when = |id: &NodeId| Some(book.node(*id).when.trim()).filter(|w| !w.is_empty()).map(String::from);
        let dates = bands(ids.iter().map(|id| when(id).map(|w| (0, w))));

        let story: HashMap<_, _> = book.story_order().iter().enumerate().map(|(i, id)| (*id, i)).collect();
        let links = book.links.iter().filter_map(|l| {
            let (from, to) = (*at.get(&l.from)?, *at.get(&l.to)?);
            let (note, wrong) = (l.note.trim().into(), story.get(&l.to) < story.get(&l.from));
            Some(Thread { id: l.id, from, to, note, wrong })
        });
        Self { line: line.clone(), links: links.collect(), columns, lanes, parts, chapters, dates, at }
    }

    pub fn column(&self, id: NodeId) -> Option<usize> {
        self.at.get(&id).copied()
    }
    pub fn holds(&self, column: usize, lane: usize) -> bool {
        self.columns.get(column).is_some_and(|c| c.lanes.contains(&lane))
    }
}

fn lane(key: Key, name: &str, note: &str, color: Rgb) -> Lane {
    let name = if name.trim().is_empty() { tr("Without a name") } else { name };
    Lane { key, name: name.into(), note: note.into(), color, columns: vec![] }
}

fn lanes(book: &Book, by: By) -> Vec<Lane> {
    let sheets = |kind: SheetKind| {
        let of_kind = book.sheets.iter().filter(move |(_, s)| s.kind == kind);
        of_kind.map(|(id, s)| lane(Key::Sheet(*id), &s.name, &s.tagline, s.color)).collect()
    };
    match by {
        By::Characters => sheets(SheetKind::Character),
        By::Places => sheets(SheetKind::Place),
        By::Plotlines => {
            book.plotlines.iter().map(|(id, p)| lane(Key::Plotline(*id), &p.name, "", p.color)).collect()
        }
    }
}

/// A heading with the id that tells two of the same name apart.
type Heading = Option<(u64, String)>;

/// Part and chapter of every scene, numbered like in the binder.
fn headings(book: &Book) -> HashMap<NodeId, (Heading, Heading)> {
    let rows = tree::rows(book);
    let heading = |at: usize, kind| {
        let r = &rows[tree::around(&rows, at, kind)?];
        Some((r.id.0, tree::name(book, r.id, r.number)))
    };
    let scenes = rows.iter().enumerate().filter(|(_, r)| r.kind == NodeKind::Scene);
    scenes.map(|(i, r)| (r.id, (heading(i, NodeKind::Part), heading(i, NodeKind::Chapter)))).collect()
}

/// Joins neighbours with the same heading. Columns without one stay free.
fn bands(headings: impl Iterator<Item = Heading>) -> Vec<Band> {
    let mut out: Vec<Band> = vec![];
    let mut last: Heading = None;
    for (i, h) in headings.enumerate() {
        match (&h, out.last_mut()) {
            (Some(_), Some(band)) if h == last => band.columns.end = i + 1,
            (Some((_, label)), _) => out.push(Band { columns: i..i + 1, label: label.clone() }),
            (None, _) => {}
        }
        last = h;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use loom_core::{Language, Link, moment::Order};

    fn plan(b: &Book, order: Order, by: By) -> Plan {
        Plan::new(b, &Arc::new(Line::new(b, order, None)), by)
    }

    fn names(p: &Plan) -> Vec<&str> {
        p.lanes.iter().map(|l| l.name.as_str()).collect()
    }

    #[test]
    fn scenes_are_in_the_lanes_they_belong_to() {
        let mut b = sample::book();
        let p = plan(&b, Order::Reading, By::Characters);
        assert_eq!(names(&p), ["Ela Tuna", "Suna Tuna", "İlyas", "Dr Holt"]);
        assert_eq!(p.columns[0].lanes, [0, 1], "one card with a knot");
        assert_eq!(p.columns[6].lanes, [0, 2, 3]);
        assert_eq!(p.lanes[3].columns, [3, 6]);
        assert_eq!(plan(&b, Order::Reading, By::Plotlines).columns[6].lanes, [0, 2]);

        let (first, second) = (b.scenes()[0], b.scenes()[1]);
        b.node_mut(first).characters.clear();
        assert_eq!(plan(&b, Order::Reading, By::Characters).columns[0].lanes, [0], "who tells it");
        b.node_mut(second).place = None;
        let p = plan(&b, Order::Reading, By::Places);
        assert_eq!(names(&p), ["The lighthouse", "Kızılada harbour", "Open sea", "No place"]);
        assert_eq!((p.lanes[3].key, &p.lanes[3].columns), (Key::Without, &vec![1]));
    }

    #[test]
    fn an_empty_book_has_one_lane() {
        let p = plan(&Book::default(), Order::Story, By::Plotlines);
        assert_eq!((names(&p), p.columns.len()), (vec!["No plotline"], 0));
    }

    #[test]
    fn a_reference_to_something_deleted_is_no_lane() {
        let mut b = sample::book();
        let s = b.scenes()[0];
        b.node_mut(s).characters = [SheetId(9999)].into();
        b.node_mut(s).pov = None;
        let p = plan(&b, Order::Reading, By::Characters);
        assert_eq!(p.lanes[p.columns[0].lanes[0]].key, Key::Without);
    }

    #[test]
    fn headings_run_over_their_scenes() {
        let mut b = Book::new("", "", Language::Turkish);
        let first = b.children(b.first())[0];
        b.node_mut(first).title = "Prolog".into();
        let part = b.add_node(b.first(), 1, NodeKind::Part, "").unwrap();
        for i in 0..2 {
            let c = b.add_node(part, i, NodeKind::Chapter, "").unwrap();
            b.add_node(c, 0, NodeKind::Scene, "").unwrap();
            b.add_node(c, 1, NodeKind::Scene, "").unwrap();
        }
        b.add_node(part, 2, NodeKind::Scene, "").unwrap();
        for (i, when) in ["", "Kış", " Kış", "", "Kış"].iter().enumerate() {
            let id = b.scenes()[i];
            b.node_mut(id).when = (*when).into();
        }
        let read = |bands: &[Band]| -> Vec<(Range<usize>, String)> {
            bands.iter().map(|b| (b.columns.clone(), b.label.clone())).collect()
        };
        let p = plan(&b, Order::Reading, By::Characters);
        assert_eq!(read(&p.parts), [(1..6, "Part 1".into())]);
        let chapters = [(0..1, "Prolog".into()), (1..3, "Chapter 1".into()), (3..5, "Chapter 2".into())];
        assert_eq!(read(&p.chapters), chapters);
        assert_eq!(read(&p.dates), [(1..3, "Kış".into()), (4..5, "Kış".into())]);
        b.move_in_story(b.scenes()[4], 1);
        let p = plan(&b, Order::Story, By::Characters);
        assert_eq!(p.chapters.iter().filter(|b| b.label == "Chapter 2").count(), 2, "a chapter in pieces");
    }

    #[test]
    fn an_effect_before_its_cause_is_wrong_in_both_orders() {
        let mut b = sample::book();
        let s = b.scenes();
        for order in [Order::Story, Order::Reading] {
            assert!(plan(&b, order, By::Characters).links.iter().all(|l| !l.wrong));
        }
        let id = b.new_id();
        b.links.push(Link { id, from: s[6], to: s[5], note: String::new() });
        for order in [Order::Story, Order::Reading] {
            let p = plan(&b, order, By::Characters);
            assert_eq!(p.links.iter().filter(|l| l.wrong).map(|l| l.id).collect::<Vec<_>>(), [id]);
        }
        b.trash_node(s[6]);
        assert_eq!(plan(&b, Order::Story, By::Characters).links.len(), 2, "without the trash");
    }

    #[test]
    fn one_book_of_a_series_has_its_own_lanes() {
        let mut b = sample::series();
        let [one, two, _] = b.volumes()[..] else { panic!("three books") };
        let guest = b.add_sheet(SheetKind::Character, "Only in one");
        let new = b.add_sheet(SheetKind::Character, "In no scene yet");
        let first = b.scenes_in(one)[0];
        b.node_mut(first).characters.insert(guest);
        let of = |only| Plan::new(&b, &Arc::new(Line::new(&b, Order::Reading, only)), By::Characters);
        let (all, second) = (of(None), of(Some(two)));
        assert_eq!((all.columns.len(), all.line.books.len()), (b.scenes().len(), 3));
        assert_eq!(second.columns.len(), b.scenes_in(two).len());
        let has = |p: &Plan, id| p.lanes.iter().any(|l| l.key == Key::Sheet(id));
        assert!(has(&all, guest) && has(&all, new));
        assert!(!has(&second, guest) && has(&second, new));
        assert_eq!(second.column(first), None);
    }
}
