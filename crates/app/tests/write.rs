//! The writing screen, used like the author does.

use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Role, Vec2, pos2, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable, by},
};
use loom_core::{Book, CommentId, Language, NodeId, NodeKind, Pos, Rgb, SheetKind, Status, TextRef};
use storyloom::{
    app::App,
    cx::{Cx, View},
    prefs::Prefs,
    sample,
    session::Session,
    theme::{Theme, ThemeKind, install_fonts},
    tree,
    views::write::WriteView,
};

#[path = "write/looks.rs"]
mod looks;
#[path = "write/zoom.rs"]
mod zoom;

type Ui = Harness<'static, Option<App>>;

fn open_at(book: Book, size: Vec2) -> Ui {
    let mut session = Some(Session::new(book, None, None));
    let mut h = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, app: &mut Option<App>| {
            let app = app.get_or_insert_with(|| App::new(ui.ctx(), Prefs::default(), session.take()));
            app.ui(ui);
        },
        None,
    );
    h.run_steps(4);
    h
}
fn open(book: Book) -> Ui {
    open_at(book, vec2(1280.0, 800.0))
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
fn select(h: &mut Ui, id: NodeId) {
    h.state_mut().as_mut().unwrap().session.as_mut().unwrap().nav.node = Some(id);
    h.run_steps(3);
}
fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(12);
}
fn row(h: &Ui, title: &str) -> Pos2 {
    h.get_by_role_and_label(Role::TreeItem, title).rect().center()
}
fn click_row(h: &mut Ui, title: &str) {
    h.get_by_role_and_label(Role::TreeItem, title).click();
    h.run_steps(12);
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
    h.event(Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    });
    h.run_steps(2);
}
fn drag(h: &mut Ui, from: Pos2, to: Pos2) {
    mouse(h, from, true);
    for i in 1..=4 {
        h.event(Event::PointerMoved(from + (to - from) * (i as f32 / 4.0)));
        h.run_steps(1);
    }
    mouse(h, to, false);
    h.run_steps(12);
}
fn titles(b: &Book) -> Vec<String> {
    b.walk().into_iter().map(|(depth, id)| format!("{}{}", "-".repeat(depth), b.node(id).title)).collect()
}

#[test]
fn a_new_scene_goes_after_the_selected_one_and_its_title_is_ready_to_type() {
    let mut h = open(sample::book());
    click(&mut h, "New scene");
    let new = selected(&h);
    assert_eq!(book(&h).scenes()[1], new);
    write(&mut h, "Işık söner");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(book(&h).node(new).title, "Işık söner");
    book(&h).check();
}

#[test]
fn shortcuts_add_scenes_and_chapters_and_walk_through_the_book() {
    let mut h = open(sample::book());
    let scenes = book(&h).scenes();
    press(&mut h, Modifiers::COMMAND | Modifiers::ALT, Key::ArrowDown);
    assert_eq!(selected(&h), scenes[1]);
    press(&mut h, Modifiers::COMMAND | Modifiers::ALT, Key::ArrowUp);
    press(&mut h, Modifiers::COMMAND | Modifiers::ALT, Key::ArrowUp);
    assert_eq!(selected(&h), scenes[0], "stops at the first scene");
    press(&mut h, Modifiers::COMMAND, Key::N);
    assert_eq!(book(&h).scenes().len(), 9);
    assert_eq!(book(&h).children(book(&h).first()).len(), 4);
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::N);
    assert_eq!(book(&h).children(book(&h).first()).len(), 5);
    assert_eq!(book(&h).children(book(&h).first())[1], selected(&h));
    assert_eq!(book(&h).scenes().len(), 10, "with a first scene");
    write(&mut h, "Yeni bölüm");
    assert_eq!(book(&h).node(selected(&h)).title, "Yeni bölüm");
}

#[test]
fn renaming_in_the_binder() {
    let mut h = open(sample::book());
    let scene = book(&h).scenes()[3];
    let at = row(&h, "An offer");
    let below = row(&h, "The Island");
    for _ in 0..2 {
        mouse(&mut h, at, true);
        mouse(&mut h, at, false);
    }
    assert_eq!(row(&h, "The Island"), below, "nothing jumps");
    let field =
        h.get_all_by_role_and_label(Role::TextInput, "Title").map(|n| n.rect()).find(|r| r.contains(at));
    let line = h.get_by_role_and_label(Role::TreeItem, "An offer").rect();
    assert!((field.unwrap().right() - line.right()).abs() < 1.0, "the field fills the row");
    write(&mut h, "Teklif");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(book(&h).node(scene).title, "Teklif");
    assert_eq!(session(&h).history.undo_label(), Some("rename"));

    press(&mut h, Modifiers::NONE, Key::F2);
    write(&mut h, "Falsch");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert_eq!(book(&h).node(scene).title, "Teklif", "Escape keeps the old title");
}

