//! Book files as the author meets them, on real files in temporary folders.

use eframe::egui::{
    Event, Key, Modifiers, ViewportCommand, ViewportEvent, ViewportId, accesskit::Role, vec2,
};
use egui_kittest::{
    Harness, Node,
    kittest::{AccessKitNode, Queryable, by},
};
use loom_core::{
    Book, Day, Format, Language, TextRef,
    store::{Backups, BookFile, Key as Lock, StoreError},
};
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    time::{Duration, Instant},
};
use storyloom::theme::ThemeKind;
use storyloom::{
    app::{App, Places},
    clock,
    cx::View,
    guard::Guard,
    prefs::Prefs,
    session::Session,
};
use tempfile::TempDir;

#[path = "files/keeping.rs"]
mod keeping;
#[path = "files/secrets.rs"]
mod secrets;

struct Desk {
    h: Harness<'static, Option<App>>,
    dir: TempDir,
    /// What the dialogs of the system will answer.
    picks: Rc<RefCell<Vec<PathBuf>>>,
}

impl Desk {
    fn new() -> Self {
        Self::with(tempfile::tempdir().unwrap(), Prefs::default())
    }
    fn with(dir: TempDir, prefs: Prefs) -> Self {
        clock::fix("2027-03-04T09:30");
        let places = Places { data: Some(dir.path().join("data")), books: dir.path().join("books") };
        fs::create_dir_all(&places.books).unwrap();
        let picks = Rc::new(RefCell::new(vec![]));
        let answers = picks.clone();
        let mut h =
            Harness::builder().with_size(vec2(1280.0, 800.0)).with_step_dt(1.0 / 60.0).build_ui_state(
                move |ui, app: &mut Option<App>| {
                    let app = app.get_or_insert_with(|| {
                        let mut app = App::start(ui.ctx(), prefs.clone(), places.clone(), Guard::Enforced);
                        let answers = answers.clone();
                        app.pick = Box::new(move |_| answers.borrow_mut().pop());
                        app
                    });
                    eframe::App::ui(app, ui, &mut eframe::Frame::_new_kittest());
                },
                None,
            );
        h.run_steps(4);
        Self { h, dir, picks }
    }
    /// The program ends and starts again with the settings it has written.
    fn restart(mut self) -> Self {
        self.app().exit();
        let prefs = Prefs::load(&self.dir.path().join("data"));
        Self::with(self.dir, prefs)
    }

    fn app(&mut self) -> &mut App {
        self.h.state_mut().as_mut().unwrap()
    }
    fn session(&mut self) -> &mut Session {
        self.app().session.as_mut().expect("a book is open")
    }
    fn is_open(&mut self) -> bool {
        self.app().session.is_some()
    }
    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join("books").join(name)
    }
    fn backups(&self) -> Backups {
        Backups { dir: self.dir.path().join("data/backups") }
    }

    /// Goes on until something has happened that needs the disk.
    fn until(&mut self, what: &str, done: impl Fn(&mut Self) -> bool) {
        let start = Instant::now();
        while !done(self) {
            if start.elapsed() > Duration::from_secs(20) {
                let labels: Vec<String> =
                    self.h.query_all_by_label_contains("").map(|n| format!("{n:?}")).collect();
                panic!("waiting for: {what}. On the screen: {labels:?}");
            }
            self.h.run_steps(1);
            std::thread::sleep(Duration::from_millis(1));
        }
        self.h.run_steps(4);
    }
    fn until_saved(&mut self) {
        self.until("everything is saved", |d| !d.session().unsaved());
    }
    fn sees(&self, label: &str) -> bool {
        self.h.query_all_by_label_contains(label).next().is_some()
    }
    fn until_sees(&mut self, label: &str) {
        self.until(label, |d| d.sees(label));
    }
    fn click(&mut self, label: &str) {
        // The last one of a name is the button below its heading, or the one in the dialog on top.
        let last = |d: &Self, act: fn(&Node)| {
            act(&d.h.get_all_by_label(label).last().unwrap());
        };
        last(self, |n| n.scroll_to_me());
        self.h.run_steps(12);
        last(self, |n| n.click());
        self.h.run_steps(12);
    }
    fn field<'a>(&'a self, label: &'a str) -> Node<'a> {
        let is_field = |n: &AccessKitNode| matches!(n.role(), Role::TextInput | Role::PasswordInput);
        self.h.get(by().label(label).predicate(is_field))
    }
    fn type_in(&mut self, field: &str, text: &str) {
        self.field(field).focus();
        self.h.run_steps(2);
        self.h.event(Event::Text(text.into()));
        self.h.run_steps(3);
    }
    fn press(&mut self, modifiers: Modifiers, key: Key) {
        self.h.key_press_modifiers(modifiers, key);
        self.h.run_steps(3);
    }
    fn command(&mut self, key: Key) {
        self.press(Modifiers::COMMAND, key);
    }
    fn drop_file(&mut self, path: &Path) {
        self.h.input_mut().dropped_files.push(std::sync::Arc::new(Dropped(path.into())));
        self.h.run_steps(2);
    }

    fn open(&mut self, path: &Path) {
        self.drop_file(path);
        self.until("the book is open", |d| {
            d.app().session.as_ref().is_some_and(|s| s.path.as_deref() == Some(path))
        });
    }
    /// Writes like the editor does.
    fn write(&mut self, text: &str) {
        let s = self.session();
        let scene = s.book.scenes()[0];
        let end = s.book.node(scene).text.end();
        s.history.record_run(&s.book, "typing", Some((TextRef::Scene(scene), end)));
        s.book.node_mut(scene).text.insert(end..end, text, Format::default());
        s.revision += 1;
        self.h.run_steps(1);
    }
    fn text(&mut self) -> String {
        let book = &self.session().book;
        book.node(book.scenes()[0]).text.plain()
    }
    fn wants_to_close(&mut self) {
        let root = self.h.input_mut().viewports.entry(ViewportId::ROOT).or_default();
        root.events.push(ViewportEvent::Close);
        self.h.run_steps(1);
    }
    fn last_commands(&self) -> Vec<ViewportCommand> {
        self.h.output().viewport_output.values().flat_map(|v| v.commands.clone()).collect()
    }
}

