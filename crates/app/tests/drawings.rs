//! Drawing a map from the collection.

use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Role, Vec2, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, Language, Piece, StoryMap};
use storyloom::{app::App, cx::View, prefs::Prefs, session::Session, theme::ThemeKind};

#[path = "drawings/editing.rs"]
mod editing;
#[path = "drawings/pictures.rs"]
mod pictures;
#[path = "drawings/sea.rs"]
mod sea;
#[path = "drawings/speed.rs"]
mod speed;
#[path = "drawings/story.rs"]
mod story;
#[path = "drawings/ways.rs"]
mod ways;

type Ui = Harness<'static, Option<App>>;

fn open_as(book: Book, size: Vec2, theme: ThemeKind, pictures: bool) -> Ui {
    let mut session = Session::new(book, None, None);
    session.nav.view = View::Map;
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
    h.run_steps(6);
    h
}
/// A new sheet, ready to draw on.
fn desk() -> Ui {
    let mut h =
        open_as(Book::new("Salt", "", Language::EnglishUs), vec2(1280.0, 800.0), ThemeKind::Light, false);
    click(&mut h, Role::Button, "Draw a map");
    h
}
fn map(h: &Ui) -> &StoryMap {
    &h.state().as_ref().unwrap().session.as_ref().unwrap().book.maps[0]
}
fn click(h: &mut Ui, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).click();
    h.run_steps(10);
}
fn mouse(h: &mut Ui, pos: Pos2, pressed: bool, modifiers: Modifiers) {
    h.event(Event::PointerMoved(pos));
    h.run_steps(1);
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers });
    h.run_steps(2);
}
fn drag(h: &mut Ui, from: Pos2, to: Pos2) {
    mouse(h, from, true, Modifiers::NONE);
    for i in 1..=5 {
        h.event(Event::PointerMoved(from + (to - from) * (i as f32 / 5.0)));
        h.run_steps(1);
    }
    mouse(h, to, false, Modifiers::NONE);
    h.run_steps(6);
}
fn rect(h: &Ui, role: Role, label: &str) -> Rect {
    h.get_by_role_and_label(role, label).rect()
}
/// Drags a drawing from the collection to a place on the screen.
fn put(h: &mut Ui, label: &str, to: Pos2) {
    look_for(h, label);
    let from = rect(h, Role::Button, label).center();
    drag(h, from, to);
}
/// What is farther down in the collection cannot be taken hold of before it is in sight.
fn look_for(h: &mut Ui, label: &str) {
    let seen = h.query_by_role_and_label(Role::Button, label).map(|n| n.rect());
    if seen.is_none_or(|r| r.bottom() > 700.0) {
        search(h, label.rsplit_once(' ').unwrap().0);
    }
}
fn search(h: &mut Ui, words: &str) {
    h.get_by_role_and_label(Role::SearchInput, "Search drawings").click();
    h.run_steps(2);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.run_steps(1);
    h.event(Event::Text(words.into()));
    h.run_steps(4);
}
fn only(h: &Ui) -> Piece {
    assert_eq!(map(h).pieces.len(), 1);
    map(h).pieces[0].clone()
}

#[test]
fn a_drawing_is_dragged_onto_the_map_and_one_undo_takes_it_back() {
    let mut h = desk();
    put(&mut h, "Islands 3", pos2(800.0, 380.0));
    let piece = only(&h);
    assert_eq!(piece.drawing, "island-3");
    assert!((rect(&h, Role::Image, "Islands 3").center() - pos2(800.0, 380.0)).length() < 3.0);
    click(&mut h, Role::Button, "Undo");
    assert!(map(&h).pieces.is_empty());
}

#[test]
fn a_drawing_dropped_beside_the_map_is_nowhere() {
    let mut h = desk();
    put(&mut h, "Islands 3", pos2(120.0, 500.0));
    assert!(map(&h).pieces.is_empty());
}

#[test]
fn clicks_put_it_down_and_shift_keeps_it_in_the_hand() {
    let mut h = desk();
    look_for(&mut h, "Continents 1");
    click(&mut h, Role::Button, "Continents 1");
    for (x, modifiers) in [(700.0, Modifiers::SHIFT), (800.0, Modifiers::NONE), (900.0, Modifiers::NONE)] {
        h.event(Event::ModifiersChanged(modifiers));
        mouse(&mut h, pos2(x, 380.0), true, modifiers);
        mouse(&mut h, pos2(x, 380.0), false, modifiers);
        h.event(Event::ModifiersChanged(Modifiers::NONE));
        h.run_steps(30);
    }
    assert_eq!(map(&h).pieces.len(), 2, "the third click only selects");
}

