//! The screen with the books, without a certain layer.

use super::common::*;
use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, pos2, vec2};
use egui_kittest::kittest::Queryable;
use loom_core::{NodeId, Status, story::ThreadId};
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

// --- the panel -----------------------------------------------------------------------------

/// Selects something of the manuscript like another view does.
fn go(h: &mut Ui, node: NodeId) {
    app(h).session.as_mut().unwrap().nav.node = Some(node);
    h.run_steps(60);
}
/// Clicks a line of the panel, also if one has to scroll to it.
fn follow(h: &mut Ui, label: &str) {
    h.get_by_label(label).click_accesskit();
    h.run_steps(40);
}
fn undo(h: &mut Ui) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(5);
}

#[test]
fn a_scene_is_changed_in_the_panel() {
    let mut h = open(sample::series());
    let scene = book(&mut h).scenes()[4];
    go(&mut h, scene);
    let field = h.get_by_label("Synopsis");
    field.focus();
    h.run_steps(2);
    h.get_by_label("Synopsis").type_text("Işık söner.");
    h.run_steps(3);
    assert_eq!(book(&mut h).node(scene).synopsis, "Işık söner.");
    // Escape is for the field first, and only then for the selection.
    press(&mut h, Key::Escape);
    assert!(sees(&h, "Let go: An offer"));
    click(&mut h, "Take off: The debt");
    assert_eq!(book(&mut h).node(scene).plotlines.len(), 1);
    undo(&mut h);
    assert_eq!(book(&mut h).node(scene).plotlines.len(), 2);
    assert_eq!(book(&mut h).node(scene).synopsis, "Işık söner.");
    click(&mut h, "Status of the scene");
    click(&mut h, "Idea");
    assert_eq!(book(&mut h).node(scene).status, Status::Idea);
    press(&mut h, Key::Escape);
    assert!(!sees(&h, "Let go"));
}

#[test]
fn people_are_added_and_someone_else_tells_it() {
    let mut h = open_with(only(&["rhythm"]), sample::series(), vec2(1280.0, 800.0));
    let scene = book(&mut h).scenes()[4];
    let id = |h: &mut Ui, name: &str| {
        *book(h).sheets.iter().find(|(_, s)| s.name == name).unwrap_or_else(|| panic!("no {name}")).0
    };
    go(&mut h, scene);
    click(&mut h, "Change: Told by");
    click(&mut h, "Meryem");
    let meryem = id(&mut h, "Meryem");
    let n = book(&mut h).node(scene).clone();
    assert!(n.pov == Some(meryem) && n.characters.contains(&meryem));
    click(&mut h, "Add: Also there");
    h.get_by_label("Find: Also there").type_text("Işıl");
    h.run_steps(3);
    click(&mut h, "Create “Işıl”");
    let new = id(&mut h, "Işıl");
    assert!(book(&mut h).node(scene).characters.contains(&new));
    book(&mut h).check();
}

#[test]
fn a_chip_shows_the_thread_and_its_sign_lets_go() {
    let mut h = open(sample::series());
    let scene = book(&mut h).scenes()[23];
    go(&mut h, scene);
    click(&mut h, "Show: Nil");
    assert!(sees(&h, "Meets most") && sees(&h, "Open the sheet"));
    assert!(sees(&h, "Let go: Nil · 11 scenes"), "how many");
    h.get_by_label_contains("Let go: Nil").click();
    h.run_steps(40);
    assert!(!sees(&h, "Let go") && !sees(&h, "Open the sheet"));
}

#[test]
fn a_book_shows_how_far_it_is_and_can_stand_alone() {
    let mut h = open(sample::series());
    let volumes = book(&mut h).volumes().to_vec();
    let pos = at(&mut h, Target::Node(volumes[1]));
    click_at(&mut h, pos);
    assert!(sees(&h, "7 chapters  ·  21 scenes") && sees(&h, "Who carries it"));
    click(&mut h, "Show only this book");
    assert!(app(&mut h).views.loom.find(Target::Node(volumes[0])).is_none());
    assert!(sees(&h, "2 books hidden"));
    h.get_by_label_contains("Show all books: ").click();
    h.run_steps(40);
    assert!(app(&mut h).views.loom.find(Target::Node(volumes[0])).is_some());
}

