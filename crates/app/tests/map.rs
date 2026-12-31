//! The map, used like the author does.

use eframe::egui::{
    DroppedFile, Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, Rect, Role,
    TouchPhase, Vec2, vec2,
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use loom_core::{
    Book, Language, NodeId, NodeKind, Pin, PinTarget, SheetId, SheetKind, StoryMap, moment::Order,
};
use std::{path::Path, sync::Arc};
use storyloom::{
    app::App,
    cx::{Command, Cx, Nav, View},
    playback::PACE,
    prefs::Prefs,
    sample,
    session::Session,
    theme::{Theme, ThemeKind, install_fonts},
    views::map::{MapView, Picked},
};

type Ui = Harness<'static, Option<App>>;

#[derive(Debug)]
struct Dropped(&'static str, Vec<u8>);
impl DroppedFile for Dropped {
    fn path(&self) -> &Path {
        Path::new(self.0)
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        Ok(self.1.clone())
    }
}

/// A plain picture, twice as wide as high.
fn picture(width: u32) -> Vec<u8> {
    let mut out = std::io::Cursor::new(vec![]);
    let img = image::RgbImage::from_pixel(width, width / 2, image::Rgb([222, 206, 170]));
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

fn open_at(book: Book, size: Vec2) -> Ui {
    let mut session = Session::new(book, None, None);
    session.nav.view = View::Map;
    let mut session = Some(session);
    let mut h = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, app: &mut Option<App>| {
            let app = app.get_or_insert_with(|| App::new(ui.ctx(), Prefs::default(), session.take()));
            app.ui(ui);
        },
        None,
    );
    h.run_steps(6);
    h
}
fn open(book: Book) -> Ui {
    open_at(book, vec2(1280.0, 800.0))
}
fn session(h: &Ui) -> &Session {
    h.state().as_ref().unwrap().session.as_ref().unwrap()
}
fn book(h: &Ui) -> &Book {
    &session(h).book
}
fn nav(h: &mut Ui) -> &mut Nav {
    &mut h.state_mut().as_mut().unwrap().session.as_mut().unwrap().nav
}
fn click(h: &mut Ui, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).click();
    h.run_steps(12);
}
fn press(h: &mut Ui, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run_steps(6);
}
fn undo(h: &mut Ui) {
    click(h, Role::Button, "Undo");
}
fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(3);
}
fn mouse(h: &mut Ui, pos: Pos2, button: PointerButton, pressed: bool) {
    h.event(Event::PointerMoved(pos));
    h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
    h.run_steps(2);
}
fn click_at(h: &mut Ui, pos: Pos2) {
    mouse(h, pos, PointerButton::Primary, true);
    mouse(h, pos, PointerButton::Primary, false);
}
fn drag(h: &mut Ui, from: Pos2, to: Pos2) {
    mouse(h, from, PointerButton::Primary, true);
    for i in 1..=4 {
        h.event(Event::PointerMoved(from + (to - from) * (i as f32 / 4.0)));
        h.run_steps(1);
    }
    mouse(h, to, PointerButton::Primary, false);
    h.run_steps(12);
}
fn menu(h: &mut Ui, pin: &str, item: &str) {
    let at = pin_at(h, pin);
    mouse(h, at, PointerButton::Secondary, true);
    mouse(h, at, PointerButton::Secondary, false);
    h.run_steps(12);
    click(h, Role::MenuItem, item);
}
fn canvas(h: &Ui) -> Rect {
    h.get_by_role(Role::Canvas).rect()
}
fn pin_at(h: &Ui, name: &str) -> Pos2 {
    h.get_by_role_and_label(Role::Button, name).rect().center()
}
fn loose(h: &Ui, name: &str) -> Pos2 {
    h.get_by_role_and_label(Role::ListItem, name).rect().center()
}
fn pinned(h: &Ui, target: PinTarget) -> Option<[f32; 2]> {
    book(h).maps[0].pins.iter().find(|p| p.target == target).map(|p| p.pos)
}
fn close(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01
}
fn sheet(b: &Book, name: &str) -> SheetId {
    *b.sheets.iter().find(|(_, s)| s.name == name).unwrap().0
}
fn scene(b: &Book, title: &str) -> NodeId {
    b.scenes().into_iter().find(|id| b.node(*id).title == title).unwrap()
}

