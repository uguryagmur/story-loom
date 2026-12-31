//! The timeline, used like the author does.

use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Role, Vec2, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{
    Book, Language, Link, NodeId, NodeKind, PlotlineId, Rgb, SheetId, SheetKind, Status, moment::Order,
    templates,
};
use storyloom::{
    app::App,
    cx::{Nav, View},
    prefs::Prefs,
    sample,
    session::Session,
    theme::ThemeKind,
};

type Ui = Harness<'static, Option<App>>;

/// A finished-looking plot: 30 scenes, 7 characters, two parts, links and a structure.
fn rich() -> Book {
    let mut b = Book::new("Tuz Yolu", "Defne Aydın", Language::EnglishUk);
    b.uid = "rich".into();
    let first = b.children(b.first())[0];
    b.trash_node(first);
    b.empty_trash();
    let people = [
        ("Ela Tuna", "Mapmaker"),
        ("Suna Tuna", "Her sister"),
        ("İlyas", "Ferry captain"),
        ("Dr Holt", "Collector of charts"),
        ("Işıl", "Keeper of the archive"),
        ("Çağan Öz", "Customs officer"),
        ("The Father", "Gone for eight years"),
    ]
    .map(|(name, tagline)| {
        let id = b.add_sheet(SheetKind::Character, name);
        b.sheet_mut(id).unwrap().tagline = tagline.into();
        id
    });
    let places = ["The lighthouse", "Kızılada harbour", "Open sea", "The archive", "The island"]
        .map(|n| b.add_sheet(SheetKind::Place, n));
    let lines =
        [("The missing island", 0), ("The sisters", 2), ("The debt", 3), ("The archive", 4)].map(|(n, c)| {
            let id: PlotlineId = b.new_id();
            b.plotlines.insert(id, loom_core::Named { name: n.into(), color: Rgb::nth(c) });
            id
        });
    type Row = (&'static str, &'static str, &'static [usize], usize, &'static [usize]);
    let plot: [(&str, &str, &[Row]); 11] = [
        (
            "I. The Letter",
            "Low Water",
            &[
                ("A key without a door", "3 March", &[0, 1], 0, &[0, 1]),
                ("Suna counts the cost", "3 March", &[1, 0], 0, &[1, 2]),
                ("The map in the stove", "4 March", &[0], 0, &[0]),
            ],
        ),
        (
            "",
            "Kızılada",
            &[
                ("The ferry captain", "5 March", &[0, 2], 1, &[0]),
                ("An offer", "6 March", &[1, 3], 1, &[2]),
                ("Papers, please", "6 March", &[2, 5], 1, &[2]),
            ],
        ),
        (
            "",
            "The Archive",
            &[
                ("Işıl opens a drawer", "7 March", &[4, 0], 3, &[3, 0]),
                ("What the father wrote", "Eight years earlier", &[6, 4], 3, &[3]),
                ("Two signatures", "7 March", &[0, 4, 3], 3, &[3, 2]),
            ],
        ),
        (
            "",
            "Sisters",
            &[
                ("The quarrel on the stairs", "8 March", &[1, 0], 0, &[1]),
                ("What Suna burned", "Eight years earlier", &[1, 6], 0, &[1]),
            ],
        ),
        (
            "II. The Crossing",
            "Eleven Waves",
            &[
                ("Ela goes on board", "9 March", &[0, 2], 2, &[0]),
                ("The big one", "9 March", &[2, 0], 2, &[0]),
                ("A light behind them", "9 March", &[2, 3], 2, &[0, 2]),
            ],
        ),
        (
            "",
            "The Chase",
            &[
                ("Çağan makes a call", "9 March", &[5, 3], 1, &[2]),
                ("Suna follows", "9 March", &[1, 5], 1, &[1, 2]),
                ("Fog", "10 March", &[0, 2], 2, &[0]),
            ],
        ),
        (
            "",
            "Low Tide",
            &[
                ("One hour a day", "10 March", &[0, 2, 3], 4, &[0, 2]),
                ("The door", "10 March", &[0, 1], 4, &[0, 1]),
                ("The room below", "10 March", &[0, 1, 6], 4, &[0, 1, 3]),
            ],
        ),
        (
            "III. The Salt Road",
            "The Water Returns",
            &[
                ("Holt wants the map", "10 March", &[3, 0], 4, &[2]),
                ("İlyas counts to eleven", "10 March", &[2], 2, &[0]),
                ("Suna decides", "10 March", &[1, 3], 4, &[1, 2]),
            ],
        ),
        (
            "",
            "Afterwards",
            &[
                ("The officer’s report", "12 March", &[5, 4], 1, &[2, 3]),
                ("A missing page", "13 March", &[4, 0], 3, &[3]),
            ],
        ),
        (
            "",
            "Home",
            &[
                ("The lamp is lit", "15 March", &[0, 1, 2], 0, &[1]),
                ("A letter arrives", "20 March", &[1], 0, &[1, 0]),
            ],
        ),
        ("", "Epilogue", &[("The new chart", "One year later", &[0, 1, 2, 4], 1, &[0, 1])]),
    ];
    let mut part = b.first();
    let mut scenes: Vec<NodeId> = vec![];
    for (title, chapter, rows) in plot {
        if !title.is_empty() {
            part = b.add_node(b.first(), usize::MAX, NodeKind::Part, title).unwrap();
        }
        let c = b.add_node(part, usize::MAX, NodeKind::Chapter, chapter).unwrap();
        for (title, when, who, place, on) in rows {
            let id = b.add_node(c, usize::MAX, NodeKind::Scene, title).unwrap();
            let status = Status::ALL[4 - (scenes.len() / 6).min(4)];
            let n = b.node_mut(id);
            n.when = (*when).into();
            n.status = status;
            n.pov = Some(people[who[0]]);
            n.characters = who.iter().map(|w| people[*w]).collect();
            n.place = Some(places[*place]);
            n.plotlines = on.iter().map(|l| lines[*l]).collect();
            n.synopsis = "The current on the map is real, and somebody else has known it for years.".into();
            scenes.push(id);
        }
    }
    for (from, to, note) in [
        (0, 18, "The key fits"),
        (4, 13, "Holt follows"),
        (6, 8, ""),
        (10, 9, "The burned letter"),
        (7, 19, "His handwriting"),
        (14, 15, ""),
        (16, 21, ""),
        (24, 5, "Out of order"),
    ] {
        let id = b.new_id();
        b.links.push(Link { id, from: scenes[from], to: scenes[to], note: note.into() });
    }
    b.move_in_story(scenes[7], 0);
    b.move_in_story(scenes[10], 1);
    b.structure = templates::structures(|text| storyloom::i18n::tr_in(b.language, text)).into_iter().next();
    b.check();
    b
}

