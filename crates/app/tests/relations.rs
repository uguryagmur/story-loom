//! The chart of relations, used like the author does.

use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Role, Vec2, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{
    Book, ChartNode, Language, NodeId, NodeKind, Relation, RelationKind, SheetId, SheetKind, Span, moment,
};
use std::sync::Arc;
use storyloom::{app::App, cx::View, prefs::Prefs, sample, session::Session, theme::ThemeKind};

type Ui = Harness<'static, Option<App>>;

fn harness(book: Book, size: Vec2, theme: ThemeKind, picture: bool, at: Option<usize>) -> Ui {
    let mut session = Session::new(book, None, None);
    session.nav.view = View::Relations;
    session.nav.playhead.at = at;
    let mut session = Some(session);
    let builder = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0);
    let builder = if picture { builder.with_pixels_per_point(1.5).wgpu() } else { builder };
    let mut h = builder.build_ui_state(
        move |ui, app: &mut Option<App>| {
            let prefs = Prefs { theme, ..Prefs::default() };
            app.get_or_insert_with(|| App::new(ui.ctx(), prefs, session.take())).ui(ui);
        },
        None,
    );
    h.run_steps(6);
    h
}
fn open(book: Book) -> Ui {
    harness(book, vec2(1280.0, 800.0), ThemeKind::Light, false, None)
}
fn session(h: &Ui) -> &Session {
    h.state().as_ref().unwrap().session.as_ref().unwrap()
}
fn session_mut(h: &mut Ui) -> &mut Session {
    h.state_mut().as_mut().unwrap().session.as_mut().unwrap()
}
/// The book without the record of writing time, which an undo leaves alone.
fn plan(h: &Ui) -> Book {
    without_days(book(h))
}

fn without_days(b: &Book) -> Book {
    let mut b = b.clone();
    b.days.clear();
    b
}
fn book(h: &Ui) -> &Book {
    &session(h).book
}
fn who(b: &Book, name: &str) -> SheetId {
    *b.sheets.iter().find(|(_, s)| s.name == name).unwrap().0
}
fn place(h: &Ui, name: &str) -> Option<[f32; 2]> {
    let id = who(book(h), name);
    book(h).chart.nodes.iter().find(|n| n.sheet == id).map(|n| n.pos)
}
fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(20);
}
/// Opens the list of scenes.
fn pick(h: &mut Ui, name: &str) {
    h.get_by_role_and_label(Role::Button, name).click();
    h.run_steps(12);
}
fn press(h: &mut Ui, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run_steps(20);
}
fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(3);
}
fn mouse(h: &mut Ui, pos: Pos2, pressed: bool) {
    h.event(Event::PointerMoved(pos));
    let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
    h.event(Event::PointerButton { pos, button, pressed, modifiers });
    h.run_steps(2);
}
fn drag(h: &mut Ui, from: Pos2, to: Pos2) {
    h.event(Event::PointerMoved(from));
    h.run_steps(2);
    mouse(h, from, true);
    for i in 1..=5 {
        h.event(Event::PointerMoved(from + (to - from) * (i as f32 / 5.0)));
        h.run_steps(1);
    }
    mouse(h, to, false);
    h.run_steps(30);
}
fn portrait(h: &Ui, name: &str) -> Pos2 {
    h.get_by_role_and_label(Role::Figure, name).rect().center()
}
/// Where new relations are drawn from; it shows when the pointer is near.
fn handle(h: &mut Ui, name: &str) -> Pos2 {
    let at = portrait(h, name);
    h.hover_at(at);
    h.run_steps(3);
    h.get_by_label(&format!("New relation from {name}")).rect().center()
}
fn here(h: &Ui, name: &str) -> bool {
    h.query_by_role_and_label(Role::Figure, name).is_some()
}
fn tie(h: &Ui, name: &str) -> bool {
    h.query_by_role_and_label(Role::Button, name).is_some()
}
#[test]
fn a_quick_hand_draws_a_relation_too() {
    let mut h = open(sample::book());
    let (from, to) = (handle(&mut h, "Suna Tuna"), portrait(&h, "İlyas"));
    h.hover_at(from);
    h.run_steps(2);
    // The pointer is far away from the portrait before anybody notices a drag.
    mouse(&mut h, from, true);
    h.event(Event::PointerMoved(from + (to - from) * 0.7));
    h.run_steps(1);
    h.event(Event::PointerMoved(to));
    h.run_steps(1);
    mouse(&mut h, to, false);
    h.run_steps(30);
    assert!(h.query_by_role_and_label(Role::RadioButton, "Love").is_some(), "the question for its kind");
}

/// Puts the playhead on a scene and waits until everything has faded.
fn go_to(h: &mut Ui, order: moment::Order, at: Option<usize>) {
    let playhead = &mut session_mut(h).nav.playhead;
    (playhead.order, playhead.at) = (order, at);
    h.run_steps(40);
}
fn undo(h: &mut Ui) {
    click(h, "Undo");
    h.run_steps(20);
}

const ELA_SUNA: &str = "Ela Tuna and Suna Tuna: sisters";
const HOLT_ELA: &str = "Dr Holt and Ela Tuna: wants the map";