#[derive(Debug)]
struct Dropped(PathBuf);
impl eframe::egui::DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        fs::read(&self.0).map_err(|e| e.to_string())
    }
}

/// A book on disk that is not open.
fn book_file(path: &Path, title: &str, text: &str, password: Option<&str>) -> Book {
    let mut book = Book::new(title, "Işıl Çağlar", Language::Turkish);
    let scene = book.scenes()[0];
    book.node_mut(scene).text = text.into();
    BookFile::create(path, &mut book, password.map(Lock::new), false).unwrap();
    book
}
/// Title and first scene of a book on disk.
fn read(path: &Path, password: Option<&str>) -> Result<(String, String), StoreError> {
    let (_, book) = BookFile::open(path, password)?;
    Ok((book.volume(book.first()).info.title.clone(), book.node(book.scenes()[0]).text.plain()))
}
fn text_of(path: &Path) -> String {
    read(path, None).unwrap().1
}
fn files_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> =
        fs::read_dir(folder).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

// --- new, open, close ------------------------------------------------------------------------

#[test]
fn a_new_book_is_written_and_opens_again() {
    let mut d = Desk::new();
    d.click("New book");
    d.h.event(Event::Text("Kış: Güneşi?".into()));
    d.h.run_steps(3);
    d.type_in("Author", "Işıl Çağlar");
    let menu =
        |n: &AccessKitNode| n.role() == Role::Button && n.label().is_some_and(|l| l.contains("anguage"));
    d.h.get(by().predicate(menu)).click();
    d.h.run_steps(4);
    d.click("Türkçe");
    d.click("Story structure");
    d.click("Üç perde");
    d.click("Create book");
    d.until("the book is open", Desk::is_open);
    let path = d.path("Kış Güneşi.loom");
    assert_eq!(d.session().path.as_deref(), Some(path.as_path()));
    let book = d.session().book.clone();
    assert_eq!(
        (book.volume(book.first()).info.title.as_str(), book.language),
        ("Kış: Güneşi?", Language::Turkish)
    );
    assert_eq!(book.structure.unwrap().name, "Üç perde");

    d.write("Kar yağıyordu.");
    d.session().nav.view = View::Timeline;
    d.click("All books");
    d.until("the book is closed", |d| !d.is_open());
    assert_eq!(text_of(&path), "Kar yağıyordu.");
    assert!(d.sees("Good morning, Işıl") && d.sees("2 words") && d.sees("Opened today at 09:30"));

    let mut d = d.restart();
    d.click("Continue writing");
    d.until("the book is open", Desk::is_open);
    assert_eq!(d.text(), "Kar yağıyordu.");
    assert_eq!(d.session().nav.view, View::Timeline, "where she was");
    d.click("All books");
    d.click("New book");
    let author = d.field("Author").value();
    assert_eq!(author.as_deref(), Some("Işıl Çağlar"), "she does not type it twice");
}

#[test]
fn a_taken_name_gets_a_number_and_the_folder_can_be_changed() {
    let mut d = Desk::new();
    let other = d.dir.path().join("other");
    fs::create_dir(&other).unwrap();
    book_file(&other.join("Kış.loom"), "old", "old", None);
    d.click("New book");
    d.h.event(Event::Text("Kış".into()));
    d.h.run_steps(3);
    d.picks.borrow_mut().push(other.clone());
    d.click("Change the folder");
    assert!(d.sees("Kış 2.loom"));
    d.press(Modifiers::NONE, Key::Enter);
    d.until("the book is open", Desk::is_open);
    assert_eq!(files_in(&other), ["Kış 2.loom", "Kış.loom"]);
    assert_eq!(text_of(&other.join("Kış.loom")), "old");
}

#[test]
fn a_book_that_cannot_be_made_says_why_and_keeps_the_form() {
    let mut d = Desk::new();
    fs::write(d.dir.path().join("a file"), "").unwrap();
    d.click("New book");
    d.h.event(Event::Text("Kış".into()));
    d.h.run_steps(3);
    d.picks.borrow_mut().push(d.dir.path().join("a file/folder"));
    d.click("Change the folder");
    d.click("Create book");
    d.until_sees("The system says:");
    assert!(!d.is_open());
    assert_eq!(d.field("Title").value().as_deref(), Some("Kış"));
}

#[test]
fn the_sample_never_replaces_anything() {
    let mut d = Desk::new();
    for _ in 0..2 {
        d.click("Try the sample book");
        d.until("the sample is open", Desk::is_open);
        d.click("All books");
        d.until("it is closed", |d| !d.is_open());
    }
    assert_eq!(files_in(&d.dir.path().join("books")), ["The Salt Road 2.loom", "The Salt Road.loom"]);
    let uids: Vec<_> = d.app().prefs.recent.iter().map(|r| r.uid.clone()).collect();
    assert!(uids[0] != uids[1] && uids.iter().all(|u| u.len() == 32));
}

