//! Board, timeline, world, relations and map in all languages, and with words as long as in
//! Finnish.

use super::{Ui, book, mouse, save, settle};
use eframe::egui::{Event, Rect, Role, Vec2, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, Language, NodeId, templates};
use storyloom::{
    app::App,
    cx::View,
    i18n::{self, tr},
    prefs::Prefs,
    sample,
    session::Session,
    theme::ThemeKind,
};

/// Every font the app has; those for Chinese, Japanese and Korean come from the system.
fn languages() -> impl Iterator<Item = Language> {
    let system = [Language::Chinese, Language::Japanese, Language::Korean];
    Language::ALL.into_iter().filter(move |l| !system.contains(l))
}

fn open(book: Book, view: View, language: Language, size: Vec2, theme: ThemeKind, picture: bool) -> Ui {
    i18n::set(language);
    // As the settings keep it.
    let prefs = serde_json::json!({ "theme": theme, "interface": language });
    let prefs: Prefs = serde_json::from_value(prefs).unwrap();
    let scene = book.scenes()[2];
    let mut session = Session::new(book, None, None);
    session.nav.view = view;
    session.nav.node = Some(scene);
    let mut session = Some(session);
    let builder = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0);
    let builder = if picture { builder.with_pixels_per_point(1.5).wgpu() } else { builder };
    let mut h = builder.build_ui_state(
        move |ui, app: &mut Option<App>| {
            app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), session.take())).ui(ui);
        },
        None,
    );
    h.run_steps(4);
    h
}
fn press_button(h: &mut Ui, label: &str) {
    h.get_all_by_label(label).next().unwrap().click();
    settle(h);
}
fn label(node: &egui_kittest::Node<'_>) -> String {
    use egui_kittest::kittest::NodeT;
    node.accesskit_node().label().unwrap_or_default()
}
/// Puts the playhead on a scene.
fn stand_on(h: &mut Ui, at: usize) {
    h.state_mut().as_mut().unwrap().session.as_mut().unwrap().nav.playhead.at = Some(at);
    h.run_steps(40);
}

/// A plot with a structure, and a link in the wrong order.
pub fn with_beats() -> Book {
    let mut b = sample::book();
    b.structure = templates::structures(|text| text.split("##").next().unwrap_or_default()).pop();
    b.structure.as_mut().unwrap().beats[0].name = "My first beat".into();
    let link = &mut b.links[0];
    (link.from, link.to) = (link.to, link.from);
    b
}

/// Goes through what the screens show, and calls `seen` with a name for each.
fn walk(language: Language, size: Vec2, theme: ThemeKind, picture: bool, seen: impl Fn(&mut Ui, &str)) {
    let open = |book, view| open(book, view, language, size, theme, picture);
    let mut h = open(sample::book(), View::Board);
    seen(&mut h, "board");
    press_button(&mut h, tr("Outline##view of the board"));
    seen(&mut h, "outline");
    press_button(&mut h, tr("Add a filter"));
    seen(&mut h, "board-menu");
    let mut h = open(sample::series(), View::Board);
    seen(&mut h, "board-series");
    h.get_by_label(tr("Search scenes")).click();
    h.run_steps(3);
    super::write(&mut h, "Suna");
    settle(&mut h);
    seen(&mut h, "board-filtered");

    let mut h = open(sample::book(), View::Timeline);
    seen(&mut h, "timeline");
    if size.x > 1000.0 {
        mouse(&mut h, pos2(783.0, 214.0), true);
        mouse(&mut h, pos2(783.0, 214.0), false);
        settle(&mut h);
        seen(&mut h, "timeline-link");
    }
    let mut h = open(with_beats(), View::Timeline);
    seen(&mut h, "timeline-beats");
    press_button(&mut h, "My first beat");
    seen(&mut h, "timeline-beat");
    let mut h = open(sample::series(), View::Timeline);
    press_button(&mut h, tr("Scene details"));
    seen(&mut h, "timeline-series");

    let mut h = open(sample::book(), View::World);
    seen(&mut h, "world");
    for (tab, name) in [
        (tr("Places##in the story"), "world-places"),
        (tr("Notes"), "world-notes"),
        (tr("Threads##plotlines and labels"), "world-threads"),
    ] {
        press_button(&mut h, tab);
        seen(&mut h, name);
    }
    press_button(&mut h, tr("Characters##people in the story"));
    press_button(&mut h, tr("More##menu"));
    seen(&mut h, "world-menu");
    h.get_all_by_role(Role::MenuItem).last().unwrap().click();
    settle(&mut h);
    seen(&mut h, "world-delete");

    let mut h = open(sample::book(), View::Relations);
    seen(&mut h, "relations");
    stand_on(&mut h, 3);
    h.get_by_role_and_label(Role::Figure, "Ela Tuna").click();
    h.run_steps(20);
    seen(&mut h, "relations-person");
    h.get_all_by_role(Role::Button).find(|b| label(b).ends_with("sisters")).unwrap().click();
    h.run_steps(20);
    seen(&mut h, "relations-tie");
    let mut h = open(sample::book(), View::Relations);
    let portrait = |h: &Ui, name| h.get_by_role_and_label(Role::Figure, name).rect().center();
    let (from, to) = (portrait(&h, "Ela Tuna"), portrait(&h, "Suna Tuna"));
    h.hover_at(from);
    h.run_steps(20);
    // The small button beside a portrait.
    let handle = |r: &Rect| r.width() < 25.0 && r.center().distance(from) < 70.0;
    let handle = h.get_all_by_role(Role::Button).map(|b| b.rect()).find(handle).unwrap();
    h.hover_at(handle.center());
    h.run_steps(2);
    mouse(&mut h, handle.center(), true);
    // The first step is a small one: the button is there only near the portrait.
    for at in [handle.center() + vec2(9.0, 0.0), handle.center().lerp(to, 0.5), to] {
        h.event(Event::PointerMoved(at));
        h.run_steps(1);
    }
    mouse(&mut h, to, false);
    h.run_steps(20);
    assert!(h.query_by_label(tr("Add relation")).is_some(), "asks for the kind");
    seen(&mut h, "relations-new");
    let mut h = open(sample::series(), View::Relations);
    seen(&mut h, "relations-series");

    let mut h = open(sample::book(), View::Map);
    seen(&mut h, "map");
    stand_on(&mut h, 2);
    seen(&mut h, "map-scene");
    let sea = size.to_pos2() - vec2(size.x * 0.25, 190.0);
    for pressed in [true, false, true, false] {
        mouse(&mut h, sea, pressed);
    }
    settle(&mut h);
    seen(&mut h, "map-new-place");
    let mut b = sample::book();
    b.maps[0].pins.clear();
    let mut h = open(b, View::Map);
    seen(&mut h, "map-loose");
    let mut b = sample::book();
    b.maps.clear();
    let mut h = open(b, View::Map);
    seen(&mut h, "map-none");
    let mut h = open(sample::series(), View::Map);
    seen(&mut h, "map-series");
}

