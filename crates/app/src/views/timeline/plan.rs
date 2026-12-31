//! The plot as a grid: scenes are columns; characters, plotlines or places are lanes.

use crate::i18n::tr;
use loom_core::{Book, LinkId, Node, NodeId, NodeKind, PlotlineId, Rgb, SheetId, SheetKind, moment::Order};
use std::{collections::HashMap, ops::Range};

/// What the lanes stand for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum By {
    #[default]
    Characters,
    Plotlines,
    Places,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    pub fn new(book: &Book, order: Order, by: By) -> Self {
        let ids = order.scenes(book);
        let at: HashMap<_, _> = ids.iter().enumerate().map(|(i, id)| (*id, i)).collect();
        let mut lanes = lanes(book, by);
        let index: HashMap<_, _> = lanes.iter().enumerate().map(|(i, l)| (l.key, i)).collect();
        let mut columns: Vec<_> = ids
            .iter()
            .map(|id| {
                let n = book.node(*id);
                let keys: Vec<Key> = match by {
                    By::Characters => n.characters.iter().copied().chain(n.pov).map(Key::Sheet).collect(),
                    By::Plotlines => n.plotlines.iter().copied().map(Key::Plotline).collect(),
                    By::Places => n.place.into_iter().map(Key::Sheet).collect(),
                };
                let mut lanes: Vec<_> = keys.iter().filter_map(|k| index.get(k).copied()).collect();
                lanes.sort_unstable();
                lanes.dedup();
                Column { id: *id, lanes }
            })
            .collect();
        if lanes.is_empty() || columns.iter().any(|c| c.lanes.is_empty()) {
            let last = lanes.len();
            columns.iter_mut().filter(|c| c.lanes.is_empty()).for_each(|c| c.lanes.push(last));
            let name = match by {
                By::Characters => tr("No character"),
                By::Plotlines => tr("No plotline"),
                By::Places => tr("No place"),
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
        Self { links: links.collect(), columns, lanes, parts, chapters, dates, at }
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
    let mut out = HashMap::new();
    let (mut part, mut chapter): (Heading, Heading) = (None, None);
    let (mut parts, mut chapters) = (0, 0);
    // Depth of a branch that is left out of the book and so has no numbers.
    let mut hidden: Option<usize> = None;
    for (depth, id) in book.walk() {
        let n = book.node(id);
        hidden = hidden.filter(|d| depth > *d).or(n.exclude.then_some(depth));
        if depth == 0 {
            (part, chapter) = (None, None);
        }
        let name = |count: &mut usize, numbered: bool, word: &str, none: &str| {
            let numbered = numbered && hidden.is_none();
            *count += usize::from(numbered);
            Some((
                id.0,
                match (n.title.trim().is_empty(), numbered) {
                    (false, _) => n.title.clone(),
                    (true, true) => format!("{word} {count}"),
                    (true, false) => none.into(),
                },
            ))
        };
        match n.kind {
            NodeKind::Part => {
                (part, chapter) = (name(&mut parts, true, tr("Part"), tr("Untitled part")), None);
            }
            NodeKind::Chapter => {
                let numbered = book.is_numbered(id);
                chapter = name(&mut chapters, numbered, tr("Chapter"), tr("Untitled chapter"));
            }
            NodeKind::Scene => {
                // A scene straight in a part or in the book has no chapter.
                let own = chapter.clone().filter(|(c, _)| book.node(NodeId(*c)).children.contains(&id));
                out.insert(id, (part.clone(), own));
            }
        }
    }
    out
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
    use loom_core::{Language, Link};

    fn names(p: &Plan) -> Vec<&str> {
        p.lanes.iter().map(|l| l.name.as_str()).collect()
    }

    #[test]
    fn scenes_are_in_the_lanes_they_belong_to() {
        let mut b = sample::book();
        let p = Plan::new(&b, Order::Reading, By::Characters);
        assert_eq!(names(&p), ["Ela Tuna", "Suna Tuna", "İlyas", "Dr Holt"]);
        assert_eq!(p.columns[0].lanes, [0, 1], "one card with a knot");
        assert_eq!(p.columns[6].lanes, [0, 2, 3]);
        assert_eq!(p.lanes[3].columns, [3, 6]);
        assert_eq!(Plan::new(&b, Order::Reading, By::Plotlines).columns[6].lanes, [0, 2]);

        let (first, second) = (b.scenes()[0], b.scenes()[1]);
        b.node_mut(first).characters.clear();
        assert_eq!(Plan::new(&b, Order::Reading, By::Characters).columns[0].lanes, [0], "who tells it");
        b.node_mut(second).place = None;
        let p = Plan::new(&b, Order::Reading, By::Places);
        assert_eq!(names(&p), ["The lighthouse", "Kızılada harbour", "Open sea", "No place"]);
        assert_eq!((p.lanes[3].key, &p.lanes[3].columns), (Key::Without, &vec![1]));
    }

    #[test]
    fn an_empty_book_has_one_lane() {
        let p = Plan::new(&Book::default(), Order::Story, By::Plotlines);
        assert_eq!((names(&p), p.columns.len()), (vec!["No plotline"], 0));
    }

    #[test]
    fn a_reference_to_something_deleted_is_no_lane() {
        let mut b = sample::book();
        let s = b.scenes()[0];
        b.node_mut(s).characters = [SheetId(9999)].into();
        b.node_mut(s).pov = None;
        let p = Plan::new(&b, Order::Reading, By::Characters);
        assert_eq!(p.lanes[p.columns[0].lanes[0]].key, Key::Without);
    }

    #[test]
    fn headings_run_over_their_scenes() {
        let mut b = Book::new("", "", Language::Turkish);
        let first = b.roots()[0];
        b.node_mut(first).title = "Prolog".into();
        let part = b.add_node(None, 1, NodeKind::Part, "").unwrap();
        for i in 0..2 {
            let c = b.add_node(Some(part), i, NodeKind::Chapter, "").unwrap();
            b.add_node(Some(c), 0, NodeKind::Scene, "").unwrap();
            b.add_node(Some(c), 1, NodeKind::Scene, "").unwrap();
        }
        b.add_node(Some(part), 2, NodeKind::Scene, "").unwrap();
        for (i, when) in ["", "Kış", " Kış", "", "Kış"].iter().enumerate() {
            let id = b.scenes()[i];
            b.node_mut(id).when = (*when).into();
        }
        let read = |bands: &[Band]| -> Vec<(Range<usize>, String)> {
            bands.iter().map(|b| (b.columns.clone(), b.label.clone())).collect()
        };
        let p = Plan::new(&b, Order::Reading, By::Characters);
        assert_eq!(read(&p.parts), [(1..6, "Part 1".into())]);
        let chapters = [(0..1, "Prolog".into()), (1..3, "Chapter 1".into()), (3..5, "Chapter 2".into())];
        assert_eq!(read(&p.chapters), chapters);
        assert_eq!(read(&p.dates), [(1..3, "Kış".into()), (4..5, "Kış".into())]);
        b.move_in_story(b.scenes()[4], 1);
        let p = Plan::new(&b, Order::Story, By::Characters);
        assert_eq!(p.chapters.iter().filter(|b| b.label == "Chapter 2").count(), 2, "a chapter in pieces");
    }

    #[test]
    fn an_effect_before_its_cause_is_wrong_in_both_orders() {
        let mut b = sample::book();
        let s = b.scenes();
        for order in [Order::Story, Order::Reading] {
            assert!(Plan::new(&b, order, By::Characters).links.iter().all(|l| !l.wrong));
        }
        let id = b.new_id();
        b.links.push(Link { id, from: s[6], to: s[5], note: String::new() });
        for order in [Order::Story, Order::Reading] {
            let p = Plan::new(&b, order, By::Characters);
            assert_eq!(p.links.iter().filter(|l| l.wrong).map(|l| l.id).collect::<Vec<_>>(), [id]);
        }
        b.trash_node(s[6]);
        assert_eq!(Plan::new(&b, Order::Story, By::Characters).links.len(), 2, "without the trash");
    }
}