#[test]
fn notes_and_links_are_changed_and_deleted() {
    let mut h = open(sample::series());
    let scene = book(&mut h).scenes()[7];
    go(&mut h, scene);
    follow(&mut h, "Go to: Who has the map?");
    let note = *book(&mut h).notes.iter().find(|n| n.1.title == "Who has the map?").unwrap().0;
    click(&mut h, "Important");
    assert!(!book(&mut h).notes[&note].important);
    click(&mut h, "Last scene of the note");
    h.get_by_label("Find a scene").type_text("fog");
    h.run_steps(3);
    click(&mut h, "Fog");
    let fog = book(&mut h).scenes()[17];
    assert_eq!(book(&mut h).notes[&note].span.until, Some(fog));
    click(&mut h, "Delete note");
    assert!(!book(&mut h).notes.contains_key(&note));
    assert!(!sees(&h, "Delete note"), "the panel closes");
    undo(&mut h);
    assert!(book(&mut h).notes.contains_key(&note));

    let (cause, effect) = (book(&mut h).scenes()[0], book(&mut h).scenes()[19]);
    go(&mut h, effect);
    follow(&mut h, "Go to: A key without a door");
    assert_eq!(selected(&mut h), Some(cause));
}

#[test]
fn the_panel_closes_when_its_scene_is_deleted() {
    let mut h = open(sample::series());
    let scene = book(&mut h).scenes()[4];
    go(&mut h, scene);
    assert!(sees(&h, "Open in the editor"));
    book(&mut h).trash_node(scene);
    *app(&mut h).session.as_mut().map(|s| &mut s.revision).unwrap() += 1;
    h.run_steps(40);
    assert!(!sees(&h, "Open in the editor"));
}

// --- finding one's way ---------------------------------------------------------------------

#[test]
fn a_double_click_works_where_the_panel_will_open() {
    let mut h = open(sample::series());
    let last = book(&mut h).scenes()[54];
    let pos = at(&mut h, Target::Node(last));
    for pressed in [true, false, true, false] {
        let button = PointerButton::Primary;
        h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
        h.run_steps(4);
    }
    h.run_steps(5);
    let nav = &app(&mut h).session.as_ref().unwrap().nav;
    assert_eq!((nav.view, nav.node), (View::Write, Some(last)));
}

#[test]
fn a_scene_chosen_elsewhere_comes_on_screen() {
    let mut h = open(sample::series());
    (0..5).for_each(|_| click(&mut h, "Zoom in"));
    click(&mut h, "The Last Lamp");
    let scene = book(&mut h).scenes()[50];
    assert!(app(&mut h).views.loom.find(Target::Node(scene)).is_none());
    go(&mut h, scene);
    let rect = app(&mut h).views.loom.find(Target::Node(scene)).expect("its book is on again");
    assert!(rect.left() > 260.0 && rect.right() < 984.0, "{rect:?} is beside the panel");
    assert!(sees(&h, "Open in the editor"));
}

#[test]
fn the_whole_line_stays_whole_beside_the_panel() {
    let mut h = open(sample::series());
    let scenes = book(&mut h).scenes();
    go(&mut h, scenes[3]);
    let right = |h: &mut Ui| app(h).views.loom.find(Target::Node(scenes[54])).unwrap().right();
    let beside = right(&mut h);
    assert!(beside < 980.0, "{beside}");
    press(&mut h, Key::Escape);
    assert!(right(&mut h) > 1200.0);
}

#[test]
fn keys_walk_zoom_and_open() {
    let mut h = open(sample::series());
    let scenes = book(&mut h).story_order().to_vec();
    go(&mut h, scenes[20]);
    press(&mut h, Key::Home);
    assert_eq!(selected(&mut h), Some(scenes[0]));
    press(&mut h, Key::ArrowLeft);
    assert_eq!(selected(&mut h), Some(scenes[0]), "stays at the end");
    press(&mut h, Key::End);
    assert_eq!(selected(&mut h), Some(scenes[54]));
    let width = |h: &mut Ui| app(h).views.loom.find(Target::Node(scenes[54])).unwrap().width();
    let before = width(&mut h);
    press(&mut h, Key::Plus);
    assert!((width(&mut h) / before - 1.6).abs() < 0.05);
    press(&mut h, Key::Minus);
    press(&mut h, Key::Num0);
    assert!((width(&mut h) - before).abs() < 0.1);
    let volumes = book(&mut h).volumes().to_vec();
    go(&mut h, volumes[0]);
    press(&mut h, Key::ArrowRight);
    assert_eq!(selected(&mut h), Some(volumes[1]), "from book to book");
    go(&mut h, scenes[7]);
    press(&mut h, Key::Enter);
    assert_eq!(app(&mut h).session.as_ref().unwrap().nav.view, View::Write);
}

