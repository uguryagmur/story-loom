//! A moment of the story: what is true while the playhead stands on a scene.

use crate::{Book, Node, NodeId, PinTarget, SheetId, Span, StoryMap};
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    /// As it happens.
    #[default]
    Story,
    /// As the reader meets it.
    Reading,
}
impl Order {
    pub fn scenes(self, book: &Book) -> Vec<NodeId> {
        match self {
            Order::Story => book.story_order().to_vec(),
            Order::Reading => book.scenes(),
        }
    }
}

impl Order {
    /// Also the scenes in the trash, where they were.
    fn whole(self, book: &Book) -> Vec<NodeId> {
        match self {
            Order::Story => book.whole_story(),
            Order::Reading => book.whole_reading(),
        }
    }
}

/// Where the scenes are on a line, and so where a [`Span`] starts and ends. The only place that
/// knows what counts when the scene at an end is hidden or deleted.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ends {
    /// How many shown scenes come before each one.
    at: HashMap<NodeId, (usize, Is)>,
    count: usize,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Is {
    Shown,
    Hidden,
    Trashed,
}

impl Ends {
    /// `shows` tells which scenes are on the line.
    pub fn new(book: &Book, order: Order, shows: impl Fn(NodeId) -> bool) -> Self {
        let live: HashSet<NodeId> = book.story_order().iter().copied().collect();
        let mut ends = Self::default();
        for id in order.whole(book) {
            let is = match live.contains(&id) {
                true if shows(id) => Is::Shown,
                true => Is::Hidden,
                false => Is::Trashed,
            };
            ends.at.insert(id, (ends.count, is));
            ends.count += usize::from(is == Is::Shown);
        }
        ends
    }
    /// Where a scene is on the line, if it is shown.
    pub fn position(&self, scene: NodeId) -> Option<usize> {
        self.at.get(&scene).filter(|at| at.1 == Is::Shown).map(|at| at.0)
    }
    /// How many shown scenes come before this one, also if it is hidden or in the trash.
    pub fn before(&self, scene: NodeId) -> Option<usize> {
        self.at.get(&scene).map(|at| at.0)
    }
    /// The scenes that a span covers, both ends included. For an end in the trash the nearest
    /// scene inside counts. `None` if none of the shown scenes is covered: they are all gone or
    /// hidden, or it ends before it starts in this order.
    pub fn covered(&self, span: &Span) -> Option<Range<usize>> {
        let from = span.from.map_or(Some(0), |id| Some(self.at.get(&id)?.0));
        let until = span.until.map_or(Some(self.count), |id| {
            let (before, is) = self.at.get(&id)?;
            Some(before + usize::from(*is == Is::Shown))
        });
        Some(from?..until?).filter(|r| !r.is_empty())
    }
    /// Whether an end is open, or beyond the shown scenes.
    pub fn is_open(&self, end: Option<NodeId>) -> bool {
        end.is_none_or(|id| self.at.get(&id).is_some_and(|at| at.1 == Is::Hidden))
    }
    /// The scene beside the place of a stretch whose scenes are all deleted.
    pub fn beside(&self, span: &Span) -> Option<usize> {
        let ends = [span.from, span.until];
        let hidden = ends.iter().any(|end| end.is_some() && self.is_open(*end));
        let was = || ends.iter().flatten().find_map(|id| self.at.get(id)).map_or(0, |at| at.0);
        let nothing = self.is_cut(span) && !hidden && self.covered(span).is_none();
        nothing.then(was).and_then(|at| Some(at.min(self.count.checked_sub(1)?)))
    }
    /// Whether the scene at one of the ends was deleted.
    pub fn is_cut(&self, span: &Span) -> bool {
        let gone = |id: NodeId| self.at.get(&id).is_none_or(|at| at.1 == Is::Trashed);
        span.from.is_some_and(gone) || span.until.is_some_and(gone)
    }
}

/// Whether a character is in a scene, also as the one who tells it.
pub(crate) fn takes_part(scene: &Node, who: SheetId) -> bool {
    scene.pov == Some(who) || scene.characters.contains(&who)
}

/// One stop on a map: scene, position on the image.
pub type Stop = (NodeId, [f32; 2]);

