//! Drawing a map from the collection.

use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Role, Vec2, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, Language, Piece, Pin, PinTarget, SheetKind, StoryMap};
use storyloom::{
    app::App,
    cx::View,
    fonts,
    prefs::Prefs,
    session::Session,
    theme::{Theme, ThemeKind},
    views::map::drawings::{self, Spot},
};

type Ui = Harness<'static, Option<App>>;

fn open_as(book: Book, size: Vec2, theme: ThemeKind, pictures: bool) -> Ui {
    let mut session = Session::new(book, None, None);
    session.nav.view = View::Map;
    let mut session = Some(session);
    let builder = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0);
    let builder = if pictures { builder.with_pixels_per_point(1.5).wgpu() } else { builder };
    let mut h = builder.build_ui_state(
        move |ui, app: &mut Option<App>| {
            let prefs = || Prefs { theme, ..Prefs::default() };
            app.get_or_insert_with(|| App::new(ui.ctx(), prefs(), session.take())).ui(ui);
        },
        None,
    );
    h.run_steps(6);
    h
}
/// A new sheet, ready to draw on.
fn desk() -> Ui {
    let mut h =
        open_as(Book::new("Salt", "", Language::EnglishUs), vec2(1280.0, 800.0), ThemeKind::Light, false);
    click(&mut h, Role::Button, "Draw a map");
    h
}
fn map(h: &Ui) -> &StoryMap {
    &h.state().as_ref().unwrap().session.as_ref().unwrap().book.maps[0]
}
fn click(h: &mut Ui, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).click();
    h.run_steps(10);
}
fn mouse(h: &mut Ui, pos: Pos2, pressed: bool, modifiers: Modifiers) {
    h.event(Event::PointerMoved(pos));
    h.run_steps(1);
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers });
    h.run_steps(2);
}
fn drag(h: &mut Ui, from: Pos2, to: Pos2) {
    mouse(h, from, true, Modifiers::NONE);
    for i in 1..=5 {
        h.event(Event::PointerMoved(from + (to - from) * (i as f32 / 5.0)));
        h.run_steps(1);
    }
    mouse(h, to, false, Modifiers::NONE);
    h.run_steps(6);
}
fn rect(h: &Ui, role: Role, label: &str) -> Rect {
    h.get_by_role_and_label(role, label).rect()
}
/// Drags a drawing from the collection to a place on the screen.
fn put(h: &mut Ui, label: &str, to: Pos2) {
    let from = rect(h, Role::Button, label).center();
    drag(h, from, to);
}
/// What is farther down in the collection cannot be taken hold of before it is in sight.
fn search(h: &mut Ui, words: &str) {
    h.get_by_role_and_label(Role::SearchInput, "Search drawings").click();
    h.run_steps(2);
    h.event(Event::Text(words.into()));
    h.run_steps(4);
}
fn only(h: &Ui) -> Piece {
    assert_eq!(map(h).pieces.len(), 1);
    map(h).pieces[0].clone()
}

#[test]
fn a_drawing_is_dragged_onto_the_map_and_one_undo_takes_it_back() {
    let mut h = desk();
    put(&mut h, "Islands 3", pos2(800.0, 380.0));
    let piece = only(&h);
    assert_eq!(piece.drawing, "island-3");
    assert!((rect(&h, Role::Image, "Islands 3").center() - pos2(800.0, 380.0)).length() < 3.0);
    click(&mut h, Role::Button, "Undo");
    assert!(map(&h).pieces.is_empty());
}

#[test]
fn a_drawing_dropped_beside_the_map_is_nowhere() {
    let mut h = desk();
    put(&mut h, "Islands 3", pos2(120.0, 500.0));
    assert!(map(&h).pieces.is_empty());
}

#[test]
fn clicks_put_it_down_and_shift_keeps_it_in_the_hand() {
    let mut h = desk();
    click(&mut h, Role::Button, "Continents 1");
    for (x, modifiers) in [(700.0, Modifiers::SHIFT), (800.0, Modifiers::NONE), (900.0, Modifiers::NONE)] {
        h.event(Event::ModifiersChanged(modifiers));
        mouse(&mut h, pos2(x, 380.0), true, modifiers);
        mouse(&mut h, pos2(x, 380.0), false, modifiers);
        h.event(Event::ModifiersChanged(Modifiers::NONE));
        h.run_steps(30);
    }
    assert_eq!(map(&h).pieces.len(), 2, "the third click only selects");
}

#[test]
fn what_belongs_below_goes_below() {
    let mut h = desk();
    put(&mut h, "Islands 1", pos2(800.0, 300.0));
    put(&mut h, "Seas and oceans 1", pos2(800.0, 400.0));
    let names: Vec<_> = map(&h).pieces.iter().map(|p| p.drawing.as_str()).collect();
    assert_eq!(names, ["ocean-1", "island-1"]);
    click(&mut h, Role::Button, "Above all others");
    assert_eq!(map(&h).pieces[1].drawing, "ocean-1", "unless she wants it otherwise");
}

