//! Who and what is there at the moment of the story that the playhead stands on.

use crate::{
    playback::Moment,
    views::publish::books::{Shelved, shelf},
};
use loom_core::{Book, NodeId, SheetId, Span};
use std::collections::{BTreeSet, HashSet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Presence {
    pub here: bool,
    /// Starts in this scene.
    pub new: bool,
    /// This scene is the last one.
    pub ending: bool,
    /// The scene before was the last one.
    pub ended: bool,
}

pub fn of(span: &Span, moment: &Moment) -> Presence {
    let Some(now) = moment.place() else {
        return Presence { here: moment.line.touches(span), new: false, ending: false, ended: false };
    };
    let reach = moment.line.reach(span);
    let here = reach.contains(&now);
    let before = moment.now.and_then(|now| moment.line.shown.get(now.checked_sub(1)?));
    // What ends before it starts was never there.
    let last = reach.clone().next_back().and_then(|last| moment.line.order.get(last));
    let ended = !here && span.until.is_some() && last.is_some() && last == before;
    let new = here && span.from.is_some() && reach.start == now;
    Presence { here, new, ending: here && span.until.is_some() && reach.end == now + 1, ended }
}

/// Why a span does not do what the author may expect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trouble {
    /// The scene at an end was deleted; the nearest one that is left counts, if there is one.
    SceneGone,
    /// It ends before it starts in this order, so it never shows.
    Backwards,
}
pub fn trouble(span: &Span, moment: &Moment) -> Option<Trouble> {
    let line = &moment.line;
    if line.ends.is_cut(span) {
        return Some(Trouble::SceneGone);
    }
    (!line.order.is_empty() && line.reach(span).is_empty()).then_some(Trouble::Backwards)
}

/// The books of a series, and whether a span holds in one of their scenes.
pub fn books(book: &Book, span: &Span, moment: &Moment) -> Vec<(Shelved, bool)> {
    let order = &moment.line.order;
    let there: HashSet<NodeId> = order[moment.line.reach(span)].iter().copied().collect();
    let holds = |volume: NodeId| book.scenes_in(volume).iter().any(|s| there.contains(s));
    shelf(book)
        .into_iter()
        .map(|b| {
            let on = holds(b.id);
            (b, on)
        })
        .collect()
}

/// The characters who take part in the current scene.
pub fn cast(book: &Book, moment: &Moment) -> BTreeSet<SheetId> {
    let Some(scene) = moment.scene().and_then(|id| book.get(id)) else { return BTreeSet::new() };
    scene.characters.iter().copied().chain(scene.pov).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{playback::Line, sample};
    use loom_core::moment::Order;
    use std::sync::Arc;

    fn line(b: &Book, order: Order) -> Arc<Line> {
        Arc::new(Line::new(b, order, None))
    }

    #[test]
    fn a_span_starts_ends_and_is_new_in_the_right_scenes() {
        let mut b = sample::book();
        let s = b.scenes(); // the story starts with s[5]
        let states = |b: &Book, order: Order, span: Span| -> String {
            let line = line(b, order);
            let state =
                |now| match of(&span, &Moment { line: line.clone(), now: Some(now), ..Moment::default() }) {
                    Presence { here: false, ended: true, .. } => 'x',
                    Presence { here: false, .. } => '.',
                    Presence { new: true, ending: true, .. } => '1',
                    Presence { new: true, .. } => 'n',
                    Presence { ending: true, .. } => 'e',
                    _ => '=',
                };
            (0..line.shown.len()).map(state).collect()
        };
        let span = |from: usize, until: usize| Span { from: Some(s[from]), until: Some(s[until]) };
        assert_eq!(states(&b, Order::Reading, span(1, 3)), ".n=ex...");
        assert_eq!(states(&b, Order::Story, span(1, 3)), "..n=ex..");
        assert_eq!(states(&b, Order::Reading, span(3, 5)), "...n=ex.");
        assert_eq!(states(&b, Order::Story, span(3, 5)), "........");
        assert_eq!(states(&b, Order::Reading, span(2, 2)), "..1x....");
        assert_eq!(states(&b, Order::Reading, Span::default()), "========");

        let reading = Moment { line: line(&b, Order::Reading), now: None, ..Moment::default() };
        let story = Moment { line: line(&b, Order::Story), now: None, ..Moment::default() };
        assert_eq!((trouble(&span(3, 5), &reading), of(&span(3, 5), &story).here), (None, true));
        assert_eq!(trouble(&span(3, 5), &story), Some(Trouble::Backwards));

        b.trash_node(s[1]);
        assert_eq!(states(&b, Order::Reading, span(1, 3)), ".nex...", "it starts with the next scene");
        assert_eq!(states(&b, Order::Reading, span(0, 1)), "1x.....", "it ends with the one before");
        assert_eq!(states(&b, Order::Reading, span(1, 1)), ".......", "nothing is left");
        let open = Span { from: None, until: Some(s[2]) };
        assert_eq!(states(&b, Order::Reading, open), "=ex....", "left open on purpose");
        let reading = Moment { line: line(&b, Order::Reading), now: Some(0), ..Moment::default() };
        assert_eq!(trouble(&span(1, 3), &reading), Some(Trouble::SceneGone));
        assert_eq!(trouble(&Span::default(), &reading), None);
        assert_eq!(cast(&b, &reading).len(), 2);
        assert!(cast(&b, &story).is_empty());
    }

    #[test]
    fn one_book_shows_what_holds_in_any_of_its_scenes() {
        let b = sample::series();
        let scenes: Vec<_> = b.volumes().iter().map(|v| b.scenes_in(*v)).collect();
        let holds = |i: usize, span: Span| {
            let line = Arc::new(Line::new(&b, Order::Reading, Some(b.volumes()[i])));
            of(&span, &Moment { line, now: None, ..Moment::default() }).here
        };
        let span = |from, until| Span { from, until };
        let all = Moment { line: line(&b, Order::Reading), now: None, ..Moment::default() };
        let within = |span: Span| {
            let shown = [0, 1, 2].map(|i| holds(i, span));
            let listed: Vec<bool> = books(&b, &span, &all).iter().map(|b| b.1).collect();
            assert_eq!(listed, shown);
            shown
        };
        assert_eq!(within(Span::default()), [true; 3]);
        assert_eq!(within(span(Some(scenes[1][3]), Some(scenes[1][4]))), [false, true, false]);
        assert_eq!(within(span(None, scenes[0].last().copied())), [true, false, false]);
        assert_eq!(within(span(Some(scenes[1][20]), None)), [false, true, true]);
        assert_eq!(within(span(Some(scenes[2][0]), Some(scenes[0][0]))), [false; 3], "backwards");
    }
}
