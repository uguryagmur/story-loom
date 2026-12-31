//! The find panel, used like the author does.

use eframe::egui::accesskit::Toggled;
use eframe::egui::{CentralPanel, Event, Frame, Key, Modifiers, Role, Vec2, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use loom_core::{
    AssetId, Book, Language, NodeId, NodeKind, Para, ParaKind, Pos, SheetKind, Style, Text, TextRef,
};
use std::sync::Arc;
use storyloom::{
    clock,
    cx::{Command, Cx, View},
    dialogs::{Dialog, Dialogs},
    prefs::Prefs,
    sample,
    session::Session,
    theme::{Theme, ThemeKind, install_fonts},
    views::Views,
};

/// The app without its bars, so that the editor can be asked.
struct Desk {
    session: Session,
    prefs: Prefs,
    views: Views,
    dialogs: Dialogs,
    said: Vec<String>,
    ready: bool,
}
type Ui = Harness<'static, Desk>;

fn desk(book: Book, size: Vec2, theme: ThemeKind) -> Ui {
    clock::fix("2027-03-04T09:30");
    let desk = Desk {
        session: Session::new(book, None, None),
        prefs: Prefs { theme, ..Prefs::default() },
        views: Views::default(),
        dialogs: Dialogs::default(),
        said: vec![],
        ready: false,
    };
    let mut h = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(1.5)
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            |ui, d: &mut Desk| {
                let theme = Theme::of(d.prefs.theme);
                theme.apply(ui.ctx());
                if !std::mem::replace(&mut d.ready, true) {
                    install_fonts(ui.ctx());
                    return ui.ctx().request_repaint();
                }
                let (s, mut commands) = (&mut d.session, vec![]);
                let mut cx = Cx {
                    book: &mut s.book,
                    history: &mut s.history,
                    revision: &mut s.revision,
                    counts: &mut s.counts,
                    images: &mut s.images,
                    speller: &s.speller,
                    prefs: &mut d.prefs,
                    theme,
                    nav: &mut s.nav,
                    commands: &mut commands,
                };
                d.dialogs.panel(ui, &mut cx, &mut d.views.write.editor);
                CentralPanel::no_frame()
                    .frame(Frame::new().fill(theme.bg))
                    .show(ui, |ui| d.views.ui(ui, &mut cx));
                d.dialogs.ui(ui.ctx(), &mut cx, &Default::default());
                for c in commands {
                    match c {
                        _ if d.dialogs.run(&c) => {}
                        Command::Undo => {
                            s.history.undo(&mut s.book, None);
                            s.revision += 1;
                        }
                        Command::Write(id) => (s.nav.node, s.nav.view) = (Some(id), View::Write),
                        Command::OpenSheet(id) => (s.nav.sheet, s.nav.view) = (Some(id), View::World),
                        Command::Say(s) => d.said.push(s),
                        _ => {}
                    }
                }
            },
            desk,
        );
    h.run_steps(4);
    h
}
fn open(book: Book) -> Ui {
    let mut h = desk(book, vec2(1200.0, 760.0), ThemeKind::Light);
    show(&mut h, Command::Find);
    h
}
fn show(h: &mut Ui, command: Command) {
    h.state_mut().dialogs.run(&command);
    h.run_steps(4);
}
fn book(h: &Ui) -> &Book {
    &h.state().session.book
}
fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(20);
}
fn press(h: &mut Ui, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run_steps(6);
}
fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(12);
}
fn undo(h: &mut Ui) {
    let s = &mut h.state_mut().session;
    s.history.undo(&mut s.book, None).unwrap();
    s.revision += 1;
    h.run_steps(4);
}
/// The scene and words that are selected in the editor.
fn selected(h: &Ui) -> (NodeId, String) {
    let Some((TextRef::Scene(id), range)) = h.state().views.write.editor.selection() else {
        panic!("no scene is selected")
    };
    (id, book(h).node(id).text.slice(range).plain())
}

