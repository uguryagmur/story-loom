//! The board, used like the author does.

use eframe::egui::{
    Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, Rect, Role, Shape,
    TouchPhase, Vec2, pos2, vec2,
};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, Filter, Language, NodeId, NodeKind, SavedFilter, SheetId, Status};
use std::time::Instant;
use storyloom::{app::App, cx::View, prefs::Prefs, sample, session::Session, theme::ThemeKind};

#[path = "board/languages.rs"]
mod languages;
#[path = "loom/look.rs"]
mod look;
#[path = "board/words.rs"]
mod words;

type Ui = Harness<'static, Option<App>>;

fn open_with(book: Book, size: Vec2, theme: ThemeKind, shots: bool) -> Ui {
    let mut session = Session::new(book, None, None);
    session.nav.view = View::Board;
    let mut session = Some(session);
    let prefs = Prefs { theme, ..Prefs::default() };
    let mut builder = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0);
    if shots {
        builder = builder.with_pixels_per_point(1.5).wgpu();
    }
    let mut h = builder.build_ui_state(
        move |ui, app: &mut Option<App>| {
            app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), session.take())).ui(ui);
        },
        None,
    );
    h.run_steps(4);
    h
}
fn open(book: Book) -> Ui {
    open_with(book, vec2(1280.0, 800.0), ThemeKind::Light, false)
}
fn outline(book: Book) -> Ui {
    let mut h = open_with(book, vec2(1900.0, 800.0), ThemeKind::Light, false);
    click(&mut h, "Outline");
    h
}
fn session(h: &Ui) -> &Session {
    h.state().as_ref().unwrap().session.as_ref().unwrap()
}
fn book(h: &Ui) -> &Book {
    &session(h).book
}
fn selected(h: &Ui) -> NodeId {
    session(h).nav.node.unwrap()
}
fn settle(h: &mut Ui) {
    h.run_steps(12);
}
fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).click();
    settle(h);
}
fn card(h: &Ui, title: &str) -> Rect {
    h.get_by_role_and_label(Role::ListItem, title).rect()
}
fn has_card(h: &Ui, title: &str) -> bool {
    h.query_by_role_and_label(Role::ListItem, title).is_some()
}
fn row(h: &Ui, title: &str) -> Rect {
    h.get_by_role_and_label(Role::Row, title).rect()
}
fn press(h: &mut Ui, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run_steps(4);
}
fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(3);
}
fn mouse(h: &mut Ui, pos: Pos2, pressed: bool) {
    h.event(Event::PointerMoved(pos));
    let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
    h.event(Event::PointerButton { pos, button, pressed, modifiers });
    h.run_steps(2);
}
fn carry(h: &mut Ui, from: Pos2, to: Pos2) {
    mouse(h, from, true);
    for i in 1..=4 {
        h.event(Event::PointerMoved(from + (to - from) * (i as f32 / 4.0)));
        h.run_steps(1);
    }
}
fn drag(h: &mut Ui, from: Pos2, to: Pos2) {
    carry(h, from, to);
    mouse(h, to, false);
    settle(h);
}
/// Two fingers on the trackpad.
fn wheel(delta: Vec2) -> Event {
    let (unit, phase, source) = (MouseWheelUnit::Point, TouchPhase::Move, MouseWheelSource::Trackpad);
    Event::MouseWheel { unit, phase, source, delta, modifiers: Modifiers::NONE }
}
fn undo(h: &mut Ui) {
    click(h, "Undo");
}
/// The scenes of a chapter by title.
fn scenes(b: &Book, chapter: usize) -> Vec<&str> {
    b.scenes_in(b.children(b.first())[chapter]).into_iter().map(|s| b.node(s).title.as_str()).collect()
}
fn chapters(b: &Book) -> Vec<&str> {
    b.children(b.first()).iter().map(|c| b.node(*c).title.as_str()).collect()
}
fn search(h: &mut Ui, text: &str) {
    h.get_by_label("Search scenes").click();
    h.run_steps(3);
    write(h, text);
}
/// Opens the menu of the filter bar and one kind in it.
fn filter_menu(h: &mut Ui, kind: &str) {
    click(h, "Add a filter");
    h.get_by_role_and_label(Role::MenuItem, kind).click();
    settle(h);
}

// --- cards ---------------------------------------------------------------------------------

#[test]
fn a_card_is_dragged_within_its_chapter_and_undone() {
    let mut h = open(sample::book());
    let story = book(&h).story_order().to_vec();
    let (from, to) = (card(&h, "Suna counts the cost"), card(&h, "A key without a door"));
    drag(&mut h, from.center(), to.left_center() + vec2(12.0, 0.0));
    assert_eq!(scenes(book(&h), 0), ["Suna counts the cost", "A key without a door"]);
    assert_eq!(book(&h).story_order(), story, "the timeline stays");
    book(&h).check();
    undo(&mut h);
    assert_eq!(scenes(book(&h), 0), ["A key without a door", "Suna counts the cost"]);
}

