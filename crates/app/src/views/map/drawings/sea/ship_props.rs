//! What the ships, the pirates and their treasures share: a hand that draws at any place, size and
//! turn, and things that come back often, like sails, waves, people and coins.

use super::edge;
use super::pen::{Pen, shade};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::TAU;

/// The outline of large shapes, and the one of small things.
pub const WIDE: f32 = 0.05;
pub const FINE: f32 = 0.028;

pub type Spot = (f32, f32);

/// What a person wears on the head.
#[derive(Clone, Copy)]
pub enum Hat {
    Scarf(Tone),
    Tricorn,
    Helmet,
    Hair,
}

/// Draws with the pen around its own origin; y grows downwards, and the sea is mostly at 0.
pub struct Hand<'a> {
    pub pen: &'a mut Pen,
    at: Pos2,
    size: f32,
    turn: f32,
    side: f32,
    bold: f32,
}

/// The side without sun, also of the tones that have no darker one of their own.
fn dark(color: Tone) -> Tone {
    match color {
        Tone::Coal => Tone::Ink,
        Tone::Wall => Tone::Sand,
        Tone::Wood => Tone::DarkEarth,
        Tone::Iron => Tone::Coal,
        other => shade(other),
    }
}

/// From one point to another in a bow, away from a third one if `deep` is above 0.
fn bow(a: Spot, b: Spot, from: Spot, deep: f32) -> Vec<Spot> {
    let (way, middle) = (vec2(b.0 - a.0, b.1 - a.1), vec2(a.0 + b.0, a.1 + b.1) / 2.0);
    let side = way.rot90();
    let out = if side.dot(middle - vec2(from.0, from.1)) > 0.0 { side } else { -side };
    (0..=8)
        .map(|i| i as f32 / 8.0)
        .map(|t| vec2(a.0, a.1) + way * t + out * (deep * 4.0 * t * (1.0 - t)))
        .map(|v| (v.x, v.y))
        .collect()
}

