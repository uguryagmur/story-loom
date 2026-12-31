//! The people of a scene on their way to the next stop.

use super::{camera::Share, path::Leg};
use crate::{cx::Cx, playback::PACE, theme::Theme, widgets};
use eframe::egui::*;
use loom_core::{Book, Node, SheetId, lang};

/// Radius of a portrait, and how far the next one is moved to the right.
const FACE: f32 = 14.0;
const STEP: f32 = 25.0;
const FACES: usize = 4;

/// Where a journey is at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Walk {
    /// The last stop so far, as a place in the order.
    pub stop: Option<usize>,
    /// The way to the next scene if that is somewhere else.
    pub leg: Option<Leg>,
}
impl Walk {
    pub fn at(stops: &[usize], at: &[Option<Share>], now: usize) -> Self {
        let next = stops.partition_point(|i| *i <= now);
        let stop = next.checked_sub(1).map(|i| stops[i]);
        let leg = stop.zip(stops.get(next)).filter(|(_, n)| **n == now + 1).and_then(|(s, n)| {
            let (from, to) = (at[s]?, at[*n]?);
            (from != to).then_some(Leg { until: *n, from, to })
        });
        Self { stop, leg }
    }
}

/// How much of the way to the next stop is done, `seconds` after the scene came on.
/// The people stay a little before they leave.
pub fn progress(seconds: f64) -> f32 {
    let t = ((seconds / PACE - 0.35) / 0.65).clamp(0.0, 1.0) as f32;
    t * t * (3.0 - 2.0 * t)
}

/// Who is in a scene, the one who tells it first.
pub fn people(book: &Book, scene: &Node) -> Vec<SheetId> {
    let others = scene.characters.iter().filter(|c| Some(**c) != scene.pov);
    scene.pov.iter().chain(others).copied().filter(|id| book.sheets.contains_key(id)).collect()
}

fn initials(book: &Book, id: SheetId) -> String {
    let name = book.sheets.get(&id).map_or("", |s| &s.name);
    let first = |w: Option<&str>| w.and_then(|w| w.chars().next()).map(String::from).unwrap_or_default();
    let mut words = name.split_whitespace();
    let (a, b) = (first(words.next()), first(words.next_back()));
    lang::upper(book.language, &(a + &b))
}

/// Where [`marker`] will be when it points at `tip`.
pub fn marker_rect(tip: Pos2, people: usize) -> Rect {
    let faces = if people > FACES { FACES + 1 } else { people.max(1) };
    let size = vec2(FACE * 2.0 + STEP * (faces - 1) as f32 + 8.0, FACE * 2.0 + 8.0);
    Rect::from_center_size(tip + vec2(0.0, 9.0 + size.y / 2.0), size)
}

/// A small flag below `tip` with the portraits or initials of `people`.
pub fn marker(ui: &Ui, cx: &mut Cx, ink: &Theme, tip: Pos2, people: &[SheetId]) {
    if people.is_empty() {
        return;
    }
    let rect = marker_rect(tip, people.len());
    let round = CornerRadius::same((rect.height() / 2.0) as u8);
    let p = ui.painter();
    let edge = Stroke::new(1.2, ink.ink.gamma_multiply(0.55));
    p.add(ink.shadow(12).as_shape(rect, round));
    p.rect(rect, round, ink.page, edge, StrokeKind::Outside);
    let base = rect.top() + 0.6;
    let corners = vec![pos2(tip.x - 6.0, base), tip + vec2(0.0, 2.0), pos2(tip.x + 6.0, base)];
    p.add(Shape::convex_polygon(corners.clone(), ink.page, Stroke::NONE));
    p.line(corners, edge);

    let first = rect.left() + 4.0 + FACE;
    let shown = if people.len() > FACES { &people[..FACES] } else { people };
    if people.len() > shown.len() {
        let at = pos2(first + STEP * FACES as f32, rect.center().y);
        p.circle(at, FACE, ink.hover, Stroke::new(2.0, ink.page));
        let more = format!("+{}", people.len() - shown.len());
        let more = widgets::line(ui, widgets::text(more, 11.0, 600.0, ink.text), 40.0);
        p.galley(at - more.size() / 2.0 + vec2(1.0, 0.0), more, ink.text);
    }
    for (i, id) in shown.iter().enumerate().rev() {
        face(ui, cx, ink, pos2(first + STEP * i as f32, rect.center().y), *id);
    }
}

fn face(ui: &Ui, cx: &mut Cx, ink: &Theme, at: Pos2, id: SheetId) {
    let Some(sheet) = cx.book.sheets.get(&id).cloned() else { return };
    let color = ink.tint(sheet.color);
    let p = ui.painter();
    p.circle(at, FACE, color, Stroke::new(2.0, ink.page));
    let side = (FACE * 4.0 * ui.ctx().pixels_per_point()) as u32;
    if let Some(picture) = sheet.image.and_then(|i| cx.images.get(ui.ctx(), cx.book, i, side)) {
        // The middle of the picture, cut to a circle.
        let size = picture.resolution_vec2();
        let part = Vec2::splat(size.min_elem()) / size;
        let uv = Rect::from_center_size(pos2(0.5, 0.5), part);
        let rect = Rect::from_center_size(at, Vec2::splat(FACE * 2.0 - 3.0));
        Image::new(&picture).uv(uv).corner_radius(FACE as u8).paint_at(ui, rect);
        return;
    }
    let text = widgets::line(ui, widgets::text(initials(cx.book, id), 11.0, 650.0, ink.page), 40.0);
    p.galley(at - text.size() / 2.0, text, ink.page);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;

    #[test]
    fn a_walk_stays_until_the_next_scene_is_elsewhere() {
        let (a, b) = ([0.1; 2], [0.8; 2]);
        let at = [Some(a), Some(a), None, Some(b)];
        let stops = [0, 1, 3];
        assert_eq!(Walk::at(&stops, &at, 0), Walk { stop: Some(0), leg: None });
        assert_eq!(Walk::at(&stops, &at, 1), Walk { stop: Some(1), leg: None }, "the next scene is nowhere");
        let leg = Leg { until: 3, from: a, to: b };
        assert_eq!(Walk::at(&stops, &at, 2), Walk { stop: Some(1), leg: Some(leg) });
        assert_eq!(Walk::at(&stops, &at, 3), Walk { stop: Some(3), leg: None });
        assert_eq!(Walk::at(&[3], &at, 1), Walk::default());
    }

    #[test]
    fn people_wait_and_then_arrive_in_time() {
        assert_eq!((progress(0.0), progress(PACE * 0.3), progress(PACE)), (0.0, 0.0, 1.0));
        assert!(progress(PACE * 0.6) > 0.1);
    }

    #[test]
    fn initials_of_all_kinds_of_names() {
        let mut b = sample::book();
        b.language = loom_core::Language::Turkish;
        let mut of = |name: &str| {
            let id = b.add_sheet(loom_core::SheetKind::Character, name);
            initials(&b, id)
        };
        assert_eq!(["ışıl can deniz", "ilyas", "", " Dr  Holt"].map(&mut of), ["ID", "İ", "", "DH"]);
    }
}
