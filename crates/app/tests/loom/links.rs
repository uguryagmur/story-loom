//! The layer "links" of the loom.

use super::{
    common::*,
    plotlines::{THEMES, added_time, button, canvas, pull, right_click, save, undo, zoom_in},
};
use eframe::egui::{Event, Key, PointerButton, Pos2, Vec2, pos2, vec2};
use egui_kittest::kittest::Queryable;
use loom_core::{Book, Link, LinkId, NodeId};
use storyloom::{sample, theme::ThemeKind, views::loom::layer::Target};

/// The loom with this layer alone.
fn open_at(book: Book, size: Vec2) -> Ui {
    open_with(only(&["links"]), book, size)
}
fn open(book: Book) -> Ui {
    open_at(book, vec2(1280.0, 800.0))
}
/// The dot of a scene, on the line at the foot of the layer.
fn dot(h: &mut Ui, scene: NodeId) -> Pos2 {
    let x = at(h, Target::Node(scene)).x;
    let strip = h.get_by_label("Cause and effect").rect().center().y + 15.0;
    pos2(x, strip + if book(h).links.is_empty() { 38.0 } else { 101.0 })
}
fn ends(h: &mut Ui) -> Vec<(NodeId, NodeId)> {
    book(h).links.iter().map(|l| (l.from, l.to)).collect()
}
fn add(b: &mut Book, from: usize, to: usize, note: &str) -> LinkId {
    let (id, s) = (b.new_id(), b.scenes());
    b.links.push(Link { id, from: s[from], to: s[to], note: note.into() });
    id
}
/// Only this layer and the books, so that all of it is on the screen.
fn alone(h: &mut Ui) {
    for id in ["notes", "plotlines", "characters", "places", "rhythm"] {
        app(h).prefs.loom.hidden.insert(id.into());
    }
    h.run_steps(5);
}

#[test]
fn dragging_from_dot_to_dot_links_two_scenes() {
    let mut b = sample::series();
    b.links.clear();
    let mut h = open(b);
    alone(&mut h);
    assert!(sees(&h, "Cause and effect"));
    let s = book(&mut h).scenes();
    let way = [s[12], s[40]].map(|s| dot(&mut h, s));
    pull(&mut h, &way);
    assert!(ends(&mut h).is_empty(), "nothing changes while dragging");
    h.key_press(Key::Escape);
    h.run_steps(3);
    button(&mut h, way[1], PointerButton::Primary, false);
    assert!(ends(&mut h).is_empty(), "Escape gives up");

    pull(&mut h, &way);
    button(&mut h, way[1], PointerButton::Primary, false);
    h.run_steps(20);
    assert_eq!(ends(&mut h), [(s[12], s[40])]);
    assert!(h.query_by_label("Close").is_some(), "the new link is selected");
    undo(&mut h);
    assert!(ends(&mut h).is_empty(), "one undo");
}

#[test]
fn an_arch_is_selected_by_a_click_and_removed_by_its_menu() {
    let mut h = open(sample::series());
    alone(&mut h);
    let (id, count) = (book(&mut h).links[1].id, book(&mut h).links.len());
    let top = at(&mut h, Target::Link(id));
    h.event(Event::PointerMoved(top));
    h.run_steps(60);
    assert!(sees(&h, "An offer"), "the card names both scenes");
    click_at(&mut h, top);
    assert!(h.query_by_label("Close").is_some());
    h.key_press(Key::Escape);
    h.run_steps(30);
    let top = at(&mut h, Target::Link(id));
    right_click(&mut h, top);
    assert!(!sees(&h, "happens before its cause"));
    click(&mut h, "Delete link");
    assert!(book(&mut h).links.iter().all(|l| l.id != id));
    undo(&mut h);
    assert_eq!(book(&mut h).links.len(), count);
}

