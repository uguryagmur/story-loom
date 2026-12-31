//! The language of the menus: chosen at the start and in the settings, on the screens for
//! writing, for the author's books and for her progress.

use eframe::egui::{Key, Modifiers, Vec2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Day, Language, Rgb};
use std::path::PathBuf;
use storyloom::{
    app::App,
    clock,
    cx::View,
    i18n,
    prefs::{Prefs, Recent},
    sample,
    session::Session,
    theme::ThemeKind,
};

type Desk = Harness<'static, Option<App>>;

fn desk(size: Vec2, prefs: Prefs, session: Option<Session>, draw: bool) -> Desk {
    clock::fix("2027-03-14T19:30");
    let mut session = Some(session);
    let mut builder = Harness::builder().with_size(size);
    if draw {
        builder = builder.with_pixels_per_point(1.5).wgpu();
    }
    let mut h = builder.build_ui_state(
        move |ui, app: &mut Option<App>| {
            app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), session.take().flatten())).ui(ui);
        },
        None,
    );
    h.run_steps(6);
    h
}
fn app(h: &mut Desk) -> &mut App {
    h.state_mut().as_mut().unwrap()
}
fn session(h: &mut Desk) -> &mut Session {
    app(h).session.as_mut().unwrap()
}
fn click(h: &mut Desk, label: &str) {
    h.get_all_by_label(label).last().unwrap().click();
    h.run_steps(12);
}

/// A series with a goal, a deadline and days of writing.
fn story(view: View) -> Session {
    let mut book = sample::series();
    let (first, mut day) = (book.first(), "2027-01-10".parse::<jiff::civil::Date>().unwrap());
    for i in 0..60_u32 {
        let words = if i % 5 == 0 { 0 } else { 180 + i * 37 % 700 };
        let minutes = words / 9;
        book.days.insert(day.to_string(), Day { net: i64::from(words) - 60, added: words, minutes });
        day = day.tomorrow().unwrap();
    }
    book.goals.daily_words = Some(500);
    book.node_mut(first).word_goal = Some(32_000);
    book.volume_mut(first).deadline = Some("2027-08-30".into());
    let mut s = Session::new(book, None, None);
    s.nav.view = view;
    s
}
fn shelf() -> Vec<Recent> {
    let book = |(i, title): (usize, &str)| Recent {
        path: PathBuf::from(format!("/books/{title}.loom")),
        title: title.into(),
        author: "Defne Aydın".into(),
        words: [1, 48_210, 7_919][i],
        colors: if i == 1 { (0..3).map(Rgb::nth).collect() } else { vec![] },
        opened: ["2027-03-14T09:30", "2027-03-13T09:30", "2027-02-28T09:30"][i].into(),
        rescued: i == 0,
        locked: i == 2,
        ..Recent::default()
    };
    ["Kış Güneşi", "The Salt Road", "Çığ"].into_iter().enumerate().map(book).collect()
}

#[test]
fn the_screens_can_be_drawn_in_every_language() {
    use Language::{Chinese, Japanese, Korean};
    // Their letters come from the system.
    for language in Language::ALL.into_iter().filter(|l| ![Chinese, Japanese, Korean].contains(l)) {
        let prefs = Prefs { interface: Some(language), recent: shelf(), ..Prefs::default() };
        let h = &mut desk(vec2(1280.0, 800.0), prefs.clone(), None, false);
        assert_eq!(i18n::language(), language);
        // Shortcuts, and a new book.
        h.key_press_modifiers(Modifiers::COMMAND, Key::Slash);
        h.run_steps(3);
        h.key_press(Key::Escape);
        h.run_steps(3);
        h.key_press_modifiers(Modifiers::COMMAND, Key::N);
        h.run_steps(3);
        for view in [View::Write, View::Progress] {
            desk(vec2(1280.0, 800.0), prefs.clone(), Some(story(view)), false);
        }
    }
}

