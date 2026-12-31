//! The curves of cause and effect.

use super::grid::Grid;
use eframe::egui::*;

const STEPS: usize = 24;

/// A cubic curve from one card to another.
#[derive(Clone, Copy, Debug)]
pub struct Curve(pub [Pos2; 4]);

impl Curve {
    /// Runs through the gaps between cards: straight on to a neighbour, in an arch over
    /// cards of the same lane, and in a calm S to another lane.
    pub fn between(grid: &Grid, from: Rect, to: Rect) -> Self {
        let forward = to.center().x >= from.center().x;
        let side = if forward { 1.0 } else { -1.0 };
        let apart = (to.center().x - from.center().x).abs();
        let same_lane = (to.center().y - from.center().y).abs() < 1.0;
        if same_lane && apart > grid.scale * 1.5 {
            let inset = (from.width() * 0.25).min(16.0) * side;
            let (start, end) = if forward { (from.right(), to.left()) } else { (from.left(), to.right()) };
            let (a, b) = (pos2(start - inset, from.top()), pos2(end + inset, to.top()));
            let rise = (grid.row * 0.28 + apart * 0.03).min(grid.row * 0.6);
            // Not into the header above the first lane.
            let rise = rise.min((from.top() - grid.top() - 3.0) / 0.75).max(6.0);
            let lean = (apart * 0.2).min(60.0) * side;
            return Self([a, a + vec2(lean, -rise), b + vec2(-lean, -rise), b]);
        }
        let (a, b) = if forward {
            (from.right_center(), to.left_center())
        } else {
            (from.left_center(), to.right_center())
        };
        let bend = ((b.x - a.x).abs() * 0.45).clamp(grid.scale * 0.12, 140.0) * side;
        Self([a, a + vec2(bend, 0.0), b - vec2(bend, 0.0), b])
    }
    /// From a card to the mouse.
    pub fn loose(from: Pos2, to: Pos2) -> Self {
        let bend = vec2(((to.x - from.x).abs() * 0.45).clamp(8.0, 140.0), 0.0);
        Self([from, from + bend, to - bend, to])
    }

    pub fn at(&self, t: f32) -> Pos2 {
        let [a, b, c, d] = self.0.map(Pos2::to_vec2);
        let u = 1.0 - t;
        (a * u * u * u + b * 3.0 * u * u * t + c * 3.0 * u * t * t + d * t * t * t).to_pos2()
    }
    pub fn distance(&self, p: Pos2) -> f32 {
        let bounds = Rect::from_points(&self.0);
        if bounds.distance_to_pos(p) > 12.0 {
            return f32::INFINITY;
        }
        let points = (0..=STEPS).map(|i| self.at(i as f32 / STEPS as f32));
        let mut least = f32::INFINITY;
        let mut last = self.0[0];
        for next in points {
            least = least.min(distance_to_segment(p, last, next));
            last = next;
        }
        least
    }

    pub fn paint(&self, painter: &Painter, color: Color32, width: f32, arrow: f32) {
        let mut points = self.0;
        // The line ends inside the arrow, not at its tip.
        let back = (self.at(0.9) - points[3]).normalized();
        points[3] += back * arrow * 0.8;
        points[2] += back * arrow * 0.8;
        let line = epaint::CubicBezierShape::from_points_stroke(
            points,
            false,
            Color32::TRANSPARENT,
            Stroke::new(width, color),
        );
        painter.add(line);
        let (tip, side) = (self.0[3], back.rot90() * arrow * 0.6);
        let foot = tip + back * arrow * 1.3;
        painter.add(Shape::convex_polygon(vec![tip, foot + side, foot - side], color, Stroke::NONE));
    }
}

fn distance_to_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let along = b - a;
    let t = ((p - a).dot(along) / along.length_sq().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + along * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::timeline::grid::Camera;

    #[test]
    fn curves_start_and_end_at_their_cards() {
        let area = Rect::from_min_size(Pos2::ZERO, vec2(1000.0, 600.0));
        let g = Grid::new(area, Camera::default(), 8, 4);
        let card = |c: f32, l: f32| g.card((c, l));
        for (from, to) in [
            ((0.0, 0.0), (1.0, 0.0)),
            ((0.0, 1.0), (4.0, 1.0)),
            ((5.0, 2.0), (1.0, 2.0)),
            ((4.0, 3.0), (2.0, 0.0)),
        ] {
            let (from, to) = (card(from.0, from.1), card(to.0, to.1));
            let c = Curve::between(&g, from, to);
            assert!(from.expand(0.5).contains(c.0[0]) && to.expand(0.5).contains(c.0[3]), "{c:?}");
            assert!(c.distance(c.at(0.4)) < 1.0);
            assert!(c.distance(c.at(0.4) + vec2(0.0, 40.0)) > 6.0);
        }
    }
}
