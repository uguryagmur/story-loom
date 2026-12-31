//! The layer "places" of the loom.

use super::common::*;
use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Role, Vec2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, NodeId, SheetId, SheetKind, story::ThreadId};
use storyloom::{
    app::App, cx::View, prefs::Prefs, sample, session::Session, theme::ThemeKind, views::loom::layer::Target,
};

/// The loom with this layer alone.
fn open_at(book: Book, size: Vec2) -> Ui {
    open_with(only(&["places"]), book, size)
}
fn open(book: Book) -> Ui {
    open_at(book, vec2(1280.0, 800.0))
}
pub fn button(h: &mut Ui, pos: Pos2, button: PointerButton, pressed: bool) {
    h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
    h.step();
}
pub fn hold(h: &mut Ui, from: Pos2, to: Pos2) {
    h.event(Event::PointerMoved(from));
    h.step();
    button(h, from, PointerButton::Primary, true);
    for part in [0.3, 0.7, 1.0, 1.0] {
        h.event(Event::PointerMoved(from + (to - from) * part));
        h.step();
    }
}
pub fn drag(h: &mut Ui, from: Pos2, to: Pos2) {
    hold(h, from, to);
    button(h, to, PointerButton::Primary, false);
    h.run_steps(5);
}
pub fn right_click(h: &mut Ui, pos: Pos2) {
    h.event(Event::PointerMoved(pos));
    h.step();
    button(h, pos, PointerButton::Secondary, true);
    button(h, pos, PointerButton::Secondary, false);
    h.run_steps(5);
}
pub fn undo(h: &mut Ui) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(5);
}
fn place(b: &Book, name: &str) -> SheetId {
    *b.sheets.iter().find(|(_, s)| s.kind == SheetKind::Place && s.name == name).unwrap().0
}
/// Where a scene is on the lane of a place.
fn on_lane(h: &mut Ui, place: SheetId, scene: NodeId) -> Pos2 {
    at(h, Target::Crossing(ThreadId::Place(place), scene))
}
fn free_scene(at: usize) -> (Ui, NodeId) {
    let mut b = sample::series();
    let scene = b.scenes()[at];
    b.node_mut(scene).place = None;
    (open(b), scene)
}

#[test]
fn dragging_a_scene_to_another_lane_moves_it_there() {
    let mut h = open(sample::series());
    let scene = book(&mut h).scenes()[4];
    let [harbour, sea] = ["Kızılada harbour", "Open sea"].map(|n| place(book(&mut h), n));
    let (from, to) = (on_lane(&mut h, harbour, scene), on_lane(&mut h, sea, scene));
    hold(&mut h, from, to);
    assert_eq!(book(&mut h).node(scene).place, Some(harbour), "only a preview until it is dropped");
    button(&mut h, to, PointerButton::Primary, false);
    h.run_steps(3);
    assert_eq!(book(&mut h).node(scene).place, Some(sea));
    undo(&mut h);
    assert_eq!(book(&mut h).node(scene).place, Some(harbour), "one step");

    hold(&mut h, from, to);
    h.key_press(Key::Escape);
    h.run_steps(3);
    button(&mut h, to, PointerButton::Primary, false);
    drag(&mut h, from, from + vec2(60.0, 3.0));
    assert_eq!(book(&mut h).node(scene).place, Some(harbour), "Escape and the same lane change nothing");
}

#[test]
fn a_click_on_a_free_crossing_places_the_scene() {
    let (mut h, scene) = free_scene(7);
    let archive = place(book(&mut h), "The archive");
    let pos = on_lane(&mut h, archive, scene);
    click_at(&mut h, pos);
    assert_eq!(book(&mut h).node(scene).place, Some(archive));
    undo(&mut h);
    assert_eq!(book(&mut h).node(scene).place, None);
    let taken = book(&mut h).scenes()[20];
    let before = book(&mut h).node(taken).place;
    let pos = on_lane(&mut h, archive, taken);
    click_at(&mut h, pos);
    assert_eq!(book(&mut h).node(taken).place, before, "a scene that has a place stays there");
}

#[test]
fn the_menu_takes_a_scene_away_and_puts_it_elsewhere() {
    let mut h = open(sample::series());
    let scene = book(&mut h).scenes()[7];
    let [archive, island] = ["The archive", "The island"].map(|n| place(book(&mut h), n));
    let pos = on_lane(&mut h, archive, scene);
    right_click(&mut h, pos);
    click(&mut h, "Take away “Two signatures”");
    assert_eq!(book(&mut h).node(scene).place, None);
    undo(&mut h);
    let pos = on_lane(&mut h, island, scene);
    right_click(&mut h, pos);
    click(&mut h, "Move here: “Two signatures”");
    assert_eq!(book(&mut h).node(scene).place, Some(island));
    undo(&mut h);
    assert_eq!(book(&mut h).node(scene).place, Some(archive));
}

#[test]
fn a_name_selects_its_lane_and_opens_the_sheet() {
    let mut h = open(sample::series());
    let name = |h: &Ui| h.get_by_role_and_label(Role::Button, "The archive").rect().center();
    let pos = name(&h);
    click_at(&mut h, pos);
    assert!(sees(&h, "Close"), "the panel is open");
    click_at(&mut h, pos);
    assert!(!sees(&h, "Close"), "a second click lets go");
    let pos = name(&h);
    right_click(&mut h, pos);
    click(&mut h, "Open the sheet");
    let archive = place(book(&mut h), "The archive");
    let nav = &app(&mut h).session.as_ref().unwrap().nav;
    assert_eq!((nav.view, nav.sheet), (View::World, Some(archive)));
}