fn open_at(book: Book, size: Vec2, nav: impl Fn(&mut Nav, &Book)) -> Ui {
    let mut s = Session::new(book, None, None);
    s.nav.view = View::Timeline;
    nav(&mut s.nav, &s.book);
    let mut s = Some(s);
    let mut h = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, app: &mut Option<App>| {
            app.get_or_insert_with(|| App::new(ui.ctx(), Prefs::default(), s.take())).ui(ui);
        },
        None,
    );
    h.run_steps(4);
    h
}
/// The sample book in its reading order, or as it happens.
fn open(order: Order) -> Ui {
    open_at(sample::book(), vec2(1440.0, 860.0), |n, _| n.playhead.order = order)
}
fn session(h: &Ui) -> &Session {
    h.state().as_ref().unwrap().session.as_ref().unwrap()
}
fn nav(h: &mut Ui) -> &mut Nav {
    &mut h.state_mut().as_mut().unwrap().session.as_mut().unwrap().nav
}
fn book(h: &Ui) -> &Book {
    &session(h).book
}
fn undo_label(h: &Ui) -> Option<&'static str> {
    session(h).history.undo_label()
}
fn settle(h: &mut Ui) {
    h.run_steps(40);
}
fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).click();
    settle(h);
}
fn card(h: &Ui, title: &str) -> Rect {
    h.get_by_role_and_label(Role::Button, title).rect()
}
/// The cell of a scene in a lane.
fn cell(h: &Ui, title: &str, lane: &str) -> Pos2 {
    pos2(card(h, title).center().x, h.get_by_role_and_label(Role::RowHeader, lane).rect().center().y)
}
fn button(h: &mut Ui, pos: Pos2, button: PointerButton, pressed: bool) {
    h.event(Event::PointerMoved(pos));
    h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
    h.run_steps(2);
}
fn click_at(h: &mut Ui, pos: Pos2) {
    button(h, pos, PointerButton::Primary, true);
    button(h, pos, PointerButton::Primary, false);
    settle(h);
}
fn menu_at(h: &mut Ui, pos: Pos2) {
    button(h, pos, PointerButton::Secondary, true);
    button(h, pos, PointerButton::Secondary, false);
    settle(h);
}
fn drag(h: &mut Ui, from: Pos2, to: Pos2) {
    button(h, from, PointerButton::Primary, true);
    for i in 1..=5 {
        h.event(Event::PointerMoved(from + (to - from) * (i as f32 / 5.0)));
        h.run_steps(1);
    }
    button(h, to, PointerButton::Primary, false);
    settle(h);
}
fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(3);
}
fn press(h: &mut Ui, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    settle(h);
}
fn sheet(b: &Book, name: &str) -> SheetId {
    *b.sheets.iter().find(|(_, s)| s.name == name).unwrap().0
}

#[test]
fn dragging_sideways_moves_a_scene_in_the_story_only() {
    let mut h = open(Order::Story);
    let (scenes, story) = (book(&h).scenes(), book(&h).story_order().to_vec());
    let (from, to) = (card(&h, "An offer").center(), card(&h, "Low tide"));
    drag(&mut h, from, pos2(to.right() - 8.0, from.y));
    let b = book(&h);
    b.check();
    assert_eq!(b.scenes(), scenes, "the manuscript stays");
    let mut wanted = story.clone();
    wanted.retain(|s| *s != scenes[3]);
    let at = wanted.iter().position(|s| *s == scenes[6]).unwrap();
    wanted.insert(at + 1, scenes[3]);
    assert_eq!(b.story_order(), wanted);
    assert_eq!(undo_label(&h), Some("move scene"));
    assert!(card(&h, "An offer").left() > card(&h, "Low tide").right(), "the card is there");
    click(&mut h, "Undo");
    assert_eq!(book(&h).story_order(), story);
    assert_eq!(undo_label(&h), None, "one step");
}

