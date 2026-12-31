//! The layer "rhythm" of the loom.

use super::common::*;
use eframe::egui::{Key, pos2, vec2};
use loom_core::{SheetId, story::ThreadId};
use storyloom::{sample, views::loom::layer::Target};

/// Only this layer, so that all of it is in the window.
fn alone(h: &mut Ui) {
    for layer in ["Notes", "Plotlines", "Characters", "Places", "Cause and effect"] {
        click(h, &format!("Layer: {layer}"));
    }
}
fn voice(h: &mut Ui, name: &str) -> Target {
    let id: SheetId = *book(h).sheets.iter().find(|s| s.1.name == name).unwrap().0;
    Target::Thread(ThreadId::Character(id))
}

#[test]
fn the_voices_are_listed_and_can_be_selected() {
    let mut h = open(sample::series());
    alone(&mut h);
    let ela = voice(&mut h, "Ela Tuna");
    let pos = at(&mut h, ela);
    click_at(&mut h, pos);
    assert!(sees(&h, "Let go: Ela Tuna"));
    // Someone who tells little is behind the button.
    let osman = voice(&mut h, "Old Osman");
    assert!(app(&mut h).views.loom.find(osman).is_none());
    press(&mut h, Key::Escape);
    click(&mut h, "Show all 12");
    assert!(app(&mut h).views.loom.find(osman).is_some());
    click(&mut h, "Show fewer");
    assert!(app(&mut h).views.loom.find(osman).is_none());
}

#[test]
fn a_bar_is_a_scene() {
    let mut h = open(sample::series());
    alone(&mut h);
    let scene = book(&mut h).story_order()[12];
    let ela = voice(&mut h, "Ela Tuna");
    // The bars stand above the first voice.
    let pos = pos2(at(&mut h, Target::Node(scene)).x, at(&mut h, ela).y - 30.0);
    click_at(&mut h, pos);
    assert_eq!(selected(&mut h), Some(scene));
}

#[test]
fn colours_can_mean_something_else() {
    let mut h = open(sample::series());
    alone(&mut h);
    let ela = voice(&mut h, "Ela Tuna");
    click(&mut h, "Status");
    assert!(app(&mut h).views.loom.find(ela).is_none(), "voices only belong to who tells it");
    click(&mut h, "Who tells it");
    assert!(app(&mut h).views.loom.find(ela).is_some());
}

#[test]
fn without_words_and_voices_there_is_nothing_to_hit() {
    let mut b = sample::series();
    for id in b.scenes() {
        let n = b.node_mut(id);
        (n.text, n.pov) = Default::default();
    }
    let mut h = open(b);
    alone(&mut h);
    let ela = voice(&mut h, "Ela Tuna");
    assert!(app(&mut h).views.loom.find(ela).is_none());
    click_at(&mut h, pos2(700.0, 305.0));
    assert!(!sees(&h, "Let go"));
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_the_rhythm() {
    let size = vec2(1280.0, 640.0);
    shoot("rhythm", &sample::series(), size, alone);
    shoot("rhythm-voice", &sample::series(), size, |h| {
        alone(h);
        let ela = voice(h, "Suna Tuna");
        let pos = at(h, ela);
        click_at(h, pos);
    });
    let mut varied = huge();
    for (i, id) in varied.scenes().into_iter().enumerate() {
        let words = 60.0 * (1.2 + (i as f32 / 90.0).sin() + 0.5 * (i as f32 / 17.0).sin()).max(0.1);
        varied.node_mut(id).text = "söz ".repeat(words as usize).trim_end().into();
    }
    shoot("rhythm-huge", &varied, size, alone);
    shoot("rhythm-huge-near", &varied, size, |h| {
        alone(h);
        (0..4).for_each(|_| click(h, "Zoom in"));
    });
}
