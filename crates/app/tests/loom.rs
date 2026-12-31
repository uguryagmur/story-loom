//! The loom, used like the author does.

use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Vec2, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, story::ThreadId};
use storyloom::{
    app::App, cx::View, prefs::Prefs, sample, session::Session, theme::ThemeKind, views::loom::layer::Target,
};

type Ui = Harness<'static, Option<App>>;

/// Making it takes a while, copying it does not.
fn huge() -> Book {
    static HUGE: std::sync::OnceLock<Book> = std::sync::OnceLock::new();
    HUGE.get_or_init(|| sample::huge(5)).clone()
}
fn open_at(book: Book, size: Vec2) -> Ui {
    let mut s = Session::new(book, None, None);
    s.nav.view = View::Loom;
    let mut s = Some(s);
    let mut h = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, app: &mut Option<App>| {
            app.get_or_insert_with(|| App::new(ui.ctx(), Prefs::default(), s.take())).ui(ui);
        },
        None,
    );
    h.run_steps(8);
    h
}
fn open(book: Book) -> Ui {
    open_at(book, vec2(1280.0, 800.0))
}
fn app(h: &mut Ui) -> &mut App {
    h.state_mut().as_mut().unwrap()
}
fn book(h: &mut Ui) -> &mut Book {
    &mut app(h).session.as_mut().unwrap().book
}
/// The middle of something on the canvas.
fn at(h: &mut Ui, target: Target) -> Pos2 {
    app(h).views.loom.find(target).unwrap_or_else(|| panic!("{target:?} is not on screen")).center()
}
fn click_at(h: &mut Ui, pos: Pos2) {
    h.event(Event::PointerMoved(pos));
    h.step();
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        h.step();
    }
    h.run_steps(20);
}
fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(40);
}
fn sees(h: &Ui, label: &str) -> bool {
    h.query_all_by_label_contains(label).next().is_some()
}

#[test]
fn all_books_lie_side_by_side() {
    let mut h = open(sample::series());
    let volumes = book(&mut h).volumes().to_vec();
    let x: Vec<_> = volumes.iter().map(|v| at(&mut h, Target::Node(*v)).x).collect();
    assert!(x[0] < x[1] && x[1] < x[2]);
    let scenes = book(&mut h).scenes();
    let (first, last) = (at(&mut h, Target::Node(scenes[0])).x, at(&mut h, Target::Node(scenes[54])).x);
    assert!(first > 260.0 && last < 1280.0, "everything is in the window at first");
}

#[test]
fn a_click_selects_and_escape_lets_go() {
    let mut h = open(sample::series());
    let scene = book(&mut h).scenes()[20];
    let pos = at(&mut h, Target::Node(scene));
    click_at(&mut h, pos);
    assert_eq!(app(&mut h).session.as_ref().unwrap().nav.node, Some(scene));
    assert!(h.query_by_label("Close").is_some(), "the panel is open");
    h.key_press(Key::ArrowRight);
    h.run_steps(5);
    let next = book(&mut h).scenes()[21];
    assert_eq!(app(&mut h).session.as_ref().unwrap().nav.node, Some(next));
    h.key_press(Key::Escape);
    h.run_steps(20);
    assert!(h.query_by_label("Close").is_none());
}

#[test]
fn a_double_click_opens_the_scene_in_the_editor() {
    let mut h = open(sample::series());
    let scene = book(&mut h).scenes()[3];
    let pos = at(&mut h, Target::Node(scene));
    for pressed in [true, false, true, false] {
        let button = PointerButton::Primary;
        h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
        h.step();
    }
    h.run_steps(5);
    let nav = &app(&mut h).session.as_ref().unwrap().nav;
    assert_eq!((nav.view, nav.node), (View::Write, Some(scene)));
}

#[test]
fn books_can_be_switched_off() {
    let mut h = open(sample::series());
    let volumes = book(&mut h).volumes().to_vec();
    click(&mut h, "The Drowned Map");
    assert!(app(&mut h).views.loom.find(Target::Node(volumes[1])).is_none());
    assert!(app(&mut h).views.loom.find(Target::Node(volumes[2])).is_some());
    click(&mut h, "The Salt Road");
    click(&mut h, "The Last Lamp");
    assert!(app(&mut h).views.loom.find(Target::Node(volumes[0])).is_none(), "and nothing breaks");
}

