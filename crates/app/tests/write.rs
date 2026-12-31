//! The writing screen, used like the author does.

use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Role, Vec2, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, CommentId, Language, NodeId, NodeKind, Pos, SheetKind, Status};
use storyloom::{
    app::App,
    cx::Cx,
    prefs::Prefs,
    sample,
    session::Session,
    theme::{Theme, ThemeKind, install_fonts},
    views::write::WriteView,
};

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
    h.get_by_label("Find something to show").click();
    h.run_steps(2);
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