#[test]
fn a_card_is_dragged_to_another_chapter_or_back_to_its_place() {
    let mut h = open(sample::book());
    let (from, to) = (card(&h, "An offer"), card(&h, "Suna counts the cost"));
    drag(&mut h, from.center(), to.right_center() - vec2(10.0, 0.0));
    assert_eq!(scenes(book(&h), 0).last(), Some(&"An offer"));
    assert_eq!(scenes(book(&h), 1), ["The ferry captain"]);
    assert_eq!(session(&h).history.undo_label(), Some("move##undo, a book, chapter or scene"));

    let revision = session(&h).revision;
    let from = card(&h, "An offer");
    drag(&mut h, from.center(), from.center() + vec2(60.0, 10.0));
    assert_eq!(session(&h).revision, revision, "nothing to undo when nothing moved");

    let from = card(&h, "An offer");
    carry(&mut h, from.center(), from.center() - vec2(400.0, 0.0));
    press(&mut h, Modifiers::NONE, Key::Escape);
    mouse(&mut h, from.center() - vec2(400.0, 0.0), false);
    assert_eq!(session(&h).revision, revision, "Escape stops");
}

#[test]
fn a_chapter_is_dragged_by_its_heading() {
    let mut h = open(sample::book());
    let head = |h: &Ui, name| h.get_by_role_and_label(Role::Heading, name).rect();
    let (from, to) = (head(&h, "Kızılada"), head(&h, "The Letter"));
    drag(&mut h, from.left_center() + vec2(40.0, 0.0), to.left_center() + vec2(40.0, 4.0));
    assert_eq!(chapters(book(&h)), ["Kızılada", "The Letter", "The Crossing", "The Island"]);
    book(&h).check();
}

#[test]
fn with_a_filter_a_card_lands_beside_the_neighbours_on_screen() {
    let mut b = sample::book();
    let first = b.children(b.first())[0];
    for (i, title) in ["One", "Two", "Hidden", "Three"].into_iter().enumerate() {
        let id = b.add_node(first, i, NodeKind::Scene, title).unwrap();
        b.node_mut(id).synopsis = if title == "Hidden" { "" } else { "zeytin" }.into();
    }
    let mut h = open(b);
    search(&mut h, "zeytin");
    assert!(has_card(&h, "Two") && !has_card(&h, "Hidden") && !has_card(&h, "An offer"));
    assert!(h.query_by_label("3 of 12 scenes").is_some());

    let (from, to) = (card(&h, "One"), card(&h, "Two"));
    drag(&mut h, from.center(), to.right_center() + vec2(5.0, 0.0));
    assert_eq!(scenes(book(&h), 0)[..4], ["Two", "One", "Hidden", "Three"]);

    let revision = session(&h).revision;
    let from = card(&h, "Three");
    drag(&mut h, from.center(), from.left_center() - vec2(20.0, 0.0));
    assert_eq!(session(&h).revision, revision, "it stays, although a hidden scene is between");
    book(&h).check();
}

#[test]
fn a_card_is_edited_in_place() {
    let mut h = open(sample::book());
    let scene = book(&h).scenes()[3];
    click(&mut h, "An offer");
    assert_eq!(selected(&h), scene);
    press(&mut h, Modifiers::NONE, Key::F2);
    write(&mut h, " ışığı");
    assert_eq!(book(&h).node(scene).title, "An offer ışığı");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(h.query_by_role_and_label(Role::TextInput, "Title").is_none());
    assert_eq!(session(&h).nav.view, View::Board, "Enter only ends the input");

    // A click on the synopsis of the selected card.
    let at = card(&h, "An offer ışığı").center();
    mouse(&mut h, at, true);
    mouse(&mut h, at, false);
    h.run_steps(30);
    write(&mut h, " Çok.");
    let text = &book(&h).node(scene).synopsis;
    assert!(text.ends_with("map. Çok."), "{text}");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_role_and_label(Role::TextInput, "Title").is_none());
    undo(&mut h);
    assert!(!book(&h).node(scene).synopsis.contains("Çok"));
    assert_eq!(book(&h).node(scene).title, "An offer ışığı");
}

#[test]
fn double_click_and_enter_open_the_editor() {
    let mut h = open(sample::book());
    let (scene, at) = (book(&h).scenes()[1], card(&h, "Suna counts the cost").center());
    for _ in 0..2 {
        mouse(&mut h, at, true);
        mouse(&mut h, at, false);
    }
    assert_eq!((session(&h).nav.view, selected(&h)), (View::Write, scene));

    let mut h = open(sample::book());
    press(&mut h, Modifiers::NONE, Key::ArrowRight);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!((session(&h).nav.view, selected(&h)), (View::Write, scene));
}

