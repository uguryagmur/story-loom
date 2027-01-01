//! Characters and places from the text: the dialog, and filling in while she writes.

use eframe::egui::{Event, Role, Vec2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::*;
use std::time::{Duration, Instant};
use storyloom::{app::App, cx::View, prefs::Prefs, session::Session, theme::ThemeKind};

type Ui = Harness<'static, Option<App>>;

const TEXT: &str = "Ayvalık’ta yağmur vardı. Ayvalık’ta kimse yoktu. Yazın Ayvalık’a dönerlerdi.
Elif kapıyı açtı. “Gel,” dedi Elif. Otuz dört yaşındaki Elif gülümsedi.
Elif’in kardeşi Kerem bekledi. “Olur,” dedi Kerem. Kerem oturdu.";

fn book(text: &str) -> Book {
    let mut b = Book::new("Kış", "", Language::Turkish);
    let scene = b.scenes()[0];
    b.node_mut(scene).text = text.into();
    b
}
fn open_as(book: Book, view: View, theme: ThemeKind, pictures: bool) -> Ui {
    open_at(book, view, theme, pictures, vec2(1280.0, 800.0))
}
fn open_at(book: Book, view: View, theme: ThemeKind, pictures: bool, size: Vec2) -> Ui {
    let mut session = Session::new(book, None, None);
    session.nav.view = view;
    let mut session = Some(session);
    let builder = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0);
    let builder = if pictures { builder.with_pixels_per_point(1.5).wgpu() } else { builder };
    let mut h = builder.build_ui_state(
        move |ui, app: &mut Option<App>| {
            let prefs = || Prefs { theme, ..Prefs::default() };
            app.get_or_insert_with(|| App::new(ui.ctx(), prefs(), session.take())).ui(ui);
        },
        None,
    );
    h.run_steps(4);
    h
}
fn open(book: Book, view: View) -> Ui {
    open_as(book, view, ThemeKind::Light, false)
}
fn session(h: &Ui) -> &Session {
    h.state().as_ref().unwrap().session.as_ref().unwrap()
}
fn sheet<'a>(h: &'a Ui, name: &str) -> (SheetId, &'a Sheet) {
    let found = session(h).book.sheets.iter().find(|(_, s)| s.name == name);
    found.map(|(id, s)| (*id, &**s)).unwrap_or_else(|| panic!("no {name}"))
}
fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(8);
}
fn dialog(h: &mut Ui, wait_for: &str) {
    click(h, "Find them in the text");
    let start = Instant::now();
    while h.query_all_by_label_contains(wait_for).next().is_none() {
        assert!(start.elapsed() < Duration::from_secs(20), "“{wait_for}” never came");
        std::thread::sleep(Duration::from_millis(5));
        h.run_steps(1);
    }
    h.run_steps(4);
}
fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(60);
}

#[test]
fn what_she_keeps_is_added_as_one_step() {
    let mut h = open(book(TEXT), View::World);
    dialog(&mut h, "Add to the book");
    h.get_by_role_and_label(Role::CheckBox, "Kerem").click();
    h.run_steps(4);
    click(&mut h, "Add to the book");
    let (elif, place) = (sheet(&h, "Elif"), sheet(&h, "Ayvalık").0);
    assert_eq!(elif.1.fields[0], Field { name: "Yaş".into(), value: "34".into() });
    let b = &session(&h).book;
    assert!(b.sheets.values().all(|s| s.name != "Kerem"), "she took him out");
    let n = b.node(b.scenes()[0]);
    assert_eq!((n.characters.iter().copied().collect::<Vec<_>>(), n.place), (vec![elif.0], Some(place)));
    b.check();
    click(&mut h, "Close");
    click(&mut h, "Undo");
    h.run_steps(3);
    assert!(session(&h).book.sheets.is_empty(), "one undo takes all of it back");
}

#[test]
fn an_empty_book_says_so() {
    let mut h = open(book(""), View::World);
    dialog(&mut h, "nothing in the text");
    click(&mut h, "Close");
    assert_eq!(session(&h).revision, 0);
}

