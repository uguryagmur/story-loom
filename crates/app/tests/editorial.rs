//! The copy of a book for an editor, used as she does: she types, deletes and sends it back, and
//! the words do not get out.

use eframe::egui::{
    Event, ImeEvent, Key, Modifiers, OutputCommand, PointerButton, ViewportCommand, accesskit::Role, pos2,
    vec2,
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use loom_core::{
    Book, Inner, Language, NodeId, NodeKind, Para, Part, Pos, Table, Text, TextRef, Tracked,
    store::{BookFile, Key as Lock, StoreError},
};
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};
use storyloom::{
    app::{
        App, Places,
        editorial::{System, may_run},
    },
    clock,
    cx::{Command, View},
    guard::Guard,
    prefs::Prefs,
    session::Session,
    theme::ThemeKind,
};
use tempfile::TempDir;

const TEXT: &str = "Gece ağır bir perde gibi indi.\nDeniz susuyordu, fener yanmıyordu.";

/// The book of an author with two chapters, made into a copy for Deniz.
fn copy() -> Book {
    let mut b = Book::new("Deniz Feneri", "Işıl Çağlar", Language::Turkish);
    let one = b.children(b.first())[0];
    b.node_mut(one).title = "Karanlık".into();
    let scene = b.scenes()[0];
    b.node_mut(scene).text = TEXT.into();
    let two = b.add_node(b.first(), 9, NodeKind::Chapter, "Sabah").unwrap();
    let scene = b.add_node(two, 0, NodeKind::Scene, "Gizli ad").unwrap();
    let mut words = Para::plain("Güneş doğdu.");
    words.push_note(Arc::new("Eski takvimde mart.".into()), Default::default());
    let mut table = Table::new(1, 2);
    table.rows[0][0] = "Saat".into();
    b.node_mut(scene).text = vec![words, Para::table(table, ""), Para::plain("Son.")].into();
    b.for_editor(b.first(), "Deniz Akın", true)
}

struct Desk {
    h: Harness<'static, Option<App>>,
    dir: TempDir,
    picks: Rc<RefCell<usize>>,
}

