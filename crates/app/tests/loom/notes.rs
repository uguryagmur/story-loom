//! The layer "notes" of the loom.

use super::{
    common::{Ui, app, at, book, click, click_at, sees},
    places::*,
};
use eframe::egui::{Event, Key, PointerButton, Pos2, pos2, vec2};
use egui_kittest::kittest::Queryable;
use loom_core::{Book, NodeId, Span, StoryNote, StoryNoteId, moment::Order};
use storyloom::{sample, views::loom::layer::Target};

/// With the scenes as read, so that they can be counted.
fn open(book: Book) -> Ui {
    let mut h =
        super::common::open_with(super::common::only(&["notes"]), book, eframe::egui::vec2(1280.0, 800.0));
    app(&mut h).session.as_mut().unwrap().nav.playhead.order = Order::Reading;
    h.run_steps(3);
    h
}
fn note(h: &mut Ui, title: &str) -> StoryNoteId {
    *book(h).notes.iter().find(|(_, n)| n.title == title).unwrap_or_else(|| panic!("no note {title}")).0
}
fn rect(h: &mut Ui, id: StoryNoteId) -> eframe::egui::Rect {
    app(h).views.loom.find(Target::Note(id)).unwrap()
}
fn span(h: &mut Ui, id: StoryNoteId) -> (Option<usize>, Option<usize>) {
    let b = book(h);
    let (scenes, span) = (b.scenes(), b.notes[&id].span);
    let at = |s: Option<NodeId>| s.and_then(|s| scenes.iter().position(|x| *x == s));
    (at(span.from), at(span.until))
}
fn double_click(h: &mut Ui, pos: Pos2) {
    h.event(Event::PointerMoved(pos));
    h.step();
    for pressed in [true, false, true, false] {
        button(h, pos, PointerButton::Primary, pressed);
    }
    h.run_steps(8);
}
fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(3);
}
/// A free spot below the notes, at a scene.
fn below(h: &mut Ui, scene: usize) -> Pos2 {
    let scene = book(h).scenes()[scene];
    let x = at(h, Target::Node(scene)).x;
    let ids: Vec<_> = book(h).notes.keys().copied().collect();
    let bottom = ids.into_iter().map(|id| rect(h, id).bottom()).fold(0.0, f32::max);
    pos2(x, bottom + 8.0)
}
fn empty() -> Book {
    let mut b = sample::series();
    b.notes.clear();
    b
}
fn add(b: &mut Book, from: usize, until: usize, title: &str) -> StoryNoteId {
    let (id, scenes) = (b.new_id(), b.scenes());
    let span = Span { from: Some(scenes[from]), until: Some(scenes[until]) };
    b.notes.insert(id, StoryNote { title: title.into(), span, ..StoryNote::default() });
    id
}

#[test]
fn a_double_click_makes_a_note_and_one_undo_takes_it_back() {
    let mut h = open(sample::series());
    let pos = below(&mut h, 23);
    double_click(&mut h, pos);
    assert!(sees(&h, "Until the end") || sees(&h, "Done"), "the window is open");
    write(&mut h, "Işık");
    write(&mut h, " söner");
    h.key_press(Key::Tab);
    h.run_steps(3);
    write(&mut h, "Only here.");
    let id = note(&mut h, "Işık söner");
    assert_eq!(book(&mut h).notes[&id].text, "Only here.");
    assert_eq!(span(&mut h, id), (Some(23), Some(23)));
    h.run(); // and nothing keeps on moving
    h.key_press(Key::Escape);
    h.run_steps(5);
    assert!(!sees(&h, "Done"), "Escape closes the window");
    h.run();
    undo(&mut h);
    assert_eq!(book(&mut h).notes.len(), 7);
}

#[test]
fn a_note_without_a_word_leaves_no_trace() {
    let mut h = open(empty());
    assert!(book(&mut h).notes.is_empty());
    let first = book(&mut h).scenes()[10];
    let ruler = at(&mut h, Target::Node(first));
    // The layer without notes is the first one below the ruler.
    double_click(&mut h, ruler + vec2(0.0, 70.0));
    assert!(sees(&h, "Done"));
    click_at(&mut h, pos2(700.0, 700.0));
    assert!(!sees(&h, "Done"), "a click outside closes the window");
    assert!(book(&mut h).notes.is_empty());
    assert!(app(&mut h).session.as_ref().unwrap().history.undo_label().is_none());
}