#[test]
fn zooming_glides() {
    let mut h = open(sample::series());
    let volume = book(&mut h).volumes()[1];
    let width = |h: &mut Ui| app(h).views.loom.find(Target::Node(volume)).unwrap().width();
    let before = width(&mut h);
    h.key_press(Key::Plus);
    h.run_steps(4);
    let between = width(&mut h) / before;
    assert!(between > 1.02 && between < 1.55, "{between}");
}

fn drag(h: &mut Ui, from: Pos2, to: Pos2) {
    let button = |pos, pressed| {
        let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
        Event::PointerButton { pos, button, pressed, modifiers }
    };
    h.event(Event::PointerMoved(from));
    h.step();
    h.event(button(from, true));
    h.step();
    for i in 1..=6 {
        h.event(Event::PointerMoved(from.lerp(to, i as f32 / 6.0)));
        h.step();
    }
    h.event(button(to, false));
    h.run_steps(30);
}

#[test]
fn the_strip_below_moves_and_zooms() {
    let mut h = open(sample::series());
    let scenes = book(&mut h).story_order().to_vec();
    let strip = h.get_by_label("Overview").rect();
    let place = |part: f32| pos2(strip.left() + strip.width() * part, strip.center().y);
    let rect = |h: &mut Ui, i: usize| app(h).views.loom.find(Target::Node(scenes[i])).unwrap();
    // The right edge to the middle: the first half fills the window.
    drag(&mut h, place(1.0) - vec2(3.0, 0.0), place(0.5));
    let end = rect(&mut h, 27).center().x;
    assert!((end - 1272.0).abs() < 12.0, "the middle is at the right edge: {end}");
    let width = rect(&mut h, 0).width();
    drag(&mut h, place(0.25), place(0.75));
    let end = rect(&mut h, 54).right();
    assert!((end - 1258.0).abs() < 4.0, "moved to the end: {end}");
    assert!((rect(&mut h, 54).width() - width).abs() < 0.1, "without zooming");
    click_at(&mut h, place(0.02));
    h.run_steps(40);
    assert!((rect(&mut h, 0).left() - 282.0).abs() < 4.0, "a click goes there");
}

/// Holds the mouse still until the card is there.
fn hover(h: &mut Ui, target: Target) {
    let pos = at(h, target);
    h.event(Event::PointerMoved(pos));
    h.run_steps(60);
}

#[test]
fn the_card_tells_what_is_under_the_mouse() {
    let mut h = open(sample::series());
    let scene = book(&mut h).scenes()[23];
    assert!(!sees(&h, "Kızılada harbour"));
    hover(&mut h, Target::Node(scene));
    assert!(sees(&h, "The Drowned Map  ·  After the Tide") && sees(&h, "Nil finds a coin"));
    assert!(sees(&h, "Kızılada harbour") && sees(&h, "Revised"));
}

// --- layers and books ----------------------------------------------------------------------

#[test]
fn layers_are_switched_directly_and_fold() {
    let mut h = open(sample::series());
    let hidden = |h: &mut Ui| app(h).prefs.loom.hidden.clone();
    let who = *book(&mut h).sheets.keys().next().unwrap();
    let voice = Target::Thread(ThreadId::Character(who));
    h.get_by_label("Layer: Notes").click();
    h.run_steps(5);
    let between = h.query_all_by_label("Plotlines").next().unwrap().rect().top();
    h.run_steps(40);
    let after = h.query_all_by_label("Plotlines").next().unwrap().rect().top();
    assert!(between > after + 4.0, "it glides: {between} {after}");
    assert_eq!(hidden(&mut h).into_iter().collect::<Vec<_>>(), ["notes"]);
    h.get_by_label("Show all layers: 1 layer hidden").click();
    h.run_steps(40);
    assert!(hidden(&mut h).is_empty());

    let prefs = only(&["notes", "plotlines", "places", "links", "rhythm"]);
    let mut h = open_with(prefs, sample::series(), vec2(1280.0, 800.0));
    let pos = h.get_by_label("Layer: Rhythm").rect().center();
    click_at(&mut h, pos);
    assert!(app(&mut h).views.loom.find(voice).is_none());
    click_at(&mut h, pos);
    assert!(app(&mut h).views.loom.find(voice).is_some(), "switched on, it is scrolled to");
    for pressed in [true, false, true, false] {
        let button = PointerButton::Primary;
        h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
        h.step();
    }
    h.run_steps(40);
    assert_eq!(hidden(&mut h).len(), 5, "a double-click leaves only this one");
}