#[test]
fn files_that_are_no_books() {
    let mut d = Desk::new();
    let path = d.path("notes.loom");
    fs::write(&path, "Once upon a time").unwrap();
    d.picks.borrow_mut().push(path.clone());
    d.click("Open…");
    d.until_sees("This is not a StoryLoom book");
    d.click("Start from a Word file…");
    assert!(d.sees("A new book from your manuscript"));
    d.press(Modifiers::NONE, Key::Escape);
    d.drop_file(&d.path("gone.loom"));
    d.until_sees("The file is not there");
    d.click("Cancel");
    assert!(!d.is_open());
    assert!(d.app().prefs.recent.is_empty());
    assert_eq!(fs::read(&path).unwrap(), b"Once upon a time");
}

#[test]
fn another_book_opens_after_the_first_is_saved() {
    let mut d = Desk::new();
    let (one, two) = (d.path("one.loom"), d.path("two.loom"));
    book_file(&one, "One", "one", None);
    book_file(&two, "Two", "two", None);
    d.open(&one);
    d.write(" more");
    d.open(&two);
    assert_eq!((d.text(), text_of(&one)), ("two".into(), "one more".into()));
    // Failing to open another one leaves her where she is.
    fs::write(d.path("bad.loom"), "PK nothing").unwrap();
    d.drop_file(&d.path("bad.loom"));
    d.until_sees("This book is damaged");
    d.click("Cancel");
    assert_eq!(d.text(), "two");
}

#[test]
fn a_book_that_is_open_elsewhere_waits() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    book_file(&path, "Kış", "text", None);
    let other = BookFile::open(&path, None).unwrap();
    d.drop_file(&path);
    d.until_sees("This book is already open");
    d.click("Try again");
    d.until_sees("This book is already open");
    drop(other);
    d.click("Try again");
    d.until("the book is open", Desk::is_open);
}

// --- saving ----------------------------------------------------------------------------------

/// Lets simulated time pass and gives the saver the real time it needs.
fn pass(d: &mut Desk, seconds: f32) {
    d.h.run_steps((seconds * 60.0) as usize);
    std::thread::sleep(Duration::from_millis(60));
    d.h.run_steps(1);
    for _ in 0..20 {
        if d.app().session.as_ref().is_some_and(Session::is_saving) {
            std::thread::sleep(Duration::from_millis(100));
            d.h.run_steps(1);
        }
    }
}

#[test]
fn saves_after_a_pause_and_at_least_every_ten_seconds() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    book_file(&path, "Kış", "", None);
    d.open(&path);
    assert!(d.sees("Saved"));
    d.write("bir");
    pass(&mut d, 1.8);
    assert!(d.session().unsaved() && d.sees("Saving…"));
    pass(&mut d, 0.4);
    d.until_saved();
    assert!(d.sees("Saved"));
    let (saved, start) = (d.session().saved, d.h.ctx.input(|i| i.time));
    while d.session().saved == saved {
        d.write(".");
        pass(&mut d, 0.5);
    }
    let took = d.h.ctx.input(|i| i.time) - start;
    assert!((9.9..11.5).contains(&took), "after {took} seconds of typing");
    d.until_saved();
}

/// Seconds on the clock of the app until everything is saved. It goes on in small steps, so that
/// a slow disk has time.
fn saved_after(d: &mut Desk) -> f64 {
    let time = |d: &Desk| d.h.ctx.input(|i| i.time);
    let start = time(d);
    d.h.run_steps(1);
    while d.session().unsaved() {
        std::thread::sleep(Duration::from_millis(100));
        d.h.run_steps(1);
    }
    time(d) - start
}

#[test]
fn saves_at_once_when_asked_or_when_the_window_loses_the_focus() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    book_file(&path, "Kış", "", None);
    d.open(&path);
    d.write("bir");
    d.command(Key::S);
    assert!(saved_after(&mut d) < 1.0, "without waiting two seconds");
    d.write(" iki");
    d.h.event(Event::WindowFocused(false));
    assert!(saved_after(&mut d) < 1.0);
    d.command(Key::S);
    assert!(d.sees("Everything is saved."));
    d.app().exit();
    assert_eq!(text_of(&path), "bir iki");
}

#[test]
fn closing_the_window_saves_first() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    book_file(&path, "Kış", "", None);
    d.open(&path);
    d.write("son söz");
    d.wants_to_close();
    assert!(d.last_commands().contains(&ViewportCommand::CancelClose));
    d.until("the window closes", |d| d.last_commands().contains(&ViewportCommand::Close));
    assert!(!d.session().unsaved());
    d.wants_to_close();
    assert!(d.last_commands().is_empty(), "nothing holds it back any more");
    // A system that shuts down does not ask: the end itself saves, too.
    d.write("!");
    d.app().exit();
    assert_eq!(text_of(&path), "son söz!");
}

#[cfg(unix)]
fn allow(folder: &Path, on: bool) {
    use std::os::unix::fs::PermissionsExt;
    let mode = if on { 0o700 } else { 0o500 };
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
}

#[cfg(unix)]
#[test]
fn a_read_only_folder_is_told_and_save_as_goes_on() {
    let mut d = Desk::new();
    let folder = d.dir.path().join("books");
    let path = d.path("Kış.loom");
    book_file(&path, "Kış", "", None);
    d.open(&path);
    allow(&folder, false);
    d.write("bir");
    d.command(Key::S);
    d.until_sees("Not saved: the system does not allow it");
    pass(&mut d, 25.0);
    assert!(d.session().unsaved() && d.sees("Not saved"), "it keeps trying and says so");

    d.click("All books");
    d.until_sees("Your last changes are not saved yet");
    d.click("Back to the book");
    assert!(d.is_open());
    d.click("Not saved: the system does not allow it");
    let other = d.dir.path().join("stick");
    d.picks.borrow_mut().push(other.clone());
    d.click("Save as…");
    d.until("the book has moved", |d| d.session().path.as_deref() == Some(&other.join("Kış.loom")));
    assert!(!d.session().unsaved() && d.sees("Saved"));
    d.write(" iki");
    d.click("All books");
    d.until("the book is closed", |d| !d.is_open());
    allow(&folder, true);
    assert_eq!((text_of(&path), text_of(&other.join("Kış.loom"))), (String::new(), "bir iki".into()));
}