/// The scene with the cursor at its end.
fn writing() -> Ui {
    let mut b = book("");
    b.add_sheet(SheetKind::Character, "Elif");
    let mut h = open(b, View::Write);
    let id = session(&h).book.scenes()[0];
    let editor = &mut h.state_mut().as_mut().unwrap().views.write.editor;
    editor.restore(Some((TextRef::Scene(id), Pos::default())));
    h.run_steps(4);
    let text = h
        .get_all_by_role(Role::MultilineTextInput)
        .map(|n| n.rect())
        .max_by(|a, b| a.area().total_cmp(&b.area()));
    h.get_all_by_role(Role::MultilineTextInput).find(|n| Some(n.rect()) == text).unwrap().click();
    h.run_steps(4);
    h
}

#[test]
fn a_scene_is_filled_while_she_writes() {
    let mut h = writing();
    write(&mut h, "Kapıda Elif vardı. ");
    assert!(session(&h).book.node(session(&h).book.scenes()[0]).characters.is_empty(), "only named");
    write(&mut h, "Elif içeri girdi. “Merhaba,” dedi Elif.");
    let elif = sheet(&h, "Elif").0;
    let scene = session(&h).book.scenes()[0];
    assert!(session(&h).book.node(scene).characters.contains(&elif));
    click(&mut h, "Undo");
    h.run_steps(60);
    let n = session(&h).book.node(scene);
    assert!(n.characters.is_empty() && n.text.is_empty(), "the words and what they filled in go together");
}

#[test]
fn whom_she_takes_out_stays_out() {
    let mut h = writing();
    write(&mut h, "Kapıda Elif vardı. “Gel,” dedi Elif.");
    let scene = session(&h).book.scenes()[0];
    let inside = |h: &Ui| !session(h).book.node(scene).characters.is_empty();
    assert!(inside(&h));
    let s = h.state_mut().as_mut().unwrap().session.as_mut().unwrap();
    s.history.record(&s.book, "characters", None);
    s.book.node_mut(scene).characters.clear();
    s.revision += 1;
    h.run_steps(60);
    write(&mut h, " “Otur,” dedi Elif.");
    assert!(session(&h).book.node(scene).text.plain().contains("Otur") && !inside(&h));
    click(&mut h, "Undo");
    h.run_steps(60);
    assert!(!inside(&h), "the undo takes back the words, not what she did before");
}

#[test]
fn nothing_is_filled_when_she_does_not_want_it() {
    let mut h = writing();
    h.state_mut().as_mut().unwrap().prefs.editor.fill_in = false;
    write(&mut h, "“Gel,” dedi Elif. Kapıda Elif vardı.");
    let b = &session(&h).book;
    assert!(b.node(b.scenes()[0]).characters.is_empty());
}

/// With a name that fits nowhere.
const LONG: &str =
    "Abdurrahman Şerafettinoğulları-Karamanlızadeler Küçükçekmeceligiller oturdu. Abdurrahman kalktı.
“Gel,” dedi Abdurrahman. Abdurrahman’ın kardeşi Elif otuz dört yaşındaydı. Abdurrahman’ı herkes tanırdı.";

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let save = |h: &mut Ui, name: &str| {
        let to = format!("{}/../../target/shots/names-{name}.png", env!("CARGO_MANIFEST_DIR"));
        h.render().unwrap().save(to).unwrap();
    };
    for (theme, name) in
        [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
    {
        let mut h = open_as(book(TEXT), View::World, theme, true);
        dialog(&mut h, "Add to the book");
        save(&mut h, name);
    }
    let text = format!("{TEXT}\n{LONG}");
    let mut h = open_at(book(&text), View::World, ThemeKind::Light, true, vec2(820.0, 560.0));
    dialog(&mut h, "Add to the book");
    save(&mut h, "small");
    click(&mut h, "Add to the book");
    save(&mut h, "done");
}
