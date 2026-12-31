//! Footnotes, tables, screenplays and the marks of an editor in the whole app.

use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Role, Vec2, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use loom_core::*;
use std::{sync::Arc, time::Instant};
use storyloom::{app::App, clock, prefs::Prefs, session::Session, theme::ThemeKind, views::write::WriteView};

#[path = "extras/pictures.rs"]
mod pictures;
#[path = "extras/speed.rs"]
mod speed;

type Ui = Harness<'static, Option<App>>;

fn open_with(book: Book, size: Vec2, prefs: Prefs) -> Ui {
    clock::fix("2027-02-01T10:00");
    let mut first = Some((Session::new(book, None, None), prefs));
    let mut h = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, app: &mut Option<App>| {
            if let Some((session, prefs)) = first.take() {
                *app = Some(App::new(ui.ctx(), prefs, Some(session)));
            }
            app.as_mut().unwrap().ui(ui);
        },
        None,
    );
    h.run_steps(6);
    h
}
fn open(book: Book) -> Ui {
    open_with(book, vec2(1280.0, 800.0), Prefs::default())
}
fn session(h: &Ui) -> &Session {
    h.state().as_ref().unwrap().session.as_ref().unwrap()
}
fn book(h: &Ui) -> &Book {
    let book = &session(h).book;
    book.check();
    book
}
fn view(h: &mut Ui) -> &mut WriteView {
    &mut h.state_mut().as_mut().unwrap().views.write
}
fn select(h: &mut Ui, at: TextRef, range: std::ops::Range<Pos>) {
    view(h).editor.select(at, range);
    h.run_steps(6);
}
fn press(h: &mut Ui, m: Modifiers, key: Key) {
    h.key_press_modifiers(m, key);
    h.run_steps(8);
}
fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(25);
}
fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(12);
}
fn right_click(h: &mut Ui, pos: Pos2) {
    h.hover_at(pos);
    for pressed in [true, false] {
        let modifiers = Modifiers::NONE;
        h.event(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers });
    }
    h.run_steps(6);
}
fn undo(h: &mut Ui) {
    press(h, Modifiers::COMMAND, Key::Z);
}
fn p(para: usize, byte: usize) -> Pos {
    Pos::new(para, byte)
}
fn words(h: &Ui, scene: NodeId) -> String {
    book(h).node(scene).text.readable().join("\n")
}

/// A paragraph with a footnote behind every “^”.
fn noted(s: &str, notes: &[&str]) -> Para {
    let mut p = Para::default();
    for (i, part) in s.split('^').enumerate() {
        if i > 0 {
            p.push_note(Arc::new(notes[i - 1].into()), Format::default());
        }
        p.push(part, Format::default());
    }
    p
}
fn table(rows: &[&str], caption: &str) -> Para {
    let rows = rows.iter().map(|r| r.split('|').map(Text::from).collect()).collect();
    Para::table(Table { rows, header: true, widths: vec![] }, caption)
}
fn play(kind: Screen, s: &str) -> Para {
    Para::of(ParaKind::Screen(kind), s)
}