#[test]
fn it_is_moved_resized_and_turned_by_hand() {
    let mut h = desk();
    put(&mut h, "Islands 1", pos2(760.0, 360.0));
    let first = only(&h);
    drag(&mut h, pos2(760.0, 360.0), pos2(860.0, 420.0));
    let moved = only(&h);
    assert!(moved.pos[0] > first.pos[0] && moved.pos[1] > first.pos[1]);
    assert_eq!(moved.size, first.size);

    let frame = rect(&h, Role::Image, "Islands 1");
    drag(&mut h, frame.right_bottom(), frame.right_bottom() + frame.size() / 2.0);
    let large = only(&h);
    assert!((large.size / moved.size - 2.0).abs() < 0.1, "{} {}", large.size, moved.size);
    assert_eq!(large.pos, moved.pos);

    let frame = rect(&h, Role::Image, "Islands 1");
    let knob = frame.center_top() - vec2(0.0, 24.0);
    drag(&mut h, knob, frame.center() + vec2(300.0, 2.0));
    assert_eq!(only(&h).turn, 90.0, "it snaps when it lies");
    for before in [large, moved, first] {
        click(&mut h, Role::Button, "Undo");
        assert_eq!(only(&h), before, "every pull is one step");
    }
}

#[test]
fn the_buttons_do_the_same() {
    let mut h = desk();
    search(&mut h, "volc");
    put(&mut h, "Volcanoes 3", pos2(800.0, 380.0));
    let first = only(&h);
    for name in ["Larger", "Turn", "Mirror"] {
        click(&mut h, Role::Button, name);
    }
    let p = only(&h);
    assert!(p.size > first.size && p.turn == 345.0 && p.flip);
    click(&mut h, Role::Button, "Duplicate");
    assert_eq!(map(&h).pieces.len(), 2);
    h.key_press(Key::Delete);
    h.run_steps(4);
    assert_eq!(only(&h).id, first.id, "the copy was selected");
}

#[test]
fn it_is_deleted_with_the_keyboard_and_with_the_menu() {
    let mut h = desk();
    put(&mut h, "Islands 1", pos2(800.0, 380.0));
    let piece = only(&h);
    for key in [Key::Delete, Key::Backspace] {
        h.key_press(key);
        h.run_steps(4);
        assert!(map(&h).pieces.is_empty());
        click(&mut h, Role::Button, "Undo");
        assert_eq!(only(&h), piece);
        mouse(&mut h, pos2(800.0, 380.0), true, Modifiers::NONE);
        mouse(&mut h, pos2(800.0, 380.0), false, Modifiers::NONE);
        h.run_steps(30);
    }
    for pressed in [true, false] {
        let (pos, button) = (pos2(800.0, 380.0), PointerButton::Secondary);
        h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
        h.run_steps(4);
    }
    click(&mut h, Role::MenuItem, "Delete");
    assert!(map(&h).pieces.is_empty());
    click(&mut h, Role::Button, "Undo");
    assert_eq!(only(&h), piece, "one step");
}

#[test]
fn a_tall_drawing_is_put_down_as_small_as_a_wide_one() {
    let mut h = desk();
    search(&mut h, "rivers");
    put(&mut h, "Rivers 6", pos2(800.0, 380.0));
    let high = rect(&h, Role::Image, "Rivers 6").height();
    let canvas = h.get_by_role(Role::Canvas).rect();
    assert!(high < canvas.height() / 2.0, "{high}");
}

#[test]
fn a_drag_beside_all_drawings_moves_the_map() {
    let mut h = desk();
    put(&mut h, "Islands 1", pos2(700.0, 300.0));
    let (piece, at) = (only(&h), rect(&h, Role::Image, "Islands 1"));
    drag(&mut h, pos2(950.0, 500.0), pos2(900.0, 470.0));
    assert_eq!(only(&h), piece);
    assert!((rect(&h, Role::Image, "Islands 1").center() - at.center()).length() > 20.0);
}

#[test]
fn a_drawing_of_a_newer_version_is_kept() {
    let mut h = desk();
    put(&mut h, "Islands 1", pos2(700.0, 300.0));
    let b = &mut h.state_mut().as_mut().unwrap().session.as_mut().unwrap().book;
    b.maps[0].pieces[0].drawing = "moon-7".into();
    h.run_steps(4);
    assert_eq!(only(&h).drawing, "moon-7");
}