/// Two chapters with Turkish text: the wanted word in three scenes, five times.
fn turkish() -> (Book, Vec<NodeId>) {
    let mut b = Book::new("Deneme", "", Language::Turkish);
    let one = b.children(b.first())[0];
    b.node_mut(one).title = "Kış".into();
    let two = b.add_node(b.first(), 1, NodeKind::Chapter, "Yaz").unwrap();
    let first = b.scenes()[0];
    let mut add = |parent, title: &str| b.add_node(parent, 9, NodeKind::Scene, title).unwrap();
    let (second, third) = (add(one, "Ada"), add(two, "Dönüş"));
    b.node_mut(first).title = "Işık".into();
    b.node_mut(first).text = "IŞIK söndü.\nSonra ışık geldi, Işık kaldı.".into();
    b.node_mut(second).text = "Burada bir isik yok.".into();
    b.node_mut(third).text = "Işıkları açtı. ışık!".into();
    b.node_mut(second).notes = "Işık burada önemli.".into();
    let who = b.add_sheet(SheetKind::Character, "Işık Hanım");
    b.sheet_mut(who).unwrap().tagline = "Fenerci".into();
    (b, vec![first, second, third])
}

#[test]
fn enter_steps_through_turkish_matches_and_keeps_the_keyboard() {
    let (b, scenes) = turkish();
    let mut h = open(b);
    write(&mut h, "ışık");
    assert!(h.query_by_label("5 matches").is_some());
    assert_eq!(h.state().views.write.editor.found.len(), 5);
    let before = book(&h).clone();
    let mut seen = vec![];
    for _ in 0..6 {
        press(&mut h, Modifiers::NONE, Key::Enter);
        seen.push(selected(&h));
    }
    let words: Vec<_> = seen.iter().map(|s| (s.0, s.1.as_str())).collect();
    let (one, three) = (scenes[0], scenes[2]);
    let expect =
        [(one, "IŞIK"), (one, "ışık"), (one, "Işık"), (three, "Işık"), (three, "ışık"), (one, "IŞIK")];
    assert_eq!(words, expect);
    assert!(h.query_by_label("1 of 5").is_some());
    press(&mut h, Modifiers::SHIFT, Key::Enter);
    assert_eq!(selected(&h), (three, "ışık".into()), "and back round the start");
    press(&mut h, Modifiers::SHIFT, Key::F3);
    assert_eq!(selected(&h).1, "Işık");
    press(&mut h, Modifiers::COMMAND, Key::G);
    assert_eq!(selected(&h).1, "ışık");
    write(&mut h, "lar");
    assert_eq!(*book(&h), before, "typing still goes to the search field");
    assert!(h.query_by_label("1 match").is_some());
}

#[test]
fn clicking_a_result_opens_it_from_any_view() {
    let (b, scenes) = turkish();
    let mut h = open(b);
    h.state_mut().session.nav.view = View::Progress;
    write(&mut h, "Işıkları");
    h.get_by_role(Role::ListItem).click();
    h.run_steps(12);
    assert_eq!(h.state().session.nav.view, View::Write);
    assert_eq!(selected(&h), (scenes[2], "Işıkları".into()));
    write(&mut h, "Lambayı");
    assert_eq!(book(&h).node(scenes[2]).text.plain(), "Lambayı açtı. ışık!", "ready to type");
    assert!(h.query_by_label("Nothing found").is_some(), "searched again after the change");
}

#[test]
fn a_match_in_another_scene_is_selected_in_the_whole_book_too() {
    let (b, scenes) = turkish();
    let mut h = open(b);
    press(&mut h, Modifiers::NONE, Key::Escape);
    click(&mut h, "Whole book");
    show(&mut h, Command::Find);
    write(&mut h, "açtı");
    let before = book(&h).clone();
    press(&mut h, Modifiers::NONE, Key::Enter);
    write(&mut h, "x");
    assert_eq!(selected(&h), (scenes[2], "açtı".into()));
    assert_eq!(*book(&h), before);
}

#[test]
fn case_whole_words_and_notes() {
    let (b, scenes) = turkish();
    let mut h = open(b);
    write(&mut h, "Işık");
    click(&mut h, "Match capital letters");
    assert!(h.query_by_label("2 matches").is_some());
    click(&mut h, "Whole words only");
    assert!(h.query_by_label("1 match").is_some());
    click(&mut h, "Search notes and sheets, too");
    assert!(h.query_by_label("3 matches").is_some());
    assert_eq!(h.state().views.write.editor.found.len(), 1);
    press(&mut h, Modifiers::NONE, Key::Enter);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.nav.node, Some(scenes[1]), "the scene of the note");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.nav.view, View::World);
    assert!(h.state().session.nav.sheet.is_some());
}