#[test]
fn an_effect_before_its_cause_is_explained_and_turned_around() {
    let mut b = sample::series();
    let id = add(&mut b, 48, 20, "");
    let s = b.scenes();
    let mut h = open(b);
    alone(&mut h);
    click(&mut h, "1 out of order");
    assert!(h.query_by_label("Close").is_some(), "leads to the link");
    let top = at(&mut h, Target::Link(id));
    right_click(&mut h, top);
    assert!(sees(&h, "The effect happens before its cause."));
    // The panel offers it, too; the menu is on top.
    h.query_all_by_label("Turn around").last().unwrap().click();
    h.run_steps(10);
    assert!(ends(&mut h).contains(&(s[20], s[48])));
    assert!(!sees(&h, "out of order"));
}

#[test]
fn links_of_books_that_are_switched_off_wait() {
    let mut h = open(sample::series());
    alone(&mut h);
    let across = book(&mut h).links[1].id;
    let inside = book(&mut h).links[3].id;
    click(&mut h, "The Salt Road");
    click(&mut h, "The Drowned Map");
    assert!(app(&mut h).views.loom.find(Target::Link(across)).is_some());
    click(&mut h, "The Salt Road");
    assert!(app(&mut h).views.loom.find(Target::Link(across)).is_none(), "its cause is not shown");
    assert!(app(&mut h).views.loom.find(Target::Link(inside)).is_some());
    let gone = book(&mut h).scenes()[23];
    let count = book(&mut h).links.len();
    book(&mut h).trash_node(gone);
    h.run_steps(5);
    assert_eq!(book(&mut h).links.len(), count, "kept until the trash is emptied");
}

#[test]
fn the_same_link_is_not_made_twice() {
    let mut h = open(sample::series());
    alone(&mut h);
    let (before, (from, to)) = (book(&mut h).clone(), ends(&mut h)[3]);
    let way = [from, to].map(|s| dot(&mut h, s));
    pull(&mut h, &way);
    button(&mut h, way[1], PointerButton::Primary, false);
    h.run_steps(20);
    assert!(*book(&mut h) == before);
    assert!(h.query_by_label("Close").is_some(), "but the one that is there is shown");
}

#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_links() {
    assert!(added_time("links") < 1.0);
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_links() {
    let series = |theme, name: &str| {
        let mut b = sample::series();
        add(&mut b, 47, 39, "The auction list");
        let mut h = canvas(b, vec2(1280.0, 800.0), theme);
        alone(&mut h);
        h.event(Event::PointerMoved(pos2(5.0, 5.0)));
        save(&mut h, &format!("links-fit-{name}"));
        let id = book(&mut h).links[2].id;
        let top = at(&mut h, Target::Link(id));
        h.event(Event::PointerMoved(top));
        h.run_steps(3);
        save(&mut h, &format!("links-hover-{name}"));
        let s = book(&mut h).scenes();
        let way = [s[12], s[27]].map(|s| dot(&mut h, s));
        pull(&mut h, &[way[0], way[1] - vec2(0.0, 40.0)]);
        save(&mut h, &format!("links-pull-{name}"));
        h.key_press(Key::Escape);
        h.run_steps(3);
        button(&mut h, way[1], PointerButton::Primary, false);
        let wrong = book(&mut h).links.last().unwrap().id;
        let top = at(&mut h, Target::Link(wrong));
        right_click(&mut h, top);
        save(&mut h, &format!("links-menu-{name}"));
        h.key_press(Key::Escape);
        h.run_steps(5);
        zoom_in(&mut h, 4);
        save(&mut h, &format!("links-titles-{name}"));
    };
    let far = |theme, name: &str| {
        let mut h = canvas(huge(), vec2(1440.0, 900.0), theme);
        alone(&mut h);
        save(&mut h, &format!("links-huge-{name}"));
        zoom_in(&mut h, 4);
        save(&mut h, &format!("links-huge-closer-{name}"));
    };
    std::thread::scope(|s| {
        for (theme, name) in THEMES {
            s.spawn(move || series(theme, name));
            s.spawn(move || far(theme, name));
        }
        s.spawn(|| {
            let mut h = canvas(sample::series(), vec2(820.0, 560.0), ThemeKind::Light);
            alone(&mut h);
            save(&mut h, "links-small");
        });
    });
}
