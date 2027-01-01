//! What armies, camps, battles and forts share: people, horses, weapons, wheels, tents and walls.

use super::edge::closed;
use super::pen::{Pen, shade};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};

/// Where a thing stands: its own space with `y` upwards, its size, its turn and its side.
#[derive(Clone, Copy)]
pub struct Spot {
    at: Pos2,
    pub size: f32,
    turn: f32,
    side: f32,
    /// How wide the outline is.
    pub ink: f32,
}

impl Spot {
    pub fn new(x: f32, y: f32, size: f32, ink: f32) -> Self {
        Self { at: pos2(x, y), size, turn: 0.0, side: 1.0, ink }
    }
    /// The same, looking to the left.
    pub fn left(self) -> Self {
        Self { side: -self.side, ..self }
    }
    /// The same, with its front raised.
    pub fn turned(self, turn: f32) -> Self {
        Self { turn: self.turn + turn, ..self }
    }
    /// A smaller space that has its origin inside this one.
    pub fn inner(self, x: f32, y: f32, size: f32) -> Self {
        Self { at: self.to(x, y), size: self.size * size, ..self }
    }
    pub fn to(&self, x: f32, y: f32) -> Pos2 {
        let (s, c) = self.turn.sin_cos();
        let v = vec2(x * c - y * s, -(x * s + y * c)) * self.size;
        self.at + vec2(v.x * self.side, v.y)
    }
    pub fn all(&self, points: &[(f32, f32)]) -> Vec<Pos2> {
        points.iter().map(|&(x, y)| self.to(x, y)).collect()
    }
    /// A soft closed edge through these points.
    pub fn soft(&self, points: &[(f32, f32)]) -> Vec<Pos2> {
        closed(points).iter().map(|q| self.to(q.x, q.y)).collect()
    }
    pub fn shape(&self, p: &mut Pen, points: &[(f32, f32)], color: Tone) {
        p.shape(&self.all(points), color, self.ink);
    }
    pub fn area(&self, p: &mut Pen, points: &[(f32, f32)], color: Tone) {
        p.area(&self.all(points), color);
    }
    /// A line of ink.
    pub fn line(&self, p: &mut Pen, points: &[(f32, f32)], width: f32) {
        p.line(&self.all(points), self.ink * width, Tone::Ink);
    }
    /// A bar, an arm, a beam: a coloured line with an edge of ink.
    pub fn bar(&self, p: &mut Pen, points: &[(f32, f32)], width: f32, color: Tone) {
        bar(p, &self.all(points), width * self.size, color, self.ink);
    }
    /// A disc, `r` in the units of this space.
    pub fn disc(&self, p: &mut Pen, x: f32, y: f32, r: f32, color: Tone) {
        p.shape(&round(self.to(x, y), Vec2::splat(r * self.size)), color, self.ink);
    }
}

/// An oval with few points.
pub fn round(at: Pos2, r: Vec2) -> Vec<Pos2> {
    (0..16).map(|i| i as f32 / 16.0 * TAU).map(|a| at + vec2(a.cos() * r.x, a.sin() * r.y)).collect()
}

/// A bar between points, closed at both ends.
pub fn bar(p: &mut Pen, way: &[Pos2], width: f32, color: Tone, ink: f32) {
    let n = way.len();
    let side = |s: f32| {
        (0..n).map(move |i| {
            let to = (way[(i + 1).min(n - 1)] - way[i.max(1) - 1]).normalized();
            way[i] + to.rot90() * s * width / 2.0
        })
    };
    let edge: Vec<_> = side(1.0).chain(side(-1.0).collect::<Vec<_>>().into_iter().rev()).collect();
    p.shape(&edge, color, ink);
}

// --- people ------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
pub enum Hat {
    Hair,
    /// The pointed helmet of the Normans.
    Cone,
    /// An iron hat with a brim.
    Kettle,
    Roman,
    Greek,
    /// The closed helmet of a knight, with a plume.
    Great,
    Hood,
    Tricorne,
    Shako,
    Bicorne,
    /// A helmet of today.
    Steel,
    /// No man at all: an orc with a topknot.
    Orc,
}