#[test]
fn the_keyboard_moves_through_the_binder() {
    let mut h = open(sample::book());
    let (chapters, scenes) = (book(&h).children(book(&h).first()).to_vec(), book(&h).scenes());
    click_row(&mut h, "Suna counts the cost");
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(selected(&h), chapters[1]);
    press(&mut h, Modifiers::NONE, Key::ArrowLeft);
    assert!(h.query_by_role_and_label(Role::TreeItem, "An offer").is_none(), "the chapter is closed");
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(selected(&h), chapters[2]);
    press(&mut h, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(selected(&h), scenes[4]);
    press(&mut h, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(selected(&h), chapters[2]);
    press(&mut h, Modifiers::NONE, Key::Delete);
    assert_eq!(book(&h).trash(), [chapters[2]]);
}

#[test]
fn a_scene_is_dragged_to_another_chapter_and_a_chapter_past_another() {
    let mut h = open(sample::book());
    let from = row(&h, "The door");
    let to = row(&h, "The ferry captain") - vec2(0.0, 14.0);
    drag(&mut h, from, to);
    let b = book(&h);
    b.check();
    assert_eq!(b.node(b.children(b.children(b.first())[1])[0]).title, "The door");

    let from = row(&h, "The Island");
    let to = row(&h, "The Letter") - vec2(0.0, 14.0);
    drag(&mut h, from, to);
    assert_eq!(book(&h).node(book(&h).children(book(&h).first())[0]).title, "The Island");
    book(&h).check();
}

#[test]
fn a_part_never_lands_in_a_chapter() {
    let mut h = open(sample::book());
    click(&mut h, "New part");
    press(&mut h, Modifiers::NONE, Key::Escape);
    let (from, to) = (row(&h, "Part 1"), row(&h, "Eleven waves"));
    drag(&mut h, from, to);
    let b = book(&h);
    b.check();
    assert!(b.children(b.first()).iter().any(|id| b.node(*id).kind == NodeKind::Part));
}

#[test]
fn trash_and_restore() {
    let mut h = open(sample::book());
    let before = titles(book(&h));
    h.get_by_role_and_label(Role::TreeItem, "An offer").click_secondary();
    h.run_steps(12);
    click(&mut h, "Move to trash");
    assert_eq!(book(&h).scenes().len(), 7);
    click(&mut h, "Trash");
    click(&mut h, "Restore An offer");
    assert_eq!(titles(book(&h)), before, "back where it was");

    let (from, to) = (row(&h, "An offer"), h.get_by_label("Trash").rect().center());
    drag(&mut h, from, to);
    assert_eq!(book(&h).trash().len(), 1);
    click(&mut h, "Empty trash…");
    click(&mut h, "Cancel");
    assert_eq!(book(&h).trash().len(), 1);
    click(&mut h, "Empty trash…");
    click(&mut h, "Empty trash");
    assert!(book(&h).trash().is_empty());
    book(&h).check();
}

#[test]
fn restoring_brings_the_story_order_back() {
    let mut h = open(sample::book());
    let (story, chapter) = (book(&h).story_order().to_vec(), row(&h, "The Island"));
    assert_ne!(story, book(&h).scenes(), "with a flashback in this chapter");
    let trash = h.get_by_label("Trash").rect().center();
    drag(&mut h, chapter, trash);
    assert!(book(&h).story_order().len() < story.len());
    click(&mut h, "Trash");
    click(&mut h, "Restore The Island");
    assert_eq!(book(&h).story_order(), story);
}

#[test]
fn the_trash_knows_the_way_back_after_opening_the_file_again() {
    let mut b = sample::series();
    let before = titles(&b);
    let scene = b.scenes()[2];
    let name = b.title_of(scene).to_owned();
    b.trash_node(scene);
    let mut h = open(serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap());
    click(&mut h, "Trash");
    click(&mut h, &format!("Restore {name}"));
    assert_eq!(titles(book(&h)), before);
    assert_eq!(selected(&h), scene);
    click(&mut h, "Undo");
    assert_eq!(book(&h).trash(), [scene]);
}

#[test]
fn the_same_field_of_two_scenes_is_two_steps() {
    let mut h = open(sample::book());
    let scenes = book(&h).scenes();
    let old = scenes.iter().map(|s| book(&h).node(*s).synopsis.clone()).collect::<Vec<_>>();
    h.get_by_role_and_label(Role::MultilineTextInput, "Synopsis").focus();
    h.run_steps(3);
    write(&mut h, "bir");
    press(&mut h, Modifiers::COMMAND | Modifiers::ALT, Key::ArrowDown);
    assert_eq!(selected(&h), scenes[1]);
    h.get_by_role_and_label(Role::MultilineTextInput, "Synopsis").focus();
    h.run_steps(3);
    write(&mut h, "iki");
    assert_ne!(book(&h).node(scenes[1]).synopsis, old[1]);
    click(&mut h, "Undo");
    assert_eq!(book(&h).node(scenes[1]).synopsis, old[1]);
    assert_ne!(book(&h).node(scenes[0]).synopsis, old[0], "only the last one");
}

#[test]
fn the_context_menu_duplicates_and_leaves_out() {
    let mut h = open(sample::book());
    h.get_by_role_and_label(Role::TreeItem, "The Letter").click_secondary();
    h.run_steps(12);
    click(&mut h, "Duplicate");
    let b = book(&h);
    b.check();
    assert_eq!((b.children(b.first()).len(), b.scenes().len()), (5, 10));
    let copy = b.node(b.children(b.first())[1]).clone();
    assert_eq!(copy.title, "The Letter");
    assert_eq!(b.node(copy.children[0]).text, b.node(b.scenes()[0]).text);
    h.get_by_role_and_label(Role::TreeItem, "An offer").click_secondary();
    h.run_steps(12);
    // The inspector has a switch with the same name.
    h.get_by_role_and_label(Role::MenuItem, "Include in export").click();
    h.run_steps(12);
    let b = book(&h);
    assert!(b.scenes().iter().any(|s| b.node(*s).title == "An offer" && b.node(*s).exclude));
}

#[test]
fn searching_filters_the_titles() {
    let mut h = open(sample::book());
    h.get_by_label("Search titles").click();
    h.run_steps(2);
    write(&mut h, "offer");
    assert!(h.query_by_role_and_label(Role::TreeItem, "An offer").is_some());
    assert!(h.query_by_role_and_label(Role::TreeItem, "Kızılada").is_some(), "with its chapter");
    assert!(h.query_by_role_and_label(Role::TreeItem, "Low tide").is_none());
    write(&mut h, "xyz");
    assert!(h.query_by_label("No title matches.").is_some());
    click(&mut h, "Clear search");
    assert!(h.query_by_role_and_label(Role::TreeItem, "Low tide").is_some());
}

#[test]
fn searching_knows_which_letters_are_the_same() {
    let mut b = sample::book();
    b.language = Language::German;
    let first = b.scenes()[0];
    b.node_mut(first).title = "Lange Straße".into();
    let mut h = open(b);
    h.get_by_label("Search titles").click();
    h.run_steps(2);
    write(&mut h, "strasse");
    assert!(h.query_by_role_and_label(Role::TreeItem, "Lange Straße").is_some());
}

#[test]
fn the_picker_creates_a_character() {
    let mut h = open(sample::book());
    let scene = selected(&h);
    click(&mut h, "Add: Characters");
    write(&mut h, "Deniz");
    click(&mut h, "Create “Deniz”");
    let b = book(&h);
    let deniz = b.sheets.iter().find(|(_, s)| s.name == "Deniz").unwrap();
    assert_eq!(deniz.1.kind, SheetKind::Character);
    assert!(b.node(scene).characters.contains(deniz.0));

    // The list stays open: the next one is picked with the keyboard.
    let known = b.node(scene).characters.len();
    write(&mut h, "ilyas");
    write(&mut h, " yok");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(book(&h).node(scene).characters.len(), known + 1);
    assert_eq!(session(&h).history.undo_label(), Some("characters"));
}

#[test]
fn the_inspector_changes_the_plan_of_the_scene() {
    let mut h = open(sample::book());
    let scene = selected(&h);
    h.get_by_label("Suna Tuna").click();
    h.run_steps(3);
    assert_eq!(book(&h).node(scene).characters.len(), 1);
    h.get_by_role_and_label(Role::Button, "Status").click();
    h.run_steps(12);
    click(&mut h, "Draft");
    assert_eq!(book(&h).node(scene).status, Status::Draft);
    h.get_by_role_and_label(Role::MultilineTextInput, "Synopsis").click();
    h.run_steps(2);
    write(&mut h, "Ah. ");
    assert!(book(&h).node(scene).synopsis.contains("Ah. "));
    h.get_by_label("Goal and export").scroll_to_me();
    h.run_steps(3);
    click(&mut h, "Goal and export");
    h.get_by_role_and_label(Role::TextInput, "Word goal").scroll_to_me();
    h.run_steps(3);
    h.get_by_role_and_label(Role::TextInput, "Word goal").click();
    h.run_steps(2);
    write(&mut h, "12a0");
    assert_eq!(book(&h).node(scene).word_goal, Some(120));
}

#[test]
fn scene_chapter_or_whole_book() {
    let mut h = open_at(sample::book(), vec2(1440.0, 900.0));
    assert!(h.query_by_label_contains("Chapter 1 · The Letter").is_some());
    h.get_by_role_and_label(Role::RadioButton, "Chapter").click();
    h.run_steps(12);
    assert!(h.query_by_label("Chapter 1 · 2 scenes").is_some());
    h.get_by_role_and_label(Role::RadioButton, "Whole book").click();
    h.run_steps(12);
    assert!(h.query_by_label("Whole book · 8 scenes").is_some());
    h.get_by_role_and_label(Role::RadioButton, "Scene").click();
    h.run_steps(12);
    assert!(h.query_by_label_contains("Chapter 1 · The Letter").is_some());

    // A chapter picked in the binder shows its scenes; the next scene is on its own again.
    click_row(&mut h, "Kızılada");
    assert!(h.query_by_label("Chapter 2 · 2 scenes").is_some());
    click_row(&mut h, "An offer");
    assert!(h.query_by_label_contains("Chapter 2 · Kızılada").is_some());
}

#[test]
fn focus_mode_hides_everything_until_escape() {
    let mut h = open(sample::book());
    click(&mut h, "Focus mode");
    assert!(session(&h).nav.focus);
    assert!(h.query_by_label("Binder").is_none());
    assert!(h.query_by_role_and_label(Role::TreeItem, "An offer").is_none());
    h.hover_at(pos2(600.0, 400.0));
    h.run_steps(20);
    assert!(h.query_by_label("Leave focus mode").is_none());
    h.hover_at(pos2(600.0, 2.0));
    h.run_steps(20);
    click(&mut h, "Leave focus mode");
    assert!(!session(&h).nav.focus);
    click(&mut h, "Focus mode");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(!session(&h).nav.focus);
    assert!(h.query_by_label("Binder").is_some());
}

#[test]
fn panels_hide_and_share_a_narrow_window() {
    let mut h = open(sample::book());
    press(&mut h, Modifiers::COMMAND, Key::Backslash);
    h.run_steps(20);
    assert!(h.query_by_role_and_label(Role::TreeItem, "An offer").is_none());
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::I);
    h.run_steps(20);
    assert!(h.query_by_role_and_label(Role::MultilineTextInput, "Synopsis").is_none());

    let mut h = open_at(sample::book(), vec2(820.0, 600.0));
    assert!(h.query_by_role_and_label(Role::TreeItem, "An offer").is_some());
    assert!(h.query_by_role_and_label(Role::MultilineTextInput, "Synopsis").is_none());
    click(&mut h, "Inspector");
    h.run_steps(20);
    assert!(h.query_by_role_and_label(Role::TreeItem, "An offer").is_none());
    assert!(h.query_by_role_and_label(Role::MultilineTextInput, "Synopsis").is_some());
    let right = h.get_by_label("Inspector").rect().right();
    assert!(right <= 820.0, "the toolbar fits");
}

#[test]
fn something_else_beside_the_text() {
    let mut h = open(sample::book());
    click(&mut h, "Show something beside it");
    write(&mut h, "holt");
    h.get_by_role_and_label(Role::MenuItem, "Dr Holt").click();
    h.run_steps(12);
    assert!(h.query_by_label("Open in World").is_some());
    let before = h.get_by_label("Open in World").rect().left();
    let at = h.get_by_label("Divider").rect().center();
    drag(&mut h, at, at - vec2(60.0, 0.0));
    let moved = before - h.get_by_label("Open in World").rect().left();
    assert!((moved - 60.0).abs() < 8.0, "the divider follows the mouse, not {moved}");
    click(&mut h, "Show something else");
    h.get_by_role_and_label(Role::MenuItem, "Low tide").click();
    h.run_steps(12);
    assert!(h.query_by_label("Open in World").is_none());
    click(&mut h, "Close this side");
    assert!(h.query_by_label("Close this side").is_none());
}

#[test]
fn an_empty_book_offers_a_first_chapter() {
    let mut h = open(Book::default());
    click(&mut h, "Add a chapter");
    assert_eq!(book(&h).scenes().len(), 1);
    book(&h).check();
}

fn big_book() -> Book {
    let mut b = Book::new("Uzun", "", Language::Turkish);
    for c in 0..40 {
        let chapter = b.add_node(b.first(), usize::MAX, NodeKind::Chapter, "").unwrap();
        for s in 0..15 {
            let title = format!("Bölüm {c} Sahne {s} ışık");
            b.add_node(chapter, usize::MAX, NodeKind::Scene, &title).unwrap();
        }
    }
    b
}

#[test]
fn a_big_book_draws_only_the_rows_on_screen() {
    let b = big_book();
    let last = *b.scenes().last().unwrap();
    let mut h = open(b);
    assert!(h.get_all_by_role(Role::TreeItem).count() < 40);
    select(&mut h, last);
    assert!(h.query_by_role_and_label(Role::TreeItem, "Bölüm 39 Sahne 14 ışık").is_some());
}

#[test]
fn dragging_to_the_edge_scrolls_on() {
    let mut h = open(big_book());
    let title = "Bölüm 0 Sahne 0 ışık";
    let from = row(&h, title);
    let edge = pos2(from.x, h.get_by_label("Trash").rect().top() - 16.0);
    mouse(&mut h, from, true);
    for y in [from.y + 20.0, edge.y - 40.0, edge.y] {
        h.event(Event::PointerMoved(pos2(from.x, y)));
        h.run_steps(2);
    }
    assert!(h.query_by_role_and_label(Role::TreeItem, "Bölüm 4 Sahne 0 ışık").is_none());
    h.run_steps(300);
    mouse(&mut h, edge, false);
    let b = book(&h);
    b.check();
    let place = b.scenes().iter().position(|s| b.node(*s).title == title).unwrap();
    assert!(place > 40, "it went only to {place}");
}

#[test]
fn a_new_comment_opens_in_the_inspector() {
    let mut b = sample::book();
    let scene = b.scenes()[0];
    let id: CommentId = b.new_id();
    let text = &mut b.node_mut(scene).text;
    text.format(Pos::new(0, 0)..Pos::new(0, 7), |f| f.comment = Some(id));
    // Without the app around it, to reach the editor.
    let (mut view, mut ready) = (WriteView::default(), false);
    let mut h = Harness::builder().with_size(vec2(1280.0, 800.0)).build_ui_state(
        move |ui, session: &mut Session| {
            let theme = Theme::of(ThemeKind::Light);
            if !std::mem::replace(&mut ready, true) {
                install_fonts(ui.ctx());
                theme.apply(ui.ctx());
                return;
            }
            let mut cx = Cx {
                book: &mut session.book,
                history: &mut session.history,
                revision: &mut session.revision,
                counts: &mut session.counts,
                images: &mut session.images,
                speller: &session.speller,
                prefs: &mut Prefs::default(),
                theme,
                nav: &mut session.nav,
                commands: &mut vec![],
            };
            view.editor.open_comment = cx.book.comments.contains_key(&id).then_some(id);
            view.ui(ui, &mut cx);
        },
        Session::new(b, None, None),
    );
    h.run_steps(6);
    h.state_mut().book.comments.insert(id, Default::default());
    h.run_steps(12);
    h.event(Event::Text("Hangi kapı?".into()));
    h.run_steps(3);
    assert_eq!(h.state().book.comments[&id].text, "Hangi kapı?");
    h.get_by_label("Resolve").click();
    h.run_steps(12);
    assert!(h.state().book.comments[&id].resolved);
    h.get_by_label("Delete comment").click();
    h.run_steps(12);
    let b = &h.state().book;
    assert!(b.comments.is_empty());
    assert!(b.node(scene).text.para(0).marks.is_empty());
}

// --- a series --------------------------------------------------------------------------------

/// Two books with a chapter each: "Salt" with "Tide", "Ash" with "Ember".
fn two_books() -> (Book, [NodeId; 2]) {
    let mut b = Book::new("Salt", "Defne", Language::EnglishUs);
    b.title = "The Isles".into();
    let one = b.first();
    let tide = b.children(one)[0];
    b.node_mut(tide).title = "Tide".into();
    let (two, _) = tree::add(&mut b, None, NodeKind::Volume).unwrap();
    *b.title_mut(two) = "Ash".into();
    let ember = b.children(two)[0];
    b.node_mut(ember).title = "Ember".into();
    *b.text_mut(TextRef::Scene(b.scenes()[0])).unwrap() = "one two three".into();
    *b.text_mut(TextRef::Scene(b.scenes()[1])).unwrap() = "four five".into();
    (b, [one, two])
}
fn book_menu(h: &mut Ui, title: &str, item: &str) {
    h.get_by_role_and_label(Role::TreeItem, title).click_secondary();
    h.run_steps(12);
    h.get_by_role_and_label(Role::MenuItem, item).click();
    h.run_steps(12);
}
fn undo(h: &mut Ui) {
    click(h, "Undo");
}

#[test]
fn a_chapter_is_dragged_into_another_book() {
    let (b, [one, two]) = two_books();
    let tide = b.children(one)[0];
    let mut h = open(b);
    let (from, to) = (row(&h, "Tide"), row(&h, "Ember"));
    drag(&mut h, from, pos2(to.x, to.y - 13.0));
    assert_eq!(book(&h).children(two)[0], tide);
    assert!(book(&h).children(one).is_empty());
    book(&h).check();
    undo(&mut h);
    assert_eq!(book(&h).children(one), [tide]);
}

#[test]
fn books_are_added_folded_and_moved_in_the_binder() {
    let (b, [one, two]) = two_books();
    let mut h = open(b);
    click(&mut h, "Close Salt");
    assert!(h.query_by_role_and_label(Role::TreeItem, "Tide").is_none());
    assert!(h.query_by_role_and_label(Role::TreeItem, "Ember").is_some());

    book_menu(&mut h, "Salt", "Move down");
    assert_eq!(book(&h).volumes(), [two, one]);
    book_menu(&mut h, "Salt", "Move up");
    assert_eq!(book(&h).volumes(), [one, two]);
    undo(&mut h);
    assert_eq!(book(&h).volumes(), [two, one]);

    click(&mut h, "New book in this series");
    let new = selected(&h);
    assert_eq!(book(&h).volumes(), [two, one, new]);
    write(&mut h, "Kış");
    assert_eq!(book(&h).title_of(new), "Kış", "its title is ready to type");
    assert_eq!(book(&h).volume(new).info.author, "Defne");
    assert_eq!(book(&h).scenes_in(new).len(), 1);
    book(&h).check();
}

#[test]
fn a_book_goes_to_the_trash_after_a_question_and_comes_back() {
    let (b, [one, two]) = two_books();
    let mut h = open(b);
    book_menu(&mut h, "Ash", "Move to trash");
    assert_eq!(book(&h).volumes(), [one, two], "asks first");
    assert!(h.query_by_label_contains("1 scene, 2 words").is_some());
    click(&mut h, "Cancel");
    assert_eq!(book(&h).volumes(), [one, two]);

    book_menu(&mut h, "Ash", "Move to trash");
    click(&mut h, "Move to trash");
    assert_eq!((book(&h).volumes(), book(&h).trash()), (&[one][..], &[two][..]));
    assert!(h.query_by_role_and_label(Role::TreeItem, "Salt").is_none(), "one book needs no row");
    click(&mut h, "Trash");
    click(&mut h, "Restore Ash");
    assert_eq!(book(&h).volumes(), [one, two]);
    book(&h).check();
    undo(&mut h);
    undo(&mut h);
    assert_eq!((book(&h).volumes(), book(&h).trash().len()), (&[one, two][..], 0));
}

#[test]
fn the_inspector_knows_what_belongs_to_a_book() {
    let (b, [_, two]) = two_books();
    let mut h = open(b);
    click_row(&mut h, "Ash");
    assert!(h.query_by_label_contains("2 words  ·  1 scene").is_some());
    let field = |h: &mut Ui, name: &str, text: &str| {
        h.get_by_role_and_label(Role::TextInput, name).focus();
        h.run_steps(3);
        write(h, text);
    };
    field(&mut h, "Subtitle", "Küller");
    field(&mut h, "Word goal", "40000");
    click(&mut h, "Colour 5");
    let b = book(&h);
    assert_eq!(b.volume(two).info.subtitle, "Küller");
    assert_eq!(b.node(two).word_goal, Some(40000));
    assert_eq!(b.volume(two).color, Some(Rgb::PALETTE[4]));
    undo(&mut h);
    assert_eq!(book(&h).volume(two).color, None);
    assert_eq!(book(&h).node(two).word_goal, Some(40000));
    click(&mut h, "Publishing details");
    assert_eq!(session(&h).nav.view, View::Publish);
}

#[test]
fn the_line_below_the_text_counts_scene_book_and_series() {
    let (mut b, [one, _]) = two_books();
    b.node_mut(one).word_goal = Some(1000);
    let mut h = open_at(b, vec2(1440.0, 800.0));
    for text in ["Scene 3", "Book 3 of 1,000 words", "All books 5"] {
        assert!(h.query_by_label(text).is_some(), "{text}");
    }
    click_row(&mut h, "Ember");
    assert!(h.query_by_label("Book 2 words").is_some(), "the book she is in");
    let h = open(sample::book());
    assert!(h.query_by_label_contains("All books ").is_none());
    assert!(h.query_by_label("New book in this series").is_none(), "one book stays simple");
}

#[test]
fn the_binder_makes_way_for_the_page_beside_the_find_panel() {
    let binder = |h: &Ui| h.query_by_role_and_label(Role::TreeItem, "An offer").is_some();
    let mut h = open_at(sample::book(), vec2(1160.0, 800.0));
    assert!(binder(&h));
    press(&mut h, Modifiers::COMMAND, Key::F);
    h.run_steps(20);
    assert!(!binder(&h));
    press(&mut h, Modifiers::COMMAND, Key::Backslash);
    h.run_steps(20);
    assert!(binder(&h), "unless she wants it");
    press(&mut h, Modifiers::COMMAND, Key::Backslash);
    h.run_steps(20);
    assert!(!binder(&h));

    let mut h = open_at(sample::book(), vec2(1160.0, 800.0));
    press(&mut h, Modifiers::COMMAND, Key::F);
    h.run_steps(20);
    assert!(!binder(&h));
    press(&mut h, Modifiers::NONE, Key::Escape);
    h.run_steps(20);
    assert!(binder(&h), "it comes back by itself");
    let mut h = open_at(sample::book(), vec2(1280.0, 800.0));
    press(&mut h, Modifiers::COMMAND, Key::F);
    h.run_steps(20);
    assert!(binder(&h), "there is room for all");
}

#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_writing_in_a_long_series() {
    use eframe::egui::{Context, RawInput, Rect};
    let ctx = Context::default();
    let session = Session::new(sample::huge(5), None, None);
    let mut app = App::new(&ctx, Prefs::default(), Some(session));
    let mut times: Vec<_> = (0..200)
        .map(|frame| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 900.0))),
                time: Some(f64::from(frame) / 60.0),
                events: vec![Event::PointerMoved(pos2(200.0, 200.0 + (frame % 300) as f32))],
                ..Default::default()
            };
            let start = std::time::Instant::now();
            let out = ctx.run_ui(input, |ui| app.ui(ui));
            assert!(!ctx.tessellate(out.shapes, 2.0).is_empty());
            start.elapsed()
        })
        .collect();
    times.sort();
    println!("a frame of writing beside 3,000 scenes: median {:?}, worst {:?}", times[100], times[197]);
    assert!(times[100].as_secs_f32() < 0.004, "{:?}", times[100]);
}