#[cfg(unix)]
#[test]
fn a_failed_save_works_later_by_itself() {
    let mut d = Desk::new();
    let folder = d.dir.path().join("books");
    let path = d.path("Kış.loom");
    book_file(&path, "Kış", "", None);
    d.open(&path);
    allow(&folder, false);
    d.write("bir");
    d.command(Key::S);
    d.until_sees("Not saved");
    allow(&folder, true);
    pass(&mut d, 11.0);
    d.until_saved();
    assert!(!d.sees("Not saved"));
    assert_eq!(files_in(&folder), ["Kış.loom"]);
}

#[cfg(unix)]
#[test]
fn closing_anyway_keeps_the_changes_among_the_earlier_versions() {
    let mut d = Desk::new();
    let folder = d.dir.path().join("books");
    let path = d.path("Kış.loom");
    let uid = book_file(&path, "Kış", "", None).uid;
    d.open(&path);
    allow(&folder, false);
    d.write("nearly lost");
    d.wants_to_close();
    d.until_sees("Your last changes are not saved yet");
    assert!(!d.last_commands().contains(&ViewportCommand::Close));
    d.click("Close anyway");
    d.until("the window closes", |d| !d.is_open() || !d.session().unsaved());
    let mut d = d.restart();
    allow(&folder, true);
    let newest = &d.backups().list(&uid)[0];
    assert_eq!(newest.created, "2027-03-04T09:30");
    assert_eq!(text_of(&newest.path), "nearly lost");
    assert!(d.sees("Newer changes in earlier versions"));

    // The same when the system does not wait for an answer.
    d.open(&path);
    allow(&folder, false);
    d.write("nearly lost again");
    d.app().exit();
    allow(&folder, true);
    assert_eq!(text_of(&d.backups().list(&uid)[0].path), "nearly lost again");
}

#[test]
fn a_version_from_outside_becomes_a_copy_when_she_keeps_hers() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    book_file(&path, "Kış", "", None);
    book_file(&d.dir.path().join("theirs.loom"), "Kış", "theirs", None);
    d.open(&path);
    fs::copy(d.dir.path().join("theirs.loom"), &path).unwrap();
    d.write("mine");
    d.command(Key::S);
    d.until_sees("There are two versions of this book");
    d.click("Decide later");
    d.write("!");
    pass(&mut d, 3.0);
    assert!(!d.sees("There are two versions of this book"), "she is asked once");
    assert_eq!(text_of(&d.dir.path().join("theirs.loom")), "theirs");
    d.click("Not saved: the file was changed elsewhere");
    d.click("Keep mine");
    d.until_saved();
    assert!(d.sees("The other one is kept next to it."));
    d.app().exit();
    assert_eq!(text_of(&path), "mine!");
    let names = files_in(&d.dir.path().join("books"));
    assert!(names.len() == 2 && names[0].starts_with("Kış (other version 20"), "{names:?}");
    assert_eq!(text_of(&d.path(&names[0])), "theirs");
}

#[test]
fn her_version_becomes_a_copy_when_she_opens_the_other() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    book_file(&path, "Kış", "", None);
    book_file(&d.dir.path().join("theirs.loom"), "Kış", "theirs", None);
    d.open(&path);
    fs::copy(d.dir.path().join("theirs.loom"), &path).unwrap();
    d.write("mine");
    d.click("All books");
    d.until_sees("There are two versions of this book");
    d.click("Open the other version");
    d.until("the other version is open", |d| d.is_open() && d.text() == "theirs");
    d.app().exit();
    assert_eq!(text_of(&path), "theirs");
    assert_eq!(text_of(&d.path("Kış (my version 2027-03-04 0930).loom")), "mine");
    assert_eq!(files_in(&d.dir.path().join("books")).len(), 2);
}

// --- earlier versions ------------------------------------------------------------------------

#[test]
fn a_damaged_book_opens_from_an_earlier_version() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    let uid = book_file(&path, "Kış", "whole", None).uid;
    d.open(&path);
    d.until("a backup is made", |d| d.backups().list(&uid).len() == 1);
    d.click("All books");
    d.until("it is closed", |d| !d.is_open());
    let good = fs::read(&path).unwrap();
    fs::write(&path, &good[..good.len() / 2]).unwrap();

    d.click("Continue writing");
    d.until_sees("This book is damaged");
    d.click("Earlier versions…");
    let label = d.backups().list(&uid)[0].created.clone();
    let label = format!("Open the version: {}, {}", clock::spoken(&label), &label[11..]);
    d.click(&label);
    d.until("the version is open", Desk::is_open);
    assert_eq!(d.text(), "whole");
    let copy = d.session().path.clone().unwrap();
    let name = copy.file_name().unwrap().to_str().unwrap().to_owned();
    assert!(name.starts_with("Kış (version 20"), "{name}");
    assert_ne!(d.session().book.uid, uid, "with backups of its own");
    assert_eq!(fs::read(&path).unwrap(), good[..good.len() / 2], "the file is left as it is");
}

