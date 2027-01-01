//! Names of drawings, places of the story, and when something is on the map.

use super::*;
use loom_core::{NodeId, NodeKind, PinTarget, SheetKind};

const AT: Pos2 = pos2(800.0, 380.0);

fn session(h: &mut Ui) -> &mut Session {
    h.state_mut().as_mut().unwrap().session.as_mut().unwrap()
}
fn book(h: &mut Ui) -> &mut Book {
    &mut session(h).book
}
fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(2);
    h.key_press(Key::Enter);
    h.run_steps(8);
}
fn menu(h: &mut Ui, at: Pos2, label: &str) {
    h.event(Event::PointerMoved(at));
    for pressed in [true, false] {
        let (button, modifiers) = (PointerButton::Secondary, Modifiers::NONE);
        h.event(Event::PointerButton { pos: at, button, pressed, modifiers });
        h.run_steps(4);
    }
    click(h, Role::MenuItem, label);
}
/// A sheet with five scenes and an island on it.
fn island() -> (Ui, Vec<NodeId>) {
    let mut b = Book::new("Salt", "", Language::EnglishUs);
    let chapter = b.children(b.first())[0];
    let first = b.scenes()[0];
    b.node_mut(first).title = "Scene 1 at sea".into();
    for i in 1..5 {
        b.add_node(chapter, i, NodeKind::Scene, &format!("Scene {} at sea", i + 1)).unwrap();
    }
    let scenes = b.scenes();
    let mut h = open_as(b, vec2(1280.0, 800.0), ThemeKind::Light, false);
    click(&mut h, Role::Button, "Draw a map");
    put(&mut h, "Islands 3", AT);
    (h, scenes)
}
fn seen(h: &Ui, label: &str) -> bool {
    h.query_by_role_and_label(Role::Image, label).is_some()
}

#[test]
fn a_double_click_asks_for_the_name_and_it_stands_on_the_map() {
    let mut h = desk();
    put(&mut h, "Islands 3", AT);
    for _ in 0..2 {
        mouse(&mut h, AT, true, Modifiers::NONE);
        mouse(&mut h, AT, false, Modifiers::NONE);
    }
    h.run_steps(6);
    write(&mut h, "Kızılada");
    assert_eq!(only(&h).name, "Kızılada");
    assert!(seen(&h, "Islands 3: Kızılada"));
    click(&mut h, Role::RadioButton, "Pins");
    assert!(seen(&h, "Islands 3: Kızılada"), "also without the collection");
    click(&mut h, Role::Button, "Undo");
    assert_eq!(only(&h).name, "", "one step");
}

#[test]
fn the_button_and_the_menu_ask_for_the_name_too() {
    let mut h = desk();
    put(&mut h, "Islands 3", AT);
    click(&mut h, Role::Button, "Name…");
    write(&mut h, "Tuzla");
    menu(&mut h, AT, "Name…");
    click(&mut h, Role::Button, "Cancel");
    assert_eq!(only(&h).name, "Tuzla");
    menu(&mut h, AT, "Name…");
    h.key_press(Key::Backspace);
    h.run_steps(2);
    h.key_press(Key::Enter);
    h.run_steps(6);
    assert_eq!(only(&h).name, "", "a name can go again, and the drawing stays");
}

#[test]
fn a_drawing_becomes_a_place_of_the_story_in_one_step() {
    let mut h = desk();
    put(&mut h, "Islands 3", AT);
    menu(&mut h, AT, "Make it a place of the story");
    write(&mut h, "Kızılada");
    let b = book(&mut h);
    let (id, sheet) = b.sheets.iter().next().unwrap();
    assert_eq!((sheet.name.as_str(), sheet.kind), ("Kızılada", SheetKind::Place));
    let (piece, pin) = (&b.maps[0].pieces[0], &b.maps[0].pins[0]);
    assert_eq!((piece.name.as_str(), pin.target), ("Kızılada", PinTarget::Place(*id)));
    assert!((pin.pos[0] - piece.pos[0]).abs() < 0.01 && pin.pos[1] > piece.pos[1]);
    click(&mut h, Role::Button, "Undo");
    let b = book(&mut h);
    assert!(b.sheets.is_empty() && b.maps[0].pins.is_empty() && b.maps[0].pieces[0].name.is_empty());
}

