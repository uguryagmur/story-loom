//! Slow work beside the window: reading and writing whole books, making keys.

use super::names;
use crate::{
    dialogs::password::Secret,
    prefs::{Prefs, Recent},
};
use eframe::egui::Context;
use loom_core::{
    Book,
    store::{Backups, BookFile, Key, StoreError, new_uid},
};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, TryRecvError, channel},
    thread,
};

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
}

impl Job {
    pub fn start(
        ctx: &Context,
        waiting: Option<&'static str>,
        work: impl FnOnce() -> Done + Send + 'static,
    ) -> Self {
        let (send, result) = channel();
        let (since, ctx) = (ctx.input(|i| i.time), ctx.clone());
        thread::spawn(move || {
            _ = send.send(work());
            ctx.request_repaint();
        });
        Self { result, waiting, since, writes: true }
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
    pub fn finish(self) {
        if self.writes {
            _ = self.result.recv();
        }
    }
}

pub fn open(source: Source, password: Option<Secret>) -> Done {
    let result = (|| {
        let (file, mut book) = BookFile::open(&source.path, password.as_ref().map(|p| p.as_str()))?;
        let copy = source.copy.is_some();
        let file = match &source.copy {
            None => file,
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

pub fn create(fresh: Fresh) -> Done {
    let Fresh { mut book, folder, password, import } = fresh;
    let key = password.map(|p| Key::new(p.as_str()));
    let name = names::safe_name(&book.info.title);
    let file = names::create(&folder, &name, &mut book, key);
    Done::Created(file.map(|file| Box::new(Ready { file, book, import, copy: false })))
}

/// Checks the old password against the key of the open book and makes the new key.
pub fn change_key(now: Option<Key>, old: Option<Secret>, new: Option<Secret>) -> Done {
    let checked = match now {
        Some(key) => check(key, old.as_ref().map_or("", |o| o.as_str())),
        None => Ok(()),
    };
    Done::Key(checked.map(|()| new.map(|n| Key::new(n.as_str()))))
}
/// A key cannot be compared with a password, but an empty book locked with it can be opened.
fn check(key: Key, password: &str) -> Result<(), StoreError> {
    let path = std::env::temp_dir().join(format!("{}.loom", new_uid()));
    let result = BookFile::create(&path, &mut Book::default(), Some(key), false)
        .map(drop)
        .and_then(|()| BookFile::open(&path, Some(password)).map(drop));
    _ = std::fs::remove_file(&path);
    result
}

/// Keeps a book that cannot be saved in its place among its earlier versions.
pub fn rescue(backups: &Backups, book: &Book, key: Option<Key>, now: &str) -> Result<PathBuf, StoreError> {
    let folder = backups.dir.join(&book.uid);
    std::fs::create_dir_all(&folder)?;
    let mut at = now.parse::<jiff::civil::DateTime>().unwrap_or_else(|_| jiff::Zoned::now().datetime());
    loop {
        // The name that `Backups` gives its files.
        let path = folder.join(at.strftime("%Y-%m-%dT%H-%M.loom").to_string());
        if !path.exists() {
            return BookFile::create(&path, &mut book.clone(), key, false).map(|_| path);
        }
        at = at.saturating_add(jiff::Span::new().minutes(1));
    }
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
    fn the_old_password_is_checked() {
        let key = || Some(Key::new("doğru"));
        let secret = |s: &str| Some(Secret::from(s));
        assert!(matches!(
            change_key(key(), secret("dogru"), None),
            Done::Key(Err(StoreError::WrongPassword))
        ));
        assert!(matches!(change_key(key(), None, None), Done::Key(Err(StoreError::WrongPassword))));
        assert!(matches!(change_key(key(), secret("doğru"), None), Done::Key(Ok(None))));
        assert!(matches!(change_key(None, None, secret("yeni")), Done::Key(Ok(Some(_)))));
    }

    #[test]
    fn a_rescued_book_is_among_the_earlier_versions() {
        let dir = tempfile::tempdir().unwrap();
        let backups = Backups { dir: dir.path().join("backups") };
        let mut book = Book::new("Kış", "", Language::Turkish);
        book.uid = "abc".into();
        for _ in 0..2 {
            rescue(&backups, &book, None, "2027-01-31T18:20").unwrap();
        }
        let list = backups.list("abc");
        let created: Vec<_> = list.iter().map(|b| b.created.as_str()).collect();
        assert_eq!(created, ["2027-01-31T18:21", "2027-01-31T18:20"]);
        assert_eq!(BookFile::open(&list[0].path, None).unwrap().1, book);
    }
}