#[test]
fn the_window_changes_everything_about_a_note() {
    let mut h = open(sample::series());
    let id = note(&mut h, "Winter");
    let pos = at(&mut h, Target::Note(id));
    right_click(&mut h, pos);
    click(&mut h, "Edit note");
    click(&mut h, "Important");
    click(&mut h, "Colour 3");
    assert!(book(&mut h).notes[&id].important);
    assert_eq!(book(&mut h).notes[&id].color, loom_core::Rgb::nth(2));
    click(&mut h, "Last scene");
    click(&mut h, "Until the end");
    assert_eq!(span(&mut h, id), (Some(12), None));
    click(&mut h, "First scene");
    write(&mut h, "lot 41");
    h.key_press(Key::Enter);
    h.run_steps(5);
    assert_eq!(span(&mut h, id), (Some(45), None));
    click(&mut h, "Last scene");
    write(&mut h, "kerem goes");
    click(&mut h, "Kerem goes down");
    assert_eq!(span(&mut h, id), (Some(24), Some(24)), "it cannot end before it starts");
    click(&mut h, "Last scene");
    h.key_press(Key::Escape);
    h.run_steps(5);
    assert!(sees(&h, "Done"), "Escape goes back from the list first");
    click(&mut h, "Delete note");
    assert!(!book(&mut h).notes.contains_key(&id));
    undo(&mut h);
    assert!(book(&mut h).notes.contains_key(&id));
}

#[test]
fn a_second_click_on_a_note_opens_it() {
    let mut h = open(sample::series());
    let id = note(&mut h, "Suna lies");
    for open in [false, true] {
        let pos = at(&mut h, Target::Note(id));
        click_at(&mut h, pos);
        h.run_steps(40);
        assert_eq!(sees(&h, "Done"), open);
    }
}

#[test]
fn a_note_is_stretched_and_moved_with_the_mouse() {
    let mut h = open(sample::series());
    let id = note(&mut h, "Winter");
    let x = |h: &mut Ui, scene: usize| {
        let scene = book(h).scenes()[scene];
        at(h, Target::Node(scene)).x
    };
    let r = rect(&mut h, id);
    let to = pos2(x(&mut h, 30) + 7.0, r.center().y + 30.0);
    drag(&mut h, r.right_center() - vec2(2.0, 0.0), to);
    assert_eq!(span(&mut h, id), (Some(12), Some(30)));
    undo(&mut h);
    assert_eq!(span(&mut h, id), (Some(12), Some(26)), "one step");
    let to = pos2(x(&mut h, 15) - 7.0, r.center().y);
    drag(&mut h, r.left_center() + vec2(2.0, 0.0), to);
    assert_eq!(span(&mut h, id), (Some(15), Some(26)));
    let r = rect(&mut h, id);
    let width = x(&mut h, 1) - x(&mut h, 0);
    drag(&mut h, r.center(), r.center() - vec2(5.0 * width, 0.0));
    assert_eq!(span(&mut h, id), (Some(10), Some(21)));
    hold(&mut h, r.center(), r.center() + vec2(100.0, 0.0));
    h.key_press(Key::Escape);
    h.run_steps(3);
    assert_eq!(span(&mut h, id), (Some(10), Some(21)));

    let pin = note(&mut h, "Who has the map?");
    let r = rect(&mut h, pin);
    drag(&mut h, r.center(), r.center() + vec2(3.0 * width, 0.0));
    assert_eq!(span(&mut h, pin), (Some(10), Some(10)));
    let r = rect(&mut h, pin);
    drag(&mut h, r.right_center() + vec2(6.0, 0.0), r.center() + vec2(2.4 * width, 0.0));
    assert_eq!(span(&mut h, pin), (Some(10), Some(12)), "a pin becomes a band");
}

#[test]
fn only_important_ones_on_demand() {
    let mut h = open(sample::series());
    let (winter, lies) = (note(&mut h, "Winter"), note(&mut h, "Suna lies"));
    let shown = |h: &mut Ui, id| app(h).views.loom.find(Target::Note(id)).is_some();
    click(&mut h, "Only important");
    assert_eq!((shown(&mut h, winter), shown(&mut h, lies)), (false, true));
    click(&mut h, "Only important");
    assert!(shown(&mut h, winter));
}

#[test]
fn a_new_note_is_about_what_is_selected() {
    let mut h = open(empty());
    let scene = book(&mut h).scenes()[4];
    let chapter = book(&mut h).parent(scene).unwrap();
    let pos = at(&mut h, Target::Node(chapter));
    click_at(&mut h, pos);
    click(&mut h, "New note");
    write(&mut h, "Harbour");
    let id = note(&mut h, "Harbour");
    assert_eq!(span(&mut h, id), (Some(3), Some(5)));
}