#[test]
fn arrows_walk_over_the_cards() {
    let mut h = open(sample::book());
    let all = book(&h).scenes();
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(selected(&h), all[2]);
    press(&mut h, Modifiers::NONE, Key::ArrowRight);
    press(&mut h, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(selected(&h), all[4], "on to the next chapter");
    press(&mut h, Modifiers::NONE, Key::ArrowLeft);
    press(&mut h, Modifiers::NONE, Key::ArrowUp);
    assert_eq!(selected(&h), all[1]);
}

#[test]
fn alt_and_arrows_move_the_card_also_into_the_next_chapter() {
    let mut h = open(sample::book());
    let before = book(&h).clone();
    let (first, second) = (scenes(&before, 0).len(), scenes(&before, 1).len());
    let id = before.scenes()[0];
    click(&mut h, &before.node(id).title);
    press(&mut h, Modifiers::ALT, Key::ArrowRight);
    assert_eq!(book(&h).scenes()[1], id);
    assert_eq!(selected(&h), id);
    press(&mut h, Modifiers::ALT, Key::ArrowLeft);
    assert_eq!(book(&h).scenes(), before.scenes());
    for _ in 0..first {
        press(&mut h, Modifiers::ALT, Key::ArrowDown);
    }
    assert_eq!((scenes(book(&h), 0).len(), scenes(book(&h), 1).len()), (first - 1, second + 1));
    assert_eq!(scenes(book(&h), 1)[0], before.node(id).title);
    undo(&mut h);
    assert_eq!(scenes(book(&h), 0).len(), first, "one undo per step");

    let last = scenes(book(&h), 0).last().unwrap().to_string();
    h.get_by_role_and_label(Role::ListItem, &last).click_secondary();
    settle(&mut h);
    h.get_by_role_and_label(Role::MenuItem, "Move earlier").click();
    settle(&mut h);
    assert_eq!(book(&h).scenes(), before.scenes(), "the menu does the same");
    book(&h).check();
}

#[test]
fn neighbours_make_room_for_a_card() {
    let mut h = open(sample::book());
    let titles: Vec<String> = scenes(book(&h), 0).iter().map(|s| s.to_string()).collect();
    let (first, second) = (card(&h, &titles[0]), card(&h, &titles[1]));
    let from = card(&h, "An offer").center();
    let between = pos2((first.right() + second.left()) / 2.0, first.center().y);
    carry(&mut h, from, between);
    h.run_steps(20);
    assert!(card(&h, &titles[0]).right() < first.right() - 8.0);
    assert!(card(&h, &titles[1]).left() > second.left() + 8.0);
    press(&mut h, Modifiers::NONE, Key::Escape);
    mouse(&mut h, between, false);
    h.run_steps(20);
    assert_eq!(card(&h, &titles[0]), first, "and stand still again");
}

#[test]
fn the_chapter_on_screen_leads_to_the_others() {
    let mut h = open(big_book());
    h.event(Event::PointerMoved(pos2(700.0, 500.0)));
    h.event(wheel(vec2(0.0, -400.0)));
    settle(&mut h);
    click(&mut h, "Go to a chapter: Chapter 1");
    h.get_by_role_and_label(Role::MenuItem, "Chapter 5").click();
    settle(&mut h);
    let fifth = chapters_of(book(&h))[4];
    assert_eq!(selected(&h), fifth);
    assert!(h.query_by_role_and_label(Role::Heading, "Chapter 5").is_some());
}
fn chapters_of(b: &Book) -> Vec<NodeId> {
    b.walk_in(b.first()).into_iter().map(|n| n.1).filter(|id| b.node(*id).kind == NodeKind::Chapter).collect()
}

#[test]
fn scenes_and_chapters_are_added_with_their_title_ready() {
    let mut h = open(sample::book());
    click(&mut h, "Add a scene to Kızılada");
    write(&mut h, "Gece vapuru");
    assert_eq!(scenes(book(&h), 1).last(), Some(&"Gece vapuru"));
    press(&mut h, Modifiers::NONE, Key::Escape);
    press(&mut h, Modifiers::COMMAND, Key::N);
    write(&mut h, "Sonra");
    assert_eq!(scenes(book(&h), 1).last(), Some(&"Sonra"), "after the selected one");
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::N);
    write(&mut h, "Işık");
    assert_eq!(chapters(book(&h))[2], "Işık");
    assert_eq!(scenes(book(&h), 2), [""], "with a first scene");
    book(&h).check();
}

#[test]
fn the_menu_changes_copies_and_trashes_a_card() {
    let mut h = open(sample::book());
    let scene = book(&h).scenes()[3];
    let menu = |h: &mut Ui, item| {
        h.get_all_by_role_and_label(Role::ListItem, "An offer").next().unwrap().click_secondary();
        settle(h);
        h.get_by_role_and_label(Role::MenuItem, item).click();
        settle(h);
    };
    menu(&mut h, "Status");
    h.get_by_role_and_label(Role::MenuItem, "Done").click();
    settle(&mut h);
    assert_eq!(book(&h).node(scene).status, Status::Done);
    assert!(h.query_by_role_and_label(Role::MenuItem, "Rename").is_none(), "the menu closes");

    menu(&mut h, "Labels");
    h.get_by_role_and_label(Role::MenuItem, "Clue").click();
    settle(&mut h);
    assert_eq!(book(&h).node(scene).labels.len(), 2);
    press(&mut h, Modifiers::NONE, Key::Escape);
    press(&mut h, Modifiers::NONE, Key::Escape);

    menu(&mut h, "Duplicate");
    assert_eq!(scenes(book(&h), 1), ["The ferry captain", "An offer", "An offer"]);
    let before = book(&h).clone();
    menu(&mut h, "Move to trash");
    assert_eq!(book(&h).trash(), [scene]);
    let mut back = book(&h).clone();
    back.restore(scene);
    assert!(back == before, "the trash knows its place");
    undo(&mut h);
    assert_eq!(scenes(book(&h), 1).len(), 3);
    book(&h).check();
}

