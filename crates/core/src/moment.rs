//! A moment of the story: what is true while the playhead stands on a scene.

use crate::{Book, Node, NodeId, PinTarget, SheetId, Span, StoryMap};
use std::collections::HashSet;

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

impl Span {
    /// Whether the span covers the scene at `now` of `order`. Both ends are included.
    /// An end that points to a deleted scene counts as open. A span that ends before it
    /// starts in this order covers nothing.
    pub fn covers(&self, order: &[NodeId], now: usize) -> bool {
        let place = |end: Option<NodeId>| end.and_then(|id| order.iter().position(|s| *s == id));
        place(self.from).is_none_or(|from| from <= now) && place(self.until).is_none_or(|until| now <= until)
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
    fn covered(span: Span, order: &[NodeId]) -> Vec<usize> {
        (0..order.len()).filter(|now| span.covers(order, *now)).collect()
    }

    #[test]
    fn spans_in_both_orders() {
        let (mut b, s) = book();
        b.move_in_story(s[3], 0); // the story starts with the last scene of the book
        let (reading, story) = (Order::Reading.scenes(&b), Order::Story.scenes(&b));
        let span = |from, until| Span { from, until };
        assert_eq!(covered(span(Some(s[1]), Some(s[2])), &reading), [1, 2]);
        assert_eq!(covered(span(Some(s[1]), Some(s[2])), &story), [2, 3]);
        assert_eq!(covered(span(Some(s[1]), None), &reading), [1, 2, 3]);
        assert_eq!(covered(span(None, Some(s[1])), &reading), [0, 1]);
        assert_eq!(covered(span(Some(s[1]), Some(s[1])), &reading), [1]);
        assert_eq!(covered(span(Some(s[0]), Some(s[3])), &reading), [0, 1, 2, 3]);
        assert_eq!(covered(span(Some(s[0]), Some(s[3])), &story), [0; 0], "ends before it starts");

        b.trash_node(s[1]);
        let reading = Order::Reading.scenes(&b);
        assert_eq!(covered(span(Some(s[1]), Some(s[2])), &reading), [0, 1]);
        assert!(Span::default().covers(&[], 0));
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
        let map = StoryMap { id: MapId(1), name: String::new(), image: AssetId(1), pins };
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
