//! Dated copies of a book file.

use super::{
    StoreError, crypto,
    disk::{Lock, Temp},
    is_safe_uid,
};
use crate::store::Key;
use jiff::{ToSpan, civil::DateTime};
use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

const STAMP: &str = "%Y-%m-%dT%H-%M";

/// Dated copies of the book file, encrypted if the book is: all of the last 24 hours, one per
/// day for two weeks, one per week for half a year, then one per month.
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
    /// Newest first.
    pub fn list(&self, book_uid: &str) -> Vec<Backup> {
        let copies = self.copies(book_uid).into_iter().rev();
        copies
            .filter_map(|(created, path)| {
                let bytes = fs::metadata(&path).ok()?.len();
                Some(Backup { path, created: created.strftime("%Y-%m-%dT%H:%M").to_string(), bytes })
            })
            .collect()
    }

    /// Encrypts the readable backups of a book that has got a password. Call it when the first
    /// save with the password is done; until then new backups are still readable. Goes on after
    /// a failure and reports the first one. Backups that are encrypted already keep the password
    /// they were made with.
    pub fn encrypt_all(&self, book_uid: &str, key: &Key) -> Result<(), StoreError> {
        let folder = self.folder(book_uid)?;
        let _alone = alone();
        let mut result = remove_leftovers(&folder).map_err(StoreError::from);
        for (_, path) in self.copies(book_uid) {
            result = result.and(encrypt(&path, key));
        }
        result
    }

    fn folder(&self, uid: &str) -> io::Result<PathBuf> {
        if !is_safe_uid(uid) {
            return Err(io::Error::other("the book has no valid name for its backup folder"));
        }
        Ok(self.dir.join(uid))
    }

    /// Oldest first. Only files that carry the name of a backup.
    fn copies(&self, uid: &str) -> Vec<(DateTime, PathBuf)> {
        let entries = self.folder(uid).and_then(fs::read_dir);
        let mut copies: Vec<_> = entries
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .filter_map(|e| Some((created(e.file_name().to_str()?)?, e.path())))
            .collect();
        copies.sort();
        copies
    }

    /// Copies the file, unless the newest backup is the same, and removes what is too old.
    pub(super) fn add(&self, uid: &str, file: &Path, now: DateTime) -> io::Result<()> {
        let folder = self.folder(uid)?;
        let _alone = alone();
        fs::create_dir_all(&folder)?;
        remove_leftovers(&folder)?;
        let bytes = fs::read(file)?;
        let newest = self.copies(uid).pop();
        if newest.is_some_and(|(_, path)| fs::read(path).is_ok_and(|b| b == bytes)) {
            return Ok(());
        }
        // A backup never replaces another one, even within the same minute.
        let mut at = now;
        let path = loop {
            let path = folder.join(format!("{}.loom", at.strftime(STAMP)));
            if fs::symlink_metadata(&path).is_err() {
                break path;
            }
            at = at.checked_add(1.minute()).map_err(io::Error::other)?;
        };
        Temp::write(&path, Some(fs::metadata(file)?.permissions()), &[&bytes])?.replace(&path)?;

        let copies = self.copies(uid);
        let old = expired(now, copies.iter().map(|(at, _)| *at));
        for (_, path) in copies.iter().filter(|(at, _)| old.contains(at)) {
            _ = fs::remove_file(path);
        }
        Ok(())
    }
}

fn created(name: &str) -> Option<DateTime> {
    let stamp = name.strip_suffix(".loom")?;
    let at = DateTime::strptime(STAMP, stamp).ok()?;
    (at.strftime(STAMP).to_string() == stamp).then_some(at)
}

