//! What the drawings of the modern world share: a brush with its own place and size, and the things
//! that come back often, such as wheels, windows, smoke and people.

use super::edge;
use super::pen::{Pen, shade};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, vec2};
use std::f32::consts::{PI, TAU};

/// A point from the brush's own origin; up is positive.
pub type At = (f32, f32);

/// The colour of a side without sun, also for what only the modern world has.
pub fn dark(color: Tone) -> Tone {
    match color {
        Tone::Wall | Tone::Smoke => Tone::Rock,
        Tone::Iron | Tone::Wood => Tone::Coal,
        Tone::Coal => Tone::Ink,
        Tone::Ice | Tone::Shallow => Tone::Sea,
        Tone::Sea => Tone::Deep,
        Tone::Deep => Tone::Blue,
        Tone::Marsh => Tone::DarkLeaf,
        Tone::Lava => Tone::Roof,
        other => shade(other),
    }
}

pub struct Brush<'a> {
    pub pen: &'a mut Pen,
    at: Pos2,
    right: Vec2,
    up: Vec2,
    /// How wide an outline is.
    ink: f32,
}

impl<'a> Brush<'a> {
    pub fn new(pen: &'a mut Pen, ink: f32) -> Self {
        Self { pen, at: Pos2::ZERO, right: vec2(1.0, 0.0), up: vec2(0.0, -1.0), ink }
    }
    /// A brush for something inside the drawing, with its own origin and size.
    pub fn put(&mut self, x: f32, y: f32, size: f32) -> Brush<'_> {
        self.turned(x, y, size, 0.0)
    }
    /// The same, turned to the left by this angle.
    pub fn turned(&mut self, x: f32, y: f32, size: f32, angle: f32) -> Brush<'_> {
        let (sin, cos) = angle.sin_cos();
        Brush {
            at: self.to((x, y)),
            right: (self.right * cos + self.up * sin) * size,
            up: (self.up * cos - self.right * sin) * size,
            ink: self.ink * size.sqrt(),
            pen: &mut *self.pen,
        }
    }
    fn to(&self, (x, y): At) -> Pos2 {
        self.at + self.right * x + self.up * y
    }
    fn way(&self, points: &[At]) -> Vec<Pos2> {
        points.iter().map(|p| self.to(*p)).collect()
    }

    // --- areas and lines ----------------------------------------------------------------

    /// An area with an outline.
    pub fn shape(&mut self, points: &[At], color: Tone) {
        let edge = self.way(points);
        self.pen.shape(&edge, color, self.ink);
    }
    /// An area without an outline.
    pub fn flat(&mut self, points: &[At], color: Tone) {
        let edge = self.way(points);
        self.pen.area(&edge, color);
    }
    /// A round shape through these points, with an outline.
    pub fn soft(&mut self, points: &[At], color: Tone) {
        let edge = self.way(&round(points));
        self.pen.shape(&edge, color, self.ink);
    }
    /// A round shape without an outline.
    pub fn soft_flat(&mut self, points: &[At], color: Tone) {
        let edge = self.way(&round(points));
        self.pen.area(&edge, color);
    }
    /// A line; `width` 1 is as wide as an outline.
    pub fn line(&mut self, points: &[At], width: f32, color: Tone) {
        let way = self.way(points);
        self.pen.line(&way, self.ink * width, color);
    }
    pub fn curve(&mut self, points: &[At], width: f32, color: Tone) {
        let way = Pen::smooth(&self.way(points));
        self.pen.line(&way, self.ink * width, color);
    }
    /// A beam, pipe or barrel: `width` is its own, without the outline.
    pub fn bar(&mut self, points: &[At], width: f32, color: Tone) {
        let way = self.way(points);
        let wide = width * self.up.length();
        let mut under = way.clone();
        if let [a, b, ..] = way[..] {
            under[0] = a + (a - b).normalized() * self.ink;
        }
        if let [.., a, b] = way[..] {
            under[way.len() - 1] = b + (b - a).normalized() * self.ink;
        }
        self.pen.line(&under, wide + 2.0 * self.ink, Tone::Ink);
        self.pen.line(&way, wide, color);
    }
    /// A box with an outline; `x`, `y` is its lower left corner.
    pub fn plate(&mut self, x: f32, y: f32, w: f32, h: f32, color: Tone) {
        self.shape(&corners(x, y, w, h), color);
    }
    /// A box without an outline.
    pub fn patch(&mut self, x: f32, y: f32, w: f32, h: f32, color: Tone) {
        self.flat(&corners(x, y, w, h), color);
    }
    /// A wall with its right part in the shade.
    pub fn block(&mut self, x: f32, y: f32, w: f32, h: f32, color: Tone) {
        let edge = self.way(&corners(x, y, w, h));
        self.pen.under(&edge, color);
        self.patch(x + w * 0.74, y, w * 0.26, h, dark(color));
        self.pen.ring(&edge, self.ink, Tone::Ink);
    }
    pub fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, color: Tone) {
        self.shape(&arc((x, y), rx, ry, 0.0, TAU, 24), color);
    }
    pub fn disc(&mut self, x: f32, y: f32, r: f32, color: Tone) {
        self.oval(x, y, r, r, color);
    }
    /// An oval without an outline.
    pub fn spot(&mut self, x: f32, y: f32, rx: f32, ry: f32, color: Tone) {
        self.flat(&arc((x, y), rx, ry, 0.0, TAU, 18), color);
    }
    /// A half round roof or arch on its flat side.
    pub fn dome(&mut self, x: f32, y: f32, rx: f32, ry: f32, color: Tone) {
        let edge = arc((x, y), rx, ry, 0.0, PI, 18);
        let way = self.way(&edge);
        self.pen.under(&way, color);
        let mut side = arc((x, y), rx, ry, 0.0, PI * 0.42, 9);
        side.extend(arc((x, y), rx * 0.5, ry * 0.95, PI * 0.42, 0.0, 9));
        self.flat(&side, dark(color));
        self.pen.ring(&way, self.ink, Tone::Ink);
    }

    // --- what comes back often ----------------------------------------------------------

    /// Ground under a scene.
    pub fn ground(&mut self, x: f32, y: f32, rx: f32, ry: f32, color: Tone) {
        let (at, size) = (self.to((x, y)), self.up.length());
        let edge = self.pen.blob(at, vec2(rx, ry) * size, 0.1, 48);
        self.pen.area(&edge, color);
    }
    /// Water with a flat surface and a few waves.
    pub fn sea(&mut self, x: f32, y: f32, w: f32, deep: f32) {
        let top = (0..=24).map(|i| i as f32 / 24.0).map(|t| (x + t * w, y + (t * w * 11.0).sin() * 0.025));
        let edge: Vec<At> = top.chain([(x + w * 0.94, y - deep), (x + w * 0.06, y - deep)]).collect();
        self.flat(&edge, Tone::Sea);
        self.line(&edge[..25], 1.0, Tone::Deep);
        for (from, low) in [(0.15, 0.42), (0.62, 0.38), (0.4, 0.72)] {
            let wave: Vec<At> = (0..=10)
                .map(|i| i as f32 / 10.0 * 0.34)
                .map(|t| (x + from * w + t, y - low * deep + (t * 28.0).sin() * 0.02))
                .collect();
            self.line(&wave, 0.8, Tone::Foam);
        }
    }
    pub fn windows(&mut self, from: At, size: At, cols: usize, rows: usize, color: Tone) {
        let (w, h) = (size.0 / cols as f32, size.1 / rows as f32);
        for row in 0..rows {
            for col in 0..cols {
                let (x, y) = (from.0 + (col as f32 + 0.22) * w, from.1 + (row as f32 + 0.2) * h);
                self.patch(x, y, w * 0.56, h * 0.6, color);
            }
        }
    }
    pub fn wheel(&mut self, x: f32, y: f32, r: f32) {
        self.disc(x, y, r, Tone::Coal);
        self.spot(x, y, r * 0.5, r * 0.5, Tone::Smoke);
        self.spot(x, y, r * 0.17, r * 0.17, Tone::Ink);
    }
    /// A round tank or tower; `x`, `y` is the middle of its foot.
    pub fn cylinder(&mut self, x: f32, y: f32, w: f32, h: f32, color: Tone) {
        let (r, flat) = (w / 2.0, w * 0.1);
        let mut body = arc((x, y), r, flat, PI, TAU, 12);
        body.extend([(x + r, y + h), (x - r, y + h)]);
        let edge = self.way(&body);
        self.pen.under(&edge, color);
        let mut side = arc((x, y), r, flat, PI * 1.66, TAU, 6);
        side.extend([(x + r, y + h), (x + r * 0.48, y + h)]);
        self.flat(&side, dark(color));
        self.pen.ring(&edge, self.ink, Tone::Ink);
        self.oval(x, y + h, r, flat, color);
    }
    /// A lorry with a closed box, its front to the right.
    pub fn lorry(&mut self) {
        self.shape(&[(0.42, 0.18), (0.86, 0.18), (0.86, 0.46), (0.76, 0.74), (0.42, 0.74)], Tone::Roof);
        self.shape(&[(0.55, 0.45), (0.8, 0.45), (0.72, 0.65), (0.55, 0.65)], Tone::Ice);
        self.block(-0.7, 0.18, 1.1, 0.78, Tone::Snow);
        for x in [-0.45, -0.17, 0.64] {
            self.wheel(x, 0.13, 0.13);
        }
    }
    /// The level beam of a crane: two bars and what holds them together.
    pub fn girder(&mut self, x: f32, y: f32, w: f32, h: f32, color: Tone) {
        let steps = (w / h).round().max(1.0);
        for i in 0..steps as usize {
            let [a, c, e] = [0.0, 0.5, 1.0].map(|t| x + (i as f32 + t) * w / steps);
            self.line(&[(a, y), (c, y + h), (e, y)], 0.9, Tone::Ink);
        }
        self.bar(&[(x, y), (x + w, y)], 0.06, color);
        self.bar(&[(x, y + h), (x + w, y + h)], 0.06, color);
    }
    /// A chimney that gets narrower; `bands` for one with stripes near its top.
    pub fn chimney(&mut self, x: f32, y: f32, w: f32, h: f32, color: Tone, bands: Option<Tone>) {
        let half = |t: f32| w * (0.5 - 0.14 * t);
        let piece = |a: f32, b: f32| {
            [
                (x - half(a), y + a * h),
                (x + half(a), y + a * h),
                (x + half(b), y + b * h),
                (x - half(b), y + b * h),
            ]
        };
        self.flat(&piece(0.0, 1.0), color);
        if let Some(band) = bands {
            self.flat(&piece(0.58, 0.7), band);
            self.flat(&piece(0.82, 0.94), band);
        }
        let side = |t: f32| (x + half(t) * 0.35, y + t * h);
        if bands.is_none() {
            self.flat(&[side(0.0), (x + half(0.0), y), (x + half(1.0), y + h), side(1.0)], dark(color));
        }
        let edge = self.way(&piece(0.0, 1.0));
        self.pen.ring(&edge, self.ink, Tone::Ink);
        self.plate(x - half(1.0) * 1.25, y + h, half(1.0) * 2.5, w * 0.16, color);
    }
    /// Round puffs that grow into one cloud, each with its place and radius.
    pub fn puffs(&mut self, puffs: &[(f32, f32, f32)], color: Tone) {
        let rim = self.ink / self.up.length();
        for (x, y, r) in puffs {
            self.spot(*x, *y, r + rim, r + rim, Tone::Ink);
        }
        for (x, y, r) in puffs {
            self.spot(*x, *y, *r, *r, dark(color));
        }
        for (x, y, r) in puffs {
            self.spot(x - r * 0.13, y + r * 0.13, r * 0.8, r * 0.8, color);
        }
    }
    /// Smoke that drifts to the right from a chimney; it is about `size` high.
    pub fn smoke(&mut self, x: f32, y: f32, size: f32, color: Tone) {
        let way =
            [(0.02, 0.1, 0.09), (0.1, 0.27, 0.13), (0.27, 0.45, 0.17), (0.5, 0.64, 0.21), (0.78, 0.74, 0.16)];
        self.puffs(&way.map(|(a, b, r)| (x + a * size, y + b * size, r * size)), color);
    }
    /// A fire that stands on `x`, `y`.
    pub fn fire(&mut self, x: f32, y: f32, size: f32) {
        let edge = [
            (-0.16, 0.0),
            (-0.36, 0.25),
            (-0.3, 0.62),
            (-0.17, 0.48),
            (0.0, 1.05),
            (0.16, 0.56),
            (0.3, 0.74),
            (0.36, 0.28),
            (0.16, 0.0),
        ];
        for (part, color) in [(1.0, Tone::Lava), (0.62, Tone::Gold)] {
            let way = edge.map(|(a, b)| (x + a * size * part, y + b * size * part + 0.02 * size));
            if part == 1.0 { self.soft(&way, color) } else { self.soft_flat(&way, color) }
        }
    }
    /// A tower or mast of beams; `x`, `y` is the middle of its foot, `w` its width there and above.
    pub fn lattice(&mut self, (x, y): At, w: At, h: f32, steps: usize, color: Tone) {
        let half = |t: f32| (w.0 + (w.1 - w.0) * t) / 2.0;
        for i in 0..steps {
            let [a, b] = [i, i + 1].map(|i| 1.0 - (1.0 - i as f32 / steps as f32).powf(1.25));
            let (low, top) = (y + a * h, y + b * h);
            self.line(&[(x - half(a), low), (x + half(b), top)], 0.85, Tone::Ink);
            self.line(&[(x + half(a), low), (x - half(b), top)], 0.85, Tone::Ink);
            self.line(&[(x - half(b), top), (x + half(b), top)], 0.85, Tone::Ink);
        }
        for s in [-1.0, 1.0] {
            let side = if s > 0.0 { dark(color) } else { color };
            self.bar(&[(x + s * half(0.0), y), (x + s * half(1.0), y + h)], w.0 * 0.05 + 0.015, side);
        }
    }
    /// Somebody who stands; `h` high, with a helmet or hat.
    pub fn person(&mut self, x: f32, y: f32, h: f32, coat: Tone, hat: Tone) {
        let mut b = self.put(x, y, h);
        // A finer line, or nothing is left of the face.
        b.ink *= 0.6;
        b.bar(&[(-0.07, 0.03), (-0.06, 0.45)], 0.07, Tone::Coal);
        b.bar(&[(0.08, 0.03), (0.06, 0.45)], 0.07, Tone::Coal);
        b.shape(&[(-0.14, 0.4), (0.15, 0.4), (0.19, 0.78), (-0.19, 0.78)], coat);
        b.disc(0.0, 0.87, 0.1, Tone::Skin);
        b.shape(&arc((0.0, 0.89), 0.15, 0.13, 0.0, PI, 9), hat);
    }
    /// A car, its front to the right; about 1 long.
    pub fn car(&mut self, x: f32, y: f32, size: f32, color: Tone) {
        let mut b = self.put(x, y, size);
        b.shape(&[(-0.34, 0.3), (-0.22, 0.5), (0.1, 0.5), (0.26, 0.3)], Tone::Ice);
        b.line(&[(-0.05, 0.3), (-0.05, 0.5)], 1.0, Tone::Ink);
        b.shape(&[(-0.5, 0.1), (0.52, 0.1), (0.52, 0.27), (0.27, 0.33), (-0.48, 0.33)], color);
        for x in [-0.27, 0.29] {
            b.disc(x, 0.1, 0.1, Tone::Coal);
        }
    }
    /// A pole with a pennant.
    pub fn flag(&mut self, x: f32, y: f32, h: f32, color: Tone) {
        self.line(&[(x, y), (x, y + h)], 1.1, Tone::Ink);
        let size = h.min(0.5);
        self.shape(&[(x, y + h), (x + size * 0.75, y + h - size * 0.2), (x, y + h - size * 0.42)], color);
    }
    /// A sack filled with sand, in rows one above the other.
    pub fn sandbags(&mut self, x: f32, y: f32, cols: usize, rows: usize, size: f32) {
        for row in 0..rows {
            let off = if row % 2 == 1 { 0.5 } else { 0.0 };
            for col in 0..cols - row % 2 {
                let at = (x + (col as f32 + off + 0.5) * size, y + (row as f32 * 0.46 + 0.25) * size);
                let bag =
                    [(-0.46, -0.2), (0.46, -0.2), (0.52, 0.0), (0.44, 0.22), (-0.44, 0.22), (-0.52, 0.0)];
                let color = if (row + col) % 3 == 1 { Tone::Dune } else { Tone::Sand };
                self.shape(&bag.map(|(a, b)| (at.0 + a * size, at.1 + b * size)), color);
            }
        }
    }
    pub fn fir(&mut self, x: f32, y: f32, size: f32) {
        let at = self.to((x, y));
        self.pen.conifer(at, size * self.up.length(), Tone::DarkLeaf, false);
    }
    pub fn palm(&mut self, x: f32, y: f32, size: f32, lean: f32) {
        let at = self.to((x, y));
        self.pen.palm(at, size * self.up.length(), lean);
    }
    pub fn tree(&mut self, x: f32, y: f32, size: f32) {
        let at = self.to((x, y));
        self.pen.leafy(at, size * self.up.length(), Tone::Leaf);
    }
}

/// Part of an oval from one angle to another, against the clock.
pub fn arc(at: At, rx: f32, ry: f32, from: f32, to: f32, steps: usize) -> Vec<At> {
    let whole = (to - from - TAU).abs() < 0.001;
    (0..if whole { steps } else { steps + 1 })
        .map(|i| from + (to - from) * i as f32 / steps as f32)
        .map(|a| (at.0 + a.cos() * rx, at.1 + a.sin() * ry))
        .collect()
}
fn corners(x: f32, y: f32, w: f32, h: f32) -> [At; 4] {
    [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}
fn round(points: &[At]) -> Vec<At> {
    edge::closed(points).into_iter().map(|p| (p.x, p.y)).collect()
}
