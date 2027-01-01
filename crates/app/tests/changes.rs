//! A book goes to an editor and comes back: the encrypted copy, its changes, and what the author
//! decides, used like she does.

use eframe::egui::{DroppedFile, Event, Key, Modifiers, PointerButton, Vec2, accesskit::Role, vec2};
use egui_kittest::{
    Harness, Node,
    kittest::{AccessKitNode, NodeT, Queryable, by},
};
use loom_core::{
    Book, Comment, Format, Language, NodeId, NodeKind, Pos, SheetKind, TextRef,
    store::{self, BookFile, Key as Lock, StoreError},
};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
    time::{Duration, Instant},
};
use storyloom::{
    app::App, clock, cx::View, prefs::Prefs, sample, session::Session, theme::ThemeKind,
    views::publish::System,
};
use tempfile::TempDir;

#[path = "changes/pictures.rs"]
mod pictures;

const WIDE: Vec2 = vec2(1280.0, 800.0);
const SMALL: Vec2 = vec2(820.0, 560.0);
const PASSWORD: &str = "three dry anchors sing";

struct Desk {
    h: Harness<'static, Option<App>>,
    dir: TempDir,
    /// What the dialog of the system answers when she looks for a file.
    picks: Rc<RefCell<Vec<PathBuf>>>,
}

impl Desk {
    fn new(book: Book) -> Self {
        Self::with(book, WIDE, ThemeKind::Light)
    }
    fn with(book: Book, size: Vec2, theme: ThemeKind) -> Self {
        clock::fix("2027-03-14T09:30");
        let dir = tempfile::tempdir().unwrap();
        let (picks, file) = (Rc::new(RefCell::new(vec![])), dir.path().join("copy"));
        let (answers, mut session) = (picks.clone(), Some(Session::new(book, None, None)));
        let harness = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).with_pixels_per_point(1.5);
        let mut h = harness.wgpu().build_ui_state(
            move |ui, app: &mut Option<App>| {
                let app = app.get_or_insert_with(|| {
                    let prefs = Prefs { theme, ..Prefs::default() };
                    let mut app = App::new(ui.ctx(), prefs, session.take());
                    let (answers, file) = (answers.clone(), file.clone());
                    app.pick = Box::new(move |_| answers.borrow_mut().pop());
                    app.views.publish.system = System {
                        save: Box::new(move |_, _, _| Some(file.clone())),
                        open_picture: Box::new(|| None),
                        show_in_folder: Box::new(|_| {}),
                    };
                    app.views.publish.for_editor.key = Lock::new;
                    app
                });
                app.ui(ui);
            },
            None,
        );
        h.run_steps(4);
        Self { h, dir, picks }
    }
    fn copy(&self) -> PathBuf {
        self.dir.path().join("copy.loomedit")
    }
    fn session(&mut self) -> &mut Session {
        self.h.state_mut().as_mut().unwrap().session.as_mut().unwrap()
    }
    fn book(&mut self) -> &Book {
        &self.session().book
    }
    fn words(&mut self, scene: NodeId) -> String {
        self.book().node(scene).text.plain()
    }
    fn waiting(&mut self) -> usize {
        self.book().tracked_changes().len()
    }
    fn go(&mut self, view: View) {
        self.session().nav.view = view;
        self.h.run_steps(6);
    }

    fn sees(&self, label: &str) -> bool {
        self.h.query_all_by_label_contains(label).next().is_some()
    }
    fn until_sees(&mut self, label: &str) {
        let start = Instant::now();
        while !self.sees(label) {
            if start.elapsed() > Duration::from_secs(30) {
                let all: Vec<_> = self
                    .h
                    .query_all_by_label_contains("")
                    .filter_map(|n| n.accesskit_node().label())
                    .collect();
                panic!("“{label}” never came. On the screen: {all:?}");
            }
            std::thread::sleep(Duration::from_millis(2));
            self.h.run_steps(1);
        }
        self.h.run_steps(6);
    }
    fn click(&mut self, label: &str) {
        self.nth(label, usize::MAX);
    }
    /// One of several with the same name; the last one is that of the dialog on top.
    fn nth(&mut self, label: &str, n: usize) {
        let act = |d: &Self, act: fn(&Node)| {
            let all: Vec<_> = d.h.get_all_by_label(label).collect();
            act(&all[n.min(all.len() - 1)]);
        };
        act(self, |n| n.scroll_to_me());
        self.h.run_steps(12);
        act(self, |n| n.click());
        self.h.run_steps(12);
    }
    fn disabled(&self, label: &str) -> bool {
        self.h.get_all_by_label(label).last().unwrap().accesskit_node().is_disabled()
    }
    fn type_in(&mut self, field: &str, text: &str) {
        let is_field = |n: &AccessKitNode| matches!(n.role(), Role::TextInput | Role::PasswordInput);
        self.h.get(by().label(field).predicate(is_field)).focus();
        self.h.run_steps(2);
        self.h.key_press_modifiers(Modifiers::COMMAND, Key::A);
        self.h.run_steps(2);
        self.h.event(Event::Text(text.into()));
        self.h.run_steps(3);
    }
    /// A button of the bar, or an entry of its menu where there is little room.
    fn at_once(&mut self, label: &str) {
        if self.h.query_by_label(label).is_none() {
            self.click("All changes at once");
        }
        self.click(label);
    }
    fn undo(&mut self) {
        self.h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
        self.h.run_steps(6);
    }

    /// The card in Publish, with everything filled in.
    fn fill_in(&mut self) {
        self.go(View::Publish);
        self.click("For an editor");
        self.type_in("Name of your editor", "Ayşe Çınar");
        self.type_in("New password", PASSWORD);
        self.type_in("Repeat password", PASSWORD);
    }
    fn export(&mut self) {
        self.fill_in();
        self.click("Save the copy…");
        self.until_sees("Show in folder");
    }
    /// Chooses the copy in Publish and types its password.
    fn bring_in(&mut self, password: &str) {
        self.go(View::Publish);
        self.click("For an editor");
        self.picks.borrow_mut().push(self.copy());
        self.click("Bring in the changes…");
        self.until_sees("Type the password you gave your editor");
        self.type_in("Password", password);
        self.click("Bring in the changes");
    }
}

