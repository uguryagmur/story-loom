//! What the side panel tells about a stretch of the story or a thread, worked out once.

use crate::views::loom::layer::Target;
use loom_core::{
    NodeId, Status,
    story::{Story, Thread, ThreadId},
};
use std::ops::Range;

/// Threads with the number of their scenes, most first.
pub type Tally = Vec<(ThreadId, usize)>;

#[derive(Debug, PartialEq)]
pub enum Facts {
    Stretch(Stretch),
    Thread(Course),
    /// There is nothing to count.
    None,
}

/// About a book, part or chapter.
#[derive(Debug, Default, PartialEq)]
pub struct Stretch {
    pub scenes: usize,
    pub chapters: usize,
    pub words: usize,
    /// Scenes by status, in the order of [`Status::ALL`].
    pub status: [usize; 5],
    pub people: Tally,
    pub plots: Tally,
}

/// The way of a character, place or plotline through the story.
#[derive(Debug, Default, PartialEq)]
pub struct Course {
    /// Of every shown book with its number from 0: scenes with the thread, and all scenes.
    pub books: Vec<(NodeId, usize, usize, usize)>,
    pub first: Option<usize>,
    pub last: Option<usize>,
    /// The last scene before the longest absence and the first one after it.
    pub away: Option<(usize, usize)>,
    /// Who shares the most scenes with it.
    pub with: Tally,
}

impl Facts {
    pub fn of(story: &Story, target: Target) -> Self {
        match target {
            Target::Node(id) if story.position(id).is_none() => Self::Stretch(stretch(story, id)),
            Target::Thread(id) => story.thread(id).map_or(Self::None, |t| Self::Thread(course(story, t))),
            _ => Self::None,
        }
    }
}

fn stretch(story: &Story, id: NodeId) -> Stretch {
    let lists = [&story.books, &story.parts, &story.chapters];
    let mine: Vec<Range<usize>> =
        lists.into_iter().flatten().filter(|s| s.id == id).map(|s| s.scenes.clone()).collect();
    let inside = |i: usize| mine.iter().any(|r| r.contains(&i));
    let mut out = Stretch::default();
    for s in mine.iter().flat_map(|r| &story.scenes[r.clone()]) {
        out.scenes += 1;
        out.words += s.words as usize;
        let nth = Status::ALL.iter().position(|a| *a == s.status).unwrap_or(0);
        out.status[nth] += 1;
    }
    let mut chapters: Vec<NodeId> =
        story.chapters.iter().filter(|c| inside(c.scenes.start)).map(|c| c.id).collect();
    chapters.sort_unstable();
    chapters.dedup();
    out.chapters = chapters.len();
    let tally =
        |threads: &[Thread]| most(threads, |t| t.scenes.iter().filter(|s| inside(**s as usize)).count());
    (out.people, out.plots) = (tally(&story.characters), tally(&story.plotlines));
    out
}

fn course(story: &Story, thread: &Thread) -> Course {
    let mut books: Vec<(NodeId, usize, usize, usize)> = vec![];
    for s in &story.books {
        let nth = story.scenes[s.scenes.start].book;
        let here = thread.scenes.iter().filter(|i| s.scenes.contains(&(**i as usize))).count();
        match books.iter_mut().find(|b| b.0 == s.id) {
            Some(b) => (b.2, b.3) = (b.2 + here, b.3 + s.scenes.len()),
            None => books.push((s.id, nth, here, s.scenes.len())),
        }
    }
    books.sort_unstable_by_key(|b| b.1);
    let mut has = vec![false; story.scenes.len()];
    thread.scenes.iter().for_each(|i| has[*i as usize] = true);
    let pairs = thread.scenes.windows(2).map(|w| (w[0] as usize, w[1] as usize)).filter(|(a, b)| b - a > 1);
    let mut with = most(&story.characters, |t| t.scenes.iter().filter(|i| has[**i as usize]).count());
    with.retain(|(id, _)| *id != thread.id);
    Course {
        books,
        first: thread.scenes.first().map(|i| *i as usize),
        last: thread.scenes.last().map(|i| *i as usize),
        // The first of several equally long ones.
        away: pairs.rev().max_by_key(|(a, b)| b - a),
        with,
    }
}

fn most(threads: &[Thread], count: impl Fn(&Thread) -> usize) -> Tally {
    let mut out: Tally = threads.iter().map(|t| (t.id, count(t))).filter(|t| t.1 > 0).collect();
    out.sort_by_key(|t| std::cmp::Reverse(t.1));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use loom_core::{Counts, moment::Order};

    #[test]
    fn a_thread_is_followed_through_the_series() {
        let b = sample::series();
        let story = Story::new(&b, Order::Reading, &mut Counts::default(), |_| true);
        let ela = &story.characters[0];
        let Facts::Thread(c) = Facts::of(&story, Target::Thread(ela.id)) else { panic!() };
        assert_eq!(c.books.iter().map(|b| b.3).collect::<Vec<_>>(), [21, 21, 13]);
        assert_eq!(c.books.iter().map(|b| b.2).sum::<usize>(), ela.scenes.len());
        assert_eq!(c.first, Some(0));
        let (from, to) = c.away.unwrap();
        assert!(ela.scenes.contains(&(from as u32)) && ela.scenes.contains(&(to as u32)));
        assert!((from + 1..to).all(|i| !ela.scenes.contains(&(i as u32))));
        let longest = ela.scenes.windows(2).map(|w| w[1] - w[0]).max().unwrap();
        assert_eq!(to - from, longest as usize);
        assert!(c.with.iter().all(|w| w.0 != ela.id) && c.with[0].1 >= c.with[1].1);
    }

    #[test]
    fn a_book_is_counted_also_in_several_stretches() {
        let b = sample::series();
        for order in [Order::Reading, Order::Story] {
            let story = Story::new(&b, order, &mut Counts::default(), |_| true);
            for (volume, scenes) in b.volumes().iter().zip([21, 21, 13]) {
                let Facts::Stretch(s) = Facts::of(&story, Target::Node(*volume)) else { panic!() };
                assert_eq!((s.scenes, s.status.iter().sum()), (scenes, scenes));
                assert_eq!(s.chapters, b.children(*volume).len());
                assert_eq!(s.words, Counts::default().words(&b, *volume));
                assert!(!s.people.is_empty() && !s.plots.is_empty());
            }
            let scene = story.scenes[4].id;
            assert_eq!(Facts::of(&story, Target::Node(scene)), Facts::None);
        }
    }

    #[test]
    fn someone_who_never_appears_has_no_course() {
        let mut b = sample::book();
        let id = b.add_sheet(loom_core::SheetKind::Character, "Işıl");
        let story = Story::new(&b, Order::Reading, &mut Counts::default(), |_| true);
        let Facts::Thread(c) = Facts::of(&story, Target::Thread(ThreadId::Character(id))) else { panic!() };
        assert_eq!((c.first, c.last, c.away, c.with.len()), (None, None, None, 0));
    }
}