#[test]
fn size_and_colour_change() {
    let mut h = open(sample::book());
    let before = card(&h, "An offer").width();
    click(&mut h, "Large");
    assert!(card(&h, "An offer").width() > before);
    click(&mut h, "Colour by");
    click(&mut h, "Plotline");
    click(&mut h, "Small");
    assert!(card(&h, "An offer").width() < before);
}

#[test]
fn chapters_outside_of_the_parts_stay_reachable() {
    let mut b = sample::book();
    let part = b.add_node(b.first(), 0, NodeKind::Part, "Birinci Kısım").unwrap();
    let chapter = b.children(b.first())[1];
    b.move_node(chapter, part, 0).unwrap();
    let mut h = open(b);
    assert!(h.query_by_role_and_label(Role::Heading, "Birinci Kısım").is_some());
    click(&mut h, "Add a chapter to Birinci Kısım");
    write(&mut h, "Yeni");
    assert_eq!(book(&h).children(part).len(), 2);
    let from = h.get_by_role_and_label(Role::Heading, "Kızılada").rect();
    let to = h.get_by_role_and_label(Role::Heading, "The Letter").rect();
    drag(&mut h, from.left_center() + vec2(40.0, 0.0), to.left_center() + vec2(40.0, 2.0));
    assert_eq!(book(&h).children(part).len(), 3, "into the part");
    book(&h).check();
}

// --- outline -------------------------------------------------------------------------------

#[test]
fn cells_are_edited_in_place() {
    let mut h = outline(sample::book());
    let scene = book(&h).scenes()[0];
    click(&mut h, "Synopsis: A key without a door");
    write(&mut h, " Gemi.");
    press(&mut h, Modifiers::NONE, Key::Tab);
    write(&mut h, ", sabah");
    press(&mut h, Modifiers::NONE, Key::Tab);
    write(&mut h, "1200");
    press(&mut h, Modifiers::NONE, Key::Enter);
    let n = book(&h).node(scene);
    assert!(n.synopsis.ends_with("knows. Gemi."));
    assert_eq!((n.when.as_str(), n.word_goal), ("3 March, sabah", Some(1200)));

    click(&mut h, "Status: A key without a door");
    h.get_by_role_and_label(Role::MenuItem, "Idea").click();
    settle(&mut h);
    assert_eq!(book(&h).node(scene).status, Status::Idea);

    click(&mut h, "Characters: A key without a door");
    write(&mut h, "Işıl");
    click(&mut h, "Create “Işıl”");
    h.get_by_role_and_label(Role::MenuItem, "Suna Tuna").click();
    settle(&mut h);
    press(&mut h, Modifiers::NONE, Key::Escape);
    let b = book(&h);
    let who: Vec<_> = b.node(scene).characters.iter().map(|c| b.sheets[c].name.as_str()).collect();
    assert_eq!(who, ["Ela Tuna", "Işıl"]);

    click(&mut h, "Place: A key without a door");
    click(&mut h, "Leave empty");
    assert_eq!(book(&h).node(scene).place, None);
    undo(&mut h);
    assert!(book(&h).node(scene).place.is_some());
}

#[test]
fn chapters_fold_and_the_selection_opens_them_again() {
    let mut h = outline(sample::book());
    let titles = |h: &Ui| h.get_all_by_role(Role::Row).count();
    assert_eq!(titles(&h), 12);
    click(&mut h, "Close Kızılada");
    assert_eq!(titles(&h), 10);
    assert!(h.query_by_role_and_label(Role::Row, "An offer").is_none());
    click(&mut h, "Open Kızılada");
    assert_eq!(titles(&h), 12);
    let at = row(&h, "Kızılada").right_center() - vec2(30.0, 0.0);
    mouse(&mut h, at, true);
    mouse(&mut h, at, false);
    press(&mut h, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(titles(&h), 10);
    press(&mut h, Modifiers::NONE, Key::ArrowRight);
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(selected(&h), book(&h).scenes()[2]);
}

#[test]
fn columns_are_hidden_shown_and_resized() {
    let mut h = outline(sample::book());
    click(&mut h, "Columns");
    h.get_by_role_and_label(Role::MenuItem, "Synopsis").click();
    settle(&mut h);
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_label("Synopsis: An offer").is_none());
    let left = h.get_by_label("Status: An offer").rect().left();
    let edge = h.get_by_label("Width: Title").rect().center();
    drag(&mut h, edge, edge + vec2(60.0, 0.0));
    let moved = h.get_by_label("Status: An offer").rect().left() - left;
    assert!((moved - 60.0).abs() < 8.0, "{moved}");
    click(&mut h, "Columns");
    click(&mut h, "Show all in the usual width");
    assert!(h.query_by_label("Synopsis: An offer").is_some());
}