#[test]
fn dragging_sideways_in_reading_order_changes_the_chapter() {
    let mut h = open(Order::Reading);
    let (scenes, story) = (book(&h).scenes(), book(&h).story_order().to_vec());
    let from = card(&h, "The door").center();
    let to = card(&h, "The ferry captain");
    drag(&mut h, from, pos2(to.left() + 8.0, from.y));
    let b = book(&h);
    b.check();
    assert_eq!(b.scenes()[2], scenes[7]);
    assert_eq!(b.parent(scenes[7]), b.parent(scenes[2]));
    assert_eq!(b.story_order(), story, "the story stays");
    click(&mut h, "Undo");
    assert_eq!(book(&h).scenes(), scenes);
}

#[test]
fn dropping_a_scene_where_it_was_changes_nothing() {
    let mut h = open(Order::Story);
    let from = card(&h, "An offer").center();
    drag(&mut h, from, from + vec2(20.0, 12.0));
    assert_eq!(undo_label(&h), None);
    button(&mut h, from, PointerButton::Primary, true);
    h.event(Event::PointerMoved(from + vec2(400.0, 0.0)));
    h.run_steps(2);
    press(&mut h, Modifiers::NONE, Key::Escape);
    button(&mut h, from + vec2(400.0, 0.0), PointerButton::Primary, false);
    assert_eq!(undo_label(&h), None, "Escape lets go");
}

#[test]
fn a_click_in_a_cell_adds_a_character_and_a_click_on_the_knot_takes_it_out() {
    let mut h = open(Order::Reading);
    let (scene, ilyas) = (book(&h).scenes()[0], sheet(book(&h), "İlyas"));
    let at = cell(&h, "A key without a door", "İlyas");
    click_at(&mut h, at);
    assert!(book(&h).node(scene).characters.contains(&ilyas));
    click_at(&mut h, at);
    assert!(!book(&h).node(scene).characters.contains(&ilyas));
    click(&mut h, "Undo");
    click(&mut h, "Undo");
    assert_eq!(undo_label(&h), None);
}

#[test]
fn cards_and_knots_are_dragged_to_other_lanes() {
    let mut h = open(Order::Reading);
    let scene = book(&h).scenes()[0];
    let [ela, suna, ilyas, holt] = ["Ela Tuna", "Suna Tuna", "İlyas", "Dr Holt"].map(|n| sheet(book(&h), n));
    let (from, to) = (card(&h, "A key without a door").center(), cell(&h, "A key without a door", "İlyas"));
    drag(&mut h, from, to);
    let n = book(&h).node(scene);
    assert_eq!((n.pov, &n.characters), (Some(ilyas), &[suna, ilyas].into()));
    // The card is in the lane of Suna now, with a knot for İlyas.
    let (from, to) = (cell(&h, "A key without a door", "İlyas"), cell(&h, "A key without a door", "Dr Holt"));
    drag(&mut h, from, to);
    assert_eq!(book(&h).node(scene).characters, [suna, holt].into());
    assert!(!book(&h).node(scene).characters.contains(&ela));
    assert_eq!(undo_label(&h), Some("move scene"));
}

#[test]
fn places_have_one_scene_each() {
    let mut h = open(Order::Reading);
    click(&mut h, "Places");
    let sea = sheet(book(&h), "Open sea");
    let to = cell(&h, "An offer", "Open sea");
    click_at(&mut h, to);
    assert_eq!(book(&h).node(book(&h).scenes()[3]).place, Some(sea), "the new place replaces the old one");
    assert!((card(&h, "An offer").center().y - to.y).abs() < 1.0);
}

#[test]
fn a_scene_without_a_lane_waits_in_the_last_one() {
    let mut b = sample::book();
    let first = b.scenes()[0];
    b.node_mut(first).plotlines.clear();
    let mut h = open_at(b, vec2(1440.0, 860.0), |_, _| {});
    click(&mut h, "Plotlines");
    let line = *book(&h).plotlines.iter().find(|(_, p)| p.name == "The debt").unwrap().0;
    let (from, to) =
        (cell(&h, "A key without a door", "No plotline"), cell(&h, "A key without a door", "The debt"));
    assert!((card(&h, "A key without a door").center().y - from.y).abs() < 1.0);
    drag(&mut h, from, to);
    assert_eq!(book(&h).node(first).plotlines, [line].into());
    assert!(h.query_by_role_and_label(Role::RowHeader, "No plotline").is_none(), "nobody needs it any more");
}

#[test]
fn a_new_scene_between_two_others_is_ready_for_its_title() {
    let mut h = open(Order::Story);
    let (a, b) = (card(&h, "The ferry captain"), card(&h, "An offer"));
    let lane = cell(&h, "An offer", "Dr Holt").y;
    click_at(&mut h, pos2((a.right() + b.left()) / 2.0, lane));
    write(&mut h, "Işık söner");
    let b = book(&h);
    let id = b.story_order()[4];
    assert_eq!(b.node(id).title, "Işık söner");
    assert_eq!(b.node(id).characters, [sheet(b, "Dr Holt")].into());
    assert_eq!(session(&h).nav.node, Some(id));
    b.check();

    press(&mut h, Modifiers::COMMAND, Key::N);
    let b = book(&h);
    assert_eq!(b.scenes().len(), 10);
    assert_eq!(session(&h).nav.node, Some(b.story_order()[5]), "after the selected one");
}