#[test]
fn replacing_one_match_keeps_its_format_and_goes_on() {
    let (mut b, scenes) = turkish();
    let text = &mut b.node_mut(scenes[0]).text;
    text.format(Pos::new(0, 0)..Pos::new(0, 6), |f| f.style = Style::ITALIC);
    let mut h = open(b);
    write(&mut h, "ışık");
    click(&mut h, "Replace"); // the tab
    write(&mut h, "Gölge");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(selected(&h).1, "IŞIK", "the first time only shows what would be replaced");
    press(&mut h, Modifiers::NONE, Key::Enter);
    let text = &book(&h).node(scenes[0]).text;
    assert_eq!(text.para(0).text, "Gölge söndü.");
    assert_eq!((text.para(0).marks[0].end, text.para(0).marks[0].format.style), (7, Style::ITALIC));
    assert_eq!(selected(&h).1, "ışık");
    assert!(h.query_by_label("1 of 4").is_some());
    undo(&mut h);
    assert_eq!(h.state().views.write.editor.found.len(), 5, "searched again");
    book(&h).check();
}

#[test]
fn replacing_one_match_in_a_caption_keeps_it_with_its_picture() {
    let picture = ParaKind::Image(AssetId(7));
    let (mut b, scenes) = turkish();
    b.node_mut(scenes[0]).text = vec![Para::of(picture, "The old house"), Para::plain("old")].into();
    let mut h = open(b);
    write(&mut h, "old");
    click(&mut h, "Replace"); // the tab
    write(&mut h, "new");
    press(&mut h, Modifiers::NONE, Key::Enter);
    press(&mut h, Modifiers::NONE, Key::Enter);
    let expect: Text = vec![Para::of(picture, "The new house"), Para::plain("old")].into();
    assert_eq!(book(&h).node(scenes[0]).text, expect);
    assert_eq!(selected(&h), (scenes[0], "old".into()));
    undo(&mut h);
    assert_eq!(book(&h).node(scenes[0]).text.para(0).text, "The old house");
}

#[test]
fn replacing_everywhere_asks_and_is_one_step() {
    let (b, scenes) = turkish();
    let before = b.clone();
    let mut h = open(b);
    write(&mut h, "ışık");
    click(&mut h, "Replace");
    write(&mut h, "Gölge");
    click(&mut h, "In this scene");
    assert_eq!(book(&h).node(scenes[0]).text.plain(), "Gölge söndü.\nSonra Gölge geldi, Gölge kaldı.");
    assert_eq!(h.state().said, ["Replaced 3 matches."]);
    undo(&mut h);
    click(&mut h, "All…");
    assert!(h.query_by_label("Replace 5 matches?").is_some());
    click(&mut h, "Cancel");
    assert_eq!(*book(&h), before);
    click(&mut h, "All…");
    click(&mut h, "Replace all");
    assert_eq!(book(&h).node(scenes[2]).text.plain(), "Gölgeları açtı. Gölge!");
    assert_eq!(book(&h).node(scenes[1]), before.node(scenes[1]), "notes stay as they are");
    undo(&mut h);
    assert_eq!(*book(&h), before);
}

#[test]
fn escape_closes_and_the_last_search_comes_back() {
    let (b, _) = turkish();
    let mut h = open(b);
    write(&mut h, "ışık");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.state().dialogs.open.is_none());
    assert!(h.state().views.write.editor.found.is_empty());
    show(&mut h, Command::Find);
    assert!(h.query_by_label("5 matches").is_some());
    write(&mut h, "yok"); // replaces the selected words
    assert!(h.query_by_label("1 match").is_some());
}

#[test]
fn an_empty_book_is_no_problem() {
    let mut h = open(Book::default());
    write(&mut h, "a");
    press(&mut h, Modifiers::NONE, Key::Enter);
    press(&mut h, Modifiers::SHIFT, Key::Enter);
    assert!(h.query_by_label("Nothing found").is_some());
}

// --- a series ------------------------------------------------------------------------------

