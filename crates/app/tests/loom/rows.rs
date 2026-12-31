//! Folding and moving the layers, and what the loom remembers.

use super::{common::*, screen::drag};
use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, vec2};
use egui_kittest::kittest::Queryable;
use loom_core::story::ThreadId;
use storyloom::{cx::View, prefs::Prefs, sample, views::loom::layer::Target};

/// A point of a heading, right of its name.
fn heading(h: &Ui, name: &str) -> Rect {
    h.get_by_label(name).rect()
}
fn grip(h: &Ui, name: &str) -> Pos2 {
    heading(h, name).left_center() + vec2(60.0, 0.0)
}
fn below(h: &Ui, one: &str, other: &str) -> bool {
    heading(h, one).top() > heading(h, other).top()
}
fn menu(h: &mut Ui, layer: &str, entry: &str) {
    h.get_by_label(layer).click_secondary();
    h.run_steps(5);
    click(h, entry);
}

#[test]
fn the_first_look_shows_a_good_part_of_everything() {
    for (book, weave) in [(sample::series(), 110.0), (huge(), 90.0)] {
        let h = open(book);
        let foot = h.get_by_label("Overview").rect().top();
        let names: Vec<_> = ["Notes", "Plotlines", "Characters"].map(|l| heading(&h, l).top()).into();
        assert!(names.is_sorted() && foot - names[2] > weave + 28.0, "{names:?} {foot}");
    }
}

#[test]
fn a_heading_folds_its_layer_and_the_next_session_knows() {
    let mut h = open(sample::series());
    let line = *book(&mut h).plotlines.keys().next().unwrap();
    let lane = Target::Thread(ThreadId::Plotline(line));
    let before = heading(&h, "Characters").top();
    click(&mut h, "Plotlines");
    assert!(app(&mut h).views.loom.find(lane).is_none());
    assert!(before - heading(&h, "Characters").top() > 120.0);
    let prefs = app(&mut h).prefs.clone();
    let mut later = open_with(prefs, sample::series(), vec2(1280.0, 800.0));
    assert!(app(&mut later).views.loom.find(lane).is_none());
    menu(&mut later, "Plotlines", "Unfold this layer");
    assert!(app(&mut later).views.loom.find(lane).is_some());
    assert!(app(&mut later).prefs.loom.folded.is_empty());
}

#[test]
fn layers_are_moved_by_their_heading_or_the_menu() {
    let mut h = open(sample::series());
    let (from, to) = (grip(&h, "Characters"), grip(&h, "Notes"));
    drag(&mut h, from, from - vec2(0.0, 70.0));
    h.run_steps(40);
    assert!(below(&h, "Notes", "Characters") && below(&h, "Plotlines", "Notes"), "{from} {to}");
    assert_eq!(app(&mut h).prefs.loom.order[..3], ["characters", "notes", "plotlines"]);
    assert!(app(&mut h).prefs.loom.folded.is_empty(), "moving is no click");
    menu(&mut h, "Characters", "Move down");
    assert!(below(&h, "Characters", "Notes"));
    menu(&mut h, "Characters", "Move up");
    let prefs = app(&mut h).prefs.clone();
    let later = open_with(prefs, sample::series(), vec2(1280.0, 800.0));
    assert!(below(&later, "Notes", "Characters"));
}

#[test]
fn escape_leaves_a_carried_layer_where_it_was() {
    let mut h = open(sample::series());
    let from = grip(&h, "Characters");
    let button = |pos, pressed| {
        let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
        Event::PointerButton { pos, button, pressed, modifiers }
    };
    h.event(Event::PointerMoved(from));
    h.step();
    h.event(button(from, true));
    h.step();
    for i in 1..10 {
        h.event(Event::PointerMoved(from - vec2(0.0, 8.0 * i as f32)));
        h.step();
    }
    h.key_press(Key::Escape);
    h.run_steps(3);
    h.event(button(from - vec2(0.0, 72.0), false));
    h.run_steps(40);
    assert!(app(&mut h).prefs.loom.order.is_empty() && below(&h, "Characters", "Plotlines"));
    assert!(app(&mut h).prefs.loom.folded.is_empty());
}

#[test]
fn settings_that_no_layer_knows_do_no_harm() {
    let mut prefs = Prefs::default();
    prefs.loom.order = ["weather", "rhythm", "characters"].map(String::from).into();
    prefs.loom.folded = ["weather", "rhythm"].map(String::from).into();
    prefs.loom.all = ["weather".to_owned()].into();
    prefs.loom.rhythm = "moon".into();
    let mut h = open_with(prefs, sample::series(), vec2(1280.0, 800.0));
    assert!(below(&h, "Characters", "Rhythm"));
    click(&mut h, "Rhythm");
    assert!(sees(&h, "Who tells it"));
}

#[test]
fn choices_of_the_layers_are_remembered() {
    let mut h = open(huge());
    click(&mut h, "Show all 20");
    click(&mut h, "Plotlines");
    click(&mut h, "Rows");
    click(&mut h, "Show all 150");
    let prefs = app(&mut h).prefs.clone();
    assert!(prefs.loom.rows && prefs.loom.all.len() == 2);
    let mut later = open_with(prefs, huge(), vec2(1280.0, 800.0));
    assert!(sees(&later, "Show the most present"));
    click(&mut later, "Show the most present");
    assert!(!app(&mut later).prefs.loom.all.contains("characters"));

    let mut prefs = only(&["rhythm"]);
    prefs.loom.rhythm = "status".into();
    let mut h = open_with(prefs, sample::series(), vec2(1280.0, 800.0));
    assert!(!sees(&h, "Ela Tuna"), "nobody is listed, because colours stand for the status");
    click(&mut h, "Who tells it");
    assert_eq!(app(&mut h).prefs.loom.rhythm, "teller");
}

#[test]
fn a_project_opens_where_it_was_left() {
    let mut h = open(sample::series());
    let scene = book(&mut h).scenes()[30];
    click(&mut h, "Zoom in");
    click(&mut h, "Zoom in");
    let place = app(&mut h).views.loom.find(Target::Node(scene));
    let session = app(&mut h).session.as_mut().unwrap();
    session.nav.view = View::Board;
    h.run_steps(3);
    app(&mut h).views = Default::default();
    app(&mut h).session.as_mut().unwrap().nav.view = View::Loom;
    h.run_steps(20);
    assert_eq!(app(&mut h).views.loom.find(Target::Node(scene)), place);
}