#[test]
fn a_link_is_drawn_from_card_to_card_and_warns_in_the_wrong_order() {
    let mut h = open(Order::Story);
    let s = book(&h).scenes();
    assert!(h.query_by_label_contains("to check").is_none());
    let (from, to) = (card(&h, "Eleven waves"), card(&h, "Suna counts the cost"));
    drag(&mut h, from.right_center(), to.center());
    let link = book(&h).links.last().unwrap().clone();
    assert_eq!((link.from, link.to), (s[4], s[1]));
    assert!(h.query_by_label_contains("The effect happens before its cause.").is_some(), "explained at once");
    h.get_by_label("Note").click();
    h.run_steps(3);
    write(&mut h, "Çünkü");
    assert_eq!(book(&h).links.last().unwrap().note, "Çünkü");
    click(&mut h, "Turn around");
    let link = book(&h).links.last().unwrap();
    assert_eq!((link.from, link.to), (s[1], s[4]));
    assert!(h.query_by_label_contains("to check").is_none(), "all is well");
    click(&mut h, "Delete link");
    assert_eq!(book(&h).links.len(), 3);
    assert_eq!(undo_label(&h), Some("delete link"));
}

#[test]
fn moving_a_cause_behind_its_effect_warns() {
    let mut h = open(Order::Story);
    let from = card(&h, "A key without a door").center();
    let to = card(&h, "The door");
    drag(&mut h, from, pos2(to.right() - 6.0, from.y));
    let s = book(&h).scenes();
    click(&mut h, "1 link to check");
    assert_eq!(session(&h).nav.node, Some(s[7]), "goes to the effect");
    let (from, to) = (card(&h, "Eleven waves"), card(&h, "Suna counts the cost"));
    drag(&mut h, from.right_center(), to.center());
    assert!(h.query_by_label("2 links to check").is_some());
}

#[test]
fn a_link_can_be_made_from_the_menu() {
    let mut h = open(Order::Story);
    let at = card(&h, "An offer").center();
    menu_at(&mut h, at);
    click(&mut h, "Link to another scene…");
    assert!(h.query_by_label_contains("Click the scene this one leads to").is_some());
    let at = card(&h, "The door").center();
    click_at(&mut h, at);
    let (b, s) = (book(&h), book(&h).scenes());
    assert_eq!(b.links.last().map(|l| (l.from, l.to)), Some((s[3], s[7])));
}

#[test]
fn the_menu_moves_and_trashes_scenes() {
    let mut h = open(Order::Story);
    let story = book(&h).story_order().to_vec();
    let at = card(&h, "An offer").center();
    menu_at(&mut h, at);
    click(&mut h, "Move later");
    assert_eq!(book(&h).story_order()[5], story[4]);
    let before = book(&h).clone();
    let at = card(&h, "An offer").center();
    menu_at(&mut h, at);
    click(&mut h, "Move to trash");
    let mut back = book(&h).clone();
    back.restore(story[4]);
    assert!(back == before, "the trash knows its place");
    assert_eq!((book(&h).trash(), book(&h).story_order().len()), (&[story[4]][..], 7));
    assert!(h.query_by_role_and_label(Role::Button, "An offer").is_none());
    click(&mut h, "Undo");
    click(&mut h, "Undo");
    assert_eq!(book(&h).story_order(), story);
}

#[test]
fn a_structure_is_chosen_and_changed() {
    let mut h = open(Order::Reading);
    click(&mut h, "Structure");
    click(&mut h, "Seven points");
    let beats = |h: &Ui| book(h).structure.as_ref().map_or(vec![], |s| s.beats.clone());
    let old = beats(&h);
    assert_eq!(old.len(), 7);
    let at = h.get_by_role_and_label(Role::Button, &old[2].name).rect().left_center() + vec2(12.0, 0.0);
    drag(&mut h, at, at + vec2(120.0, 0.0));
    let new = beats(&h);
    let moved = new.iter().find(|b| b.name == old[2].name).unwrap().at - old[2].at;
    assert!(moved > 0.05 && moved < 0.2, "{moved}");
    assert!(new.is_sorted_by(|a, b| a.at <= b.at));
    assert_eq!(undo_label(&h), Some("move beat"));

    click(&mut h, &old[0].name);
    h.get_by_label("Name of the beat").click();
    press(&mut h, Modifiers::NONE, Key::End);
    write(&mut h, " ığ");
    assert_eq!(beats(&h)[0].name, format!("{} ığ", old[0].name));
    click(&mut h, "Remove beat");
    assert_eq!(beats(&h).len(), 6);

    click(&mut h, "Structure");
    click(&mut h, "Add a beat");
    click(&mut h, "Structure");
    assert_eq!(beats(&h).iter().filter(|b| b.name == "New beat").count(), 1);
    click(&mut h, "Remove structure");
    assert_eq!(book(&h).structure, None);
    click(&mut h, "Undo");
    assert_eq!(beats(&h).len(), 7);
}

#[test]
fn plotlines_are_added_renamed_and_deleted() {
    let mut h = open(Order::Reading);
    click(&mut h, "Plotlines");
    click(&mut h, "New plotline");
    write(&mut h, "Fırtına");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(book(&h).plotlines.values().any(|p| p.name == "Fırtına"));
    click(&mut h, "Fırtına");
    click(&mut h, "Colour 7");
    assert_eq!(book(&h).plotlines.values().last().unwrap().color, Rgb::nth(6));
    click(&mut h, "Delete plotline");
    assert_eq!(book(&h).plotlines.len(), 3, "an unused one goes at once");

    click(&mut h, "The debt");
    click(&mut h, "Delete plotline…");
    click(&mut h, "Cancel");
    assert_eq!(book(&h).plotlines.len(), 3);
    click(&mut h, "The debt");
    click(&mut h, "Delete plotline…");
    click(&mut h, "Delete");
    assert_eq!(book(&h).plotlines.len(), 2);
    click(&mut h, "Undo");
    let b = book(&h);
    assert!(b.plotlines.len() == 3 && b.node(b.scenes()[3]).plotlines.len() == 1);
}