/// A scene with everything there is, and one after it.
fn full() -> (Book, [NodeId; 2]) {
    let mut b = Book::new("Tuz Yolu", "", Language::Turkish);
    let one = b.scenes()[0];
    let chapter = b.parent(one).unwrap();
    let two = b.add_node(chapter, 9, NodeKind::Scene, "Dönüş").unwrap();
    b.node_mut(one).title = "Liman".into();
    b.node_mut(one).text = vec![
        noted("Liman boştu.^ Fener söndü.", &["Tuz vergisinden beri fener yok."]),
        table(&["Tekne|Sahibi", "Yakamoz|Halil fener"], "Defter"),
        play(Screen::Character, "Suna"),
        play(Screen::Dialogue, "Üç tekne."),
        Para::plain("Gece çöktü."),
    ]
    .into();
    b.node_mut(two).text = vec![noted("Geri döndü.^", &["Kimse sormadı."])].into();
    (b, [one, two])
}
fn mark(b: &mut Book, at: TextRef, words: &str, note: &str, change: Option<Edit>) -> CommentId {
    let id = b.new_id();
    let from = Some(Remark { author: "Deniz Aksoy".into(), change });
    let comment =
        Comment { text: note.into(), created: "2027-01-31T18:20".into(), from, ..Comment::default() };
    b.comments.insert(id, comment);
    let t = b.text_mut(at).unwrap();
    let (para, byte) =
        t.paras().iter().enumerate().find_map(|(i, p)| Some((i, p.text.find(words)?))).unwrap();
    t.format(p(para, byte)..p(para, byte + words.len()), |f| f.comment = Some(id));
    id
}
fn edited() -> (Book, [NodeId; 2]) {
    let (mut b, [one, two]) = full();
    let note = TextRef::Inner(one, Inner { para: 0, part: Part::Note(0) });
    mark(&mut b, TextRef::Scene(one), "boştu", "", Some(Edit::Replaced("ıssızdı".into())));
    mark(&mut b, note, "beri ", "", Some(Edit::Inserted));
    mark(&mut b, TextRef::Scene(one), "Gece", "Neden gece?", None);
    mark(&mut b, TextRef::Scene(two), "döndü", "Daha kısa.", Some(Edit::Deleted(" sessizce".into())));
    (b, [one, two])
}

#[test]
fn changes_of_an_editor_are_kept_or_taken_back() {
    let (b, [one, _]) = edited();
    let mut h = open(b);
    select(&mut h, TextRef::Scene(one), p(0, 7)..p(0, 7));
    assert!(h.query_by_label("3 changes by an editor").is_some());
    assert!(h.query_by_label("Instead of “ıssızdı”").is_some());
    assert!(h.query_all_by_label("Deniz Aksoy · 31 January 2027, 18:20").count() >= 3);
    let back: Vec<_> = h.get_all_by_label("Take back").map(|n| n.rect().center()).collect();
    assert_eq!(back.len(), 2);
    h.get_all_by_label("Take back").next().unwrap().click();
    h.run_steps(12);
    assert!(words(&h, one).starts_with("Liman ıssızdı. [Tuz vergisinden beri fener yok.]"));
    assert_eq!(book(&h).comments.len(), 3);
    click(&mut h, "Take back");
    assert!(words(&h, one).starts_with("Liman ıssızdı. [Tuz vergisinden fener yok.]"));
    undo(&mut h);
    undo(&mut h);
    assert!(words(&h, one).starts_with("Liman boştu. [Tuz vergisinden beri fener yok.]"));
    h.get_all_by_label("Keep").next().unwrap().click();
    h.run_steps(12);
    assert!(words(&h, one).starts_with("Liman boştu."));
    assert_eq!(book(&h).comments.len(), 3);
}

#[test]
fn next_and_previous_go_through_the_whole_book() {
    let (b, [one, two]) = edited();
    let mut h = open(b);
    select(&mut h, TextRef::Scene(one), p(0, 0)..p(0, 0));
    view(&mut h).show_notes();
    h.run_steps(4);
    click(&mut h, "Comments");
    let mut seen = vec![];
    for _ in 0..5 {
        click(&mut h, "Next in the book");
        let (at, range) = view(&mut h).editor.selection().unwrap();
        seen.push(book(&h).text(at).unwrap().slice(range).plain());
        let scene = session(&h).nav.node.unwrap();
        assert_eq!(scene, if seen.len() == 4 { two } else { one });
    }
    // Four of them, and round again.
    assert_eq!(seen, ["boştu", "beri ", "Gece", "döndü", "boştu"]);
    click(&mut h, "Previous in the book");
    assert_eq!(session(&h).nav.node, Some(two));
}

#[test]
fn all_changes_are_kept_as_one_step() {
    let (b, [one, _]) = edited();
    let before = b.comments.len();
    let mut h = open(b);
    select(&mut h, TextRef::Scene(one), p(0, 7)..p(0, 7));
    click(&mut h, "Keep all changes");
    click(&mut h, "Keep all in this scene");
    assert_eq!(book(&h).comments.len(), before - 2, "those of the other scene wait");
    undo(&mut h);
    assert_eq!(book(&h).comments.len(), before);
    click(&mut h, "Keep all changes");
    click(&mut h, "Keep all in the book");
    let left: Vec<_> = book(&h).comments.values().map(|c| c.text.as_str()).collect();
    assert_eq!(left, ["Neden gece?", "Daha kısa."]);
    assert!(book(&h).comments.values().all(|c| c.from.as_ref().unwrap().change.is_none()));
    undo(&mut h);
    assert_eq!(book(&h).comments.len(), before);
}

