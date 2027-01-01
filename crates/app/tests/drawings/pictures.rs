//! Pictures of all drawings and of finished maps, to look at.

use super::*;
use loom_core::{Pin, PinTarget, SheetKind};
use storyloom::{
    fonts,
    theme::Theme,
    views::map::drawings::{self, Spot, ways::laid},
};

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
        let piece = Piece { turn: *turn, ..Piece::new(id, *drawing, [*x, *y], *size) };
        book.maps.last_mut().unwrap().pieces.push(piece);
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
    for (page, kinds) in drawings::ALL.chunks(10).enumerate() {
        let size = vec2(2800.0, 1300.0);
        let mut h = Harness::builder().with_size(size).wgpu().build_ui(move |ui| {
            let paper = Theme::of(ThemeKind::Parchment).page;
            ui.painter().rect_filled(ui.ctx().content_rect(), 0, paper);
            for (y, kind) in kinds.iter().enumerate() {
                for x in 0..kind.count.min(20) {
                    let art = drawings::art(&drawings::name(kind, x)).unwrap();
                    let at = pos2(70.0 + x as f32 * 140.0, 65.0 + y as f32 * 130.0);
                    let width = 124.0_f32.min(118.0 / art.high);
                    drawings::paint(ui.painter(), &art, &Spot { at, width, turn: 0.0, flip: false }, None);
                }
            }
        });
        h.run_steps(2);
        h.render().unwrap().save(shots(&format!("drawings-{page}"))).unwrap();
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

/// Names and ways.
fn tell(book: &mut Book) {
    let ids: [_; 4] = std::array::from_fn(|_| book.new_id());
    let map = book.maps.last_mut().unwrap();
    for (drawing, name) in [
        ("continent-1", "Aşağı Ülke"),
        ("island-3", "Kızılada"),
        ("volcano-4", "The old smith"),
        ("ship-5", "Şahmeran"),
    ] {
        map.pieces.iter_mut().find(|p| p.drawing == drawing).unwrap().name = name.into();
    }
    let ways: [(&str, &str, &[[f32; 2]]); 4] = [
        ("way-1", "King's road", &[[0.33, 0.62], [0.4, 0.6], [0.47, 0.62], [0.52, 0.57], [0.56, 0.55]]),
        ("way-6", "", &[[0.4, 0.2], [0.42, 0.35], [0.47, 0.45], [0.45, 0.6], [0.48, 0.78]]),
        ("way-8", "", &[[0.57, 0.56], [0.68, 0.58], [0.78, 0.53], [0.84, 0.3]]),
        ("way-9", "", &[[0.6, 0.66], [0.64, 0.6], [0.62, 0.52]]),
    ];
    for ((drawing, name, spots), id) in ways.into_iter().zip(ids) {
        let (pos, size, way) = laid(spots, 2.0 / 3.0);
        map.pieces.push(Piece { name: name.into(), way, ..Piece::new(id, drawing, pos, size) });
    }
}

fn picture(name: &str, size: Vec2, theme: ThemeKind, select: bool) {
    fonts::fix(include_bytes!("../../../../assets/test-fonts/cjk.otf"));
    let mut h = open_as(Book::new("Salt", "", Language::EnglishUs), size, theme, true);
    click(&mut h, Role::Button, "Draw a map");
    let sea: &[Place] = if select {
        click(&mut h, Role::Button, "Add a map");
        h.get_by_label("Draw on an open sea").click();
        h.run_steps(20);
        &[]
    } else {
        &[]
    };
    let book = &mut h.state_mut().as_mut().unwrap().session.as_mut().unwrap().book;
    add(book, sea);
    add(book, &KINGDOM);
    pin(book);
    tell(book);
    let book = book.clone();
    let mut h = open_as(book, size, theme, true);
    click(&mut h, Role::Button, "Maps");
    click(&mut h, Role::MenuItem, if select { "My map 2" } else { "My map" });
    click(&mut h, Role::RadioButton, "Draw");
    if select {
        let island = rect(&h, Role::Image, "Islands 3: Kızılada").center();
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

/// The collection at its roads, with a border in the hand, and the sections above it.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_the_collection() {
    for (name, theme) in [
        ("draw-collection", ThemeKind::Light),
        ("draw-collection-dark", ThemeKind::Dark),
        ("draw-collection-parchment", ThemeKind::Parchment),
    ] {
        fonts::fix(include_bytes!("../../../../assets/test-fonts/cjk.otf"));
        let mut h = open_as(Book::new("Salt", "", Language::EnglishUs), vec2(1280.0, 800.0), theme, true);
        click(&mut h, Role::Button, "Draw a map");
        put(&mut h, "Islands 3", pos2(800.0, 300.0));
        search(&mut h, " ");
        click(&mut h, Role::Button, "On the way");
        h.run_steps(60);
        click(&mut h, Role::Button, "Roads and borders 6");
        mouse(&mut h, pos2(500.0, 420.0), true, Modifiers::NONE);
        for i in 1..=30 {
            let x = i as f32 * 20.0;
            h.event(Event::PointerMoved(pos2(500.0 + x, 420.0 + (x * 0.02).sin() * 60.0)));
            h.run_steps(1);
        }
        h.render().unwrap().save(shots(name)).unwrap();
    }
}

/// An army that comes with a scene: its buttons, its menu and the list of scenes.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_the_time() {
    fonts::fix(include_bytes!("../../../../assets/test-fonts/cjk.otf"));
    let mut book = storyloom::sample::book();
    let scenes = book.scenes();
    book.maps[0].pieces.clear();
    for (i, (drawing, name, pos)) in
        [("way-9", "The night march", [0.5, 0.4]), ("town-5", "Kale", [0.75, 0.3])].into_iter().enumerate()
    {
        let id = book.new_id();
        let mut piece = Piece { name: name.into(), ..Piece::new(id, drawing, pos, 0.2) };
        (piece.from, piece.until) = (Some(scenes[2 + i * 3]), Some(scenes[7]));
        book.maps[0].pieces.push(piece);
    }
    let mut h = open_as(book, vec2(1000.0, 700.0), ThemeKind::Light, true);
    h.state_mut().as_mut().unwrap().session.as_mut().unwrap().nav.playhead.at = Some(3);
    click(&mut h, Role::RadioButton, "Draw");
    h.run_steps(60);
    let army = rect(&h, Role::Image, "Roads and borders 9: The night march").center();
    for pressed in [true, false] {
        h.event(Event::PointerMoved(army));
        let (button, modifiers) = (PointerButton::Secondary, Modifiers::NONE);
        h.event(Event::PointerButton { pos: army, button, pressed, modifiers });
        h.run_steps(6);
    }
    h.render().unwrap().save(shots("draw-time-menu")).unwrap();
    click(&mut h, Role::MenuItem, "Appears with a scene…");
    h.run_steps(20);
    h.render().unwrap().save(shots("draw-time-scenes")).unwrap();
}
