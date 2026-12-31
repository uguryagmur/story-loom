//! The screen with the books, without a certain layer.

use super::common::*;
use eframe::egui::{Event, Key, Modifiers, PointerButton, pos2, vec2};
use egui_kittest::kittest::Queryable;
use loom_core::story::ThreadId;
use storyloom::{cx::View, sample, views::loom::layer::Target};

#[test]
fn all_books_lie_side_by_side() {
    let mut h = open(sample::series());
    let volumes = book(&mut h).volumes().to_vec();
    let x: Vec<_> = volumes.iter().map(|v| at(&mut h, Target::Node(*v)).x).collect();
    assert!(x[0] < x[1] && x[1] < x[2]);
    let scenes = book(&mut h).scenes();
    let (first, last) = (at(&mut h, Target::Node(scenes[0])).x, at(&mut h, Target::Node(scenes[54])).x);
    assert!(first > 260.0 && last < 1280.0, "everything is in the window at first");
}

#[test]
fn a_click_selects_and_escape_lets_go() {
    let mut h = open(sample::series());
    let scene = book(&mut h).scenes()[20];
    let pos = at(&mut h, Target::Node(scene));
    click_at(&mut h, pos);
    assert_eq!(app(&mut h).session.as_ref().unwrap().nav.node, Some(scene));
    assert!(h.query_by_label("Close").is_some(), "the panel is open");
    h.key_press(Key::ArrowRight);
    h.run_steps(5);
    let next = book(&mut h).scenes()[21];
    assert_eq!(app(&mut h).session.as_ref().unwrap().nav.node, Some(next));
    h.key_press(Key::Escape);
    h.run_steps(20);
    assert!(h.query_by_label("Close").is_none());
}

#[test]
fn a_double_click_opens_the_scene_in_the_editor() {
    let mut h = open(sample::series());
    let scene = book(&mut h).scenes()[3];
    let pos = at(&mut h, Target::Node(scene));
    for pressed in [true, false, true, false] {
        let button = PointerButton::Primary;
        h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
        h.step();
    }
    h.run_steps(5);
    let nav = &app(&mut h).session.as_ref().unwrap().nav;
    assert_eq!((nav.view, nav.node), (View::Write, Some(scene)));
}

#[test]
fn books_can_be_switched_off() {
    let mut h = open(sample::series());
    let volumes = book(&mut h).volumes().to_vec();
    click(&mut h, "The Drowned Map");
    assert!(app(&mut h).views.loom.find(Target::Node(volumes[1])).is_none());
    assert!(app(&mut h).views.loom.find(Target::Node(volumes[2])).is_some());
    click(&mut h, "The Salt Road");
    click(&mut h, "The Last Lamp");
    assert!(app(&mut h).views.loom.find(Target::Node(volumes[0])).is_none(), "and nothing breaks");
}

#[test]
fn zooming_and_moving() {
    let mut h = open(sample::series());
    let volume = book(&mut h).volumes()[1];
    let width = |h: &mut Ui| app(h).views.loom.find(Target::Node(volume)).unwrap().width();
    let before = width(&mut h);
    click(&mut h, "Zoom in");
    let zoomed = width(&mut h);
    assert!((zoomed / before - 1.6).abs() < 0.05, "{before} {zoomed}");
    let from = at(&mut h, Target::Node(volume)).x;
    h.event(Event::PointerMoved(pos2(700.0, 500.0)));
    h.event(Event::MouseWheel {
        unit: eframe::egui::MouseWheelUnit::Point,
        delta: vec2(-80.0, 0.0),
        phase: eframe::egui::TouchPhase::Move,
        source: eframe::egui::MouseWheelSource::Trackpad,
        modifiers: Modifiers::NONE,
    });
    h.run_steps(20);
    let to = at(&mut h, Target::Node(volume)).x;
    assert!((from - to - 80.0).abs() < 1.0, "moved by {}", from - to);
    click(&mut h, "Show everything");
    assert!((width(&mut h) - before).abs() < 0.5);
}

#[test]
fn a_book_without_scenes_offers_the_first_step() {
    let mut b = sample::book();
    b.scenes().into_iter().for_each(|s| b.trash_node(s));
    let mut h = open(b);
    click(&mut h, "Add a scene");
    assert_eq!(book(&mut h).scenes().len(), 1);
    assert!(sees(&h, "Loom"));
}

#[test]
fn small_windows_and_every_zoom_work() {
    for size in [vec2(820.0, 560.0), vec2(1280.0, 800.0)] {
        let mut h = open_at(huge(), size);
        for _ in 0..18 {
            click(&mut h, "Zoom in");
        }
        let first = book(&mut h).scenes()[0];
        _ = app(&mut h).views.loom.find(Target::Node(first));
        let who = *book(&mut h).sheets.keys().next().unwrap();
        _ = app(&mut h).views.loom.find(Target::Thread(ThreadId::Character(who)));
    }
}
