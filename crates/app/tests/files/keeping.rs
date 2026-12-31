//! Saves that fail, files that move and books that meet: nothing she wrote may be lost.

use super::*;

/// Something in the way of the temporary file: the folder can be used, but the book not saved.
pub fn block(path: &Path, on: bool) {
    let name = format!(".{}.saving", path.file_name().unwrap().to_str().unwrap());
    let folder = path.with_file_name(name);
    if on {
        fs::create_dir_all(folder.join("x")).unwrap();
    } else {
        fs::remove_dir_all(folder).unwrap();
    }
}
/// What the app says while a book is blocked: Windows forbids it, other systems see a folder.
pub const BLOCKED: [&str; 2] = if cfg!(windows) {
    ["Not saved: the system does not allow it", "The system does not allow it to read or write there."]
} else {
    ["Not saved: the file cannot be written", "The system says:"]
};
/// Writes, and leaves the book with "Close anyway" because it cannot be saved.
pub fn close_anyway(d: &mut Desk, path: &Path, text: &str) {
    block(path, true);
    d.write(text);
    d.click("All books");
    d.until_sees("Your last changes are not saved yet");
    d.click("Close anyway");
    d.until("the book is closed", |d| !d.is_open());
    block(path, false);
}
fn versions(d: &Desk, uid: &str) -> Vec<String> {
    d.backups().list(uid).iter().map(|b| text_of(&b.path)).collect()
}

#[test]
fn kept_changes_are_never_thinned_out() {
    let (mut d, path) = at_work();
    let uid = d.session().book.uid.clone();
    clock::fix("2020-05-01T10:00");
    close_anyway(&mut d, &path, " Ela bekledi.");
    // A later backup of the same day would make the kept changes one too many.
    let folder = d.backups().dir.join(&uid);
    book_file(&folder.join("2020-05-01T11-00.loom"), "Kış", "Kar.", None);
    d.open(&path);
    d.click("Not now");
    d.write(" Yeni.");
    d.until_saved();
    // What has changed gets a new backup at the next opening, and old ones go.
    let mut d = d.restart();
    d.open(&path);
    d.app().exit();
    let texts = versions(&d, &uid);
    assert!(texts.iter().any(|t| t == "Kar yağdı. Yeni."), "{texts:?}");
    assert!(texts.iter().any(|t| t == "Kar yağdı. Ela bekledi."), "{texts:?}");
}

#[test]
fn kept_changes_are_offered_until_the_file_is_newer() {
    let (mut d, path) = at_work();
    close_anyway(&mut d, &path, " Ela bekledi.");
    let mut d = d.restart();
    d.open(&path);
    assert!(d.sees("Some changes could not be saved in this file"));
    d.click("Open the kept changes");
    d.until("the changes are open", |d| d.text() == "Kar yağdı. Ela bekledi.");
    assert_ne!(d.session().path.as_deref(), Some(path.as_path()), "as a copy");
    assert_eq!(text_of(&path), "Kar yağdı.");

    // She goes on with the book as it is.
    d.open(&path);
    d.click("Not now");
    d.command(Key::Comma);
    d.click("Safety");
    d.click("Earlier versions…");
    assert!(d.sees("Open the changes that could not be saved: "));
    d.click("Close");
    d.write(" Yeni.");
    d.until_saved();
    d.click("All books");
    d.until("the book is closed", |d| !d.is_open());
    d.open(&path);
    assert!(!d.sees("Some changes could not be saved in this file"));
}

/// The saver answers once more and then never again.
fn last_answer(d: &mut Desk, path: &Path) {
    d.session().saver.take().unwrap().finish().unwrap();
    let file = BookFile::open(path, None).unwrap().0;
    let stuck = || loop {
        std::thread::park();
    };
    d.session().saver = Some(loom_core::store::Saver::new(file, None, stuck));
}

#[test]
fn a_disk_that_stops_answering_after_a_failure_keeps_nobody_waiting() {
    let (mut d, path) = at_work();
    let uid = d.session().book.uid.clone();
    last_answer(&mut d, &path);
    block(&path, true);
    d.write(" Ela bekledi.");
    d.command(Key::S);
    d.until_sees("Not saved");
    block(&path, false);
    d.write(" Kimse gelmedi.");
    d.wants_to_close();
    pass(&mut d, 25.0);
    assert!(d.sees("Your last changes are not saved yet") && d.sees("The disk does not answer"));
    d.click("Close anyway");
    d.until("the window may close", |d| !d.session().unsaved());
    d.app().exit();
    assert_eq!(versions(&d, &uid)[0], "Kar yağdı. Ela bekledi. Kimse gelmedi.");
}

/// The system ends the program before the silence of the disk was noticed.
#[test]
fn the_end_waits_for_a_disk_only_for_a_while() {
    let (mut d, path) = at_work();
    let uid = d.session().book.uid.clone();
    last_answer(&mut d, &path);
    d.write(" Ela bekledi.");
    d.until_saved();
    d.write(" Kimse gelmedi.");
    let (ended, wait) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        if wait.recv_timeout(Duration::from_secs(19)).is_err() {
            eprintln!("the program does not end");
            std::process::abort();
        }
    });
    d.app().exit();
    ended.send(()).unwrap();
    assert_eq!(versions(&d, &uid)[0], "Kar yağdı. Ela bekledi. Kimse gelmedi.");
}

