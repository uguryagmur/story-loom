//! The whole window in Arabic, from right to left.

mod pictures;
mod window;
mod words;

use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Role, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, Language, NodeId};
use storyloom::{app::App, clock, cx::View, i18n, prefs::Prefs, session::Session};

type Ui = Harness<'static, Option<App>>;

const WIDTH: f32 = 1280.0;

/// The window with a book in it. The texts of the menus are found with `tr`, so that the tests do
/// not depend on their translation.
fn open(menus: Language, book: Book, view: View) -> Ui {
    clock::fix("2027-03-14T19:30");
    i18n::set(menus);
    let mut session = Session::new(book, None, None);
    session.nav.view = view;
    let mut session = Some(session);
    let mut h = Harness::builder().with_size(vec2(WIDTH, 800.0)).with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, app: &mut Option<App>| {
            let app = app.get_or_insert_with(|| App::new(ui.ctx(), Prefs::default(), session.take()));
            app.ui(ui);
        },
        None,
    );
    h.run_steps(8);
    h
}
fn session(h: &Ui) -> &Session {
    h.state().as_ref().unwrap().session.as_ref().unwrap()
}
fn book(h: &Ui) -> &Book {
    &session(h).book
}
fn scene(b: &Book, title: &str) -> NodeId {
    b.scenes().into_iter().find(|id| b.node(*id).title == title).unwrap()
}
/// Where one sees it.
fn place(h: &Ui, role: Role, label: &str) -> Rect {
    h.get_by_role_and_label(role, label).rect()
}
fn mouse(h: &mut Ui, pos: Pos2, button: PointerButton, pressed: bool) {
    h.event(Event::PointerMoved(pos));
    h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
    h.run_steps(2);
}
fn click_at(h: &mut Ui, pos: Pos2, button: PointerButton) {
    mouse(h, pos, button, true);
    mouse(h, pos, button, false);
    h.run_steps(12);
}
/// A click with the mouse at the place on the screen, not a message to the widget.
fn click(h: &mut Ui, role: Role, label: &str) {
    let at = place(h, role, label).center();
    click_at(h, at, PointerButton::Primary);
}
fn drag(h: &mut Ui, from: Pos2, to: Pos2) {
    mouse(h, from, PointerButton::Primary, true);
    for i in 1..=4 {
        h.event(Event::PointerMoved(from + (to - from) * (i as f32 / 4.0)));
        h.run_steps(1);
    }
    mouse(h, to, PointerButton::Primary, false);
    h.run_steps(12);
}
fn press(h: &mut Ui, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run_steps(4);
}
fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(3);
}