/// A house at war: 14 people, 21 relations of all kinds, 12 scenes.
fn house_of_salt() -> Book {
    let mut b = Book::new("House of Salt", "Defne Aydın", Language::EnglishUk);
    b.uid = "salt".into();
    let first = b.children(b.first())[0];
    b.trash_node(first);
    b.empty_trash();
    let mut scenes: Vec<NodeId> = vec![];
    for (chapter, titles) in [
        ("The Old Queen", ["The feast of nets", "An heir is named", "What Kerem saw"]),
        ("The Oath", ["Salt and iron", "Işıl refuses", "The night ferry"]),
        ("The Breach", ["Bread for the south gate", "Yusuf opens the door", "The queen's last letter"]),
        ("The Tide", ["Two crowns", "Mercy", "The empty chair"]),
    ] {
        let c = b.add_node(b.first(), usize::MAX, NodeKind::Chapter, chapter).unwrap();
        for t in titles {
            scenes.push(b.add_node(c, usize::MAX, NodeKind::Scene, t).unwrap());
        }
    }
    let people = [
        ("Queen Maren", "Rules the salt islands"),
        ("Tarık", "Her brother, commander of the fleet"),
        ("Işıl", "First daughter, heir"),
        ("Deniz", "Second daughter"),
        ("Emre", "Youngest son"),
        ("Kerem Aslan", "Captain of the guard"),
        ("Yusuf", "Gatekeeper"),
        ("Lady Corvina", "Envoy of the mainland"),
        ("Prince Aldous", "Suitor"),
        ("Brother Anselm", "Keeper of letters"),
        ("Nil", "Healer"),
        ("Old Hasan", "Boatman"),
        ("Rana", "Smuggler"),
        ("The Archivist", "Nobody knows her name"),
    ]
    .map(|(name, tagline)| {
        let id = b.add_sheet(SheetKind::Character, name);
        b.sheet_mut(id).unwrap().tagline = tagline.into();
        id
    });
    use RelationKind::*;
    type Row<'a> = (usize, usize, RelationKind, &'a str, Option<usize>, Option<usize>);
    let ties: [Row; 21] = [
        (0, 1, Family, "brother", None, None),
        (0, 2, Family, "mother", None, None),
        (0, 3, Family, "mother", None, None),
        (0, 4, Family, "mother", None, None),
        (2, 5, Love, "in secret", Some(2), None),
        (2, 8, Love, "betrothed", Some(1), Some(4)),
        (0, 5, Command, "sworn to her", None, Some(8)),
        (5, 6, Command, "", None, Some(7)),
        (1, 11, Command, "ferries", None, None),
        (7, 8, Command, "", None, None),
        (7, 0, Rival, "wants the harbour", None, None),
        (3, 2, Rival, "for the crown", Some(5), None),
        (3, 12, Friend, "childhood friends", None, None),
        (12, 11, Friend, "", Some(3), None),
        (4, 10, Friend, "", None, None),
        (10, 0, Other, "knows she is ill", Some(2), None),
        (9, 0, Other, "writes her letters", None, Some(8)),
        (9, 13, Rival, "", None, None),
        (6, 7, Other, "bribed", Some(5), None),
        (2, 5, Command, "her guard", Some(5), None),
        (13, 10, Friend, "old debts", None, None),
    ];
    for (from, to, kind, label, since, until) in ties {
        let span = Span { from: since.map(|s| scenes[s]), until: until.map(|s| scenes[s]) };
        let id = b.new_id();
        let r = Relation { id, from: people[from], to: people[to], kind, label: label.into(), span };
        Arc::make_mut(&mut b.chart).relations.push(r);
    }
    let casts: [&[usize]; 12] = [
        &[0, 1, 2, 3, 4, 7],
        &[0, 2, 8, 7],
        &[5, 2],
        &[0, 1, 5],
        &[2, 8, 7],
        &[3, 2, 5, 12, 11],
        &[4, 10, 6],
        &[6, 7, 5],
        &[0, 9],
        &[2, 3],
        &[2, 5, 10],
        &[2, 13],
    ];
    for (scene, cast) in scenes.iter().zip(casts) {
        b.node_mut(*scene).characters = cast.iter().map(|i| people[*i]).collect();
    }
    for (i, id) in people.into_iter().enumerate() {
        let span = Span { until: (i == 8).then_some(scenes[4]), ..Span::default() };
        let pos = [(i % 5) as f32 * 160.0, (i / 5) as f32 * 160.0];
        Arc::make_mut(&mut b.chart).nodes.push(ChartNode { sheet: id, pos, span });
    }
    for (i, color) in [(0, [0x7A, 0x8F, 0xA8]), (5, [0xA8, 0x7A, 0x5C])] {
        let picture = image::RgbImage::from_fn(240, 320, |x, y| {
            let (dx, dy) = (x as f32 - 120.0, y as f32 - 120.0);
            let face = dx * dx / 1.0 + dy * dy / 1.6 < 3000.0;
            let coat = y > 190 && dx.abs() < 40.0 + (y as f32 - 190.0);
            let shade = if face {
                [0xE6, 0xC9, 0xAE]
            } else if coat {
                [0x30, 0x35, 0x44]
            } else {
                color
            };
            image::Rgb(shade.map(|c: u8| c.saturating_sub((y / 10) as u8)))
        });
        let mut bytes = std::io::Cursor::new(vec![]);
        picture.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        let asset = b.add_asset("face.png", "image/png", bytes.into_inner().into());
        b.sheet_mut(people[i]).unwrap().image = Some(asset);
    }
    b.check();
    b
}