#[test]
fn the_question_before_deleting_a_plotline_counts_its_scenes() {
    for (n, said) in [(1, "1 scene belongs to “The debt”. The"), (3, "3 scenes belong to “The debt”. The")]
    {
        let mut b = sample::book();
        let debt = *b.plotlines.iter().find(|p| p.1.name == "The debt").unwrap().0;
        for (i, s) in b.scenes().into_iter().enumerate() {
            b.node_mut(s).plotlines.retain(|p| *p != debt);
            if i < n {
                b.node_mut(s).plotlines.insert(debt);
            }
        }
        let mut h = open_at(b, vec2(1440.0, 860.0), |_, _| {});
        click(&mut h, "Plotlines");
        click(&mut h, "The debt");
        click(&mut h, "Delete plotline…");
        assert!(h.query_by_label_contains(said).is_some(), "{said}");
    }
}

#[test]
fn the_panel_shows_and_changes_the_selected_scene() {
    let mut h = open(Order::Story);
    click(&mut h, "The ferry captain");
    let scene = book(&h).scenes()[2];
    assert_eq!(session(&h).nav.node, Some(scene));
    h.get_by_role_and_label(Role::MultilineTextInput, "After the scene").click();
    h.run_steps(3);
    write(&mut h, "Akıntı gerçek");
    assert_eq!(book(&h).node(scene).after, "Akıntı gerçek");
    click(&mut h, "Add: Plotlines");
    click(&mut h, "The debt");
    assert_eq!(book(&h).node(scene).plotlines.len(), 2);
    press(&mut h, Modifiers::NONE, Key::Escape);
    click(&mut h, "Close");
    assert!(h.query_by_label("After the scene").is_none());
}

#[test]
fn a_double_click_opens_the_scene() {
    let mut h = open(Order::Story);
    let at = card(&h, "An offer").center();
    for _ in 0..2 {
        button(&mut h, at, PointerButton::Primary, true);
        button(&mut h, at, PointerButton::Primary, false);
    }
    h.run_steps(4);
    let nav = &session(&h).nav;
    assert_eq!((nav.view, nav.node), (View::Write, Some(book(&h).scenes()[3])));
}

#[test]
fn zooming_and_scrolling() {
    let mut h = open_at(rich(), vec2(1440.0, 860.0), |_, _| {});
    let wide = card(&h, "Fog");
    click(&mut h, "Zoom in");
    click(&mut h, "Zoom in");
    let near = card(&h, "A key without a door");
    assert!(near.width() > wide.width() * 1.8);
    let at = near.center() + vec2(120.0, 0.0);
    h.event(Event::PointerMoved(at));
    h.run_steps(2);
    h.event(Event::MouseWheel {
        unit: eframe::egui::MouseWheelUnit::Point,
        delta: vec2(-40.0, 0.0),
        phase: eframe::egui::TouchPhase::Move,
        source: eframe::egui::MouseWheelSource::Trackpad,
        modifiers: Modifiers::NONE,
    });
    settle(&mut h);
    let now = card(&h, "A key without a door").right();
    assert!((near.right() - 40.0 - now).abs() < 2.0, "{near} {now}");
    h.event(Event::PointerMoved(pos2(now - 10.0, at.y)));
    h.run_steps(2);
    h.event(Event::Zoom(1.5));
    settle(&mut h);
    assert!(card(&h, "A key without a door").width() > near.width() * 1.3);
    click(&mut h, "Show everything");
    assert!((card(&h, "Fog").width() - wide.width()).abs() < 1.0);
    assert!(card(&h, "The new chart").right() < 1440.0);
}

#[test]
fn playing_goes_along_and_brings_the_scene_into_view() {
    let mut h = open_at(rich(), vec2(1100.0, 700.0), |_, _| {});
    for _ in 0..4 {
        click(&mut h, "Zoom in");
    }
    assert!(h.query_by_role_and_label(Role::Button, "The new chart").is_none(), "far away");
    h.state_mut().as_mut().unwrap().session.as_mut().unwrap().nav.playhead.at = Some(27);
    settle(&mut h);
    assert!(card(&h, "The new chart").is_positive());
    click(&mut h, "Play");
    assert_eq!(session(&h).nav.playhead.at, Some(0), "from the start again");
    h.run_steps(90);
    assert_eq!(session(&h).nav.playhead.at, Some(1));
    // A click on a card stops there.
    click(&mut h, "A key without a door");
    let p = session(&h).nav.playhead;
    assert_eq!((p.at, p.playing), (Some(2), false));
    click(&mut h, "Show the whole story");
    assert_eq!(session(&h).nav.playhead.at, None);
}

#[test]
fn the_order_changes_and_the_moment_stays() {
    let mut h = open_at(sample::book(), vec2(1440.0, 860.0), |n, _| n.playhead.at = Some(0));
    assert!(card(&h, "What Suna burned").left() < card(&h, "A key without a door").left());
    click(&mut h, "Reading order");
    assert_eq!(session(&h).nav.playhead.at, Some(5));
    assert!(card(&h, "What Suna burned").left() > card(&h, "An offer").left());
}

#[test]
fn a_character_is_followed_from_its_lane() {
    let mut h = open(Order::Story);
    h.get_by_role_and_label(Role::RowHeader, "İlyas").click();
    settle(&mut h);
    click(&mut h, "Follow through the story");
    assert_eq!(session(&h).nav.playhead.follow, Some(sheet(book(&h), "İlyas")));
}

