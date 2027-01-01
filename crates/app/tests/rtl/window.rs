//! Everything stands at the other side, and is hit where one sees it.

use super::*;
use eframe::egui::{Context, RawInput, pos2};
use egui_kittest::kittest::NodeT;
use i18n::tr;
use loom_core::PinTarget;
use pictures::{VIEWS, arabic_book};
use storyloom::{sample, theme::ThemeKind};

/// The buttons of the rail, from top to bottom, if it is at this side.
fn rail(h: &Ui, at_right: bool) -> Vec<Rect> {
    let tabs = h.get_all_by_role(Role::Tab).map(|n| n.rect());
    let mut tabs: Vec<Rect> =
        tabs.filter(|r| if at_right { r.left() > WIDTH - 104.0 } else { r.right() < 104.0 }).collect();
    tabs.sort_by(|a, b| a.top().total_cmp(&b.top()));
    tabs
}

#[test]
fn the_rail_is_at_the_right_and_opens_every_view() {
    for (menus, at_right) in [(Language::Arabic, true), (Language::EnglishUs, false)] {
        let mut h = open(menus, sample::book(), View::Board);
        for (n, (name, view)) in VIEWS.into_iter().enumerate() {
            assert!(rail(&h, !at_right).is_empty(), "{name}");
            let at = rail(&h, at_right)[n].center();
            click_at(&mut h, at, PointerButton::Primary);
            assert_eq!(session(&h).nav.view, view);
        }
    }
}

/// The same clicks in both windows, counted from the side where one begins to read.
#[test]
fn the_story_goes_to_the_left() {
    for view in [View::Loom, View::Timeline] {
        let clicked = [Language::EnglishUs, Language::Arabic].map(|menus| {
            let mut h = open(menus, sample::book(), view);
            let canvas = h.get_by_role(Role::Canvas).rect();
            let y = canvas.top() + if view == View::Loom { 95.0 } else { 100.0 };
            let mut all = vec![];
            for i in 0..12 {
                let x = 230.0 + 75.0 * i as f32;
                let x = if menus.rtl() { canvas.right() - x } else { canvas.left() + x };
                click_at(&mut h, pos2(x, y), PointerButton::Primary);
                all.push(session(&h).nav.node);
                h.run_steps(30);
            }
            all
        });
        assert_eq!(clicked[0], clicked[1], "{view:?}");
        let mut different = clicked[0].clone();
        different.dedup();
        assert!(different.len() > 3, "{view:?} {different:?}");
    }
}

#[test]
fn lists_charts_and_choices_are_used() {
    let mut h = open(Language::Arabic, sample::book(), View::World);
    click(&mut h, Role::ListItem, "Suna Tuna");
    let names = |h: &Ui| h.get_all_by_role(Role::TextInput).filter_map(|n| n.value()).collect::<Vec<_>>();
    assert!(names(&h).contains(&"Suna Tuna".into()), "{:?}", names(&h));

    let mut h = open(Language::Arabic, sample::book(), View::Relations);
    let from = place(&h, Role::Figure, "Ela Tuna").center();
    assert!(from.x > place(&h, Role::Figure, "Suna Tuna").center().x);
    drag(&mut h, from, from - vec2(60.0, 40.0));
    let to = place(&h, Role::Figure, "Ela Tuna").center();
    assert!((to - from + vec2(60.0, 40.0)).length() < 6.0, "{from:?} {to:?}");

    let mut h = open(Language::Arabic, sample::book(), View::Progress);
    click(&mut h, Role::TextInput, tr("Words per day"));
    press(&mut h, Modifiers::COMMAND, Key::A);
    write(&mut h, "750");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(book(&h).goals.daily_words, Some(750));

    let mut h = open(Language::Arabic, sample::book(), View::Publish);
    let formats: Vec<Rect> = h.get_all_by_role(Role::RadioButton).map(|n| n.rect()).collect();
    assert!(formats[0].left() > formats[1].right(), "the first one is at the right");
    let chosen = |h: &Ui| {
        let mut all = h.get_all_by_role(Role::RadioButton);
        all.position(|n| n.accesskit_node().toggled() == Some(eframe::egui::accesskit::Toggled::True))
    };
    click_at(&mut h, formats[1].center(), PointerButton::Primary);
    assert_eq!(chosen(&h), Some(1));
}

#[test]
fn a_card_is_dropped_where_one_sees_it() {
    let mut h = open(Language::Arabic, sample::book(), View::Board);
    let order = |h: &Ui| {
        let b = book(h);
        b.scenes().iter().take(2).map(|id| b.node(*id).title.clone()).collect::<Vec<_>>()
    };
    let (first, second) = ("A key without a door", "Suna counts the cost");
    assert_eq!(order(&h), [first, second]);
    let (from, to) = (place(&h, Role::ListItem, second), place(&h, Role::ListItem, first));
    assert!(from.right() < to.left(), "the first card is at the right");
    drag(&mut h, from.center(), to.right_center() - vec2(12.0, 0.0));
    assert_eq!(order(&h), [second, first]);
    click(&mut h, Role::Button, tr("Undo"));
    assert_eq!(order(&h), [first, second]);
}