/// The text field of this name in the writing screen, such as the text itself or the notes.
fn write_in(h: &mut Ui, name: &str, text: &str) {
    h.get_by_role_and_label(Role::MultilineTextInput, name).focus();
    h.run_steps(3);
    press(h, Modifiers::COMMAND, Key::End);
    write(h, text);
}

#[test]
fn undo_in_the_notes_puts_the_cursor_where_the_change_was() {
    let mut h = open(sample::book());
    let scenes = book(&h).scenes();
    click(&mut h, "Notes");
    write_in(&mut h, "Notes", "Işık nereden");
    press(&mut h, Modifiers::NONE, Key::Enter);
    press(&mut h, Modifiers::NONE, Key::End);
    write(&mut h, "geliyor");
    let notes = |h: &Ui| book(h).node(scenes[0]).notes.plain();
    let before = notes(&h);
    // She clicks somewhere else in the notes, then undoes twice and writes on.
    press(&mut h, Modifiers::COMMAND, Key::Home);
    press(&mut h, Modifiers::COMMAND, Key::Z);
    h.run_steps(4);
    write(&mut h, "gelir");
    assert_eq!(notes(&h), before.replace("geliyor", "gelir"));

    // From another scene and another tab: the notes open, and the button works, too.
    select(&mut h, scenes[3]);
    click(&mut h, "Comments");
    click(&mut h, "Undo");
    h.run_steps(6);
    assert_eq!(selected(&h), scenes[0]);
    write(&mut h, "geldi");
    assert_eq!(notes(&h), before.replace("geliyor", "geldi"));
    book(&h).check();
}