impl<'a> Hand<'a> {
    pub fn new(pen: &'a mut Pen) -> Self {
        Self { pen, at: Pos2::ZERO, size: 1.0, turn: 0.0, side: 1.0, bold: 1.0 }
    }
    /// The same hand at another place, smaller or larger, and turned clockwise.
    pub fn to(&mut self, x: f32, y: f32, size: f32, turn: f32) -> Hand<'_> {
        let at = self.spot((x, y));
        let (size, turn) = (self.size * size, self.turn + turn * self.side);
        Hand { at, size, turn, side: self.side, bold: self.bold, pen: self.pen }
    }
    /// Stronger outlines, for what is much wider than high and so gets small.
    pub fn bold(mut self, by: f32) -> Self {
        self.bold = by;
        self
    }
    /// From here on right is left.
    pub fn mirrored(mut self) -> Self {
        self.side = -self.side;
        self
    }
    fn spot(&self, (x, y): Spot) -> Pos2 {
        let (sin, cos) = self.turn.sin_cos();
        let v = vec2(x * self.side, y) * self.size;
        self.at + vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
    }
    fn spots(&self, way: &[Spot]) -> Vec<Pos2> {
        way.iter().map(|s| self.spot(*s)).collect()
    }
    /// Lines of small things are finer, but not as much as the things are smaller.
    fn thick(&self, width: f32) -> f32 {
        width * self.size.powf(0.75)
    }

    fn rim_width(&self, width: f32) -> f32 {
        self.thick(width) * self.bold
    }

    // --- shapes ------------------------------------------------------------------------

    /// Corners with an outline.
    pub fn poly(&mut self, edge: &[Spot], color: Tone) {
        let (edge, w) = (self.spots(edge), self.rim_width(WIDE));
        self.pen.shape(&edge, color, w);
    }
    /// Corners with a fine outline.
    pub fn bit(&mut self, edge: &[Spot], color: Tone) {
        let (edge, w) = (self.spots(edge), self.rim_width(FINE));
        self.pen.shape(&edge, color, w);
    }
    /// Corners without an outline.
    pub fn plain(&mut self, edge: &[Spot], color: Tone) {
        let edge = self.spots(edge);
        self.pen.area(&edge, color);
    }
    /// Only the outline, when something has been painted over it.
    pub fn rim(&mut self, edge: &[Spot]) {
        let (edge, w) = (self.spots(edge), self.rim_width(WIDE));
        self.pen.ring(&edge, w, Tone::Ink);
    }
    /// A round shape through these points with an outline.
    pub fn soft(&mut self, points: &[Spot], color: Tone) {
        let (edge, w) = (edge::closed(points), self.rim_width(WIDE));
        let edge: Vec<_> = edge.iter().map(|p| self.spot((p.x, p.y))).collect();
        self.pen.shape(&edge, color, w);
    }
    /// The same without an outline.
    pub fn smear(&mut self, points: &[Spot], color: Tone) {
        let edge: Vec<_> = edge::closed(points).iter().map(|p| self.spot((p.x, p.y))).collect();
        self.pen.area(&edge, color);
    }
    pub fn line(&mut self, way: &[Spot], width: f32, color: Tone) {
        let (way, w) = (self.spots(way), self.thick(width));
        self.pen.line(&way, w, color);
    }
    pub fn curve(&mut self, way: &[Spot], width: f32, color: Tone) {
        let (way, w) = (Pen::smooth(&self.spots(way)), self.thick(width));
        self.pen.line(&way, w, color);
    }
    /// A pole with an outline; `width` is that of its colour.
    pub fn bar(&mut self, from: Spot, to: Spot, width: f32, color: Tone) {
        let (a, b) = (self.spot(from), self.spot(to));
        let side = (b - a).normalized().rot90() * (width * self.size / 2.0);
        let w = self.rim_width(FINE);
        self.pen.shape(&[a + side, b + side, b - side, a - side], color, w);
    }
    /// A bent pole, a tail or a rope.
    pub fn hose(&mut self, way: &[Spot], width: f32, color: Tone) {
        let way = Pen::smooth(&self.spots(way));
        let (inner, rim) = (width * self.size, self.rim_width(FINE) * 2.0);
        self.pen.line(&way, inner + rim, Tone::Ink);
        self.pen.line(&way, inner, color);
    }
    pub fn oval(&mut self, x: f32, y: f32, r: Spot, color: Tone) {
        let w = self.rim_width(FINE);
        let edge = self.round(x, y, r);
        self.pen.shape(&edge, color, w);
    }
    pub fn disc(&mut self, x: f32, y: f32, r: f32, color: Tone) {
        self.oval(x, y, (r, r), color);
    }
    /// A round spot without an outline.
    pub fn dot(&mut self, x: f32, y: f32, r: f32, color: Tone) {
        let edge = self.round(x, y, (r, r));
        self.pen.area(&edge, color);
    }
    fn round(&self, x: f32, y: f32, r: Spot) -> Vec<Pos2> {
        let edge = Pen::oval(pos2(x, y), vec2(r.0, r.1));
        edge.iter().map(|p| self.spot((p.x, p.y))).collect()
    }
    pub fn block(&mut self, x: f32, y: f32, w: f32, h: f32, color: Tone) {
        self.bit(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], color);
    }
    pub fn patch(&mut self, x: f32, y: f32, w: f32, h: f32, color: Tone) {
        self.plain(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], color);
    }
    /// The same small square again and again, like windows and gun ports.
    pub fn row(&mut self, from: Spot, to: Spot, count: usize, size: f32, color: Tone) {
        for i in 0..count {
            let t = i as f32 / (count.max(2) - 1) as f32;
            let (x, y) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            self.patch(x - size / 2.0, y - size / 2.0, size, size, color);
        }
    }

    // --- nature ------------------------------------------------------------------------

    pub fn palm(&mut self, x: f32, y: f32, size: f32, lean: f32) {
        let at = self.spot((x, y));
        self.pen.palm(at, size * self.size, lean * self.side);
    }
    pub fn stone(&mut self, x: f32, y: f32, size: f32) {
        let at = self.spot((x, y));
        self.pen.stone(at, size * self.size, Tone::Rock);
    }
    /// The water in front of something: it hides what is below `y`.
    pub fn sea(&mut self, from: f32, to: f32, y: f32) {
        let middle = (from + to) / 2.0;
        let wave = |part: f32, y: f32| -> Vec<Spot> {
            (0..=40)
                .map(|i| middle + (i as f32 / 20.0 - 1.0) * (to - from) / 2.0 * part)
                .map(|x| (x, y + (x * 11.0).sin() * 0.035))
                .collect()
        };
        let (top, low) = (wave(1.0, y), wave(0.82, y + 0.17));
        let all: Vec<_> = top.iter().chain(low.iter().rev()).copied().collect();
        self.plain(&all, Tone::Sea);
        self.line(&top, 0.045, Tone::Deep);
        self.line(&low, 0.045, Tone::Deep);
    }
    /// Smoke or spray: balls that melt into one.
    pub fn cloud(&mut self, balls: &[(f32, f32, f32)], color: Tone) {
        let rim = self.rim_width(FINE) / self.size;
        for (x, y, r) in balls {
            self.dot(*x, *y, r + rim, Tone::Ink);
        }
        for (x, y, r) in balls {
            self.dot(*x, *y, *r, color);
        }
    }
    /// A fire that stands on its point.
    pub fn flame(&mut self, x: f32, y: f32, size: f32) {
        let mut h = self.to(x, y, size, 0.0);
        let edge = [
            (0.0, 0.0),
            (-0.3, -0.12),
            (-0.34, -0.42),
            (-0.2, -0.62),
            (-0.14, -0.5),
            (0.02, -1.0),
            (0.16, -0.62),
            (0.24, -0.7),
            (0.34, -0.38),
            (0.28, -0.1),
        ];
        h.poly(&edge, Tone::Lava);
        h.smear(&[(0.0, -0.05), (-0.18, -0.16), (-0.1, -0.38), (0.03, -0.58), (0.17, -0.3)], Tone::Gold);
    }

    // --- ships -------------------------------------------------------------------------

    pub fn mast(&mut self, x: f32, low: f32, top: f32) {
        self.bar((x, low), (x, top), 0.05, Tone::Wood);
    }
    pub fn pennant(&mut self, x: f32, y: f32, size: f32, color: Tone) {
        self.bit(&[(x, y), (x - size, y + size * 0.28), (x, y + size * 0.56)], color);
    }
    /// A full square sail under its yard; `w` is half of its width.
    pub fn sail(&mut self, x: f32, top: f32, low: f32, w: f32, color: Tone) {
        let middle = (top + low) / 2.0;
        let corner = [(x - w * 0.84, top), (x + w * 0.84, top), (x + w, low), (x - w, low)];
        let right = bow(corner[1], corner[2], (x, middle), 0.08);
        let foot = bow(corner[2], corner[3], (x, middle), -0.07);
        let left = bow(corner[3], corner[0], (x, middle), 0.08);
        let edge = [&right[..], &foot, &left].concat();
        self.plain(&edge, color);
        let inner = bow((x + w * 0.58, low - 0.05), (x + w * 0.46, top), (x, middle), 0.08);
        self.plain(&[&right[..], &inner].concat(), dark(color));
        self.rim(&edge);
        self.bar((x - w, top), (x + w, top), 0.035, Tone::Wood);
    }
    /// A three-cornered sail: the two ends of its yard, and the corner that the rope holds.
    pub fn lateen(&mut self, low: Spot, high: Spot, held: Spot, color: Tone) {
        let back = bow(high, held, low, 0.07);
        let foot = bow(held, low, high, -0.05);
        let edge = [&back[..], &foot].concat();
        self.plain(&edge, color);
        let inner = (held.0 + (low.0 - held.0) * 0.3, held.1 + (low.1 - held.1) * 0.3 - 0.05);
        self.plain(&[&back[..], &[inner]].concat(), dark(color));
        self.rim(&edge);
        self.bar(low, high, 0.035, Tone::Wood);
    }
    /// Oars from the side of a ship down into the water.
    pub fn oars(&mut self, from: Spot, to: f32, count: usize, long: f32) {
        for i in 0..count {
            let x = from.0 + (to - from.0) * i as f32 / (count - 1) as f32;
            let end = (x - long * 0.55, from.1 + long);
            self.bar((x, from.1), end, 0.035, Tone::Sand);
            self.bar((x - long * 0.38, from.1 + long * 0.69), end, 0.075, Tone::Sand);
        }
    }
    /// A sailing ship with two masts for scenes, its bow on the right; it needs water at 0.
    pub fn brig(&mut self, hull: Tone, cloth: Tone, flag: Tone) {
        self.bar((0.8, -0.45), (1.4, -0.85), 0.05, Tone::Wood);
        for (x, top) in [(-0.45, -2.0), (0.4, -1.85)] {
            self.mast(x, -0.3, top - 0.2);
            self.sail(x, top + 0.62, -0.62, 0.42, cloth);
            self.sail(x, top, top + 0.5, 0.31, cloth);
            self.pennant(x, top - 0.28, 0.32, flag);
        }
        let edge = [
            (-1.1, -0.85),
            (-0.62, -0.78),
            (-0.55, -0.46),
            (0.6, -0.42),
            (1.15, -0.6),
            (0.85, 0.12),
            (-0.9, 0.12),
        ];
        self.poly(&edge, hull);
        self.line(&[(-1.05, -0.45), (1.03, -0.3)], 0.06, Tone::Gold);
        self.row((-0.75, -0.2), (0.7, -0.14), 5, 0.13, Tone::Ink);
    }

    // --- people and things -------------------------------------------------------------

    /// A person who stands on a point, with two hands beside or above.
    pub fn person(&mut self, at: Spot, size: f32, coat: Tone, hat: Hat, hands: [Spot; 2]) {
        let mut h = self.to(at.0, at.1, size, 0.0);
        for s in [-1.0, 1.0] {
            h.bar((s * 0.1, 0.0), (s * 0.06, -0.42), 0.09, Tone::Coal);
        }
        h.bar((-0.11, -0.68), hands[0], 0.08, coat);
        h.bit(&[(-0.17, -0.34), (0.17, -0.34), (0.15, -0.74), (-0.15, -0.74)], coat);
        h.bar((0.11, -0.68), hands[1], 0.08, coat);
        for (x, y) in hands {
            h.dot(x, y, 0.055, Tone::Skin);
        }
        h.disc(0.0, -0.87, 0.13, Tone::Skin);
        match hat {
            Hat::Scarf(color) => {
                h.bit(&[(-0.14, -0.9), (-0.1, -1.02), (0.1, -1.02), (0.14, -0.9)], color);
                h.bit(&[(-0.13, -0.92), (-0.27, -0.86), (-0.22, -0.78)], color);
            }
            Hat::Tricorn => {
                h.bit(
                    &[(-0.26, -0.98), (-0.1, -1.0), (0.0, -1.16), (0.1, -1.0), (0.26, -0.98), (0.0, -0.9)],
                    Tone::Coal,
                );
            }
            Hat::Helmet => {
                h.bit(&[(-0.19, -0.88), (-0.12, -1.03), (0.12, -1.03), (0.19, -0.88)], Tone::DarkLeaf);
            }
            Hat::Hair => h.bit(&[(-0.14, -0.86), (-0.1, -1.03), (0.1, -1.03), (0.14, -0.9)], Tone::Ink),
        }
    }
    /// A skull that is 1 high; its middle is the origin.
    pub fn skull(&mut self, x: f32, y: f32, size: f32) {
        let mut h = self.to(x, y, size, 0.0);
        let edge = [
            (-0.42, -0.12),
            (-0.32, -0.42),
            (0.0, -0.55),
            (0.32, -0.42),
            (0.42, -0.12),
            (0.34, 0.14),
            (0.22, 0.22),
            (0.2, 0.44),
            (-0.2, 0.44),
            (-0.22, 0.22),
            (-0.34, 0.14),
        ];
        h.soft(&edge, Tone::Snow);
        for s in [-1.0, 1.0] {
            h.dot(s * 0.18, -0.06, 0.12, Tone::Ink);
            h.line(&[(s * 0.08, 0.28), (s * 0.08, 0.44)], 0.04, Tone::Ink);
        }
        h.plain(&[(0.0, 0.06), (0.07, 0.19), (-0.07, 0.19)], Tone::Ink);
    }
    /// Two crossed bones, 1 wide.
    pub fn bones(&mut self, x: f32, y: f32, size: f32) {
        for turn in [0.5, -0.5] {
            let mut h = self.to(x, y, size, turn);
            let ends = [(-0.5, -0.06), (-0.5, 0.06), (0.5, -0.06), (0.5, 0.06)];
            h.cloud(&ends.map(|(x, y)| (x, y, 0.075)), Tone::Snow);
            h.bar((-0.48, 0.0), (0.48, 0.0), 0.09, Tone::Snow);
            h.patch(-0.52, -0.045, 1.04, 0.09, Tone::Snow);
        }
    }
    /// A short curved sword from its handle at the origin up to its tip.
    pub fn cutlass(&mut self, x: f32, y: f32, size: f32, turn: f32) {
        let mut h = self.to(x, y, size, turn);
        let back = bow((-0.07, 0.0), (0.24, -1.3), (1.0, -0.5), 0.13);
        let front = bow((0.24, -1.3), (0.11, 0.0), (1.0, -0.5), 0.1);
        h.poly(&[&back[..], &front].concat(), Tone::Snow);
        let inner = bow((0.04, -0.04), (0.2, -1.2), (1.0, -0.5), 0.11);
        h.plain(&[&front[1..], &inner].concat(), Tone::Iron);
        h.bar((0.01, 0.0), (0.01, 0.3), 0.08, Tone::Wood);
        h.hose(&[(0.16, 0.0), (0.24, 0.16), (0.03, 0.32)], 0.04, Tone::Gold);
        h.bar((-0.2, 0.0), (0.2, 0.0), 0.07, Tone::Gold);
    }
    /// A heap of coins on the ground; `w` is half of its width.
    pub fn hoard(&mut self, x: f32, y: f32, w: f32, high: f32) {
        let hill = [
            (-1.0, 0.0),
            (-0.72, -0.38),
            (-0.35, -0.72),
            (0.0, -1.0),
            (0.4, -0.78),
            (0.72, -0.42),
            (1.0, 0.0),
        ];
        let hill = hill.map(|(a, b)| (x + a * w, y + b * high));
        self.poly(&hill, Tone::Gold);
        self.plain(&[hill[3], hill[4], hill[5], hill[6], (x + w * 0.45, y)], Tone::Autumn);
        self.rim(&hill);
        let r = 0.075;
        for row in 0..4 {
            let part = 1.0 - row as f32 / 4.0;
            let count = (w * part / r * 0.62) as usize + 1;
            for i in 0..count {
                let t = (i as f32 + 0.5) / count as f32 * 2.0 - 1.0;
                let up = high * (row as f32 * 0.24 + 0.08) * (1.0 - t.abs() * 0.25);
                self.oval(x + t * w * part * 0.86, y - up, (r, r * 0.66), Tone::Gold);
            }
        }
    }
    /// A chest 2 wide on the origin, with its lid open behind the gold, or closed.
    pub fn chest(&mut self, open: bool) {
        if open {
            let lid =
                [(-0.98, -0.8), (-1.08, -1.35), (-0.9, -1.72), (0.9, -1.72), (1.08, -1.35), (0.98, -0.8)];
            self.poly(&lid, Tone::DarkEarth);
            self.bit(&[(-0.84, -0.8), (-0.9, -1.3), (0.9, -1.3), (0.84, -0.8)], Tone::Ink);
            for x in [-0.66, 0.52] {
                self.block(x, -1.72, 0.14, 0.42, Tone::Gold);
            }
            self.hoard(0.0, -0.72, 0.88, 0.62);
        } else {
            let lid =
                [(-1.05, -0.78), (-1.05, -1.1), (-0.85, -1.38), (0.85, -1.38), (1.05, -1.1), (1.05, -0.78)];
            self.poly(&lid, Tone::Wood);
            self.line(&[(-1.0, -1.1), (1.0, -1.1)], 0.03, Tone::Ink);
            for x in [-0.72, 0.56] {
                self.block(x, -1.38, 0.16, 0.6, Tone::Gold);
            }
        }
        self.poly(&[(-1.0, -0.8), (1.0, -0.8), (0.94, 0.0), (-0.94, 0.0)], Tone::Wood);
        self.plain(&[(0.72, -0.77), (0.97, -0.77), (0.92, -0.03), (0.72, -0.03)], Tone::DarkEarth);
        self.line(&[(-0.96, -0.4), (0.96, -0.4)], 0.03, Tone::Ink);
        for x in [-0.72, 0.56] {
            self.block(x, -0.8, 0.16, 0.8, Tone::Gold);
        }
        self.block(-0.17, -0.92, 0.34, 0.4, Tone::Gold);
        self.dot(0.0, -0.76, 0.06, Tone::Ink);
        self.line(&[(0.0, -0.75), (0.0, -0.61)], 0.05, Tone::Ink);
    }
    /// A star of light on something that shines.
    pub fn glint(&mut self, x: f32, y: f32, size: f32) {
        let star: Vec<Spot> = (0..8)
            .map(|i| (i as f32 / 8.0 * TAU, if i % 2 == 0 { size } else { size * 0.22 }))
            .map(|(a, r)| (x + a.sin() * r, y - a.cos() * r))
            .collect();
        self.bit(&star, Tone::Snow);
    }
    /// Scatters nothing but light: a bundle of rays around a point.
    pub fn rays(&mut self, x: f32, y: f32, from: f32, to: f32, count: usize) {
        for i in 0..count {
            let a = (i as f32 / (count - 1) as f32 - 0.5) * 2.6;
            let v = Vec2::angled(a - TAU / 4.0);
            self.line(&[(x + v.x * from, y + v.y * from), (x + v.x * to, y + v.y * to)], 0.05, Tone::Gold);
        }
    }
}