#[test]
fn an_earlier_version_never_replaces_the_open_book() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    let uid = book_file(&path, "Kış", "old", None).uid;
    d.open(&path);
    d.until("a backup is made", |d| d.backups().list(&uid).len() == 1);
    d.write(" and new");
    d.command(Key::Comma);
    d.click("Safety");
    d.click("Earlier versions…");
    let created = d.backups().list(&uid)[0].created.clone();
    d.click(&format!("Open the version: {}, {}", clock::spoken(&created), &created[11..]));
    d.until("the version is open", |d| d.text() == "old");
    assert_eq!(text_of(&path), "old and new");
}

// --- password --------------------------------------------------------------------------------

fn set_password(d: &mut Desk, old: Option<&str>, new: &str) {
    d.command(Key::Comma);
    d.click("This book");
    d.click(if old.is_some() { "Change or remove…" } else { "Set a password…" });
    if let Some(old) = old {
        d.type_in("Old password", old);
    }
    d.type_in("New password", new);
    d.type_in("Repeat password", new);
    d.click(if old.is_some() { "Change password" } else { "Set password" });
}

#[test]
fn a_password_is_added_changed_and_removed() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    let uid = book_file(&path, "Gizli Başlık", "metin", None).uid;
    d.open(&path);
    d.until("a backup is made", |d| d.backups().list(&uid).len() == 1);
    set_password(&mut d, None, "ığdır");
    let backup = d.backups().list(&uid)[0].path.clone();
    d.until("the old backup is encrypted", |_| {
        matches!(BookFile::open(&backup, None), Err(StoreError::NeedsPassword))
    });
    assert_eq!(read(&backup, Some("ığdır")).unwrap().1, "metin");
    assert!(d.sees("The book is protected with the new password."));

    // The settings know nothing of what is in the book.
    let mut d = d.restart();
    let settings = fs::read_to_string(d.dir.path().join("data/settings.json")).unwrap();
    assert!(!settings.contains("Gizli") && !settings.contains("Çağlar") && settings.contains("Kış.loom"));
    assert!(d.sees("With a password") && !d.sees("Gizli"));

    d.click("Continue writing");
    d.until_sees("This book is protected.");
    d.h.event(Event::Text("igdir".into()));
    d.h.run_steps(3);
    d.press(Modifiers::NONE, Key::Enter);
    d.until_sees("That was not the right password.");
    d.h.event(Event::Text("ığdır".into()));
    d.h.run_steps(3);
    d.press(Modifiers::NONE, Key::Enter);
    d.until("the book is open", Desk::is_open);
    assert_eq!(d.text(), "metin");

    set_password(&mut d, Some("wrong"), "yeni");
    d.until_sees("The old password is not right.");
    d.click("Cancel");
    set_password(&mut d, Some("ığdır"), "yeni");
    d.until_sees("The book is protected with the new password.");

    d.command(Key::Comma);
    d.click("This book");
    d.click("Change or remove…");
    d.click("Remove");
    d.type_in("Old password", "yeni");
    d.click("Remove password");
    d.until_sees("The password is removed.");
    d.app().exit();
    assert_eq!(read(&path, None).unwrap(), ("Gizli Başlık".into(), "metin".into()));
}

#[test]
fn a_changed_password_is_the_only_one_that_opens_the_book() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    book_file(&path, "Kış", "metin", Some("eski"));
    d.drop_file(&path);
    d.until_sees("This book is protected.");
    d.type_in("Password", "eski");
    d.click("Open");
    d.until("the book is open", Desk::is_open);
    set_password(&mut d, Some("eski"), "yeni");
    d.until_sees("The book is protected with the new password.");
    d.write("!");
    d.app().exit();
    assert!(matches!(read(&path, Some("eski")), Err(StoreError::WrongPassword)));
    assert_eq!(read(&path, Some("yeni")).unwrap().1, "metin!");
}

#[test]
fn backups_that_cannot_be_protected_are_told() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    let uid = book_file(&path, "Kış", "metin", None).uid;
    d.open(&path);
    d.until("a backup is made", |d| d.backups().list(&uid).len() == 1);
    let folder = d.backups().dir.join(&uid);
    // A folder in the way of the new file.
    let name = d.backups().list(&uid)[0].path.file_name().unwrap().to_str().unwrap().to_owned();
    fs::create_dir_all(folder.join(format!(".{name}.saving/x"))).unwrap();
    set_password(&mut d, None, "ığdır");
    d.until_sees("Not all backups are protected");
    d.click("OK");
    d.app().exit();
    assert!(read(&path, Some("ığdır")).is_ok());
}

#[test]
fn a_backup_that_failed_is_told_in_her_words() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    let uid = book_file(&path, "Kış", "metin", None).uid;
    // A file where the folder of the backups should be.
    fs::create_dir_all(d.backups().dir).unwrap();
    fs::write(d.backups().dir.join(&uid), "").unwrap();
    d.open(&path);
    d.write("!");
    d.until_saved();
    d.command(Key::Comma);
    d.click("Safety");
    assert!(d.sees("The last backup could not be made: the file cannot be written"));
}

// --- the list of books, the writing record -----------------------------------------------------

#[test]
fn the_list_shows_the_last_book_first_and_what_is_missing() {
    let mut d = Desk::new();
    for name in ["bir", "iki", "üç"] {
        book_file(&d.path(&format!("{name}.loom")), name, "bir iki", None);
        d.open(&d.path(&format!("{name}.loom")));
    }
    d.click("All books");
    d.until("the book is closed", |d| !d.is_open());
    let names = |d: &mut Desk| d.app().prefs.recent.iter().map(|r| r.name()).collect::<Vec<_>>();
    assert_eq!(names(&mut d), ["üç", "iki", "bir"]);
    fs::remove_file(d.path("iki.loom")).unwrap();
    let mut d = d.restart();
    d.until_sees("The file is missing");
    d.click("Open iki");
    d.until_sees("The file is not there");
    d.click("Earlier versions…");
    assert!(d.sees("Open the version"), "they are still there");
    d.click("Close");
    d.click("More: iki");
    d.click("Remove from the list");
    assert_eq!(names(&mut d), ["üç", "bir"]);
    assert!(d.path("bir.loom").exists());
}