impl Desk {
    /// The program with nothing open.
    fn empty() -> Self {
        clock::fix("2027-03-04T09:30");
        let dir = tempfile::tempdir().unwrap();
        let places = Places { data: Some(dir.path().join("data")), books: dir.path().join("books") };
        fs::create_dir_all(&places.books).unwrap();
        let picks = Rc::new(RefCell::new(0));
        let asked = picks.clone();
        let h = Harness::builder().with_size(vec2(1180.0, 800.0)).with_step_dt(1.0 / 60.0).build_ui_state(
            move |ui, app: &mut Option<App>| {
                let app = app.get_or_insert_with(|| {
                    let mut app = App::start(ui.ctx(), Prefs::default(), places.clone(), Guard::Enforced);
                    let asked = asked.clone();
                    app.pick = Box::new(move |_| {
                        *asked.borrow_mut() += 1;
                        None
                    });
                    app
                });
                eframe::App::ui(app, ui, &mut eframe::Frame::_new_kittest());
            },
            None,
        );
        let mut d = Self { h, dir, picks };
        d.h.run_steps(4);
        d
    }
    /// A copy on the screen that has no file, with the cursor at the start of its text.
    fn with(book: Book) -> Self {
        let mut d = Self::empty();
        let scene = book.scenes()[0];
        d.app().session = Some(Session::new(book, None, None));
        d.h.run_steps(4);
        d.cursor(TextRef::Scene(scene), 0, 0);
        d
    }
    fn new() -> Self {
        Self::with(copy())
    }
    fn app(&mut self) -> &mut App {
        self.h.state_mut().as_mut().unwrap()
    }
    fn session(&mut self) -> &mut Session {
        self.app().session.as_mut().expect("a book is open")
    }
    fn book(&mut self) -> &Book {
        &self.session().book
    }
    fn scene(&mut self, n: usize) -> NodeId {
        self.book().scenes()[n]
    }
    fn cursor(&mut self, at: TextRef, para: usize, byte: usize) {
        self.select(at, Pos::new(para, byte)..Pos::new(para, byte));
    }
    fn select(&mut self, at: TextRef, range: std::ops::Range<Pos>) {
        self.app().views.write.editor.select(at, range);
        self.h.run_steps(3);
    }
    fn type_text(&mut self, s: &str) {
        for c in s.chars() {
            self.h.event(Event::Text(c.to_string()));
        }
        self.h.run_steps(2);
    }
    fn press(&mut self, modifiers: Modifiers, key: Key) {
        self.h.key_press_modifiers(modifiers, key);
        self.h.run_steps(2);
    }
    /// The first scene with its marks: "a[-b-][+c+]¶".
    fn marked(&mut self) -> String {
        let scene = self.scene(0);
        show(&self.book().node(scene).text)
    }
    fn click(&mut self, label: &str) {
        self.h.get_all_by_label(label).last().unwrap().click();
        self.h.run_steps(4);
    }
    fn sees(&self, label: &str) -> bool {
        self.h.query_all_by_label_contains(label).next().is_some()
    }
    fn commands(&self) -> Vec<ViewportCommand> {
        self.h.output().viewport_output.values().flat_map(|v| v.commands.clone()).collect()
    }
    fn until(&mut self, what: &str, done: impl Fn(&mut Self) -> bool) {
        let start = Instant::now();
        while !done(self) {
            assert!(start.elapsed() < Duration::from_secs(20), "waiting for: {what}");
            self.h.run_steps(1);
            std::thread::sleep(Duration::from_millis(1));
        }
        self.h.run_steps(4);
    }
    fn drop_file(&mut self, path: &Path) {
        self.h.input_mut().dropped_files.push(Arc::new(Dropped(path.into())));
        self.h.run_steps(2);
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

fn show(t: &Text) -> String {
    let sign = |change, s: &str| match change {
        None => s.to_string(),
        Some(Tracked::Added) => format!("[+{s}+]"),
        Some(Tracked::Removed) => format!("[-{s}-]"),
    };
    let para = |p: &Arc<Para>| {
        let words: String = p.segments().into_iter().map(|(r, f)| sign(f.change, &p.text[r])).collect();
        words + &p.change.map_or(String::new(), |c| sign(Some(c), "¶"))
    };
    t.paras().iter().map(para).collect::<Vec<_>>().join("|")
}
fn rest(from: usize) -> String {
    TEXT.replace('\n', "|")[from..].to_owned()
}

// --- writing ---------------------------------------------------------------------------------

#[test]
fn what_she_types_is_marked_and_one_undo_takes_it_back() {
    let mut d = Desk::new();
    let before = d.book().clone();
    d.type_text("Işık ");
    assert_eq!(d.marked(), format!("[+Işık +]{}", rest(0)));
    d.press(Modifiers::NONE, Key::Backspace);
    assert_eq!(d.marked(), format!("[+Işık+]{}", rest(0)), "what was only added goes at once");
    d.click("Undo");
    d.click("Undo");
    assert_eq!(*d.book(), before);
    d.click("Redo");
    assert!(d.marked().starts_with("[+Işık +]"));
}

#[test]
fn deleting_strikes_out_and_the_cursor_goes_on() {
    let mut d = Desk::new();
    let scene = TextRef::Scene(d.scene(0));
    let end = "Gece ağır".len();
    d.cursor(scene, 0, end);
    for _ in 0..2 {
        d.press(Modifiers::NONE, Key::Backspace);
    }
    assert!(d.marked().starts_with("Gece ağ[-ır-] bir"), "{}", d.marked());
    d.cursor(scene, 0, 0);
    for _ in 0..2 {
        d.press(Modifiers::NONE, Key::Delete);
    }
    assert!(d.marked().starts_with("[-Ge-]ce ağ[-ır-]"), "{}", d.marked());
    // Words, and everything that is selected.
    d.press(Modifiers::COMMAND, Key::Delete);
    assert!(d.marked().starts_with("[-Gece"), "{}", d.marked());
    d.select(scene, Pos::new(0, 0)..Pos::new(1, 5));
    d.press(Modifiers::NONE, Key::Backspace);
    assert!(
        d.marked().starts_with("[-Gece ağır bir perde gibi indi.-][-¶-]|[-Deniz-] sus"),
        "{}",
        d.marked()
    );
    d.type_text("X");
    let scene = d.scene(0);
    assert_eq!(d.book().node(scene).text.settled(true).plain(), "X susuyordu, fener yanmıyordu.");
    assert_eq!(d.book().node(scene).text.settled(false).plain(), TEXT, "nothing is lost");
}

#[test]
fn paragraphs_paste_and_input_methods_are_marked() {
    let mut d = Desk::new();
    let scene = TextRef::Scene(d.scene(0));
    d.cursor(scene, 0, 4);
    d.press(Modifiers::NONE, Key::Enter);
    assert!(d.marked().starts_with("Gece[+¶+]| ağır"), "{}", d.marked());
    d.press(Modifiers::NONE, Key::Backspace);
    assert!(d.marked().starts_with("Gece ağır"), "{}", d.marked());
    d.h.event(Event::Paste("bir\r\niki".into()));
    d.h.run_steps(2);
    assert!(d.marked().starts_with("Gece[+bir+][+¶+]|[+iki+] ağır"), "{}", d.marked());
    d.click("Undo");
    d.h.event(Event::Ime(ImeEvent::Preedit { text: "ka".into(), active_range_chars: None }));
    d.h.run_steps(2);
    assert!(!d.marked().contains("ka"));
    d.h.event(Event::Ime(ImeEvent::Commit("kar".into())));
    d.h.run_steps(2);
    assert!(d.marked().starts_with("Gece[+kar+] ağır"), "{}", d.marked());
    // Deleting the first letter of a paragraph joins it with the one before.
    d.cursor(scene, 1, 0);
    d.press(Modifiers::NONE, Key::Backspace);
    assert!(d.marked().contains("indi.[-¶-]|Deniz"), "{}", d.marked());
}

#[test]
fn quotes_look_at_the_words_that_stay() {
    let mut d = Desk::new();
    let scene = TextRef::Scene(d.scene(0));
    d.select(scene, Pos::new(0, 0)..Pos::new(0, 4));
    d.press(Modifiers::NONE, Key::Delete);
    d.type_text("\"");
    assert!(d.marked().starts_with("[-Gece-][+“+]"), "{}", d.marked());
}

#[test]
fn footnotes_and_cells_are_marked_and_their_form_stays() {
    let mut d = Desk::new();
    let scene = d.scene(1);
    d.session().nav.node = Some(scene);
    d.h.run_steps(2);
    let note = TextRef::Inner(scene, Inner { para: 0, part: Part::Note(0) });
    d.cursor(note, 0, 0);
    d.type_text("Ah ");
    assert_eq!(show(d.book().text(note).unwrap()), "[+Ah +]Eski takvimde mart.");
    let cell = |c| TextRef::Inner(scene, Inner { para: 1, part: Part::Cell(0, c) });
    d.cursor(cell(0), 0, 4);
    d.press(Modifiers::NONE, Key::Backspace);
    assert_eq!(show(d.book().text(cell(0)).unwrap()), "Saa[-t-]");
    d.cursor(cell(1), 0, 0);
    d.press(Modifiers::NONE, Key::Tab);
    let table = d.book().node(scene).text.para(1).table.clone().unwrap();
    assert_eq!((table.rows.len(), table.columns()), (1, 2), "no row is added");
}

#[test]
fn she_goes_through_the_changes_and_takes_one_back() {
    let mut d = Desk::new();
    d.type_text("A");
    let second = d.scene(1);
    d.click("Sabah");
    assert_eq!(d.session().nav.node, Some(second));
    d.type_text("B");
    assert!(d.sees("2 changes"));
    d.click("Next change");
    let first = d.scene(0);
    assert_eq!(d.session().nav.node, Some(first), "round at the end");
    d.click("Next change");
    assert_eq!(d.session().nav.node, Some(second));
    d.click("Undo this change");
    assert!(!d.book().node(second).text.has_changes());
    assert!(d.sees("1 change"));
    d.click("Undo");
    assert!(d.book().node(second).text.has_changes());
}

// --- no way out ------------------------------------------------------------------------------

#[test]
fn nothing_goes_to_the_clipboard() {
    let mut d = Desk::new();
    let before = d.book().clone();
    let scene = TextRef::Scene(d.scene(0));
    d.select(scene, Pos::new(0, 0)..Pos::new(1, 5));
    for event in [Event::Copy, Event::Cut] {
        d.h.event(event);
        for _ in 0..3 {
            d.h.run_steps(1);
            let out = &d.h.output().platform_output.commands;
            assert!(
                !out.iter().any(|c| matches!(c, OutputCommand::CopyText(_) | OutputCommand::CopyImage(_)))
            );
        }
    }
    assert_eq!(*d.book(), before);
    // The menu of the right button has neither.
    let at = d.h.get_by_role(Role::MultilineTextInput).rect().center_top() + vec2(0.0, 90.0);
    for pressed in [true, false] {
        d.h.event(Event::PointerMoved(at));
        d.h.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        d.h.run_steps(2);
    }
    assert!(d.sees("Paste") && !d.sees("Copy") && !d.sees("Cut") && !d.sees("Bold"));
}

#[test]
fn words_cannot_be_dragged() {
    let mut d = Desk::new();
    let before = d.book().clone();
    let scene = TextRef::Scene(d.scene(0));
    d.select(scene, Pos::new(0, 0)..Pos::new(1, 20));
    let page = d.h.get_by_role(Role::MultilineTextInput).rect();
    let from = pos2(page.center().x - 200.0, page.top() + 110.0);
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    d.h.event(Event::PointerMoved(from));
    d.h.event(button(from, true));
    d.h.run_steps(2);
    let to = from + vec2(300.0, 200.0);
    d.h.event(Event::PointerMoved(to));
    d.h.run_steps(2);
    d.h.event(button(to, false));
    d.h.run_steps(2);
    assert_eq!(*d.book(), before);
}

/// Every command there is. A new one must be put into one of the two lists of the test below.
fn name(c: &Command) -> &'static str {
    match c {
        Command::Write(_) => "write",
        Command::OpenSheet(_) => "sheet",
        Command::Import => "import",
        Command::BringIn(_) => "bring in",
        Command::Changes => "changes",
        Command::Names => "names",
        Command::Find => "find",
        Command::Palette => "palette",
        Command::Settings => "settings",
        Command::Password => "password",
        Command::Snapshots(_) => "snapshots",
        Command::Versions => "versions",
        Command::Shortcuts => "shortcuts",
        Command::NewBook => "new",
        Command::OpenBook => "open",
        Command::CloseBook => "close",
        Command::Undo => "undo",
        Command::Redo => "redo",
        Command::SaveNow => "save",
        Command::Say(_) => "say",
    }
}

#[test]
fn commands_that_nobody_allowed_do_nothing() {
    let (_, sheet) = {
        let mut b = Book::new("", "", Language::Turkish);
        (0, b.add_sheet(loom_core::SheetKind::Character, "x"))
    };
    let closed = [
        Command::Write(copy().first()),
        Command::OpenSheet(sheet),
        Command::Import,
        Command::BringIn(None),
        Command::Changes,
        Command::Names,
        Command::Find,
        Command::Palette,
        Command::Settings,
        Command::Password,
        Command::Snapshots(None),
        Command::Versions,
        Command::Shortcuts,
        Command::NewBook,
        Command::OpenBook,
    ];
    let open = [Command::CloseBook, Command::Undo, Command::Redo, Command::SaveNow, Command::Say("x".into())];
    assert!(open.iter().all(may_run));
    assert_eq!(closed.iter().chain(&open).map(name).collect::<std::collections::BTreeSet<_>>().len(), 20);
    for command in closed {
        assert!(!may_run(&command), "{}", name(&command));
    }
}

#[test]
fn shortcuts_that_nobody_allowed_do_nothing() {
    let mut d = Desk::new();
    let scene = TextRef::Scene(d.scene(0));
    let (cmd, shift, alt) = (Modifiers::COMMAND, Modifiers::SHIFT, Modifiers::ALT);
    let before = (d.book().clone(), d.labels());
    for modifiers in [cmd, cmd | shift, cmd | alt, alt, Modifiers::NONE, shift] {
        for key in Key::ALL {
            use Key::*;
            let writes = matches!(key, Enter | Space | Tab | Backspace | Delete | Escape);
            // These make everything larger or smaller.
            let size = modifiers.command && matches!(key, Plus | Minus | Equals | Num0);
            if writes || size {
                continue;
            }
            d.select(scene, Pos::new(0, 0)..Pos::new(0, 4));
            d.press(modifiers, *key);
            assert!(d.app().session.is_some(), "{modifiers:?} {key:?}");
            assert_eq!(*d.book(), before.0, "{modifiers:?} {key:?}");
            assert_eq!(d.session().nav.view, View::Write);
            let labels = d.labels();
            assert_eq!(labels, before.1, "{modifiers:?} {key:?}");
        }
    }
    d.h.event(Event::Text("?".into()));
    d.h.run_steps(3);
    assert!(!d.sees("Shortcuts"));
    assert_eq!(*d.picks.borrow(), 0);
}
impl Desk {
    fn labels(&self) -> Vec<String> {
        self.h.query_all_by_label_contains("").filter_map(|n| n.accesskit_node().label()).collect()
    }
}

#[test]
fn other_programs_are_not_told_the_text() {
    let mut d = Desk::new();
    let second = d.scene(1);
    let secret = ["Gece", "perde", "fener", "Güneş", "takvim", "Saat", "Gizli"];
    let check = |d: &Desk| {
        for node in d.h.root().children_recursive() {
            let node = node.accesskit_node();
            let told = [node.label(), node.value(), node.description(), node.placeholder().map(Into::into)];
            for words in told.into_iter().flatten() {
                assert!(!secret.iter().any(|s| words.contains(s)), "{words}");
            }
        }
        for command in d.commands() {
            assert!(!matches!(command, ViewportCommand::Title(_)));
        }
    };
    check(&d);
    d.click("Sabah");
    d.cursor(TextRef::Inner(second, Inner { para: 0, part: Part::Note(0) }), 0, 0);
    check(&d);
    // Pointing at the sign of the footnote does not show its words either.
    d.cursor(TextRef::Scene(second), 0, 0);
    d.h.get_by_label("Footnote 1").hover();
    d.h.run_steps(60);
    check(&d);
}

#[test]
fn a_manuscript_on_the_window_is_not_taken() {
    let mut d = Desk::new();
    let before = (d.book().clone(), d.labels());
    let path = d.dir.path().join("x.txt");
    fs::write(&path, "x").unwrap();
    d.drop_file(&path);
    assert_eq!((d.book().clone(), d.labels()), before);
}

#[test]
fn the_window_is_left_out_of_pictures_while_the_copy_is_open() {
    let mut d = Desk::empty();
    d.app().session = Some(Session::new(copy(), None, None));
    d.h.run_steps(1);
    let asked = |d: &Desk, on| d.commands().contains(&ViewportCommand::ContentProtected(on));
    assert!(asked(&d, true));
    d.h.run_steps(3);
    assert!(!asked(&d, true), "once is enough");
    d.app().session = None;
    d.h.run_steps(1);
    assert!(asked(&d, false));
}

#[test]
fn the_text_is_covered_while_she_is_elsewhere() {
    let mut d = Desk::new();
    let covered = |d: &Desk| {
        let id = eframe::egui::Id::unique("editorial-plate");
        d.h.ctx.memory(|m| m.areas().is_visible(&eframe::egui::LayerId::new(eframe::egui::Order::Middle, id)))
    };
    assert!(!covered(&d));
    d.h.input_mut().focused = false;
    d.h.run_steps(3);
    assert!(covered(&d));
    d.h.input_mut().focused = true;
    d.h.run_steps(3);
    assert!(!covered(&d));
    d.type_text("A");
    assert!(d.marked().starts_with("[+A+]"), "she goes on where she was");
}

// --- files -----------------------------------------------------------------------------------

/// Writes the copy into a file. Opens with "ığdır".
fn write(path: &Path, mut book: Book) {
    BookFile::create(path, &mut book, Some(Lock::new("ığdır")), false).unwrap();
}
fn has(bytes: &[u8], what: &str) -> bool {
    bytes.windows(what.len()).any(|w| w == what.as_bytes())
}
fn all_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        if e.path().is_dir() { all_files(&e.path(), out) } else { out.push(e.path()) }
    }
}

