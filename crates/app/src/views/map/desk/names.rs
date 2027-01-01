//! The names of drawings, written on the map.

use super::spot;
use crate::{
    theme::serif_italic,
    views::map::{
        MapView,
        camera::on_screen,
        canvas::Look,
        drawings::{self, Art, Spot},
        layout::Ink,
    },
    widgets,
};
use eframe::egui::{emath::Rot2, *};
use loom_core::Piece;

/// A smaller drawing has no room for a name.
const LEAST: f32 = 24.0;
/// The free field of a banner, as parts of its width.
const FIELD: Vec2 = vec2(0.56, 0.13);

/// The size of the letters for a drawing so many points long.
fn letters(long: f32) -> f32 {
    (9.0 + long * 0.035).clamp(11.0, 22.0).round()
}

impl MapView {
    /// Whether the name is to be written: not if a place with the same name is pinned here.
    pub(super) fn writes_name(&self, piece: &Piece, look: &Look) -> bool {
        if piece.name.is_empty() {
            return false;
        }
        let Some(pins) = self.stage.twins.get(&piece.id) else { return true };
        let Some(art) = drawings::of(piece) else { return true };
        let bounds = spot(look.picture, piece).bounds(&art).expand(4.0);
        !pins.iter().any(|i| {
            self.stage.places.get(*i).is_some_and(|(_, at)| bounds.contains(on_screen(look.picture, *at)))
        })
    }
}

pub fn write(ink: &mut Ink, ui: &Ui, look: &Look, piece: &Piece, strength: f32) {
    let Some(((kind, _), art)) = drawings::find(&piece.drawing).zip(drawings::of(piece)) else { return };
    let spot = spot(look.picture, piece);
    let long = spot.width * art.high.max(1.0);
    let bounds = spot.bounds(&art);
    if long < LEAST || !ui.clip_rect().intersects(bounds.expand(140.0)) {
        return;
    }
    let first = ink.letters.len();
    if kind.writing {
        ink.letters.extend(inscription(ui, &piece.name, &spot, piece.turn, look.ink.ink));
    } else {
        let size = letters(long);
        let inside = kind.level <= 2;
        let mut text = widgets::title(&piece.name, size, look.ink.ink);
        if inside {
            text = text.font(FontId::new(size, serif_italic()));
        }
        let galley = widgets::line(ui, text, 280.0);
        let (half, high) = (galley.size().x / 2.0, galley.size().y);
        let at = if inside {
            spot.at - vec2(half, high / 2.0)
        } else {
            below(piece, &spot, &art, bounds) + vec2(-half, 1.0)
        };
        ink.write(&look.ink, at, galley, 1.0);
    }
    if strength < 1.0 {
        for shape in &mut ink.letters[first..] {
            if let Shape::Text(text) = shape {
                text.opacity_factor = strength;
            }
        }
    }
}

/// A banner that is narrower has no room for letters.
const LEAST_BANNER: f32 = 50.0;

/// The middle of the lower edge. The name of a way stands at the middle of its line: below all of a
/// long road it would be far from it.
fn below(piece: &Piece, spot: &Spot, art: &Art, bounds: Rect) -> Pos2 {
    let line = drawings::ways::soft(&piece.way);
    match line.get(line.len() / 2) {
        Some(middle) => spot.to_screen(*middle) + vec2(0.0, 5.0),
        None if art.high > 0.0 => bounds.center_bottom(),
        None => spot.at,
    }
}

/// Writing in the field of a banner, turned like it, as large as fits. A very long name is wider
/// than the field rather than too small to read.
fn inscription(ui: &Ui, name: &str, spot: &Spot, turn: f32, color: Color32) -> Option<Shape> {
    if spot.width < LEAST_BANNER {
        return None;
    }
    let room = FIELD * spot.width;
    let set = |size: f32| widgets::line(ui, widgets::title(name, size, color), f32::INFINITY);
    let probe = set(20.0).size();
    let size = (20.0 * (room.x / probe.x.max(1.0)).min(room.y / probe.y)).floor().max(6.0);
    let galley = set(size);
    // Letters are never mirrored, so they turn the way the author sees.
    let angle = turn.to_radians();
    let middle = Rot2::from_angle(angle) * (galley.size() / 2.0);
    Some(epaint::TextShape::new(spot.at - middle, galley, color).with_angle(angle).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_writing_of_a_banner_fits_into_its_field() {
        let ctx = Context::default();
        crate::theme::install_fonts(&ctx);
        for (name, turn) in [("Kızılada", 0.0), ("The long way home to the sea", 0.0), ("Ş", 90.0)] {
            let mut out = ctx.run_ui(RawInput::default(), |ui| {
                let spot = Spot { at: pos2(300.0, 200.0), width: 400.0, turn, flip: false };
                let shape = inscription(ui, name, &spot, turn, Color32::BLACK).unwrap();
                let all = shape.visual_bounding_rect();
                assert!((all.center() - spot.at).length() < 12.0, "{name}: {all:?}");
                let room = if turn == 0.0 { FIELD } else { FIELD.yx() } * 400.0;
                assert!(all.width() <= room.x + 2.0 && all.height() <= room.y + 2.0, "{name}: {all:?}");
                let long = if turn == 0.0 { all.size() } else { all.size().yx() } / (FIELD * 400.0);
                assert!(long.x > 0.8 || long.y > 0.4, "as large as fits: {all:?}");
                let tiny = Spot { width: 30.0, ..spot };
                assert!(inscription(ui, "The long way home", &tiny, turn, Color32::BLACK).is_none());
            });
            out.textures_delta.clear();
        }
    }

    #[test]
    fn letters_grow_a_little_with_the_drawing() {
        assert_eq!([30.0, 200.0, 2000.0].map(letters), [11.0, 16.0, 22.0]);
    }
}