#[test]
fn an_empty_book_offers_the_first_scene() {
    let mut h = open_at(Book::default(), vec2(820.0, 560.0), |_, _| {});
    click(&mut h, "Add a scene");
    book(&h).check();
    assert_eq!(book(&h).scenes().len(), 1);
    for lanes in ["Plotlines", "Places", "Characters"] {
        h.get_by_role_and_label(Role::RadioButton, lanes).click();
        settle(&mut h);
    }
    h.get_by_role_and_label(Role::RowHeader, "No character");
    click(&mut h, "New character");
    write(&mut h, "Işıl");
    let at = cell(&h, "Untitled scene", "Işıl");
    press(&mut h, Modifiers::NONE, Key::Enter);
    click_at(&mut h, at);
    assert_eq!(book(&h).node(book(&h).scenes()[0]).characters.len(), 1);
}

#[test]
fn long_names_and_missing_things_do_no_harm() {
    let mut b = sample::book();
    let long = "Çok uzun ığdır şöförü ".repeat(40);
    let s = b.scenes();
    for id in b.sheets.keys().copied().collect::<Vec<_>>() {
        b.sheet_mut(id).unwrap().name = long.clone();
    }
    for id in &s {
        let n = b.node_mut(*id);
        (n.title, n.when, n.synopsis) = (long.clone(), long.clone(), long.clone());
    }
    b.structure = templates::structures(|text| storyloom::i18n::tr_in(b.language, text)).into_iter().next();
    b.structure.as_mut().unwrap().beats[0].name = long;
    b.trash_node(s[0]); // linked to another scene
    b.node_mut(s[1]).characters = [SheetId(9999)].into();
    b.node_mut(s[2]).plotlines = [PlotlineId(9999)].into();
    b.node_mut(s[3]).pov = Some(SheetId(9999));
    for size in [vec2(820.0, 560.0), vec2(1440.0, 860.0)] {
        let gone = SheetId(9999);
        let mut h = open_at(b.clone(), size, |n, _| {
            (n.node, n.playhead.at, n.playhead.follow) = (Some(NodeId(9999)), Some(99), Some(gone));
        });
        for label in ["Plotlines", "Places", "Characters", "Zoom in", "Zoom in", "Zoom in", "Scene details"] {
            click(&mut h, label);
        }
        for _ in 0..12 {
            click(&mut h, "Zoom out");
        }
    }
}

// --- a series ------------------------------------------------------------------------------

/// The three books of the sample series in reading order.
fn series() -> Ui {
    open_at(sample::series(), vec2(1440.0, 860.0), |n, _| n.playhead.order = Order::Reading)
}
fn choose_book(h: &mut Ui, now: &str, new: &str) {
    click(h, &format!("Books shown: {now}"));
    h.get_by_role_and_label(Role::MenuItem, new).click();
    settle(h);
}
fn in_book(b: &Book, i: usize) -> Vec<NodeId> {
    b.scenes_in(b.volumes()[i])
}

