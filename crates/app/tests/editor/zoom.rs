//! The page larger and smaller, with the wheel and two fingers.

use super::*;
use eframe::egui::{MouseWheelSource, MouseWheelUnit, TouchPhase, Vec2};
use std::sync::Arc;

fn wheel(h: &mut H, delta: Vec2, modifiers: Modifiers) {
    h.event(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta,
        phase: TouchPhase::Move,
        source: MouseWheelSource::Wheel,
        modifiers,
    });
}
fn zoom(h: &H) -> f32 {
    h.state().prefs.editor.zoom
}
fn cursor(h: &H) -> eframe::egui::Rect {
    h.output().platform_output.ime.expect("the cursor is on the screen").cursor_rect
}
fn long(paras: usize) -> Text {
    let para = |i: usize| Para::plain(format!("{i}. {LONG}"));
    (0..paras).map(para).collect::<Vec<_>>().into()
}
fn open_long(paras: usize) -> H {
    open_on(OperatingSystem::Nix, Language::Turkish, vec![long(paras)])
}

#[test]
fn the_line_below_the_mouse_stays_while_the_text_grows_and_shrinks() {
    let mut h = open_long(60);
    let at = h.state().texts[0];
    h.state_mut().editor.select(at, p(30, 0)..p(30, 0));
    h.run_steps(20);
    for (x, y) in [(300.0, 150.0), (620.0, 350.0), (400.0, 600.0)] {
        wait(&mut h);
        click(&mut h, pos2(x, y));
        let (place, before) = (head(&h), cursor(&h));
        for delta in [60.0, 60.0, -90.0, -120.0, 90.0] {
            let old = zoom(&h);
            wheel(&mut h, vec2(0.0, delta), CMD);
            for _ in 0..30 {
                h.step();
                let now = cursor(&h);
                let moved = (now.center().y - y).abs() - (before.center().y - y).abs() * 3.0;
                assert!(moved < 2.0, "{y}: the line went from {before:?} to {now:?}");
            }
            assert_eq!(zoom(&h) > old, delta > 0.0);
        }
        assert_eq!(head(&h), place);
        h.state_mut().prefs.editor.set_zoom(1.0);
        h.run_steps(60);
    }
}

#[test]
fn the_wheel_zooms_only_with_the_key_and_over_the_text() {
    let mut h = open_long(60);
    let top = cursor(&h).top();
    h.hover_at(pos2(500.0, 300.0));
    wheel(&mut h, vec2(0.0, 60.0), CMD);
    h.run_steps(40);
    assert!(zoom(&h) > 1.05, "{}", zoom(&h));
    h.event(Event::Zoom(1.0 / zoom(&h)));
    h.run_steps(60);
    h.state_mut().prefs.editor.set_zoom(1.0);
    h.run_steps(60);
    assert!((cursor(&h).top() - top).abs() < 30.0, "nothing has scrolled");
    wheel(&mut h, vec2(0.0, -60.0), NONE);
    h.run_steps(40);
    assert_eq!(zoom(&h), 1.0);
    h.hover_at(pos2(-20.0, 300.0));
    wheel(&mut h, vec2(0.0, 60.0), CMD);
    h.run_steps(40);
    assert_eq!(zoom(&h), 1.0, "beside the text");
}

#[test]
fn the_keys_keep_the_line_with_the_cursor_wherever_the_mouse_rests() {
    let mut h = open_long(60);
    let at = h.state().texts[0];
    h.state_mut().editor.select(at, p(30, 0)..p(30, 0));
    h.run_steps(20);
    click(&mut h, pos2(400.0, 500.0));
    let before = cursor(&h).center().y;
    h.hover_at(pos2(400.0, 40.0));
    for size in [1.2, 1.6, 2.2, 1.0] {
        h.state_mut().prefs.editor.set_zoom(size);
        h.run_steps(60);
        let now = cursor(&h).center().y;
        assert!((now - before).abs() < 30.0, "{size}: from {before} to {now}");
    }
}

