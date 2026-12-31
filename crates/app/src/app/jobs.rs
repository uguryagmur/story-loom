//! Slow work beside the window: reading and writing whole books, making keys.

use super::names;
use crate::{
    dialogs::password::Secret,
    i18n,
    prefs::{Prefs, Recent, file_name},
};
use eframe::egui::Context;
use loom_core::{
    Book,
    store::{BookFile, Key, StoreError, uid_of},
};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, TryRecvError, channel},
    thread,
    time::Duration,
};

/// How long opening a book waits for the disk of another one.
const OTHER_DISK: Duration = Duration::from_secs(5);

/// A book file to open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub path: PathBuf,
    /// Folder and name of a new file for an earlier version, which never opens itself.
    pub copy: Option<(PathBuf, String)>,
}
impl Source {
    pub fn book(path: PathBuf) -> Self {
        Self { path, copy: None }
    }
}

/// A new book to write to disk.
pub struct Fresh {
    pub book: Book,
    pub folder: PathBuf,
    pub password: Option<Secret>,
    /// Goes on with the import dialog.
    pub import: bool,
}

/// A book that is ready to be shown.
pub struct Ready {
    pub file: BookFile,
    pub book: Book,
    pub import: bool,
    /// It was made from an earlier version.
    pub copy: bool,
}

pub enum Done {
    Opened(Source, Result<Box<Ready>, StoreError>),
    Created(Result<Box<Ready>, StoreError>),
    /// "Save as", with the revision that was written.
    Moved(u64, Result<BookFile, StoreError>),
    /// The author's version was written beside one that came from outside.
    SetAside(Result<PathBuf, StoreError>),
    /// The new key, once the old password was right.
    Key(Result<Option<Key>, StoreError>),
    /// The backups of a book that got a password.
    Encrypted(Result<(), StoreError>),
    /// Copies of a book with a password that open without it.
    Readable(Vec<PathBuf>),
    /// Books of the list whose files are gone.
    Missing(BTreeSet<PathBuf>),
}

pub struct Job {
    result: Receiver<Done>,
    /// What the author waits for. Without it the job runs unnoticed.
    pub waiting: Option<&'static str>,
    pub since: f64,
    /// Changes something on the disk: the program ends only when it is done.
    writes: bool,
    /// Makes the key of a new password for the open book.
    pub key: bool,
}

impl Job {
    pub fn start(
        ctx: &Context,
        waiting: Option<&'static str>,
        work: impl FnOnce() -> Done + Send + 'static,
    ) -> Self {
        let (send, result) = channel();
        let (since, ctx) = (ctx.input(|i| i.time), ctx.clone());
        let language = i18n::language();
        thread::spawn(move || {
            i18n::set(language);
            _ = send.send(work());
            ctx.request_repaint();
        });
        Self { result, waiting, since, writes: true, key: false }
    }
    /// `Some(None)` if the job died.
    pub fn poll(&self) -> Option<Option<Done>> {
        match self.result.try_recv() {
            Ok(done) => Some(Some(done)),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(None),
        }
    }
    /// It only reads. A disk that does not answer must not keep the program from ending.
    pub fn harmless(self) -> Self {
        Self { writes: false, ..self }
    }
    pub fn for_key(self) -> Self {
        Self { key: true, ..self }
    }
    pub fn finish(self) -> Option<Done> {
        if self.writes { self.result.recv().ok() } else { None }
    }
}

/// `known` are the books of the list with their uids, the last one first.
pub fn open(source: Source, password: Option<Secret>, known: Vec<(PathBuf, String)>) -> Done {
    let result = (|| {
        let (mut file, mut book) = BookFile::open(&source.path, password.as_ref().map(|p| p.as_str()))?;
        let copy = source.copy.is_some();
        let file = match &source.copy {
            None => {
                if is_copy(&source.path, &book.uid, file.key.clone(), known) {
                    file.part_from_original(&mut book);
                }
                file
            }
            Some((folder, name)) => {
                let key = file.key.clone();
                drop(file);
                // Its own backups, apart from those of the book it comes from.
                book.uid.clear();
                names::create(folder, name, &mut book, key)?
            }
        };
        Ok(Box::new(Ready { file, book, import: false, copy }))
    })();
    Done::Opened(source, result)
}

/// Whether another file is the book with this uid: one that was open more recently, or at all.
/// A disk that does not answer has none.
fn is_copy(path: &Path, uid: &str, key: Option<Key>, known: Vec<(PathBuf, String)>) -> bool {
    let same: Vec<PathBuf> = known.into_iter().filter(|(_, u)| u == uid).map(|(path, _)| path).collect();
    if same.is_empty() {
        return false;
    }
    let (send, answer) = channel();
    let (path, uid) = (path.to_owned(), uid.to_owned());
    thread::spawn(move || {
        let own = path.canonicalize().ok();
        let first = same.iter().find_map(|other| {
            let real = other.canonicalize().ok()?;
            if Some(&real) == own.as_ref() {
                return Some(false);
            }
            match uid_of(&real, key.as_ref()) {
                Ok(u) => (u == uid).then_some(true),
                // It cannot be looked into, but this is what the list says about it.
                Err(StoreError::NeedsPassword) => Some(true),
                Err(_) => None,
            }
        });
        _ = send.send(first == Some(true));
    });
    answer.recv_timeout(OTHER_DISK).unwrap_or(false)
}

/// Copies of the book at `path` that can be read without a password: beside it, and those of the
/// list.
pub fn readable_copies(path: &Path, uid: &str, listed: Vec<PathBuf>) -> Vec<PathBuf> {
    let beside = path.parent().and_then(|p| p.read_dir().ok()).into_iter().flatten().flatten();
    let beside = beside.map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "loom"));
    let own = path.canonicalize().ok();
    // These have uids of their own.
    let name = file_name(path);
    let mut seen = BTreeSet::new();
    let copies = beside.chain(listed).filter(|p| {
        let real = p.canonicalize().ok();
        real.is_some() && real != own && seen.insert(real) && {
            let uid_there = uid_of(p, None);
            uid_there.is_ok_and(|u| u == uid || names::is_version(&file_name(p), &name))
        }
    });
    let mut copies: Vec<_> = copies.collect();
    copies.sort();
    copies
}

pub fn create(fresh: Fresh) -> Done {
    let Fresh { mut book, folder, password, import } = fresh;
    let key = password.map(|p| Key::new(p.as_str()));
    let name = names::file_for(&book);
    let file = names::create(&folder, &name, &mut book, key);
    Done::Created(file.map(|file| Box::new(Ready { file, book, import, copy: false })))
}

pub fn missing(prefs: &Prefs) -> impl FnOnce() -> Done + Send + 'static {
    let paths: Vec<PathBuf> = prefs.recent.iter().map(|r: &Recent| r.path.clone()).collect();
    let gone = |p: &Path| matches!(p.try_exists(), Ok(false));
    move || Done::Missing(paths.into_iter().filter(|p| gone(p)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::Language;

    #[test]
    fn work_speaks_the_language_of_the_menus() {
        i18n::set(Language::Finnish);
        let work = || {
            assert_eq!(i18n::language(), Language::Finnish);
            Done::Missing(BTreeSet::new())
        };
        assert!(Job::start(&Context::default(), None, work).finish().is_some());
    }
}