/// Sixty people in families and gangs.
fn crowd() -> Book {
    let mut b = Book::new("Kalabalık", "", Language::Turkish);
    b.uid = "crowd".into();
    let people: Vec<_> =
        (0..60).map(|i| b.add_sheet(SheetKind::Character, &format!("Kişi {}", i + 1))).collect();
    let kinds = [RelationKind::Friend, RelationKind::Rival, RelationKind::Love, RelationKind::Other];
    let ties = (1..60).filter(|i| i % 5 != 0).map(|i| match i % 5 {
        4 => (i, (i * 7 + if i % 4 == 0 { 0 } else { 8 }) % 60, kinds[i % 4]),
        1 => (i / 5 * 5, i, RelationKind::Command),
        _ => (i / 5 * 5, i, RelationKind::Family),
    });
    for (from, to, kind) in ties.collect::<Vec<_>>() {
        let id = b.new_id();
        let (from, to, label, span) = (people[from], people[to], "bağ".into(), Span::default());
        let chart = Arc::make_mut(&mut b.chart);
        chart.relations.push(Relation { id, from, to, kind, label, span });
    }
    for (i, sheet) in people.into_iter().enumerate() {
        let pos = [i as f32 * 3.0, 0.0];
        Arc::make_mut(&mut b.chart).nodes.push(ChartNode { sheet, pos, span: Span::default() });
    }
    b
}

#[test]
fn a_new_relation_is_drawn_from_one_portrait_to_another() {
    let mut h = open(sample::book());
    let (from, to) = (handle(&mut h, "Suna Tuna"), portrait(&h, "İlyas"));
    drag(&mut h, from, to);
    assert_eq!(book(&h).chart.relations.len(), 5, "nothing changes before the question is answered");
    h.get_by_role_and_label(Role::RadioButton, "Love").click();
    h.run_steps(5);
    h.get_by_role_and_label(Role::TextInput, "Label").click();
    h.run_steps(3);
    write(&mut h, "gizli aşk");
    press(&mut h, Modifiers::NONE, Key::Enter);
    let r = book(&h).chart.relations[5].clone();
    let (suna, ilyas) = (who(book(&h), "Suna Tuna"), who(book(&h), "İlyas"));
    assert_eq!((r.from, r.to, r.kind, r.label.as_str()), (suna, ilyas, RelationKind::Love, "gizli aşk"));
    assert!(tie(&h, "Suna Tuna and İlyas: gizli aşk"));
    undo(&mut h);
    assert_eq!(plan(&h), sample::book(), "one step");

    // Escape forgets a new tie, a click beside the question keeps it.
    drag(&mut h, from, to);
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_label("Add relation").is_none());
    assert_eq!(book(&h).chart.relations.len(), 5);
    drag(&mut h, from, to);
    let beside = portrait(&h, "Ela Tuna") - vec2(150.0, 0.0);
    mouse(&mut h, beside, true);
    mouse(&mut h, beside, false);
    h.run_steps(10);
    assert_eq!(book(&h).chart.relations.len(), 6);

    // Dropped on nobody: nothing happens.
    drag(&mut h, from, beside);
    assert!(h.query_by_label("Add relation").is_none());
}

#[test]
fn a_new_relation_from_the_menu_needs_only_clicks() {
    let mut h = open(sample::book());
    h.get_by_role_and_label(Role::Figure, "Dr Holt").click_secondary();
    h.run_steps(12);
    click(&mut h, "New relation…");
    h.get_by_role_and_label(Role::Figure, "İlyas").click();
    h.run_steps(12);
    h.get_by_role_and_label(Role::RadioButton, "Command").click();
    h.run_steps(5);
    click(&mut h, "Swap direction");
    click(&mut h, "Add relation");
    assert!(tie(&h, "İlyas leads Dr Holt: Command"));
}

#[test]
fn moving_people_is_one_step_and_lines_them_up() {
    let mut h = open(sample::book());
    let (ela, holt) = (portrait(&h, "Ela Tuna"), portrait(&h, "Dr Holt"));
    let old = place(&h, "Dr Holt").unwrap();
    drag(&mut h, holt, holt + vec2(100.0, 60.0));
    let new = place(&h, "Dr Holt").unwrap();
    assert!((new[0] - old[0] - 80.0).abs() < 2.0 && (new[1] - old[1] - 48.0).abs() < 2.0, "{new:?}");
    undo(&mut h);
    assert_eq!(plan(&h), sample::book());
    assert!(portrait(&h, "Dr Holt").distance(holt) < 1.0, "glides back");

    // Nearly below Ela is exactly below her.
    let ilyas = portrait(&h, "İlyas");
    drag(&mut h, ilyas, pos2(ela.x + 4.0, ilyas.y + 40.0));
    assert_eq!(place(&h, "İlyas").unwrap()[0], place(&h, "Ela Tuna").unwrap()[0]);
}

