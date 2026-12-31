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

/// Keeps a file under a second name, such as `<name> (other version YYYY-MM-DD HHMM).loom`.
/// `named` has `{book}` and `{when}` where the parts go.
pub fn set_aside(path: &Path, named: &str) -> io::Result<PathBuf> {
    let when = jiff::Zoned::now().strftime("%Y-%m-%d %H%M").to_string();
    let book = path.file_stem().unwrap_or_default().to_string_lossy();
    let named = named.replace("{when}", &when).replace("{book}", &book);
    let mut n = 1;
    loop {
        let name = if n == 1 { format!("{named}.loom") } else { format!("{named} {n}.loom") };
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

/// Whether the path still leads to this open file.
#[cfg(unix)]
fn is_at(file: &File, path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let id = |m: io::Result<fs::Metadata>| m.ok().map(|m| (m.dev(), m.ino()));
    id(file.metadata()) == id(fs::metadata(path))
}
/// Files of locks are never removed there.
#[cfg(not(unix))]
fn is_at(_: &File, _: &Path) -> bool {
    true
}

/// Held while a book is open. The system releases it when the program ends in any way.
pub struct Lock {
    file: File,
    path: PathBuf,
}

impl Lock {
    /// `None` if this system cannot lock: a full temporary folder must not keep her from her
    /// book, and a second writer would still be noticed when saving.
    pub fn take(path: &Path) -> Result<Option<Self>, StoreError> {
        let name = format!("storyloom-{:016x}.lock", hash(&[path.as_os_str().as_encoded_bytes()]));
        let folders = [env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from), Some(env::temp_dir())];
        loop {
            let found = folders.iter().flatten().find_map(|folder| {
                let path = folder.join(&name);
                let file = OpenOptions::new().write(true).create(true).truncate(false).open(&path);
                Some((file.ok()?, path))
            });
            let Some((file, path)) = found else { return Ok(None) };
            match file.try_lock() {
                Ok(()) if is_at(&file, &path) => return Ok(Some(Self { file, path })),
                // Its last owner has removed it in this moment. A lock on it would protect nothing.
                Ok(()) => {}
                Err(TryLockError::WouldBlock) => return Err(StoreError::AlreadyOpen),
                Err(TryLockError::Error(_)) => return Ok(None),
            }
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        // Only where `is_at` can tell the others that it is gone.
        if cfg!(unix) {
            _ = fs::remove_file(&self.path);
        }
        // Closing alone is not enough while a child process still holds a copy of the handle.
        _ = self.file.unlock();
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    #[test]
    fn a_lock_leaves_no_file_behind() {
        let dir = tempfile::tempdir().unwrap();
        let lock = Lock::take(&dir.path().join("a.loom")).unwrap().unwrap();
        let file = lock.path.clone();
        assert!(file.exists());
        drop(lock);
        assert!(!file.exists());
    }

    #[test]
    fn a_lock_has_one_owner_although_its_file_comes_and_goes() {
        let dir = tempfile::tempdir().unwrap();
        let book = dir.path().join("b.loom");
        let owners = AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    let mut turns = 0;
                    while turns < 100 {
                        let Ok(Some(lock)) = Lock::take(&book) else {
                            std::thread::yield_now();
                            continue;
                        };
                        assert_eq!(owners.fetch_add(1, SeqCst), 0, "two owners");
                        std::thread::sleep(std::time::Duration::from_micros(20));
                        owners.fetch_sub(1, SeqCst);
                        drop(lock);
                        turns += 1;
                    }
                });
            }
        });
    }
}
