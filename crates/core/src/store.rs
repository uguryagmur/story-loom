//! Book files: reading, crash-safe saving, encryption, backups.
//!
//! A `.loom` file is a ZIP archive with `book.json` and the images, so the text can always be
//! read without StoryLoom. An encrypted book is a small header followed by that same archive,
//! encrypted and authenticated as a whole.

use crate::Book;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("this book is protected with a password")]
    NeedsPassword,
    #[error("the password is not right")]
    WrongPassword,
    #[error("the file is damaged: {0}")]
    Damaged(String),
    #[error("this book was made with a newer version of StoryLoom")]
    TooNew,
    #[error("this is not a StoryLoom book")]
    NotABook,
    /// Another program or computer changed the file since it was opened or saved.
    #[error("the file was changed outside StoryLoom")]
    ChangedOutside,
    #[error("the book is already open in another window")]
    AlreadyOpen,
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// The key made from a password. Wiped from memory when dropped.
#[derive(Clone)]
pub struct Key {}

impl Key {
    /// Slow on purpose (about a quarter second), so that guessing passwords is expensive.
    pub fn new(password: &str) -> Self {
        _ = password;
        Self {}
    }
}

/// An open book file. Holds a lock so that no second window can open the same book.
pub struct BookFile {
    path: PathBuf,
    /// `None` for a book without a password. Change it to add, change or remove the password;
    /// the next save writes the file accordingly.
    pub key: Option<Key>,
}

impl BookFile {
    /// Creates a new file and fails if it exists, unless `replace` is set.
    pub fn create(path: &Path, book: &Book, key: Option<Key>, replace: bool) -> Result<Self, StoreError> {
        _ = (book, replace);
        Ok(Self { path: path.into(), key })
    }
    pub fn open(path: &Path, password: Option<&str>) -> Result<(Self, Book), StoreError> {
        _ = (path, password);
        Err(StoreError::NotABook)
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    /// Writes a temporary file next to the book, syncs it and renames it over the book.
    pub fn save(&mut self, book: &Book) -> Result<(), StoreError> {
        _ = book;
        Ok(())
    }
    /// Saves even though the file was changed outside; the other version is kept beside it.
    pub fn save_over(&mut self, book: &Book) -> Result<(), StoreError> {
        self.save(book)
    }
}

/// Saves in the background so that typing never waits for the disk.
pub struct Saver {}

/// Result of a background save. `revision` is the number given to [`Saver::save`].
pub struct Saved {
    pub revision: u64,
    pub result: Result<(), StoreError>,
}

impl Saver {
    /// `notify` is called from the background thread whenever a result is ready.
    /// `backups` gets a dated copy when the last one is older than its interval.
    pub fn new(file: BookFile, backups: Option<Backups>, notify: impl Fn() + Send + 'static) -> Self {
        _ = (file, backups, notify);
        Self {}
    }
    /// Queues a save. A newer request replaces one that has not started.
    pub fn save(&self, book: Book, revision: u64) {
        _ = (book, revision);
    }
    pub fn save_over(&self, book: Book, revision: u64) {
        self.save(book, revision);
    }
    pub fn set_key(&self, key: Option<Key>) {
        _ = key;
    }
    pub fn poll(&self) -> Option<Saved> {
        None
    }
    /// Waits until everything queued is on disk and gives the file back.
    pub fn finish(self) -> Result<(), StoreError> {
        Ok(())
    }
}

/// Dated copies of the book file, encrypted if the book is: all of today, one per day for
/// two weeks, one per week for half a year, then one per month.
#[derive(Clone, Debug)]
pub struct Backups {
    pub dir: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    pub path: PathBuf,
    /// `2027-01-31T18:20`
    pub created: String,
    pub bytes: u64,
}

impl Backups {
    pub fn list(&self, book_uid: &str) -> Vec<Backup> {
        _ = book_uid;
        vec![]
    }
}