#[test]
fn zooming_and_moving() {
    let mut h = open(sample::series());
    let volume = book(&mut h).volumes()[1];
    let width = |h: &mut Ui| app(h).views.loom.find(Target::Node(volume)).unwrap().width();
    let before = width(&mut h);
    click(&mut h, "Zoom in");
    let zoomed = width(&mut h);
    assert!((zoomed / before - 1.6).abs() < 0.05, "{before} {zoomed}");
    let from = at(&mut h, Target::Node(volume)).x;
    h.event(Event::PointerMoved(pos2(700.0, 500.0)));
    h.event(Event::MouseWheel {
        unit: eframe::egui::MouseWheelUnit::Point,
        delta: vec2(-80.0, 0.0),
        phase: eframe::egui::TouchPhase::Move,
        source: eframe::egui::MouseWheelSource::Trackpad,
        modifiers: Modifiers::NONE,
    });
    h.run_steps(20);
    let to = at(&mut h, Target::Node(volume)).x;
    assert!((from - to - 80.0).abs() < 1.0, "moved by {}", from - to);
    click(&mut h, "Show everything");
    assert!((width(&mut h) - before).abs() < 0.5);
}

#[test]
fn a_book_without_scenes_offers_the_first_step() {
    let mut b = sample::book();
    b.scenes().into_iter().for_each(|s| b.trash_node(s));
    let mut h = open(b);
    click(&mut h, "Add a scene");
    assert_eq!(book(&mut h).scenes().len(), 1);
    assert!(sees(&h, "Loom"));
}

#[test]
fn small_windows_and_every_zoom_work() {
    for size in [vec2(820.0, 560.0), vec2(1280.0, 800.0)] {
        let mut h = open_at(huge(), size);
        for _ in 0..18 {
            click(&mut h, "Zoom in");
        }
        let first = book(&mut h).scenes()[0];
        _ = app(&mut h).views.loom.find(Target::Node(first));
        let who = *book(&mut h).sheets.keys().next().unwrap();
        _ = app(&mut h).views.loom.find(Target::Thread(ThreadId::Character(who)));
    }
}

/// `cargo test --release -p storyloom --test loom -- --ignored speed --nocapture`
/// The time the app needs per frame while moving through 5 books with 3,000 scenes.
#[test]
#[ignore = "timing, run with --release"]
fn speed() {
    let mut h = open_at(huge(), vec2(1440.0, 900.0));
    h.event(Event::PointerMoved(pos2(800.0, 400.0)));
    let mut worst: f64 = 0.0;
    for level in 0..14 {
        let mut times = vec![];
        for i in 0..90 {
            h.event(Event::MouseWheel {
                unit: eframe::egui::MouseWheelUnit::Point,
                delta: if i % 60 < 30 { vec2(-60.0, -20.0) } else { vec2(60.0, 20.0) },
                phase: eframe::egui::TouchPhase::Move,
                source: eframe::egui::MouseWheelSource::Trackpad,
                modifiers: Modifiers::NONE,
            });
            let start = std::time::Instant::now();
            h.step();
            times.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        times.sort_by(f64::total_cmp);
        println!("zoom {level}: median {:.2} ms, slowest of 90 {:.2} ms", times[45], times[89]);
        worst = worst.max(times[45]);
        h.get_by_label("Zoom in").click();
        h.run_steps(40);
        h.event(Event::PointerMoved(pos2(800.0, 400.0)));
        h.run_steps(2);
    }
    assert!(worst < 4.0, "{worst:.2} ms");
}

/// Pictures of richer states in target/shots/loom-*.png.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let picture = |theme, name| {
        let mut s = Session::new(huge(), None, None);
        s.nav.view = View::Loom;
        let (mut s, prefs) = (Some(s), Prefs { theme, ..Prefs::default() });
        let mut h: Ui = Harness::builder()
            .with_size(vec2(1440.0, 900.0))
            .with_pixels_per_point(1.5)
            .wgpu()
            .build_ui_state(
                move |ui, app: &mut Option<App>| {
                    app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), s.take())).ui(ui);
                },
                None,
            );
        h.run_steps(8);
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
        std::fs::create_dir_all(&dir).unwrap();
        h.render().unwrap().save(dir.join(format!("loom-huge-{name}.png"))).unwrap();
    };
    std::thread::scope(|s| {
        s.spawn(|| picture(ThemeKind::Light, "light"));
        s.spawn(|| picture(ThemeKind::Dark, "dark"));
    });
}