#[test]
fn several_people_are_framed_and_moved_together() {
    let mut h = open(sample::book());
    let (ela, ilyas) = (portrait(&h, "Ela Tuna"), portrait(&h, "İlyas"));
    drag(&mut h, ela - vec2(90.0, 80.0), ilyas + vec2(80.0, 40.0));
    assert!(h.query_by_label("2 characters").is_some());
    let suna = place(&h, "Suna Tuna");
    let ela = portrait(&h, "Ela Tuna");
    drag(&mut h, ela, ela - vec2(100.0, 0.0));
    assert_eq!(place(&h, "Ela Tuna").unwrap()[0], place(&h, "İlyas").unwrap()[0]);
    assert!(place(&h, "İlyas").unwrap()[0] < -70.0);
    assert_eq!(place(&h, "Suna Tuna"), suna);
    press(&mut h, Modifiers::NONE, Key::Delete);
    assert!(h.query_by_label_contains("2 characters are off the chart, but stay in the book").is_some());
    assert_eq!((book(&h).chart.nodes.len(), book(&h).sheets.len()), (2, sample::book().sheets.len()));
    undo(&mut h);
    undo(&mut h);
    assert_eq!(plan(&h), sample::book());
}

#[test]
fn what_is_new_and_what_is_over_is_said() {
    let mut h = open(sample::book());
    let news = |h: &Ui, what: &str| h.query_by_role_and_label(Role::Button, what).is_some();
    let (offer, quarrel) =
        ("New: Suna Tuna and Dr Holt: owes money", "New: Suna Tuna and Ela Tuna: not speaking");
    go_to(&mut h, moment::Order::Story, Some(4));
    assert!(news(&h, offer) && news(&h, quarrel));
    go_to(&mut h, moment::Order::Story, Some(5));
    assert!(!news(&h, offer), "only in the scene in which it starts");
    go_to(&mut h, moment::Order::Story, Some(7));
    click(&mut h, "Over: Suna Tuna and Ela Tuna: not speaking");
    h.run_steps(20);
    assert!(h.query_by_role_and_label(Role::TextInput, "Label").is_some(), "its details are open");
    go_to(&mut h, moment::Order::Story, None);
    assert!(h.query_by_label_contains("Over: ").is_none() && h.query_by_label_contains("New: ").is_none());
}

#[test]
fn one_person_is_followed_from_her_menu() {
    let mut h = open(sample::book());
    for (item, who_is_followed) in [("Follow through the story", true), ("Stop following", false)] {
        h.get_by_role_and_label(Role::Figure, "İlyas").click_secondary();
        h.run_steps(8);
        click(&mut h, item);
        let ilyas = who(book(&h), "İlyas");
        assert_eq!(session_mut(&mut h).nav.playhead.follow, who_is_followed.then_some(ilyas));
    }
    assert_eq!(plan(&h), sample::book(), "looking changes nothing");
}

#[test]
fn removing_somebody_keeps_the_character_and_the_ties() {
    let mut h = open(sample::book());
    h.get_by_role_and_label(Role::Figure, "Ela Tuna").click();
    h.run_steps(20);
    press(&mut h, Modifiers::NONE, Key::Delete);
    assert!(!here(&h, "Ela Tuna") && !tie(&h, ELA_SUNA));
    assert!(
        h.query_by_label_contains("Ela Tuna is off the chart, but stays in the book").is_some(),
        "says so"
    );
    assert_eq!(book(&h).chart.relations.len(), 5);
    click(&mut h, "Add Ela Tuna");
    h.run_steps(30);
    assert!(here(&h, "Ela Tuna") && tie(&h, ELA_SUNA), "the ties are back");

    press(&mut h, Modifiers::NONE, Key::Escape);
    undo(&mut h);
    h.run_steps(30);
    let target = portrait(&h, "Suna Tuna") + vec2(150.0, 60.0);
    let from = h.get_by_label("Add Ela Tuna").rect().center();
    drag(&mut h, from, target);
    h.run_steps(30);
    let (ela, suna) = (place(&h, "Ela Tuna").unwrap(), place(&h, "Suna Tuna").unwrap());
    assert!(ela[0] > suna[0] + 100.0, "stands where it was dropped: {ela:?}");
}