/// A head around the origin of `s`, which is as large as its radius.
pub fn head(p: &mut Pen, s: Spot, hat: Hat, color: Tone) {
    let skin = if hat == Hat::Orc { Tone::Leaf } else { Tone::Skin };
    s.disc(p, 0.0, 0.0, 1.0, skin);
    match hat {
        Hat::Hair => {
            let hair =
                [(0.9, 0.5), (0.4, 1.1), (-0.5, 1.05), (-1.1, 0.4), (-1.05, -0.5), (-0.5, -0.5), (-0.2, 0.4)];
            s.shape(p, &hair, color);
        }
        Hat::Cone => {
            s.shape(p, &[(-1.1, 0.1), (-0.85, 0.95), (0.0, 1.95), (0.85, 0.95), (1.1, 0.1)], Tone::Iron);
            s.line(p, &[(0.55, 0.2), (0.6, -0.5)], 1.6);
        }
        Hat::Kettle => {
            s.shape(p, &[(-0.95, 0.3), (-0.7, 1.05), (0.0, 1.35), (0.7, 1.05), (0.95, 0.3)], Tone::Iron);
            s.shape(p, &[(-1.7, 0.05), (-0.95, 0.45), (0.95, 0.45), (1.7, 0.05)], Tone::Iron);
        }
        Hat::Roman => {
            let crest: Vec<_> = (0..=8)
                .map(|i| i as f32 / 8.0 * PI)
                .map(|a| (a.cos() * 1.25, 0.55 + a.sin() * 1.35))
                .collect();
            s.shape(p, &crest, color);
            let dome = [
                (1.05, 0.25),
                (0.75, 0.95),
                (0.0, 1.2),
                (-0.75, 0.95),
                (-1.1, 0.1),
                (-1.5, -0.55),
                (-0.9, -0.45),
            ];
            s.shape(p, &[&dome[..], &[(-0.3, 0.2)]].concat(), Tone::Iron);
            s.shape(p, &[(-0.35, 0.2), (0.2, 0.2), (0.25, -0.8), (-0.15, -0.75)], Tone::Iron);
        }
        Hat::Greek => {
            let crest = [
                (1.0, 1.0),
                (0.9, 1.75),
                (0.0, 2.1),
                (-1.1, 1.75),
                (-1.75, 0.7),
                (-1.7, -0.7),
                (-1.1, 0.3),
                (-0.5, 1.0),
            ];
            s.shape(p, &crest, color);
            let bowl = [
                (1.05, 0.2),
                (0.7, 0.95),
                (0.0, 1.2),
                (-0.8, 0.9),
                (-1.1, 0.1),
                (-0.95, -1.05),
                (0.3, -1.15),
                (0.85, -0.9),
                (0.35, -0.1),
            ];
            s.shape(p, &bowl, Tone::Gold);
        }
        Hat::Great => {
            let plume =
                [(0.1, 1.0), (0.2, 1.9), (-0.7, 2.1), (-1.7, 1.5), (-2.0, 0.5), (-1.3, 0.9), (-0.7, 0.9)];
            p.shape(&s.soft(&plume), color, s.ink);
            s.shape(
                p,
                &[
                    (1.1, 0.5),
                    (0.7, 1.15),
                    (-0.7, 1.15),
                    (-1.1, 0.5),
                    (-1.0, -1.1),
                    (0.6, -1.15),
                    (1.25, -0.3),
                ],
                Tone::Iron,
            );
            s.line(p, &[(1.15, 0.15), (-0.1, 0.2)], 1.8);
        }
        Hat::Hood => {
            let hood = [
                (0.75, 0.75),
                (0.1, 1.3),
                (-0.7, 1.15),
                (-1.45, 0.6),
                (-1.2, -0.7),
                (-0.5, -1.2),
                (0.2, -1.1),
                (-0.1, -0.2),
            ];
            s.shape(p, &hood, color);
        }
        Hat::Tricorne => {
            s.shape(
                p,
                &[(-1.6, 1.1), (-0.7, 0.75), (0.0, 1.35), (0.8, 0.75), (1.7, 0.95), (1.0, 0.1), (-1.0, 0.1)],
                Tone::Coal,
            );
        }
        Hat::Shako => {
            s.shape(p, &[(-0.95, 0.15), (-1.15, 1.9), (1.05, 1.9), (0.95, 0.15)], Tone::Coal);
            s.line(p, &[(0.5, 0.15), (1.6, -0.05)], 2.2);
            s.area(p, &[(0.1, 0.55), (0.7, 0.55), (0.75, 1.25), (0.1, 1.25)], Tone::Gold);
            s.shape(p, &[(0.1, 1.9), (0.3, 2.8), (0.75, 2.8), (0.75, 1.9)], color);
        }
        Hat::Bicorne => {
            s.shape(
                p,
                &[(-1.9, 0.05), (-1.1, 1.1), (0.0, 1.75), (1.1, 1.1), (1.9, 0.05), (0.0, 0.4)],
                Tone::Coal,
            );
            s.area(p, &[(-0.1, 0.7), (0.5, 0.7), (0.5, 1.2), (-0.1, 1.2)], color);
        }
        Hat::Steel => {
            s.shape(
                p,
                &[
                    (1.25, 0.15),
                    (1.0, 0.85),
                    (0.1, 1.35),
                    (-0.8, 1.05),
                    (-1.25, 0.2),
                    (-1.3, -0.35),
                    (-0.6, -0.25),
                    (-0.3, 0.15),
                ],
                Tone::Marsh,
            );
        }
        Hat::Orc => {
            s.shape(p, &[(-0.5, 0.2), (-1.9, 0.75), (-0.8, -0.5)], skin);
            s.shape(p, &[(-0.3, 0.95), (-0.9, 1.8), (-0.1, 1.6), (0.3, 0.95)], Tone::Coal);
            s.area(p, &[(0.45, -0.65), (0.75, -0.6), (0.65, -0.1)], Tone::Snow);
        }
    }
    if !matches!(hat, Hat::Greek | Hat::Great) {
        p.area(&round(s.to(0.55, -0.08), Vec2::splat(s.size * 0.13)), Tone::Ink);
    }
}

