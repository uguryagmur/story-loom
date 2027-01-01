//! The water around the land, and names written on it.

use super::*;
use eframe::egui::accesskit::Toggled;
use egui_kittest::kittest::NodeT;
use loom_core::Water;

const OPEN: Pos2 = pos2(1100.0, 600.0);

fn twice(h: &mut Ui, at: Pos2) {
    for _ in 0..2 {
        mouse(h, at, true, Modifiers::NONE);
        mouse(h, at, false, Modifiers::NONE);
    }
    h.run_steps(6);
}
fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(2);
    h.key_press(Key::Enter);
    h.run_steps(8);
}
/// Opens the menu of the map and looks whether there is water.
fn is_wet(h: &mut Ui) -> bool {
    click(h, Role::Button, "Change this map");
    let on = h.get_by_label("Water around the land").accesskit_node().toggled();
    h.key_press(Key::Escape);
    h.run_steps(6);
    on == Some(Toggled::True)
}

#[test]
fn the_sea_comes_with_the_first_land_and_goes_with_it() {
    let mut h = desk();
    assert_eq!(map(&h).water, Water::AroundLand);
    put(&mut h, "Mountains 1", pos2(700.0, 300.0));
    assert!(!is_wet(&mut h), "only land is surrounded by a sea");
    put(&mut h, "Continents 1", pos2(800.0, 380.0));
    assert!(is_wet(&mut h));
    click(&mut h, Role::Button, "Undo");
    assert!(!is_wet(&mut h), "one step");
}

#[test]
fn the_sea_can_be_switched() {
    let mut h = desk();
    for (water, name) in [(Water::Everywhere, "on"), (Water::None, "off")] {
        click(&mut h, Role::Button, "Change this map");
        h.get_by_label("Water around the land").click();
        h.run_steps(8);
        assert_eq!(map(&h).water, water, "{name}");
    }
    put(&mut h, "Islands 1", pos2(800.0, 380.0));
    assert!(!is_wet(&mut h), "she said no");
    click(&mut h, Role::Button, "Undo");
    click(&mut h, Role::Button, "Undo");
    assert_eq!(map(&h).water, Water::Everywhere);
}

#[test]
fn a_double_click_on_the_water_writes_the_name_of_a_sea() {
    let mut h = desk();
    put(&mut h, "Islands 1", pos2(700.0, 300.0));
    twice(&mut h, OPEN);
    write(&mut h, "Ege Denizi");
    let sea = map(&h).pieces.last().unwrap().clone();
    assert_eq!((sea.name.as_str(), sea.drawing.as_str()), ("Ege Denizi", "label-1"));
    let label = "Names for seas and lands 1: Ege Denizi";
    assert!((rect(&h, Role::Image, label).center() - OPEN).length() < 4.0);
    // Its words can be taken hold of, not only the waves around them.
    drag(&mut h, OPEN, OPEN - vec2(100.0, 50.0));
    assert!(map(&h).pieces.last().unwrap().pos[0] < sea.pos[0] - 0.05);
    click(&mut h, Role::Button, "Undo");
    click(&mut h, Role::Button, "Undo");
    assert_eq!(only(&h).drawing, "island-1", "one step for the move and one for the name");
}

#[test]
fn a_name_without_letters_is_not_written() {
    let mut h = desk();
    twice(&mut h, OPEN);
    write(&mut h, " ");
    h.key_press(Key::Escape);
    h.run_steps(6);
    assert!(map(&h).pieces.is_empty());
}

#[test]
fn a_banner_asks_what_stands_on_it() {
    let mut h = desk();
    put(&mut h, "Banners and scrolls 2", pos2(800.0, 380.0));
    write(&mut h, "Salt");
    assert_eq!(only(&h).name, "Salt");
}
