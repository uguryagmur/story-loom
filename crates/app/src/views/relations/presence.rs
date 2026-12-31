//! Who and what is there at the moment of the story that the playhead stands on.

use crate::playback::Moment;
use loom_core::{Book, SheetId, Span};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Presence {
    pub here: bool,
    /// Starts in this scene.
    pub new: bool,
    /// This scene is the last one.
    pub ending: bool,
}

pub fn of(span: &Span, moment: &Moment) -> Presence {
    let Some(now) = moment.now else { return Presence { here: true, new: false, ending: false } };
    let here = span.covers(&moment.order, now);
    let scene = moment.scene();
    Presence { here, new: here && span.from == scene, ending: here && span.until == scene }
}

/// Why a span does not do what the author may expect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trouble {
    /// An end points to a scene that was deleted; it counts as open.
    SceneGone,
    /// It ends before it starts in this order, so it never shows.
    Backwards,
}
pub fn trouble(span: &Span, moment: &Moment) -> Option<Trouble> {
    let place = |id| moment.order.iter().position(|s| *s == id);
    let (from, until) = (span.from.map(place), span.until.map(place));
    match (from, until) {
        (Some(None), _) | (_, Some(None)) => Some(Trouble::SceneGone),
        (Some(from), Some(until)) if from > until => Some(Trouble::Backwards),
        _ => None,
    }
}

/// The characters who take part in the current scene.
pub fn cast(book: &Book, moment: &Moment) -> BTreeSet<SheetId> {
    let Some(scene) = moment.scene().and_then(|id| book.get(id)) else { return BTreeSet::new() };
    scene.characters.iter().copied().chain(scene.pov).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use loom_core::moment::Order;

    #[test]
    fn a_span_starts_ends_and_is_new_in_the_right_scenes() {
        let mut b = sample::book();
        let s = b.scenes(); // the story starts with s[5]
        let states = |b: &Book, order: Order, span: Span| -> String {
            let order = order.scenes(b);
            let state = |now| match of(&span, &Moment { order: order.clone(), now: Some(now) }) {
                Presence { here: false, .. } => '.',
                Presence { new: true, ending: true, .. } => '1',
                Presence { new: true, .. } => 'n',
                Presence { ending: true, .. } => 'e',
                _ => '=',
            };
            (0..order.len()).map(state).collect()
        };
        let span = |from: usize, until: usize| Span { from: Some(s[from]), until: Some(s[until]) };
        assert_eq!(states(&b, Order::Reading, span(1, 3)), ".n=e....");
        assert_eq!(states(&b, Order::Story, span(1, 3)), "..n=e...");
        assert_eq!(states(&b, Order::Reading, span(3, 5)), "...n=e..");
        assert_eq!(states(&b, Order::Story, span(3, 5)), "........");
        assert_eq!(states(&b, Order::Reading, span(2, 2)), "..1.....");
        assert_eq!(states(&b, Order::Reading, Span::default()), "========");

        let reading = Moment { order: Order::Reading.scenes(&b), now: None };
        let story = Moment { order: Order::Story.scenes(&b), now: None };
        assert_eq!((trouble(&span(3, 5), &reading), of(&span(3, 5), &story).here), (None, true));
        assert_eq!(trouble(&span(3, 5), &story), Some(Trouble::Backwards));

        b.trash_node(s[1]);
        assert_eq!(states(&b, Order::Reading, span(1, 3)), "==e....", "a deleted end is open");
        let reading = Moment { order: Order::Reading.scenes(&b), now: Some(0) };
        assert_eq!(trouble(&span(1, 3), &reading), Some(Trouble::SceneGone));
        assert_eq!(trouble(&Span::default(), &reading), None);
        assert_eq!(cast(&b, &reading).len(), 2);
        assert!(cast(&b, &story).is_empty());
    }
}