#[test]
fn a_copy_opens_with_its_password_is_saved_and_goes_back() {
    let mut d = Desk::empty();
    let path = d.dir.path().join("books/Deniz.loomedit");
    let book = copy();
    let uid = book.uid.clone();
    write(&path, book);
    d.drop_file(&path);
    d.until("the question for the password", |d| d.sees("This book is protected."));
    let password = |d: &mut Desk, s: &str| {
        d.h.get_by_role(Role::PasswordInput).focus();
        d.h.run_steps(2);
        d.h.event(Event::Text(s.into()));
        d.h.run_steps(2);
        d.click("Open");
    };
    password(&mut d, "igdir");
    d.until("no", |d| d.sees("That was not the right password."));
    assert!(d.app().session.is_none());
    password(&mut d, "ığdır");
    d.until("the copy is open", |d| d.app().session.is_some());
    assert!(d.sees("Editing copy for Deniz Akın") && !d.sees("Publish") && !d.sees("Settings"));

    let scene = TextRef::Scene(d.scene(0));
    d.cursor(scene, 0, 0);
    d.type_text("Ve ");
    d.click("Finish and send back");
    d.until("it is saved", |d| !d.session().unsaved());
    assert!(d.sees("Send this file to Işıl Çağlar:") && d.sees("1 change is marked in it."));
    assert!(d.sees("Deniz.loomedit") && d.sees("Show in folder"));
    d.click("Keep working");
    assert!(!d.sees("Show in folder"));
    d.click("All books");
    d.until("the copy is closed", |d| d.app().session.is_none());

    let back = BookFile::open(&path, Some("ığdır")).unwrap().1;
    assert!(show(&back.node(back.scenes()[0]).text).starts_with("[+Ve +]Gece"));
    assert!(matches!(BookFile::open(&path, None), Err(StoreError::NeedsPassword)));
    // No file that StoryLoom has written tells anything.
    d.app().exit();
    let mut files = vec![];
    all_files(d.dir.path(), &mut files);
    let backups: Vec<_> =
        files.iter().filter(|p| p.starts_with(d.dir.path().join("data/backups").join(&uid))).collect();
    assert!(!backups.is_empty());
    for file in &backups {
        assert!(fs::read(file).unwrap().starts_with(b"LOOMEDIT"), "{}", file.display());
    }
    assert!(fs::read(&path).unwrap().starts_with(b"LOOMEDIT"));
    assert!(files.iter().any(|p| p.ends_with("settings.json")));
    for file in &files {
        let bytes = fs::read(file).unwrap();
        for secret in ["perde", "book.json", "Karanl", "Feneri", "Çağlar"] {
            assert!(!has(&bytes, secret), "{secret} in {}", file.display());
        }
    }
}