#[test]
fn a_new_language_of_the_menus_works_at_once() {
    let h = &mut desk(vec2(1280.0, 800.0), Prefs::default(), Some(story(View::Progress)), false);
    let shows = |h: &Desk, text: &str| h.query_all_by_label_contains(text).next().is_some();
    assert!(shows(h, "of 32,000 words") && !shows(h, "of 32.000 words"));
    let before = session(h).revision;
    app(h).prefs.interface = Some(Language::German);
    h.run_steps(2);
    assert!(shows(h, "von 32.000 Wörtern") && !shows(h, "of 32,000 words"));
    assert_eq!(i18n::language(), Language::German);
    assert_eq!(session(h).revision, before, "the book did not change");
    app(h).prefs.interface = Some(Language::EnglishUk);
    h.run_steps(2);
    assert!(shows(h, "of 32,000 words"));
}

#[cfg(debug_assertions)]
fn scroll(h: &mut Desk, by: f32) {
    h.hover_at(eframe::egui::pos2(500.0, 400.0));
    h.event(eframe::egui::Event::MouseWheel {
        unit: eframe::egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -by),
        phase: eframe::egui::TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: eframe::egui::MouseWheelSource::Wheel,
    });
    h.run_steps(40);
}

/// Where words of German or Finnish length have no room. `LONG=write,home` takes only some.
#[test]
#[cfg(debug_assertions)]
#[ignore = "writes pictures instead of checking anything"]
fn long_words() {
    let only = std::env::var("LONG").unwrap_or_default();
    let long = std::env::var_os("SHORT").is_none();
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&folder).unwrap();
    let small = vec2(820.0, 560.0);
    let large = vec2(1280.0, 800.0);
    type Scene = fn(&mut Desk);
    let home: [(&str, Scene); 5] = [
        ("shelf", |_| {}),
        ("shortcuts", |h| {
            h.key_press_modifiers(Modifiers::COMMAND, Key::Slash);
            h.run_steps(8);
        }),
        ("new", |h| {
            h.key_press_modifiers(Modifiers::COMMAND, Key::N);
            h.run_steps(8);
        }),
        ("new-series", |h| {
            h.key_press_modifiers(Modifiers::COMMAND, Key::N);
            h.run_steps(8);
            let series = i18n::tr("A series");
            click(h, series);
        }),
        ("welcome", |h| {
            app(h).prefs.recent.clear();
            h.run_steps(3);
        }),
    ];
    let inside: [(&str, View, Scene); 8] = [
        ("write", View::Write, |_| {}),
        ("write-book", View::Write, |h| {
            let s = session(h);
            s.nav.node = Some(s.book.first());
            h.run_steps(8);
        }),
        ("write-more", View::Write, |h| {
            h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::I);
            h.run_steps(20);
        }),
        ("write-trash", View::Write, |h| {
            let s = session(h);
            let scene = s.book.scenes()[1];
            s.book.trash_node(scene);
            s.revision += 1;
            h.run_steps(4);
            let trash = i18n::tr("Trash##the place for deleted scenes");
            click(h, trash);
            click(h, i18n::tr("Empty trash…"));
        }),
        ("write-focus", View::Write, |h| {
            session(h).nav.focus = true;
            h.run_steps(4);
        }),
        ("progress", View::Progress, |_| {}),
        ("progress-middle", View::Progress, |h| scroll(h, 700.0)),
        ("progress-end", View::Progress, |h| scroll(h, 5000.0)),
    ];
    i18n::stretch(long);
    let themes = [ThemeKind::Light, ThemeKind::Dark, ThemeKind::Parchment];
    let mut n = 0;
    let mut shoot = |name: &str, view: Option<View>, act: Scene| {
        if !only.is_empty() && !only.split(',').any(|o| name.starts_with(o)) {
            return;
        }
        for (size, end) in [(small, "small"), (large, "large")] {
            // Every picture in one theme, all themes on every screen.
            n += 1;
            let prefs = Prefs {
                theme: themes[n % 3],
                author: "Defne Aydın".into(),
                recent: shelf(),
                ..Prefs::default()
            };
            let mut h = desk(size, prefs, view.map(story), true);
            act(&mut h);
            h.render().unwrap().save(folder.join(format!("long-{name}-{end}.png"))).unwrap();
        }
    };
    for (name, act) in home {
        shoot(name, None, act);
    }
    for (name, view, act) in inside {
        shoot(name, Some(view), act);
    }
    i18n::stretch(false);
}