#[test]
fn a_change_is_settled_at_the_words() {
    let (b, [one, _]) = edited();
    let mut h = open(b);
    select(&mut h, TextRef::Scene(one), p(0, 0)..p(0, 0));
    // The first line begins 40 below the title; the mouse is on “boştu”.
    let line = h.get_by_label("Footnote 1").rect();
    let on = Pos2::new(line.left() - 30.0, line.center().y + 6.0);
    h.hover_at(on);
    h.run_steps(60);
    assert!(h.query_all_by_label("Instead of “ıssızdı”").count() > 0, "hovering tells what was there");
    right_click(&mut h, on);
    click(&mut h, "Take this change back");
    assert!(words(&h, one).starts_with("Liman ıssızdı."));
    undo(&mut h);
    assert!(words(&h, one).starts_with("Liman boştu."));
}

#[test]
fn find_looks_into_footnotes_and_cells_and_replaces_there() {
    let (b, [one, _]) = full();
    let mut h = open(b);
    select(&mut h, TextRef::Scene(one), p(0, 0)..p(0, 0));
    press(&mut h, Modifiers::COMMAND, Key::F);
    write(&mut h, "fener");
    assert!(h.query_by_label("3 matches").is_some());
    let inner = |para, part| TextRef::Inner(one, Inner { para, part });
    let places = [inner(0, Part::Note(0)), TextRef::Scene(one), inner(1, Part::Cell(1, 1))];
    for n in [0, 1, 2, 0] {
        press(&mut h, Modifiers::NONE, Key::Enter);
        let (at, range) = view(&mut h).editor.selection().unwrap();
        assert_eq!(at, places[n]);
        assert_eq!(book(&h).text(at).unwrap().slice(range).plain().to_lowercase(), "fener");
    }
    assert!(h.query_by_label("Footnote 1").is_some());
    click(&mut h, "Replace");
    h.get_by_label("Replace with").focus();
    h.run_steps(2);
    write(&mut h, "ışık");
    h.get_all_by_label("Replace").last().unwrap().click();
    h.run_steps(12);
    assert!(words(&h, one).contains("[Tuz vergisinden beri ışık yok.]"));
    assert_eq!(view(&mut h).editor.selection().unwrap().0, places[1], "on to the next one");
    h.get_all_by_label("Replace").last().unwrap().click();
    h.run_steps(12);
    h.get_all_by_label("Replace").last().unwrap().click();
    h.run_steps(12);
    assert!(words(&h, one).contains("Işık söndü") || words(&h, one).contains("ışık söndü"));
    assert!(words(&h, one).contains("Yakamoz | Halil ışık"));
}

#[test]
fn a_scene_with_everything_works_everywhere() {
    let (b, [one, two]) = full();
    let mut h = open(b);
    select(&mut h, TextRef::Scene(one), p(0, 0)..p(0, 0));
    // The words of footnotes and cells count.
    let words_now = |h: &Ui| {
        let s = session(h);
        s.book.node(one).text.word_count()
    };
    assert_eq!(words_now(&h), 2 + 2 + 5 + 5 + 1 + 2 + 2);
    // Whole book, with numbers that go on.
    click(&mut h, "Whole book");
    h.get_by_label("Footnote 1");
    h.get_by_label("Footnote 2").click();
    h.run_steps(12);
    assert_eq!(session(&h).nav.node, Some(two), "the scene of the footnote is the selected one");
    write(&mut h, "Hiç ");
    assert!(words(&h, two).contains("Kimse sormadı.Hiç"));
    // Focus mode: Escape leaves the footnote first and the mode afterwards.
    h.state_mut().as_mut().unwrap().session.as_mut().unwrap().nav.focus = true;
    h.run_steps(6);
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(session(&h).nav.focus);
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(!session(&h).nav.focus);
    // Undone from another scene: the scene of the footnote comes back.
    h.get_by_role_and_label(Role::RadioButton, "Scene").click();
    h.run_steps(12);
    h.state_mut().as_mut().unwrap().session.as_mut().unwrap().nav.node = Some(one);
    h.run_steps(6);
    undo(&mut h);
    assert!(words(&h, two).ends_with("[Kimse sormadı.]"));
    assert_eq!(session(&h).nav.node, Some(two));
}

