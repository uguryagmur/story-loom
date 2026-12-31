//! What a novelist who has never seen the loom tries in her first minute, done as she would:
//! by what she can read on the screen.

use super::{common::*, screen::undo};
use eframe::egui::{Event, Modifiers, PointerButton, Pos2, pos2, vec2};
use egui_kittest::kittest::Queryable;
use loom_core::{Book, story::ThreadId};
use storyloom::{cx::View, sample, views::loom::layer::Target};

fn right_click(h: &mut Ui, pos: Pos2) {
    h.event(Event::PointerMoved(pos));
    h.step();
    for pressed in [true, false] {
        let (button, modifiers) = (PointerButton::Secondary, Modifiers::NONE);
        h.event(Event::PointerButton { pos, button, pressed, modifiers });
        h.step();
    }
    h.run_steps(5);
}

#[test]
fn only_book_two() {
    let mut h = open(sample::series());
    let volumes = book(&mut h).volumes().to_vec();
    click(&mut h, "The Drowned Map");
    let bar = app(&mut h).views.loom.find(Target::Node(volumes[1])).unwrap();
    assert!(bar.width() > 900.0, "it fills the window: {bar}");
    click(&mut h, "Show all books: 2 books hidden");
    assert!(app(&mut h).views.loom.find(Target::Node(volumes[0])).is_some());
}

#[test]
fn follow_one_character() {
    let mut h = open(sample::series());
    click(&mut h, "Suna Tuna");
    assert!(sees(&h, "21 scenes in 3 books"), "the panel tells about her");
    assert!(sees(&h, "Away for 6 scenes"));
    let foot = h.get_by_label("Overview").rect().top();
    assert!(h.get_by_label("Places").rect().top() < foot, "all of the weave came up with her thread");
    click(&mut h, "Let go: Suna Tuna · 21 scenes");
    assert!(!sees(&h, "21 scenes in 3 books"));
}

#[test]
fn see_where_a_plotline_rests_too_long() {
    let mut h = open(sample::series());
    let line = book(&mut h).plotlines.iter().find(|(_, p)| p.name == "The sisters");
    let line = *line.unwrap().0;
    let sisters = Target::Thread(ThreadId::Plotline(line));
    let mine = |b: &Book| {
        let happens = b.story_order().iter().enumerate();
        let mine = happens.filter(|(_, s)| b.node(**s).plotlines.contains(&line));
        mine.map(|(i, s)| (i, *s)).collect::<Vec<_>>()
    };
    let before = mine(book(&mut h));
    let longest = before.windows(2).max_by_key(|w| w[1].0 - w[0].0).unwrap().to_vec();
    assert_eq!(longest[1].0 - longest[0].0 - 1, 12);
    // On the first screen it says "rests for 12 scenes" there. She clicks on that.
    let (from, to) = (at(&mut h, Target::Node(longest[0].1)), at(&mut h, Target::Node(longest[1].1)));
    let y = at(&mut h, sisters).y;
    click_at(&mut h, pos2((from.x + to.x) / 2.0, y - 7.0));
    assert!(sees(&h, "Away for 12 scenes"), "the panel says after which scene");
    assert_eq!(mine(book(&mut h)), before, "it was no click on a free place of the lane");
}

#[test]
fn an_important_note_at_a_place() {
    let mut h = open(sample::series());
    let (scene, before) = (book(&mut h).scenes()[23], book(&mut h).notes.len());
    // Where the scene is, not where notes are; and the layer for notes may even be off.
    click(&mut h, "Layer: Notes");
    let pos = at(&mut h, Target::Node(scene));
    right_click(&mut h, pos);
    click(&mut h, "New note here");
    h.event(Event::Text("Suna knows".into()));
    h.run_steps(3);
    click(&mut h, "Important");
    let note = book(&mut h).notes.values().next_back().unwrap().clone();
    assert_eq!((note.title.as_str(), note.important), ("Suna knows", true));
    assert_eq!((note.span.from, note.span.until), (Some(scene), Some(scene)));
    assert_eq!(book(&mut h).notes.len(), before + 1);
    assert!(app(&mut h).prefs.loom.hidden.is_empty(), "the notes are there again");
    click(&mut h, "Done");
    undo(&mut h);
    undo(&mut h);
    assert_eq!(book(&mut h).notes.len(), before);
}

#[test]
fn a_note_from_the_panel_of_a_scene() {
    let mut h = open(sample::series());
    let scene = book(&mut h).scenes()[23];
    let pos = at(&mut h, Target::Node(scene));
    click_at(&mut h, pos);
    h.get_by_label("New note here").click_accesskit();
    h.run_steps(30);
    h.event(Event::Text("Işık".into()));
    h.run_steps(3);
    let note = book(&mut h).notes.values().next_back().unwrap().clone();
    assert_eq!((note.title.as_str(), note.span.from), ("Işık", Some(scene)));
}

#[test]
fn jump_into_a_scene_to_write() {
    for by_menu in [true, false] {
        let mut h = open_at(sample::series(), vec2(820.0, 560.0));
        let scene = book(&mut h).scenes()[12];
        let pos = at(&mut h, Target::Node(scene));
        if by_menu {
            right_click(&mut h, pos);
        } else {
            click_at(&mut h, pos);
        }
        click(&mut h, "Open in the editor");
        let nav = &app(&mut h).session.as_ref().unwrap().nav;
        assert_eq!((nav.view, nav.node), (View::Write, Some(scene)));
    }
}