#[test]
fn new_characters_are_made_on_the_chart() {
    let mut empty = Book::new("", "", Language::Turkish);
    empty.uid = "empty".into();
    let mut h = open(empty);
    click(&mut h, "Create the first character");
    write(&mut h, "Işıl Çağ");
    press(&mut h, Modifiers::NONE, Key::Enter);
    let id = who(book(&h), "Işıl Çağ");
    assert_eq!(book(&h).chart.nodes[0].sheet, id);
    let free = portrait(&h, "Işıl Çağ") + vec2(-200.0, 100.0);
    for _ in 0..2 {
        mouse(&mut h, free, true);
        mouse(&mut h, free, false);
    }
    h.run_steps(10);
    click(&mut h, "Cancel");
    assert_eq!(book(&h).sheets.len(), 1);
    click(&mut h, "New character");
    write(&mut h, &"Çok uzun bir isim ".repeat(12));
    click(&mut h, "Add");
    assert_eq!((book(&h).sheets.len(), book(&h).chart.nodes.len()), (2, 2));
    undo(&mut h);
    assert_eq!((book(&h).sheets.len(), book(&h).chart.nodes.len()), (1, 1), "one step");
}

#[test]
fn everybody_is_added_at_once_and_stands_apart() {
    let mut b = house_of_salt();
    Arc::make_mut(&mut b.chart).nodes.clear();
    let mut h = open(b);
    click(&mut h, "Put everybody on the chart");
    h.run_steps(30);
    assert_eq!(book(&h).chart.nodes.len(), 14);
    assert!(apart(book(&h)));
    undo(&mut h);
    assert!(book(&h).chart.nodes.is_empty());
}

#[test]
fn the_side_panel_changes_a_relation() {
    let mut h = open(sample::book());
    let s = book(&h).scenes();
    click(&mut h, HOLT_ELA);
    let relation = |h: &Ui| book(h).chart.relations[3].clone();
    let before = relation(&h);
    h.get_by_role_and_label(Role::RadioButton, "Command").click();
    h.run_steps(10);
    assert!(tie(&h, "Dr Holt leads Ela Tuna: wants the map"));
    click(&mut h, "Swap direction");
    assert_eq!((relation(&h).from, relation(&h).to), (before.to, before.from));
    h.get_by_role_and_label(Role::TextInput, "Label").click();
    h.run_steps(3);
    press(&mut h, Modifiers::COMMAND, Key::A);
    press(&mut h, Modifiers::NONE, Key::Backspace);
    assert_eq!(book(&h).chart.relations.len(), 5, "Backspace in a field deletes only letters");
    write(&mut h, "büyülü");
    assert_eq!(relation(&h).label, "büyülü");

    pick(&mut h, "From scene");
    write(&mut h, "kızıl"); // the chapter's name
    assert!(h.query_by_role_and_label(Role::MenuItem, "Eleven waves").is_none());
    h.get_by_role_and_label(Role::MenuItem, "An offer").click();
    h.run_steps(20);
    pick(&mut h, "Until scene");
    h.get_by_role_and_label(Role::MenuItem, "Eleven waves").click();
    h.run_steps(20);
    assert_eq!(relation(&h).span, Span { from: Some(s[3]), until: Some(s[4]) });
    pick(&mut h, "From scene");
    h.get_by_role_and_label(Role::MenuItem, "From the start").click();
    h.run_steps(20);
    assert_eq!(relation(&h).span.from, None);
    undo(&mut h);
    assert_eq!(relation(&h).span.from, Some(s[3]));

    click(&mut h, "Delete relation");
    assert_eq!(book(&h).chart.relations.len(), 4);
    undo(&mut h);
    assert_eq!(book(&h).chart.relations.len(), 5);
    click(&mut h, ELA_SUNA);
    press(&mut h, Modifiers::NONE, Key::Delete);
    assert!(!tie(&h, ELA_SUNA) && here(&h, "Ela Tuna"));
}

#[test]
fn a_person_can_come_and_go_and_leads_to_the_character_page() {
    let mut h = open(sample::book());
    let s = book(&h).scenes();
    h.get_by_role_and_label(Role::Figure, "Ela Tuna").click();
    h.run_steps(20);
    pick(&mut h, "Until scene");
    h.get_by_role_and_label(Role::MenuItem, "Low tide").click();
    h.run_steps(20);
    click(&mut h, "Hide");
    go_to(&mut h, moment::Order::Reading, Some(6));
    assert!(here(&h, "Ela Tuna") && tie(&h, ELA_SUNA));
    go_to(&mut h, moment::Order::Reading, Some(7));
    assert!(!here(&h, "Ela Tuna") && !tie(&h, ELA_SUNA), "ties go with the person");
    assert_eq!(book(&h).chart.nodes[0].span.until, Some(s[6]));
    click(&mut h, "Open character page");
    assert_eq!(session(&h).nav.view, View::World);
    assert_eq!(session(&h).nav.sheet, Some(who(book(&h), "Ela Tuna")));
}

#[test]
fn ties_follow_the_story_in_both_orders() {
    // Suna's debt starts in scene 4 of the book. The sixth scene comes first in the story.
    const DEBT: &str = "Suna Tuna and Dr Holt: owes money";
    let mut h = open(sample::book());
    click(&mut h, "Hide");
    let seen = |h: &mut Ui, order| -> Vec<bool> {
        (0..8)
            .map(|at| {
                go_to(h, order, Some(at));
                tie(h, DEBT)
            })
            .collect()
    };
    let from = |n: usize| (0..8).map(|i| i >= n).collect::<Vec<_>>();
    assert_eq!(seen(&mut h, moment::Order::Reading), from(3));
    assert_eq!(seen(&mut h, moment::Order::Story), from(4));
    go_to(&mut h, moment::Order::Story, None);
    assert!(tie(&h, DEBT), "the whole story shows everything");

    // Faint ties can still be clicked.
    go_to(&mut h, moment::Order::Story, Some(0));
    assert!(!tie(&h, DEBT));
    click(&mut h, "Fade");
    assert!(tie(&h, DEBT));
}