fn add_map(b: &mut Book, name: &str, bytes: Vec<u8>, pins: &[(PinTarget, [f32; 2])]) {
    let image = b.add_asset(name, "image/png", bytes.into());
    let pins = pins.iter().map(|(target, pos)| Pin { id: b.new_id(), target: *target, pos: *pos }).collect();
    let id = b.new_id();
    b.maps.push(StoryMap { id, name: name.into(), image, pins });
}
const LIGHT: [f32; 2] = [0.3, 0.3];
const HARBOUR: [f32; 2] = [0.7, 0.4];
const SEA: [f32; 2] = [0.5, 0.75];
/// The sample book with an empty map.
fn with_map() -> Book {
    let mut b = sample::book();
    add_map(&mut b, "Kızılada", picture(400), &[]);
    b
}
/// The sample book with its three places on a map.
fn with_places() -> Book {
    let mut b = sample::book();
    let place = |name, pos| (PinTarget::Place(sheet(&b, name)), pos);
    let pins = [place("The lighthouse", LIGHT), place("Kızılada harbour", HARBOUR), place("Open sea", SEA)];
    add_map(&mut b, "Kızılada", picture(400), &pins);
    b
}

// --- maps ----------------------------------------------------------------------------------

#[test]
fn a_dropped_picture_becomes_a_map() {
    let mut h = open(sample::book());
    assert!(h.query_by_label("No map yet").is_some());
    h.input_mut().dropped_files = vec![Arc::new(Dropped("/tmp/Eski şehir.png", picture(300)))];
    h.run_steps(6);
    let b = book(&h);
    assert_eq!((b.maps.len(), b.maps[0].name.as_str()), (1, "Eski şehir"));
    assert_eq!(b.assets[&b.maps[0].image].mime, "image/png");
    assert_eq!(session(&h).nav.map, Some(b.maps[0].id));

    h.input_mut().dropped_files = vec![Arc::new(Dropped("notes.txt", b"no picture".to_vec()))];
    h.run_steps(6);
    assert_eq!(book(&h).maps.len(), 1);
    assert!(h.query_by_label_contains("Only PNG and JPEG").is_some());
    undo(&mut h);
    assert!(book(&h).maps.is_empty() && book(&h).assets.is_empty());
    assert!(h.query_by_label("No map yet").is_some());
}

#[test]
fn a_blank_parchment_and_more_maps() {
    let mut h = open(sample::book());
    click(&mut h, Role::Button, "Start with a blank parchment");
    assert_eq!(book(&h).maps.len(), 1);
    click(&mut h, Role::Button, "Add a map");
    click(&mut h, Role::MenuItem, "Start with a blank parchment");
    let names: Vec<_> = book(&h).maps.iter().map(|m| m.name.clone()).collect();
    assert_eq!(names, ["My map", "My map 2"]);
    assert_eq!(session(&h).nav.map, Some(book(&h).maps[1].id));
    click(&mut h, Role::Button, "Maps");
    click(&mut h, Role::MenuItem, "My map");
    assert_eq!(session(&h).nav.map, Some(book(&h).maps[0].id));
}

#[test]
fn renaming_and_deleting_a_map() {
    let mut h = open(with_places());
    click(&mut h, Role::Button, "Change this map");
    click(&mut h, Role::MenuItem, "Rename map…");
    write(&mut h, "Güney ışığı");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(book(&h).maps[0].name, "Güney ışığı");
    for (answer, left) in [("Cancel", 1), ("Delete map", 0)] {
        click(&mut h, Role::Button, "Change this map");
        click(&mut h, Role::MenuItem, "Delete map…");
        click(&mut h, Role::Button, answer);
        assert_eq!(book(&h).maps.len(), left);
    }
    assert!(book(&h).assets.is_empty(), "the picture does not stay in the file");
    assert_eq!(book(&h).sheets.len(), 7);
    undo(&mut h);
    assert_eq!((book(&h).maps[0].pins.len(), book(&h).assets.len()), (3, 1));
}

#[test]
fn a_new_picture_keeps_the_pins() {
    fn answer() -> Option<Picked> {
        Some(("Yeni harita".into(), Ok(picture(600))))
    }
    fn broken() -> Option<Picked> {
        Some(("Yeni harita".into(), Err("gone".into())))
    }
    // Without the app around it, to answer the file dialog.
    let mut ready = false;
    let state = (Session::new(with_places(), None, None), MapView::default(), Vec::<Command>::new());
    let mut h = Harness::builder().with_size(vec2(1200.0, 750.0)).build_ui_state(
        move |ui, (session, view, commands): &mut (Session, MapView, Vec<Command>)| {
            let theme = Theme::of(ThemeKind::Light);
            if !std::mem::replace(&mut ready, true) {
                install_fonts(ui.ctx());
                theme.apply(ui.ctx());
                return;
            }
            let mut cx = Cx {
                book: &mut session.book,
                history: &mut session.history,
                revision: &mut session.revision,
                counts: &mut session.counts,
                images: &mut session.images,
                speller: &session.speller,
                prefs: &mut Prefs::default(),
                theme,
                nav: &mut session.nav,
                commands,
            };
            view.ui(ui, &mut cx);
        },
        state,
    );
    h.run_steps(6);
    let before = h.state().0.book.maps[0].clone();
    for (choose, says) in [(broken as fn() -> _, 1), (answer, 1)] {
        h.state_mut().1.choose = choose;
        h.get_by_label("Change this map").click();
        h.run_steps(12);
        h.get_by_label("Replace the picture…").click();
        h.run_steps(12);
        assert_eq!(h.state().2.len(), says);
    }
    let b = &h.state().0.book;
    assert_eq!(b.maps[0].pins, before.pins);
    assert!(b.maps[0].image != before.image && b.assets.len() == 1);
    assert!(h.query_by_role_and_label(Role::Button, "The lighthouse").is_some());
}

