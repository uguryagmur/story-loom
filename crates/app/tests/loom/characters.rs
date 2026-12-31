//! The layer "characters" of the loom.

use super::common::*;
use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Vec2, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, NodeId, SheetId, SheetKind, moment::Order, story::ThreadId};
use storyloom::{
    app::App, cx::View, prefs::Prefs, sample, session::Session, theme::ThemeKind, views::loom::layer::Target,
};

const OTHERS: [&str; 5] = ["notes", "plotlines", "places", "links", "rhythm"];

/// What a picture shows: name, series, size, how often to zoom in, and what to do then.
type Picture = (&'static str, fn() -> Book, Vec2, usize, fn(&mut Ui));

/// The loom with this layer alone.
fn open_at(book: Book, size: Vec2) -> Ui {
    open_with(only(&["characters"]), book, size)
}
fn open(book: Book) -> Ui {
    open_at(book, vec2(1280.0, 800.0))
}
fn who(h: &mut Ui, name: &str) -> SheetId {
    *book(h).sheets.iter().find(|s| s.1.name == name).unwrap().0
}
fn thread(h: &mut Ui, name: &str) -> Target {
    Target::Thread(ThreadId::Character(who(h, name)))
}
fn select(h: &mut Ui, name: &str) {
    let target = thread(h, name);
    let pos = at(h, target);
    click_at(h, pos);
    h.run_steps(40); // until the panel has slid in or out
}
fn right_click_at(h: &mut Ui, pos: Pos2) {
    h.event(Event::PointerMoved(pos));
    h.step();
    for pressed in [true, false] {
        let (button, modifiers) = (PointerButton::Secondary, Modifiers::NONE);
        h.event(Event::PointerButton { pos, button, pressed, modifiers });
        h.step();
    }
    h.run_steps(10);
}
/// The panel beside the canvas is open while something is selected.
fn selected(h: &Ui) -> bool {
    h.query_by_label("Close").is_some()
}
fn is_in(h: &mut Ui, who: SheetId, scene: NodeId) -> bool {
    book(h).node(scene).characters.contains(&who)
}
fn undo(h: &mut Ui) {
    click(h, "Undo");
}

#[test]
fn a_click_on_a_thread_selects_and_a_second_one_lets_go() {
    let mut h = open(sample::series());
    for name in ["Ela Tuna", "Kerem", "İlyas"] {
        select(&mut h, name);
        assert!(selected(&h) && sees(&h, name), "{name}");
        select(&mut h, name);
        assert!(!selected(&h), "{name}");
    }
}

#[test]
fn names_at_the_left_edge_select_and_open_the_sheet() {
    let mut h = open(sample::series());
    click(&mut h, "Suna Tuna");
    assert!(selected(&h));
    h.key_press(Key::Escape);
    h.run_steps(20);
    assert!(!selected(&h));
    h.get_by_label("Suna Tuna").click_secondary();
    h.run_steps(10);
    click(&mut h, "Open the sheet");
    let suna = who(&mut h, "Suna Tuna");
    let nav = &app(&mut h).session.as_ref().unwrap().nav;
    assert_eq!((nav.view, nav.sheet), (View::World, Some(suna)));
}

#[test]
fn a_name_stays_at_the_edge_when_the_start_is_out_of_sight() {
    let mut h = open(sample::series());
    assert!(h.query_by_label("Kerem").is_none(), "his name stands at the start of the thread");
    for _ in 0..3 {
        click(&mut h, "Zoom in");
    }
    let mouse = pos2(800.0, 500.0);
    h.event(Event::PointerMoved(mouse));
    for _ in 0..12 {
        h.event(Event::MouseWheel {
            unit: eframe::egui::MouseWheelUnit::Point,
            delta: vec2(-120.0, 0.0),
            phase: eframe::egui::TouchPhase::Move,
            source: eframe::egui::MouseWheelSource::Trackpad,
            modifiers: Modifiers::NONE,
        });
        h.step();
    }
    h.run_steps(20);
    let names = ["Kerem", "İlyas", "Ela Tuna", "Aunt Şükran"].map(|n| h.get_by_label(n).rect());
    for (i, a) in names.iter().enumerate() {
        assert!(names[i + 1..].iter().all(|b| !a.shrink(1.0).intersects(*b)), "names lie apart");
    }
}

#[test]
fn the_menu_of_a_thread_takes_out_of_the_scene_below_it() {
    let mut h = open(sample::series());
    let scene = book(&mut h).scenes()[0];
    let ela = who(&mut h, "Ela Tuna");
    assert_eq!(book(&mut h).node(scene).pov, Some(ela));
    let (thread, x) =
        (at(&mut h, Target::Thread(ThreadId::Character(ela))), at(&mut h, Target::Node(scene)).x);
    assert_eq!(thread.x, x, "the first scene she is in");
    right_click_at(&mut h, thread);
    assert!(sees(&h, "Open the sheet"));
    click(&mut h, "Take out of “A key without a door”");
    assert!(!is_in(&mut h, ela, scene));
    assert_eq!(book(&mut h).node(scene).pov, None, "nor does she tell it");
    undo(&mut h);
    assert!(is_in(&mut h, ela, scene) && book(&mut h).node(scene).pov == Some(ela));
}

#[test]
fn a_click_into_a_row_adds_to_the_scene() {
    let mut h = open(sample::series());
    click(&mut h, "Rows");
    let scenes = book(&mut h).scenes();
    let kerem = who(&mut h, "Kerem");
    let free = scenes[40];
    assert!(!is_in(&mut h, kerem, free));
    let pos = at(&mut h, Target::Crossing(ThreadId::Character(kerem), free));
    click_at(&mut h, pos);
    assert!(is_in(&mut h, kerem, free));
    assert!(!selected(&h), "adding does not select");
    right_click_at(&mut h, pos);
    let label = format!("Take out of “{}”", book(&mut h).node(free).title);
    click(&mut h, &label);
    assert!(!is_in(&mut h, kerem, free));
    undo(&mut h);
    assert!(is_in(&mut h, kerem, free));
    undo(&mut h);
    assert!(!is_in(&mut h, kerem, free), "one step for each");

    let bar = at(&mut h, Target::Node(scenes[24]));
    click_at(&mut h, pos2(bar.x, pos.y));
    assert!(selected(&h), "a click on a bar selects");
}

#[test]
fn rows_do_not_add_while_scenes_are_too_small_to_tell_apart() {
    let mut h = open(huge());
    click(&mut h, "Rows");
    let before = book(&mut h).clone();
    let row = thread(&mut h, "Kişi 3");
    let pos = at(&mut h, row) + vec2(150.0, 0.0);
    click_at(&mut h, pos);
    let scenes = before.scenes();
    assert!(scenes.iter().all(|s| before.node(*s).characters == book(&mut h).node(*s).characters));
    assert!(selected(&h));
}

#[test]
fn whoever_is_selected_stays_when_few_are_shown() {
    let mut h = open(huge());
    let (few, rare) = (thread(&mut h, "Kişi 3"), thread(&mut h, "Kişi 1"));
    let there = |h: &mut Ui, t| app(h).views.loom.find(t).is_some();
    assert!(there(&mut h, few) && !there(&mut h, rare));
    click(&mut h, "Rows");
    click(&mut h, "Show all 150");
    assert!(there(&mut h, few) && there(&mut h, rare));
    click(&mut h, "Kişi 1");
    click(&mut h, "Show the most present");
    assert!(there(&mut h, few) && there(&mut h, rare));
    click(&mut h, "Weave");
    assert!(there(&mut h, rare));
}

#[test]
fn works_without_characters_and_when_one_is_deleted() {
    let mut b = sample::series();
    b.sheets.keys().copied().collect::<Vec<_>>().into_iter().for_each(|s| b.remove_sheet(s));
    let mut h = open(b);
    assert!(h.query_by_label("Rows").is_none(), "nothing to choose");

    let mut b = book(&mut h).clone();
    let lonely = b.add_sheet(SheetKind::Character, "Işıl");
    b.add_sheet(SheetKind::Character, "İnci");
    let mut h = open(b);
    click(&mut h, "Rows");
    click(&mut h, "Işıl");
    assert!(selected(&h), "a character without a scene has a row");
    let session = app(&mut h).session.as_mut().unwrap();
    session.book.remove_sheet(lonely);
    session.revision += 1;
    h.run_steps(20);
    assert!(sees(&h, "İnci") && !sees(&h, "Işıl"));
    click(&mut h, "Weave");
    assert!(sees(&h, "Characters"));
}

#[test]
fn every_zoom_shows_every_thread_in_both_orders() {
    let mut h = open_at(sample::series(), vec2(820.0, 560.0));
    for order in [Order::Reading, Order::Story] {
        sort(&mut h, order);
        click(&mut h, "Show everything");
        let first = thread(&mut h, "Ela Tuna");
        for _ in 0..9 {
            if let Some(place) = app(&mut h).views.loom.find(first) {
                assert!(place.is_finite() && place.left() > 180.0);
            }
            click(&mut h, "Zoom in");
        }
    }
}

/// With all 150 characters and in rows, the screen has the same 4 ms.
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_everybody_on_the_loom() {
    for form in ["Weave", "Rows"] {
        let mut h = open_at(huge(), vec2(1440.0, 900.0));
        click(&mut h, "Rows");
        click(&mut h, form);
        click(&mut h, "Show all 150");
        for level in 0..14 {
            h.event(Event::PointerMoved(pos2(800.0, 500.0)));
            h.run_steps(30);
            let mut times: Vec<_> = (0..90)
                .map(|i| {
                    h.event(Event::MouseWheel {
                        unit: eframe::egui::MouseWheelUnit::Point,
                        delta: if i % 20 < 10 { vec2(-60.0, -20.0) } else { vec2(60.0, 20.0) },
                        phase: eframe::egui::TouchPhase::Move,
                        source: eframe::egui::MouseWheelSource::Trackpad,
                        modifiers: Modifiers::NONE,
                    });
                    let start = std::time::Instant::now();
                    h.step();
                    start.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            times.sort_by(f64::total_cmp);
            println!("{form}, zoom {level}: median {:.2} ms, slowest {:.2} ms", times[45], times[89]);
            assert!(times[45] < 4.0, "{form}, zoom {level}: {:.2} ms", times[45]);
            click(&mut h, "Zoom in");
        }
    }
}

/// Pictures in target/shots/weave-*.png; WEAVE=huge writes only those with "huge" in the name.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_the_weave() {
    let (wide, small) = (vec2(1280.0, 800.0), vec2(820.0, 560.0));
    let huge: fn() -> Book = huge;
    let nothing: fn(&mut Ui) = |_| {};
    let all: Vec<Picture> = vec![
        ("fit", sample::series, wide, 0, nothing),
        ("closer", sample::series, wide, 3, nothing),
        ("titles", sample::series, wide, 6, nothing),
        ("small", sample::series, small, 0, nothing),
        ("selected", sample::series, wide, 0, |h| select(h, "Ela Tuna")),
        ("rows", sample::series, wide, 0, |h| click(h, "Rows")),
        ("rows-closer", sample::series, wide, 3, |h| click(h, "Rows")),
        ("one-book", sample::book, wide, 0, nothing),
        ("huge", huge, wide, 0, nothing),
        ("huge-3", huge, wide, 3, nothing),
        ("huge-6", huge, wide, 6, nothing),
        ("huge-8", huge, wide, 8, nothing),
        ("huge-all", huge, wide, 0, |h| click(h, "Show all 150")),
        ("huge-rows", huge, wide, 0, |h| click(h, "Rows")),
    ];
    let only = std::env::var("WEAVE").unwrap_or_default();
    let mut jobs = vec![];
    for theme in [ThemeKind::Light, ThemeKind::Dark, ThemeKind::Parchment] {
        for p in &all {
            let name = format!("{}-{}", p.0, format!("{theme:?}").to_lowercase());
            if only.split(',').any(|o| name.contains(o)) {
                jobs.push((theme, name, p));
            }
        }
    }
    let next = std::sync::Mutex::new(jobs.into_iter());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                loop {
                    let Some((theme, name, p)) = next.lock().unwrap().next() else { break };
                    picture(theme, &name, p);
                }
            });
        }
    });
}

fn picture(theme: ThemeKind, name: &str, (_, book, size, zoom, act): &Picture) {
    let mut s = Session::new(book(), None, None);
    s.nav.view = View::Loom;
    let mut prefs = Prefs { theme, ..Prefs::default() };
    prefs.loom.hidden = OTHERS.map(String::from).into();
    let mut s = Some(s);
    let mut h: Ui = Harness::builder().with_size(*size).with_pixels_per_point(1.5).wgpu().build_ui_state(
        move |ui, app: &mut Option<App>| {
            app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), s.take())).ui(ui);
        },
        None,
    );
    h.run_steps(8);
    (0..*zoom).for_each(|_| click(&mut h, "Zoom in"));
    act(&mut h);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    h.render().unwrap().save(dir.join(format!("weave-{name}.png"))).unwrap();
}