#[test]
fn a_deleted_end_counts_as_the_nearest_scene_left_and_says_so() {
    let mut h = open(sample::book());
    let s = book(&h).scenes();
    session_mut(&mut h).book.trash_node(s[6]);
    click(&mut h, "Hide");
    go_to(&mut h, moment::Order::Reading, Some(5));
    assert!(!tie(&h, HOLT_ELA), "it began in the deleted scene");
    go_to(&mut h, moment::Order::Reading, Some(6));
    assert!(tie(&h, HOLT_ELA), "and begins with the next one now");
    click(&mut h, HOLT_ELA);
    assert!(h.query_by_label_contains("The nearest one that is left counts").is_some());
    session_mut(&mut h).book.empty_trash();
    session_mut(&mut h).revision += 1;
    h.run_steps(5);
    assert!(tie(&h, HOLT_ELA));
    assert!(h.query_by_label_contains("The nearest one that is left counts").is_none());
    assert_eq!(book(&h).chart.relations[3].span, Span { from: Some(s[7]), until: None });

    // An end before the start is explained, too.
    let r = &mut Arc::make_mut(&mut session_mut(&mut h).book.chart).relations[3];
    r.span = Span { from: Some(s[3]), until: Some(s[1]) };
    h.run_steps(5);
    assert!(h.query_by_label_contains("ends before it starts").is_some());

    // Without any scene left it says how to go on.
    let r = &mut Arc::make_mut(&mut session_mut(&mut h).book.chart).relations[3];
    r.span = Span { from: Some(s[6]), until: Some(s[6]) };
    h.run_steps(5);
    assert!(h.query_by_label_contains("Its scenes were deleted").is_some());
}

#[test]
fn tidy_up_is_one_step_and_always_the_same() {
    let mut h = open(house_of_salt());
    click(&mut h, "Tidy up");
    let first = book(&h).chart.clone();
    assert!(apart(book(&h)));
    let y = |name| place(&h, name).unwrap()[1];
    assert!(y("Queen Maren") < y("Işıl") && y("Kerem Aslan") < y("Yusuf"));
    assert_eq!(y("Queen Maren"), y("Tarık"), "brother and sister");
    click(&mut h, "Tidy up");
    assert_eq!(book(&h).chart, first);
    undo(&mut h);
    assert_eq!(plan(&h), house_of_salt(), "the second time changed nothing");
}

#[test]
fn the_legend_hides_kinds() {
    let mut h = open(sample::book());
    h.get_by_role_and_label(Role::CheckBox, "Family").click();
    h.run_steps(5);
    assert!(!tie(&h, ELA_SUNA) && tie(&h, HOLT_ELA));
    h.get_by_role_and_label(Role::CheckBox, "Family").click();
    h.run_steps(5);
    assert!(tie(&h, ELA_SUNA));
}

#[test]
fn the_chart_moves_and_zooms_under_the_pointer() {
    let mut h = open(sample::book());
    let ela = portrait(&h, "Ela Tuna");
    h.hover_at(ela);
    h.event(Event::Zoom(0.5));
    h.run_steps(5);
    let now = portrait(&h, "Ela Tuna");
    assert!(now.distance(ela) < 1.0, "{now:?} instead of {ela:?}");
    let suna = portrait(&h, "Suna Tuna");
    assert!(suna.distance(ela) < 200.0);
    click(&mut h, "Show everybody");
    h.run_steps(40);
    assert!(portrait(&h, "Ela Tuna").distance(ela) < 1.0);
    assert_eq!(plan(&h), sample::book(), "looking around changes nothing");
}

#[test]
fn damaged_charts_and_small_windows_do_no_harm() {
    let mut b = sample::book();
    let id = b.new_id();
    let chart = Arc::make_mut(&mut b.chart);
    let (ghost, ela) = (SheetId(9999), chart.nodes[0].sheet);
    chart.nodes.push(ChartNode { sheet: ghost, pos: [0.0, 0.0], span: Span::default() });
    let label = "x".repeat(400);
    let kind = RelationKind::Other;
    chart.relations.push(Relation { id, from: ela, to: ghost, kind, label, span: Span::default() });
    chart.relations.push(Relation { from: ela, to: ela, ..chart.relations[4].clone() });
    let mut h = harness(b, vec2(820.0, 560.0), ThemeKind::Dark, false, Some(99));
    assert!(here(&h, "Ela Tuna"));
    click(&mut h, "Tidy up");
    h.run_steps(30);
    assert!(here(&h, "Ela Tuna"));
}

