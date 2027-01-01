//! The water around the land of a map that is being drawn: it comes by itself with the first continent
//! or island, and no drawing of a sea is needed.

use super::{
    MapView,
    canvas::Look,
    drawings::{self, Spot},
};
use crate::{
    cx::Cx,
    theme::{Tone, mix, tone},
};
use eframe::egui::*;
use loom_core::{StoryMap, Water};

/// The water ends at the inner line of the frame on the sheet, as a part of its width.
const EDGE: f32 = 57.0 / 1800.0;
/// The paper shows through.
const STRENGTH: f32 = 0.66;

fn is_land(drawing: &str) -> bool {
    drawings::find(drawing).is_some_and(|(kind, _)| matches!(kind.name, "continent" | "island"))
}
/// Whether there is water wherever no land is.
pub fn is_wet(map: &StoryMap) -> bool {
    match map.water {
        Water::None => false,
        Water::AroundLand => map.pieces.iter().any(|p| is_land(&p.drawing)),
        Water::Everywhere => true,
    }
}

impl MapView {
    pub(super) fn sea(&self, ui: &Ui, cx: &Cx, map: &StoryMap, look: &Look) {
        // What was let go in this frame is in the book already.
        let wet = is_wet(cx.book.maps.iter().find(|m| m.id == map.id).unwrap_or(map));
        let part = ui.ctx().animate_bool_with_time(Id::unique(("map-sea", map.id)), wet, 0.25);
        if part == 0.0 {
            return;
        }
        let rect = look.picture.shrink(look.picture.width() * EDGE);
        let night = cx.theme.dark().then_some(cx.theme.bg);
        let water = night.map_or(tone(Tone::Sea), |bg| mix(tone(Tone::Sea), bg, 0.16));
        ui.painter().rect_filled(rect, 0, water.gamma_multiply(STRENGTH * part));
        let waves = drawings::waves();
        // They fill a map of any shape.
        let width = (rect.width() * 0.96).max(rect.height() * 0.94 / waves.high);
        let spot = Spot { at: rect.center(), width, turn: 0.0, flip: false };
        let mut mesh = Mesh::default();
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        drawings::add(&mut mesh, &painter, &waves, &spot, night, 0.7 * part);
        painter.add(mesh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{AssetId, MapId, Piece, PieceId};

    #[test]
    fn the_sea_comes_with_the_land() {
        let mut map = StoryMap::new(MapId(1), "", AssetId(1));
        let put = |map: &mut StoryMap, name: &str| {
            map.pieces.push(Piece::new(PieceId(1), name, [0.5; 2], 0.2));
        };
        map.water = Water::AroundLand;
        for name in ["mountain-1", "moon-1", "lake-2"] {
            put(&mut map, name);
        }
        assert!(!is_wet(&map));
        put(&mut map, "island-4");
        assert!(is_wet(&map));
        map.water = Water::None;
        assert!(!is_wet(&map), "on a picture of her own, or where she does not want it");
        map.pieces.clear();
        map.water = Water::Everywhere;
        assert!(is_wet(&map));
    }
}