#[test]
fn changes_that_could_not_be_saved_are_offered_until_she_opens_them() {
    let mut d = Desk::empty();
    let path = d.dir.path().join("books/Deniz.loomedit");
    let book = copy();
    write(&path, book.clone());
    let kept = loom_core::store::Backups { dir: d.dir.path().join("data/backups") };
    kept.keep_unsaved(&book, Some(Lock::new("ığdır")), clock::now().parse().unwrap()).unwrap();
    let open = |d: &mut Desk| {
        d.drop_file(&path);
        d.until("the question for the password", |d| d.sees("This book is protected."));
        d.h.get_by_role(Role::PasswordInput).focus();
        d.h.run_steps(2);
        d.h.event(Event::Text("ığdır".into()));
        d.h.run_steps(2);
        d.click("Open");
        d.until("the copy is open", |d| d.app().session.is_some());
    };
    let offered = "Some changes could not be saved in this file";
    for _ in 0..2 {
        open(&mut d);
        assert!(d.sees(offered) && d.sees("StoryLoom asks again the next time."));
        d.click("Not now");
        let scene = TextRef::Scene(d.scene(0));
        d.cursor(scene, 0, 0);
        d.type_text("Ve ");
        d.until("it is saved", |d| !d.session().unsaved());
        d.click("All books");
        d.until("the copy is closed", |d| d.app().session.is_none());
    }
    open(&mut d);
    d.click("Open the kept changes");
    d.h.run_steps(3);
    assert!(!d.sees(offered));
}

