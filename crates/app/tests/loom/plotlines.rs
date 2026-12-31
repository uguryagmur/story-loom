//! The layer "plotlines" of the loom.

use super::common::*;
use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Role, Vec2, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, NodeId, PlotlineId, moment::Order, story::ThreadId};
use storyloom::{
    app::App, cx::View, prefs::Prefs, sample, session::Session, theme::ThemeKind, views::loom::layer::Target,
};

/// The loom with this layer alone.
fn open_at(book: Book, size: Vec2) -> Ui {
    open_with(only(&["plotlines"]), book, size)
}
fn open(book: Book) -> Ui {
    open_at(book, vec2(1280.0, 800.0))
}
fn line(h: &mut Ui, name: &str) -> PlotlineId {
    let mut lines = book(h).plotlines.iter();
    *lines.find(|(_, p)| p.name == name).unwrap_or_else(|| panic!("no plotline {name}")).0
}
fn holds(h: &mut Ui, scene: NodeId, line: PlotlineId) -> bool {
    book(h).node(scene).plotlines.contains(&line)
}
/// Where a scene meets a plotline.
pub fn crossing(h: &mut Ui, line: PlotlineId, scene: NodeId) -> Pos2 {
    at(h, Target::Crossing(ThreadId::Plotline(line), scene))
}
pub fn button(h: &mut Ui, pos: Pos2, button: PointerButton, pressed: bool) {
    h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
    h.step();
}
pub fn right_click(h: &mut Ui, pos: Pos2) {
    h.event(Event::PointerMoved(pos));
    h.step();
    button(h, pos, PointerButton::Secondary, true);
    button(h, pos, PointerButton::Secondary, false);
    h.run_steps(10);
}
/// Presses at the first point and moves through the others. The button stays down.
pub fn pull(h: &mut Ui, way: &[Pos2]) {
    h.event(Event::PointerMoved(way[0]));
    h.step();
    button(h, way[0], PointerButton::Primary, true);
    for to in &way[1..] {
        for part in [0.3, 0.7, 1.0] {
            h.event(Event::PointerMoved(way[0].lerp(*to, part)));
            h.step();
        }
    }
}
pub fn undo(h: &mut Ui) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(5);
}
/// Clicks a name in the column on the left; the panel may show the same one.
fn click_name(h: &mut Ui, name: &str) {
    h.get_by_role_and_label(Role::Button, name).click();
    h.run_steps(40);
}
fn double_click(h: &mut Ui, name: &str) {
    let pos = h.get_by_role_and_label(Role::Button, name).rect().center();
    for pressed in [true, false, true, false] {
        button(h, pos, PointerButton::Primary, pressed);
    }
    h.run_steps(5);
}
fn type_name(h: &mut Ui, name: &str) {
    h.event(Event::Text(name.into()));
    h.step();
    h.key_press(Key::Enter);
    h.run_steps(5);
}

#[test]
fn a_click_ties_a_scene_in_and_the_menu_takes_it_out() {
    let mut h = open(sample::series());
    let (debt, scene) = (line(&mut h, "The debt"), book(&mut h).scenes()[21]);
    let pos = crossing(&mut h, debt, scene);
    h.event(Event::PointerMoved(pos));
    h.run_steps(60);
    assert!(sees(&h, "Click to add"));
    assert!(!holds(&mut h, scene, debt));
    click_at(&mut h, pos);
    assert!(holds(&mut h, scene, debt));
    assert!(h.query_by_label("Close").is_none(), "nothing is selected");
    undo(&mut h);
    assert!(!holds(&mut h, scene, debt), "one undo");

    click_at(&mut h, pos);
    right_click(&mut h, pos);
    click(&mut h, "Take out of “The debt”");
    assert!(!holds(&mut h, scene, debt));
    right_click(&mut h, pos);
    click(&mut h, "Add to “The debt”");
    assert!(holds(&mut h, scene, debt));
    click_at(&mut h, pos);
    let nav = &app(&mut h).session.as_ref().unwrap().nav;
    assert_eq!(nav.node, Some(scene), "a click on a knot selects its scene");
}

#[test]
fn dragging_from_a_knot_ties_in_all_scenes_on_the_way() {
    let mut h = open(sample::series());
    let (nil, scenes) = (line(&mut h, "Nil and Kerem"), book(&mut h).scenes());
    let before = book(&mut h).clone();
    let of = |h: &mut Ui| (20..35).filter(|i| holds(h, scenes[*i], nil)).collect::<Vec<_>>();
    assert_eq!(of(&mut h), [23, 24, 25, 26, 34]);
    let way = [26, 31].map(|i: usize| crossing(&mut h, nil, scenes[i]));

    pull(&mut h, &way);
    h.key_press(Key::Escape);
    h.run_steps(3);
    button(&mut h, way[1], PointerButton::Primary, false);
    assert!(*book(&mut h) == before, "Escape leaves everything as it was");

    pull(&mut h, &way);
    assert!(*book(&mut h) == before, "nothing changes while dragging");
    button(&mut h, way[1], PointerButton::Primary, false);
    assert_eq!(of(&mut h), [23, 24, 25, 26, 27, 28, 29, 30, 31, 34]);
    undo(&mut h);
    assert_eq!(of(&mut h), [23, 24, 25, 26, 34], "one undo for the whole drag");
}