#[test]
fn rows_are_dragged_too() {
    let mut h = outline(sample::book());
    let (from, to) = (row(&h, "The door"), row(&h, "The ferry captain"));
    drag(&mut h, from.center(), to.center_top() + vec2(0.0, 3.0));
    assert_eq!(scenes(book(&h), 1), ["The door", "The ferry captain", "An offer"]);
    let (from, to) = (row(&h, "The Island"), row(&h, "The Letter"));
    drag(&mut h, from.center(), to.center_top() + vec2(0.0, 2.0));
    assert_eq!(chapters(book(&h))[0], "The Island");
    book(&h).check();
    undo(&mut h);
    undo(&mut h);
    assert_eq!(scenes(book(&h), 1), ["The ferry captain", "An offer"]);
}

#[test]
fn a_narrow_window_scrolls_sideways_below_a_title_that_stays() {
    let mut h = open_with(sample::book(), vec2(820.0, 560.0), ThemeKind::Light, false);
    click(&mut h, "Outline");
    let title = h.get_by_label("Title: An offer").rect();
    h.hover_at(title.center());
    h.run_steps(2);
    h.event(wheel(vec2(-500.0, 0.0)));
    h.run_steps(20);
    assert_eq!(h.get_by_label("Title: An offer").rect().left(), title.left());
    assert!(h.query_by_label("Synopsis: An offer").is_none_or(|c| c.rect().left() < title.left()));
}

#[test]
fn totals_follow_the_filter() {
    let mut h = outline(sample::book());
    let words: usize = book(&h).scenes().iter().map(|s| book(&h).node(*s).text.word_count()).sum();
    assert!(h.query_by_label(&format!("Whole book: 8 scenes, {words} words")).is_some());
    search(&mut h, "Eleven waves");
    let b = book(&h);
    let words = b.node(b.scenes()[4]).text.word_count();
    assert!(h.query_by_label(&format!("Scenes shown: 1 scene, {words} words")).is_some());
}

// --- filters -------------------------------------------------------------------------------

#[test]
fn filters_are_chosen_removed_and_cleared() {
    let mut h = open(sample::book());
    filter_menu(&mut h, "Characters");
    h.get_by_role_and_label(Role::MenuItem, "Dr Holt").click();
    settle(&mut h);
    press(&mut h, Modifiers::NONE, Key::Escape);
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_label("2 of 8 scenes").is_some());
    assert!(has_card(&h, "An offer") && !has_card(&h, "Eleven waves"));
    click(&mut h, "Dr Holt");
    assert!(h.query_by_label("8 scenes").is_some(), "the chip removes it");

    search(&mut h, "nichts davon");
    assert!(h.query_by_label("No scene matches").is_some());
    click(&mut h, "Show all scenes");
    assert!(has_card(&h, "Eleven waves"));
    search(&mut h, "kızılada");
    click(&mut h, "Clear");
    assert!(h.query_by_label("8 scenes").is_some());
}

#[test]
fn filters_are_saved_under_a_name_used_and_deleted() {
    let mut h = open(sample::book());
    search(&mut h, "key");
    click(&mut h, "Saved filters");
    h.get_by_label("Name of the filter").click();
    h.run_steps(3);
    write(&mut h, "Anahtar");
    click(&mut h, "Save filter");
    assert_eq!(book(&h).filters.len(), 1);
    assert_eq!(
        (book(&h).filters[0].name.as_str(), book(&h).filters[0].filter.text.as_str()),
        ("Anahtar", "key")
    );
    click(&mut h, "Clear");
    click(&mut h, "Saved filters");
    h.get_by_role_and_label(Role::MenuItem, "Anahtar").click();
    settle(&mut h);
    assert!(h.query_by_label("2 of 8 scenes").is_some());
    click(&mut h, "Saved filters");
    click(&mut h, "Delete filter Anahtar");
    assert!(book(&h).filters.is_empty());
    press(&mut h, Modifiers::NONE, Key::Escape);
    undo(&mut h);
    assert_eq!(book(&h).filters.len(), 1);
}

#[test]
fn a_new_scene_and_one_being_edited_stay_in_sight_of_the_filter() {
    let mut h = open(sample::book());
    search(&mut h, "An offer");
    click(&mut h, "Add a scene to Kızılada");
    write(&mut h, "Yeni");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(has_card(&h, "Yeni"));
    click(&mut h, "An offer");
    press(&mut h, Modifiers::NONE, Key::F2);
    write(&mut h, "x");
    for _ in 0.."offerx".len() {
        press(&mut h, Modifiers::NONE, Key::Backspace);
    }
    assert!(h.query_by_role_and_label(Role::TextInput, "Title").is_some());
}