/// What a soldier wears.
#[derive(Clone, Copy)]
pub struct Look {
    pub hat: Hat,
    pub coat: Tone,
    pub legs: Tone,
    /// Crest, plume, hood or hair.
    pub trim: Tone,
}

/// A man on his feet, 1 high up to his hair. His shoulder is at 0.12, 0.64.
pub fn man(p: &mut Pen, s: Spot, look: Look) {
    s.shape(p, &[(-0.15, 0.36), (-0.19, 0.0), (-0.03, 0.0), (0.01, 0.3)], shade(look.legs));
    s.shape(p, &[(0.0, 0.36), (0.04, 0.0), (0.22, 0.0), (0.16, 0.36)], look.legs);
    body(p, s, look);
}
/// A man on one knee, his shoulder at the same place of a space that lies lower.
pub fn kneeling(p: &mut Pen, s: Spot, look: Look) {
    let s = s.inner(0.0, -0.18, 1.0);
    s.shape(p, &[(-0.1, 0.4), (-0.06, 0.18), (-0.36, 0.18), (-0.36, 0.28), (-0.2, 0.3)], shade(look.legs));
    s.shape(
        p,
        &[(-0.02, 0.42), (0.3, 0.44), (0.32, 0.18), (0.18, 0.18), (0.17, 0.3), (0.0, 0.28)],
        look.legs,
    );
    body(p, s, look);
}
/// Coat and head of a man.
pub fn body(p: &mut Pen, s: Spot, look: Look) {
    s.shape(p, &[(-0.21, 0.27), (-0.15, 0.74), (0.12, 0.74), (0.21, 0.27)], look.coat);
    let dark = shade(look.coat);
    if dark != look.coat {
        s.area(p, &[(0.07, 0.29), (0.05, 0.72), (0.1, 0.72), (0.18, 0.29)], dark);
    }
    s.line(p, &[(-0.18, 0.44), (0.18, 0.44)], 1.2);
    head(p, s.inner(0.02, 0.85, 0.135), look.hat, look.trim);
}
/// An arm over shoulder, elbow and hand.
pub fn arm(p: &mut Pen, s: Spot, way: &[(f32, f32)], color: Tone) {
    s.bar(p, way, 0.095, color);
    if let Some(&(x, y)) = way.last() {
        s.disc(p, x, y, 0.055, Tone::Skin);
    }
}