#[test]
fn a_strict_copy_opens_only_where_pictures_can_be_prevented() {
    let mut d = Desk::empty();
    let path = d.dir.path().join("books/Deniz.loomedit");
    let mut book = copy();
    let strict = book.editorial.as_mut().unwrap();
    strict.any_system = false;
    let opens = System::here().opens(strict);
    write(&path, book);
    d.app().open(&eframe::egui::Context::default(), path);
    d.until("the question for the password", |d| d.sees("This book is protected."));
    d.h.event(Event::Text("ığdır".into()));
    d.h.run_steps(2);
    d.click("Open");
    d.until("an answer", |d| d.app().session.is_some() || d.sees("does not open on this system"));
    assert_eq!(d.app().session.is_some(), opens);
}

#[test]
fn a_copy_is_never_written_without_a_password() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x.loomedit");
    assert!(BookFile::create(&path, &mut copy(), None, false).is_err());
    assert!(!path.exists());
}

#[test]
fn a_copy_without_text_says_so() {
    let b = Book::new("", "", Language::Turkish);
    let mut empty = b.for_editor(b.first(), "", true);
    let scene = empty.scenes()[0];
    empty.trash_node(scene);
    let mut d = Desk::empty();
    d.app().session = Some(Session::new(empty, None, None));
    d.h.run_steps(4);
    assert!(d.sees("There is nothing to read here") && d.sees("0 changes"));
}

