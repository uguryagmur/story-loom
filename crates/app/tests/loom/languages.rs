//! The loom, the palette and the sheet of shortcuts in all languages.

use super::{
    common::{app, at},
    look::{self, Look, Ui, click, click_at, press, write},
};
use eframe::egui::{Key, Modifiers, PointerButton, Pos2, Role, pos2, vec2};
use egui_kittest::kittest::Queryable;
use loom_core::{Book, Language, LinkId, story::ThreadId};
use storyloom::{
    cx::View,
    i18n::{self, tr},
    sample,
    theme::ThemeKind,
    views::loom::layer::Target,
};

/// Where something of the canvas is on the screen, which Arabic shows mirrored.
fn on_screen(look: &Look, h: &mut Ui, target: Target) -> Pos2 {
    let at = at(h, target);
    if look.language.rtl() { pos2(look.size.x - at.x, at.y) } else { at }
}
fn select(look: &Look, h: &mut Ui, target: Target) {
    let at = on_screen(look, h, target);
    click_at(h, at, PointerButton::Primary);
}
fn menu(look: &Look, h: &mut Ui, target: Target) {
    let at = on_screen(look, h, target);
    click_at(h, at, PointerButton::Secondary);
}
/// Goes through what the loom shows, and calls `seen` with a name for each.
fn walk(look: &Look, seen: &mut dyn FnMut(&mut Ui, &str)) {
    let open = |book: Book, hidden: &[&str]| look.open(book, View::Loom, hidden);
    let series = sample::series();
    let (scenes, volumes) = (series.scenes(), series.volumes().to_vec());
    let person = Target::Thread(ThreadId::Character(*series.sheets.keys().next().unwrap()));
    let line = Target::Thread(ThreadId::Plotline(*series.plotlines.keys().next().unwrap()));
    let link: LinkId = series.links[0].id;
    let important = *series.notes.iter().find(|n| n.1.important).unwrap().0;

    let mut h = open(series.clone(), &[]);
    seen(&mut h, "all");
    menu(look, &mut h, Target::Node(volumes[0]));
    seen(&mut h, "menu-book");
    press(&mut h, Modifiers::NONE, Key::Escape);
    menu(look, &mut h, line);
    seen(&mut h, "menu-line");
    press(&mut h, Modifiers::NONE, Key::Escape);
    let pos = h.get_by_label(tr("Plotlines")).rect().center();
    click_at(&mut h, pos, PointerButton::Secondary);
    seen(&mut h, "menu-layer");
    press(&mut h, Modifiers::NONE, Key::Escape);
    let pos = on_screen(look, &mut h, Target::Node(scenes[30]));
    h.hover_at(pos);
    h.run_steps(16);
    seen(&mut h, "card");
    press(&mut h, Modifiers::COMMAND, Key::Slash);
    seen(&mut h, "shortcuts");
    press(&mut h, Modifiers::NONE, Key::Escape);
    press(&mut h, Modifiers::COMMAND, Key::K);
    seen(&mut h, "palette");
    write(&mut h, "Suna");
    seen(&mut h, "palette-suna");
    write(&mut h, "xyz");
    seen(&mut h, "palette-none");
    press(&mut h, Modifiers::NONE, Key::Escape);
    select(look, &mut h, Target::Node(scenes[23]));
    seen(&mut h, "scene");
    select(look, &mut h, Target::Node(volumes[1]));
    seen(&mut h, "book");
    click(&mut h, tr("Close"));
    click(&mut h, tr("New note"));
    seen(&mut h, "new-note");

    let mut h = open(series.clone(), &["notes", "links", "rhythm", "places"]);
    select(look, &mut h, line);
    seen(&mut h, "plotline");
    select(look, &mut h, person);
    seen(&mut h, "person");
    let mut h = open(series, &["plotlines", "characters", "rhythm", "places"]);
    seen(&mut h, "links");
    select(look, &mut h, Target::Note(important));
    seen(&mut h, "note");
    if app(&mut h).views.loom.find(Target::Link(link)).is_some() {
        select(look, &mut h, Target::Link(link));
        seen(&mut h, "link");
    }
    let mut h = open(sample::book(), &["notes", "plotlines", "characters", "links"]);
    click(&mut h, tr("Who tells it"));
    seen(&mut h, "places");
    let mut h = open(Book::default(), &[]);
    seen(&mut h, "empty");
}

const OVER: [&str; 4] = ["menu", "card", "palette", "shortcuts"];

#[test]
fn long_words_do_not_make_the_panel_wider() {
    let width = |language| {
        let look = Look { language, size: look::SMALL, theme: ThemeKind::Light, picture: false };
        let mut h = look.open(sample::series(), View::Loom, &[]);
        let scene = sample::series().scenes()[23];
        select(&look, &mut h, Target::Node(scene));
        // The number and its word stay on one line.
        let words = h.get_by_label_contains(&i18n::number(1002)).rect();
        assert!(words.height() < 24.0, "{language:?}: {words}");
        h.get_by_label(tr("Synopsis")).rect().width()
    };
    assert_eq!(width(Language::Turkish), width(Language::EnglishUs));
}

#[test]
fn the_choices_above_a_layer_are_not_cut_off() {
    let look =
        Look { language: Language::EnglishUs, size: look::WIDE, theme: ThemeKind::Light, picture: false };
    let h = look.open(sample::series(), View::Loom, &["notes"]);
    let strip = h.get_by_role_and_label(Role::Button, tr("Characters##people in the story")).rect();
    let choice = h.get_by_label(tr("Weave##threads of the characters")).rect();
    assert!(strip.contains_rect(choice.expand2(vec2(0.0, 2.0))), "{choice} in {strip}");
}

#[test]
fn every_word_fits_in_every_language_1() {
    look::check(0, &OVER, walk);
}
#[test]
fn every_word_fits_in_every_language_2() {
    look::check(1, &OVER, walk);
}
#[test]
fn every_word_fits_in_every_language_3() {
    look::check(2, &OVER, walk);
}
#[test]
fn every_word_fits_in_every_language_4() {
    look::check(3, &OVER, walk);
}

/// `MENUS=de,ar cargo test -p storyloom --test loom in_languages -- --ignored`, see [`look::pictures`].
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_in_languages() {
    look::pictures("loom", walk);
}
