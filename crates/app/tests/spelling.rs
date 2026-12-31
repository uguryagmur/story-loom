//! Spelling in the languages whose dictionary comes from a file, what the settings say about it,
//! and the language a new book starts in.

use eframe::egui::{Key, Modifiers, MouseWheelUnit, TouchPhase, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, Language, Para, ParaKind, Text};
use loom_spell::Speller;
use std::{fs, path::Path, time::Instant};
use storyloom::{app::App, clock, cx::View, prefs::Prefs, session::Session, theme::ThemeKind};

struct Desk {
    app: Option<App>,
    prefs: Prefs,
    session: Option<Session>,
    /// Milliseconds of each frame.
    times: Vec<f32>,
}
type Window = Harness<'static, Desk>;

fn window(session: Option<Session>, prefs: Prefs, draw: bool) -> Window {
    clock::fix("2027-03-14T19:30");
    let mut builder = Harness::builder().with_size(vec2(1280.0, 820.0)).with_step_dt(1.0 / 60.0);
    if draw {
        builder = builder.with_pixels_per_point(1.5).wgpu();
    }
    let desk = Desk { app: None, prefs, session, times: vec![] };
    let mut h = builder.build_ui_state(
        |ui, d: &mut Desk| {
            let app = d.app.get_or_insert_with(|| App::new(ui.ctx(), d.prefs.clone(), d.session.take()));
            let start = Instant::now();
            app.ui(ui);
            d.times.push(start.elapsed().as_secs_f32() * 1e3);
        },
        desk,
    );
    h.run_steps(6);
    h
}
fn app(h: &mut Window) -> &mut App {
    h.state_mut().app.as_mut().unwrap()
}
fn session(h: &mut Window) -> &mut Session {
    app(h).session.as_mut().unwrap()
}
fn click(h: &mut Window, label: &str) {
    h.get_all_by_label(label).last().unwrap().click();
    h.run_steps(12);
}
fn sees(h: &Window, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some()
}
/// Goes on until the dictionary has come from the other thread.
fn wait(h: &mut Window) {
    let start = Instant::now();
    while !session(h).speller.is_ready() {
        assert!(start.elapsed().as_secs() < 20, "the dictionary never came");
        std::thread::yield_now();
        h.run_steps(1);
    }
    h.run_steps(2);
}

fn book(language: Language, paras: Vec<Para>) -> Session {
    let mut book = Book::new("Test", "", language);
    let scene = book.scenes()[0];
    book.node_mut(scene).text = Text::from(paras);
    let mut session = Session::new(book, None, None);
    session.nav.view = View::Write;
    session
}
fn settings(h: &mut Window) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::Comma);
    h.run_steps(8);
    click(h, "This book");
}

#[test]
fn a_dictionary_comes_in_the_background() {
    let text = vec![Para::of(ParaKind::Body, "Der Schlüssel war schwehr.")];
    let mut s = book(Language::German, text);
    assert!(!s.spell(|| ()), "opening a book does not wait for it");
    assert!(!s.speller.is_ready() && s.speller.check("schwehr"), "until then nothing is marked");

    let h = &mut window(Some(s), Prefs::default(), false);
    wait(h);
    let s = session(h);
    assert_eq!(s.speller.language(), Language::German);
    assert!(s.speller.check("schwer") && !s.speller.check("schwehr"));
    assert_eq!(s.revision, 0, "the book did not change");

    // Another language while the first one may still be on its way.
    s.book.language = Language::French;
    h.run_steps(1);
    assert_eq!(session(h).speller.language(), Language::French);
    wait(h);
    assert!(session(h).speller.check("l’homme") && !session(h).speller.check("schwer"));
}

#[test]
fn a_dictionary_that_comes_too_late_is_not_used() {
    let mut s = book(Language::German, vec![]);
    s.spell(|| ());
    s.book.language = Language::Japanese;
    s.spell(|| ());
    s.book.language = Language::Spanish;
    let start = Instant::now();
    while !s.speller.is_ready() {
        assert!(start.elapsed().as_secs() < 20);
        s.spell(|| ());
        assert_ne!(s.speller.language(), Language::German);
        std::thread::yield_now();
    }
    assert!(s.speller.check("mañana"));
}