// --- horses ------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
pub enum Gait {
    Stand,
    Walk,
    Gallop,
    /// On its hind legs; turn the space by about 0.6.
    Rear,
}

/// A horse that looks to the right, its back at 0.0, 0.95.
pub fn horse(p: &mut Pen, s: Spot, gait: Gait, color: Tone, mane: Tone) {
    // Each leg: hip, knee, fetlock, tip of the hoof; those behind first.
    type Leg = [(f32, f32); 4];
    let legs: [Leg; 4] = match gait {
        Gait::Stand => [
            [(0.27, 0.62), (0.25, 0.32), (0.24, 0.08), (0.29, 0.0)],
            [(-0.36, 0.66), (-0.33, 0.36), (-0.3, 0.08), (-0.25, 0.0)],
            [(0.36, 0.62), (0.4, 0.32), (0.39, 0.08), (0.44, 0.0)],
            [(-0.44, 0.68), (-0.53, 0.36), (-0.48, 0.08), (-0.43, 0.0)],
        ],
        Gait::Walk => [
            [(0.3, 0.62), (0.52, 0.42), (0.46, 0.18), (0.5, 0.09)],
            [(-0.36, 0.66), (-0.29, 0.36), (-0.16, 0.08), (-0.11, 0.0)],
            [(0.34, 0.62), (0.32, 0.32), (0.24, 0.08), (0.29, 0.0)],
            [(-0.44, 0.68), (-0.56, 0.38), (-0.62, 0.1), (-0.58, 0.01)],
        ],
        Gait::Gallop => [
            [(0.32, 0.64), (0.66, 0.6), (0.72, 0.35), (0.66, 0.27)],
            [(-0.38, 0.68), (-0.64, 0.46), (-0.9, 0.38), (-0.95, 0.28)],
            [(0.36, 0.64), (0.66, 0.46), (0.94, 0.38), (1.02, 0.31)],
            [(-0.44, 0.7), (-0.62, 0.36), (-0.84, 0.18), (-0.9, 0.08)],
        ],
        Gait::Rear => [
            [(0.34, 0.64), (0.58, 0.46), (0.42, 0.28), (0.46, 0.2)],
            [(-0.34, 0.66), (-0.13, 0.42), (-0.16, 0.12), (-0.08, 0.08)],
            [(0.38, 0.68), (0.68, 0.62), (0.62, 0.38), (0.68, 0.31)],
            [(-0.42, 0.68), (-0.35, 0.36), (-0.44, 0.07), (-0.36, 0.03)],
        ],
    };
    let wide = [0.12, 0.055, 0.04, 0.055];
    let leg = |leg: &Leg| -> Vec<Pos2> {
        let side = |k: f32| {
            let to = move |i: usize| {
                let (a, b) = (leg[i.max(1) - 1], leg[(i + 1).min(3)]);
                let d = vec2(b.0 - a.0, b.1 - a.1).normalized();
                (leg[i].0 - d.y * k * wide[i], leg[i].1 + d.x * k * wide[i])
            };
            (0..4).map(to)
        };
        let edge: Vec<_> = side(1.0).chain(side(-1.0).collect::<Vec<_>>().into_iter().rev()).collect();
        s.all(&edge)
    };
    // The tail.
    let tail: &[(f32, f32)] = if gait == Gait::Gallop {
        &[(-0.46, 0.94), (-0.75, 1.0), (-1.08, 0.82), (-0.85, 0.8), (-0.5, 0.78)]
    } else {
        &[(-0.46, 0.94), (-0.63, 0.84), (-0.7, 0.35), (-0.58, 0.42), (-0.5, 0.74)]
    };
    p.shape(&s.soft(tail), mane, s.ink);
    for l in &legs[..2] {
        p.shape(&leg(l), shade(color), s.ink);
    }
    let trunk = [
        (0.47, 0.8),
        (0.4, 0.57),
        (0.1, 0.5),
        (-0.24, 0.55),
        (-0.47, 0.64),
        (-0.54, 0.82),
        (-0.42, 0.96),
        (-0.1, 0.91),
        (0.18, 0.98),
        (0.36, 1.18),
        (0.53, 1.4),
        (0.66, 1.4),
        (0.78, 1.24),
        (0.92, 1.08),
        (0.88, 0.97),
        (0.77, 0.98),
        (0.64, 1.1),
        (0.56, 1.06),
    ];
    let trunk = s.soft(&trunk);
    let near: Vec<_> = legs[2..].iter().map(leg).collect();
    for edge in near.iter().chain([&trunk]) {
        p.ring(edge, s.ink * 1.6, Tone::Ink);
    }
    for edge in near.iter().chain([&trunk]) {
        p.area(edge, color);
    }
    s.area(
        p,
        &[(0.38, 0.6), (0.1, 0.52), (-0.24, 0.57), (-0.44, 0.66), (-0.2, 0.67), (0.1, 0.63)],
        shade(color),
    );
    // Ear, mane and eye.
    s.shape(p, &[(0.5, 1.36), (0.53, 1.56), (0.62, 1.4)], color);
    s.shape(
        p,
        &[(0.55, 1.46), (0.4, 1.38), (0.2, 1.14), (0.12, 0.96), (0.25, 1.02), (0.4, 1.17), (0.52, 1.33)],
        mane,
    );
    p.area(&round(s.to(0.68, 1.26), Vec2::splat(s.size * 0.028)), Tone::Ink);
    for l in legs {
        let (a, b) = (l[2], l[3]);
        s.area(
            p,
            &[
                (a.0 - 0.045, a.1 - 0.02),
                (a.0 + 0.045, a.1 - 0.02),
                (b.0 + 0.045, b.1 - 0.02),
                (b.0 - 0.1, b.1 - 0.02),
            ],
            Tone::Ink,
        );
    }
}
/// A man in the saddle of a horse at `s`; his shoulder is at 0.04, 1.34.
pub fn rider(p: &mut Pen, s: Spot, look: Look) {
    s.shape(p, &[(-0.24, 0.96), (0.2, 0.98), (0.16, 0.74), (-0.2, 0.74)], Tone::Roof);
    s.shape(p, &[(-0.14, 1.0), (-0.12, 1.42), (0.11, 1.42), (0.15, 1.0)], look.coat);
    s.bar(p, &[(0.0, 0.98), (0.2, 0.76), (0.12, 0.5)], 0.12, look.legs);
    s.shape(p, &[(0.06, 0.52), (0.18, 0.52), (0.26, 0.42), (0.06, 0.42)], Tone::DarkEarth);
    head(p, s.inner(0.03, 1.54, 0.13), look.hat, look.trim);
    s.line(p, &[(0.84, 1.03), (0.3, 1.14)], 0.8);
}