/// The word stands twice in the first book, once in the second and in the name of a place.
fn trilogy() -> Book {
    let mut b = sample::series();
    b.uid = "three books to search".into();
    for (i, text) in ["A zebra. Zebra!", "The zebra again."].into_iter().enumerate() {
        let scene = b.scenes_in(b.volumes()[i])[1];
        b.node_mut(scene).text = text.into();
    }
    b.add_sheet(SheetKind::Place, "Zebra Island");
    b
}
fn headings(h: &Ui) -> Vec<String> {
    h.query_all_by_role(Role::Heading).filter_map(|n| n.accesskit_node().label()).collect()
}

#[test]
fn matches_are_grouped_by_book_and_the_scope_is_one_or_all() {
    let mut h = open(trilogy());
    let volumes = book(&h).volumes().to_vec();
    write(&mut h, "zebra");
    assert!(h.query_by_label("3 matches").is_some());
    assert_eq!(headings(&h), ["The Salt Road", "The Drowned Map"]);
    click(&mut h, "This book");
    assert!(h.query_by_label("2 matches").is_some());
    assert_eq!(headings(&h).len(), 1);
    h.state_mut().session.nav.node = Some(volumes[1]);
    h.run_steps(4);
    assert!(h.query_by_label("1 match").is_some(), "the scope goes with the book");
    h.state_mut().session.nav.node = Some(volumes[2]);
    h.run_steps(4);
    assert!(h.query_by_label("Nothing found in this book").is_some());
    click(&mut h, "Search all books");
    assert!(h.query_by_label("3 matches").is_some());
    click(&mut h, "Search notes and sheets, too");
    assert!(h.query_by_label("4 matches").is_some());
    assert_eq!(headings(&h).len(), 3, "and what belongs to all books");
}

#[test]
fn replacing_keeps_to_the_scope_and_says_where() {
    let mut h = open(trilogy());
    let before = book(&h).clone();
    write(&mut h, "zebra");
    click(&mut h, "Replace");
    write(&mut h, "lion");
    click(&mut h, "All…");
    assert!(h.query_by_label_contains("in 2 scenes. This is in 2 books of the series.").is_some());
    click(&mut h, "Cancel");
    click(&mut h, "This book");
    click(&mut h, "All…");
    assert!(h.query_by_label_contains("in 1 scene. All of it is in “The Salt Road”").is_some());
    click(&mut h, "Replace all");
    let text = |b: &Book, i: usize| b.node(b.scenes_in(b.volumes()[i])[1]).text.plain();
    assert_eq!(text(book(&h), 0), "A lion. lion!");
    assert_eq!(text(book(&h), 1), "The zebra again.", "the other book is as it was");
    undo(&mut h);
    assert_eq!(*book(&h), before);
}

#[test]
fn a_single_book_has_no_scope() {
    let (b, _) = turkish();
    let mut h = open(b);
    write(&mut h, "ışık");
    assert!(h.query_by_label("All books").is_none());
    assert!(headings(&h).is_empty());
}

#[test]
fn the_palette_finds_books() {
    let mut h = desk(trilogy(), vec2(1200.0, 760.0), ThemeKind::Light);
    let volumes = book(&h).volumes().to_vec();
    h.state_mut().session.nav.view = View::Progress;
    show(&mut h, Command::Palette);
    write(&mut h, "drowned");
    assert_eq!(listed(&h)[0], "The Drowned Map");
    press(&mut h, Modifiers::NONE, Key::Enter);
    h.run_steps(6);
    assert_eq!(h.state().session.nav.view, View::Progress);
    assert!(h.query_by_label("Book: The Drowned Map").is_some(), "the same screen for that book");
    h.state_mut().session.nav.view = View::Timeline;
    show(&mut h, Command::Palette);
    write(&mut h, "last lamp");
    press(&mut h, Modifiers::NONE, Key::Enter);
    h.run_steps(6);
    assert!(h.query_by_label("Books shown: The Last Lamp").is_some());
    h.state_mut().session.nav.view = View::Write;
    show(&mut h, Command::Palette);
    write(&mut h, "salt road");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.nav.node, Some(volumes[0]));
}

// --- the command palette -------------------------------------------------------------------