// --- pins ----------------------------------------------------------------------------------

#[test]
fn pinning_by_drag() {
    let mut h = open(with_map());
    let light = PinTarget::Place(sheet(book(&h), "The lighthouse"));
    let (from, to) = (loose(&h, "The lighthouse"), canvas(&h).center());
    drag(&mut h, from, to);
    assert!(close(pinned(&h, light).unwrap(), [0.5, 0.5]));
    assert!((pin_at(&h, "The lighthouse") - to).length() < 1.0);
    // Its scenes stand there now and are gone from the list.
    assert!(h.query_by_role_and_label(Role::ListItem, "Suna counts the cost").is_none());
    assert!(h.query_by_role_and_label(Role::Button, "3 Suna counts the cost").is_some());
    assert!(h.query_by_role_and_label(Role::ListItem, "An offer").is_some());

    // Let go beside the map: nothing happens.
    let from = loose(&h, "An offer");
    drag(&mut h, from, from + vec2(0.0, 60.0));
    assert_eq!(book(&h).maps[0].pins.len(), 1);
    undo(&mut h);
    assert_eq!(pinned(&h, light), None);
    assert!(h.query_by_role_and_label(Role::ListItem, "The lighthouse").is_some());
}

#[test]
fn pinning_by_click() {
    let mut h = open(with_map());
    let offer = PinTarget::Scene(scene(book(&h), "An offer"));
    let at = loose(&h, "An offer");
    click_at(&mut h, at);
    press(&mut h, Modifiers::NONE, Key::Escape);
    let to = canvas(&h).center() + vec2(60.0, 40.0);
    click_at(&mut h, to);
    assert_eq!(pinned(&h, offer), None, "Escape cancels");
    h.run_steps(40);
    click_at(&mut h, at);
    click_at(&mut h, to);
    h.run_steps(4);
    assert!((pin_at(&h, "5 An offer") - to).length() < 1.0);
    assert_eq!(session(&h).history.undo_label(), Some("add pin"));
}

#[test]
fn moving_pins() {
    let mut h = open(with_places());
    let light = PinTarget::Place(sheet(book(&h), "The lighthouse"));
    let (from, by) = (pin_at(&h, "The lighthouse"), vec2(90.0, 60.0));
    let scene_before = pin_at(&h, "3 Suna counts the cost");
    drag(&mut h, from, from + by);
    assert!((pin_at(&h, "The lighthouse") - from - by).length() < 1.5);
    assert!(
        (pin_at(&h, "3 Suna counts the cost") - scene_before - by).length() < 1.5,
        "its scenes come along"
    );
    assert_eq!(session(&h).history.undo_label(), Some("move pin"));
    undo(&mut h);
    assert!(close(pinned(&h, light).unwrap(), LIGHT), "one step back");

    menu(&mut h, "The lighthouse", "Move pin");
    let to = canvas(&h).center();
    click_at(&mut h, to);
    assert!(close(pinned(&h, light).unwrap(), [0.5, 0.5]));
}

#[test]
fn a_scene_stands_at_its_place_until_it_gets_its_own_pin() {
    let mut h = open(with_places());
    let offer = PinTarget::Scene(scene(book(&h), "An offer"));
    let at_place = pin_at(&h, "5 An offer");
    assert!((at_place - pin_at(&h, "Kızılada harbour")).length() < 60.0);
    let middle = canvas(&h).center();
    drag(&mut h, at_place, middle);
    assert!(close(pinned(&h, offer).unwrap(), [0.5, 0.5]));
    menu(&mut h, "5 An offer", "Remove pin");
    assert_eq!(pinned(&h, offer), None);
    assert!((pin_at(&h, "5 An offer") - at_place).length() < 1.0, "back at the place");
}

#[test]
fn removing_the_pin_of_a_place() {
    let mut h = open(with_places());
    menu(&mut h, "Open sea", "Remove pin");
    assert_eq!(book(&h).maps[0].pins.len(), 2);
    for name in ["Open sea", "Low tide", "The door"] {
        assert!(h.query_by_role_and_label(Role::ListItem, name).is_some(), "{name} is in the list");
    }
    assert!(book(&h).sheets.values().any(|s| s.name == "Open sea"), "the place itself stays");
    undo(&mut h);
    assert!(h.query_by_role_and_label(Role::Button, "Open sea").is_some());
}