// --- weapons and flags -------------------------------------------------------------------

/// A spear between two points, its tip at the second.
pub fn spear(p: &mut Pen, s: Spot, from: (f32, f32), to: (f32, f32), tip: f32) {
    let (a, b) = (s.to(from.0, from.1), s.to(to.0, to.1));
    p.line(&[a, b], s.ink * 1.9, Tone::Ink);
    p.line(&[a, b], s.ink * 0.7, Tone::Dune);
    let d = (b - a).normalized() * tip * s.size;
    let side = d.rot90() * 0.3;
    p.shape(&[b - d * 0.2, b + d * 0.25 + side, b + d, b + d * 0.25 - side], Tone::Snow, s.ink * 0.8);
}
/// A sword from its hilt to its tip.
pub fn sword(p: &mut Pen, s: Spot, hand: (f32, f32), tip: (f32, f32), wide: f32) {
    let (a, b) = (s.to(hand.0, hand.1), s.to(tip.0, tip.1));
    let d = b - a;
    let side = d.normalized().rot90() * wide * s.size;
    p.shape(
        &[a + side, a + d * 0.86 + side * 0.8, b, a + d * 0.86 - side * 0.8, a - side],
        Tone::Snow,
        s.ink,
    );
    p.line(&[a + side * 3.0, a - side * 3.0], s.ink * 2.2, Tone::Ink);
    p.line(&[a, a - d.normalized() * wide * s.size * 4.5], s.ink * 2.2, Tone::Ink);
}
/// A flag at a pole that stands on the origin of `s` and is 1 high.
pub fn flag(p: &mut Pen, s: Spot, color: Tone) {
    s.line(p, &[(0.0, 0.0), (0.0, 1.04)], 1.5);
    let edge = [
        (0.0, 1.0),
        (0.2, 0.96),
        (0.42, 1.0),
        (0.62, 0.94),
        (0.6, 0.62),
        (0.42, 0.68),
        (0.2, 0.63),
        (0.0, 0.67),
    ];
    s.shape(p, &edge, color);
}
/// A pennant with two tails at a pole that is 1 high.
pub fn pennant(p: &mut Pen, s: Spot, color: Tone) {
    s.line(p, &[(0.0, 0.0), (0.0, 1.02)], 1.5);
    s.shape(p, &[(0.0, 1.0), (0.5, 0.95), (0.36, 0.84), (0.5, 0.72), (0.0, 0.7)], color);
}
/// A shield with a point below, around the origin.
pub fn shield(p: &mut Pen, s: Spot, color: Tone, cross: Tone) {
    let edge = [(-0.8, 0.9), (0.8, 0.9), (0.78, 0.1), (0.5, -0.6), (0.0, -1.1), (-0.5, -0.6), (-0.78, 0.1)];
    s.area(p, &edge, color);
    s.area(p, &[(-0.15, 0.9), (0.15, 0.9), (0.15, -0.95), (0.0, -1.1), (-0.15, -0.95)], cross);
    s.area(p, &[(-0.8, 0.45), (0.8, 0.45), (0.78, 0.15), (-0.78, 0.15)], cross);
    p.ring(&s.all(&edge), s.ink, Tone::Ink);
}