/// Several languages side by side.
fn in_all(languages: Vec<Language>) {
    for l in languages {
        walk(l, vec2(1280.0, 800.0), ThemeKind::Light, false, |_, name| {
            assert_eq!(i18n::language(), l, "{name}");
        });
    }
}
fn third(n: usize) -> Vec<Language> {
    languages().skip(n).step_by(3).collect()
}
#[test]
fn every_language_can_be_drawn_1() {
    in_all(third(0));
}
#[test]
fn every_language_can_be_drawn_2() {
    in_all(third(1));
}
#[test]
fn every_language_can_be_drawn_3() {
    in_all(third(2));
}

fn filtered(h: &mut Ui, scenes: &[NodeId]) {
    let titles: Vec<String> = scenes.iter().map(|s| book(h).node(*s).title.clone()).collect();
    super::search(h, &titles[0]);
    settle(h);
}

#[test]
fn one_scene_and_several_are_told_apart() {
    let mut b = Book::new("Kış", "", Language::Turkish);
    let first = b.scenes()[0];
    b.node_mut(first).title = "Işık".into();
    let mut h = super::open(b);
    assert!(h.query_all_by_label("1 scene").count() > 0);
    session_book(&mut h, |b| {
        let chapter = b.parent(first).unwrap();
        b.add_node(chapter, 1, loom_core::NodeKind::Scene, "Kar").unwrap();
    });
    assert!(h.query_all_by_label("2 scenes").count() > 0);
    filtered(&mut h, &[first]);
    assert!(h.query_by_label("1 of 2 scenes").is_some());
}
fn session_book(h: &mut Ui, change: impl FnOnce(&mut Book)) {
    let s = h.state_mut().as_mut().unwrap().session.as_mut().unwrap();
    change(&mut s.book);
    s.revision += 1;
    settle(h);
}

/// `cargo test -p storyloom --test board long_words -- --ignored` writes target/shots/long-*.png,
/// where every text is 40 % longer. `WORDS=short` leaves them as they are.
#[test]
#[ignore = "writes pictures instead of checking anything"]
#[cfg(debug_assertions)]
fn long_words_pictures() {
    let long = !std::env::var("WORDS").is_ok_and(|w| w == "short");
    let kind = if long { "long" } else { "short" };
    std::thread::scope(|s| {
        for (size, name) in [(vec2(1280.0, 800.0), "wide"), (vec2(820.0, 560.0), "small")] {
            for theme in [ThemeKind::Light, ThemeKind::Dark, ThemeKind::Parchment] {
                if theme != ThemeKind::Light && long {
                    continue; // the letters are as long in every theme
                }
                s.spawn(move || {
                    i18n::stretch(long);
                    walk(Language::EnglishUs, size, theme, true, |h, screen| {
                        save(h, &format!("{kind}-{name}-{theme:?}-{screen}").to_lowercase());
                    });
                });
            }
        }
    });
}
