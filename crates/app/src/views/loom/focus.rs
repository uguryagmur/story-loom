//! What stands out: the scenes that pass the filter and belong to what is selected.

use super::layer::Target;
use eframe::egui::lerp;
use loom_core::{
    Book, NodeId,
    story::{Story, ThreadId},
};
use std::{collections::HashSet, rc::Rc};

/// Brightness of what is not in focus.
const DIM: f32 = 0.16;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Focus {
    /// `None` while everything is in focus.
    scenes: Option<Rc<[bool]>>,
    threads: Option<Rc<HashSet<ThreadId>>>,
    /// From 0, nothing dimmed yet, to 1.
    pub strength: f32,
}

impl Focus {
    /// `passes` holds the scenes that match the filter, if there is one.
    pub fn new(
        book: &Book,
        story: &Story,
        passes: Option<&HashSet<NodeId>>,
        selected: Option<Target>,
    ) -> Self {
        let n = story.scenes.len();
        let mut scenes = passes.map(|p| story.scenes.iter().map(|s| p.contains(&s.id)).collect::<Vec<_>>());
        let mut only = |keep: &dyn Fn(usize) -> bool| {
            let list = scenes.get_or_insert_with(|| vec![true; n]);
            list.iter_mut().enumerate().for_each(|(i, on)| *on &= keep(i));
        };
        let mut threads = None;
        match selected {
            Some(Target::Thread(id)) => {
                if let Some(thread) = story.thread(id) {
                    only(&|i| thread.scenes.binary_search(&(i as u32)).is_ok());
                    threads = Some([id].into());
                }
            }
            Some(Target::Node(id)) => match story.position(id) {
                // A scene keeps its place in the whole; only its threads stand out.
                Some(at) => threads = Some(threads_at(story, at..at + 1)),
                None => {
                    let lists = [&story.books, &story.parts, &story.chapters];
                    let mine = || lists.into_iter().flatten().filter(move |s| s.id == id);
                    if mine().next().is_some() {
                        only(&|i| mine().any(|s| s.scenes.contains(&i)));
                        threads = Some(mine().flat_map(|s| threads_at(story, s.scenes.clone())).collect());
                    }
                }
            },
            Some(Target::Note(id)) => {
                if let Some(range) = book.notes.get(&id).and_then(|n| story.covered(&n.span)) {
                    only(&|i| range.contains(&i));
                }
            }
            Some(Target::Link(id)) => {
                if let Some(l) = book.links.iter().find(|l| l.id == id) {
                    let ends = [l.from, l.to].map(|s| story.position(s));
                    only(&|i| ends.contains(&Some(i)));
                }
            }
            Some(Target::Crossing(..)) | None => {}
        }
        Self { scenes: scenes.map(Rc::from), threads: threads.map(Rc::new), strength: 1.0 }
    }

    pub fn is_everything(&self) -> bool {
        self.scenes.is_none() && self.threads.is_none()
    }
    fn light(&self, on: bool) -> f32 {
        if on { 1.0 } else { lerp(1.0..=DIM, self.strength) }
    }
    /// The brightness of a scene, up to 1.
    pub fn scene(&self, at: usize) -> f32 {
        self.light(self.has(at))
    }
    pub fn thread(&self, id: ThreadId) -> f32 {
        self.light(self.threads.as_ref().is_none_or(|t| t.contains(&id)))
    }
    /// Whether a scene is in focus.
    pub fn has(&self, at: usize) -> bool {
        self.scenes.as_ref().is_none_or(|s| s.get(at).is_some_and(|on| *on))
    }
    /// How many scenes are in focus, if not all.
    pub fn count(&self) -> Option<usize> {
        self.scenes.as_ref().map(|s| s.iter().filter(|on| **on).count())
    }
}

/// The threads that run through some scenes.
fn threads_at(story: &Story, scenes: std::ops::Range<usize>) -> HashSet<ThreadId> {
    let inside = |t: &&loom_core::story::Thread| {
        let next = t.scenes.partition_point(|s| (*s as usize) < scenes.start);
        t.scenes.get(next).is_some_and(|s| (*s as usize) < scenes.end)
    };
    story.threads().filter(inside).map(|t| t.id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use loom_core::{Counts, StoryNote, moment::Order};

    fn lit(f: &Focus, story: &Story) -> Vec<usize> {
        (0..story.scenes.len()).filter(|i| f.has(*i)).collect()
    }

    #[test]
    fn what_is_selected_stands_out() {
        let mut b = sample::book();
        let story = Story::new(&b, Order::Reading, &mut Counts::default(), |_| true);
        let focus = |b: &Book, target| Focus::new(b, &story, None, target);
        assert!(focus(&b, None).is_everything());

        let suna = story.characters[1].id;
        let f = focus(&b, Some(Target::Thread(suna)));
        assert_eq!(lit(&f, &story), [0, 1, 3, 5, 7]);
        assert_eq!((f.thread(suna), f.thread(story.characters[0].id)), (1.0, DIM));
        assert_eq!(f.count(), Some(5));

        let scene = story.scenes[3].id;
        let f = focus(&b, Some(Target::Node(scene)));
        assert_eq!(f.count(), None, "a scene leaves the others alone");
        let (debt, search) = (story.plotlines[2].id, story.plotlines[0].id);
        assert_eq!((f.thread(debt), f.thread(search)), (1.0, DIM));

        let f = focus(&b, Some(Target::Node(story.chapters[1].id)));
        assert_eq!(lit(&f, &story), [2, 3]);
        assert_eq!((f.thread(debt), f.thread(story.plotlines[1].id)), (1.0, DIM));

        let note = b.new_id();
        let span = loom_core::Span { from: Some(story.scenes[4].id), until: Some(story.scenes[6].id) };
        b.notes.insert(note, StoryNote { span, ..StoryNote::default() });
        assert_eq!(lit(&focus(&b, Some(Target::Note(note))), &story), [4, 5, 6]);
        let link = b.links[0].id;
        assert_eq!(lit(&focus(&b, Some(Target::Link(link))), &story), [0, 7]);
        b.links.clear();
        assert!(focus(&b, Some(Target::Link(link))).is_everything(), "deleted in the meantime");
    }

    #[test]
    fn filter_and_selection_go_together() {
        let b = sample::book();
        let story = Story::new(&b, Order::Reading, &mut Counts::default(), |_| true);
        let passes: HashSet<_> = [0, 2, 3].map(|i: usize| story.scenes[i].id).into();
        let suna = Some(Target::Thread(story.characters[1].id));
        assert_eq!(lit(&Focus::new(&b, &story, Some(&passes), None), &story), [0, 2, 3]);
        let mut f = Focus::new(&b, &story, Some(&passes), suna);
        assert_eq!(lit(&f, &story), [0, 3]);
        assert_eq!((f.scene(0), f.scene(1)), (1.0, DIM));
        f.strength = 0.0;
        assert_eq!(f.scene(1), 1.0, "fades in");
    }
}