#[test]
fn books_are_bands_and_a_click_shows_only_one() {
    let mut h = series();
    let scenes = in_book(book(&h), 1);
    let before = book(&h).clone();
    let other = book(&h).node(in_book(&before, 0)[0]).title.clone();
    assert!(h.query_by_role_and_label(Role::Button, &other).is_some());
    h.get_by_role_and_label(Role::Button, "The Drowned Map").click();
    settle(&mut h);
    assert!(h.query_by_label("Books shown: The Drowned Map").is_some());
    assert!(h.query_by_role_and_label(Role::Button, &other).is_none(), "a scene of the first book");
    assert!(h.query_by_role_and_label(Role::Button, &before.node(scenes[0]).title).is_some());
    assert!(h.query_by_role_and_label(Role::Button, "The Last Lamp").is_none());

    // A new scene goes into this book.
    click(&mut h, "New scene");
    assert_eq!(in_book(book(&h), 1).len(), scenes.len() + 1);
    assert_eq!(in_book(book(&h), 2), in_book(&before, 2));
    press(&mut h, Modifiers::NONE, Key::Escape);
    press(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(book(&h).scenes(), before.scenes());

    h.get_by_role_and_label(Role::Button, "The Drowned Map").click();
    settle(&mut h);
    assert!(h.query_by_label("Books shown: All books").is_some());
    assert!(h.query_by_role_and_label(Role::Button, "The Last Lamp").is_some());
}

#[test]
fn playing_stays_in_the_book_shown_and_names_it() {
    let mut h = series();
    let (one, two) = (in_book(book(&h), 0).len(), in_book(book(&h), 1).len());
    nav(&mut h).playhead.at = Some(one - 1);
    settle(&mut h);
    assert!(h.query_by_label("Now in The Salt Road").is_some());
    click(&mut h, "Next scene");
    assert_eq!(session(&h).nav.playhead.at, Some(one));
    assert!(h.query_by_label("Now in The Drowned Map").is_some(), "on into the next book");

    choose_book(&mut h, "All books", "The Drowned Map");
    assert!(h.query_by_label(&format!("1 of {two}")).is_some());
    click(&mut h, "Previous scene");
    assert_eq!(session(&h).nav.playhead.at, Some(one), "not into the book before");
    nav(&mut h).playhead.at = Some(one + two - 1);
    h.step();
    h.get_by_label("Play").click();
    h.step();
    assert_eq!(session(&h).nav.playhead.at, Some(one), "at the end it starts again with this book");
    let last = Some(one + two - 1);
    nav(&mut h).playhead.at = last;
    h.run_steps(200);
    let p = session(&h).nav.playhead;
    assert_eq!((p.at, p.playing), (last, false), "and ends with it");
}

#[test]
fn it_opens_at_the_moment() {
    let mut b = sample::series();
    let scene = in_book(&b, 2)[0];
    b.node_mut(scene).title = "Here and now".into();
    let at = b.scenes().iter().position(|s| *s == scene);
    let h = open_at(b, vec2(820.0, 560.0), |n, _| {
        (n.playhead.order, n.playhead.at) = (Order::Reading, at);
    });
    assert!(h.query_by_role_and_label(Role::Button, "Here and now").is_some());
}

#[test]
fn a_book_without_scenes_offers_the_first_one() {
    let mut b = sample::series();
    let new = b.add_volume(3, "Epilogue");
    let mut h = open_at(b, vec2(820.0, 560.0), |_, _| {});
    choose_book(&mut h, "All books", "Epilogue");
    assert!(h.query_by_label("This book has no scenes yet").is_some());
    click(&mut h, "Add a scene");
    assert_eq!(book(&h).scenes_in(new).len(), 1);
    assert!(h.query_by_label("This book has no scenes yet").is_none());
    press(&mut h, Modifiers::NONE, Key::Escape);
    press(&mut h, Modifiers::COMMAND, Key::Z);
    assert!(book(&h).scenes_in(new).is_empty());
    assert!(h.query_by_label("This book has no scenes yet").is_some());
}

#[test]
fn a_link_into_another_book_is_named_in_the_panel() {
    let mut b = sample::series();
    b.links.clear();
    let (from, to) = (in_book(&b, 0)[0], in_book(&b, 1)[0]);
    let id = b.new_id();
    b.links.push(Link { id, from, to, note: String::new() });
    let title = format!("{} · The Drowned Map", b.node(to).title);
    let mut h = open_at(b, vec2(1440.0, 860.0), |n, _| n.node = Some(from));
    choose_book(&mut h, "All books", "The Salt Road");
    let name = book(&h).node(from).title.clone();
    h.get_by_role_and_label(Role::Button, &name).click();
    settle(&mut h);
    assert!(h.query_by_label_contains(&title).is_some());
}

#[test]
fn lanes_and_zoom_come_back_with_the_project() {
    let mut h = series();
    click(&mut h, "Plotlines");
    click(&mut h, "Zoom in");
    click(&mut h, "Zoom in");
    let width = |h: &Ui| card(h, "The Salt Road").width();
    let wide = width(&h);
    let show = |h: &mut Ui, b: Book| {
        let mut s = Session::new(b, None, None);
        s.nav.view = View::Timeline;
        s.nav.playhead.order = Order::Reading;
        h.state_mut().as_mut().unwrap().session = Some(s);
        settle(h);
    };
    show(&mut h, sample::book());
    assert!(h.query_by_role_and_label(Role::RowHeader, "The missing island").is_none(), "characters");
    show(&mut h, sample::series());
    assert!(h.query_by_role_and_label(Role::RowHeader, "The missing island").is_some());
    assert!((width(&h) - wide).abs() < 1.0, "{} {wide}", width(&h));
}

#[test]
fn a_single_book_has_no_words_about_books() {
    let h = open(Order::Reading);
    assert!(h.query_by_label_contains("Books").is_none());
    assert!(h.query_by_label_contains("Now in").is_none());
}

#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_the_timeline() {
    let mut b = Book::new("", "", Language::Turkish);
    let people: Vec<_> = (0..60).map(|i| b.add_sheet(SheetKind::Character, &format!("Kişi {i}"))).collect();
    let mut scenes = b.scenes();
    for i in 1..600 {
        let c = if i % 5 == 0 {
            b.add_node(b.first(), usize::MAX, NodeKind::Chapter, &format!("Bölüm {i}")).unwrap()
        } else {
            *b.children(b.first()).last().unwrap()
        };
        scenes.push(b.add_node(c, usize::MAX, NodeKind::Scene, &format!("Sahne {i} ışıkta")).unwrap());
    }
    for (i, id) in scenes.iter().enumerate() {
        let n = b.node_mut(*id);
        n.pov = Some(people[i * 7 % 60]);
        n.characters = [i * 7 % 60, i * 11 % 60, i * 13 % 60, i * 17 % 60].map(|p| people[p]).into();
        (n.when, n.synopsis) =
            (format!("{} Mart", i / 9), "Akıntı gerçek ve biri bunu yıllardır biliyor.".into());
        n.text = "kelime ".repeat(250).as_str().into();
    }
    for i in 0..150 {
        let id = b.new_id();
        b.links.push(Link { id, from: scenes[i * 3], to: scenes[(i * 3 + 7) % 600], note: "Neden".into() });
    }
    b.structure = templates::structures(|text| storyloom::i18n::tr_in(b.language, text)).into_iter().nth(2);
    let mut h = open_at(b, vec2(1440.0, 900.0), |_, _| {});
    h.event(Event::PointerMoved(pos2(800.0, 600.0)));
    let mut run = |name: &str| {
        let mut times = vec![];
        for i in 0..120 {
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
        println!("{name}: median {:.2} ms, slowest of 120 {:.2} ms", times[60], times[119]);
        h.get_by_label("Zoom out").click();
        h.run_steps(30);
        h.event(Event::PointerMoved(pos2(800.0, 600.0)));
        h.run_steps(2);
    };
    for name in ["140", "100", "71", "51", "36", "26", "19", "13", "10", "7", "5", "3.5", "2.5"] {
        run(name);
    }
}

/// Frames while the story plays through the largest series; none may take longer than 4 ms
/// in the middle.
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_a_long_series() {
    let b = sample::huge(5);
    let mut h = open_at(b, vec2(1440.0, 900.0), |_, _| {});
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
    run("timeline at rest", false);
    run("timeline playing", true);
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_a_series() {
    let wide = vec2(1280.0, 800.0);
    let choose = |h: &mut Ui| choose_book(h, "All books", "The Drowned Map");
    std::thread::scope(|s| {
        for theme in [ThemeKind::Light, ThemeKind::Dark, ThemeKind::Parchment] {
            s.spawn(move || {
                let name = |what: &str| format!("series-{what}-{theme:?}").to_lowercase();
                let reading = |n: &mut Nav, _: &Book| n.playhead.order = Order::Reading;
                picture(&name("all"), wide, theme, sample::series(), reading, |_| {});
                let playing = |n: &mut Nav, b: &Book| {
                    reading(n, b);
                    n.playhead.at = Some(23);
                };
                picture(&name("play"), wide, theme, sample::series(), playing, |h| {
                    click(h, "Zoom in");
                    click(h, "Zoom in");
                });
                picture(&name("one"), wide, theme, sample::series(), reading, choose);
                picture(&name("small"), vec2(820.0, 560.0), theme, sample::series(), playing, |_| {});
                picture(&name("huge"), wide, theme, sample::huge(5), playing, |_| {});
                picture(&name("none"), wide, theme, Book::default(), |_, _| {}, |_| {});
            });
        }
    });
}

fn picture(
    name: &str,
    size: Vec2,
    theme: ThemeKind,
    book: Book,
    nav: impl Fn(&mut Nav, &Book),
    act: impl Fn(&mut Ui),
) {
    let mut s = Session::new(book, None, None);
    s.nav.view = View::Timeline;
    nav(&mut s.nav, &s.book);
    let (mut s, prefs) = (Some(s), Prefs { theme, ..Prefs::default() });
    let mut h: Ui = Harness::builder().with_size(size).with_pixels_per_point(2.0).wgpu().build_ui_state(
        move |ui, app: &mut Option<App>| {
            app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), s.take())).ui(ui);
        },
        None,
    );
    h.run_steps(6);
    act(&mut h);
    h.run_steps(30);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    h.render().unwrap().save(dir.join(format!("plot-{name}.png"))).unwrap();
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let only = std::env::var("ONLY").unwrap_or_default();
    let wide = vec2(1440.0, 860.0);
    let shoot = |name: &str, size, theme, nav: &dyn Fn(&mut Nav, &Book), act: &dyn Fn(&mut Ui)| {
        if only.is_empty() || only.split(',').any(|o| name.starts_with(o)) {
            picture(name, size, theme, rich(), nav, act);
        }
    };
    let zoom = |h: &mut Ui, n: usize| {
        for _ in 0..n {
            h.get_by_label("Zoom in").click();
            h.run_steps(30);
        }
    };
    for (theme, name) in
        [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
    {
        shoot(&format!("all-{name}"), wide, theme, &|_, _| {}, &|_| {});
        shoot(&format!("near-{name}"), wide, theme, &|n, b| n.node = Some(b.scenes()[8]), &|h| zoom(h, 4));
    }
    let light = ThemeKind::Light;
    shoot("lines", wide, light, &|_, _| {}, &|h| {
        h.get_by_label("Plotlines").click();
        zoom(h, 5);
    });
    shoot("play", wide, light, &|n, _| n.playhead.at = Some(12), &|h| zoom(h, 3));
    shoot("follow", wide, light, &|n, b| n.playhead.follow = b.sheets.keys().nth(1).copied(), &|h| {
        h.get_by_label("Places").click();
        h.run_steps(20);
        zoom(h, 2);
    });
    shoot("drag", wide, light, &|n, _| n.playhead.order = Order::Reading, &|h| {
        zoom(h, 4);
        let from = card(h, "The ferry captain").center();
        button(h, from, PointerButton::Primary, true);
        h.event(Event::PointerMoved(from + vec2(30.0, 40.0)));
        h.run_steps(2);
        h.event(Event::PointerMoved(from + vec2(210.0, 210.0)));
    });
    shoot("link", wide, light, &|_, _| {}, &|h| {
        zoom(h, 3);
        let (from, to) = (card(h, "The ferry captain"), card(h, "What Suna burned"));
        drag(h, from.right_center(), to.center());
    });
    shoot("lane", wide, light, &|_, _| {}, &|h| h.get_by_role_and_label(Role::RowHeader, "Dr Holt").click());
    shoot("menu", wide, light, &|_, _| {}, &|h| {
        zoom(h, 2);
        menu_at(h, card(h, "An offer").center());
    });
    shoot("beat", wide, ThemeKind::Dark, &|_, _| {}, &|h| h.get_by_label("Midpoint").click());
    shoot("panel", wide, light, &|n, b| n.node = Some(b.scenes()[13]), &|h| {
        zoom(h, 5);
        h.get_by_label("Scene details").click();
    });
    shoot("small", vec2(820.0, 560.0), light, &|_, _| {}, &|h| zoom(h, 4));
    shoot("smallall", vec2(820.0, 560.0), light, &|_, _| {}, &|_| {});
}
