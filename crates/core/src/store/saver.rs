//! Saving on a thread of its own.

use super::{Backups, BookFile, Key, StoreError};
use crate::Book;
use std::{
    collections::VecDeque,
    io,
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const BACKUP_EVERY: Duration = Duration::from_secs(10 * 60);

/// Result of a background save. `revision` is the number given to [`Saver::save`].
#[derive(Debug)]
pub struct Saved {
    pub revision: u64,
    pub result: Result<(), StoreError>,
    /// Why the last backup failed. The book itself is not affected.
    pub backup_error: Option<StoreError>,
    /// The file had been moved, renamed or deleted, and this save has made it again.
    pub was_gone: bool,
}

/// Saves in the background so that typing never waits for the disk.
/// Dropping it writes what is queued, too, but nobody learns of a failure.
pub struct Saver {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<Result<(), StoreError>>>,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    wake: Condvar,
}

#[derive(Default)]
struct State {
    next: Option<Request>,
    key: Option<Option<Key>>,
    done: VecDeque<Saved>,
    /// The newest revision that nobody has heard about yet.
    waiting: Option<u64>,
    /// What has failed is not tried again.
    forget: bool,
    closing: bool,
}

struct Request {
    book: Book,
    revision: u64,
    over: bool,
}

impl Request {
    /// Newer text wins, but a decision to save over another version stays.
    fn after(mut self, older: Option<Request>) -> Self {
        self.over |= older.is_some_and(|o| o.over);
        self
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Saver {
    /// `notify` is called from the background thread whenever a result is ready.
    /// `backups` gets a dated copy now and when the last one is older than ten minutes.
    pub fn new(file: BookFile, backups: Option<Backups>, notify: impl Fn() + Send + 'static) -> Self {
        Self::start(file, backups, BACKUP_EVERY, notify)
    }

    fn start(
        file: BookFile,
        backups: Option<Backups>,
        every: Duration,
        notify: impl Fn() + Send + 'static,
    ) -> Self {
        let shared = Arc::new(Shared::default());
        let work = Worker { shared: shared.clone(), file, backups, every, last_backup: None };
        Self { shared, thread: Some(thread::spawn(move || work.run(notify))) }
    }

    /// Queues a save. A newer request replaces one that has not started.
    pub fn save(&self, book: Book, revision: u64) {
        self.queue(Request { book, revision, over: false });
    }
    /// Like [`BookFile::save_over`].
    pub fn save_over(&self, book: Book, revision: u64) {
        self.queue(Request { book, revision, over: true });
    }
    fn queue(&self, request: Request) {
        let mut state = self.shared.lock();
        let older = state.next.take();
        state.waiting = Some(request.revision);
        state.next = Some(request.after(older));
        self.shared.wake.notify_one();
    }

    /// Sets the password for every save that has not started.
    pub fn set_key(&self, key: Option<Key>) {
        self.shared.lock().key = Some(key);
    }
    pub fn poll(&self) -> Option<Saved> {
        let mut state = self.shared.lock();
        if let Some(saved) = state.done.pop_front() {
            return Some(saved);
        }
        // Without its thread nothing is written any more, and she must not go on unaware.
        let stopped = self.thread.as_ref().is_none_or(JoinHandle::is_finished);
        let revision = state.waiting.take_if(|_| stopped)?;
        let result = Err(stopped_unexpectedly());
        Some(Saved { revision, result, backup_error: None, was_gone: false })
    }

    /// Forgets everything that is not on disk yet, also a decision to save over another version.
    pub fn discard(&self) {
        let mut state = self.shared.lock();
        (state.next, state.waiting, state.forget) = (None, None, true);
        self.shared.wake.notify_one();
    }
    /// Discards and closes the file without waiting: the disk may never answer.
    pub fn abandon(mut self) {
        self.discard();
        self.thread = None;
    }

    /// Waits until everything queued is on disk and closes the file. If the last save had
    /// failed, it is tried once more.
    pub fn finish(mut self) -> Result<(), StoreError> {
        self.close()
    }
    /// Like [`Saver::finish`], but fails if the disk has not answered by then.
    pub fn finish_within(mut self, limit: Duration) -> Result<(), StoreError> {
        self.shared.lock().closing = true;
        self.shared.wake.notify_one();
        let start = Instant::now();
        while self.thread.as_ref().is_some_and(|t| !t.is_finished()) {
            if start.elapsed() >= limit {
                self.thread = None;
                return Err(io::Error::from(io::ErrorKind::TimedOut).into());
            }
            thread::sleep(Duration::from_millis(2));
        }
        self.close()
    }

    fn close(&mut self) -> Result<(), StoreError> {
        self.shared.lock().closing = true;
        self.shared.wake.notify_one();
        self.thread.take().map_or(Ok(()), |t| t.join().unwrap_or_else(|_| Err(stopped_unexpectedly())))
    }
}

fn stopped_unexpectedly() -> StoreError {
    io::Error::other("saving stopped unexpectedly").into()
}

impl Drop for Saver {
    fn drop(&mut self) {
        _ = self.close();
    }
}

struct Worker {
    shared: Arc<Shared>,
    file: BookFile,
    backups: Option<Backups>,
    every: Duration,
    last_backup: Option<Instant>,
}

impl Worker {
    fn run(mut self, notify: impl Fn()) -> Result<(), StoreError> {
        let mut opening_error = self.back_up();
        let mut failed: Option<Request> = None;
        loop {
            let mut state = self.shared.lock();
            while state.next.is_none() && !state.forget && !state.closing {
                state = self.shared.wake.wait(state).unwrap_or_else(PoisonError::into_inner);
            }
            let (next, key, closing) = (state.next.take(), state.key.take(), state.closing);
            if std::mem::take(&mut state.forget) {
                failed = None;
            }
            drop(state);
            if let Some(key) = key {
                self.file.key = key;
            }
            let request = match (next, failed.take()) {
                (Some(next), older) => next.after(older),
                (None, Some(older)) => older,
                (None, None) if closing => return Ok(()),
                (None, None) => continue,
            };
            let result =
                if request.over { self.file.save_over(&request.book) } else { self.file.save(&request.book) };
            let error = if result.is_ok() { self.back_up() } else { None };
            if closing {
                return result;
            }
            let revision = request.revision;
            if result.is_err() {
                failed = Some(request);
            }
            let backup_error = opening_error.take().or(error);
            let mut state = self.shared.lock();
            state.waiting.take_if(|r| *r == revision);
            let was_gone = std::mem::take(&mut self.file.was_gone);
            state.done.push_back(Saved { revision, result, backup_error, was_gone });
            drop(state);
            notify();
        }
    }

    /// Copies the file if it is time. After a failure the next save tries again.
    fn back_up(&mut self) -> Option<StoreError> {
        let backups = self.backups.as_ref()?;
        if self.last_backup.is_some_and(|t| t.elapsed() < self.every) {
            return None;
        }
        match backups.add(&self.file.uid, &self.file.real, jiff::Zoned::now().datetime()) {
            Ok(()) => {
                self.last_backup = Some(Instant::now());
                None
            }
            Err(e) => Some(e.into()),
        }
    }
}