#[derive(Debug)]
struct Dropped(PathBuf);
impl DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

/// Two chapters with a scene each, and everything around them that is nobody's business.
fn book() -> (Book, NodeId, NodeId) {
    let mut b = Book::new("Kış Güneşi", "Işıl Çağlar", Language::Turkish);
    let (volume, one) = (b.first(), b.scenes()[0]);
    let chapter = b.children(volume)[0];
    b.node_mut(chapter).title = "Liman".into();
    let second = b.add_node(volume, 1, NodeKind::Chapter, "Fener").unwrap();
    let two = b.add_node(second, 0, NodeKind::Scene, "").unwrap();
    b.node_mut(one).text = "Liman ıssızdı.\nIşık yavaşça söndü.".into();
    b.node_mut(two).text = "Gece çöktü.\nDeniz sustu.".into();
    for id in [chapter, one, two] {
        let n = b.node_mut(id);
        (n.synopsis, n.notes) = ("GİZLİ özet".into(), "GİZLİ not".into());
    }
    b.node_mut(one).title = "GİZLİ çalışma adı".into();
    let person = b.add_sheet(SheetKind::Character, "GİZLİ kişi");
    b.node_mut(one).characters.insert(person);
    let comment = b.new_id();
    b.comments.insert(comment, Comment { text: "GİZLİ yorum".into(), ..Comment::default() });
    b.node_mut(one).text.format(Pos::new(0, 0)..Pos::new(0, 5), |f| f.comment = Some(comment));
    (b, one, two)
}