#[test]
fn two_fingers_zoom_as_far_as_it_goes() {
    let mut h = open_long(5);
    h.hover_at(pos2(500.0, 300.0));
    for (factor, end) in [(1.5, 3.0), (0.6, 0.5)] {
        for _ in 0..8 {
            h.event(Event::Zoom(factor));
            h.run_steps(2);
        }
        assert_eq!(zoom(&h), end);
    }
}

#[test]
fn a_click_finds_the_letter_at_every_size() {
    let mut h = open_long(4);
    for size in [0.5, 0.7, 1.0, 1.8, 3.0] {
        h.state_mut().prefs.editor.set_zoom(size);
        h.run_steps(60);
        for byte in [3, 20, 90] {
            let (at, byte) = (h.state().texts[0], h.state().text(0).para(1).text.ceil_char_boundary(byte));
            h.state_mut().editor.select(at, p(1, byte)..p(1, byte));
            h.run_steps(40);
            let there = cursor(&h).center();
            wait(&mut h);
            keys(&mut h, &[Key::ArrowRight]);
            assert_ne!(head(&h), p(1, byte));
            click(&mut h, there);
            assert_eq!(head(&h), p(1, byte), "at {size}");
        }
    }
}

/// Everything on the page grows with the letters, and the book does not know of it.
#[test]
fn tables_and_notes_grow_too_and_the_book_stays_the_same() {
    let mut noted = Para::plain("Anahtar ağırdı");
    noted.push_note(Arc::new("Işık söndü.".into()), loom_core::Format::default());
    let table = Table { rows: vec![vec!["a".into(), "b".into()]], header: false, widths: vec![] };
    let text: Text = vec![noted, Para::table(table, "Tablo"), Para::plain("Son")].into();
    let mut h = open_on(OperatingSystem::Nix, Language::Turkish, vec![text]);
    h.state_mut().prefs.editor.width = 300.0;
    let (at, before, size) =
        (h.state().texts[0], h.state().session.book.clone(), h.state().prefs.editor.size);
    let mut last = |zoom: f32| {
        h.state_mut().prefs.editor.set_zoom(zoom);
        h.state_mut().editor.select(at, p(0, 0)..p(0, 0));
        h.run_steps(60);
        let top = cursor(&h);
        h.state_mut().editor.select(at, p(2, 0)..p(2, 0));
        h.run_steps(60);
        (top.height(), cursor(&h).top() - top.top())
    };
    let (small, large) = (last(1.0), last(2.0));
    for (a, b) in [(small.0, large.0), (small.1, large.1)] {
        assert!((b / a - 2.0).abs() < 0.08, "{a} became {b}");
    }
    assert_eq!(h.state().session.book, before);
    assert_eq!(h.state().session.history.undo_label(), None);
    assert_eq!(h.state().prefs.editor.size, size);
}

#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_zooming_in_a_scene_of_10000_words() {
    let paras = 10_000 / LONG.split(' ').count() + 1;
    let mut h = open_long(paras);
    let at = h.state().texts[0];
    h.state_mut().editor.select(at, p(paras / 2, 0)..p(paras / 2, 0));
    h.run_steps(40);
    h.hover_at(pos2(500.0, 350.0));
    for (what, delta) in [("larger", 2.0), ("smaller", -3.0)] {
        h.state_mut().times.clear();
        for _ in 0..90 {
            wheel(&mut h, vec2(0.0, delta), CMD);
            h.step();
        }
        let times = &mut h.state_mut().times;
        times.sort_by(f32::total_cmp);
        println!("{what}: half {:.2} ms, 90% {:.2}, longest {:.2}", times[45], times[81], times[89]);
        assert!(times[81] < 4.0, "{what}: {} ms", times[81]);
        let end = zoom(&h);
        assert!(0.5 < end && end < 3.0, "it was zooming all the time, not at {end}");
    }
}