// --- pictures --------------------------------------------------------------------------------

/// `cargo test -p storyloom --test editorial -- --ignored` writes target/shots/editorial-*.png.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    clock::fix("2027-03-14T19:30");
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    fs::create_dir_all(&folder).unwrap();
    for (name, theme, size, focused, finish) in [
        ("light", ThemeKind::Light, vec2(1280.0, 820.0), true, false),
        ("dark", ThemeKind::Dark, vec2(1280.0, 820.0), true, false),
        ("parchment", ThemeKind::Parchment, vec2(1280.0, 820.0), true, false),
        ("small", ThemeKind::Light, vec2(820.0, 560.0), true, false),
        ("away", ThemeKind::Light, vec2(820.0, 560.0), false, false),
        ("finished", ThemeKind::Parchment, vec2(820.0, 560.0), true, true),
    ] {
        let book = edited();
        let prefs = Prefs { theme, ..Prefs::default() };
        let mut session =
            Some(Session::new(book, Some("/home/deniz/Belgeler/Tuz Yolu (Deniz).loomedit".into()), None));
        let mut h = Harness::builder().with_size(size).with_pixels_per_point(1.5).wgpu().build_ui_state(
            move |ui, app: &mut Option<App>| {
                app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), session.take())).ui(ui);
            },
            None,
        );
        h.input_mut().focused = focused;
        h.run_steps(6);
        if finish {
            h.get_by_label("Finish and send back").click();
            h.run_steps(6);
        }
        h.render().unwrap().save(folder.join(format!("editorial-{name}.png"))).unwrap();
    }
}
/// The sample book with every kind of change on its first pages.
fn edited() -> Book {
    let sample = storyloom::sample::book();
    let mut b = sample.for_editor(sample.first(), "Deniz Akın", true);
    let scene = b.scenes()[0];
    let old = b.node(scene).text.clone();
    let mut text = old.clone();
    let step = |text: &mut Text, change: &dyn Fn(&mut Text) -> Pos| {
        let mut new = text.clone();
        let cursor = change(&mut new);
        *text = text.track(&new, cursor, false).0;
    };
    step(&mut text, &|t| {
        let word = t.word_at(Pos::new(0, 12));
        t.insert(word, "sessiz", Default::default())
    });
    step(&mut text, &|t| {
        let at = Pos::new(1, t.para(1).text.find(' ').unwrap_or(0));
        t.insert(at..at, ", yine de", Default::default())
    });
    step(&mut text, &|t| {
        let end = Pos::new(1, t.para(1).text.len());
        t.insert(end..end, "\nYeni bir paragraf.", Default::default())
    });
    let mut paras = text.paras().to_vec();
    let mut block = Para::of(loom_core::ParaKind::SceneBreak, "");
    block.change = Some(Tracked::Removed);
    paras.insert(3.min(paras.len()), Arc::new(block));
    b.node_mut(scene).text = paras.into();
    b
}