/// What the editor does: changes words of a scene, with marks.
fn edit(copy: &mut Book, scene: NodeId, old: &str, new: &str) {
    let text = copy.node(scene).text.clone();
    let places = text.paras().iter().enumerate();
    let (para, byte) = places.filter_map(|(i, p)| Some((i, p.text.find(old)?))).next().unwrap();
    let mut changed = text.clone();
    let from = Pos::new(para, byte);
    let cursor = changed.insert(from..Pos::new(para, byte + old.len()), new, Format::default());
    copy.node_mut(scene).text = text.track(&changed, cursor, false).0;
}
/// Opens the file of the copy, changes it and saves it.
fn work(path: &Path, change: impl FnOnce(&mut Book)) {
    let (mut file, mut copy) = BookFile::open(path, Some(PASSWORD)).unwrap();
    change(&mut copy);
    file.save(&copy).unwrap();
}
/// The copy is back, with three changes in two chapters.
fn returned() -> (Desk, NodeId, NodeId) {
    returned_to(WIDE, ThemeKind::Light)
}
fn returned_to(size: Vec2, theme: ThemeKind) -> (Desk, NodeId, NodeId) {
    let (b, one, two) = book();
    let mut d = Desk::with(b, size, theme);
    d.export();
    work(&d.copy(), |copy| {
        edit(copy, one, "ıssızdı", "bomboştu");
        edit(copy, one, "yavaşça ", "");
        edit(copy, two, "sustu", "birden sustu");
    });
    (d, one, two)
}
fn decided_in(size: Vec2) -> (Desk, NodeId, NodeId) {
    let (mut d, one, two) = returned_to(size, ThemeKind::Light);
    d.bring_in(PASSWORD);
    d.until_sees("The changes are in your book");
    (d, one, two)
}

// --- the copy --------------------------------------------------------------------------------

#[test]
fn the_copy_has_the_story_and_nothing_else() {
    let (b, one, two) = book();
    let mut d = Desk::new(b.clone());
    d.export();
    let path = d.copy();
    assert!(matches!(store::read(&path, None), Err(StoreError::NeedsPassword)));
    assert!(matches!(store::read(&path, Some("three dry anchors")), Err(StoreError::WrongPassword)));
    let bytes = std::fs::read(&path).unwrap();
    for words in ["Ayşe", "Liman", "Kış", PASSWORD] {
        assert!(!bytes.windows(words.len()).any(|w| w == words.as_bytes()), "{words} can be read");
    }
    let copy = store::read(&path, Some(PASSWORD)).unwrap();
    let editorial = copy.editorial.clone().unwrap();
    assert_eq!((editorial.editor.as_str(), editorial.any_system), ("Ayşe Çınar", false));
    assert_eq!(copy.node(one).text.plain(), b.node(one).text.plain());
    assert_eq!(copy.node(two).text.plain(), b.node(two).text.plain());
    let json = serde_json::to_string(&copy).unwrap();
    assert!(json.contains("Kış Güneşi") && json.contains("Işıl Çağlar"));
    assert!(!json.contains("GİZLİ") && !json.contains(PASSWORD));
    assert_eq!(d.session().revision, 0, "the book itself is as it was");
}

#[test]
fn linux_only_if_she_wants_it() {
    let mut d = Desk::new(book().0);
    d.fill_in();
    d.click("May also be opened on Linux");
    d.click("Save the copy…");
    d.until_sees("Show in folder");
    let copy = store::read(&d.copy(), Some(PASSWORD)).unwrap();
    assert!(copy.editorial.unwrap().any_system);
}

#[test]
fn the_button_waits_for_a_name_and_a_strong_password() {
    let mut d = Desk::new(book().0);
    d.go(View::Publish);
    d.click("For an editor");
    let off = |d: &Desk, why: &str| {
        assert!(d.disabled("Save the copy…") && d.sees(why), "{why}");
    };
    off(&d, "Write the name of your editor first.");
    d.type_in("Name of your editor", "Ayşe");
    off(&d, "Choose a password");
    for weak in ["kedi", "Deniz1987", "password123456!", "Istanbul-1923!"] {
        d.type_in("New password", weak);
        d.type_in("Repeat password", weak);
        off(&d, "This password is too weak");
    }
    d.type_in("New password", PASSWORD);
    off(&d, "Type the same password in both fields.");
    d.type_in("Repeat password", PASSWORD);
    assert!(!d.disabled("Save the copy…"));
    // Another card, another screen: the password is gone.
    d.go(View::Board);
    d.go(View::Publish);
    off(&d, "Choose a password");
}