#[test]
fn a_name_selects_and_is_changed_in_place() {
    let mut h = open(sample::series());
    let sisters = line(&mut h, "The sisters");
    click_name(&mut h, "The sisters");
    assert!(h.query_by_label("Close").is_some(), "the panel is open");
    click_name(&mut h, "The sisters");
    assert!(h.query_by_label("Close").is_none(), "a second click lets go");

    double_click(&mut h, "The sisters");
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.step();
    type_name(&mut h, "Kız kardeşler");
    assert_eq!(book(&mut h).plotlines[&sisters].name, "Kız kardeşler");
    assert!(sees(&h, "Kız kardeşler"));
    undo(&mut h);
    assert_eq!(book(&mut h).plotlines[&sisters].name, "The sisters");

    double_click(&mut h, "The sisters");
    h.event(Event::Text("x".into()));
    h.step();
    h.key_press(Key::Escape);
    h.run_steps(5);
    assert_eq!(book(&mut h).plotlines[&sisters].name, "The sisters", "Escape gives up");
    assert!(h.query_by_label("The sisters").is_some());
}

#[test]
fn the_menu_of_a_name_colours_and_deletes() {
    let mut h = open(sample::series());
    let debt = line(&mut h, "The debt");
    let menu = |h: &mut Ui| {
        h.get_by_label("The debt").click_secondary();
        h.run_steps(10);
    };
    menu(&mut h);
    click(&mut h, "Colour 8");
    assert_eq!(book(&mut h).plotlines[&debt].color, loom_core::Rgb::PALETTE[7]);
    h.key_press(Key::Escape);
    h.run_steps(10);
    menu(&mut h);
    click(&mut h, "Delete plotline…");
    assert!(sees(&h, "15 scenes belong to “The debt”"));
    click(&mut h, "Cancel");
    assert!(book(&mut h).plotlines.contains_key(&debt));
    menu(&mut h);
    click(&mut h, "Delete plotline…");
    click(&mut h, "Delete");
    assert!(!book(&mut h).plotlines.contains_key(&debt));
    book(&mut h).check();
    undo(&mut h);
    let scene = book(&mut h).scenes()[1];
    assert!(holds(&mut h, scene, debt), "its scenes come back with it");
}

#[test]
fn the_first_plotline_is_made_on_the_loom() {
    let mut b = sample::series();
    b.plotlines.keys().copied().collect::<Vec<_>>().into_iter().for_each(|p| b.remove_plotline(p));
    let mut h = open(b);
    assert!(sees(&h, "Plotlines tie scenes together"));
    click(&mut h, "New plotline");
    h.key_press(Key::Enter);
    h.run_steps(5);
    assert!(book(&mut h).plotlines.is_empty(), "nothing without a name");
    click(&mut h, "New plotline");
    type_name(&mut h, "Işığın peşinde");
    let new = line(&mut h, "Işığın peşinde");
    let scene = book(&mut h).scenes()[4];
    let pos = crossing(&mut h, new, scene);
    click_at(&mut h, pos);
    assert!(holds(&mut h, scene, new));
    undo(&mut h);
    undo(&mut h);
    assert!(book(&mut h).plotlines.is_empty(), "making and naming it was one step");
}

#[test]
fn many_plotlines_can_all_be_shown() {
    let mut h = open(huge());
    let lines: Vec<_> = book(&mut h).plotlines.keys().copied().collect();
    let shown = |h: &mut Ui| {
        let loom = &app(h).views.loom;
        lines.iter().filter(|l| loom.find(Target::Thread(ThreadId::Plotline(**l))).is_some()).count()
    };
    assert_eq!(shown(&mut h), 6);
    click(&mut h, "Show all 20");
    assert_eq!(shown(&mut h), 20);
    click(&mut h, "Show fewer");
    assert_eq!(shown(&mut h), 6);
}

#[test]
fn it_works_as_read_and_in_a_small_window() {
    let mut h = open_at(sample::series(), vec2(820.0, 560.0));
    sort(&mut h, Order::Reading);
    let (sisters, scene) = (line(&mut h, "The sisters"), book(&mut h).scenes()[8]);
    assert!(!holds(&mut h, scene, sisters));
    let pos = crossing(&mut h, sisters, scene);
    click_at(&mut h, pos);
    assert!(holds(&mut h, scene, sisters), "the scene under the mouse in this order");
    click(&mut h, "Books to show");
    click(&mut h, "The Salt Road");
    assert!(app(&mut h).views.loom.find(Target::Thread(ThreadId::Plotline(sisters))).is_some());
    book(&mut h).trash_node(scene);
    h.run_steps(5);
    book(&mut h).check();
}