#[test]
fn redo_puts_the_cursor_where_the_change_was() {
    let mut h = open(sample::book());
    let scene = book(&h).scenes()[0];
    let name = book(&h).title_of(scene).to_owned();
    let start = book(&h).node(scene).text.plain();
    write_in(&mut h, &name, " Işık");
    press(&mut h, Modifiers::COMMAND, Key::Home);
    press(&mut h, Modifiers::COMMAND, Key::Z);
    press(&mut h, Modifiers::COMMAND, Key::Home);
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
    h.run_steps(3);
    write(&mut h, "lar");
    assert_eq!(book(&h).node(scene).text.plain(), format!("{start} Işıklar"));
}

#[test]
fn undo_beside_the_text_stays_beside_the_text() {
    let mut h = open(sample::book());
    let scenes = book(&h).scenes();
    let other = book(&h).title_of(scenes[1]).to_owned();
    click(&mut h, "Show something beside it");
    h.get_by_role_and_label(Role::MenuItem, &other).click();
    h.run_steps(6);
    let start = book(&h).node(scenes[1]).text.plain();
    write_in(&mut h, &other, " Bir");
    press(&mut h, Modifiers::COMMAND, Key::Home);
    press(&mut h, Modifiers::COMMAND, Key::Z);
    h.run_steps(4);
    write(&mut h, " İki");
    assert_eq!(book(&h).node(scenes[1]).text.plain(), format!("{start} İki"));
    assert_eq!(selected(&h), scenes[0], "the scene on the left stays");
}