#[test]
fn a_password_is_made_shown_and_copied() {
    let mut d = Desk::new(book().0);
    d.go(View::Publish);
    d.click("For an editor");
    d.type_in("Name of your editor", "Ayşe");
    d.click("Make a strong password");
    d.h.get_all_by_label("Copy the password").last().unwrap().click();
    let mut copied = None;
    for _ in 0..4 {
        d.h.step();
        copied =
            d.h.output()
                .platform_output
                .commands
                .iter()
                .find_map(|c| match c {
                    eframe::egui::OutputCommand::CopyText(s) => Some(s.clone()),
                    _ => None,
                })
                .or(copied);
    }
    let password = copied.expect("it is on the clipboard");
    let groups: Vec<_> = password.split('-').collect();
    assert!(groups.len() == 6 && groups.iter().all(|g| g.len() == 4), "{password}");
    // log2(20) for each letter.
    assert!(password.bytes().filter(u8::is_ascii_lowercase).count() as f64 * 20_f64.log2() > 100.0);
    assert!(*password != *store::new_password());
    d.click("Save the copy…");
    d.until_sees("Show in folder");
    assert!(store::read(&d.copy(), Some(&password)).is_ok());
}

// --- bringing it back ------------------------------------------------------------------------

#[test]
fn changes_come_back_and_are_decided_one_by_one() {
    let (mut d, one, two) = returned();
    let before = d.book().clone();
    d.bring_in(PASSWORD);
    d.until_sees("The changes are in your book");
    assert!(d.sees("3 changes in 2 scenes"));
    assert_eq!(d.waiting(), 3);
    assert_eq!(d.book().node(one).notes, before.node(one).notes);

    d.click("Look at the changes");
    d.until_sees("Change 1 of 3");
    assert!(d.sees("Ayşe Çınar") && d.sees("Liman") && d.sees("Fener"));
    assert!(d.sees("ıssızdı bomboştu"), "in the list");
    d.click("Accept");
    assert_eq!(d.waiting(), 2);
    assert!(d.words(one).starts_with("Liman bomboştu."));
    assert!(d.sees("Change 1 of 2"), "goes on to the next one");
    d.click("Reject");
    assert_eq!(d.words(one), "Liman bomboştu.\nIşık yavaşça söndü.");
    assert!(d.sees("Change 1 of 1"));
    assert_eq!(d.session().nav.node, Some(two), "the next one is in another chapter");

    // Each decision is one step.
    d.undo();
    assert_eq!(d.waiting(), 2);
    assert!(d.sees("Change 1 of 2"), "undo leads back to the change");
    d.undo();
    assert_eq!(d.waiting(), 3);
    d.undo();
    assert_eq!((d.waiting(), d.words(one)), (0, before.node(one).text.plain()));
    assert!(d.book().received.is_none() && !d.sees("Accept all"));
}

#[test]
fn all_at_once_and_back() {
    let (mut d, one, two) = decided_in(WIDE);
    d.click("Look at the changes");
    d.at_once("Accept all");
    assert_eq!(d.waiting(), 0);
    assert_eq!(d.words(one), "Liman bomboştu.\nIşık söndü.");
    assert_eq!(d.words(two), "Gece çöktü.\nDeniz birden sustu.");
    assert!(d.sees("Accepted 3 changes."));
    d.undo();
    assert_eq!(d.waiting(), 3);
    d.at_once("Reject all");
    assert!(d.sees("Reject all changes?"));
    d.click("Cancel");
    assert_eq!(d.waiting(), 3);
    d.at_once("Reject all");
    d.click("Reject all");
    assert_eq!((d.waiting(), d.words(one)), (0, "Liman ıssızdı.\nIşık yavaşça söndü.".into()));
    d.undo();
    assert_eq!(d.waiting(), 3);
}