/// Far away no single scene can be hit, so a click takes the whole thread.
#[test]
fn seen_from_far_a_click_selects_the_thread() {
    let mut h = open(huge());
    let scene = book(&mut h).scenes()[1500];
    let first = *book(&mut h).node(scene).plotlines.iter().next().unwrap();
    let shown = |l: &&PlotlineId| **l == first;
    let l = *book(&mut h).plotlines.keys().find(shown).unwrap();
    let before = book(&mut h).clone();
    let x = at(&mut h, Target::Node(scene)).x;
    if let Some(row) = app(&mut h).views.loom.find(Target::Thread(ThreadId::Plotline(l))) {
        click_at(&mut h, pos2(x, row.center().y));
        assert!(h.query_by_label("Close").is_some());
    }
    assert!(*book(&mut h) == before);
}

// --- time ----------------------------------------------------------------------------------

/// The time that one layer adds to a frame at every zoom, by comparing with the books alone.
/// The quarter of the frames that is fastest shows it best: what else runs here only adds time.
pub fn added_time(layer: &str) -> f64 {
    let layers = ["notes", "plotlines", "characters", "places", "links", "rhythm"];
    let run = |shown: &str| {
        let mut h = open_at(huge(), vec2(1440.0, 900.0));
        app(&mut h).prefs.loom.hidden =
            layers.iter().filter(|l| **l != shown).map(|l| l.to_string()).collect();
        let quarter = |h: &mut Ui| {
            let mut times: Vec<_> = (0..90)
                .map(|i| {
                    h.event(Event::PointerMoved(pos2(500.0 + i as f32 * 5.0, 300.0 + i as f32 * 2.0)));
                    let start = std::time::Instant::now();
                    h.step();
                    start.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            times.sort_by(f64::total_cmp);
            zoom_in(h, 1);
            times[22]
        };
        (0..14).map(|_| quarter(&mut h)).collect::<Vec<_>>()
    };
    let added: Vec<_> = run(layer).iter().zip(run("")).map(|(with, without)| with - without).collect();
    println!("{layer}: {added:.2?} ms");
    added.into_iter().fold(0.0, f64::max)
}
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_plotlines() {
    assert!(added_time("plotlines") < 1.0);
}

// --- pictures ------------------------------------------------------------------------------

/// A window that can be drawn, for pictures in target/shots.
pub fn canvas(book: Book, size: Vec2, theme: ThemeKind) -> Ui {
    let mut s = Session::new(book, None, None);
    s.nav.view = View::Loom;
    let (mut s, prefs) = (Some(s), Prefs { theme, ..Prefs::default() });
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
    h
}
pub fn save(h: &mut Ui, name: &str) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
}
pub fn zoom_in(h: &mut Ui, times: usize) {
    (0..times).for_each(|_| click(h, "Zoom in"));
}
pub const THEMES: [(ThemeKind, &str); 3] =
    [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")];

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_plotlines() {
    let size = vec2(1280.0, 800.0);
    let series = move |theme, name: &str| {
        let mut h = canvas(sample::series(), size, theme);
        let (debt, scenes) = (line(&mut h, "The debt"), book(&mut h).scenes());
        let pos = crossing(&mut h, debt, scenes[21]);
        h.event(Event::PointerMoved(pos));
        h.run_steps(3);
        save(&mut h, &format!("threads-fit-{name}"));
        click_name(&mut h, "The archive");
        save(&mut h, &format!("threads-selected-{name}"));
        click_name(&mut h, "The archive");
        zoom_in(&mut h, 2);
        save(&mut h, &format!("threads-closer-{name}"));
        zoom_in(&mut h, 2);
        save(&mut h, &format!("threads-titles-{name}"));
    };
    let states = move |theme, name: &str| {
        let mut h = canvas(sample::series(), size, theme);
        let (nil, scenes) = (line(&mut h, "Nil and Kerem"), book(&mut h).scenes());
        app(&mut h).prefs.loom.by_length = true;
        h.run_steps(3);
        sort(&mut h, Order::Reading);
        let way = [26, 31].map(|i: usize| crossing(&mut h, nil, scenes[i]));
        pull(&mut h, &way);
        save(&mut h, &format!("threads-pull-{name}"));
        button(&mut h, way[1], PointerButton::Primary, false);
        click(&mut h, "New plotline");
        h.event(Event::Text("Işığın peşinde".into()));
        h.run_steps(3);
        save(&mut h, &format!("threads-naming-{name}"));
        h.key_press(Key::Escape);
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "The debt").click_secondary();
        h.run_steps(20);
        save(&mut h, &format!("threads-menu-{name}"));
    };
    let far = move |theme, name: &str| {
        let mut h = canvas(huge(), vec2(1440.0, 900.0), theme);
        save(&mut h, &format!("threads-huge-{name}"));
        zoom_in(&mut h, 4);
        save(&mut h, &format!("threads-huge-closer-{name}"));
    };
    std::thread::scope(|s| {
        for (theme, name) in THEMES {
            s.spawn(move || series(theme, name));
            s.spawn(move || states(theme, name));
            s.spawn(move || far(theme, name));
        }
        s.spawn(|| {
            save(&mut canvas(sample::series(), vec2(820.0, 560.0), ThemeKind::Light), "threads-small")
        });
        s.spawn(|| save(&mut canvas(sample::book(), size, ThemeKind::Light), "threads-one-book"));
    });
}