#[test]
fn the_settings_say_whether_spelling_is_checked() {
    let h = &mut window(Some(book(Language::German, vec![])), Prefs::default(), false);
    settings(h);
    assert!(sees(h, "Spelling is checked in this language."));
    app(h).prefs.editor.spelling = false;
    h.run_steps(2);
    assert!(sees(h, "switched off under Writing") && !sees(h, "Spelling is checked in"));
    app(h).prefs.editor.spelling = true;

    session(h).book.language = Language::Japanese;
    h.run_steps(2);
    assert!(sees(h, "Spelling is not checked in this language"));

    session(h).book.language = Language::Polish;
    h.run_steps(1);
    wait(h);
    session(h).speller = Speller::read(Language::Polish, b"damaged");
    h.run_steps(2);
    assert!(sees(h, "the dictionary is missing or damaged"));
    assert!(!sees(h, "Spelling is checked in"));
}

#[test]
fn a_new_book_starts_in_the_language_of_the_menus() {
    let prefs = Prefs { language: Language::Turkish, ..Prefs::default() };
    let h = &mut window(None, prefs, false);
    let form = |h: &mut Window| {
        h.key_press_modifiers(Modifiers::COMMAND, Key::N);
        h.run_steps(4);
    };
    form(h);
    assert!(sees(h, "English (US)") && !sees(h, "Türkçe"), "not in that of the last one");
    h.key_press(Key::Escape);
    h.run_steps(4);
    app(h).prefs.interface = Some(Language::Polish);
    h.run_steps(4);
    form(h);
    assert!(sees(h, "Polski") && !sees(h, "English (US)"));
}

/// Real prose, scrolled so fast that each frame has new paragraphs to check.
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_marking_in_every_language() {
    let pages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../spell/tests/pages");
    for language in Language::ALL {
        let Ok(page) = fs::read_to_string(pages.join(format!("{}.txt", language.code()))) else { continue };
        if language == Language::Korean {
            // Its letters come from the fonts of the computer; `loom-spell` measures its words.
            continue;
        }
        let paras = page.lines().skip(1).cycle().take(1500).map(Para::plain).collect();
        let mut s = book(language, paras);
        s.speller = Speller::open(language);
        let h = &mut window(Some(s), Prefs::default(), false);
        wait(h);
        h.hover_at(eframe::egui::pos2(640.0, 400.0));
        h.run_steps(4);
        h.state_mut().times.clear();
        for _ in 0..200 {
            h.event(eframe::egui::Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0.0, -120.0),
                phase: TouchPhase::Move,
                modifiers: Modifiers::NONE,
                source: eframe::egui::MouseWheelSource::Wheel,
            });
            h.step();
        }
        let mut times = std::mem::take(&mut h.state_mut().times);
        times.sort_by(f32::total_cmp);
        let (half, slow) = (times[times.len() / 2], times[times.len() * 98 / 100]);
        println!("{language:?}: half {half:.2} ms, 98% {slow:.2} ms, longest {:.2}", times[times.len() - 1]);
        assert!(slow < 4.0, "{language:?}: {slow} ms");
    }
}

/// `SHOTS=1 cargo test -p storyloom --test spelling pictures -- --ignored` writes
/// target/shots/spelling-*.png.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    fs::create_dir_all(&folder).unwrap();
    for (theme, name) in
        [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
    {
        for language in [Language::German, Language::Japanese] {
            let prefs = Prefs { theme, ..Prefs::default() };
            let text = vec![Para::plain("Der Schlüssel war schwehrer, als er aussah.")];
            let h = &mut window(Some(book(language, text)), prefs, true);
            h.run_steps(30);
            settings(h);
            h.run_steps(20);
            let image = h.render().unwrap();
            image.save(folder.join(format!("spelling-{}-{name}.png", language.code()))).unwrap();
        }
    }
}
