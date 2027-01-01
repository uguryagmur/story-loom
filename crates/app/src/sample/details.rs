//! What a first tour would otherwise find empty: the map, the pages of people and places.

use crate::views::map::chart;
use loom_core::*;

/// The chart with a pin for everything given; `pos` is its place on the picture, 0..1.
pub fn add_map(b: &mut Book, name: &str, pins: &[(PinTarget, [f32; 2])]) {
    let image = b.add_asset(name, "image/jpeg", chart::jpeg());
    let pins = pins.iter().map(|(target, pos)| Pin { id: b.new_id(), target: *target, pos: *pos }).collect();
    let id = b.new_id();
    b.maps.push(StoryMap { id, name: name.into(), image, pins, pieces: vec![], water: Default::default() });
}

/// Fills the page of a person, a place or a note.
pub fn describe(b: &mut Book, id: SheetId, tagline: &str, fields: &[(&str, &str)], notes: &str) {
    let sheet = b.sheet_mut(id).expect("just added");
    if !tagline.is_empty() {
        sheet.tagline = tagline.into();
    }
    sheet.fields.extend(fields.iter().map(|(n, v)| Field { name: (*n).into(), value: (*v).into() }));
    sheet.notes = notes.into();
}