#[test]
fn a_double_click_makes_a_new_place_or_pins_one() {
    let mut h = open(with_map());
    let at = canvas(&h).center() - vec2(150.0, 60.0);
    for _ in 0..2 {
        click_at(&mut h, at);
    }
    h.run_steps(12);
    write(&mut h, "Işık köyü");
    press(&mut h, Modifiers::NONE, Key::Enter);
    let new = sheet(book(&h), "Işık köyü");
    assert_eq!(book(&h).sheets[&new].kind, SheetKind::Place);
    assert!((pin_at(&h, "Işık köyü") - at).length() < 1.0);
    undo(&mut h);
    assert!(book(&h).maps[0].pins.is_empty() && !book(&h).sheets.contains_key(&new), "one step back");

    h.run_steps(40);
    for _ in 0..2 {
        click_at(&mut h, at);
    }
    h.run_steps(12);
    write(&mut h, "lighth");
    click(&mut h, Role::MenuItem, "The lighthouse");
    assert_eq!(book(&h).sheets.len(), 7);
    assert!((pin_at(&h, "The lighthouse") - at).length() < 1.0);
}

#[test]
fn renaming_a_place_and_opening_things() {
    let mut h = open(with_places());
    menu(&mut h, "Open sea", "Rename place…");
    write(&mut h, "Açık deniz");
    press(&mut h, Modifiers::NONE, Key::Enter);
    let sea = sheet(book(&h), "Açık deniz");
    assert!(h.query_by_role_and_label(Role::Button, "Açık deniz").is_some());
    menu(&mut h, "Açık deniz", "Open place page");
    assert_eq!((session(&h).nav.view, session(&h).nav.sheet), (View::World, Some(sea)));
    nav(&mut h).view = View::Map;
    h.run_steps(6);
    menu(&mut h, "5 An offer", "Open scene");
    let offer = scene(book(&h), "An offer");
    assert_eq!((session(&h).nav.view, session(&h).nav.node), (View::Write, Some(offer)));
}

#[test]
fn deleted_scenes_and_places_leave_the_map() {
    let mut b = with_places();
    let (offer, sea) = (scene(&b, "An offer"), sheet(&b, "Open sea"));
    let id = b.new_id();
    b.maps[0].pins.push(Pin { id, target: PinTarget::Scene(offer), pos: [0.1, 0.1] });
    b.trash_node(offer);
    b.remove_sheet(sea);
    let h = open(b);
    assert!(h.query_by_label_contains("An offer").is_none());
    assert!(h.query_by_label("Open sea").is_none());
    assert_eq!(book(&h).maps[0].pins.len(), 3, "the pin waits for the scene to come back");
}

// --- the camera ----------------------------------------------------------------------------

#[test]
fn scrolling_pans_and_pinching_zooms_to_the_mouse() {
    let mut h = open(with_places());
    let (light, harbour) = (pin_at(&h, "The lighthouse"), pin_at(&h, "Kızılada harbour"));
    h.hover_at(light + vec2(0.0, 30.0));
    h.run_steps(2);
    h.event(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, -40.0),
        phase: TouchPhase::Move,
        source: MouseWheelSource::Unknown,
        modifiers: Modifiers::NONE,
    });
    h.run_steps(20);
    assert!((pin_at(&h, "The lighthouse") - light - vec2(0.0, -40.0)).length() < 1.0);
    click(&mut h, Role::Button, "Show the whole map");
    h.run_steps(90);
    assert!((pin_at(&h, "The lighthouse") - light).length() < 1.0);

    h.hover_at(light);
    h.run_steps(2);
    h.event(Event::Zoom(2.0));
    h.run_steps(3);
    assert!((pin_at(&h, "The lighthouse") - light).length() < 1.0, "the spot below the mouse stays");
    let far = (pin_at(&h, "Kızılada harbour") - light) - (harbour - light) * 2.0;
    assert!(far.length() < 2.0);
    let before = pin_at(&h, "The lighthouse");
    let free = canvas(&h).center() + vec2(0.0, 40.0);
    drag(&mut h, free, free + vec2(30.0, 20.0));
    assert!((pin_at(&h, "The lighthouse") - before - vec2(30.0, 20.0)).length() < 2.0);
    assert!(!session(&h).unsaved(), "looking around changes nothing");
}

// --- journeys and playback -----------------------------------------------------------------