#[test]
fn the_way_from_one_change_to_the_next() {
    let (mut d, one, two) = decided_in(WIDE);
    d.click("Close");
    d.go(View::Write);
    assert!(d.sees("3 changes") && d.disabled("Accept"), "no change is chosen yet");
    for (button, n, scene) in [
        ("Next change", 1, one),
        ("Next change", 2, one),
        ("Next change", 3, two),
        ("Next change", 1, one),
        ("Previous change", 3, two),
    ] {
        d.click(button);
        assert!(d.sees(&format!("Change {n} of 3")), "{button} {n}");
        assert_eq!(d.session().nav.node, Some(scene));
        let editor = &d.h.state().as_ref().unwrap().views.write.editor;
        assert_eq!(editor.selection().unwrap().0, TextRef::Scene(scene));
    }
    // In the list any of them can be decided.
    d.click("List of all changes");
    d.nth("Reject this change", 1);
    assert_eq!(d.waiting(), 2);
    assert!(d.words(one).contains("yavaşça"));
    d.click("Close the list");
    assert!(!d.sees("Accept this change") && d.sees("Notes"));
}

#[test]
fn a_change_is_decided_at_the_words() {
    let (mut d, one, _) = decided_in(WIDE);
    d.click("Look at the changes");
    d.click("Close the list");
    d.menu_on_a_change();
    d.click("Accept this change");
    assert_eq!(d.waiting(), 2);
    assert!(d.words(one).starts_with("Liman bomboştu."));
    d.undo();
    assert_eq!(d.waiting(), 3);
}

impl Desk {
    /// Right click on the second word of the first line, where the first change is.
    fn menu_on_a_change(&mut self) {
        let text = self.h.get_all(by().predicate(|n: &AccessKitNode| n.role() == Role::MultilineTextInput));
        let page = text.map(|n| n.rect()).max_by(|a, b| a.area().total_cmp(&b.area())).unwrap();
        let mut on = page.left_top();
        // Wherever the page begins: the line is found by trying.
        for y in (4..200).step_by(12) {
            on = eframe::egui::pos2(page.center().x, page.top() + y as f32);
            for dx in (-320..0).step_by(24) {
                let at = on + vec2(dx as f32, 0.0);
                self.h.hover_at(at);
                for pressed in [true, false] {
                    let button = PointerButton::Secondary;
                    self.h.event(Event::PointerButton {
                        pos: at,
                        button,
                        pressed,
                        modifiers: Modifiers::NONE,
                    });
                    self.h.run_steps(2);
                }
                if self.sees("Accept this change") {
                    return;
                }
                self.h.key_press(Key::Escape);
                self.h.run_steps(2);
            }
        }
        panic!("no change around {on:?}");
    }
}

#[test]
fn a_wrong_password_is_told_and_can_be_typed_again() {
    let (mut d, ..) = returned();
    d.bring_in("three wet anchors sing");
    d.until_sees("That was not the right password.");
    assert_eq!((d.waiting(), d.session().revision), (0, 0));
    d.type_in("Password", PASSWORD);
    d.h.key_press(Key::Enter);
    d.until_sees("The changes are in your book");
    assert_eq!(d.waiting(), 3);
}

/// Puts a book into the file, as a copy for an editor or not, and brings it in.
fn refused(d: &mut Desk, book: &mut Book, says: &str) {
    _ = std::fs::remove_file(d.copy());
    let lock = book.editorial.is_some().then(|| Lock::new(PASSWORD));
    BookFile::create(&d.copy(), book, lock, false).unwrap();
    let revision = d.session().revision;
    if book.editorial.is_some() {
        d.bring_in(PASSWORD);
    } else {
        d.picks.borrow_mut().push(d.copy());
        d.go(View::Publish);
        d.click("For an editor");
        d.click("Bring in the changes…");
    }
    d.until_sees(says);
    assert_eq!(d.session().revision, revision, "{says}: nothing has changed");
}