/// Where a finished map has which drawing: across, down, width, turn.
type Place = (&'static str, f32, f32, f32, f32);
const KINGDOM: [Place; 29] = [
    ("continent-1", 0.4, 0.47, 0.64, 0.0),
    ("island-3", 0.84, 0.24, 0.15, 0.0),
    ("island-5", 0.68, 0.86, 0.16, 0.0),
    ("island-2", 0.87, 0.46, 0.08, 0.0),
    ("coast-1", 0.09, 0.3, 0.07, 0.0),
    ("ice-2", 0.72, 0.16, 0.07, 0.0),
    ("desert-3", 0.59, 0.34, 0.15, 0.0),
    ("grassland-4", 0.5, 0.58, 0.08, 0.0),
    ("swamp-1", 0.2, 0.44, 0.1, 0.0),
    ("river-6", 0.355, 0.44, 0.02, -14.0),
    ("river-1", 0.52, 0.415, 0.15, 18.0),
    ("lake-4", 0.43, 0.38, 0.06, 0.0),
    ("hill-5", 0.3, 0.69, 0.1, 0.0),
    ("mountain-7", 0.31, 0.32, 0.2, 0.0),
    ("mountain-3", 0.24, 0.3, 0.09, 0.0),
    ("volcano-4", 0.84, 0.66, 0.12, 0.0),
    ("waterfall-1", 0.455, 0.28, 0.04, 0.0),
    ("forest-10", 0.22, 0.6, 0.14, 0.0),
    ("forest-5", 0.55, 0.68, 0.09, 0.0),
    ("jungle-3", 0.64, 0.45, 0.06, 0.0),
    ("town-5", 0.51, 0.27, 0.05, 0.0),
    ("town-3", 0.57, 0.53, 0.06, 0.0),
    ("town-2", 0.33, 0.6, 0.04, 0.0),
    ("town-6", 0.72, 0.36, 0.022, 0.0),
    ("ship-1", 0.77, 0.52, 0.07, 0.0),
    ("ship-2", 0.4, 0.68, 0.035, 0.0),
    ("ship-5", 0.43, 0.81, 0.09, 0.0),
    ("ship-4", 0.35, 0.165, 0.06, 0.0),
    ("ship-3", 0.715, 0.67, 0.06, 0.0),
];
fn add(book: &mut Book, places: &[Place]) {
    for (drawing, x, y, size, turn) in places {
        let id = book.new_id();
        let (drawing, pos, size, turn) = (String::from(*drawing), [*x, *y], *size, *turn);
        book.maps.last_mut().unwrap().pieces.push(Piece { id, drawing, pos, size, turn, flip: false });
    }
}
fn shots(name: &str) -> String {
    let folder = format!("{}/../../target/shots", env!("CARGO_MANIFEST_DIR"));
    std::fs::create_dir_all(&folder).unwrap();
    format!("{folder}/{name}.png")
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_all_drawings() {
    for half in 0..2 {
        let size = vec2(1400.0, 1300.0);
        let mut h = Harness::builder().with_size(size).wgpu().build_ui(move |ui| {
            let paper = Theme::of(ThemeKind::Parchment).page;
            ui.painter().rect_filled(ui.ctx().content_rect(), 0, paper);
            for (y, kind) in drawings::ALL.iter().skip(half * 10).take(10).enumerate() {
                for x in 0..kind.count {
                    let art = drawings::art(&drawings::name(kind, x)).unwrap();
                    let at = pos2(70.0 + x as f32 * 140.0, 65.0 + y as f32 * 130.0);
                    let width = 124.0_f32.min(118.0 / art.high);
                    drawings::paint(ui.painter(), &art, &Spot { at, width, turn: 0.0, flip: false }, None);
                }
            }
        });
        h.run_steps(2);
        h.render().unwrap().save(shots(&format!("drawings-{half}"))).unwrap();
    }
}

/// Places of the story on the finished map.
fn pin(book: &mut Book) {
    for (name, pos) in
        [("Karaburun", [0.51, 0.31]), ("Tuzla", [0.57, 0.57]), ("The glass hills", [0.31, 0.39])]
    {
        let place = book.add_sheet(SheetKind::Place, name);
        let id = book.new_id();
        book.maps.last_mut().unwrap().pins.push(Pin { id, target: PinTarget::Place(place), pos });
    }
}

fn picture(name: &str, size: Vec2, theme: ThemeKind, select: bool) {
    fonts::fix(include_bytes!("../../../assets/test-fonts/cjk.otf"));
    let mut h = open_as(Book::new("Salt", "", Language::EnglishUs), size, theme, true);
    click(&mut h, Role::Button, "Draw a map");
    let sea: &[Place] = if select {
        click(&mut h, Role::Button, "Add a map");
        h.get_by_label("Draw on an open sea").click();
        h.run_steps(20);
        &[]
    } else {
        // On paper the sea is a drawing, too.
        &[("ocean-1", 0.48, 0.5, 0.92, 0.0)]
    };
    let book = &mut h.state_mut().as_mut().unwrap().session.as_mut().unwrap().book;
    add(book, sea);
    add(book, &KINGDOM);
    pin(book);
    let book = book.clone();
    let mut h = open_as(book, size, theme, true);
    click(&mut h, Role::Button, "Maps");
    click(&mut h, Role::MenuItem, if select { "My map 2" } else { "My map" });
    click(&mut h, Role::RadioButton, "Draw");
    if select {
        let island = rect(&h, Role::Image, "Islands 3").center();
        mouse(&mut h, island, true, Modifiers::NONE);
        mouse(&mut h, island, false, Modifiers::NONE);
    } else {
        click(&mut h, Role::RadioButton, "Pins");
    }
    h.event(Event::PointerMoved(pos2(5.0, 5.0)));
    h.run_steps(20);
    h.render().unwrap().save(shots(name)).unwrap();
}
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_light() {
    picture("draw-light", vec2(1280.0, 800.0), ThemeKind::Light, true);
}
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_dark() {
    picture("draw-dark", vec2(1280.0, 800.0), ThemeKind::Dark, true);
}
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_parchment() {
    picture("draw-parchment", vec2(1280.0, 800.0), ThemeKind::Parchment, false);
}
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_small() {
    picture("draw-small", vec2(820.0, 560.0), ThemeKind::Light, true);
}

/// Maps full of drawings of all kinds: at rest, and while one moves the map.
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_a_map_with_300_drawings() {
    use eframe::egui::{Context, MouseWheelUnit, RawInput, TouchPhase, epaint};
    use std::time::Instant;
    let mut h = desk();
    let book = &mut h.state_mut().as_mut().unwrap().session.as_mut().unwrap().book;
    let all: Vec<String> =
        drawings::ALL.iter().flat_map(|k| (0..k.count).map(|n| drawings::name(k, n))).collect();
    for i in 0..300 {
        let drawing = all[i * 7 % all.len()].clone();
        let (kind, _) = drawings::find(&drawing).unwrap();
        let size = drawings::first_width(kind, &drawings::art(&drawing).unwrap());
        let pos = [0.05 + (i % 20) as f32 * 0.047, 0.06 + (i / 20) as f32 * 0.062];
        let id = book.new_id();
        book.maps[0].pieces.push(Piece { id, drawing, pos, size, turn: 0.0, flip: i % 2 == 0 });
    }
    let book = book.clone();
    for draw in [false, true] {
        let ctx = Context::default();
        let mut session = Session::new(book.clone(), None, None);
        session.nav.view = View::Map;
        let mut app = App::new(&ctx, Prefs::default(), Some(session));
        let mut frame = 0.0;
        let mut run = |events: Vec<Event>| {
            frame += 1.0;
            let screen_rect = Some(Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 900.0)));
            let input = RawInput { screen_rect, time: Some(frame / 60.0), events, ..Default::default() };
            let start = Instant::now();
            let mut out = ctx.run_ui(input, |ui| app.ui(ui));
            out.textures_delta.clear();
            let ui_time = start.elapsed().as_secs_f64() * 1000.0;
            let triangles: usize = ctx
                .tessellate(out.shapes, 2.0)
                .iter()
                .map(|c| match &c.primitive {
                    epaint::Primitive::Mesh(mesh) => mesh.indices.len() / 3,
                    _ => 0,
                })
                .sum();
            (ui_time, start.elapsed().as_secs_f64() * 1000.0, triangles)
        };
        if draw {
            let pos = pos2(540.0, 82.0); // the switch
            for pressed in [true, false] {
                let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
                run(vec![Event::PointerMoved(pos), Event::PointerButton { pos, button, pressed, modifiers }]);
            }
        }
        for _ in 0..40 {
            run(vec![Event::PointerMoved(pos2(900.0, 450.0))]);
        }
        for moving in [false, true] {
            let mut times: Vec<_> = (0..200)
                .map(|i| {
                    let delta = vec2(0.0, if i / 10 % 2 == 0 { 3.0 } else { -3.0 });
                    let wheel = Event::MouseWheel {
                        unit: MouseWheelUnit::Point,
                        delta,
                        phase: TouchPhase::Move,
                        source: eframe::egui::MouseWheelSource::Trackpad,
                        modifiers: Modifiers::COMMAND,
                    };
                    run(if moving { vec![wheel] } else { vec![] })
                })
                .collect();
            times.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (median, _, triangles) = times[100];
            times.sort_by(|a, b| a.1.total_cmp(&b.1));
            let with_triangles = times[100].1;
            println!(
                "drawing {draw}, moving {moving}: median {median:.2} ms, {with_triangles:.2} ms with {triangles} triangles"
            );
            assert!(median < 4.0);
        }
    }
}