#[test]
fn writing_is_recorded_and_import_is_not() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    book_file(&path, "Kış", "bir iki", None);
    d.open(&path);
    d.write(" üç dört");
    d.write(" beş");
    let today = "2027-03-04";
    assert_eq!(d.session().book.days[today], Day { net: 3, added: 3, minutes: 1 });
    let s = d.session();
    s.history.record(&s.book, "import", None);
    let chapter = s.book.children(s.book.first())[0];
    let new = s.book.add_node(chapter, 9, loom_core::NodeKind::Scene, "").unwrap();
    s.book.node_mut(new).text = "five words from a file".into();
    s.revision += 1;
    d.h.run_steps(1);
    assert_eq!((d.session().words(), d.session().nav.written), (10, 3));
    clock::fix("2027-03-04T09:31");
    // Undo takes back the import and then the words, but not the time.
    d.click("Undo");
    assert_eq!(d.session().book.days[today], Day { net: 3, added: 3, minutes: 2 });
    d.click("Undo");
    assert_eq!(d.session().book.days[today], Day { net: 0, added: 3, minutes: 2 });
    assert_eq!(d.text(), "bir iki");
    d.until_saved();
    d.app().exit();
    let book = BookFile::open(&path, None).unwrap().1;
    assert_eq!(book.days[today].minutes, 2, "the record is saved with the book");
}

#[test]
fn a_new_language_changes_the_spelling() {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    book_file(&path, "Kış", "", None);
    d.open(&path);
    assert!(d.session().speller.check("yağmur"));
    d.command(Key::Comma);
    d.click("This book");
    d.click("Language");
    d.click("English (US)");
    assert_eq!(d.session().book.language, Language::EnglishUs);
    assert!(d.session().speller.check("rain") && !d.session().speller.check("yağmur"));
    d.click("Close");
    d.click("Undo");
    d.h.run_steps(2);
    assert!(d.session().speller.check("yağmur"));
}

#[test]
fn starting_from_a_word_file_goes_on_with_the_import() {
    let mut d = Desk::new();
    d.click("Start from a Word file…");
    d.click("Create and choose the file…");
    d.until("the book is open", Desk::is_open);
    assert!(d.path("Untitled book.loom").exists());
    // Nothing else may stand in the way of the dialog.
    assert!(!d.sees("A new book from your manuscript"));
}

#[test]
fn a_new_series_is_named_and_remembered_as_one() {
    let mut d = Desk::new();
    d.click("New book");
    d.click("A series");
    d.type_in("Name of the series", "Tuz Yolu");
    d.type_in("Title of the first book", "Kül");
    d.click("Create series");
    d.until("the series is open", Desk::is_open);
    assert!(d.path("Tuz Yolu.loom").exists());
    let b = d.session().book.clone();
    assert_eq!((b.title.as_str(), b.title_of(b.first()), b.volumes().len()), ("Tuz Yolu", "Kül", 1));
    d.click("All books");
    d.until("it is closed", |d| !d.is_open());
    let recent = d.app().prefs.recent[0].clone();
    assert_eq!((recent.title.as_str(), recent.colors.len()), ("Tuz Yolu", 1));
    assert!(d.sees("1 book"));
}

#[test]
fn a_series_with_a_password_tells_nothing() {
    let mut d = Desk::new();
    let path = d.path("secret.loom");
    let mut b = storyloom::sample::series();
    b.uid.clear();
    let key = Lock::new("mavi");
    drop(BookFile::create(&path, &mut b, Some(key), false).unwrap());
    d.drop_file(&path);
    d.until_sees("Password");
    d.type_in("Password", "mavi");
    d.press(Modifiers::NONE, Key::Enter);
    d.until("it is open", Desk::is_open);
    d.click("All books");
    d.until("it is closed", |d| !d.is_open());
    let recent = &d.app().prefs.recent[0];
    assert!(recent.locked && recent.title.is_empty() && recent.colors.is_empty() && recent.words == 0);
}

#[test]
fn a_manuscript_dropped_on_the_window_is_offered_for_import() {
    let mut d = Desk::new();
    let path = d.path("Kış.md");
    fs::write(&path, "# Bir\n\nKar yağdı.\n").unwrap();
    d.drop_file(&path);
    assert!(d.sees("A new book from your manuscript") && d.sees("Kış.md"));
    d.click("Create and import");
    d.until("the book is open", Desk::is_open);
    d.until_sees("This is what was found");
    assert_eq!(d.session().book.name(), "Kış");

    // In an open book it goes there, whatever screen is shown.
    let mut d = Desk::new();
    let open = d.path("one.loom");
    book_file(&open, "One", "one", None);
    d.open(&open);
    d.command(Key::Num7);
    fs::write(d.path("two.md"), "# Two").unwrap();
    d.drop_file(&d.path("two.md"));
    d.until_sees("This is what was found");
    assert!(d.session().book.maps.is_empty() && !d.sees("could not be read"));
}

#[test]
fn a_text_file_dropped_on_the_window_is_offered_for_import() {
    let mut d = Desk::new();
    let path = d.path("Işık.txt");
    fs::write(&path, "Kar yağdı.").unwrap();
    d.drop_file(&path);
    assert!(d.sees("A new book from your manuscript") && d.sees("Işık.txt"));
    let mut d = Desk::new();
    let open = d.path("one.loom");
    book_file(&open, "One", "one", None);
    d.open(&open);
    fs::write(d.path("two.TXT"), "İki").unwrap();
    d.drop_file(&d.path("two.TXT"));
    d.until_sees("This is what was found");
}

