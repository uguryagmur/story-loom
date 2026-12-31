//! Book files: reading, crash-safe saving, encryption, backups.
//!
//! A `.loom` file is a ZIP archive with `book.json` and the images, so the text can always be
//! read without StoryLoom. An encrypted book is a small header followed by that same archive,
//! encrypted and authenticated as a whole.

mod backup;
mod crypto;
mod disk;
mod format;
mod saver;

pub use backup::{Backup, Backups};
pub use crypto::Key;
pub use saver::{Saved, Saver};

use crate::Book;
use disk::{Lock, Temp};
use std::{
    fs::{self, File},
    io::{self, ErrorKind, Read},
    path::{Path, PathBuf},
    time::SystemTime,
};
use zeroize::Zeroizing;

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
    Io(#[from] io::Error),
}

/// A random name for a new book, safe as a folder name.
pub fn new_uid() -> String {
    let bytes: [u8; 16] = crypto::random().expect("the system gives random numbers");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The uid comes from a file and names a folder: it must not lead anywhere else.
fn is_safe_uid(uid: &str) -> bool {
    (1..=64).contains(&uid.len()) && uid.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// What the file looked like when we last read or wrote it.
struct Seen {
    bytes: u64,
    modified: Option<SystemTime>,
    hash: u64,
}

/// An open book file. Holds a lock so that no second window can open the same book.
pub struct BookFile {
    path: PathBuf,
    /// `path` with symlinks followed, so that saving replaces the file and not the link.
    real: PathBuf,
    uid: String,
    seen: Option<Seen>,
    _lock: Option<Lock>,
    /// `None` for a book without a password. Change it to add, change or remove the password;
    /// the next save writes the file accordingly.
    pub key: Option<Key>,
}

impl BookFile {
    /// Creates a new file and fails if it exists, unless `replace` is set. Gives the book a uid
    /// if it has none; clear the uid first for a copy that shall have its own backups.
    pub fn create(path: &Path, book: &mut Book, key: Option<Key>, replace: bool) -> Result<Self, StoreError> {
        let real = real_path(path)?;
        let lock = Lock::take(&real)?;
        if !replace && fs::symlink_metadata(path).is_ok() {
            return Err(io::Error::from(ErrorKind::AlreadyExists).into());
        }
        if !is_safe_uid(&book.uid) {
            book.uid = new_uid();
        }
        let uid = book.uid.clone();
        let mut file = Self { path: path.into(), real, uid, seen: None, _lock: lock, key };
        file.save(book)?;
        Ok(file)
    }

    /// The password is ignored if the book has none.
    pub fn open(path: &Path, password: Option<&str>) -> Result<(Self, Book), StoreError> {
        let real = fs::canonicalize(path)?;
        let lock = Lock::take(&real)?;
        if !fs::metadata(&real)?.is_file() {
            return Err(StoreError::NotABook);
        }
        let mut file = File::open(&real)?;
        let meta = file.metadata()?;
        let mut bytes = Zeroizing::new(vec![]);
        // A look at the start first: she may have picked a film of many gigabytes.
        file.by_ref().take(crypto::MAGIC.len() as u64).read_to_end(&mut bytes)?;
        let encrypted = crypto::is_encrypted(&bytes);
        if bytes.is_empty() {
            return Err(StoreError::Damaged("it is empty".into()));
        }
        if !encrypted && !bytes.starts_with(b"PK") {
            return Err(StoreError::NotABook);
        }
        if meta.len() > format::MAX_FILE {
            return Err(StoreError::Damaged("it is too big".into()));
        }
        bytes.reserve_exact(meta.len() as usize);
        file.read_to_end(&mut bytes)?;
        let seen = Seen {
            bytes: bytes.len() as u64,
            modified: meta.modified().ok(),
            hash: disk::hash(&[bytes.as_slice()]),
        };
        let (book, key) = if encrypted {
            let (archive, key) = crypto::open(&mut bytes, password)?;
            (format::decode(archive)?, Some(key))
        } else {
            (format::decode(&bytes)?, None)
        };
        // What a crash left behind. The book itself is complete, as was just seen.
        _ = fs::remove_file(disk::temp_path(&real));
        let uid = book.uid.clone();
        Ok((Self { path: path.into(), real, uid, seen: Some(seen), _lock: lock, key }, book))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes a temporary file next to the book, syncs it and renames it over the book.
    pub fn save(&mut self, book: &Book) -> Result<(), StoreError> {
        self.write(book, false)
    }

    /// Saves even though the file was changed outside; the other version is kept beside it.
    pub fn save_over(&mut self, book: &Book) -> Result<(), StoreError> {
        self.write(book, true)
    }

    fn write(&mut self, book: &Book, over: bool) -> Result<(), StoreError> {
        let mut body = format::encode(book)?;
        let header = match &self.key {
            Some(key) => crypto::seal(key, &mut body)?.to_vec(),
            None => vec![],
        };
        let parts = [header.as_slice(), body.as_slice()];
        let permissions = fs::metadata(&self.real).ok().map(|m| m.permissions());
        let temp = Temp::write(&self.real, permissions, &parts)?;
        let seen = Seen {
            bytes: (header.len() + body.len()) as u64,
            modified: temp.modified,
            hash: disk::hash(&parts),
        };
        let mut other = None;
        if self.changed_outside()? {
            if !over {
                return Err(StoreError::ChangedOutside);
            }
            other = Some(disk::set_aside(&self.real)?);
        }
        if let Err(e) = temp.replace(&self.real) {
            if let Some(other) = other {
                disk::put_back(&other, &self.real);
            }
            return Err(e.into());
        }
        self.seen = Some(seen);
        self.uid.clone_from(&book.uid);
        Ok(())
    }

    /// Sync services touch files without changing them, so a new time alone means nothing.
    fn changed_outside(&self) -> io::Result<bool> {
        let Some(seen) = &self.seen else { return Ok(false) };
        let meta = match fs::metadata(&self.real) {
            Ok(meta) => meta,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e),
        };
        if meta.len() != seen.bytes {
            return Ok(true);
        }
        let same_time = seen.modified.is_some() && meta.modified().ok() == seen.modified;
        Ok(!same_time && disk::hash(&[&fs::read(&self.real)?]) != seen.hash)
    }
}

fn real_path(path: &Path) -> io::Result<PathBuf> {
    match fs::canonicalize(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => {
            let name = path.file_name().ok_or(ErrorKind::InvalidInput)?;
            let folder = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
            Ok(fs::canonicalize(folder)?.join(name))
        }
        found => found,
    }
}

#[cfg(test)]
mod tests;