// --- carts, guns and fire ----------------------------------------------------------------

pub fn wheel(p: &mut Pen, at: Pos2, r: f32, spokes: usize, ink: f32) {
    let rim = Pen::oval(at, Vec2::splat(r * 0.86));
    p.ring(&rim, r * 0.24 + ink * 1.4, Tone::Ink);
    p.ring(&rim, r * 0.24 - ink * 0.6, Tone::Wood);
    for i in 0..spokes {
        let a = (i as f32 + 0.5) / spokes as f32 * TAU;
        p.line(&[at, at + vec2(a.cos(), a.sin()) * r * 0.78], ink * 1.5, Tone::Ink);
    }
    p.shape(&round(at, Vec2::splat(r * 0.17)), Tone::Wood, ink);
}
/// A field gun that looks to the right, its wheel on the ground.
pub fn cannon(p: &mut Pen, s: Spot, color: Tone) {
    s.shape(
        p,
        &[(-0.95, 0.0), (-0.98, 0.14), (-0.1, 0.5), (0.15, 0.42), (0.1, 0.25), (-0.7, 0.0)],
        Tone::Wood,
    );
    let gun = s.inner(0.0, 0.52, 1.0).turned(0.14);
    gun.shape(p, &[(-0.5, -0.13), (-0.5, 0.13), (0.72, 0.085), (0.72, -0.085)], color);
    gun.shape(p, &[(0.68, -0.12), (0.68, 0.12), (0.8, 0.12), (0.8, -0.12)], color);
    gun.disc(p, -0.56, 0.0, 0.07, color);
    for x in [-0.28, 0.12] {
        gun.line(p, &[(x, -0.11), (x, 0.11)], 1.0);
    }
    wheel(p, s.to(0.0, 0.34), 0.34 * s.size, 8, s.ink);
}
/// A fire on the ground, 1 high.
pub fn fire(p: &mut Pen, s: Spot) {
    flames(p, s.inner(0.0, 0.08, 1.0));
    s.bar(p, &[(-0.42, 0.02), (0.34, 0.16)], 0.12, Tone::Wood);
    s.bar(p, &[(0.42, 0.02), (-0.34, 0.16)], 0.12, Tone::Wood);
}
/// Only its flames.
pub fn flames(p: &mut Pen, s: Spot) {
    let outer = [
        (-0.2, 0.0),
        (-0.36, 0.3),
        (-0.26, 0.6),
        (-0.15, 0.48),
        (0.02, 0.95),
        (0.16, 0.55),
        (0.28, 0.68),
        (0.36, 0.3),
        (0.2, 0.0),
    ];
    p.shape(&s.soft(&outer), Tone::Lava, s.ink);
    p.area(
        &s.soft(&[
            (-0.14, 0.02),
            (-0.2, 0.25),
            (-0.04, 0.36),
            (0.03, 0.6),
            (0.13, 0.33),
            (0.2, 0.22),
            (0.12, 0.02),
        ]),
        Tone::Gold,
    );
}
/// A cloud of smoke through balls: x, y and radius.
pub fn smoke(p: &mut Pen, s: Spot, balls: &[(f32, f32, f32)], color: Tone) {
    for &(x, y, r) in balls {
        p.ring(&round(s.to(x, y), Vec2::splat(r * s.size)), s.ink * 1.6, Tone::Ink);
    }
    for &(x, y, r) in balls {
        p.area(&round(s.to(x, y), Vec2::splat(r * s.size)), color);
    }
}

