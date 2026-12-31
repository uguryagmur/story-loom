//! What is typed reaches the disk even if more than one thing breaks.

use eframe::egui::{Context, Event, ImeEvent, vec2};
use egui_kittest::{
    Harness,
    kittest::{AccessKitNode, Queryable, by},
};
use loom_core::{Book, Language, store::BookFile};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
};
use storyloom::{app::App, prefs::Prefs, session::Session};
use tempfile::TempDir;

fn text_of(path: &Path) -> String {
    let book = BookFile::open(path, None).unwrap().1;
    book.node(book.scenes()[0]).text.plain()
}

/// An open book in which something was typed that is not saved yet, and a letter that is not
/// finished. `settle` breaks when it wants to put it there, because the changes cannot be counted
/// any further.
fn with_a_broken_view() -> (Harness<'static, App>, TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Kış.loom");
    let mut book = Book::new("Kış", "", Language::Turkish);
    let scene = book.scenes()[0];
    book.node_mut(scene).text = "Kar yağdı.".into();
    let file = BookFile::create(&path, &mut book, None, false).unwrap();
    let session = Session::open(book, file, None, || ());
    let app = App::new(&Context::default(), Prefs::default(), Some(session));
    let mut h = Harness::builder().with_size(vec2(1280.0, 800.0)).build_ui_state(
        |ui, app: &mut App| eframe::App::ui(app, ui, &mut eframe::Frame::_new_kittest()),
        app,
    );
    h.run_steps(4);
    let is_page = |n: &AccessKitNode| n.value().as_deref() == Some("Kar yağdı.");
    h.get(by().predicate(is_page)).focus();
    h.run_steps(3);
    h.event(Event::Ime(ImeEvent::Preedit { text: "ğı".into(), active_range_chars: Some(2..2) }));
    h.run_steps(2);
    let s = h.state_mut().session.as_mut().unwrap();
    s.book.node_mut(scene).text = "Ela kapıyı açtı.".into();
    s.revision = u64::MAX;
    (h, dir, path)
}

#[test]
fn a_view_that_breaks_twice_does_not_keep_the_text_from_the_disk() {
    let (mut h, _dir, path) = with_a_broken_view();
    let app = h.state_mut();
    let crash = catch_unwind(AssertUnwindSafe(|| app.or_save(|_| panic!("a view is broken"))));
    assert!(crash.is_err(), "the program does not go on as if nothing had happened");
    assert_eq!(text_of(&path), "Ela kapıyı açtı.");
}

#[test]
fn a_view_that_breaks_when_the_program_closes_does_not_keep_the_text_from_the_disk() {
    let (mut h, _dir, path) = with_a_broken_view();
    h.state_mut().exit();
    assert_eq!(text_of(&path), "Ela kapıyı açtı.");
}
