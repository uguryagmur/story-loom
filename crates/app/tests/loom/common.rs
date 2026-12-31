//! What the tests of the loom share.

use eframe::egui::{Event, Modifiers, PointerButton, Pos2, Vec2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::Book;
use storyloom::{app::App, cx::View, prefs::Prefs, sample, session::Session, views::loom::layer::Target};

pub type Ui = Harness<'static, Option<App>>;

/// Making it takes a while, copying it does not.
pub fn huge() -> Book {
    static HUGE: std::sync::OnceLock<Book> = std::sync::OnceLock::new();
    HUGE.get_or_init(|| sample::huge(5)).clone()
}
pub fn open_at(book: Book, size: Vec2) -> Ui {
    let mut s = Session::new(book, None, None);
    s.nav.view = View::Loom;
    let mut s = Some(s);
    let mut h = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, app: &mut Option<App>| {
            app.get_or_insert_with(|| App::new(ui.ctx(), Prefs::default(), s.take())).ui(ui);
        },
        None,
    );
    h.run_steps(8);
    h
}
pub fn open(book: Book) -> Ui {
    open_at(book, vec2(1280.0, 800.0))
}
pub fn app(h: &mut Ui) -> &mut App {
    h.state_mut().as_mut().unwrap()
}
pub fn book(h: &mut Ui) -> &mut Book {
    &mut app(h).session.as_mut().unwrap().book
}
/// The middle of something on the canvas.
pub fn at(h: &mut Ui, target: Target) -> Pos2 {
    app(h).views.loom.find(target).unwrap_or_else(|| panic!("{target:?} is not on screen")).center()
}
pub fn click_at(h: &mut Ui, pos: Pos2) {
    h.event(Event::PointerMoved(pos));
    h.step();
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        h.step();
    }
    h.run_steps(20);
}
pub fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(40);
}
pub fn sees(h: &Ui, label: &str) -> bool {
    h.query_all_by_label_contains(label).next().is_some()
}
