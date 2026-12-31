//! The lines of cause and effect.

use super::grid::Grid;
use eframe::egui::*;

const STEPS: usize = 24;
/// From this column width on there is room for lines between the cards.
const ROOM: f32 = 46.0;
/// How round the corners are.
const ROUND: f32 = 9.0;

/// The way from one card to another, as points, and the direction from which it arrives.
#[derive(Clone, Debug)]
pub struct Way(Vec<Pos2>, Vec2);

impl Way {
    /// Never over a card: along the edge between two lanes, and up and down between two scenes.
    /// `aside` keeps lines apart that share such an edge. From far away it is a calm S.
    pub fn between(grid: &Grid, from: Rect, to: Rect, aside: f32) -> Self {
        let forward = to.center().x >= from.center().x;
        let side = if forward { 1.0 } else { -1.0 };
        let ends = |a: Rect, b: Rect| if forward { (a.right(), b.left()) } else { (a.left(), b.right()) };
        let (start, end) = ends(from, to);
        if grid.scale < ROOM {
            let (a, b) = (pos2(start, from.center().y), pos2(end, to.center().y));
            let apart = (b.x - a.x).abs();
            let mut bend = vec2((apart * 0.45).clamp(grid.scale * 0.12, 140.0) * side, 0.0);
            if (a.y - b.y).abs() < 1.0 && apart > grid.scale * 0.5 {
                // An arch over the cards of the same lane, but not into the header.
                let rise = (grid.row * 0.6 + apart * 0.04).min(grid.row * 1.2);
                bend.y = -rise.min((a.y - grid.top() - 3.0) / 0.75).max(4.0);
            }
            return Self::bent([a, a + bend, b + vec2(-bend.x, bend.y), b]);
        }
        let edge = |y: f32| y + aside;
        if (to.center().y - from.center().y).abs() < 1.0 {
            let inset = (from.width() * 0.22).min(26.0) * side;
            let (a, b) = (pos2(start - inset, from.top()), pos2(end + inset, to.top()));
            let y = edge(from.center().y - grid.row / 2.0);
            return Self::cornered(&[a, pos2(a.x, y), pos2(b.x, y), b]);
        }
        let (a, b) = (pos2(start, from.center().y), pos2(end, to.center().y));
        // The middle of the gap beside each card.
        let gap = (grid.scale - from.width()) / 2.0 * side + aside * 0.5;
        let (out, back) = (a.x + gap, b.x - gap);
        let below = b.y > a.y;
        let y = edge(b.y + if below { -grid.row / 2.0 } else { grid.row / 2.0 });
        Self::cornered(&[a, pos2(out, a.y), pos2(out, y), pos2(back, y), pos2(back, b.y), b])
    }
    /// From a card to the mouse.
    pub fn loose(from: Pos2, to: Pos2) -> Self {
        let bend = vec2(((to.x - from.x).abs() * 0.45).clamp(8.0, 140.0), 0.0);
        Self::bent([from, from + bend, to - bend, to])
    }

    fn bent(points: [Pos2; 4]) -> Self {
        let [a, b, c, d] = points.map(Pos2::to_vec2);
        let at = |t: f32| {
            let u = 1.0 - t;
            (a * u * u * u + b * 3.0 * u * u * t + c * 3.0 * u * t * t + d * t * t * t).to_pos2()
        };
        let points: Vec<_> = (0..=STEPS).map(|i| at(i as f32 / STEPS as f32)).collect();
        let back = (points[STEPS - 3] - points[STEPS]).normalized();
        Self(points, back)
    }
    fn cornered(points: &[Pos2]) -> Self {
        let mut out = vec![points[0]];
        for w in points.windows(3) {
            let (before, after) = (w[0] - w[1], w[2] - w[1]);
            let round = ROUND.min(before.length() / 2.0).min(after.length() / 2.0);
            let (from, to) = (w[1] + before.normalized() * round, w[1] + after.normalized() * round);
            out.extend((0..=4).map(|i| i as f32 / 4.0).map(|t| from.lerp(w[1], t).lerp(w[1].lerp(to, t), t)));
        }
        let (corner, end) = (points[points.len() - 2], points[points.len() - 1]);
        out.push(end);
        Self(out, (corner - end).normalized())
    }

    /// The best spots for a word: along the longest level stretch, the middle first.
    pub fn spots(&self) -> [Pos2; 5] {
        let level = |w: &&[Pos2]| (w[0].y - w[1].y).abs() < 0.5;
        let long = |w: &&[Pos2]| w[0].distance(w[1]);
        let longest = self.0.windows(2).filter(level).max_by(|a, b| long(a).total_cmp(&long(b)));
        let all = self.0.len();
        let (a, b) = longest.map_or((self.0[all / 3], self.0[all * 2 / 3]), |w| (w[0], w[1]));
        [0.5, 0.35, 0.65, 0.2, 0.8].map(|t| a.lerp(b, t))
    }
    pub fn distance(&self, p: Pos2) -> f32 {
        if Rect::from_points(&self.0).distance_to_pos(p) > 12.0 {
            return f32::INFINITY;
        }
        self.0.windows(2).map(|w| distance_to_segment(p, w[0], w[1])).fold(f32::INFINITY, f32::min)
    }

    pub fn paint(&self, painter: &Painter, color: Color32, width: f32, arrow: f32) {
        let mut points = self.0.clone();
        let (Some(tip), true) = (points.pop(), points.len() > 1) else { return };
        // The line ends inside the arrow, not at its tip.
        while points.len() > 1 && points[points.len() - 1].distance(tip) < arrow * 0.8 {
            points.pop();
        }
        let back = self.1;
        points.push(tip + back * arrow * 0.8);
        painter.line(points, Stroke::new(width, color));
        let (foot, side) = (tip + back * arrow * 1.3, back.rot90() * arrow * 0.6);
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
    fn lines_run_from_card_to_card_and_never_over_another() {
        let area = Rect::from_min_size(Pos2::ZERO, vec2(1600.0, 700.0));
        for scale in [60.0, 140.0, 220.0] {
            let g = Grid::new(area, Camera { scale, ..Camera::default() }, 8, 4);
            let cards: Vec<Rect> = (0..32).map(|i| g.card(((i % 8) as f32, (i / 8) as f32))).collect();
            for (i, from) in cards.iter().enumerate() {
                for (j, to) in cards.iter().enumerate().filter(|(j, _)| j % 8 != i % 8) {
                    for aside in [-3.0, 0.0, 3.0] {
                        let way = Way::between(&g, *from, *to, aside);
                        let (first, last) = (way.0[0], way.0[way.0.len() - 1]);
                        assert!(from.expand(0.5).contains(first) && to.expand(0.5).contains(last));
                        for w in way.0.windows(2) {
                            let middle = w[0].lerp(w[1], 0.5);
                            let over = cards.iter().position(|c| c.shrink(0.6).contains(middle));
                            assert_eq!(over, None, "{i} to {j} at {scale}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_line_is_found_by_the_mouse() {
        let area = Rect::from_min_size(Pos2::ZERO, vec2(1000.0, 600.0));
        for scale in [20.0, 140.0] {
            let g = Grid::new(area, Camera { scale, ..Camera::default() }, 8, 4);
            let way = Way::between(&g, g.card((0.0, 1.0)), g.card((4.0, 1.0)), 0.0);
            let middle = way.spots()[0];
            assert!(way.distance(middle) < 1.0 && way.distance(middle + vec2(0.0, 40.0)) > 6.0);
        }
    }
}
