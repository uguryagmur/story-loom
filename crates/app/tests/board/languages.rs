//! The board, the outline and the timeline with everything that opens over them, in all languages.

use super::{
    look::{self, Look, Ui, click, click_at, press, settle, write},
    words::with_beats,
};
use eframe::egui::{Key, Modifiers, PointerButton, Role};
use egui_kittest::kittest::Queryable;
use loom_core::{Book, Language, Status};
use storyloom::{cx::View, i18n::tr, sample, theme::ThemeKind, widgets};

fn escape(h: &mut Ui) {
    press(h, Modifiers::NONE, Key::Escape);
    press(h, Modifiers::NONE, Key::Escape);
}
fn second_click(h: &mut Ui, role: Role, label: &str) {
    let at = h.get_by_role_and_label(role, label).rect().center();
    click_at(h, at, PointerButton::Secondary);
}
/// Opens a line of a menu that has another menu beside it.
fn go_into(h: &mut Ui, label: &str) {
    h.get_by_role_and_label(Role::MenuItem, label).click();
    settle(h);
}

fn board(look: &Look, seen: &mut dyn FnMut(&mut Ui, &str)) {
    let mut h = look.open(sample::book(), View::Board, &[]);
    seen(&mut h, "cards");
    click(&mut h, tr("Colour by"));
    seen(&mut h, "menu-colour");
    escape(&mut h);
    click(&mut h, tr("Add##verb"));
    seen(&mut h, "menu-add");
    escape(&mut h);
    second_click(&mut h, Role::ListItem, "An offer");
    go_into(&mut h, tr("Status##of a scene"));
    seen(&mut h, "menu-card");
    escape(&mut h);
    click(&mut h, tr("Saved filters"));
    seen(&mut h, "menu-saved");
    escape(&mut h);
    click(&mut h, tr("Small##size of the cards"));
    seen(&mut h, "small-cards");
    click(&mut h, tr("Outline##view of the board"));
    seen(&mut h, "outline");
    click(&mut h, tr("Columns"));
    seen(&mut h, "menu-columns");
    escape(&mut h);
    click(&mut h, tr("Add a filter"));
    go_into(&mut h, tr("Status##of a scene"));
    seen(&mut h, "menu-filter");
    go_into(&mut h, tr("Draft##status of a scene"));
    go_into(&mut h, tr("Revised##status of a scene"));
    escape(&mut h);
    seen(&mut h, "filtered");
    click(&mut h, tr("Saved filters"));
    seen(&mut h, "menu-save");
    escape(&mut h);
    click(&mut h, tr("Search scenes"));
    write(&mut h, "xyz");
    seen(&mut h, "none");
    let mut empty = Book::default();
    empty.children(empty.first()).to_vec().into_iter().for_each(|id| empty.trash_node(id));
    let mut h = look.open(empty, View::Board, &[]);
    seen(&mut h, "empty");
}

fn timeline(look: &Look, seen: &mut dyn FnMut(&mut Ui, &str)) {
    let mut h = look.open(with_beats(), View::Timeline, &[]);
    seen(&mut h, "all");
    click(&mut h, "My first beat");
    seen(&mut h, "menu-beat");
    escape(&mut h);
    click(&mut h, tr("Structure##of the plot, such as three acts"));
    seen(&mut h, "menu-structure");
    escape(&mut h);
    click(&mut h, tr("Follow a character"));
    seen(&mut h, "menu-follow");
    escape(&mut h);
    h.get_by_role_and_label(Role::RowHeader, "Ela Tuna").click();
    settle(&mut h);
    seen(&mut h, "menu-lane");
    escape(&mut h);
    second_click(&mut h, Role::Button, "An offer");
    seen(&mut h, "menu-scene");
    escape(&mut h);
    click(&mut h, tr("Scene details"));
    seen(&mut h, "panel");
    click(&mut h, tr("Next scene"));
    click(&mut h, tr("Plotlines"));
    seen(&mut h, "plotlines");
    let mut h = look.open(sample::series(), View::Timeline, &[]);
    click(&mut h, tr("Next scene"));
    seen(&mut h, "series");
    let mut h = look.open(Book::default(), View::Timeline, &[]);
    seen(&mut h, "one");
}

#[test]
fn the_statuses_of_the_filter_are_in_the_order_of_the_work() {
    for language in [Language::EnglishUs, Language::Turkish, Language::German] {
        let look = Look { language, size: look::WIDE, theme: ThemeKind::Light, picture: false };
        let mut h = look.open(sample::book(), View::Board, &[]);
        click(&mut h, tr("Add a filter"));
        go_into(&mut h, tr("Status##of a scene"));
        let top = |s| h.get_by_role_and_label(Role::MenuItem, widgets::status_name(s)).rect().top();
        assert!(Status::ALL.map(top).is_sorted(), "{language:?}");
    }
}

#[test]
fn every_word_of_the_board_fits_in_every_language_1() {
    look::check(0, &["menu"], board);
}
#[test]
fn every_word_of_the_board_fits_in_every_language_2() {
    look::check(1, &["menu"], board);
}
#[test]
fn every_word_of_the_board_fits_in_every_language_3() {
    look::check(2, &["menu"], board);
}
#[test]
fn every_word_of_the_board_fits_in_every_language_4() {
    look::check(3, &["menu"], board);
}
#[test]
fn every_word_of_the_timeline_fits_in_every_language_1() {
    look::check(0, &["menu", "panel"], timeline);
}
#[test]
fn every_word_of_the_timeline_fits_in_every_language_2() {
    look::check(1, &["menu", "panel"], timeline);
}
#[test]
fn every_word_of_the_timeline_fits_in_every_language_3() {
    look::check(2, &["menu", "panel"], timeline);
}
#[test]
fn every_word_of_the_timeline_fits_in_every_language_4() {
    look::check(3, &["menu", "panel"], timeline);
}

/// `MENUS=de,ar cargo test -p storyloom --test board in_languages -- --ignored`, see [`look::pictures`].
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn board_in_languages() {
    look::pictures("board", board);
}
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn timeline_in_languages() {
    look::pictures("timeline", timeline);
}