#[test]
fn what_belongs_below_goes_below() {
    let mut h = desk();
    put(&mut h, "Islands 1", pos2(800.0, 300.0));
    put(&mut h, "Seas and oceans 1", pos2(800.0, 400.0));
    let names: Vec<_> = map(&h).pieces.iter().map(|p| p.drawing.as_str()).collect();
    assert_eq!(names, ["ocean-1", "island-1"]);
    click(&mut h, Role::Button, "Above all others");
    assert_eq!(map(&h).pieces[1].drawing, "ocean-1", "unless she wants it otherwise");
}

#[test]
fn it_is_moved_resized_and_turned_by_hand() {
    let mut h = desk();
    put(&mut h, "Islands 1", pos2(760.0, 360.0));
    let first = only(&h);
    drag(&mut h, pos2(760.0, 360.0), pos2(860.0, 420.0));
    let moved = only(&h);
    assert!(moved.pos[0] > first.pos[0] && moved.pos[1] > first.pos[1]);
    assert_eq!(moved.size, first.size);

    let frame = rect(&h, Role::Image, "Islands 1");
    drag(&mut h, frame.right_bottom(), frame.right_bottom() + frame.size() / 2.0);
    let large = only(&h);
    assert!((large.size / moved.size - 2.0).abs() < 0.1, "{} {}", large.size, moved.size);
    assert_eq!(large.pos, moved.pos);

    let frame = rect(&h, Role::Image, "Islands 1");
    let knob = frame.center_top() - vec2(0.0, 24.0);
    drag(&mut h, knob, frame.center() + vec2(300.0, 2.0));
    assert_eq!(only(&h).turn, 90.0, "it snaps when it lies");
    for before in [large, moved, first] {
        click(&mut h, Role::Button, "Undo");
        assert_eq!(only(&h), before, "every pull is one step");
    }
}

#[test]
fn the_buttons_do_the_same() {
    let mut h = desk();
    search(&mut h, "volc");
    put(&mut h, "Volcanoes 3", pos2(800.0, 380.0));
    let first = only(&h);
    for name in ["Larger", "Turn", "Mirror"] {
        click(&mut h, Role::Button, name);
    }
    let p = only(&h);
    assert!(p.size > first.size && p.turn == 345.0 && p.flip);
    click(&mut h, Role::Button, "Duplicate");
    assert_eq!(map(&h).pieces.len(), 2);
    h.key_press(Key::Delete);
    h.run_steps(4);
    assert_eq!(only(&h).id, first.id, "the copy was selected");
}

#[test]
fn it_is_deleted_with_the_keyboard_and_with_the_menu() {
    let mut h = desk();
    put(&mut h, "Islands 1", pos2(800.0, 380.0));
    let piece = only(&h);
    for key in [Key::Delete, Key::Backspace] {
        h.key_press(key);
        h.run_steps(4);
        assert!(map(&h).pieces.is_empty());
        click(&mut h, Role::Button, "Undo");
        assert_eq!(only(&h), piece);
        mouse(&mut h, pos2(800.0, 380.0), true, Modifiers::NONE);
        mouse(&mut h, pos2(800.0, 380.0), false, Modifiers::NONE);
        h.run_steps(30);
    }
    for pressed in [true, false] {
        let (pos, button) = (pos2(800.0, 380.0), PointerButton::Secondary);
        h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
        h.run_steps(4);
    }
    click(&mut h, Role::MenuItem, "Delete");
    assert!(map(&h).pieces.is_empty());
    click(&mut h, Role::Button, "Undo");
    assert_eq!(only(&h), piece, "one step");
}

#[test]
fn a_tall_drawing_is_put_down_as_small_as_a_wide_one() {
    let mut h = desk();
    search(&mut h, "rivers");
    put(&mut h, "Rivers 6", pos2(800.0, 380.0));
    let high = rect(&h, Role::Image, "Rivers 6").height();
    let canvas = h.get_by_role(Role::Canvas).rect();
    assert!(high < canvas.height() / 2.0, "{high}");
}

#[test]
fn a_drag_beside_all_drawings_moves_the_map() {
    let mut h = desk();
    put(&mut h, "Islands 1", pos2(700.0, 300.0));
    let (piece, at) = (only(&h), rect(&h, Role::Image, "Islands 1"));
    drag(&mut h, pos2(950.0, 500.0), pos2(900.0, 470.0));
    assert_eq!(only(&h), piece);
    assert!((rect(&h, Role::Image, "Islands 1").center() - at.center()).length() > 20.0);
}

#[test]
fn a_drawing_of_a_newer_version_is_kept() {
    let mut h = desk();
    put(&mut h, "Islands 1", pos2(700.0, 300.0));
    let b = &mut h.state_mut().as_mut().unwrap().session.as_mut().unwrap().book;
    b.maps[0].pieces[0].drawing = "moon-7".into();
    h.run_steps(4);
    assert_eq!(only(&h).drawing, "moon-7");
}
