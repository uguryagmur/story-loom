//! Replacing files in one step, and the lock on an open book.

use super::StoreError;
use std::{
    env,
    ffi::OsString,
    fs::{self, File, OpenOptions, Permissions, TryLockError},
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
    time::SystemTime,
};

/// FNV-1a. Finds accidental changes and is the same in every version of the app.
pub fn hash(parts: &[&[u8]]) -> u64 {
    let step = |h: u64, b: &u8| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
    parts.iter().flat_map(|p| p.iter()).fold(0xcbf2_9ce4_8422_2325, step)
}

pub fn temp_path(target: &Path) -> PathBuf {
    let mut name = OsString::from(".");
    name.push(target.file_name().unwrap_or_default());
    name.push(".saving");
    target.with_file_name(name)
}

/// A complete, synced file beside its target. Removed again unless it replaces the target.
pub struct Temp {
    path: PathBuf,
    pub modified: Option<SystemTime>,
    done: bool,
}

impl Temp {
    pub fn write(target: &Path, permissions: Option<Permissions>, parts: &[&[u8]]) -> io::Result<Self> {
        let mut temp = Self { path: temp_path(target), modified: None, done: false };
        _ = fs::remove_file(&temp.path);
        let mut file = OpenOptions::new().write(true).create_new(true).open(&temp.path)?;
        if let Some(permissions) = permissions {
            // Some file systems have none; that must not stop the save.
            _ = file.set_permissions(permissions);
        }
        for part in parts {
            file.write_all(part)?;
        }
        file.sync_all()?;
        temp.modified = file.metadata()?.modified().ok();
        Ok(temp)
    }

    pub fn replace(mut self, target: &Path) -> io::Result<()> {
        fs::rename(&self.path, target)?;
        self.done = true;
        // Makes the new name itself survive a power cut. Not every file system can do it, and
        // the file is in place already, so a failure is not an error.
        #[cfg(unix)]
        if let Some(folder) = target.parent().and_then(|p| File::open(p).ok()) {
            _ = folder.sync_all();
        }
        Ok(())
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        if !self.done {
            _ = fs::remove_file(&self.path);
        }
    }
}

/// Keeps a file under a second name, `<name> (other version YYYY-MM-DD HHMM).loom`.
pub fn set_aside(path: &Path) -> io::Result<PathBuf> {
    let when = jiff::Zoned::now().strftime("%Y-%m-%d %H%M").to_string();
    let mut n = 1;
    loop {
        let mut name = path.file_stem().unwrap_or_default().to_owned();
        name.push(format!(" (other version {when})"));
        if n > 1 {
            name.push(format!(" {n}"));
        }
        name.push(".loom");
        let other = path.with_file_name(name);
        // A second link leaves no moment without a book; not every file system has links.
        match fs::hard_link(path, &other) {
            Ok(()) => return Ok(other),
            Err(e) if e.kind() == ErrorKind::AlreadyExists || other.exists() => n += 1,
            Err(_) => return fs::rename(path, &other).map(|()| other),
        }
    }
}

/// Undoes [`set_aside`] when the new version could not take the place, so that every further
/// try does not leave one more copy. Never touches a file that is different.
pub fn put_back(other: &Path, path: &Path) {
    match (fs::read(other), fs::read(path)) {
        (Ok(a), Ok(b)) if a == b => _ = fs::remove_file(other),
        (Ok(_), Err(e)) if e.kind() == ErrorKind::NotFound => _ = fs::rename(other, path),
        _ => {}
    }
}

/// Held while a book is open. The system releases it when the program ends in any way.
pub struct Lock(File);

impl Lock {
    /// `None` if this system cannot lock: a full temporary folder must not keep her from her
    /// book, and a second writer would still be noticed when saving.
    pub fn take(path: &Path) -> Result<Option<Self>, StoreError> {
        let name = format!("storyloom-{:016x}.lock", hash(&[path.as_os_str().as_encoded_bytes()]));
        let folders = [env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from), Some(env::temp_dir())];
        let file = folders.into_iter().flatten().find_map(|folder| {
            let path = folder.join(&name);
            OpenOptions::new().write(true).create(true).truncate(false).open(path).ok()
        });
        let Some(file) = file else { return Ok(None) };
        match file.try_lock() {
            Ok(()) => Ok(Some(Self(file))),
            Err(TryLockError::WouldBlock) => Err(StoreError::AlreadyOpen),
            Err(TryLockError::Error(_)) => Ok(None),
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        // Closing alone is not enough while a child process still holds a copy of the handle.
        _ = self.0.unlock();
    }
}
