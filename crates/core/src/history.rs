//! Undo and redo for everything, by keeping earlier versions of the whole book.
//!
//! That is cheap because a clone of a [`Book`] shares all parts that did not change.

use crate::{Book, Pos, TextRef};
use std::time::{Duration, Instant};

const STEPS: usize = 300;
const PAUSE: Duration = Duration::from_millis(1200);

/// Where the cursor was, to put it back after an undo.
pub type Place = Option<(TextRef, Pos)>;

#[derive(Clone)]
struct Step {
    label: &'static str,
    book: Book,
    place: Place,
}

#[derive(Default)]
pub struct History {
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// Typing that belongs together is undone together.
    run: Option<(&'static str, Option<TextRef>, Instant)>,
}

impl History {
    /// Call before a change. `label` is shown in the menu: "Undo move scene".
    pub fn record(&mut self, book: &Book, label: &'static str, place: Place) {
        self.run = None;
        self.push(book, label, place);
    }

    /// Like [`History::record`], but joins changes with the same label in the same scene
    /// until the author pauses. Used for typing and for dragging.
    pub fn record_run(&mut self, book: &Book, label: &'static str, place: Place) {
        let now = Instant::now();
        let scene = place.map(|p| p.0);
        let joins = self.run.is_some_and(|(l, s, t)| l == label && s == scene && now - t < PAUSE);
        if !joins {
            self.push(book, label, place);
        }
        self.run = Some((label, scene, now));
    }

    /// Ends a typing run, so that the next change is undone separately.
    pub fn end_run(&mut self) {
        self.run = None;
    }

    fn push(&mut self, book: &Book, label: &'static str, place: Place) {
        self.redo.clear();
        self.undo.push(Step { label, book: book.clone(), place });
        if self.undo.len() > STEPS {
            self.undo.remove(0);
        }
    }

    pub fn undo_label(&self) -> Option<&'static str> {
        self.undo.last().map(|s| s.label)
    }
    pub fn redo_label(&self) -> Option<&'static str> {
        self.redo.last().map(|s| s.label)
    }

    pub fn undo(&mut self, book: &mut Book, place: Place) -> Option<Place> {
        Self::swap(&mut self.undo, &mut self.redo, book, place, &mut self.run)
    }
    pub fn redo(&mut self, book: &mut Book, place: Place) -> Option<Place> {
        Self::swap(&mut self.redo, &mut self.undo, book, place, &mut self.run)
    }

    fn swap(
        from: &mut Vec<Step>,
        to: &mut Vec<Step>,
        book: &mut Book,
        place: Place,
        run: &mut Option<(&'static str, Option<TextRef>, Instant)>,
    ) -> Option<Place> {
        *run = None;
        let mut step = from.pop()?;
        // The writing record is not part of undo: words written today stay counted.
        step.book.days.clone_from(&book.days);
        // Neither is the name of its backup folder, which a copy gets anew.
        step.book.uid.clone_from(&book.uid);
        let current = std::mem::replace(book, step.book);
        to.push(Step { label: step.label, book: current, place });
        Some(step.place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Format, Language};

    fn typed(h: &mut History, b: &mut Book, s: &str) {
        let scene = b.scenes()[0];
        let end = b.node(scene).text.end();
        h.record_run(b, "typing", Some((TextRef::Scene(scene), end)));
        b.node_mut(scene).text.insert(end..end, s, Format::default());
    }

    #[test]
    fn typing_is_undone_in_runs() {
        let (mut h, mut b) = (History::default(), Book::new("", "", Language::Turkish));
        let scene = b.scenes()[0];
        typed(&mut h, &mut b, "a");
        typed(&mut h, &mut b, "b");
        h.end_run();
        typed(&mut h, &mut b, "c");
        h.record(&b, "rename", None);
        b.title = "New".into();
        assert_eq!(h.undo_label(), Some("rename"));
        h.undo(&mut b, None);
        assert_eq!((b.title.as_str(), b.node(scene).text.plain()), ("", "abc".into()));
        assert_eq!(h.undo(&mut b, None), Some(Some((TextRef::Scene(scene), Pos::new(0, 2)))));
        assert_eq!(b.node(scene).text.plain(), "ab");
        h.undo(&mut b, None);
        assert!(b.node(scene).text.is_empty());
        assert!(h.undo(&mut b, None).is_none());
        for _ in 0..3 {
            h.redo(&mut b, None);
        }
        assert_eq!((b.title.as_str(), b.node(scene).text.plain()), ("New", "abc".into()));
        assert_eq!(h.redo_label(), None);
    }

    #[test]
    fn undo_keeps_the_backup_folder() {
        let (mut h, mut b) = (History::default(), Book::new("", "", Language::Turkish));
        typed(&mut h, &mut b, "a");
        // The first save gives the book its name for backups.
        b.uid = "0123".into();
        h.undo(&mut b, None);
        assert_eq!(b.uid, "0123");
        b.uid = "4567".into();
        h.redo(&mut b, None);
        assert_eq!(b.uid, "4567");
    }

    #[test]
    fn a_new_change_clears_redo() {
        let (mut h, mut b) = (History::default(), Book::new("", "", Language::Turkish));
        typed(&mut h, &mut b, "a");
        h.undo(&mut b, None);
        typed(&mut h, &mut b, "b");
        assert_eq!(h.redo_label(), None);
    }
}
