//! One open book: the book itself, its undo history, its file and when it is saved.

use crate::{clock, cx::Nav, images::Images};
use loom_core::{
    Book, Counts, History, progress,
    store::{Backups, BookFile, Key, Saver, StoreError},
};
use loom_spell::{Place, Speller};
use std::{
    path::PathBuf,
    sync::mpsc::{Receiver, channel},
    thread,
};

/// Seconds without a change after which the book is saved.
const PAUSE: f64 = 2.0;
/// The longest time in seconds a change stays unsaved while the author goes on.
const LONGEST: f64 = 10.0;
/// Seconds until a failed save is tried again.
const RETRY: f64 = 10.0;
/// Seconds after which a save that brings no answer counts as failed. A disk that is asleep or a
/// lost network drive can keep a program waiting for minutes, and she must know.
const SILENCE: f64 = 20.0;

/// Changes that count as writing, by their name in the undo history. Everything else, such as
/// import, paste, restored versions and moved or deleted scenes, moves words but writes none.
const WRITING: [&str; 4] = ["typing", "deleting", "smart punctuation", "spelling"];

pub struct Session {
    pub book: Book,
    pub history: History,
    pub revision: u64,
    pub saved: u64,
    pub counts: Counts,
    pub images: Images,
    /// Marks nothing until its dictionary is there, see [`Session::spell`].
    pub speller: Speller,
    /// The dictionary on its way, and whether it was asked for.
    dictionary: Option<Receiver<Speller>>,
    asked: bool,
    pub nav: Nav,
    /// `None` only in tests and screenshots.
    pub saver: Option<Saver>,
    pub path: Option<PathBuf>,
    /// The key of a book with a password, to give it to copies and backups.
    pub key: Option<Key>,
    /// Why the last save failed; `None` once a save has worked.
    pub problem: Option<StoreError>,
    /// Why the last backup failed.
    pub backup_problem: Option<StoreError>,
    timer: Timer,
    /// Since when a save has brought no answer.
    waiting: Option<f64>,
    /// The saver does not answer.
    silent: bool,
    /// The last save has failed, so there is no answer to wait for.
    failed: bool,
    /// Words of the book and the revision they were counted at.
    words: usize,
    counted: u64,
    /// The last minute that was added to the writing time.
    minute: String,
}

/// What came back from the background since the last look.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct News {
    pub saved: bool,
    pub failed: bool,
    /// A backup failed for the first time.
    pub no_backup: bool,
    /// The file had been moved, renamed or deleted; it is there again.
    pub was_gone: bool,
}

/// Decides when to save. All times are in seconds.
#[derive(Default)]
struct Timer {
    seen: u64,
    /// The revision that was last given to the saver.
    asked: u64,
    first_change: f64,
    last_change: f64,
    retry: Option<f64>,
}

impl Timer {
    fn look(&mut self, revision: u64, now: f64) {
        if revision != self.seen {
            if self.seen == self.asked {
                self.first_change = now;
            }
            (self.seen, self.last_change) = (revision, now);
        }
    }
    /// Seconds until the next save; `None` if there is nothing to save.
    fn wait(&self, now: f64) -> Option<f64> {
        let changed = self.seen != self.asked;
        let due = changed.then_some((self.last_change + PAUSE).min(self.first_change + LONGEST));
        self.retry.or(due).map(|at| at - now)
    }
}

impl Session {
    pub fn new(book: Book, path: Option<PathBuf>, saver: Option<Saver>) -> Self {
        let nav = Nav::at(book.scenes().first().copied());
        let mut counts = Counts::default();
        Self {
            speller: Speller::new(book.language),
            dictionary: None,
            asked: false,
            words: counts.total(&book),
            book,
            history: History::default(),
            revision: 0,
            saved: 0,
            counts,
            images: Images::default(),
            nav,
            saver,
            path,
            key: None,
            problem: None,
            backup_problem: None,
            timer: Timer::default(),
            waiting: None,
            silent: false,
            failed: false,
            counted: 0,
            minute: String::new(),
        }
    }
    /// A book with its file. `notify` is called from another thread when a save is done.
    pub fn open(
        book: Book,
        file: BookFile,
        backups: Option<Backups>,
        notify: impl Fn() + Send + 'static,
    ) -> Self {
        let (path, key) = (file.path().to_owned(), file.key.clone());
        let saver = Saver::new(file, backups, notify);
        Self { key, ..Self::new(book, Some(path), Some(saver)) }
    }

