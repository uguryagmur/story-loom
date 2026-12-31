//! A walk through the first screen, the world, the relations, the map, the progress and the publish
//! screen in every language of the menus: every text has room.
//!
//! `TOUR=map,world MENUS=de,ar cargo test -p storyloom --test start_tour -- --ignored` writes
//! target/shots/<code>/tour-*.png; without TOUR and MENUS all of them.

use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Role, Vec2, pos2, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use loom_core::{Book, Day, Language, Named, PinTarget, Rgb, SheetKind};
use std::path::{Path, PathBuf};
use storyloom::{
    app::App,
    clock,
    cx::View,
    fonts,
    i18n::{self, tr},
    prefs::{Prefs, Recent},
    sample,
    session::Session,
    theme::ThemeKind,
};

#[path = "dialogs/fit.rs"]
mod fit;

type Ui = Harness<'static, Option<App>>;
const WIDE: Vec2 = vec2(1280.0, 800.0);
const SMALL: Vec2 = vec2(820.0, 560.0);

/// Clicks the last one with this name, which is in what opened last.
fn click(h: &mut Ui, label: &str) {
    let find = |h: &Ui, act: &dyn Fn(&egui_kittest::Node)| {
        let all: Vec<_> = h.query_all_by_label(label).collect();
        act(all.last().unwrap_or_else(|| panic!("“{label}” is not there in {:?}", i18n::language())));
    };
    find(h, &|n| n.scroll_to_me());
    h.run_steps(3);
    find(h, &|n| n.click());
    h.run_steps(14);
}
fn pick(h: &mut Ui, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).click();
    h.run_steps(14);
}
fn right_click(h: &mut Ui, role: Role, label: &str) {
    let at = h.get_by_role_and_label(role, label).rect().center();
    mouse(h, at, PointerButton::Secondary);
}
fn mouse(h: &mut Ui, pos: Pos2, button: PointerButton) {
    h.event(Event::PointerMoved(pos));
    h.run_steps(2);
    for pressed in [true, false] {
        h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
        h.run_steps(2);
    }
    h.run_steps(14);
}
fn press(h: &mut Ui, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run_steps(14);
}
fn scroll(h: &mut Ui, by: f32) {
    // In the middle, so that it is the same place in a mirrored window.
    let area = h.ctx.content_rect();
    h.hover_at(area.center());
    h.event(Event::MouseWheel {
        unit: eframe::egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -by),
        modifiers: Modifiers::NONE,
        source: eframe::egui::MouseWheelSource::Wheel,
        phase: eframe::egui::TouchPhase::Move,
    });
    h.run_steps(20);
}

/// All books but the last have a file: what is said about a missing one is short.
fn shelf() -> Vec<Recent> {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("shelf");
    std::fs::create_dir_all(&folder).unwrap();
    let file = |i: usize| {
        let path = folder.join(format!("{i}.loom"));
        if i < 4 && !path.exists() {
            std::fs::write(&path, "").unwrap();
        }
        path
    };
    let titles = ["Kış Güneşi", "The Salt Road", "Çığ", "Lighthouse Summer", "Günlük"];
    let book = |(i, title): (usize, &str)| Recent {
        path: file(i),
        title: title.into(),
        author: "Defne Aydın".into(),
        words: [1, 48_210, 7_919, 127_310, 2][i],
        colors: if i == 1 { (0..3).map(Rgb::nth).collect() } else { vec![] },
        opened: ["2027-03-14T09:30", "2027-03-13T09:30", "2027-02-28T09:30", "", "2026-12-28T09:30"][i]
            .into(),
        rescued: i == 0,
        locked: i == 2,
        ..Recent::default()
    };
    titles.into_iter().enumerate().map(book).collect()
}
/// A series with goals, deadlines, days of writing and a map.
fn full() -> Book {
    let mut b = sample::series();
    let mut day: jiff::civil::Date = "2027-01-04".parse().unwrap();
    for i in 0..70_u32 {
        let words = if i % 5 == 0 { 0 } else { 180 + i * 37 % 700 };
        b.days.insert(day.to_string(), Day { net: i64::from(words) - 60, added: words, minutes: words / 4 });
        day = day.tomorrow().unwrap();
    }
    b.goals.daily_words = Some(500);
    let first = b.first();
    b.node_mut(first).word_goal = Some(132_000);
    b.volume_mut(first).deadline = Some("2027-09-30".into());
    let label = b.new_id();
    b.labels.insert(label, Named { name: "Clue".into(), color: Rgb::nth(1) });
    for sheet in b.sheets.values_mut() {
        std::sync::Arc::make_mut(sheet).labels.insert(label);
    }
    b
}
fn name_of(kind: SheetKind) -> String {
    let b = full();
    b.sheets.values().find(|s| s.kind == kind).expect("the sample has all").name.clone()
}

type Act = fn(&mut Ui);
struct Station {
    name: &'static str,
    view: Option<View>,
    book: fn() -> Book,
    act: Act,
}
const fn at(name: &'static str, view: Option<View>, book: fn() -> Book, act: Act) -> Station {
    Station { name, view, book, act }
}