#[test]
fn notes_without_room_are_in_a_list() {
    let mut b = empty();
    let ids: Vec<_> = (0..9).map(|i| add(&mut b, 10, 20, &format!("Not {i}"))).collect();
    let mut h = open(b);
    click(&mut h, "3 more notes here");
    click(&mut h, "Not 7");
    assert!(sees(&h, "Done"));
    click(&mut h, "Important");
    assert!(book(&mut h).notes[&ids[7]].important);
}

#[test]
fn a_note_without_its_scenes_covers_nothing_and_can_be_set_anew() {
    let mut b = empty();
    let id = add(&mut b, 5, 8, "Orphan");
    let scenes = b.scenes();
    b.trash_node(scenes[5]);
    let whole = open(b.clone());
    b.trash_node(scenes[8]);
    let (mut whole, mut h) = (whole, open(b.clone()));
    let (three, two) = (rect(&mut whole, id).width(), rect(&mut h, id).width());
    assert!(two < three && two * 1.2 > three / 1.5, "one scene less at each end, never the whole story");

    scenes[6..8].iter().for_each(|s| b.trash_node(*s));
    b.empty_trash();
    let mut h = open(b);
    let pos = at(&mut h, Target::Note(id));
    right_click(&mut h, pos);
    click(&mut h, "Edit note");
    assert!(h.query_by_label_contains("Its scenes were deleted").is_some());
    click(&mut h, "First scene");
    write(&mut h, "kerem goes");
    click(&mut h, "Kerem goes down");
    assert_eq!(span(&mut h, id), (Some(20), Some(20)), "four scenes before it are gone");
    assert!(!sees(&h, "Deleted scene"));
    h.key_press_modifiers(eframe::egui::Modifiers::NONE, Key::Escape);
    h.run_steps(6);
    let pos = at(&mut h, Target::Note(id));
    right_click(&mut h, pos);
    click(&mut h, "Edit note");
    assert!(sees(&h, "Done"));
    click(&mut h, "Delete note");
    assert!(book(&mut h).notes.is_empty());
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_notes() {
    let (wide, small) = (vec2(1280.0, 800.0), vec2(820.0, 560.0));
    let edit = |h: &mut Ui| {
        let id = note(h, "Winter");
        let pos = at(h, Target::Note(id));
        right_click(h, pos);
        click(h, "Edit note");
    };
    pictures("notes-edit", &sample::series(), wide, edit);
    pictures("notes-small", &sample::series(), small, edit);
    pictures("notes-list", &sample::series(), wide, |h| {
        edit(h);
        click(h, "Last scene");
    });
    pictures("notes-selected", &sample::series(), wide, |h| {
        let id = note(h, "Viola changes sides");
        let pos = at(h, Target::Note(id));
        click_at(h, pos);
        h.run_steps(30);
    });
    pictures("notes-drag", &sample::series(), wide, |h| {
        let id = note(h, "Winter");
        let r = rect(h, id);
        hold(h, r.right_center() - vec2(2.0, 0.0), r.right_center() + vec2(130.0, 4.0));
    });
    // Winter goes from scene to scene; one end is deleted, then all it covers.
    let covered = |b: &Book| {
        let span = b.notes.values().find(|n| n.title == "Winter").unwrap().span;
        let at = |id| b.scenes().iter().position(|s| *s == id).unwrap();
        b.scenes()[at(span.from.unwrap())..=at(span.until.unwrap())].to_vec()
    };
    let mut one_end = sample::series();
    let scenes = covered(&one_end);
    one_end.trash_node(scenes[0]);
    pictures("notes-cut", &one_end, wide, edit);
    let mut nothing = sample::series();
    scenes.into_iter().for_each(|s| nothing.trash_node(s));
    pictures("notes-gone", &nothing, wide, edit);
    let mut b = sample::series();
    for i in 0..12 {
        add(&mut b, 14 + i / 3, 20 + i, &format!("Bir düşünce {i}"));
    }
    pictures("notes-crowd", &b, wide, |_| {});
    pictures("notes-empty", &empty(), wide, |h| {
        let scene = book(h).scenes()[10];
        let ruler = at(h, Target::Node(scene));
        h.event(Event::PointerMoved(ruler + vec2(0.0, 70.0)));
        double_click(h, ruler + vec2(0.0, 70.0));
    });
}