#[test]
fn following_a_character() {
    let mut h = open(with_places());
    let ilyas = sheet(book(&h), "İlyas");
    assert!(h.query_by_role_and_label(Role::CheckBox, "Ela Tuna").is_some());
    click(&mut h, Role::CheckBox, "Ela Tuna");
    click(&mut h, Role::CheckBox, "The whole story");
    click(&mut h, Role::Button, "Follow a character");
    click(&mut h, Role::MenuItem, "İlyas");
    assert_eq!(session(&h).nav.playhead.follow, Some(ilyas));
    assert!(h.query_by_role_and_label(Role::CheckBox, "Ela Tuna").is_none(), "only one journey");
    nav(&mut h).playhead.at = Some(1);
    h.run_steps(6);
    assert!(h.query_by_label_contains("İlyas is not in this scene.").is_some());
    click(&mut h, Role::Button, "Show everyone");
    assert_eq!(session(&h).nav.playhead.follow, None);
    assert!(h.query_by_role_and_label(Role::CheckBox, "Ela Tuna").is_some());
}

#[test]
fn playback_in_both_orders() {
    let mut b = with_places();
    b.node_mut(scene(&b, "Eleven waves")).place = None;
    let mut h = open(b);
    let seconds = |h: &mut Ui, s: f64| h.run_steps((s * 60.0) as usize);
    for (order, titles) in [
        (Order::Story, ["What Suna burned", "A key without a door", "Suna counts the cost"]),
        (Order::Reading, ["A key without a door", "Suna counts the cost", "The ferry captain"]),
    ] {
        nav(&mut h).playhead = Default::default();
        nav(&mut h).playhead.order = order;
        h.run_steps(2);
        click(&mut h, Role::Button, "Play");
        for title in titles {
            let card = h.get_by_role(Role::Note);
            let label = card.accesskit_node().label().unwrap();
            assert!(label.starts_with(title), "{order:?}: {label}");
            seconds(&mut h, PACE);
        }
        assert!(session(&h).nav.playhead.playing);
    }
    // A scene without a place is named, and the play goes on.
    seconds(&mut h, PACE);
    assert!(h.query_by_label_contains("Eleven waves\n9 March").is_some());
    assert!(h.query_by_label_contains("This scene has no spot on this map.").is_some());
    seconds(&mut h, PACE * 5.0);
    assert!(!session(&h).nav.playhead.playing);
}

#[test]
fn a_click_on_a_scene_makes_it_the_moment() {
    let mut h = open(with_places());
    let offer = scene(book(&h), "An offer");
    let at = pin_at(&h, "5 An offer");
    click_at(&mut h, at);
    assert_eq!((session(&h).nav.playhead.at, session(&h).nav.node), (Some(4), Some(offer)));
    assert!(h.query_by_label_contains("far too much money").is_some());
}

#[test]
fn the_view_follows_to_a_stop_off_screen() {
    let mut h = open(with_places());
    let light = pin_at(&h, "The lighthouse");
    h.hover_at(light);
    h.run_steps(2);
    h.event(Event::Zoom(8.0));
    h.run_steps(3);
    assert!(h.query_by_role_and_label(Role::Button, "Kızılada harbour").is_none(), "off screen");
    nav(&mut h).playhead.at = Some(3);
    h.run_steps(120);
    let harbour = pin_at(&h, "Kızılada harbour");
    assert!((harbour - canvas(&h).center()).length() < 5.0, "{harbour:?}");
}

// --- big and small books -------------------------------------------------------------------

#[test]
fn many_scenes_at_one_place_can_all_be_reached() {
    let mut b = Book::new("Uzun", "", Language::Turkish);
    let name = "Çok uzun adlı bir köy, dağların arkasında ve denizden uzak";
    let village = b.add_sheet(SheetKind::Place, name);
    let chapter = b.children(b.first())[0];
    for i in 0..600 {
        let id = b.add_node(chapter, usize::MAX, NodeKind::Scene, &format!("Sahne {i}")).unwrap();
        b.node_mut(id).place = Some(village);
    }
    add_map(&mut b, "", picture(400), &[(PinTarget::Place(village), [0.5, 0.5])]);
    let mut h = open(b);
    assert!(h.get_all_by_role(Role::Button).count() < 60);
    click(&mut h, Role::Button, "588 more scenes here");
    click(&mut h, Role::MenuItem, "3  Sahne 1");
    assert_eq!(session(&h).nav.playhead.at, Some(2));
}

#[test]
fn an_empty_book_and_a_broken_picture() {
    let mut b = Book::default();
    add_map(&mut b, "", b"broken".to_vec(), &[(PinTarget::Scene(NodeId(77)), [0.5, 0.5])]);
    let mut h = open_at(b, vec2(820.0, 560.0));
    assert!(h.query_by_role(Role::ListItem).is_none(), "the list starts closed in a small window");
    click(&mut h, Role::Button, "Pins and journeys");
    h.run_steps(20);
    assert!(h.query_by_label_contains("Everything has its spot.").is_some());
    assert!(h.query_by_role(Role::CheckBox).is_none(), "nobody travels");
}

// --- pictures ------------------------------------------------------------------------------