#[test]
fn a_card_that_scrolls_into_view_can_be_edited() {
    let mut h = open(rich_book());
    click(&mut h, "The ferry captain");
    press(&mut h, Modifiers::NONE, Key::F2);
    write(&mut h, " Işık");
    assert_eq!(book(&h).node(selected(&h)).title, "The ferry captain Işık");
}

/// Scrolling changes how many headings and cards are drawn, which must not end the input.
#[test]
fn scrolling_does_not_end_the_input() {
    let mut book = Book::default();
    let part = book.add_node(book.first(), 0, NodeKind::Part, "Kısım").unwrap();
    for c in 0..6 {
        let title = format!("Bölüm {c}");
        let chapter = book.add_node(part, usize::MAX, NodeKind::Chapter, &title).unwrap();
        for s in 0..9 {
            book.add_node(chapter, usize::MAX, NodeKind::Scene, &format!("Sahne {c}.{s}")).unwrap();
        }
    }
    for (mode, titles) in [("Cards", ["Sahne 1.1", "Bölüm 1"]), ("Outline", ["Sahne 1.1", "Bölüm 1"])] {
        for title in titles {
            let mut h = open(book.clone());
            if mode == "Outline" {
                click(&mut h, mode);
            }
            let id = book.scenes()[10];
            let id = if title == "Bölüm 1" { book.children(part)[1] } else { id };
            h.state_mut().as_mut().unwrap().session.as_mut().unwrap().nav.node = Some(id);
            settle(&mut h);
            press(&mut h, Modifiers::NONE, Key::F2);
            write(&mut h, " a");
            h.event(Event::PointerMoved(pos2(700.0, 500.0)));
            for delta in [600.0, -250.0, 250.0, -250.0] {
                h.event(wheel(vec2(0.0, delta)));
                h.run_steps(8);
            }
            write(&mut h, "b");
            assert_eq!(self::book(&h).node(id).title, format!("{title} ab"), "{mode}");
        }
    }
}

// --- unusual books -------------------------------------------------------------------------

#[test]
fn an_empty_book_offers_a_first_chapter() {
    let mut h = open(Book::default());
    click(&mut h, "Add a chapter");
    assert_eq!(book(&h).scenes().len(), 1);
    book(&h).check();
}

#[test]
fn deleted_things_long_names_and_loose_scenes_do_no_harm() {
    let mut b = sample::book();
    let ids = b.scenes();
    b.node_mut(ids[0]).pov = Some(SheetId(9999));
    b.node_mut(ids[0]).place = Some(SheetId(9998));
    b.node_mut(ids[1]).title = "Çok uzun bir başlık ".repeat(40);
    b.node_mut(ids[1]).synopsis = "ığüşöç".repeat(300);
    let ela = b.node(ids[2]).pov.unwrap();
    b.sheet_mut(ela).unwrap().name = "Uzunisimoğlu".repeat(20);
    b.add_node(b.first(), 1, NodeKind::Scene, "Başıboş").unwrap();
    b.add_node(b.first(), 0, NodeKind::Part, "").unwrap();
    let filter = Filter { characters: [SheetId(9999)].into(), ..Filter::default() };
    let id = b.new_id();
    b.filters.push(SavedFilter { id, name: "Eski".into(), filter });
    let mut h = open(b);
    assert!(has_card(&h, "Başıboş"));
    click(&mut h, "Saved filters");
    h.get_by_role_and_label(Role::MenuItem, "Eski").click();
    settle(&mut h);
    assert!(h.query_by_label("9 scenes").is_some(), "a filter for something deleted hides nothing");
    click(&mut h, "Outline");
    assert!(h.query_by_role_and_label(Role::Row, "Başıboş").is_some());
}

fn big_book() -> Book {
    let mut b = Book::new("Uzun", "", Language::Turkish);
    let first = b.children(b.first())[0];
    b.trash_node(first);
    b.empty_trash();
    let model = sample::book();
    b.sheets.clone_from(&model.sheets);
    b.labels.clone_from(&model.labels);
    b.plotlines.clone_from(&model.plotlines);
    let nodes: Vec<_> = model.scenes().into_iter().map(|s| model.node(s).clone()).collect();
    for c in 0..40 {
        let chapter = b.add_node(b.first(), usize::MAX, NodeKind::Chapter, "").unwrap();
        for s in 0..15 {
            let id = b.add_node(chapter, usize::MAX, NodeKind::Scene, "").unwrap();
            let mut n = nodes[(c + s) % nodes.len()].clone();
            n.title = format!("Bölüm {c} Sahne {s} ışık");
            n.text = "Şule kıyıda uzun uzun bekledi. ".repeat(50).as_str().into();
            *b.node_mut(id) = n;
        }
    }
    b
}