#[test]
fn the_screen_rests_when_nothing_moves() {
    let mut h = open(house_of_salt());
    click(&mut h, "Tidy up");
    go_to(&mut h, moment::Order::Story, Some(5));
    h.run_steps(120);
    assert!(h.try_run().is_ok(), "no more frames than needed");
}

/// Whether nobody stands on somebody else.
fn apart(b: &Book) -> bool {
    let nodes = &b.chart.nodes;
    nodes.iter().enumerate().all(|(i, a)| {
        nodes[..i].iter().all(|c| (a.pos[0] - c.pos[0]).abs() > 130.0 || (a.pos[1] - c.pos[1]).abs() > 130.0)
    })
}

// --- a series ------------------------------------------------------------------------------

/// The people of the sample series; two are sworn enemies in the second book only.
fn series() -> Book {
    let mut b = sample::series();
    let names = ["Ela Tuna", "Suna Tuna", "İlyas", "Dr Holt", "Meryem", "Kerem"];
    let who: Vec<_> = names.iter().map(|n| who(&b, n)).collect();
    let second = b.scenes_in(b.volumes()[1]);
    let within = Span { from: second.first().copied(), until: second.last().copied() };
    let ties = [
        (0, 1, RelationKind::Family, "sisters", Span::default()),
        (0, 3, RelationKind::Rival, "the stolen chart", within),
        (2, 5, RelationKind::Friend, "", Span::default()),
        (3, 4, RelationKind::Command, "", Span { until: second.first().copied(), from: None }),
    ];
    let mut relations = vec![];
    for (from, to, kind, label, span) in ties {
        let (id, label) = (b.new_id(), label.into());
        relations.push(Relation { id, from: who[from], to: who[to], kind, label, span });
    }
    let chart = Arc::make_mut(&mut b.chart);
    let spot = |i: usize| [(i % 3) as f32 * 220.0, (i / 3) as f32 * 220.0];
    let node = |(i, id): (usize, &SheetId)| ChartNode { sheet: *id, pos: spot(i), span: Span::default() };
    chart.nodes = who.iter().enumerate().map(node).collect();
    chart.relations = relations;
    b
}
const QUARREL: &str = "Ela Tuna and Dr Holt: the stolen chart";

fn choose_book(h: &mut Ui, now: &str, new: &str) {
    click(h, &format!("Books shown: {now}"));
    h.get_by_role_and_label(Role::MenuItem, new).click();
    h.run_steps(20);
}

#[test]
fn a_book_shows_the_ties_that_hold_in_it() {
    let mut h = open(series());
    click(&mut h, "Hide");
    assert!(tie(&h, QUARREL), "the whole story");
    choose_book(&mut h, "All books", "The Salt Road");
    assert!(!tie(&h, QUARREL));
    choose_book(&mut h, "The Salt Road", "The Drowned Map");
    assert!(tie(&h, QUARREL));
    choose_book(&mut h, "The Drowned Map", "The Last Lamp");
    assert!(!tie(&h, QUARREL));
}

#[test]
fn the_current_book_stands_on_the_chart_while_playing() {
    let mut h = open(series());
    assert!(h.query_by_label_contains("Scene in").is_none());
    let first = book(&h).scenes_in(book(&h).volumes()[0]).len();
    go_to(&mut h, moment::Order::Reading, Some(first - 1));
    assert!(h.query_by_label("Scene in The Salt Road").is_some());
    click(&mut h, "Next scene");
    assert!(h.query_by_label("Scene in The Drowned Map").is_some());
}

#[test]
fn a_tie_says_in_which_books_it_holds() {
    let mut h = open(series());
    click(&mut h, QUARREL);
    h.run_steps(20);
    for name in ["Not in The Salt Road", "The Drowned Map", "Not in The Last Lamp"] {
        assert!(h.query_by_label(name).is_some(), "{name}");
    }
    let mut h = open(sample::book());
    h.get_by_role_and_label(Role::Figure, "Ela Tuna").click();
    h.run_steps(20);
    assert!(h.query_all_by_label("From scene").count() > 0);
    assert!(h.query_by_label("In these books").is_none(), "not for a single book");
}

#[test]
fn the_chart_stays_where_the_author_moved_it() {
    let mut h = open(series());
    click(&mut h, "Zoom in");
    h.run_steps(40);
    let near = portrait(&h, "Meryem");
    let mut other = Session::new(sample::book(), None, None);
    other.nav.view = View::Relations;
    let old = h.state_mut().as_mut().unwrap().session.replace(other);
    h.run_steps(20);
    h.state_mut().as_mut().unwrap().session = old;
    h.run_steps(40);
    assert!(portrait(&h, "Meryem").distance(near) < 1.0);
}

