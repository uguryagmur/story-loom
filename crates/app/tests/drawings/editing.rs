//! The collection with its sections, and the keys.

use super::*;
use eframe::egui::accesskit::Toggled;
use egui_kittest::kittest::NodeT;
use storyloom::views::map::drawings;

const AT: Pos2 = pos2(800.0, 380.0);

#[test]
fn a_section_is_one_click_away() {
    let mut h = desk();
    assert!(h.query_by_role_and_label(Role::Button, "Ships and sea creatures 1").is_none());
    click(&mut h, Role::Button, "At sea");
    h.run_steps(60);
    let ship = rect(&h, Role::Button, "Ships and sea creatures 1");
    assert!(ship.top() > 150.0 && ship.bottom() < 760.0, "{ship:?}");
    click(&mut h, Role::Button, "On the way");
    h.run_steps(60);
    let side = rect(&h, Role::Button, "Roads and borders 1").width() - 10.0;
    for n in 1..=10 {
        assert!(
            drawings::is_ready(&h.ctx, &format!("way-{n}"), side, None),
            "{n} is made once it is in sight"
        );
    }
    click(&mut h, Role::Button, "Water");
    h.run_steps(60);
    assert!(h.query_by_role_and_label(Role::Button, "Seas and oceans 1").is_some());
    assert!(h.query_by_role_and_label(Role::Button, "Ships and sea creatures 1").is_none());
}

#[test]
fn related_words_find_a_drawing() {
    let mut h = desk();
    search(&mut h, "pirate");
    assert!(h.query_by_role_and_label(Role::Button, "Ships and sea creatures 1").is_some());
    assert!(h.query_by_role_and_label(Role::Button, "Seas and oceans 1").is_none());
    assert!(
        h.query_by_role_and_label(Role::Button, "Water").is_none(),
        "only sections with something in them"
    );
    search(&mut h, "xyz");
    assert!(h.query_by_label("Nothing here has that name.").is_some());
}

#[test]
fn what_was_used_last_is_at_the_top() {
    let mut h = desk();
    assert!(h.query_by_label("Recently used").is_none());
    put(&mut h, "Ships and sea creatures 2", AT);
    h.get_by_role_and_label(Role::SearchInput, "Search drawings").click();
    h.run_steps(2);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.key_press(Key::Backspace);
    h.run_steps(4);
    put(&mut h, "Ships and sea creatures 2", AT + vec2(100.0, 0.0));
    assert_eq!(map(&h).pieces.len(), 2);
    assert!(rect(&h, Role::Button, "Ships and sea creatures 2").top() < 370.0);
}

#[test]
fn arrows_move_it_and_a_run_of_them_is_one_step() {
    let mut h = desk();
    put(&mut h, "Islands 3", AT);
    let first = only(&h);
    for _ in 0..4 {
        h.key_press(Key::ArrowRight);
        h.run_steps(1);
    }
    let near = only(&h);
    assert!(near.pos[0] > first.pos[0] && near.pos[1] == first.pos[1]);
    h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
    h.run_steps(2);
    let far = only(&h);
    assert!(far.pos[1] - near.pos[1] > near.pos[0] - first.pos[0], "farther with Shift");
    click(&mut h, Role::Button, "Undo");
    assert_eq!(only(&h), first);
}

#[test]
fn it_is_copied_with_the_keyboard_and_with_alt() {
    let mut h = desk();
    put(&mut h, "Islands 3", AT);
    let first = only(&h);
    h.key_press_modifiers(Modifiers::COMMAND, Key::D);
    h.run_steps(4);
    assert_eq!(map(&h).pieces.len(), 2);
    click(&mut h, Role::Button, "Undo");

    h.event(Event::ModifiersChanged(Modifiers::ALT));
    mouse(&mut h, AT, true, Modifiers::ALT);
    for i in 1..=5 {
        h.event(Event::PointerMoved(AT + vec2(30.0, 10.0) * i as f32));
        h.run_steps(1);
    }
    mouse(&mut h, AT + vec2(150.0, 50.0), false, Modifiers::ALT);
    h.event(Event::ModifiersChanged(Modifiers::NONE));
    h.run_steps(6);
    let pieces = &map(&h).pieces;
    assert_eq!((pieces.len(), &pieces[0]), (2, &first), "the first stays where it is");
    assert!(pieces[1].pos[0] > first.pos[0] + 0.05);
    let chosen = h.get_all_by_role_and_label(Role::Image, "Islands 3");
    let chosen: Vec<_> = chosen.map(|n| n.accesskit_node().toggled() == Some(Toggled::True)).collect();
    assert_eq!(chosen, [false, true], "the copy is selected");
    click(&mut h, Role::Button, "Undo");
    assert_eq!(only(&h), first);
}