#[test]
fn a_manuscript_can_be_imported_from_the_binder() {
    let mut h = open(sample::book());
    let new = h.get_by_label("New scene").rect();
    let import = h.get_by_label("Import a manuscript or table…").rect();
    assert!((new.center().y - import.center().y).abs() < 1.0, "beside the buttons that add something");
    click(&mut h, "Import a manuscript or table…");
    assert!(h.ctx.memory(|m| m.top_modal_layer().is_some()));
}

/// Everything with a name in the toolbar and the status bar, except what holds other things.
fn bars(h: &Ui) -> Vec<(String, Rect)> {
    let small = |n: &egui_kittest::kittest::AccessKitNode| {
        matches!(n.role(), Role::Button | Role::RadioButton | Role::Label)
    };
    let height = h.ctx.content_rect().height();
    let nodes = h.query_all(by().predicate(small));
    let named = nodes.filter_map(|n| Some((n.accesskit_node().label().or(n.value())?, n.rect())));
    let left = h.get_by_label("Binder").rect().left();
    named
        .filter(|(_, r)| r.center().x >= left - 1.0)
        .filter(|(_, r)| (52.0..98.0).contains(&r.center().y) || r.center().y > height - 26.0)
        .collect()
}

#[test]
fn nothing_overlaps_at_any_width() {
    at_every_width(false);
}
#[test]
fn nothing_overlaps_at_any_width_beside_the_find_panel() {
    at_every_width(true);
}
fn at_every_width(find: bool) {
    let mut project = sample::series();
    project.goals.daily_words = Some(1500);
    {
        let mut h = open_at(project.clone(), vec2(820.0, 560.0));
        if find {
            press(&mut h, Modifiers::COMMAND, Key::F);
        }
        for width in (820..=1420).step_by(30) {
            h.set_size(vec2(width as f32, 560.0));
            h.run_steps(16);
            for toggle in [None, Some("Inspector"), Some("Binder")] {
                if let Some(name) = toggle {
                    click(&mut h, name);
                    h.run_steps(8);
                }
                let all = bars(&h);
                let what = format!("{width} wide, find: {find}, after {toggle:?}");
                assert!(all.iter().any(|b| b.0.starts_with("Today")), "{what}: {all:?}");
                for (i, (name, a)) in all.iter().enumerate() {
                    assert!(a.right() <= width as f32, "{what}: {name} is cut off");
                    for (other, b) in &all[i + 1..] {
                        let both = a.intersect(*b);
                        let apart = both.width() <= 0.5 || both.height() <= 0.5;
                        assert!(apart, "{what}: {name} {a:?} and {other} {b:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn parts_of_the_inspector_fold_away_and_stay_so() {
    let mut h = open(sample::book());
    let scenes = book(&h).scenes();
    assert!(h.query_by_label("Add: Characters").is_some());
    assert!(h.query_by_role_and_label(Role::TextInput, "Word goal").is_none());
    click(&mut h, "People and place");
    click(&mut h, "Goal and export");
    select(&mut h, scenes[2]);
    h.run_steps(10);
    assert!(h.query_by_label("Add: Characters").is_none());
    assert!(h.query_by_role_and_label(Role::TextInput, "Word goal").is_some());
}

/// `cargo test -p storyloom --test write -- --ignored pictures` writes target/shots/write-*.png.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let only = std::env::var("SHOTS").unwrap_or_default();
    let mut project = sample::series();
    project.goals.daily_words = Some(1500);
    let scenes = project.scenes();
    let n = project.node_mut(scenes[1]);
    n.title = "The long night in which Suna finally counts what the lighthouse has cost her".into();
    (n.synopsis, n.word_goal) = ("Suna adds up what the lighthouse costs.".into(), Some(2000));
    n.before = "She trusts the harbour master.".into();
    n.after = "She knows he lied.".into();
    n.text.format(Pos::new(0, 4)..Pos::new(0, 60), |f| f.highlight = Some(loom_core::Highlight::Yellow));
    let at = TextRef::Scene(scenes[1]);
    for (from, to, words) in [(70, 130, "Too early to say this?"), (150, 190, "")] {
        let id: CommentId = project.new_id();
        let created = "2027-03-04T09:30".into();
        let comment = loom_core::Comment { text: words.into(), created, ..Default::default() };
        project.comments.insert(id, comment);
        project.text_mut(at).unwrap().format(Pos::new(0, from)..Pos::new(0, to), |f| f.comment = Some(id));
    }
    let note = project.add_sheet(SheetKind::Note, "What the letters say");
    project.sheet_mut(note).unwrap().notes =
        "Three letters, one of them never sent.\nThe seal is broken.".into();
    type Act = fn(&mut Ui);
    let find: Act = |h| {
        press(h, Modifiers::COMMAND, Key::F);
        write(h, "harbour");
    };
    let shots: [(&str, Vec2, Act); 11] = [
        ("page", vec2(1280.0, 800.0), |h| {
            let name = "The long night in which Suna finally counts what the lighthouse has cost her";
            h.get_by_role_and_label(Role::MultilineTextInput, name).focus();
            h.run_steps(3);
            press(h, Modifiers::COMMAND | Modifiers::SHIFT, Key::ArrowDown);
        }),
        ("find", vec2(1280.0, 800.0), find),
        ("find-small", vec2(820.0, 560.0), find),
        ("small", vec2(900.0, 600.0), |_| {}),
        ("folded", vec2(1280.0, 800.0), |h| {
            for name in ["People and place", "Plot and labels", "What changes", "Goal and export"] {
                click(h, name);
            }
        }),
        ("comments", vec2(1280.0, 800.0), |h| click(h, "Comments")),
        ("notes", vec2(1280.0, 800.0), |h| click(h, "Notes")),
        ("beside", vec2(1280.0, 800.0), |h| {
            click(h, "Show something beside it");
            write(h, "letters say");
            h.run_steps(6);
            h.get_by_role_and_label(Role::MenuItem, "What the letters say").click();
            h.run_steps(12);
        }),
        ("whole", vec2(1280.0, 800.0), |h| click(h, "Whole book")),
        ("focus", vec2(1280.0, 800.0), |h| click(h, "Focus mode")),
        ("book", vec2(1280.0, 800.0), |h| click_row(h, "The Salt Road")),
    ];
    let themes =
        [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")];
    for (name, size, act) in shots.into_iter().filter(|s| s.0.contains(&only)) {
        for (theme, suffix) in themes {
            let mut session = Some(Session::new(project.clone(), None, None));
            session.as_mut().unwrap().nav.node = Some(scenes[1]);
            let mut h = Harness::builder()
                .with_size(size)
                .with_pixels_per_point(1.5)
                .with_step_dt(1.0 / 60.0)
                .wgpu()
                .build_ui_state(
                    move |ui, app: &mut Option<App>| {
                        let prefs = Prefs { theme, ..Prefs::default() };
                        app.get_or_insert_with(|| App::new(ui.ctx(), prefs, session.take())).ui(ui);
                    },
                    None,
                );
            h.run_steps(6);
            act(&mut h);
            h.run_steps(30);
            h.render().unwrap().save(dir.join(format!("write-{name}-{suffix}.png"))).unwrap();
        }
    }
}