#[test]
fn a_place_that_is_known_is_pinned_and_not_made_twice() {
    let mut h = desk();
    put(&mut h, "Islands 3", AT);
    let known = book(&mut h).add_sheet(SheetKind::Place, "KIZILADA");
    book(&mut h).language = Language::Turkish;
    book(&mut h).maps[0].pieces[0].name = "Kızılada".into();
    h.run_steps(4);
    menu(&mut h, AT, "Make it a place of the story");
    let b = book(&mut h);
    assert_eq!((b.sheets.len(), b.maps[0].pins[0].target), (1, PinTarget::Place(known)));
}

/// The scene one is at, as if one had clicked it on the timeline.
fn go_to(h: &mut Ui, step: Option<usize>) {
    session(h).nav.playhead.at = step;
    h.run_steps(60);
}

#[test]
fn an_army_comes_with_one_scene_and_goes_with_another() {
    let (mut h, scenes) = island();
    menu(&mut h, AT, "Appears with a scene…");
    click(&mut h, Role::MenuItem, "Scene 2 at sea");
    menu(&mut h, AT, "Vanishes with a scene…");
    h.event(Event::Text("4 at".into()));
    h.run_steps(3);
    h.key_press(Key::Enter);
    h.run_steps(6);
    let piece = only(&h);
    assert_eq!((piece.from, piece.until), (Some(scenes[1]), Some(scenes[3])));
    assert!(h.query_by_label("From scene 2 · Scene 2 at sea to scene 4 · Scene 4 at sea").is_some());

    // A name makes it known to everybody, also without the collection.
    book(&mut h).maps[0].pieces[0].name = "Ordu".into();
    click(&mut h, Role::RadioButton, "Pins");
    for (step, there) in [(None, true), (Some(0), false), (Some(1), true), (Some(2), true), (Some(3), false)]
    {
        go_to(&mut h, step);
        assert_eq!(seen(&h, "Islands 3: Ordu"), there, "{step:?}");
    }
    click(&mut h, Role::RadioButton, "Draw");
    assert!(seen(&h, "Islands 3: Ordu"), "pale, to change it");
    menu(&mut h, AT, "Always there");
    let piece = only(&h);
    assert_eq!((piece.from, piece.until), (None, None));
    click(&mut h, Role::Button, "Undo");
    assert_eq!(only(&h).until, Some(scenes[3]), "one step");
}

#[test]
fn instead_of_a_deleted_scene_the_next_one_counts() {
    let (mut h, scenes) = island();
    let b = book(&mut h);
    b.maps[0].pieces[0].name = "Ordu".into();
    (b.maps[0].pieces[0].from, b.maps[0].pieces[0].until) = (Some(scenes[2]), Some(scenes[4]));
    *session_revision(&mut h) += 1;
    click(&mut h, Role::RadioButton, "Pins");
    go_to(&mut h, Some(0));
    assert!(!seen(&h, "Islands 3: Ordu"));
    book(&mut h).trash_node(scenes[2]);
    *session_revision(&mut h) += 1;
    h.run_steps(10);
    assert!(!seen(&h, "Islands 3: Ordu"), "the scene is in the trash, its successor has not come yet");
    go_to(&mut h, Some(2));
    assert!(seen(&h, "Islands 3: Ordu"));
    assert_eq!(only(&h).from, Some(scenes[2]), "it waits for the scene to come back");
    book(&mut h).empty_trash();
    *session_revision(&mut h) += 1;
    h.run_steps(4);
    assert_eq!((only(&h).from, only(&h).until), (Some(scenes[3]), Some(scenes[4])));
}

#[test]
fn keys_for_a_dialog_do_not_reach_the_drawing_behind_it() {
    let (mut h, _) = island();
    mouse(&mut h, AT, true, Modifiers::NONE);
    mouse(&mut h, AT, false, Modifiers::NONE);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Slash);
    h.run_steps(10);
    h.key_press(Key::Delete);
    h.run_steps(4);
    assert_eq!(book(&mut h).maps[0].pieces.len(), 1);
}

#[test]
fn what_changes_nothing_is_no_step_of_undo() {
    let (mut h, _) = island();
    let before = session(&mut h).history.undo_label();
    menu(&mut h, AT, "Above all others");
    menu(&mut h, AT, "Below all others");
    assert_eq!(session(&mut h).history.undo_label(), before);
}
fn session_revision(h: &mut Ui) -> &mut u64 {
    &mut session(h).revision
}
