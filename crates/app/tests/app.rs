//! The window around the screens: first screen, settings, shortcuts.

use eframe::egui::{Event, Key, Modifiers, Role, Shape, Vec2, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use loom_core::{Book, Day, Language, NodeKind, Rgb};
use storyloom::{
    app::{App, Places},
    clock,
    cx::View,
    fonts,
    guard::Guard,
    prefs::{Prefs, Recent},
    sample,
    session::Session,
    theme::ThemeKind,
};

type Ui = Harness<'static, Option<App>>;

fn window(size: Vec2, prefs: Prefs, session: Option<Session>) -> Ui {
    clock::fix("2027-03-04T20:15");
    let mut session = Some(session);
    let mut h = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, app: &mut Option<App>| {
            app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), session.take().flatten())).ui(ui);
        },
        None,
    );
    h.run_steps(4);
    h
}
fn open(book: Book) -> Ui {
    window(vec2(1280.0, 800.0), Prefs::default(), Some(Session::new(book, None, None)))
}
fn app(h: &Ui) -> &App {
    h.state().as_ref().unwrap()
}
fn session(h: &mut Ui) -> &mut Session {
    h.state_mut().as_mut().unwrap().session.as_mut().unwrap()
}
fn press(h: &mut Ui, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run_steps(4);
}
fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).scroll_to_me();
    h.run_steps(12);
    h.get_by_label(label).click();
    h.run_steps(12);
}
fn sees(h: &Ui, label: &str) -> bool {
    h.query_all_by_label_contains(label).next().is_some()
}