/// Frames while the story plays through the largest series; none may take longer than 4 ms
/// in the middle.
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_a_long_series() {
    let b = {
        let mut b = sample::huge(5);
        let people: Vec<_> = b.sheets.iter().filter(|(_, s)| s.kind == SheetKind::Character).collect();
        let people: Vec<_> = people.into_iter().map(|(id, _)| *id).collect();
        let scenes = b.scenes();
        let mut relations = vec![];
        for i in 0..300 {
            let (id, kind) = (b.new_id(), RelationKind::Friend);
            let span = Span { from: Some(scenes[i * 5]), until: Some(scenes[i * 5 + 900]) };
            let (from, to) = (people[i % 150], people[(i * 7 + 1) % 150]);
            relations.push(Relation { id, from, to, kind, label: String::new(), span });
        }
        relations.retain(|r| r.from != r.to);
        let chart = Arc::make_mut(&mut b.chart);
        let spot = |i: usize| [(i % 15) as f32 * 180.0, (i / 15) as f32 * 180.0];
        let node = |(i, id): (usize, &SheetId)| ChartNode { sheet: *id, pos: spot(i), span: Span::default() };
        chart.nodes = people.iter().enumerate().map(node).collect();
        chart.relations = relations;
        b
    };
    let mut h = open(b);
    session_mut(&mut h).nav.playhead.at = Some(700);
    h.run_steps(40);
    let mut run = |name: &str, playing: bool| {
        session_mut(&mut h).nav.playhead.playing = playing;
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
    run("chart at rest", false);
    run("chart playing", true);
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_a_series() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let shoot = |theme: ThemeKind| {
        let save = |what: &str, h: &mut Ui| {
            let name = format!("rich-series-{what}-{theme:?}.png").to_lowercase();
            h.render().unwrap().save(dir.join(name)).unwrap();
        };
        let big = vec2(1280.0, 800.0);
        let mut h = harness(sample::series(), big, theme, true, None);
        save("whole", &mut h);
        for (what, at) in [("new", 6), ("over", 19), ("late", 44)] {
            go_to(&mut h, moment::Order::Reading, Some(at));
            h.run_steps(40);
            save(what, &mut h);
        }
        session_mut(&mut h).nav.playhead.follow = Some(who(&sample::series(), "Suna Tuna"));
        h.run_steps(40);
        save("follow", &mut h);
        let mut h = harness(sample::series(), vec2(820.0, 560.0), theme, true, None);
        go_to(&mut h, moment::Order::Reading, Some(24));
        h.run_steps(40);
        save("small", &mut h);
        let mut h = harness(sample::book(), big, theme, true, None);
        go_to(&mut h, moment::Order::Story, Some(6));
        h.run_steps(40);
        save("book", &mut h);
        for (what, book) in [("huge", sample::huge(5)), ("none", Book::default())] {
            let mut h = harness(book, big, theme, true, None);
            h.run_steps(40);
            save(what, &mut h);
        }
    };
    std::thread::scope(|s| {
        for theme in [ThemeKind::Light, ThemeKind::Dark, ThemeKind::Parchment] {
            let shoot = &shoot;
            s.spawn(move || shoot(theme));
        }
    });
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let only = std::env::var("PICTURE").unwrap_or_default();
    let shoot =
        |name: &str, h: &mut Ui| h.render().unwrap().save(dir.join(format!("rich-{name}.png"))).unwrap();
    let big = vec2(1280.0, 800.0);
    for (theme, name) in
        [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
    {
        if !only.is_empty() && only != name {
            continue;
        }
        let mut h = harness(house_of_salt(), big, theme, true, None);
        click(&mut h, "Tidy up");
        h.run_steps(40);
        shoot(&format!("{name}-whole"), &mut h);
        go_to(&mut h, moment::Order::Story, Some(5));
        shoot(&format!("{name}-moment"), &mut h);
        h.get_by_role_and_label(Role::Button, "Deniz and Işıl: for the crown").click();
        h.run_steps(40);
        shoot(&format!("{name}-relation"), &mut h);
    }
    if !only.is_empty() && only != "states" {
        return;
    }
    let mut h = harness(house_of_salt(), vec2(820.0, 560.0), ThemeKind::Light, true, None);
    click(&mut h, "Tidy up");
    h.run_steps(40);
    shoot("small", &mut h);
    h.get_by_role_and_label(Role::Figure, "Işıl").click();
    h.run_steps(40);
    shoot("small-person", &mut h);
    let mut h = harness(house_of_salt(), big, ThemeKind::Light, true, Some(8));
    click(&mut h, "Tidy up");
    h.run_steps(40);
    shoot("ending", &mut h);
    click(&mut h, "Queen Maren leads Kerem Aslan: sworn to her");
    h.run_steps(20);
    pick(&mut h, "Until scene");
    shoot("scenes", &mut h);
    let mut h = harness(crowd(), big, ThemeKind::Light, true, None);
    click(&mut h, "Tidy up");
    h.run_steps(60);
    shoot("crowd", &mut h);
    let mut h = harness(sample::book(), big, ThemeKind::Light, true, None);
    let (from, to) = (handle(&mut h, "Suna Tuna"), portrait(&h, "İlyas"));
    drag(&mut h, from, to);
    shoot("draft", &mut h);
    let mut b = house_of_salt();
    Arc::make_mut(&mut b.chart).nodes.clear();
    let mut h = harness(b, big, ThemeKind::Light, true, None);
    shoot("empty", &mut h);
}
