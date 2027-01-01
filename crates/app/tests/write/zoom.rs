//! The zoom of the text: the line below it, the wheel and the keys.

use super::*;
use eframe::egui::{MouseWheelSource, MouseWheelUnit, TouchPhase};

const SLIDER: &str = "Zoom of the text";

fn zoom(h: &Ui) -> usize {
    h.state().as_ref().unwrap().prefs.editor.percent()
}
pub fn set(h: &mut Ui, zoom: f32) {
    h.state_mut().as_mut().unwrap().prefs.editor.set_zoom(zoom);
    h.run_steps(40);
}
fn slider(h: &Ui) -> Rect {
    h.get_by_role_and_label(Role::Slider, SLIDER).rect()
}
pub fn wheel(h: &mut Ui, at: Pos2, by: f32) {
    h.event(Event::PointerMoved(at));
    h.event(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, by),
        phase: TouchPhase::Move,
        source: MouseWheelSource::Wheel,
        modifiers: Modifiers::COMMAND,
    });
    h.run_steps(40);
}
/// Without the small fields of the inspector.
fn pages(h: &Ui) -> Vec<Rect> {
    let all = h.query_all_by_role(Role::MultilineTextInput).map(|n| n.rect());
    all.filter(|r| r.height() > 250.0).collect()
}

#[test]
fn the_slider_the_buttons_and_the_percentage() {
    let mut h = open(sample::book());
    let before = book(&h).clone();
    let size = h.state().as_ref().unwrap().prefs.editor.size;
    assert_eq!(zoom(&h), 100);
    click(&mut h, "Zoom in");
    click(&mut h, "Zoom in");
    assert_eq!(zoom(&h), 120);
    for _ in 0..4 {
        click(&mut h, "Zoom out");
    }
    assert_eq!(zoom(&h), 80);
    let node = h.get_by_role_and_label(Role::Slider, SLIDER);
    assert_eq!(node.accesskit_node().numeric_value(), Some(80.0));

    let line = slider(&h);
    drag(&mut h, line.center(), line.right_center() + vec2(30.0, 0.0));
    assert_eq!(zoom(&h), 300);
    drag(&mut h, line.right_center() - vec2(7.0, 0.0), line.left_center() - vec2(30.0, 0.0));
    assert_eq!(zoom(&h), 50);
    drag(&mut h, line.left_center() + vec2(7.0, 0.0), line.center() + vec2(3.0, 0.0));
    assert_eq!(zoom(&h), 100, "it jumps to the mark");

    set(&mut h, 1.7);
    click(&mut h, "Zoom 170 %, back to 100 %");
    assert_eq!(zoom(&h), 100);

    assert_eq!(*book(&h), before);
    assert_eq!(session(&h).history.undo_label(), None, "it is not a change of the book");
    assert_eq!(h.state().as_ref().unwrap().prefs.editor.size, size);
}

#[test]
fn after_the_mouse_on_the_slider_one_writes_on() {
    let mut h = open(sample::book());
    let page = pages(&h)[0];
    let at = pos2(page.center().x, 300.0);
    mouse(&mut h, at, true);
    mouse(&mut h, at, false);
    let line = slider(&h);
    drag(&mut h, line.center(), line.center() + vec2(20.0, 0.0));
    assert!(zoom(&h) > 100);
    write(&mut h, "Işıl");
    let id = selected(&h);
    assert!(book(&h).node(id).text.plain().contains("Işıl"));
}

#[test]
fn keys_make_the_text_larger_and_smaller() {
    let mut h = open(sample::book());
    let keys = Modifiers::COMMAND | Modifiers::ALT;
    press(&mut h, keys, Key::Plus);
    press(&mut h, keys, Key::Equals);
    press(&mut h, keys | Modifiers::SHIFT, Key::Plus);
    assert_eq!(zoom(&h), 130);
    press(&mut h, keys, Key::Minus);
    assert_eq!(zoom(&h), 120);
    assert_eq!(h.ctx.zoom_factor(), 1.0, "the window keeps its size");
    // A held key may give several presses in one frame.
    for _ in 0..3 {
        h.key_press_modifiers(keys, Key::Minus);
    }
    h.run_steps(4);
    assert_eq!((zoom(&h), h.ctx.zoom_factor()), (90, 1.0));
    press(&mut h, Modifiers::COMMAND, Key::K);
    write(&mut h, "usual size");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(zoom(&h), 100);
}

#[test]
fn both_pages_zoom_when_something_is_beside_the_text() {
    let mut h = open(sample::book());
    click(&mut h, "Show something beside it");
    h.get_by_role_and_label(Role::MenuItem, "Low tide").click();
    h.run_steps(20);
    let both = pages(&h);
    assert_eq!(both.len(), 2);
    for page in both {
        set(&mut h, 1.0);
        wheel(&mut h, pos2(page.center().x, 400.0), 60.0);
        assert!(zoom(&h) > 105, "{}", zoom(&h));
    }
}

#[test]
fn focus_mode_shows_the_percentage_for_a_moment() {
    let mut h = open(sample::book());
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
    h.run_steps(30);
    assert!(h.query_by_role(Role::Slider).is_none());
    h.event(Event::PointerMoved(pos2(640.0, 400.0)));
    press(&mut h, Modifiers::COMMAND | Modifiers::ALT, Key::Plus);
    assert!(h.query_by_label("110 %").is_some());
    h.run_steps(120);
    assert!(h.query_by_label("110 %").is_none());
    wheel(&mut h, pos2(640.0, 400.0), 60.0);
    assert!(zoom(&h) > 110);
}

#[test]
fn the_zoom_has_room_in_every_window() {
    for width in [820.0, 900.0, 1100.0, 1280.0] {
        let mut h = open_at(sample::book(), vec2(width, 560.0));
        set(&mut h, 3.0);
        let mut left = 0.0;
        for name in ["Zoom out", "Zoom in", "Zoom 300 %, back to 100 %"] {
            let r = h.get_by_label(name).rect();
            assert!(r.left() >= left && r.right() <= width && r.bottom() <= 560.0, "{width}: {name} {r:?}");
            left = r.right();
        }
        assert!(pages(&h)[0].right() <= width);
    }
}