/// Unfinished copies of a crash; they may hold readable text of a book that is encrypted now.
fn remove_leftovers(folder: &Path) -> io::Result<()> {
    let entries = match fs::read_dir(folder) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        entries => entries?,
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let target = name.to_str().and_then(|n| n.strip_prefix('.')?.strip_suffix(".saving"));
        if target.and_then(created).is_some() {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

/// Adding and encrypting take each other's unfinished files for leftovers of a crash.
fn alone() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Waits for a backup that is being read: opening it removes unfinished files beside it.
fn hold(path: &Path) -> Result<Option<Lock>, StoreError> {
    let path = fs::canonicalize(path)?;
    let start = Instant::now();
    loop {
        match Lock::take(&path) {
            Err(StoreError::AlreadyOpen) if start.elapsed() < Duration::from_secs(10) => {
                thread::sleep(Duration::from_millis(5));
            }
            lock => return lock,
        }
    }
}

fn encrypt(path: &Path, key: &Key) -> Result<(), StoreError> {
    let _lock = hold(path)?;
    let mut bytes = zeroize::Zeroizing::new(fs::read(path)?);
    if crypto::is_encrypted(&bytes) {
        return Ok(());
    }
    let header = crypto::seal(key, &mut bytes)?;
    Ok(Temp::write(path, Some(fs::metadata(path)?.permissions()), &[&header, &bytes])?.replace(path)?)
}

/// Which backups can go. Stay: all of the last 24 hours, the last of each day for 14 days, of
/// each week for 26 weeks and of each month forever.
fn expired(now: DateTime, dates: impl Iterator<Item = DateTime>) -> BTreeSet<DateTime> {
    let mut dates: Vec<_> = dates.collect();
    dates.sort();
    dates.dedup();
    let mut old = BTreeSet::new();
    for (i, at) in dates.iter().enumerate() {
        let next = dates.get(i + 1);
        let hours = now.duration_since(*at).as_hours();
        let days = now.date().duration_since(at.date()).as_hours() / 24;
        let last_of_day = next.is_none_or(|n| n.date() != at.date());
        let last_of_week = next.is_none_or(|n| {
            let (n, at) = (n.iso_week_date(), at.iso_week_date());
            (n.year(), n.week()) != (at.year(), at.week())
        });
        let last_of_month = next.is_none_or(|n| (n.year(), n.month()) != (at.year(), at.month()));
        let stays =
            hours < 24 || (last_of_day && days <= 14) || (last_of_week && days <= 26 * 7) || last_of_month;
        if !stays {
            old.insert(*at);
        }
    }
    old
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;
    use proptest::prelude::*;

    fn left(now: DateTime, dates: &[DateTime]) -> Vec<DateTime> {
        let old = expired(now, dates.iter().copied());
        dates.iter().copied().filter(|d| !old.contains(d)).collect()
    }

    #[test]
    fn everything_of_the_last_day_stays() {
        let now = date(2027, 1, 31).at(12, 0, 0, 0);
        let dates: Vec<_> = (0..144).map(|i| now - (i * 10).minutes()).collect();
        assert_eq!(left(now, &dates), dates);
    }

    #[test]
    fn older_ones_thin_out() {
        let now = date(2027, 3, 31).at(23, 0, 0, 0); // a Wednesday
        // Four a day for three years: 0:00, 6:00, 12:00 and 18:00.
        let first = date(2024, 4, 1).at(0, 0, 0, 0);
        let dates: Vec<_> = (0..365 * 3 * 4).map(|i| first + (i * 6).hours()).collect();
        let left = left(now, &dates);
        let on = |y, m, d| left.iter().filter(|t| t.date() == date(y, m, d)).count();
        assert_eq!((on(2027, 3, 31), on(2027, 3, 30), on(2027, 3, 29)), (4, 1, 1));
        assert_eq!((on(2027, 3, 17), on(2027, 3, 16)), (1, 0));
        // Sundays end the week, for half a year.
        assert_eq!((on(2027, 3, 14), on(2027, 3, 13), on(2026, 10, 4)), (1, 0, 1));
        assert_eq!((on(2026, 9, 27), on(2026, 9, 30), on(2026, 9, 29)), (0, 1, 0));
        // After that only the ends of months, and always the evening of the day.
        let old: Vec<_> = left.iter().filter(|t| t.date() < date(2026, 9, 1)).collect();
        assert_eq!(old.len(), 29);
        assert!(old.iter().all(|t| t.date() == t.date().last_of_month() && t.hour() == 18));
    }

    #[test]
    fn a_clock_that_was_wrong_costs_nothing_new() {
        let now = date(2027, 1, 31).at(12, 0, 0, 0);
        let dates = [now - 5.minutes(), date(2031, 5, 1).at(0, 0, 0, 0), date(2031, 5, 1).at(0, 10, 0, 0)];
        assert_eq!(left(now, &dates), dates);
        assert!(left(now, &[]).is_empty());
    }

    #[test]
    fn only_names_of_backups_count() {
        assert_eq!(created("2027-01-31T18-20.loom"), Some(date(2027, 1, 31).at(18, 20, 0, 0)));
        for name in [
            "2027-01-31T18-20.loom.bak",
            "2027-1-31T18-20.loom",
            "2027-02-31T18-20.loom",
            " 2027-01-31T18-20.loom",
            "2027-01-31T18-20",
            "Kitabım.loom",
            ".loom",
            "",
        ] {
            assert_eq!(created(name), None, "{name}");
        }
    }

    proptest! {
        #[test]
        fn thinning_in_steps_is_the_same_as_at_once(
            minutes in prop::collection::btree_set(0i64..900_000, 0..60), step in 0i64..400_000
        ) {
            let start = date(2025, 1, 1).at(0, 0, 0, 0);
            let dates: Vec<_> = minutes.iter().map(|m| start + m.minutes()).collect();
            let early = start + 900_000.minutes();
            let late = early + step.minutes();
            let steps = left(late, &left(early, &dates));
            prop_assert_eq!(&steps, &left(late, &dates));
            prop_assert_eq!(steps.last(), dates.last());
            let months = |d: &[DateTime]| d.iter().map(|t| (t.year(), t.month())).collect::<BTreeSet<_>>();
            prop_assert_eq!(months(&steps), months(&dates));
        }
    }
}