/// The scene is on both sides, and what is written in a cell on the right is there on the left.
#[test]
fn the_same_scene_on_both_sides() {
    let (b, [one, _]) = full();
    let mut h = open_with(b, vec2(1500.0, 800.0), Prefs::default());
    select(&mut h, TextRef::Scene(one), p(0, 0)..p(0, 0));
    click(&mut h, "Show something beside it");
    h.get_by_role_and_label(Role::MenuItem, "Liman").click();
    h.run_steps(12);
    let mut borders: Vec<_> = h.get_all_by_label("Column width").map(|n| n.rect()).collect();
    borders.sort_by(|a, b| a.left().total_cmp(&b.left()));
    assert_eq!(borders.len(), 2);
    let cell = borders[1].center_top() + vec2(40.0, 14.0);
    h.hover_at(cell);
    for pressed in [true, false] {
        let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
        h.event(Event::PointerButton { pos: cell, button, pressed, modifiers });
        h.run_steps(3);
    }
    press(&mut h, Modifiers::NONE, Key::End);
    write(&mut h, "!");
    assert!(words(&h, one).contains("Tekne | Sahibi!"), "{}", words(&h, one));
    // The footnote on the left is opened while the cell on the right is still open.
    let sign =
        h.get_all_by_label("Footnote 1").map(|n| n.rect()).min_by(|a, b| a.left().total_cmp(&b.left()));
    h.hover_at(sign.unwrap().center());
    for pressed in [true, false] {
        let (pos, button) = (sign.unwrap().center(), PointerButton::Primary);
        h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
        h.run_steps(3);
    }
    write(&mut h, " Yine.");
    assert!(words(&h, one).contains("[Tuz vergisinden beri fener yok. Yine.]"), "{}", words(&h, one));
    undo(&mut h);
    undo(&mut h);
    assert!(words(&h, one).contains("Tekne | Sahibi\n"));
}

#[test]
fn a_caption_offers_no_footnote() {
    let (b, [one, _]) = full();
    let mut h = open_with(b, vec2(1700.0, 800.0), Prefs::default());
    select(&mut h, TextRef::Scene(one), p(1, 2)..p(1, 2));
    let node = |h: &Ui| h.get_by_role_and_label(Role::Button, "Footnote").accesskit_node().is_disabled();
    assert!(node(&h));
    select(&mut h, TextRef::Scene(one), p(0, 2)..p(0, 2));
    assert!(!node(&h));
}

#[test]
fn an_empty_book_and_a_deleted_comment_do_no_harm() {
    let mut b = Book::new("", "", Language::Turkish);
    let scene = b.scenes()[0];
    b.node_mut(scene).text = "Işık söndü.".into();
    mark(&mut b, TextRef::Scene(scene), "Işık", "", Some(Edit::Inserted));
    // The words point to a comment that is not there any more.
    b.comments.clear();
    let mut h = open(b);
    select(&mut h, TextRef::Scene(scene), p(0, 1)..p(0, 1));
    assert!(h.query_by_label("Take back").is_none());
    press(&mut h, Modifiers::COMMAND, Key::Z);
}

#[test]
fn a_kept_version_has_footnotes_and_tables() {
    let (mut b, [one, two]) = full();
    let kept = snapshots::take(&mut b, "Elle", "2027-01-30T12:00", &[one, two]);
    let before = b.node(one).text.clone();
    b.node_mut(one).text = "Yeni.".into();
    let mut h = open(b);
    press(&mut h, Modifiers::COMMAND, Key::K);
    write(&mut h, "Kept versions");
    press(&mut h, Modifiers::NONE, Key::Enter);
    h.run_steps(12);
    assert!(h.query_all_by_label_contains("Elle").count() > 0);
    let mut b = book(&h).clone();
    snapshots::restore(&mut b, kept, None);
    b.check();
    assert_eq!(b.node(one).text, before);
}