#[test]
fn a_map_is_not_turned_round() {
    let pin =
        |b: &Book| b.maps[0].pins.iter().find(|p| p.target == PinTarget::Place(lighthouse(b))).unwrap().pos;
    fn lighthouse(b: &Book) -> loom_core::SheetId {
        *b.sheets.iter().find(|(_, s)| s.name == "The lighthouse").unwrap().0
    }
    let places = [Language::EnglishUs, Language::Arabic].map(|menus| {
        let mut h = open(menus, sample::book(), View::Map);
        let before = pin(book(&h));
        let of = |h: &Ui, name| place(h, Role::Button, name).center();
        let apart = of(&h, "The lighthouse") - of(&h, "Open sea");
        // Dragged to the right on the screen it is farther right on the map.
        let from = of(&h, "The lighthouse");
        drag(&mut h, from, from + vec2(80.0, 30.0));
        assert!((of(&h, "The lighthouse") - from - vec2(80.0, 30.0)).length() < 2.0);
        let after = pin(book(&h));
        assert!(after[0] > before[0] + 0.02 && after[1] > before[1], "{before:?} {after:?}");
        click(&mut h, Role::Button, tr("Undo"));
        assert_eq!(pin(book(&h)), before);
        apart
    });
    assert!(places[0].x < 0.0 && places[1].x < 0.0, "west stays at the left: {places:?}");
}

/// A road goes where the hand goes, and west stays west in the book.
#[test]
fn a_road_is_drawn_where_the_hand_goes() {
    let ways = [Language::EnglishUs, Language::Arabic].map(|menus| {
        let mut h = open(menus, Book::new("", "", Language::EnglishUs), View::Map);
        click(&mut h, Role::Button, tr("Draw a map"));
        click(&mut h, Role::SearchInput, tr("Search drawings"));
        write(&mut h, tr("Roads and borders"));
        click(&mut h, Role::Button, &format!("{} 1", tr("Roads and borders")));
        let middle = h.get_by_role(Role::Canvas).rect().center();
        drag(&mut h, middle - vec2(150.0, 60.0), middle + vec2(120.0, 40.0));
        let road = book(&h).maps[0].pieces[0].clone();
        let (first, last) = (road.way[0], road.way[road.way.len() - 1]);
        assert!(first[0] < last[0] && first[1] < last[1], "{menus:?}: {road:?}");
        // It is hit where one sees it.
        drag(&mut h, middle + vec2(-15.0, -10.0), middle + vec2(45.0, -10.0));
        let moved = book(&h).maps[0].pieces[0].clone();
        assert!(moved.pos[0] > road.pos[0] + 0.02, "{menus:?}");
        press(&mut h, Modifiers::NONE, Key::ArrowRight);
        assert!(book(&h).maps[0].pieces[0].pos[0] > moved.pos[0], "the arrow points to the right: {menus:?}");
        road
    });
    assert!((ways[0].pos[0] - ways[1].pos[0]).abs() < 0.01 && (ways[0].size - ways[1].size).abs() < 0.01);
}
#[test]
fn a_menu_opens_to_the_left_and_is_hit() {
    let mut h = open(Language::Arabic, arabic_book(), View::Write);
    let title = "المنارة (القديمة)";
    let left_most = h.get_all_by_role_and_label(Role::TreeItem, title).map(|r| r.rect().left());
    assert!(left_most.fold(WIDTH, f32::min) > WIDTH / 2.0, "the binder is at the right");
    // The menu of the text covers the page, which is not mirrored.
    let page = pos2(640.0, 300.0);
    click_at(&mut h, page, PointerButton::Primary);
    click_at(&mut h, page, PointerButton::Secondary);
    let item = h.get_by_label(tr("Clear formatting")).rect();
    assert!(item.right() <= page.x + 1.0 && item.left() > page.x - 400.0, "{item:?}");
    // Another button with this word is above the page.
    let mut all = h.get_all_by_label_contains(tr("Paragraph")).map(|n| n.rect());
    let more = all.find(|r| r.top() > 150.0 && r.right() <= page.x + 1.0).unwrap();
    drop(all);
    click_at(&mut h, more.center(), PointerButton::Primary);
    let heading = h.get_by_label(tr("Heading 1")).rect();
    assert!(heading.center().x < more.left(), "{heading:?} {more:?}");
    click_at(&mut h, heading.center(), PointerButton::Primary);
    let b = book(&h);
    let id = b.scenes()[0];
    assert!((0..3).any(|i| b.node(id).text.para(i).kind == loom_core::ParaKind::Heading(1)));
    click(&mut h, Role::Button, tr("Undo"));
    assert!((0..3).all(|i| book(&h).node(id).text.para(i).kind == loom_core::ParaKind::Body));
}