    /// Fits the speller to the language of the book, which can also change by undo. A dictionary
    /// in a file is read beside the window; `wake` is called from there when it is ready.
    /// Returns whether the speller is another one now.
    pub fn spell(&mut self, wake: impl FnOnce() + Send + 'static) -> bool {
        let language = self.book.language;
        let changed = self.speller.language() != language;
        if changed {
            (self.speller, self.asked) = (Speller::new(language), false);
        }
        if !std::mem::replace(&mut self.asked, true) {
            let is_file = matches!(loom_spell::place(language), Place::File(_));
            self.dictionary = is_file.then(|| {
                let (send, receive) = channel();
                thread::spawn(move || {
                    // Nobody may wait for it any more.
                    _ = send.send(Speller::open(language));
                    wake();
                });
                receive
            });
        }
        let Some(ready) = self.dictionary.as_ref().and_then(|d| d.try_recv().ok()) else { return changed };
        (self.speller, self.dictionary) = (ready, None);
        true
    }

    pub fn unsaved(&self) -> bool {
        self.revision != self.saved
    }
    pub fn words(&self) -> usize {
        self.words
    }

    // --- saving ----------------------------------------------------------------------------

    /// Collects finished saves and starts the next one when it is time.
    pub fn tick(&mut self, now: f64) -> News {
        let mut news = News::default();
        while let Some(done) = self.saver.as_ref().and_then(Saver::poll) {
            (self.waiting, self.silent) = (None, false);
            match done.result {
                Ok(()) => {
                    self.saved = self.saved.max(done.revision);
                    (self.problem, self.timer.retry) = (None, None);
                    news = News { saved: true, failed: false, ..news };
                }
                Err(e) => {
                    // Waiting does not help against another version of the file.
                    let retry = !matches!(e, StoreError::ChangedOutside);
                    self.timer.retry = retry.then_some(now + RETRY);
                    self.problem = Some(e);
                    self.failed = done.revision >= self.timer.asked;
                    news.failed = true;
                }
            }
            news.was_gone |= done.was_gone;
            news.no_backup |= done.backup_error.is_some() && self.backup_problem.is_none();
            self.backup_problem = done.backup_error;
        }
        if self.saver.is_none() || self.saved >= self.timer.asked || self.failed {
            self.waiting = None;
        } else if now - *self.waiting.get_or_insert(now) >= SILENCE {
            // She is told once, and again if she tries again.
            self.waiting = Some(f64::INFINITY);
            self.problem = Some(StoreError::Io(std::io::ErrorKind::TimedOut.into()));
            (self.silent, news.failed) = (true, true);
        }
        self.timer.look(self.revision, now);
        if self.next_save(now).is_some_and(|wait| wait <= 0.0) {
            self.save(false);
        }
        news
    }
    /// Seconds until the next save, if one is planned.
    pub fn next_save(&self, now: f64) -> Option<f64> {
        self.saver.as_ref().and_then(|_| self.timer.wait(now))
    }
    /// Seconds until the app should look again.
    pub fn next_look(&self, now: f64) -> Option<f64> {
        let answer = self.waiting.filter(|since| since.is_finite()).map(|since| since + SILENCE - now);
        let times = [self.next_save(now), answer].into_iter().flatten();
        times.min_by(f64::total_cmp)
    }
    /// Whether the last save has brought no answer.
    pub fn is_silent(&self) -> bool {
        self.silent
    }
    /// Whether a save is under way that may still be answered.
    pub fn is_saving(&self) -> bool {
        self.waiting.is_some_and(f64::is_finite)
    }
    /// Gives up a saver that does not answer; to end it properly would wait for the disk.
    pub fn let_go(&mut self) {
        if self.silent {
            self.abandon();
        }
    }
    /// Gives up the file with everything that is not saved in it.
    pub fn abandon(&mut self) {
        self.silent = false;
        if let Some(saver) = self.saver.take() {
            saver.abandon();
        }
    }
    /// Takes back a decision to save over another version that has not been carried out.
    pub fn discard_saves(&self) {
        if let Some(saver) = &self.saver {
            saver.discard();
        }
    }
    /// Saves without waiting, unless that is happening already or there is nothing to save.
    pub fn save_now(&mut self) {
        if self.unsaved() && (self.timer.asked != self.revision || self.problem.is_some()) {
            self.save(false);
        }
    }
    /// Saves although the file was changed outside. The other version is kept beside it.
    pub fn save_over(&mut self) {
        self.save(true);
    }
    fn save(&mut self, over: bool) {
        let Some(saver) = &self.saver else { return };
        self.timer.seen = self.revision;
        self.timer.asked = self.revision;
        self.timer.retry = None;
        (self.waiting, self.failed) = (None, false);
        if over {
            saver.save_over(self.book.clone(), self.revision);
        } else {
            saver.save(self.book.clone(), self.revision);
        }
    }