#[test]
fn a_big_book_draws_only_what_is_on_screen_and_scrolls_to_the_selection() {
    let mut h = open(big_book());
    assert!(h.get_all_by_role(Role::ListItem).count() < 40);
    let last = *book(&h).scenes().last().unwrap();
    h.state_mut().as_mut().unwrap().session.as_mut().unwrap().nav.node = Some(last);
    h.run_steps(60);
    assert!(has_card(&h, "Bölüm 39 Sahne 14 ışık"));
    click(&mut h, "Outline");
    h.run_steps(60);
    assert!(h.query_by_role_and_label(Role::Row, "Bölüm 39 Sahne 14 ışık").is_some());
    assert!(h.get_all_by_role(Role::Row).count() < 40);
}

#[test]
fn dragging_to_the_edge_scrolls_on() {
    let mut h = open(big_book());
    let title = "Bölüm 0 Sahne 0 ışık";
    let from = card(&h, title).center();
    let edge = pos2(from.x, 790.0);
    carry(&mut h, from, edge);
    h.run_steps(200);
    mouse(&mut h, edge, false);
    let b = book(&h);
    b.check();
    let place = b.scenes().iter().position(|s| b.node(*s).title == title).unwrap();
    assert!(place > 40, "it went only to {place}");
}

// --- measuring and looking -----------------------------------------------------------------

#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_the_board() {
    use eframe::egui::{Context, RawInput};
    for mode in ["Cards", "Outline"] {
        let ctx = Context::default();
        let mut session = Session::new(big_book(), None, None);
        session.nav.view = View::Board;
        let mut app = App::new(&ctx, Prefs::default(), Some(session));
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 900.0));
        let mut frame = 0.0;
        let mut run = |events: Vec<Event>| {
            frame += 1.0;
            let input = RawInput {
                screen_rect: Some(screen),
                time: Some(frame / 60.0),
                events,
                ..Default::default()
            };
            let start = Instant::now();
            let out = ctx.run_ui(input, |ui| app.ui(ui));
            let ui_time = start.elapsed();
            let first = "Bölüm 0 Sahne 0 ışık";
            let at_top =
                out.shapes.iter().any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == first));
            let start = Instant::now();
            assert!(!ctx.tessellate(out.shapes, 2.0).is_empty());
            (ui_time, ui_time + start.elapsed(), at_top)
        };
        for _ in 0..5 {
            run(vec![]);
        }
        if mode == "Outline" {
            let pos = pos2(250.0, 80.0); // the switch
            for pressed in [true, false] {
                let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
                run(vec![Event::PointerMoved(pos), Event::PointerButton { pos, button, pressed, modifiers }]);
            }
        }
        assert!(run(vec![Event::PointerMoved(pos2(700.0, 500.0))]).2);
        let mut times: Vec<_> = (0..300).map(|_| run(vec![wheel(vec2(0.0, -60.0))])).collect();
        assert!(!times[299].2, "it did not scroll");
        times.sort();
        let median = times[150];
        let worst = times[297];
        println!("{mode}: median {:?} (with triangles {:?}), 99% {:?}", median.0, median.1, worst.0);
        assert!(worst.0.as_secs_f64() < 0.004);
    }
}

fn save(h: &mut Ui, name: &str) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
}

/// A book with parts, goals and more on the cards than the sample has.
fn rich_book() -> Book {
    let mut b = sample::book();
    let part = b.add_node(b.first(), 0, NodeKind::Part, "The Mainland").unwrap();
    for _ in 0..2 {
        let chapter = b.children(b.first())[1];
        b.move_node(chapter, part, usize::MAX).unwrap();
    }
    let labels: Vec<_> = b.labels.keys().copied().collect();
    for (i, s) in b.scenes().into_iter().enumerate() {
        let n = b.node_mut(s);
        n.word_goal = Some(40 + 30 * i as u32);
        if i % 3 == 0 {
            n.labels.extend(&labels);
        }
    }
    for title in ["Işığın altında çok uzun bir başlık, iki satıra sığmayacak kadar uzun", "", "Vapur"]
    {
        b.add_node(b.children(part)[0], usize::MAX, NodeKind::Scene, title).unwrap();
    }
    b
}

// --- a series --------------------------------------------------------------------------------

fn book_menu(h: &mut Ui, role: Role, title: &str, item: &str) {
    h.get_by_role_and_label(role, title).click_secondary();
    settle(h);
    h.get_by_role_and_label(Role::MenuItem, item).click();
    settle(h);
}

