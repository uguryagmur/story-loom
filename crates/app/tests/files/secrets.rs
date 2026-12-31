//! A book with a password leaves nothing readable that StoryLoom has made.

use super::keeping::{BLOCKED, block, close_anyway};
use super::*;

fn is_locked(path: &Path) -> bool {
    matches!(BookFile::open(path, None), Err(StoreError::NeedsPassword))
}
fn open_with(d: &mut Desk, path: &Path, password: &str) {
    d.drop_file(path);
    d.until_sees("This book is protected.");
    d.type_in("Password", password);
    d.click("Open");
    d.until("the book is open", Desk::is_open);
}
/// Everything up to the button that sets the password.
fn type_password(d: &mut Desk, password: &str) {
    d.command(Key::Comma);
    d.click("This book");
    d.click("Set a password…");
    d.type_in("New password", password);
    d.type_in("Repeat password", password);
}

#[test]
fn versions_that_a_crash_left_readable_are_protected_when_the_book_opens() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    let uid = book_file(&path, "Kış", "metin", Some("ığdır")).uid;
    let left = d.backups().dir.join(&uid).join("2026-03-01T10-00.loom");
    fs::create_dir_all(left.parent().unwrap()).unwrap();
    let mut old = Book::new("Kış", "", Language::Turkish);
    BookFile::create(&left, &mut old, None, false).unwrap();
    open_with(&mut d, &path, "ığdır");
    d.until("the version is protected", |_| is_locked(&left));
    assert!(read(&left, Some("ığdır")).is_ok());
}

#[test]
fn saving_elsewhere_with_a_new_password_protects_the_versions() {
    let (mut d, path) = at_work();
    let uid = d.session().book.uid.clone();
    d.until("a backup is made", |d| d.backups().list(&uid).len() == 1);
    let backup = d.backups().list(&uid)[0].path.clone();
    block(&path, true);
    set_password(&mut d, None, "ığdır");
    d.until_sees("Not saved");
    d.click(BLOCKED[0]);
    let other = d.dir.path().join("stick");
    d.picks.borrow_mut().push(other.clone());
    d.click("Save as…");
    d.until("the book has moved", |d| d.session().path.as_deref() == Some(&other.join("Kış.loom")));
    d.until("the version is protected", |_| is_locked(&backup));
    // The file in the old place could not be changed; she has to know.
    d.until_sees("Some copies can still be read");
    let old = Path::new("books").join("Kış.loom");
    assert!(d.sees(&old.display().to_string()));
}

#[test]
fn a_password_that_did_not_get_into_the_file_is_told() {
    let (mut d, path) = at_work();
    let uid = d.session().book.uid.clone();
    block(&path, true);
    set_password(&mut d, None, "ığdır");
    d.until_sees("Not saved");
    d.click("All books");
    d.until_sees("The new password is not in the file yet.");
    d.click("Close anyway");
    d.until("the book is closed", |d| !d.is_open());
    block(&path, false);
    assert!(d.sees("The password was not changed."));
    assert!(!d.sees("With a password"), "the list tells how the file really is");
    assert!(!is_locked(&path));
    assert!(is_locked(&d.backups().list(&uid)[0].path), "the kept changes have it");
}

#[test]
fn kept_changes_of_a_book_with_a_password_are_protected() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    let uid = book_file(&path, "Kış", "metin", Some("ığdır")).uid;
    open_with(&mut d, &path, "ığdır");
    close_anyway(&mut d, &path, " daha");
    let list = d.backups().list(&uid);
    assert!(list.iter().all(|b| is_locked(&b.path)));
    assert!(list.iter().any(|b| read(&b.path, Some("ığdır")).unwrap().1 == "metin daha"));
}

#[test]
fn readable_copies_are_named_and_forgotten_by_the_list() {
    let (mut d, path) = at_work();
    let books = d.path("");
    for name in ["Kış (other version 2027-01-01 1000)", "Yedek"] {
        fs::copy(&path, books.join(format!("{name}.loom"))).unwrap();
    }
    book_file(&d.path("Kış (my version 2027-01-01 1000).loom"), "Kış", "mine", None);
    book_file(&d.path("Başka.loom"), "Başka", "another book", None);
    let uid = d.session().book.uid.clone();
    let known = d.path("Yedek.loom");
    d.app().prefs.recent.push(storyloom::prefs::Recent {
        path: known.clone(),
        uid,
        title: "Gizli".into(),
        author: "Işıl Çağlar".into(),
        words: 7,
        ..Default::default()
    });
    set_password(&mut d, None, "ığdır");
    d.until_sees("Some copies can still be read");
    assert!(d.sees("other version 2027") && d.sees("my version 2027") && d.sees("Yedek.loom"));
    assert!(!d.sees("Başka.loom") && known.exists());
    d.click("OK");
    let recent = d.app().prefs.recent(&known).unwrap().clone();
    assert_eq!((recent.title.as_str(), recent.author.as_str(), recent.words), ("", "", 0));
    let d = d.restart();
    let settings = fs::read_to_string(d.dir.path().join("data/settings.json")).unwrap();
    assert!(!settings.contains("Gizli") && !settings.contains("Çağlar"));
}

#[test]
fn a_password_is_not_forgotten_when_the_program_ends_at_once() {
    let (mut d, path) = at_work();
    type_password(&mut d, "ığdır");
    let n = d.h.get_all_by_label("Set password").count();
    d.h.get_all_by_label("Set password").nth(n - 1).unwrap().click();
    d.h.run_steps(1);
    d.app().exit();
    assert_eq!(read(&path, Some("ığdır")).unwrap().1, "Kar yağdı.");
    assert!(is_locked(&path));
}

#[test]
fn another_book_never_gets_the_password_of_the_last() {
    let (mut d, path) = at_work();
    let other = d.path("Başka.loom");
    book_file(&other, "Başka", "another book", None);
    type_password(&mut d, "ığdır");
    let n = d.h.get_all_by_label("Set password").count();
    d.h.get_all_by_label("Set password").nth(n - 1).unwrap().click();
    d.h.run_steps(1);
    d.open(&other);
    pass(&mut d, 1.0);
    d.app().exit();
    assert!(is_locked(&path) && !is_locked(&other));
}