fn listed(h: &Ui) -> Vec<String> {
    h.get_all_by_role(Role::ListItem).filter_map(|n| n.accesskit_node().label()).collect()
}

#[test]
fn the_palette_goes_to_scenes_and_people() {
    let (b, scenes) = turkish();
    let mut h = desk(b, vec2(1200.0, 760.0), ThemeKind::Light);
    show(&mut h, Command::Palette);
    write(&mut h, "isik");
    assert_eq!(listed(&h), ["Işık", "Işık Hanım"]);
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.nav.view, View::World);
    assert!(h.state().dialogs.open.is_none());
    show(&mut h, Command::Palette);
    write(&mut h, "donus");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!((h.state().session.nav.view, h.state().session.nav.node), (View::Write, Some(scenes[2])));
}

#[test]
fn the_palette_does_things_and_remembers_them() {
    let (b, scenes) = turkish();
    let mut h = desk(b, vec2(1200.0, 760.0), ThemeKind::Light);
    show(&mut h, Command::Palette);
    assert_eq!(listed(&h)[0], "New scene");
    write(&mut h, "dark");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().prefs.theme, ThemeKind::Dark);
    show(&mut h, Command::Palette);
    write(&mut h, "new scene");
    press(&mut h, Modifiers::NONE, Key::Enter);
    let new = book(&h).scenes()[1];
    assert!(!scenes.contains(&new) && h.state().session.nav.node == Some(new));
    show(&mut h, Command::Palette);
    assert_eq!(listed(&h)[0], "New scene", "used last");
    write(&mut h, "undo");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(book(&h).scenes(), scenes);
    show(&mut h, Command::Palette);
    assert!(!listed(&h).contains(&"Undo".into()), "nothing left to undo");
    write(&mut h, "find");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(matches!(h.state().dialogs.open, Some(Dialog::Find(_))));
    show(&mut h, Command::Palette);
    write(&mut h, "xyzxyz");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(h.query_by_label("Nothing by that name").is_some());
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.state().dialogs.open.is_none());
}

// --- a long book ---------------------------------------------------------------------------

fn long() -> Book {
    let mut b = Book::new("Uzun", "", Language::Turkish);
    let line = "Işık, İstanbul'un üstünde ağır ağır sönerken Şule kıyıda bekliyordu. ".repeat(7);
    for c in 0..40 {
        let chapter = b.add_node(b.first(), 99, NodeKind::Chapter, "").unwrap();
        for s in 0..15 {
            let id = b.add_node(chapter, 99, NodeKind::Scene, &format!("Sahne {c}-{s}")).unwrap();
            b.node_mut(id).text = vec![loom_core::Para::plain(line.clone()); 4].into();
        }
    }
    b
}

#[test]
fn a_long_book_lists_only_what_is_visible() {
    let mut h = open(long());
    write(&mut h, "şule");
    assert!(h.query_by_label("16,800 matches").is_some());
    assert!(h.get_all_by_role(Role::ListItem).count() < 30);
    press(&mut h, Modifiers::SHIFT, Key::Enter);
    assert!(h.query_by_label("16,800 of 16,800").is_some());
    let last = book(&h).scenes().pop().unwrap();
    assert_eq!(selected(&h).0, last);
    h.run_steps(30);
    let on = h.get_all_by_role(Role::ListItem).any(|n| n.accesskit_node().toggled() == Some(Toggled::True));
    assert!(on, "the list follows");
}

#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_typing_while_find_is_open() {
    let mut h = open(long());
    let time = |h: &mut Ui, what: &str| {
        let slowest = (0..30)
            .map(|_| {
                let start = std::time::Instant::now();
                h.step();
                start.elapsed()
            })
            .max()
            .unwrap();
        println!("{what}: slowest frame {slowest:?}");
        slowest.as_millis()
    };
    h.event(Event::Text("e".into()));
    time(&mut h, "searching for one letter");
    press(&mut h, Modifiers::NONE, Key::Enter);
    let scene = book(&h).scenes()[0];
    h.state_mut().session.book.node_mut(scene).text = "yeni".into();
    h.state_mut().session.revision += 1;
    let slowest = time(&mut h, "after a change in one scene");
    assert!(slowest < 60, "{slowest} ms");
}

