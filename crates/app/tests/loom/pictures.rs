//! Pictures of the loom in all themes, to be looked at after a change: target/shots/loom-*.png.

use super::{common::*, screen::*};
use eframe::egui::{Event, Modifiers, PointerButton, Vec2, vec2};
use egui_kittest::kittest::Queryable;
use loom_core::{Book, Language, SheetId, story::ThreadId};
use storyloom::{sample, views::loom::layer::Target};

const NORMAL: Vec2 = vec2(1280.0, 800.0);
const SMALL: Vec2 = vec2(820.0, 560.0);

fn zoom(h: &mut Ui, times: usize) {
    (0..times).for_each(|_| click(h, "Zoom in"));
}
fn select(h: &mut Ui, nth: usize) {
    let scene = book(h).scenes()[nth];
    go(h, scene);
}
fn person(h: &mut Ui, nth: usize) -> SheetId {
    *book(h).sheets.keys().nth(nth).unwrap()
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_the_first_look() {
    shoot("first", &sample::series(), NORMAL, |_| {});
    shoot("first-huge", &huge(), NORMAL, |_| {});
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_small_windows() {
    shoot("small", &sample::series(), SMALL, |h| select(h, 30));
    shoot("small-fit", &sample::series(), SMALL, |_| {});
    shoot("small-huge", &huge(), SMALL, |h| {
        zoom(h, 2);
        click(h, "Layer: Notes");
    });
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_short_books() {
    shoot("short", &sample::book(), NORMAL, |_| {});
    let new = Book::new("Tuz", "", Language::Turkish);
    shoot("new", &new, NORMAL, |_| {});
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_what_is_selected() {
    let series = sample::series();
    shoot("book", &series, NORMAL, |h| {
        let volume = book(h).volumes()[1];
        let pos = at(h, Target::Node(volume));
        click_at(h, pos);
    });
    shoot("person", &series, NORMAL, |h| {
        let who = person(h, 1);
        let pos = at(h, Target::Thread(ThreadId::Character(who)));
        click_at(h, pos);
    });
    shoot("card", &series, NORMAL, |h| {
        app(h).session.as_mut().unwrap().nav.playhead.at = Some(14);
        let scene = book(h).scenes()[23];
        hover(h, Target::Node(scene));
    });
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_from_near() {
    shoot("near", &sample::series(), NORMAL, |h| {
        zoom(h, 4);
        select(h, 23);
    });
    shoot("near-huge", &huge(), NORMAL, |h| zoom(h, 5));
    shoot("middle-huge", &huge(), NORMAL, |h| zoom(h, 3));
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_folded_layers() {
    let series = sample::series();
    let fold = |h: &mut Ui, names: &[&str]| names.iter().for_each(|name| click(h, name));
    shoot("folded", &series, NORMAL, |h| fold(h, &["Notes", "Plotlines"]));
    shoot("all-folded", &series, NORMAL, |h| {
        fold(h, &["Notes", "Plotlines", "Places", "Cause and effect", "Rhythm"])
    });
    shoot("carried", &series, NORMAL, |h| {
        let from = h.get_by_label("Characters").rect().left_center() + vec2(60.0, 0.0);
        h.event(Event::PointerMoved(from));
        h.step();
        let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
        h.event(Event::PointerButton { pos: from, button, pressed: true, modifiers });
        h.step();
        for i in 1..12 {
            h.event(Event::PointerMoved(from - vec2(0.0, i as f32 * 4.0)));
            h.step();
        }
    });
}