#[test]
fn a_book_is_a_heading_over_the_whole_width() {
    let mut h = open(sample::series());
    let books = book(&h).volumes().to_vec();
    let head = h.get_by_role_and_label(Role::Heading, "The Salt Road").rect();
    assert!(head.width() > 1100.0 && head.bottom() <= card(&h, "A key without a door").top());

    h.get_by_role_and_label(Role::Heading, "The Salt Road").click();
    settle(&mut h);
    press(&mut h, Modifiers::NONE, Key::F2);
    settle(&mut h);
    press(&mut h, Modifiers::COMMAND, Key::A);
    write(&mut h, "Tuz Yolu");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(book(&h).title_of(books[0]), "Tuz Yolu", "the title on the cover, not a second one");
    assert!(book(&h).node(books[0]).title.is_empty());

    book_menu(&mut h, Role::Heading, "Tuz Yolu", "Move down");
    assert_eq!(book(&h).volumes(), [books[1], books[0], books[2]]);
    undo(&mut h);
    assert_eq!(book(&h).volumes(), books);
    book(&h).check();
}

#[test]
fn the_board_adds_books_and_asks_before_one_goes() {
    let mut h = open(sample::book());
    click(&mut h, "Add");
    h.get_by_role_and_label(Role::MenuItem, "New book in this series").click();
    settle(&mut h);
    write(&mut h, "Kış");
    press(&mut h, Modifiers::NONE, Key::Enter);
    let new = selected(&h);
    assert_eq!(book(&h).volumes().len(), 2);
    assert_eq!(book(&h).title_of(new), "Kış");

    book_menu(&mut h, Role::Heading, "Kış", "Move to trash");
    assert_eq!(book(&h).volumes().len(), 2, "asks first");
    click(&mut h, "Move to trash");
    assert_eq!(book(&h).trash(), [new]);
    undo(&mut h);
    assert_eq!(book(&h).volumes().len(), 2);
    book(&h).check();
}

#[test]
fn the_outline_shows_and_renames_books() {
    let mut h = outline(sample::series());
    let first = book(&h).first();
    assert!(row(&h, "The Salt Road").height() > row(&h, "The Letter").height());
    h.get_by_role_and_label(Role::Row, "The Salt Road").click();
    settle(&mut h);
    press(&mut h, Modifiers::NONE, Key::F2);
    settle(&mut h);
    press(&mut h, Modifiers::COMMAND, Key::A);
    write(&mut h, "Işık");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(book(&h).title_of(first), "Işık");
    undo(&mut h);
    assert_eq!(book(&h).title_of(first), "The Salt Road");
}

/// `cargo test -p storyloom --test board pictures -- --ignored` writes target/shots/board-*.png.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let wide = vec2(1280.0, 800.0);
    let small = vec2(820.0, 560.0);
    for (theme, name) in
        [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
    {
        let mut h = open_with(rich_book(), wide, theme, true);
        click(&mut h, "Colour by");
        click(&mut h, "Plotline");
        filter_menu(&mut h, "Characters");
        save(&mut h, &format!("board-{name}-1-filter-menu"));
        h.get_by_role_and_label(Role::MenuItem, "Ela Tuna").click();
        settle(&mut h);
        press(&mut h, Modifiers::NONE, Key::Escape);
        press(&mut h, Modifiers::NONE, Key::Escape);
        save(&mut h, &format!("board-{name}-2-filtered"));
        click(&mut h, "Clear");
        let from = card(&h, "An offer").center();
        carry(&mut h, from, from + vec2(-120.0, -190.0));
        save(&mut h, &format!("board-{name}-3-drag"));
        press(&mut h, Modifiers::NONE, Key::Escape);
        mouse(&mut h, from, false);
        click(&mut h, "The ferry captain");
        press(&mut h, Modifiers::NONE, Key::F2);
        assert!(h.query_by_role_and_label(Role::TextInput, "Title").is_some());
        save(&mut h, &format!("board-{name}-4-edit"));
        press(&mut h, Modifiers::NONE, Key::Escape);
        h.get_by_role_and_label(Role::ListItem, "The ferry captain").click_secondary();
        settle(&mut h);
        h.get_by_role_and_label(Role::MenuItem, "Status").click();
        settle(&mut h);
        save(&mut h, &format!("board-{name}-5-menu"));
        press(&mut h, Modifiers::NONE, Key::Escape);
        press(&mut h, Modifiers::NONE, Key::Escape);
        click(&mut h, "Large");
        save(&mut h, &format!("board-{name}-0-large"));
        click(&mut h, "Outline");
        save(&mut h, &format!("board-{name}-6-outline"));
        click(&mut h, "Characters: The ferry captain");
        save(&mut h, &format!("board-{name}-7-cell"));

        let mut h = open_with(rich_book(), small, theme, true);
        click(&mut h, "Small");
        search(&mut h, "a");
        save(&mut h, &format!("board-{name}-8-small"));
        click(&mut h, "Clear");
        click(&mut h, "Outline");
        click(&mut h, "Synopsis: Suna counts the cost");
        save(&mut h, &format!("board-{name}-9-outline-small"));

        let mut h = open_with(big_book(), wide, theme, true);
        h.event(Event::PointerMoved(pos2(700.0, 500.0)));
        h.event(wheel(vec2(0.0, -900.0)));
        settle(&mut h);
        h.get_by_label_contains("Go to a chapter").click();
        settle(&mut h);
        save(&mut h, &format!("board-{name}-pinned"));
    }
}