/// The scenes with a place on this map, in the given order. A scene without a pin of its own
/// uses the pin of its place. With `who`, only scenes that character takes part in.
pub fn journey(book: &Book, map: &StoryMap, order: &[NodeId], who: Option<SheetId>) -> Vec<Stop> {
    let live: HashSet<NodeId> = book.story_order().iter().copied().collect();
    let pin = |target| map.pins.iter().find(|p| p.target == target).map(|p| p.pos);
    let stop = |id: &NodeId| {
        let scene = book.get(*id).filter(|_| live.contains(id))?;
        if who.is_some_and(|w| !takes_part(scene, w)) {
            return None;
        }
        let pos = pin(PinTarget::Scene(*id)).or_else(|| pin(PinTarget::Place(scene.place?)))?;
        Some((*id, pos))
    };
    order.iter().filter_map(stop).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AssetId, Language, MapId, NodeKind, Pin, PinId, SheetKind};

    fn book() -> (Book, Vec<NodeId>) {
        let mut b = Book::new("", "", Language::Turkish);
        let chapter = b.children(b.first())[0];
        for _ in 0..3 {
            b.add_node(chapter, usize::MAX, NodeKind::Scene, "").unwrap();
        }
        let scenes = b.scenes();
        (b, scenes)
    }
    fn covered(b: &Book, span: Span, order: Order) -> Vec<usize> {
        Ends::new(b, order, |_| true).covered(&span).map(Vec::from_iter).unwrap_or_default()
    }

    #[test]
    fn spans_in_both_orders() {
        use Order::{Reading, Story};
        let (mut b, s) = book();
        b.move_in_story(s[3], 0); // the story starts with the last scene of the book
        let span = |from, until| Span { from, until };
        assert_eq!(covered(&b, span(Some(s[1]), Some(s[2])), Reading), [1, 2]);
        assert_eq!(covered(&b, span(Some(s[1]), Some(s[2])), Story), [2, 3]);
        assert_eq!(covered(&b, span(Some(s[1]), None), Reading), [1, 2, 3]);
        assert_eq!(covered(&b, span(None, Some(s[1])), Reading), [0, 1]);
        assert_eq!(covered(&b, span(Some(s[1]), Some(s[1])), Reading), [1]);
        assert_eq!(covered(&b, span(Some(s[0]), Some(s[3])), Reading), [0, 1, 2, 3]);
        assert_eq!(covered(&b, span(Some(s[0]), Some(s[3])), Story), [0; 0], "ends before it starts");
        assert_eq!(covered(&Book::default(), Span::default(), Reading), [0; 0]);
    }

    #[test]
    fn a_deleted_end_counts_as_the_nearest_scene_left() {
        let (mut b, s) = book();
        let ids = [(1, 2), (0, 1), (1, 1)].map(|(from, until)| {
            let (id, span) = (b.new_id(), Span { from: Some(s[from]), until: Some(s[until]) });
            b.notes.insert(id, crate::StoryNote { span, ..Default::default() });
            id
        });
        let now = |b: &Book| ids.map(|id| covered(b, b.notes[&id].span, Order::Reading));
        let whole = now(&b);
        b.trash_node(s[1]);
        let left = [vec![1], vec![0], vec![]];
        assert_eq!(now(&b), left);
        let ends = Ends::new(&b, Order::Reading, |_| true);
        assert_eq!(ends.beside(&b.notes[&ids[2]].span), Some(1), "to choose other scenes there");
        let mut back = b.clone();
        back.restore(s[1]);
        assert_eq!(now(&back), whole);

        b.empty_trash();
        assert_eq!(now(&b), left);
        let spans = ids.map(|id| b.notes[&id].span);
        assert_eq!(
            spans[..2],
            [(s[2], s[2]), (s[0], s[0])].map(|(a, z)| Span { from: Some(a), until: Some(z) })
        );
        let ends = Ends::new(&b, Order::Reading, |_| true);
        assert_eq!(spans.map(|s| ends.is_cut(&s)), [false, false, true]);
        assert_eq!(spans.map(|s| ends.beside(&s)), [None, None, Some(0)]);
        assert!(!ends.is_open(spans[2].from) && ends.is_open(None));
    }

    #[test]
    fn journeys() {
        let (mut b, s) = book();
        let (harbour, ela) =
            (b.add_sheet(SheetKind::Place, "Liman"), b.add_sheet(SheetKind::Character, "Ela"));
        for id in &s[..3] {
            b.node_mut(*id).place = Some(harbour);
        }
        b.node_mut(s[0]).characters = [ela].into();
        b.node_mut(s[2]).pov = Some(ela);
        let pin = |id, target, pos| Pin { id: PinId(id), target, pos };
        let pins =
            vec![pin(1, PinTarget::Place(harbour), [0.1, 0.1]), pin(2, PinTarget::Scene(s[2]), [0.9, 0.9])];
        let map = StoryMap {
            id: MapId(1),
            name: String::new(),
            image: AssetId(1),
            pins,
            pieces: vec![],
            water: Default::default(),
        };
        let (at_harbour, own) = ([0.1, 0.1], [0.9, 0.9]);

        let mut order = b.scenes();
        order.push(NodeId(999));
        assert_eq!(journey(&b, &map, &order, None), [(s[0], at_harbour), (s[1], at_harbour), (s[2], own)]);
        assert_eq!(journey(&b, &map, &order, Some(ela)), [(s[0], at_harbour), (s[2], own)]);
        b.move_in_story(s[2], 0);
        let story = Order::Story.scenes(&b);
        assert_eq!(journey(&b, &map, &story, Some(ela)), [(s[2], own), (s[0], at_harbour)]);
        b.trash_node(s[0]);
        assert_eq!(journey(&b, &map, &order, Some(ela)), [(s[2], own)]);
    }
}