#[test]
fn a_screenplay_dropped_on_the_window_is_offered_for_import() {
    let mut d = Desk::new();
    let path = d.path("Film.fountain");
    fs::write(&path, "İÇ. EV - GECE\n\nKar yağıyor.").unwrap();
    d.drop_file(&path);
    assert!(d.sees("A new book from your manuscript") && d.sees("Film.fountain"));
}

// --- never lose a word -----------------------------------------------------------------------

/// A desk with an open book, and where its file is.
fn at_work() -> (Desk, PathBuf) {
    let mut d = Desk::new();
    let path = d.path("Kış.loom");
    book_file(&path, "Kış", "Kar yağdı.", None);
    d.open(&path);
    (d, path)
}
/// The author closes the window, and the program ends as soon as it says it can.
fn close_window(d: &mut Desk) {
    d.wants_to_close();
    for _ in 0..200 {
        if !d.session().unsaved() {
            break;
        }
        d.h.run_steps(1);
        std::thread::sleep(Duration::from_millis(5));
    }
    d.app().exit();
}

#[test]
fn a_title_that_is_being_typed_survives_closing_the_window() {
    let (mut d, path) = at_work();
    let scene = d.session().book.scenes()[0];
    let row = d.h.get_all_by_role(Role::TreeItem).last().unwrap().rect().center();
    for pressed in [true, false, true, false] {
        let button = eframe::egui::PointerButton::Primary;
        d.h.event(Event::PointerMoved(row));
        d.h.event(Event::PointerButton { pos: row, button, pressed, modifiers: Modifiers::NONE });
        d.h.run_steps(2);
    }
    d.h.event(Event::Text("Işık".into()));
    d.h.run_steps(2);
    close_window(&mut d);
    assert_eq!(BookFile::open(&path, None).unwrap().1.node(scene).title, "Işık");
}

#[test]
fn an_unfinished_letter_survives_closing_the_window() {
    let (mut d, path) = at_work();
    let is_page = |n: &AccessKitNode| n.value().as_deref() == Some("Kar yağdı.");
    d.h.get(by().predicate(is_page)).focus();
    d.h.run_steps(3);
    let composing = eframe::egui::ImeEvent::Preedit { text: "ğı".into(), active_range_chars: Some(2..2) };
    d.h.event(Event::Ime(composing));
    d.h.run_steps(2);
    close_window(&mut d);
    assert_eq!(text_of(&path), "ğıKar yağdı.");
}

#[test]
fn a_crash_saves_what_was_typed_a_moment_ago() {
    let (mut d, path) = at_work();
    d.write(" Ela kapıyı açtı.");
    d.app().pick = Box::new(|_| panic!("the dialog of the system is broken"));
    let crash = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| d.command(Key::O)));
    assert!(crash.is_err(), "the program does not go on as if nothing had happened");
    assert_eq!(text_of(&path), "Kar yağdı. Ela kapıyı açtı.");
}

#[test]
fn a_crash_does_not_save_a_broken_book() {
    let (mut d, path) = at_work();
    d.write(" Ela kapıyı açtı.");
    let s = d.session();
    s.history.record(&s.book, "move", None);
    let scene = s.book.scenes()[0];
    s.book.node_mut(scene).children.push(loom_core::NodeId(9999));
    s.revision += 1;
    d.app().pick = Box::new(|_| panic!("the dialog of the system is broken"));
    let crash = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| d.command(Key::O)));
    assert!(crash.is_err());
    assert_eq!(text_of(&path), "Kar yağdı. Ela kapıyı açtı.", "all but the change that broke it");
}

#[cfg(unix)]
#[test]
fn a_book_is_known_by_another_name_of_its_file() {
    let (mut d, path) = at_work();
    let link = d.path("Kısayol.loom");
    std::os::unix::fs::symlink(&path, &link).unwrap();
    d.drop_file(&link);
    d.until_sees("This book is open already.");
    assert!(!d.sees("Another StoryLoom window"));
}

/// A drive that went away can leave a save waiting for minutes.
#[test]
fn a_disk_that_does_not_answer_keeps_nobody_waiting() {
    let (mut d, path) = at_work();
    let uid = d.session().book.uid.clone();
    d.session().saver.take().unwrap().finish().unwrap();
    let file = BookFile::open(&path, None).unwrap().0;
    // Answers once and then never again.
    let stuck = || loop {
        std::thread::park();
    };
    d.session().saver = Some(loom_core::store::Saver::new(file, None, stuck));
    d.write(" Ela bekledi.");
    d.until_saved();
    d.write(" Kimse gelmedi.");
    pass(&mut d, 5.0);
    assert!(d.sees("Saving…"));
    pass(&mut d, 25.0);
    assert!(d.sees("Not saved: the disk does not answer"));

    d.wants_to_close();
    d.until_sees("Your last changes are not saved yet");
    assert!(d.sees("The disk does not answer"));
    d.click("Close anyway");
    d.until("the window may close", |d| !d.session().unsaved());
    let start = Instant::now();
    d.app().exit();
    assert!(start.elapsed() < Duration::from_secs(5), "ending does not wait for the disk");
    let kept = d.backups().list(&uid);
    assert_eq!(text_of(&kept[0].path), "Kar yağdı. Ela bekledi. Kimse gelmedi.");
}