#[test]
fn files_that_do_not_fit_are_explained() {
    let (b, one, _) = book();
    let mut d = Desk::new(b.clone());
    let other = sample::book();
    let mut copy = other.for_editor(other.first(), "Ayşe", false);
    refused(&mut d, &mut copy, "This copy belongs to another book");
    d.click("Cancel");
    refused(&mut d, &mut b.clone(), "This is not a copy for an editor");
    d.click("Cancel");
    std::fs::write(d.copy(), "a letter").unwrap();
    d.picks.borrow_mut().push(d.copy());
    d.click("Bring in the changes…");
    d.until_sees("This is not a copy for an editor");
    d.click("Cancel");
    std::fs::write(d.copy(), "LOOMEDIT, and then the line was cut").unwrap();
    d.picks.borrow_mut().push(d.copy());
    d.click("Bring in the changes…");
    d.until_sees("Ask your editor to send it again.");
    d.click("Cancel");

    let mut same = b.for_editor(b.first(), "Ayşe", false);
    refused(&mut d, &mut same, "Nothing was changed in this copy");
    d.click("Close");

    // Two editors at once.
    for name in ["Ayşe", "Bora"] {
        let mut copy = b.for_editor(b.first(), name, false);
        edit(&mut copy, one, "Liman", "Koy");
        if name == "Ayşe" {
            d.session().book.bring_in(&copy, "").unwrap();
            d.session().revision += 1;
        } else {
            refused(&mut d, &mut copy, "Other changes are still waiting");
            assert!(d.sees("all changes by Ayşe"));
        }
    }
    d.click("Look at the changes");
    d.until_sees("Change 1 of 1");
}

#[test]
fn nothing_is_lost_when_she_went_on_writing() {
    let (mut d, one, two) = returned();
    d.session().book.node_mut(one).text = "Liman bambaşka.\nIşık yavaşça söndü.".into();
    d.session().book.trash_node(two);
    d.session().revision += 1;
    d.bring_in(PASSWORD);
    d.until_sees("The changes are in your book");
    assert!(d.sees("1 change in 1 scene") && d.sees("1 change became a comment"));
    assert!(d.sees("These words found no place") && d.sees("Deniz birden sustu."));
    assert!(d.book().comments.values().any(|c| c.text == "Liman bomboştu."));
    d.click("Look at the changes");
    d.undo();
    assert_eq!((d.waiting(), d.book().comments.len()), (0, 1));
}

#[test]
fn the_import_dialog_and_a_dropped_file_lead_to_the_same_place() {
    let (mut d, ..) = returned();
    d.go(View::Write);
    let drop = |d: &mut Desk| {
        let file = std::sync::Arc::new(Dropped(d.copy()));
        d.h.input_mut().dropped_files.push(file);
        d.h.run_steps(2);
        d.until_sees("Type the password you gave your editor");
    };
    drop(&mut d);
    d.click("Cancel");
    d.h.key_press_modifiers(Modifiers::COMMAND, Key::K);
    d.h.run_steps(6);
    d.h.event(Event::Text("Import".into()));
    d.h.run_steps(3);
    d.h.key_press(Key::Enter);
    d.until_sees("The changes of your editor");
    drop(&mut d);
    d.type_in("Password", PASSWORD);
    d.click("Bring in the changes");
    d.until_sees("3 changes in 2 scenes");
}

// --- while they wait -------------------------------------------------------------------------

#[test]
fn publish_says_that_changes_wait_and_leads_to_them() {
    let (mut d, one, _) = decided_in(WIDE);
    d.click("Close");
    let line = "3 changes of an editor wait for you. The file is made without them";
    assert!(d.sees(line), "on the card for an editor");
    d.click("Plain text");
    d.click(line);
    d.until_sees("Change 1 of 3");
    assert_eq!((d.session().nav.view, d.session().nav.node), (View::Write, Some(one)));
}

#[test]
fn everything_can_be_reached_in_the_smallest_window() {
    let (mut d, one, _) = decided_in(SMALL);
    d.click("Look at the changes");
    d.until_sees("Change 1 of 3");
    d.click("Accept");
    assert!(d.words(one).starts_with("Liman bomboştu."));
    d.at_once("Reject all");
    d.click("Reject all");
    assert_eq!(d.waiting(), 0);
}