fn stations() -> Vec<Station> {
    let (world, relations, map) = (Some(View::World), Some(View::Relations), Some(View::Map));
    let (progress, publish) = (Some(View::Progress), Some(View::Publish));
    vec![
        at("home", None, full, |_| {}),
        at("home-more", None, full, |h| scroll(h, 600.0)),
        at("home-menu", None, full, |h| {
            let at = h.query_all_by_label_contains("Kış Güneşi").last().unwrap().rect().center();
            mouse(h, at, PointerButton::Primary);
        }),
        at("home-empty", None, full, |h| {
            h.state_mut().as_mut().unwrap().prefs.recent.clear();
            h.run_steps(6);
        }),
        at("home-new", None, full, |h| press(h, Modifiers::COMMAND, Key::N)),
        at("home-new-series", None, full, |h| {
            press(h, Modifiers::COMMAND, Key::N);
            click(h, tr("A series"));
        }),
        at("home-new-structure", None, full, |h| {
            press(h, Modifiers::COMMAND, Key::N);
            click(h, tr("Story structure"));
        }),
        at("home-settings", None, full, |h| press(h, Modifiers::COMMAND, Key::Comma)),
        at("home-shortcuts", None, full, |h| press(h, Modifiers::COMMAND, Key::Slash)),
        at("world", world, full, |h| pick(h, Role::ListItem, &name_of(SheetKind::Character))),
        at("world-more", world, full, |h| {
            pick(h, Role::ListItem, &name_of(SheetKind::Character));
            scroll(h, 2000.0);
        }),
        at("world-menu", world, full, |h| right_click(h, Role::ListItem, &name_of(SheetKind::Character))),
        at("world-delete", world, full, |h| {
            right_click(h, Role::ListItem, &name_of(SheetKind::Character));
            click(h, tr("Delete…##verb"));
        }),
        at("world-labels", world, full, |h| click(h, tr("Filter by label"))),
        at("world-places", world, full, |h| {
            pick(h, Role::Tab, tr("Places##in the story"));
            pick(h, Role::ListItem, &name_of(SheetKind::Place));
        }),
        at("world-notes", world, full, |h| pick(h, Role::Tab, tr("Notes"))),
        at("world-threads", world, full, |h| {
            pick(h, Role::Tab, tr("Threads##plotlines and labels"));
            pick(h, Role::ListItem, "The missing island");
        }),
        at("world-none", world, Book::default, |_| {}),
        at("world-none-places", world, Book::default, |h| pick(h, Role::Tab, tr("Places##in the story"))),
        at("world-none-threads", world, Book::default, |h| {
            pick(h, Role::Tab, tr("Threads##plotlines and labels"));
        }),
        at("relations", relations, full, |_| {}),
        at("relations-person", relations, full, |h| pick(h, Role::Figure, "Ela Tuna")),
        at("relations-person-menu", relations, full, |h| right_click(h, Role::Figure, "Ela Tuna")),
        at("relations-tie", relations, full, |h| {
            let tie = h.query_all_by_label_contains("Ela Tuna").find(|n| {
                let node = n.accesskit_node();
                node.role() == Role::Button
                    && node.label().is_some_and(|l| l.contains("İlyas") || l.contains("Suna"))
            });
            tie.expect("a relation").click();
            h.run_steps(20);
        }),
        at("relations-none", relations, Book::default, |_| {}),
        at("map", map, full, |_| {}),
        at("map-maps", map, full, |h| click(h, tr("Change this map"))),
        at("map-rename", map, full, |h| {
            click(h, tr("Change this map"));
            click(h, tr("Rename map…"));
        }),
        at("map-delete", map, full, |h| {
            click(h, tr("Change this map"));
            click(h, tr("Delete map…"));
        }),
        at("map-pin", map, full, |h| {
            let b = &h.state().as_ref().unwrap().session.as_ref().unwrap().book;
            let place = b.maps[0].pins.iter().find_map(|p| match p.target {
                PinTarget::Place(id) => b.sheets.get(&id).map(|s| s.name.clone()),
                _ => None,
            });
            let place = place.expect("the sample has a place on its map");
            let all = h.query_all_by_label_contains(&place).map(|n| n.rect().center());
            let at = all.min_by(|a, b| (a.y).total_cmp(&b.y)).unwrap_or(pos2(400.0, 300.0));
            mouse(h, at, PointerButton::Secondary);
        }),
        at("map-moment", map, full, |h| {
            let s = h.state_mut().as_mut().unwrap().session.as_mut().unwrap();
            s.nav.playhead.at = Some(5);
            h.run_steps(60);
        }),
        at("map-none", map, Book::default, |_| {}),
        at("progress", progress, full, |_| {}),
        at("progress-middle", progress, full, |h| scroll(h, 650.0)),
        at("progress-late", progress, full, |h| scroll(h, 1300.0)),
        at("progress-end", progress, full, |h| scroll(h, 9000.0)),
        at("progress-all", progress, full, |h| {
            click(h, &format!("{}: {}", tr("Book"), "The Salt Road"));
            click(h, tr("All books"));
        }),
        at("progress-date", progress, full, |h| click(h, tr("Deadline"))),
        at("progress-none", progress, Book::default, |_| {}),
        at("publish", publish, full, |_| {}),
        at("publish-more", publish, full, |h| scroll(h, 9000.0)),
        at("publish-print", publish, full, |h| pick(h, Role::RadioButton, tr("Print book (PDF)"))),
        at("publish-pages", publish, full, |h| pick(h, Role::Tab, tr("Pages around the story"))),
        at("publish-none", publish, Book::default, |_| {}),
    ]
}