// --- pictures ------------------------------------------------------------------------------

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let shoot = |h: &mut Ui, name: &str| {
        h.run_steps(20);
        h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
    };
    for (theme, suffix) in
        [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
    {
        let mut h = desk(sample::book(), vec2(1204.0, 752.0), theme);
        show(&mut h, Command::Find);
        write(&mut h, "the");
        click(&mut h, "Search notes and sheets, too");
        press(&mut h, Modifiers::COMMAND, Key::G);
        press(&mut h, Modifiers::COMMAND, Key::G);
        shoot(&mut h, &format!("find-{suffix}"));
        click(&mut h, "Replace");
        shoot(&mut h, &format!("find-replace-{suffix}"));
        click(&mut h, "All…");
        shoot(&mut h, &format!("find-ask-{suffix}"));
        let mut h = desk(sample::book(), vec2(1204.0, 752.0), theme);
        show(&mut h, Command::Palette);
        shoot(&mut h, &format!("palette-{suffix}"));
        write(&mut h, "su");
        shoot(&mut h, &format!("palette-typed-{suffix}"));
        let mut h = desk(sample::series(), vec2(820.0, 560.0), theme);
        show(&mut h, Command::Find);
        write(&mut h, "the");
        shoot(&mut h, &format!("find-series-{suffix}"));
        click(&mut h, "This book");
        press(&mut h, Modifiers::COMMAND, Key::G);
        shoot(&mut h, &format!("find-one-{suffix}"));
        press(&mut h, Modifiers::NONE, Key::Escape);
        show(&mut h, Command::Palette);
        write(&mut h, "la");
        shoot(&mut h, &format!("palette-series-{suffix}"));
    }
    let mut h = desk(sample::book(), vec2(744.0, 512.0), ThemeKind::Light);
    show(&mut h, Command::Find);
    write(&mut h, "zzz");
    shoot(&mut h, "find-small");
    show(&mut h, Command::Palette);
    write(&mut h, "zzz");
    shoot(&mut h, "palette-small");
}

#[test]
fn unchanged_scenes_are_shared_after_replacing() {
    let (b, scenes) = turkish();
    let before = b.clone();
    let mut h = open(b);
    write(&mut h, "söndü");
    click(&mut h, "Replace");
    click(&mut h, "All…");
    click(&mut h, "Remove all");
    let same = |id| Arc::ptr_eq(book(&h).get(id).unwrap(), before.get(id).unwrap());
    assert!(!same(scenes[0]) && same(scenes[1]) && same(scenes[2]));
    assert_eq!(book(&h).node(scenes[0]).text.para(0).text, "IŞIK .");
}

#[test]
fn the_question_says_one_or_several() {
    let mut b = Book::new("Tuz", "", Language::EnglishUk);
    let chapter = b.children(b.first())[0];
    let scenes = [b.scenes()[0], b.add_node(chapter, 9, NodeKind::Scene, "Two").unwrap()];
    b.node_mut(scenes[0]).text = "A zebra.".into();
    b.node_mut(scenes[1]).text = "One yak, two yaks.".into();
    b.node_mut(scenes[0]).title = "One yak".into();
    let mut h = open(b);
    let asks = |h: &mut Ui, head: &str, body: &str| {
        click(h, "All…");
        assert!(h.query_by_label(head).is_some(), "{head}");
        assert!(h.query_by_label_contains(body).is_some(), "{body}");
        click(h, "Cancel");
    };
    write(&mut h, "zebra");
    click(&mut h, "Replace");
    asks(&mut h, "Remove 1 match?", "“zebra” will be taken out of 1 scene.");
    h.get_by_role_and_label(Role::TextInput, "Replace with").focus();
    h.run_steps(2);
    write(&mut h, "lion");
    asks(&mut h, "Replace 1 match?", "“zebra” becomes “lion” in 1 scene.");
    let scene = scenes[1];
    h.state_mut().session.book.node_mut(scene).text = "A zebra, a zebra.".into();
    h.state_mut().session.revision += 1;
    h.run_steps(30);
    asks(&mut h, "Replace 3 matches?", "“zebra” becomes “lion” in 2 scenes.");
    click(&mut h, "All…");
    click(&mut h, "Replace all");
    assert_eq!(h.state().said, ["Replaced 3 matches."]);
}