// --- tents and stores --------------------------------------------------------------------

/// A tent seen from its entrance, its side going back to the right; 1 wide at the front.
pub fn tent(p: &mut Pen, s: Spot, color: Tone) {
    s.shape(p, &[(0.0, 0.8), (0.72, 0.98), (1.2, 0.2), (0.5, 0.0)], shade(color));
    s.shape(p, &[(-0.5, 0.0), (0.0, 0.8), (0.5, 0.0)], color);
    s.area(p, &[(-0.15, 0.0), (0.0, 0.6), (0.15, 0.0)], Tone::Ink);
}
/// A round tent with a pointed roof, 1 wide, with stripes.
pub fn pavilion(p: &mut Pen, s: Spot, wall: Tone, roof: Tone) {
    s.shape(p, &[(-0.5, 0.0), (-0.44, 0.58), (0.44, 0.58), (0.5, 0.0)], wall);
    s.area(p, &[(0.2, 0.0), (0.18, 0.58), (0.43, 0.58), (0.48, 0.0)], shade(wall));
    for x in [-0.34, 0.25] {
        s.area(p, &[(x, 0.0), (x * 0.9, 0.56), (x * 0.9 + 0.09, 0.56), (x + 0.1, 0.0)], roof);
    }
    s.area(p, &[(-0.14, 0.0), (0.0, 0.55), (0.14, 0.0)], Tone::Ink);
    s.shape(p, &[(-0.6, 0.55), (-0.3, 0.8), (0.0, 1.25), (0.3, 0.8), (0.6, 0.55)], roof);
    s.area(p, &[(0.12, 0.58), (0.04, 1.14), (0.28, 0.79), (0.55, 0.57)], shade(roof));
    for i in 0..5 {
        let x = -0.6 + i as f32 * 0.24;
        s.shape(p, &[(x, 0.57), (x + 0.24, 0.57), (x + 0.12, 0.44)], if i % 2 == 0 { wall } else { roof });
    }
}
pub fn barrel(p: &mut Pen, s: Spot) {
    p.shape(
        &s.all(&[(-0.3, 0.0), (-0.38, 0.45), (-0.3, 0.9), (0.3, 0.9), (0.38, 0.45), (0.3, 0.0)]),
        Tone::Wood,
        s.ink,
    );
    for y in [0.2, 0.7] {
        s.line(p, &[(-0.35, y), (0.35, y)], 1.5);
    }
}
pub fn crate_box(p: &mut Pen, s: Spot) {
    s.shape(p, &[(-0.5, 0.0), (-0.5, 0.8), (0.5, 0.8), (0.5, 0.0)], Tone::Earth);
    s.line(p, &[(-0.5, 0.1), (0.5, 0.7)], 1.2);
    s.line(p, &[(-0.5, 0.62), (0.5, 0.62)], 0.8);
    s.line(p, &[(-0.5, 0.16), (0.5, 0.16)], 0.8);
}
pub fn sack(p: &mut Pen, s: Spot) {
    let edge = [
        (-0.36, 0.0),
        (-0.44, 0.35),
        (-0.14, 0.66),
        (-0.2, 0.84),
        (0.2, 0.84),
        (0.14, 0.66),
        (0.44, 0.35),
        (0.36, 0.0),
    ];
    p.shape(&s.soft(&edge), Tone::Sand, s.ink);
    s.line(p, &[(-0.14, 0.66), (0.14, 0.66)], 1.2);
}