/// A blank parchment as the app makes it, or with an island drawn on it.
fn parchment(island: bool) -> Vec<u8> {
    let mut h = open(sample::book());
    click(&mut h, Role::Button, "Start with a blank parchment");
    let b = book(&h);
    let bytes = b.assets[&b.maps[0].image].bytes.to_vec();
    if !island {
        return bytes;
    }
    let mut img = image::load_from_memory(&bytes).unwrap().into_rgb8();
    let coast = |x: f32, y: f32| {
        let (dx, dy) = ((x - 850.0) / 640.0, (y - 590.0) / 400.0);
        let a = dy.atan2(dx);
        let shore = 0.8 + 0.12 * (a * 3.0 + 0.6).sin() + 0.07 * (a * 7.0).cos() + 0.03 * (a * 17.0).sin();
        (dx * dx + dy * dy).sqrt() - shore - 0.012 * (x / 21.0).sin() * (y / 17.0).cos()
    };
    for (x, y, p) in img.enumerate_pixels_mut() {
        if !(60..1740).contains(&x) || !(60..1140).contains(&y) {
            continue;
        }
        let (east, south) = (x as f32 - 1565.0, y as f32 - 965.0);
        let clear = (((east * east + south * south).sqrt() - 120.0) / 60.0).clamp(0.0, 1.0);
        let d = coast(x as f32, y as f32);
        let mut tone = |c: [f32; 3], t: f32| {
            for (v, c) in p.0.iter_mut().zip(c) {
                *v = (*v as f32 + (c - *v as f32) * t * clear) as u8;
            }
        };
        if d > 0.0 {
            tone([120.0, 158.0, 160.0], 0.34);
        } else {
            tone([170.0, 178.0, 120.0], 0.22);
        }
        let line = [(0.0, 0.006, 0.85), (0.035, 0.003, 0.4), (0.075, 0.0025, 0.26), (0.125, 0.002, 0.16)];
        for (at, width, ink) in line {
            if (d - at).abs() < width {
                tone([80.0, 56.0, 34.0], ink);
            }
        }
    }
    let mut out = std::io::Cursor::new(vec![]);
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

/// Nine places, eighteen scenes and five people.
fn rich(bytes: Vec<u8>) -> Book {
    let mut b = Book::new("The Salt Road", "Defne Aydın", Language::EnglishUk);
    let first = b.children(b.first())[0];
    b.trash_node(first);
    b.empty_trash();
    let people = ["Ela Tuna", "Suna Tuna", "İlyas", "Dr Holt", "Meryem Aksoy"];
    let people = people.map(|n| b.add_sheet(SheetKind::Character, n));
    let [ela, suna, ilyas, holt, meryem] = people;
    let places = [
        ("The lighthouse", [0.17, 0.36]),
        ("Kızılada harbour", [0.33, 0.68]),
        ("Salt pans", [0.45, 0.43]),
        ("Old customs house", [0.36, 0.2]),
        ("The archive", [0.62, 0.24]),
        ("St Nicholas chapel", [0.66, 0.6]),
        ("Pine ridge", [0.53, 0.77]),
        ("The missing island", [0.86, 0.3]),
        ("Holt's villa", [0.78, 0.47]),
    ];
    let places = places.map(|(n, at)| (b.add_sheet(SheetKind::Place, n), at));
    let scenes: [(&str, &str, Option<usize>, &[SheetId]); 18] = [
        ("A key without a door", "Ela inherits the lighthouse and a map.", Some(0), &[ela, suna]),
        ("Suna counts the cost", "Eleven rooms, and nine of them leak.", Some(0), &[suna, ela]),
        ("The ferry captain", "İlyas knows the current on the map.", Some(1), &[ela, ilyas]),
        ("An offer", "Dr Holt offers far too much money.", Some(1), &[suna, holt]),
        ("White fields", "Meryem shows Ela the old salt road.", Some(2), &[ela, meryem]),
        ("The clerk's drawer", "A receipt with her father's name on it.", Some(3), &[ela]),
        ("Paper dust", "Someone has cut a page from the atlas.", Some(4), &[ela, meryem]),
        ("Tea with Dr Holt", "Suna signs something she has not read.", Some(8), &[suna, holt]),
        ("Eleven waves", "Ela goes on board although she cannot look at the water.", None, &[ela, ilyas]),
        (
            "Bells",
            "The chapel bell rings, and nobody pulls the rope.",
            Some(5),
            &[ela, ilyas, meryem, suna, holt],
        ),
        (
            "The ridge at night",
            "From up here the current is a line of light. Ela draws it again, and this time she sees \
             what her father had been listening to for thirty years.",
            Some(6),
            &[ela, ilyas],
        ),
        ("What Suna burned", "Suna confesses to the letter.", Some(0), &[suna, ela]),
        ("The boat is gone", "Holt has left before them.", Some(1), &[ilyas, holt]),
        ("Two maps", "The cut page and the drawing fit together.", Some(4), &[ela, suna]),
        ("A debt is paid", "İlyas gives back the money.", Some(8), &[ilyas, holt]),
        ("Low tide", "The island exists for one hour a day.", Some(7), &[ela, ilyas, holt]),
        ("The door", "The key fits.", Some(7), &[ela, suna]),
        ("The lamp", "The lighthouse is lit again.", Some(0), &[ela, suna, ilyas]),
    ];
    let mut chapter = b.first();
    let mut pins: Vec<_> = places.iter().map(|(id, at)| (PinTarget::Place(*id), *at)).collect();
    for (i, (title, synopsis, place, who)) in scenes.into_iter().enumerate() {
        if i % 5 == 0 {
            chapter = b.add_node(b.first(), usize::MAX, NodeKind::Chapter, "").unwrap();
        }
        let id = b.add_node(chapter, usize::MAX, NodeKind::Scene, title).unwrap();
        let n = b.node_mut(id);
        (n.synopsis, n.when) = (synopsis.into(), format!("{} March", 3 + i));
        n.place = place.map(|p| places[p].0);
        n.pov = who.first().copied();
        n.characters = who.iter().copied().collect();
        if title == "The door" {
            pins.push((PinTarget::Scene(id), [0.9, 0.2]));
        }
    }
    b.add_sheet(SheetKind::Place, "The mainland");
    add_map(&mut b, "The island", bytes, &pins);
    b
}

// --- a series ------------------------------------------------------------------------------

/// Three books with the places of the series spread over a map.
fn series(bytes: Vec<u8>) -> Book {
    let mut b = sample::series();
    b.uid = "series with a map".into();
    let spots = [[0.28, 0.24], [0.7, 0.36], [0.5, 0.72], [0.25, 0.6], [0.8, 0.7], [0.55, 0.45]];
    let places = b.sheets.iter().filter(|(_, s)| s.kind == SheetKind::Place).map(|(id, _)| *id);
    let pins: Vec<_> = places.zip(spots).map(|(id, pos)| (PinTarget::Place(id), pos)).collect();
    add_map(&mut b, "The islands", bytes, &pins);
    b
}
fn choose_book(h: &mut Ui, now: &str, new: &str) {
    click(h, Role::ComboBox, &format!("Books shown: {now}"));
    click(h, Role::MenuItem, new);
}

#[test]
fn one_book_of_a_series_on_the_map() {
    let mut h = open(series(picture(400)));
    let (one, two) = (book(&h).scenes_in(book(&h).volumes()[0]), book(&h).scenes_in(book(&h).volumes()[1]));
    nav(&mut h).playhead.order = Order::Reading;
    nav(&mut h).playhead.at = Some(one.len());
    h.run_steps(10);
    let card = |h: &Ui, words: &str| {
        let notes = h.get_all_by_role(Role::Note);
        notes.filter_map(|n| n.accesskit_node().label()).any(|l| l.contains(words))
    };
    assert!(card(&h, &book(&h).node(two[0]).title));
    assert!(h.query_by_label("Now in The Drowned Map").is_some());
    choose_book(&mut h, "All books", "The Salt Road");
    let shown = |h: &Ui, id: NodeId| {
        let title = &book(h).node(id).title;
        h.query_by_label_contains(title).is_some()
    };
    assert!(!card(&h, &book(&h).node(two[0]).title));
    assert_eq!(session(&h).nav.playhead.at, Some(one.len()), "other screens stay where they are");
    assert!(!shown(&h, two[0]), "no pin and no card of the second book");
    choose_book(&mut h, "The Salt Road", "All books");
    assert!(card(&h, &book(&h).node(two[0]).title));
}

#[test]
fn what_is_not_on_the_map_is_listed_by_book() {
    let mut b = series(picture(400));
    b.maps[0].pins.clear();
    let mut h = open_at(b, vec2(1280.0, 2400.0));
    let y = |h: &Ui, id: NodeId| loose(h, &book(h).node(id).title.clone()).y;
    let first = book(&h).scenes_in(book(&h).volumes()[0])[0];
    let second = book(&h).scenes_in(book(&h).volumes()[1])[0];
    nav(&mut h).playhead.order = Order::Reading;
    h.run_steps(6);
    assert!(h.query_by_role_and_label(Role::Heading, "The Salt Road").is_some());
    assert!(h.get_by_role_and_label(Role::Heading, "The Salt Road").rect().bottom() < y(&h, first));
    nav(&mut h).playhead.order = Order::Story;
    h.run_steps(6);
    let named = h.query_all_by_role(Role::Heading).filter_map(|n| n.accesskit_node().label());
    let named = named.filter(|l| l == "The Drowned Map").count();
    assert_eq!(named, 1, "once, although the story starts there and comes back");
    choose_book(&mut h, "All books", "The Drowned Map");
    assert!(h.query_by_role_and_label(Role::Heading, "The Salt Road").is_none(), "one book needs no heading");
    assert!(y(&h, second) > 0.0);
}

#[test]
fn every_map_keeps_its_zoom() {
    let mut b = series(picture(400));
    add_map(&mut b, "The harbour", picture(400), &[]);
    let mut h = open(b);
    let place = book(&h).maps[0].pins[0].target;
    let PinTarget::Place(place) = place else { panic!("a place") };
    let name = book(&h).sheets[&place].name.clone();
    click(&mut h, Role::Button, "Zoom in");
    h.run_steps(60);
    let near = pin_at(&h, &name);
    let maps: Vec<_> = book(&h).maps.iter().map(|m| m.id).collect();
    nav(&mut h).map = Some(maps[1]);
    h.run_steps(10);
    nav(&mut h).map = Some(maps[0]);
    h.run_steps(10);
    assert!(pin_at(&h, &name).distance(near) < 1.0);
    // Another project in between.
    let app = h.state_mut().as_mut().unwrap();
    let mut other = Session::new(with_places(), None, None);
    other.nav.view = View::Map;
    let old = app.session.replace(other);
    h.run_steps(10);
    h.state_mut().as_mut().unwrap().session = old;
    h.run_steps(10);
    assert!(pin_at(&h, &name).distance(near) < 1.0);
}

/// Frames while the story plays through the largest series; none may take longer than 4 ms
/// in the middle.
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_a_long_series() {
    let b = {
        let mut b = sample::huge(5);
        let places: Vec<_> =
            b.sheets.iter().filter(|(_, s)| s.kind == SheetKind::Place).map(|(id, _)| *id).collect();
        let spot = |i: usize| [0.1 + (i % 8) as f32 * 0.11, 0.1 + (i / 8) as f32 * 0.17];
        let pins: Vec<_> =
            places.iter().enumerate().map(|(i, id)| (PinTarget::Place(*id), spot(i))).collect();
        add_map(&mut b, "Büyük", picture(400), &pins);
        b
    };
    let mut h = open_at(b, vec2(1440.0, 900.0));
    nav(&mut h).playhead.at = Some(700);
    h.run_steps(40);
    let mut run = |name: &str, playing: bool| {
        nav(&mut h).playhead.playing = playing;
        let mut times: Vec<f64> = (0..150)
            .map(|_| {
                let start = std::time::Instant::now();
                h.step();
                start.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        times.sort_by(f64::total_cmp);
        println!("{name}: median {:.2} ms, slowest of 150 {:.2} ms", times[75], times[149]);
        assert!(times[75] < 4.0, "{:.2} ms", times[75]);
    };
    run("map at rest", false);
    run("map playing", true);
}

fn shoot(theme: ThemeKind, blank: &Book, island: &Book, series: &Book) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let ela = Some(sheet(island, "Ela Tuna"));
    let big = vec2(1280.0, 800.0);
    for (name, book, size, at, follow, played) in [
        ("all", island, big, None, None, 0.0),
        ("follow", island, big, None, ela, 0.0),
        ("moment", island, big, Some(10), ela, 0.7),
        ("everyone", blank, big, Some(9), None, 0.0),
        ("small", island, vec2(820.0, 560.0), Some(10), None, 0.0),
        ("series", series, big, None, None, 0.0),
        ("series-moment", series, big, Some(24), None, 0.7),
        ("series-small", series, vec2(820.0, 560.0), Some(24), None, 0.0),
    ] {
        let mut session = Session::new(book.clone(), None, None);
        session.nav.view = View::Map;
        let playhead = &mut session.nav.playhead;
        (playhead.at, playhead.follow, playhead.playing) = (at, follow, played > 0.0);
        let (prefs, mut session) = (Prefs { theme, ..Prefs::default() }, Some(session));
        let mut app = None;
        let h = Harness::builder().with_size(size).with_pixels_per_point(1.5).with_step_dt(1.0 / 60.0);
        let mut h = h.wgpu().build_ui(move |ui| {
            app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), session.take())).ui(ui);
        });
        h.run_steps(20 + (played * 60.0) as usize);
        let theme = format!("{theme:?}").to_lowercase();
        h.render().unwrap().save(dir.join(format!("map-{name}-{theme}.png"))).unwrap();
    }
}

/// `cargo test -p storyloom --test map -- --ignored` writes target/shots/map-*.png.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let (blank, island) = (rich(parchment(false)), rich(parchment(true)));
    let series = series(parchment(true));
    std::thread::scope(|s| {
        for theme in [ThemeKind::Light, ThemeKind::Dark, ThemeKind::Parchment] {
            let (blank, island, series) = (&blank, &island, &series);
            s.spawn(move || shoot(theme, blank, island, series));
        }
    });
}
