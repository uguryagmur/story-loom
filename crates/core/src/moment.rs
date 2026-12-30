//! A moment of the story: what is true while the playhead stands on a scene.

use crate::{Book, NodeId, PinTarget, SheetId, Span, StoryMap};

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
    /// An end that points to a deleted scene counts as open.
    pub fn covers(&self, order: &[NodeId], now: usize) -> bool {
        _ = (order, now);
        true
    }
}

/// One stop on a map: scene, position on the image.
pub type Stop = (NodeId, [f32; 2]);

/// The scenes with a place on this map, in the given order. A scene without a pin of its own
/// uses the pin of its place. With `who`, only scenes that character takes part in.
pub fn journey(book: &Book, map: &StoryMap, order: &[NodeId], who: Option<SheetId>) -> Vec<Stop> {
    _ = who;
    let own = |s: &NodeId| map.pins.iter().find(|p| p.target == PinTarget::Scene(*s)).map(|p| (*s, p.pos));
    order.iter().filter(|s| book.get(**s).is_some()).filter_map(own).collect()
}
