//! What the tests of the loom share.

use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Vec2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, NodeId, moment::Order};
use storyloom::{
    app::App, cx::View, prefs::Prefs, sample, session::Session, theme::ThemeKind, views::loom::layer::Target,
};

pub type Ui = Harness<'static, Option<App>>;

/// Making it takes a while, copying it does not.
pub fn huge() -> Book {
    static HUGE: std::sync::OnceLock<Book> = std::sync::OnceLock::new();
    HUGE.get_or_init(|| sample::huge(5)).clone()
}
/// Settings with these layers switched on and no others.
pub fn only(layers: &[&str]) -> Prefs {
    let mut prefs = Prefs::default();
    let all = ["notes", "plotlines", "characters", "places", "links", "rhythm"];
    prefs.loom.hidden = all.iter().filter(|l| !layers.contains(l)).map(|l| (*l).into()).collect();
    prefs
}
pub fn open_at(book: Book, size: Vec2) -> Ui {
    open_with(Prefs::default(), book, size)
}
pub fn open_with(prefs: Prefs, book: Book, size: Vec2) -> Ui {
    let mut s = Session::new(book, None, None);
    s.nav.view = View::Loom;
    let mut s = Some(s);
    let mut h = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, app: &mut Option<App>| {
            app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), s.take())).ui(ui);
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
    // The panel waits for the second half of a double-click.
    h.run_steps(30);
}
pub fn press(h: &mut Ui, key: Key) {
    h.key_press(key);
    h.run_steps(40);
}
/// As read or as it happens, whichever way the toolbar offers it at this size.
pub fn sort(h: &mut Ui, order: Order) {
    app(h).session.as_mut().unwrap().nav.playhead.order = order;
    h.run_steps(40);
}
pub fn selected(h: &mut Ui) -> Option<NodeId> {
    app(h).session.as_ref().unwrap().nav.node
}
pub fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(40);
}
pub fn sees(h: &Ui, label: &str) -> bool {
    h.query_all_by_label_contains(label).next().is_some()
}

/// Pictures in all themes, target/shots/loom-<name>-<theme>.png, after `prepare` has clicked
/// its way to what they show.
pub fn shoot(name: &str, book: &Book, size: Vec2, prepare: impl Fn(&mut Ui) + Sync) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let kinds = [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")];
    std::thread::scope(|s| {
        for (theme, kind) in kinds {
            let (path, prepare) = (dir.join(format!("loom-{name}-{kind}.png")), &prepare);
            let mut session = Session::new(book.clone(), None, None);
            session.nav.view = View::Loom;
            s.spawn(move || {
                let mut session = Some(session);
                let mut h = Harness::builder()
                    .with_size(size)
                    .with_step_dt(1.0 / 60.0)
                    .with_pixels_per_point(1.5)
                    .wgpu()
                    .build_ui_state(
                        move |ui, app: &mut Option<App>| {
                            let prefs = Prefs { theme, ..Prefs::default() };
                            app.get_or_insert_with(|| App::new(ui.ctx(), prefs, session.take())).ui(ui);
                        },
                        None,
                    );
                h.run_steps(8);
                prepare(&mut h);
                h.run_steps(60);
                h.render().unwrap().save(path).unwrap();
            });
        }
    });
}