#[test]
fn a_dialog_is_mirrored_and_used() {
    let mut h = open(Language::Arabic, sample::book(), View::Write);
    let button = h.get_by_label(tr("Settings")).rect().center();
    click_at(&mut h, button, PointerButton::Primary);
    let of = |h: &Ui, name| h.get_by_label(name).rect();
    let (first, second) = (of(&h, tr("Light##theme")), of(&h, tr("Dark##theme")));
    assert!(first.center().x > second.center().x, "the first choice is at the right");
    click_at(&mut h, second.center(), PointerButton::Primary);
    assert_eq!(h.state().as_ref().unwrap().prefs.theme, ThemeKind::Dark);
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_label(tr("Light##theme")).is_none());
}

/// "loom.كتاب" would be the name of another file.
#[test]
fn a_file_is_read_from_left_to_right() {
    use eframe::egui::Shape;
    let mut h = open(Language::Arabic, Book::default(), View::Write);
    h.state_mut().as_mut().unwrap().session = None;
    h.run_steps(4);
    press(&mut h, Modifiers::COMMAND, Key::N);
    h.run_steps(12);
    fn lines(shape: &Shape, out: &mut Vec<String>) {
        match shape {
            Shape::Vec(all) => all.iter().for_each(|s| lines(s, out)),
            Shape::Text(t) => {
                for row in &t.galley.rows {
                    // Letters that became part of another one are still there, without a picture.
                    let seen = row.glyphs.iter().filter(|g| !g.uv_rect.is_nothing());
                    let mut glyphs: Vec<_> = seen.map(|g| (g.pos.x, g.chr)).collect();
                    glyphs.sort_by(|a, b| a.0.total_cmp(&b.0));
                    out.push(glyphs.into_iter().map(|g| g.1).collect());
                }
            }
            _ => {}
        }
    }
    let mut all = vec![];
    h.output().shapes.iter().for_each(|s| lines(&s.shape, &mut all));
    let file: Vec<_> = all.iter().filter(|l| l.contains("StoryLoom") && l.contains("loom")).collect();
    let [file] = file[..] else { panic!("{all:?}") };
    let place = |part: &str| file.find(part).unwrap_or_else(|| panic!("{part} in {file}"));
    assert!(place("StoryLoom") < place(".loom"), "{file}");
}

#[test]
fn arrow_keys_go_where_they_point() {
    let mut h = open(Language::Arabic, sample::book(), View::Board);
    click(&mut h, Role::ListItem, "A key without a door");
    let next = scene(book(&h), "Suna counts the cost");
    press(&mut h, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(session(&h).nav.node, Some(next));
    press(&mut h, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(session(&h).nav.node, Some(book(&h).scenes()[0]));
}

#[test]
fn another_language_turns_the_window_at_once() {
    let mut h = open(Language::EnglishUs, sample::book(), View::Board);
    let left = rail(&h, false);
    assert!(rail(&h, true).is_empty());
    i18n::set(Language::Arabic);
    h.run_steps(3);
    assert!(rail(&h, false).is_empty());
    assert_eq!(rail(&h, true).len(), left.len());
    i18n::set(Language::EnglishUs);
    h.run_steps(3);
    assert_eq!(rail(&h, false), left);
}

#[test]
fn names_are_read_aloud_without_signs() {
    let h = open(Language::Arabic, sample::book(), View::Board);
    let signs = ['\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}'];
    let all: Vec<_> = h.root().children_recursive().filter_map(|n| n.accesskit_node().label()).collect();
    assert!(all.len() > 20);
    assert!(all.iter().all(|l| !l.contains(signs)));
}

fn frame(ctx: &Context, app: &mut App, n: u32) {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 900.0))),
        time: Some(f64::from(n) / 60.0),
        events: vec![Event::PointerMoved(pos2(200.0 + n as f32, 300.0))],
        ..RawInput::default()
    };
    ctx.run_ui(input, |ui| app.ui(ui)).textures_delta.clear();
}
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_a_mirrored_window() {
    let median = |menus, view| {
        i18n::set(menus);
        let ctx = Context::default();
        let mut session = Session::new(sample::huge(5), None, None);
        session.nav.view = view;
        let mut app = App::new(&ctx, Prefs::default(), Some(session));
        let mut times: Vec<f32> = (0..160)
            .map(|n| {
                let start = std::time::Instant::now();
                frame(&ctx, &mut app, n);
                start.elapsed().as_secs_f32() * 1000.0
            })
            .collect();
        times.sort_by(f32::total_cmp);
        times[80]
    };
    for (name, view) in VIEWS {
        let (english, arabic) = (median(Language::EnglishUs, view), median(Language::Arabic, view));
        println!("{name}: {english:.2} ms from the left, {arabic:.2} ms from the right");
        assert!(arabic < 4.0 && arabic - english < 1.0, "{name}: {english} {arabic}");
    }
}