    /// Saves with another password from now on. Returns the revision that has it.
    pub fn set_key(&mut self, key: Option<Key>) -> u64 {
        self.key.clone_from(&key);
        if let Some(saver) = &self.saver {
            saver.set_key(key);
        }
        // A save that is under way still has the old key: only a newer revision proves the change.
        self.revision += 1;
        self.counted = self.revision;
        self.save(false);
        self.revision
    }
    /// Goes on in another file that holds the book as it was at `revision`.
    pub fn move_to(&mut self, path: PathBuf, saver: Saver, revision: u64) {
        self.abandon();
        (self.path, self.saver) = (Some(path), Some(saver));
        self.waiting = None;
        (self.saved, self.timer.asked) = (revision, revision);
        (self.problem, self.timer.retry) = (None, None);
    }

    // --- the writing record ----------------------------------------------------------------

    /// Notes the words and the time of a change in the history of the day. `label` is the name
    /// of the change in the undo history. The record is saved together with the change.
    pub fn count(&mut self, label: Option<&'static str>) {
        self.tally(label, false);
    }
    /// Notes that a change was undone or redone: words go or come back, but none are written.
    pub fn count_step(&mut self, label: Option<&'static str>) {
        self.tally(label, true);
    }
    fn tally(&mut self, label: Option<&'static str>, step: bool) {
        if self.counted == self.revision {
            return;
        }
        self.counted = self.revision;
        if self.book.editorial.is_some() {
            return; // how long an editor worked is not the author's business
        }
        let words = self.counts.total(&self.book);
        let before = std::mem::replace(&mut self.words, words);
        let now = clock::now();
        let today = clock::today();
        if label.is_some_and(|l| WRITING.contains(&l)) {
            let added = self.book.days.get(&today).map_or(0, |d| d.added);
            progress::record(&mut self.book, &today, before, words);
            if let Some(day) = self.book.days.get_mut(&today).filter(|_| step) {
                day.added = added;
            }
            self.nav.written += words as i64 - before as i64;
        }
        if self.minute != now {
            progress::add_minutes(&mut self.book, &today, 1);
            self.minute = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{Day, Language};

    /// Changes at these times, then the times of the saves until `end`, in tenths of a second.
    fn saves(changes: &[u32], end: u32) -> Vec<u32> {
        let (mut timer, mut revision, mut out) = (Timer::default(), 0, vec![]);
        for tenth in 0..end {
            let now = f64::from(tenth) / 10.0;
            revision += u64::from(changes.contains(&tenth));
            timer.look(revision, now);
            if timer.wait(now).is_some_and(|w| w <= 1e-9) {
                out.push(tenth);
                timer.asked = revision;
            }
        }
        assert_eq!(timer.wait(1e9), None, "everything is saved");
        out
    }

    #[test]
    fn saves_after_a_pause_and_regularly_while_typing() {
        assert_eq!(saves(&[], 500), [0; 0]);
        assert_eq!(saves(&[10], 500), [30]);
        assert_eq!(saves(&[10, 20, 35], 500), [55]);
        let typing: Vec<u32> = (100..=400).collect();
        assert_eq!(saves(&typing, 500), [200, 301, 402], "every ten seconds, then at the end");
    }

    #[test]
    fn a_failed_save_is_tried_again() {
        let mut timer = Timer { retry: Some(15.0), ..Timer::default() };
        timer.look(1, 6.0);
        assert_eq!(timer.wait(6.0), Some(9.0));
        assert_eq!(timer.wait(16.0), Some(-1.0));
    }

    #[test]
    fn only_writing_counts_as_writing() {
        clock::fix("2027-03-04T09:30");
        let mut s = Session::new(Book::new("", "", Language::Turkish), None, None);
        let scene = s.book.scenes()[0];
        let change = |s: &mut Session, text: &str, label| {
            s.book.node_mut(scene).text = text.into();
            s.revision += 1;
            s.count(Some(label));
        };
        change(&mut s, "bir iki üç", "typing");
        change(&mut s, "bir iki üç dört beş altı yedi", "import");
        change(&mut s, "bir iki üç dört beş altı", "deleting");
        assert_eq!(s.book.days["2027-03-04"], Day { net: 2, added: 3, minutes: 1 });
        assert_eq!((s.nav.written, s.words()), (2, 6));
        clock::fix("2027-03-05T00:01");
        change(&mut s, "bir", "paste");
        assert_eq!(s.book.days["2027-03-05"], Day { net: 0, added: 0, minutes: 1 });
        s.count(Some("typing"));
        assert_eq!(s.book.days.len(), 2, "nothing changed since");
    }
}