#[test]
fn the_other_version_opens_although_keeping_hers_has_failed() {
    let (mut d, path) = at_work();
    let theirs = d.dir.path().join("theirs.loom");
    book_file(&theirs, "Kış", "theirs", None);
    fs::copy(&theirs, &path).unwrap();
    d.write(" mine");
    d.command(Key::S);
    d.until_sees("There are two versions of this book");
    block(&path, true);
    d.click("Keep mine");
    d.until_sees(BLOCKED[1]);
    block(&path, false);
    d.click("Open the other version");
    d.until("another version is open", |d| d.is_open() && !d.session().unsaved());
    assert_eq!(d.text(), "theirs");
    d.app().exit();
    assert_eq!(text_of(&path), "theirs");
    assert_eq!(files_in(&d.path("")).len(), 2, "and hers beside it");
}

#[test]
fn deciding_later_takes_back_what_has_failed() {
    let (mut d, path) = at_work();
    let theirs = d.dir.path().join("theirs.loom");
    book_file(&theirs, "Kış", "theirs", None);
    fs::copy(&theirs, &path).unwrap();
    d.write(" mine");
    d.command(Key::S);
    d.until_sees("There are two versions of this book");
    block(&path, true);
    d.click("Keep mine");
    d.until_sees(BLOCKED[1]);
    block(&path, false);
    d.click("Decide later");
    pass(&mut d, 12.0);
    pass(&mut d, 1.0);
    assert!(d.session().unsaved() && d.sees("Not saved: the file was changed elsewhere"));
    assert_eq!(files_in(&d.path("")), ["Kış.loom"]);
}

#[test]
fn a_file_that_was_renamed_is_told_once() {
    let (mut d, path) = at_work();
    let renamed = d.path("Kış son.loom");
    fs::rename(&path, &renamed).unwrap();
    d.write(" Ela bekledi.");
    d.until_saved();
    d.until_sees("The file of this book was gone");
    assert!(d.sees("Kış.loom"));
    d.click("OK");
    d.write(" Yine.");
    d.until_saved();
    pass(&mut d, 1.0);
    assert!(!d.sees("The file of this book was gone"));
    d.app().exit();
    assert_eq!(text_of(&path), "Kar yağdı. Ela bekledi. Yine.");
    assert_eq!(text_of(&renamed), "Kar yağdı.");
}

fn uid_in(path: &Path) -> String {
    BookFile::open(path, None).unwrap().1.uid
}

#[test]
fn a_copy_gets_versions_of_its_own() {
    let (mut d, path) = at_work();
    let uid = d.session().book.uid.clone();
    let copy = d.path("Kış kopya.loom");
    fs::copy(&path, &copy).unwrap();
    d.open(&copy);
    let own = d.session().book.uid.clone();
    assert_ne!(own, uid);
    d.write(" Kopya.");
    d.open(&path);
    assert_eq!(d.session().book.uid, uid, "the original keeps its versions");
    d.app().exit();
    assert_eq!((uid_in(&copy), uid_in(&path)), (own.clone(), uid.clone()));
    assert_eq!(versions(&d, &uid), ["Kar yağdı."]);
    assert_eq!(versions(&d, &own).last().unwrap(), "Kar yağdı.");

    // The same book under a new name is no copy.
    let mut d = d.restart();
    let renamed = d.path("Kış son.loom");
    fs::rename(&path, &renamed).unwrap();
    d.open(&renamed);
    assert_eq!(d.session().book.uid, uid);
}

#[test]
fn a_book_that_was_saved_elsewhere_keeps_its_versions() {
    let (mut d, path) = at_work();
    let uid = d.session().book.uid.clone();
    block(&path, true);
    d.write(" Ela bekledi.");
    d.command(Key::S);
    d.until_sees("Not saved");
    d.click(BLOCKED[0]);
    let other = d.dir.path().join("stick");
    d.picks.borrow_mut().push(other.clone());
    d.click("Save as…");
    let moved = other.join("Kış.loom");
    d.until("the book has moved", |d| d.session().path.as_ref() == Some(&moved));
    block(&path, false);
    let mut d = d.restart();
    assert_eq!(text_of(&path), "Kar yağdı.", "the old place is left as it is");
    d.open(&moved);
    assert_eq!(d.session().book.uid, uid);
    d.open(&path);
    assert_ne!(d.session().book.uid, uid);
}

#[test]
fn a_second_book_waits_until_the_first_is_open() {
    let mut d = Desk::new();
    let (one, two) = (d.path("one.loom"), d.path("two.loom"));
    book_file(&one, "One", "one", None);
    book_file(&two, "Two", "two", None);
    let ctx = d.h.ctx.clone();
    d.app().open(&ctx, one);
    d.app().open(&ctx, two.clone());
    d.until("the second book is open", |d| {
        d.app().session.as_ref().is_some_and(|s| s.path.as_ref() == Some(&two))
    });
    assert_eq!(d.app().prefs.recent.len(), 2, "after the first");
}

#[test]
fn undo_and_redo_write_no_words() {
    let (mut d, _) = at_work();
    let today = "2027-03-04";
    d.write(" bir iki üç");
    d.click("Undo");
    d.click("Redo");
    assert_eq!(d.session().book.days[today], Day { net: 3, added: 3, minutes: 1 });
    let s = d.session();
    let scene = s.book.scenes()[0];
    s.history.record(&s.book, "deleting", None);
    s.book.node_mut(scene).text = "Kar".into();
    s.revision += 1;
    d.h.run_steps(1);
    assert_eq!(d.session().book.days[today], Day { net: -1, added: 3, minutes: 1 });
    d.click("Undo");
    assert_eq!(d.session().book.days[today], Day { net: 3, added: 3, minutes: 1 });
}