#[test]
fn after_a_question_she_writes_on_where_she_was() {
    let (mut d, path) = at_work();
    let is_page = |n: &AccessKitNode| n.value().as_deref() == Some("Kar yağdı.");
    d.h.get(by().predicate(is_page)).focus();
    d.h.run_steps(3);
    let theirs = d.path("theirs.loom");
    book_file(&theirs, "Kış", "Başka bir metin.", None);
    fs::rename(&theirs, &path).unwrap();
    d.h.event(Event::Text("O gece ".into()));
    d.h.run_steps(2);
    pass(&mut d, 3.0);
    d.until_sees("There are two versions of this book");
    d.press(Modifiers::NONE, Key::Escape);
    d.h.run_steps(4);
    d.h.event(Event::Text("çok ".into()));
    d.h.run_steps(2);
    assert_eq!(d.text(), "O gece çok Kar yağdı.");
}

// --- pictures --------------------------------------------------------------------------------

/// Writes the questions about files to target/shots/file-*.png.
#[test]
#[ignore = "writes pictures instead of checking anything"]
#[cfg(unix)]
fn pictures() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    fs::create_dir_all(&dir).unwrap();
    for (theme, suffix) in
        [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
    {
        let prefs = Prefs { theme, ..Prefs::default() };
        let desk = || Desk::with(tempfile::tempdir().unwrap(), prefs.clone());
        let shoot = |d: &mut Desk, name: &str| {
            d.h.run_steps(20);
            d.h.render().unwrap().save(dir.join(format!("file-{name}-{suffix}.png"))).unwrap();
        };

        let mut d = desk();
        let locked = d.path("Kış Güneşi.loom");
        book_file(&locked, "Kış Güneşi", "Kar yağıyordu.", Some("mavi kapı"));
        d.drop_file(&locked);
        d.until_sees("Password");
        shoot(&mut d, "password");
        d.type_in("Password", "yeşil kapı");
        d.press(Modifiers::NONE, Key::Enter);
        d.until_sees("That was not the right password.");
        shoot(&mut d, "wrong-password");

        let mut d = desk();
        let path = d.path("Tuz Yolu.loom");
        book_file(&path, "Tuz Yolu", "Deniz çekildi.", None);
        d.open(&path);
        d.write(" Kum ıslaktı.");
        shoot(&mut d, "unsaved");
        d.until_saved();
        shoot(&mut d, "saved");
        let uid = d.session().book.uid.clone();
        d.until("a backup is made", |d| !d.backups().list(&uid).is_empty());
        let one = d.backups().list(&uid)[0].path.clone();
        for name in ["2027-03-04T08-10", "2027-03-03T22-10", "2027-03-03T09-15", "2027-02-11T18-00"] {
            fs::copy(&one, one.with_file_name(format!("{name}.loom"))).unwrap();
        }
        d.command(Key::Comma);
        d.click("Safety");
        shoot(&mut d, "safety");
        d.click("Earlier versions…");
        shoot(&mut d, "versions");

        let mut d = desk();
        let path = d.path("Tuz Yolu.loom");
        book_file(&path, "Tuz Yolu", "Deniz çekildi.", None);
        d.open(&path);
        fs::write(&path, fs::read(&path).unwrap().repeat(2)).unwrap();
        d.write(" Kum ıslaktı.");
        d.command(Key::S);
        d.until_sees("There are two versions of this book");
        shoot(&mut d, "changed");

        let mut d = desk();
        let path = d.path("Tuz Yolu.loom");
        book_file(&path, "Tuz Yolu", "Deniz çekildi.", None);
        d.open(&path);
        allow(&d.path(""), false);
        d.write(" Kum ıslaktı.");
        d.command(Key::S);
        d.until_sees("Not saved");
        shoot(&mut d, "not-saved");
        d.wants_to_close();
        d.until_sees("Close anyway");
        shoot(&mut d, "leaving");
        allow(&d.path(""), true);

        let mut d = desk();
        let path = d.path("Tuz Yolu.loom");
        book_file(&path, "Tuz Yolu", "Deniz çekildi.", None);
        let bytes = fs::read(&path).unwrap();
        fs::write(&path, &bytes[..bytes.len() / 2]).unwrap();
        d.drop_file(&path);
        d.until_sees("This book is damaged");
        shoot(&mut d, "damaged");

        let mut d = desk();
        let path = d.path("Tuz Yolu.loom");
        book_file(&path, "Tuz Yolu", "Deniz çekildi.", None);
        d.open(&path);
        keeping::block(&path, true);
        set_password(&mut d, None, "mavi kapı");
        d.until_sees("Not saved");
        d.write(" Kum ıslaktı.");
        d.click("All books");
        d.until_sees("Close anyway");
        shoot(&mut d, "leaving-password");
        d.click("Close anyway");
        d.until("the book is closed", |d| !d.is_open());
        shoot(&mut d, "password-not-changed");
        keeping::block(&path, false);
        d.open(&path);
        shoot(&mut d, "kept");
        d.click("Not now");
        d.command(Key::Comma);
        d.click("Safety");
        d.click("Earlier versions…");
        shoot(&mut d, "versions-kept");
        d.click("Close");
        for name in ["Tuz Yolu (other version 2027-01-01 1000)", "Yedek"] {
            fs::copy(&path, d.path(&format!("{name}.loom"))).unwrap();
        }
        set_password(&mut d, None, "mavi kapı");
        d.until_sees("Some copies can still be read");
        shoot(&mut d, "copies");
        d.click("OK");
        fs::rename(&path, d.path("Tuz Yolu son.loom")).unwrap();
        d.write(" Yine.");
        d.until_sees("The file of this book was gone");
        shoot(&mut d, "gone");
    }
}