// --- walls and ground --------------------------------------------------------------------

/// Pointed logs side by side between two points, their feet on that line.
pub fn stakes(p: &mut Pen, from: Pos2, to: Pos2, high: f32, count: usize, ink: f32) {
    let step = (to - from) / count as f32;
    let (left, right) = (vec2(step.x * 0.5, 0.0), step * 0.5);
    for i in 0..count {
        let at = from + step * (i as f32 + 0.5);
        let up = vec2(0.0, -high * if i % 3 == 1 { 1.06 } else { 1.0 });
        let edge = [at - right, at - right + up * 0.86, at + up, at + right + up * 0.86, at + right];
        p.shape(&edge, Tone::Earth, ink);
        p.area(
            &[at + left * 0.2, at + left * 0.2 + up * 0.84, at + right * 0.8 + up * 0.82, at + right * 0.8],
            Tone::DarkEarth,
        );
    }
}
/// Battlements on a line from `x` to `x + wide`.
pub fn teeth(p: &mut Pen, x: f32, y: f32, wide: f32, count: usize, color: Tone, ink: f32) {
    let step = wide / (count as f32 - 0.45);
    for i in 0..count {
        p.shape(&Pen::block(x + i as f32 * step, y - step * 0.55, step * 0.55, step * 0.55), color, ink);
    }
}
/// A gate with a round top that stands on `at`.
pub fn arch(at: Pos2, wide: f32, high: f32) -> Vec<Pos2> {
    let r = wide / 2.0;
    let top = (0..=10).map(|i| i as f32 / 10.0 * PI).map(|a| at + vec2(-a.cos() * r, r - high - a.sin() * r));
    top.chain([at + vec2(r, 0.0), at - vec2(r, 0.0)]).collect()
}
/// Short marks of stones in a wall.
pub fn bricks(p: &mut Pen, at: Pos2, r: Vec2, count: usize, size: f32, ink: f32) {
    for q in p.scatter(at, r, count) {
        p.line(&[q - vec2(size, 0.0), q + vec2(size, 0.0)], ink, Tone::DarkRock);
    }
}
/// Uneven ground around `at`.
pub fn ground(p: &mut Pen, at: Pos2, r: Vec2, color: Tone) {
    let edge = p.blob(at, r, 0.14, 50);
    p.area(&edge, color);
}