#[test]
fn the_most_used_places_come_first_and_the_others_on_demand() {
    let mut h = open(huge());
    let places: Vec<SheetId> =
        book(&mut h).sheets.iter().filter(|s| s.1.kind == SheetKind::Place).map(|s| *s.0).collect();
    let shown = |h: &mut Ui| {
        let loom = &app(h).views.loom;
        places.iter().filter(|p| loom.find(Target::Thread(ThreadId::Place(**p))).is_some()).count()
    };
    // The layer may be below the edge of the window, but its button is not.
    assert_eq!(shown(&mut h), 8);
    click(&mut h, "Show all 40");
    assert_eq!(shown(&mut h), 40);
    click(&mut h, "Show fewer");
    assert_eq!(shown(&mut h), 8);
}

#[test]
fn a_new_place_waits_for_its_first_scene() {
    let mut b = sample::book();
    b.scenes().into_iter().for_each(|s| b.node_mut(s).place = None);
    b.sheets.retain(|_, s| s.kind != SheetKind::Place);
    let mut h = open(b.clone());
    h.run_steps(2);
    let new = b.add_sheet(SheetKind::Place, "Çeşme");
    let mut h = open(b);
    let scene = book(&mut h).scenes()[2];
    let pos = on_lane(&mut h, new, scene);
    click_at(&mut h, pos);
    assert_eq!(book(&mut h).node(scene).place, Some(new));
}

/// With all lanes and a selected one, at every zoom and while moving.
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_all_places() {
    let mut h = open_at(huge(), vec2(1440.0, 900.0));
    click(&mut h, "Show all 40");
    let pos = h.get_by_role_and_label(Role::Button, "Yer 3").rect().center();
    click_at(&mut h, pos);
    let mut worst: f64 = 0.0;
    for level in 0..14 {
        h.event(Event::PointerMoved(Pos2::new(700.0, 500.0)));
        let mut times = vec![];
        for i in 0..60 {
            h.event(Event::MouseWheel {
                unit: eframe::egui::MouseWheelUnit::Point,
                delta: vec2(if i % 40 < 20 { -60.0 } else { 60.0 }, 0.0),
                phase: eframe::egui::TouchPhase::Move,
                source: eframe::egui::MouseWheelSource::Trackpad,
                modifiers: Modifiers::NONE,
            });
            let start = std::time::Instant::now();
            h.step();
            times.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        times.sort_by(f64::total_cmp);
        println!("zoom {level}: median {:.2} ms", times[30]);
        worst = worst.max(times[30]);
        click(&mut h, "Zoom in");
    }
    assert!(worst < 4.0, "{worst:.2} ms");
}

/// Saves target/shots/<name>-<theme>.png of the loom, after `set_up`, in all themes.
pub fn pictures(name: &str, book: &Book, size: Vec2, set_up: impl Fn(&mut Ui) + Sync) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let picture = |theme, suffix| {
        let mut s = Session::new(book.clone(), None, None);
        s.nav.view = View::Loom;
        let mut prefs = Prefs { theme, ..Prefs::default() };
        prefs.loom.hidden = ["plotlines", "characters", "links", "rhythm"].map(String::from).into();
        let mut s = Some(s);
        let mut h: Ui = Harness::builder()
            .with_size(size)
            .with_pixels_per_point(1.5)
            .with_step_dt(1.0 / 60.0)
            .wgpu()
            .build_ui_state(
                move |ui, app: &mut Option<App>| {
                    app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), s.take())).ui(ui);
                },
                None,
            );
        h.run_steps(8);
        set_up(&mut h);
        h.render().unwrap().save(dir.join(format!("{name}-{suffix}.png"))).unwrap();
    };
    std::thread::scope(|s| {
        s.spawn(|| picture(ThemeKind::Light, "light"));
        s.spawn(|| picture(ThemeKind::Dark, "dark"));
        s.spawn(|| picture(ThemeKind::Parchment, "parchment"));
    });
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_places() {
    let (wide, small) = (vec2(1280.0, 800.0), vec2(820.0, 560.0));
    let mut b = sample::series();
    for i in [5, 6, 30] {
        let scene = b.scenes()[i];
        b.node_mut(scene).place = None;
    }
    pictures("places-fit", &sample::series(), wide, |_| {});
    pictures("places-closer", &b, wide, |h| (0..2).for_each(|_| click(h, "Zoom in")));
    pictures("places-titles", &b, wide, |h| {
        (0..5).for_each(|_| click(h, "Zoom in"));
    });
    pictures("places-selected", &b, wide, |h| click(h, "Kızılada harbour"));
    pictures("places-drag", &sample::series(), wide, |h| {
        (0..2).for_each(|_| click(h, "Zoom in"));
        let scene = book(h).scenes()[28];
        let [from, to] = ["Holt House", "Open sea"].map(|n| place(book(h), n));
        let (from, to) = (on_lane(h, from, scene), on_lane(h, to, scene));
        hold(h, from, to);
    });
    pictures("places-small", &sample::series(), small, |_| {});
    pictures("places-one-book", &sample::book(), wide, |h| {
        app(h).session.as_mut().unwrap().nav.playhead.order = loom_core::moment::Order::Reading;
        h.run_steps(5);
    });
    pictures("places-huge", &huge(), wide, |_| {});
    pictures("places-huge-closer", &huge(), wide, |h| {
        (0..5).for_each(|_| click(h, "Zoom in"));
    });
}