fn open(language: Language, size: Vec2, theme: ThemeKind, station: &Station, draw: bool) -> Ui {
    clock::fix("2027-03-14T19:30");
    fonts::fix(include_bytes!("../../../assets/test-fonts/cjk.otf"));
    let prefs = Prefs {
        theme,
        interface: Some(language),
        author: "Defne Aydın".into(),
        recent: shelf(),
        ..Prefs::default()
    };
    let mut session = Some(station.view.map(|view| {
        let mut s = Session::new((station.book)(), None, None);
        s.nav.view = view;
        s
    }));
    let mut builder = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0);
    if draw {
        builder = builder.with_pixels_per_point(1.5).wgpu();
    }
    let mut h = builder.build_ui_state(
        move |ui, app: &mut Option<App>| {
            app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), session.take().flatten())).ui(ui);
        },
        None,
    );
    h.run_steps(8);
    (station.act)(&mut h);
    h
}

/// Runs `work` for all languages that MENUS names, on a few threads.
fn in_languages(work: impl Fn(Language) + Sync) {
    let menus = std::env::var("MENUS").unwrap_or_default();
    let wanted = |l: &Language| menus.is_empty() || menus.split(',').any(|m| m == l.code());
    let all: Vec<_> = Language::ALL.into_iter().filter(wanted).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while let Some(l) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    work(*l);
                }
            });
        }
    });
}
fn wanted(name: &str) -> bool {
    let only = std::env::var("TOUR").unwrap_or_default();
    only.is_empty() || only.split(',').any(|o| name.starts_with(o))
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let sizes = std::env::var("SIZE").unwrap_or_default();
    in_languages(|l| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots").join(l.code());
        std::fs::create_dir_all(&dir).unwrap();
        for (i, s) in stations().iter().enumerate().filter(|s| wanted(s.1.name)) {
            for (size, end) in [(WIDE, "wide"), (SMALL, "small")] {
                if !sizes.is_empty() && sizes != end {
                    continue;
                }
                let theme = [ThemeKind::Light, ThemeKind::Dark, ThemeKind::Parchment][i % 3];
                let mut h = open(l, size, theme, s, true);
                h.render().unwrap().save(dir.join(format!("tour-{}-{end}.png", s.name))).unwrap();
            }
        }
    });
}

/// Texts of the sample that are too long on purpose, what the edge of the chart of relations cuts,
/// and the bar with the way through the story, which looks after itself.
fn known() -> [&'static str; 10] {
    [
        "Knows more than she says",
        "The father, gone for eight years",
        "The map in the stove",
        "father",
        "İ",
        "İlyas",
        "Kerem",
        "Meryem",
        tr("The whole story"),
        tr("Everyone##instead of following one character"),
    ]
}

/// The languages with the longest words, the author's own, and one for each other script.
const TIGHT: [Language; 12] = [
    Language::German,
    Language::Greek,
    Language::Spanish,
    Language::French,
    Language::Finnish,
    Language::Portuguese,
    Language::Ukrainian,
    Language::Turkish,
    Language::Arabic,
    Language::Hindi,
    Language::Vietnamese,
    Language::Japanese,
];

/// Every text has room on the stations of one screen. MENUS and TOUR choose others.
fn room(screen: &str) {
    let menus = std::env::var("MENUS").unwrap_or_default();
    let named = |l: &Language| menus.split(',').any(|m| m == l.code() || m == "all");
    for l in Language::ALL.into_iter().filter(|l| if menus.is_empty() { TIGHT.contains(l) } else { named(l) })
    {
        for s in stations().iter().filter(|s| s.name.starts_with(screen) && wanted(s.name)) {
            for size in [SMALL, WIDE] {
                // In a wide window the longest words are enough.
                if size == WIDE && menus.is_empty() && l != Language::German && l != Language::Ukrainian {
                    continue;
                }
                let h = open(l, size, ThemeKind::Light, s, false);
                fit::check(&h.output().shapes, &known(), &format!("{l:?}, {}, {}", s.name, size.x));
            }
        }
    }
}
#[test]
fn every_text_of_the_first_screen_has_room() {
    room("home");
}
#[test]
fn every_text_of_the_world_has_room() {
    room("world");
}
#[test]
fn every_text_of_the_relations_has_room() {
    room("relations");
}
#[test]
fn every_text_of_the_map_has_room() {
    room("map");
}
#[test]
fn every_text_of_the_progress_has_room() {
    room("progress");
}
#[test]
fn every_text_of_the_publish_screen_has_room() {
    room("publish");
}