#[test]
fn a_right_click_on_its_name_hides_a_layer() {
    let mut h = open(sample::series());
    let pos = h.query_all_by_label("Plotlines").next().unwrap().rect().center();
    h.event(Event::PointerMoved(pos));
    for pressed in [true, false] {
        let button = PointerButton::Secondary;
        h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
        h.step();
    }
    h.run_steps(5);
    click(&mut h, "Hide this layer");
    assert!(app(&mut h).prefs.loom.hidden.contains("plotlines"));
}

#[test]
fn books_that_do_not_fit_are_in_a_menu() {
    let mut h = open_at(huge(), vec2(820.0, 560.0));
    let volumes = book(&mut h).volumes().to_vec();
    click(&mut h, "Books to show");
    click(&mut h, "Kitap 3");
    assert!(app(&mut h).views.loom.find(Target::Node(volumes[3])).is_none());
    assert!(sees(&h, "1 book hidden"));
}

#[test]
fn a_flashback_tells_its_book() {
    let mut h = open(sample::series());
    let scenes = book(&mut h).story_order().to_vec();
    // The first scene of the story is a single one from the first book.
    let pos = at(&mut h, Target::Node(scenes[0])) - vec2(0.0, 50.0);
    click_at(&mut h, pos);
    let first = book(&mut h).volumes()[0];
    assert_eq!(selected(&mut h), Some(first));
}

#[test]
fn screen_readers_find_what_is_large_enough() {
    let mut h = open(huge());
    assert!(sees(&h, "Book: Kitap 2") && sees(&h, "Part: Kısım 3"));
    assert!(!sees(&h, "Scene: ") && !sees(&h, "Chapter: "), "not 3,600 names when far out");
    (0..8).for_each(|_| click(&mut h, "Zoom in"));
    let scene = h.query_all_by_label_contains("Scene: Sahne").nth(4).unwrap();
    scene.click_accesskit();
    h.run_steps(40);
    assert!(sees(&h, "Open in the editor"));
}

#[test]
fn one_book_without_a_series_works_too() {
    let mut b = sample::book();
    let first = b.scenes()[0];
    b.node_mut(first).title = "Çok uzun bir başlık ".repeat(12);
    let mut h = open_at(b, vec2(820.0, 560.0));
    let volume = book(&mut h).first();
    go(&mut h, volume);
    assert!(sees(&h, "Fill the window") && !sees(&h, "Show only this book"));
    go(&mut h, first);
    (0..12).for_each(|_| click(&mut h, "Zoom in"));
    app(&mut h).session.as_mut().unwrap().nav.playhead.at = Some(2);
    h.run_steps(5);
    assert!(app(&mut h).views.loom.find(Target::Node(first)).unwrap().width() > 300.0);
}

// --- pictures ------------------------------------------------------------------------------

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_the_desk() {
    let (series, normal, small) = (sample::series(), vec2(1280.0, 800.0), vec2(820.0, 560.0));
    let go = |h: &mut Ui, nth: usize| {
        let scene = book(h).scenes()[nth];
        go(h, scene);
    };
    let zoom = |h: &mut Ui, times: usize| (0..times).for_each(|_| click(h, "Zoom in"));
    shoot("book", &series, normal, |h| {
        let volume = book(h).volumes()[1];
        let pos = at(h, Target::Node(volume));
        click_at(h, pos);
    });
    shoot("scene", &series, normal, |h| {
        zoom(h, 4);
        go(h, 23);
    });
    shoot("person", &series, normal, |h| {
        click(h, "Layer: Notes");
        click(h, "Layer: Places");
        let who = *book(h).sheets.keys().nth(1).unwrap();
        let pos = at(h, Target::Thread(ThreadId::Character(who)));
        click_at(h, pos);
    });
    shoot("note", &series, normal, |h| {
        go(h, 7);
        h.run_steps(40);
        follow(h, "Go to: Who has the map?");
    });
    shoot("card", &series, normal, |h| {
        app(h).session.as_mut().unwrap().nav.playhead.at = Some(14);
        let scene = book(h).scenes()[23];
        hover(h, Target::Node(scene));
    });
    shoot("small", &series, small, |h| go(h, 30));
    shoot("small-fit", &series, small, |_| {});
    let huge = huge();
    shoot("huge", &huge, normal, |_| {});
    shoot("huge-small", &huge, small, |h| {
        zoom(h, 2);
        click(h, "Layer: Notes");
    });
    shoot("huge-near", &huge, normal, |h| zoom(h, 5));
}