/// Everything that is written on the screen.
fn painted(h: &Ui) -> Vec<String> {
    fn walk(shape: &Shape, out: &mut Vec<String>) {
        match shape {
            Shape::Text(t) => out.push(t.galley.text().to_string()),
            Shape::Vec(all) => all.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = vec![];
    h.output().shapes.iter().for_each(|s| walk(&s.shape, &mut out));
    out
}

const CMD_SHIFT: Modifiers = Modifiers::COMMAND.plus(Modifiers::SHIFT);

#[test]
fn shortcuts_switch_the_view() {
    let mut h = open(sample::book());
    for (key, view) in [
        (Key::Num2, View::Loom),
        (Key::Num3, View::Board),
        (Key::Num4, View::Timeline),
        (Key::Num5, View::World),
        (Key::Num6, View::Relations),
        (Key::Num7, View::Map),
        (Key::Num8, View::Progress),
        (Key::Num9, View::Publish),
        (Key::Num1, View::Write),
    ] {
        press(&mut h, Modifiers::COMMAND, key);
        assert_eq!(session(&mut h).nav.view, view);
    }
    press(&mut h, Modifiers::COMMAND | Modifiers::ALT, Key::Num2);
    assert_eq!(session(&mut h).nav.view, View::Write, "Alt makes it a heading, not a view");
    press(&mut h, Modifiers::COMMAND, Key::Num2);
    press(&mut h, CMD_SHIFT, Key::F);
    assert!(session(&mut h).nav.focus && session(&mut h).nav.view == View::Write);
    press(&mut h, CMD_SHIFT, Key::F);
    assert!(!session(&mut h).nav.focus);
    press(&mut h, CMD_SHIFT, Key::F);
    press(&mut h, Modifiers::COMMAND, Key::Num3);
    assert!(!session(&mut h).nav.focus, "the way to other views leads out of focus mode");
}

#[test]
fn undo_works_outside_of_text_fields() {
    let mut h = open(sample::book());
    let scene = session(&mut h).book.scenes()[0];
    let s = session(&mut h);
    s.nav.view = View::Board;
    s.history.record(&s.book, "rename", None);
    s.book.node_mut(scene).title = "New".into();
    s.revision += 1;
    h.run_steps(2);
    press(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(session(&mut h).book.node(scene).title, "A key without a door");
    press(&mut h, CMD_SHIFT, Key::Z);
    assert_eq!(session(&mut h).book.node(scene).title, "New");
}

#[test]
fn undo_shows_the_scene_that_changes() {
    let mut h = open(sample::book());
    let scenes = session(&mut h).book.scenes();
    let page = h.ctx.content_rect().center();
    let type_here = |h: &mut Ui, text: &str| {
        for pressed in [true, false] {
            h.event(Event::PointerMoved(page));
            h.event(Event::PointerButton {
                pos: page,
                button: eframe::egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        h.run_steps(3);
        h.event(Event::Text(text.into()));
        h.run_steps(3);
    };
    let before = session(&mut h).book.node(scenes[0]).text.clone();
    type_here(&mut h, "x");
    assert_ne!(session(&mut h).book.node(scenes[0]).text, before);
    session(&mut h).nav.node = Some(scenes[1]);
    h.run_steps(4);
    type_here(&mut h, "y");
    press(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(session(&mut h).nav.node, Some(scenes[1]));
    press(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(session(&mut h).nav.node, Some(scenes[0]));
    assert_eq!(session(&mut h).book.node(scenes[0]).text, before);
    assert_eq!(session(&mut h).history.undo_label(), None, "one key press, one step");
}

#[test]
fn the_sheet_of_shortcuts() {
    let mut h = open(sample::book());
    press(&mut h, Modifiers::COMMAND, Key::Slash);
    assert!(sees(&h, "Shortcuts"));
    press(&mut h, Modifiers::COMMAND, Key::Num2);
    assert_eq!(session(&mut h).nav.view, View::Write, "nothing happens behind a dialog");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(!sees(&h, "Shortcuts"));
    session(&mut h).nav.view = View::Board;
    h.run_steps(2);
    h.event(Event::Text("?".into()));
    h.run_steps(4);
    assert!(sees(&h, "Shortcuts"));
}

#[test]
fn settings_change_the_app_at_once() {
    let mut h = window(vec2(820.0, 560.0), Prefs::default(), Some(Session::new(sample::book(), None, None)));
    press(&mut h, Modifiers::COMMAND, Key::Comma);
    click(&mut h, "Dark");
    assert_eq!(app(&h).prefs.theme, ThemeKind::Dark);
    click(&mut h, "Large");
    assert_eq!((app(&h).prefs.scale, h.ctx.zoom_factor()), (1.15, 1.15));
    click(&mut h, "Normal");
    click(&mut h, "Writing");
    click(&mut h, "Sans");
    click(&mut h, "Space between");
    let editor = &app(&h).prefs.editor;
    assert!(!editor.serif && !editor.indent);
    click(&mut h, "About");
    assert!(sees(&h, "StoryLoom never connects to the internet."));
    click(&mut h, "Dictionaries");
    assert!(sees(&h, "Mozilla Public License 2.0"));
    click(&mut h, "Back");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(!sees(&h, "Interface size"));
}

#[test]
fn words_leave_the_dictionary_and_come_back_with_undo() {
    let mut book = Book::new("Kış", "", Language::Turkish);
    book.dictionary.extend(["Zümrüdüanka".to_owned(), "İnci".to_owned()]);
    let mut h = open(book);
    press(&mut h, Modifiers::COMMAND, Key::Comma);
    click(&mut h, "This book");
    click(&mut h, "İnci");
    assert_eq!(session(&mut h).book.dictionary.len(), 1);
    click(&mut h, "Close");
    click(&mut h, "Undo");
    assert_eq!(session(&mut h).book.dictionary.len(), 2);
}

#[test]
fn settings_are_there_without_a_book_too() {
    let mut h = window(vec2(1280.0, 800.0), Prefs::default(), None);
    assert!(sees(&h, "Every book begins with an empty page."));
    click(&mut h, "Settings");
    assert!(sees(&h, "Interface size") && !sees(&h, "This book"));
    click(&mut h, "Parchment");
    assert_eq!(app(&h).prefs.theme, ThemeKind::Parchment);
}

#[test]
fn shortcuts_on_the_first_screen() {
    let mut h = window(vec2(820.0, 560.0), Prefs::default(), None);
    press(&mut h, Modifiers::COMMAND, Key::N);
    assert!(sees(&h, "A working title is enough") || sees(&h, "Create book"));
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(!sees(&h, "Create book"));
    press(&mut h, Modifiers::COMMAND, Key::Num2);
    assert!(app(&h).session.is_none());
}

#[test]
fn a_book_needs_the_same_password_twice() {
    let mut h = window(vec2(1280.0, 800.0), Prefs::default(), None);
    click(&mut h, "New book");
    click(&mut h, "Protect with a password");
    for (field, text) in [("New password", "ığdır"), ("Repeat password", "igdir")] {
        h.get_by_label(field).focus();
        h.run_steps(2);
        h.event(Event::Text(text.into()));
        h.run_steps(3);
    }
    assert!(sees(&h, "The two passwords are different."));
    assert!(sees(&h, "Nobody can recover a forgotten password."));
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(sees(&h, "Create book"), "Enter does nothing yet");
}

/// Books as they come back from the settings, with everything that can be odd about them.
fn many_books() -> Prefs {
    let titles = [
        "Kış Güneşi",
        "The Salt Road",
        "",
        "Anlatılamayanların Olağanüstü Uzun ve Dolambaçlı Hikâyesi",
        "Çığ",
        "Ada",
        "Hush",
    ];
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("covers");
    std::fs::create_dir_all(&folder).unwrap();
    let mut recent: Vec<Recent> = titles
        .iter()
        .enumerate()
        .map(|(i, title)| Recent {
            path: folder.join(format!("{}.loom", if title.is_empty() { "Günlük" } else { title })),
            uid: format!("book{i}"),
            title: (*title).into(),
            author: if title.is_empty() { "" } else { "Defne Aydın" }.into(),
            words: i * 14_321,
            opened: ["2027-03-04T09:30", "2027-03-03T22:10", "2027-01-31T18:20"][i.min(2)].into(),
            locked: title.is_empty(),
            rescued: i == 4,
            ..Recent::default()
        })
        .collect();
    recent[0].words = 48_210;
    recent[1].colors = vec![Rgb::nth(1), Rgb::nth(2), Rgb::nth(3)];
    // The last one is missing.
    for book in &recent[..6] {
        std::fs::write(&book.path, "").unwrap();
    }
    Prefs { author: "Defne Aydın".into(), recent, ..Prefs::default() }
}

/// The files are looked for on a thread.
fn until_missing(h: &mut Ui) {
    let start = std::time::Instant::now();
    while !sees(h, "The file is missing") && start.elapsed().as_secs() < 10 {
        std::thread::sleep(std::time::Duration::from_millis(2));
        h.run_steps(1);
    }
}

#[test]
fn covers_fit_into_every_window() {
    for size in [vec2(820.0, 560.0), vec2(1280.0, 800.0), vec2(1900.0, 1000.0)] {
        let mut h = window(size, many_books(), None);
        until_missing(&mut h);
        assert!(sees(&h, "Good evening, Defne") && sees(&h, "Opened today at 09:30"));
        for name in ["More: Kış Güneşi", "Continue writing", "New book", "Open The Salt Road"] {
            let rect = h.get_by_label(name).rect();
            assert!(rect.right() <= size.x && rect.left() >= 0.0, "{name} at {rect:?} in {size:?}");
        }
    }
}

#[test]
fn settings_of_the_window_are_written_only_where_they_belong() {
    let dir = tempfile::tempdir().unwrap();
    let places = Places { data: Some(dir.path().join("data")), books: dir.path().join("books") };
    let mut h = Harness::builder().with_size(vec2(1280.0, 800.0)).with_step_dt(0.25).build_ui_state(
        move |ui, app: &mut Option<App>| {
            app.get_or_insert_with(|| {
                App::start(ui.ctx(), Prefs::default(), places.clone(), Guard::Enforced)
            })
            .ui(ui);
        },
        None,
    );
    h.run_steps(20);
    assert!(!dir.path().join("data").exists(), "nothing has changed yet");
    h.state_mut().as_mut().unwrap().prefs.author = "Işıl".into();
    h.run_steps(20);
    assert_eq!(Prefs::load(&dir.path().join("data")).author, "Işıl");
}

// --- a series --------------------------------------------------------------------------------

fn top_title(h: &mut Ui, name: &str) {
    h.get_by_role_and_label(Role::Button, name).click();
    h.run_steps(12);
}

#[test]
fn the_title_renames_the_series_and_jumps_between_its_books() {
    let mut h = open(sample::series());
    let books = session(&mut h).book.volumes().to_vec();
    top_title(&mut h, "The Salt Road Trilogy · The Salt Road");
    press(&mut h, Modifiers::COMMAND, Key::A);
    h.event(Event::Text("Tuz Yolu".into()));
    h.run_steps(3);
    assert_eq!(session(&mut h).book.title, "Tuz Yolu");
    h.get_by_role_and_label(Role::MenuItem, "2  The Drowned Map").click();
    h.run_steps(12);
    let s = session(&mut h);
    assert_eq!(s.book.volume_of(s.nav.node.unwrap()), books[1]);
    assert!(s.book.scenes().contains(&s.nav.node.unwrap()), "at its first scene");
    top_title(&mut h, "Tuz Yolu · The Drowned Map");
    press(&mut h, Modifiers::NONE, Key::Escape);
    click(&mut h, "Undo");
    assert_eq!(session(&mut h).book.title, "The Salt Road Trilogy");
}

#[test]
fn a_single_book_becomes_a_series_from_its_title() {
    let mut h = open(sample::book());
    top_title(&mut h, "The Salt Road");
    assert!(!sees(&h, "Name of the series"));
    h.get_by_role_and_label(Role::MenuItem, "New book in this series").click();
    h.run_steps(12);
    assert_eq!(session(&mut h).book.volumes().len(), 2);
    assert!(sees(&h, "Untitled series · Book 2"));
    click(&mut h, "Undo");
    assert!(!session(&mut h).book.is_series());
    assert!(!sees(&h, "Untitled series"));
}

#[test]
fn settings_name_the_series_and_every_book() {
    let mut h = open(sample::series());
    let books = session(&mut h).book.volumes().to_vec();
    press(&mut h, Modifiers::COMMAND, Key::Comma);
    click(&mut h, "This series");
    h.get_by_role_and_label(Role::TextInput, "series title").focus();
    h.run_steps(3);
    press(&mut h, Modifiers::COMMAND, Key::A);
    h.event(Event::Text("Işıklar".into()));
    h.run_steps(3);
    h.get_all_by_role_and_label(Role::TextInput, "author").nth(1).unwrap().focus();
    h.run_steps(3);
    press(&mut h, Modifiers::COMMAND, Key::A);
    h.event(Event::Text("Nil Holt".into()));
    h.run_steps(3);
    let b = &session(&mut h).book;
    assert_eq!(b.title, "Işıklar");
    let authors: Vec<_> = books.iter().map(|v| b.volume(*v).info.author.as_str()).collect();
    assert_eq!(authors, ["Defne Aydın", "Nil Holt", "Defne Aydın"]);
}

#[test]
fn the_rail_fits_into_the_smallest_window() {
    let session = Session::new(sample::book(), None, None);
    let h = window(vec2(820.0, 560.0), Prefs::default(), Some(session));
    let names = [
        "Write",
        "Loom",
        "Board",
        "Timeline",
        "World",
        "Relations",
        "Map",
        "Progress",
        "Publish",
        "Find",
        "Settings",
    ];
    let rects = names.map(|n| h.get_by_role_and_label(Role::Tab, n).rect());
    for (pair, name) in rects.windows(2).zip(names) {
        assert!(pair[0].bottom() <= pair[1].top(), "{name} overlaps the next one: {pair:?}");
    }
    assert!(rects[0].top() >= 0.0 && rects[10].bottom() <= 560.0);
}

#[test]
fn a_series_is_a_stack_of_covers() {
    let h = window(vec2(1280.0, 800.0), series_first(), None);
    assert!(h.query_by_label("3 books").is_some());
    let old = tempfile::tempdir().unwrap();
    let before = r#"{ "recent": [{ "path": "/books/Ada.loom", "title": "Ada", "words": 7 }] }"#;
    std::fs::write(old.path().join("settings.json"), before).unwrap();
    let prefs = Prefs::load(old.path());
    assert_eq!((prefs.recent[0].words, prefs.recent[0].colors.len()), (7, 0), "older settings still load");
}

// --- pictures --------------------------------------------------------------------------------

struct Shot {
    name: &'static str,
    size: Vec2,
    prefs: Prefs,
    book: Option<Book>,
    act: fn(&mut Ui),
}

fn series_first() -> Prefs {
    let mut prefs = many_books();
    prefs.recent.swap(0, 1);
    prefs
}

/// `SHOTS=home cargo test -p storyloom --test app -- --ignored` writes target/shots/shell-*.png.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let only = std::env::var("SHOTS").unwrap_or_default();
    let large = vec2(1280.0, 800.0);
    let small = vec2(820.0, 560.0);
    let home = |name, size, prefs, act| Shot { name, size, prefs, book: None, act };
    let inside = |name, size, act| {
        let mut book = sample::book();
        book.dictionary.extend(["Kızılada", "İlyas", "Tuna"].map(String::from));
        let chapter = book.children(book.first())[0];
        book.add_node(chapter, 9, NodeKind::Scene, "").unwrap();
        Shot { name, size, prefs: many_books(), book: Some(book), act }
    };
    let series = |name, size, act| {
        let book = Some(sample::series());
        Shot { name, size, prefs: many_books(), book, act }
    };
    let settings = |h: &mut Ui| press(h, Modifiers::COMMAND, Key::Comma);
    let shots = [
        home("empty", large, Prefs::default(), |_| {}),
        home("empty-small", small, Prefs::default(), |_| {}),
        home("books", large, many_books(), |_| {}),
        home("books-small", small, many_books(), |_| {}),
        home("menu", large, many_books(), |h| click(h, "More: Kış Güneşi")),
        home("new", large, many_books(), |h| click(h, "New book")),
        home("new-password", small, many_books(), |h| {
            click(h, "New book");
            click(h, "Protect with a password");
            h.get_by_label("New password").focus();
            h.run_steps(2);
            h.event(Event::Text("mavi kapı".into()));
            h.run_steps(3);
        }),
        inside("settings", large, settings),
        inside("settings-writing", large, |h| {
            press(h, Modifiers::COMMAND, Key::Comma);
            click(h, "Writing");
        }),
        inside("settings-book", large, |h| {
            press(h, Modifiers::COMMAND, Key::Comma);
            click(h, "This book");
        }),
        inside("settings-safety", large, |h| {
            press(h, Modifiers::COMMAND, Key::Comma);
            click(h, "Safety");
        }),
        inside("settings-about", large, |h| {
            press(h, Modifiers::COMMAND, Key::Comma);
            click(h, "About");
        }),
        inside("settings-small", small, |h| {
            press(h, Modifiers::COMMAND, Key::Comma);
            click(h, "Writing");
        }),
        series("series-write", large, |_| {}),
        series("series-write-small", small, |_| {}),
        series("series-book", large, |h| {
            let s = session(h);
            s.nav.node = Some(s.book.volumes()[1]);
            h.run_steps(6);
            h.get_by_role_and_label(Role::TreeItem, "The Drowned Map").click_secondary();
        }),
        series("series-title", large, |h| {
            h.get_by_role_and_label(Role::Button, "The Salt Road Trilogy · The Salt Road").click();
        }),
        series("series-board", large, |h| session(h).nav.view = View::Board),
        series("series-board-small", small, |h| session(h).nav.view = View::Board),
        series("series-outline", large, |h| {
            session(h).nav.view = View::Board;
            h.run_steps(4);
            click(h, "Outline");
        }),
        series("series-settings", large, |h| {
            press(h, Modifiers::COMMAND, Key::Comma);
            click(h, "This series");
        }),
        home("series-home", large, series_first(), |_| {}),
        home("series-home-small", small, series_first(), |_| {}),
        home("series-new", small, many_books(), |h| {
            click(h, "New book");
            click(h, "A series");
        }),
        inside("one-write", large, |_| {}),
        inside("one-title", large, |h| {
            h.get_by_role_and_label(Role::Button, "The Salt Road").click();
        }),
        inside("one-board", large, |h| session(h).nav.view = View::Board),
        inside("shortcuts", large, |h| press(h, Modifiers::COMMAND, Key::Slash)),
        inside("password", large, |h| {
            press(h, Modifiers::COMMAND, Key::Comma);
            click(h, "This book");
            click(h, "Set a password…");
        }),
    ];
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    for shot in shots {
        if !only.is_empty() && !only.split(',').any(|o| shot.name.starts_with(o)) {
            continue;
        }
        for (theme, suffix) in
            [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
        {
            clock::fix("2027-03-04T20:15");
            let prefs = Prefs { theme, ..shot.prefs.clone() };
            let mut session = Some(shot.book.clone().map(|b| Session::new(b, None, None)));
            let mut h =
                Harness::builder().with_size(shot.size).with_pixels_per_point(1.5).wgpu().build_ui_state(
                    move |ui, app: &mut Option<App>| {
                        app.get_or_insert_with(|| {
                            App::new(ui.ctx(), prefs.clone(), session.take().flatten())
                        })
                        .ui(ui);
                    },
                    None,
                );
            h.run_steps(6);
            if shot.book.is_none() && !shot.prefs.recent.is_empty() {
                until_missing(&mut h);
            }
            (shot.act)(&mut h);
            h.run_steps(20);
            h.render().unwrap().save(dir.join(format!("shell-{}-{suffix}.png", shot.name))).unwrap();
        }
    }
}

#[test]
fn a_japanese_book_is_counted_in_characters_on_every_screen() {
    fonts::fix(include_bytes!("../../../assets/test-fonts/cjk.otf"));
    let mut b = sample::book();
    b.language = Language::Japanese;
    let first = b.first();
    b.node_mut(first).word_goal = Some(120_000);
    b.goals.daily_words = Some(1000);
    b.volume_mut(first).deadline = Some("2027-09-01".into());
    let scene = b.scenes()[0];
    b.node_mut(scene).word_goal = Some(2000);
    b.days.insert("2027-03-04".into(), Day { net: 300, added: 320, minutes: 20 });
    let mut h = window(vec2(1500.0, 1900.0), Prefs::default(), Some(Session::new(b, None, None)));
    session(&mut h).nav.node = Some(scene);
    let mut seen = vec![];
    for (view, key) in [
        (View::Write, Key::Num1),
        (View::Loom, Key::Num2),
        (View::Board, Key::Num3),
        (View::Timeline, Key::Num4),
        (View::World, Key::Num5),
        (View::Progress, Key::Num8),
    ] {
        press(&mut h, Modifiers::COMMAND, key);
        h.run_steps(20);
        let labels = h.query_all_by(|_| true).filter_map(|n| n.accesskit_node().label());
        let all: Vec<String> = labels.chain(painted(&h)).collect();
        for text in &all {
            let mut words = text.split(|c: char| !c.is_alphabetic()).map(str::to_lowercase);
            assert!(!words.any(|w| w == "word" || w == "words"), "{view:?}: {text}");
        }
        seen.push((view, all.iter().any(|text| text.to_lowercase().contains("characters"))));
    }
    for view in [View::Write, View::Board, View::Progress] {
        assert!(seen.contains(&(view, true)), "{seen:?}");
    }
}
