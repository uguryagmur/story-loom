//! Shapes and small things that come back in the kinds of the story: magic, signs, weather, banners.

use super::{
    edge,
    pen::{Pen, shade},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};

pub const O: Pos2 = Pos2::ZERO;

pub fn way(points: &[(f32, f32)]) -> Vec<Pos2> {
    points.iter().map(|(x, y)| pos2(*x, *y)).collect()
}
/// A soft line through these points.
pub fn soft(points: &[(f32, f32)]) -> Vec<Pos2> {
    Pen::smooth(&way(points))
}

/// Where a thing stands, how large it is and how far it leans to the right.
#[derive(Clone, Copy)]
pub struct Place {
    at: Pos2,
    size: f32,
    lean: f32,
}
pub fn place(x: f32, y: f32, size: f32, lean: f32) -> Place {
    Place { at: pos2(x, y), size, lean }
}
impl Place {
    pub fn to(&self, x: f32, y: f32) -> Pos2 {
        let (sin, cos) = self.lean.sin_cos();
        self.at + vec2(x * cos - y * sin, x * sin + y * cos) * self.size
    }
    pub fn all(&self, points: &[Pos2]) -> Vec<Pos2> {
        points.iter().map(|q| self.to(q.x, q.y)).collect()
    }
    pub fn way(&self, points: &[(f32, f32)]) -> Vec<Pos2> {
        self.all(&way(points))
    }
    pub fn soft(&self, points: &[(f32, f32)]) -> Vec<Pos2> {
        self.all(&soft(points))
    }
    pub fn closed(&self, points: &[(f32, f32)]) -> Vec<Pos2> {
        self.all(&edge::closed(points))
    }
}

/// From a point in the direction of a clock's hand: 0 is up, a quarter is right.
pub fn hand(from: Pos2, r: f32, a: f32) -> Pos2 {
    from + vec2(a.sin(), -a.cos()) * r
}
/// A piece of an oval between two hands of a clock.
pub fn arc(at: Pos2, r: Vec2, from: f32, to: f32) -> Vec<Pos2> {
    const STEPS: usize = 24;
    (0..=STEPS)
        .map(|i| from + (to - from) * i as f32 / STEPS as f32)
        .map(|a| at + vec2(a.sin() * r.x, -a.cos() * r.y))
        .collect()
}
/// A line that rolls in, `side` 1 to the right and -1 to the left. Its middle lies towards `a`.
pub fn curl(from: Pos2, size: f32, a: f32, side: f32) -> Vec<Pos2> {
    let middle = hand(from, size, a);
    (0..=26)
        .map(|i| i as f32 / 26.0)
        .map(|t| hand(middle, size * (1.0 - 0.8 * t), a + PI + side * t * 1.3 * TAU))
        .collect()
}
/// The right side of something, from top to bottom, and the same on the left.
pub fn both(at: Pos2, right: &[Pos2]) -> Vec<Pos2> {
    let left = right.iter().rev().map(|q| at + vec2(-q.x, q.y));
    right.iter().map(|q| at + q.to_vec2()).chain(left).collect()
}

/// The colour on the side without sun, also for those that [`shade`] leaves as they are.
pub fn dark(color: Tone) -> Tone {
    match color {
        Tone::Purple | Tone::Deep => Tone::Blue,
        Tone::Ice | Tone::Shallow => Tone::Sea,
        Tone::Sea => Tone::Deep,
        Tone::Iron | Tone::Wood | Tone::Blue => Tone::Coal,
        Tone::Wall | Tone::Smoke => Tone::Rock,
        Tone::Lava => Tone::Roof,
        Tone::Skin => Tone::Autumn,
        other => shade(other),
    }
}

/// Something with two equal sides, given by its right one. The light comes from the left.
pub fn body(p: &mut Pen, at: Pos2, right: &[Pos2], color: Tone, w: f32) {
    let edge = both(at, right);
    p.under(&edge, color);
    let inner = right.iter().rev().map(|q| at + vec2(q.x * 0.45, q.y));
    let side: Vec<_> = right.iter().map(|q| at + q.to_vec2()).chain(inner).collect();
    p.under(&side, dark(color));
    p.ring(&edge, w, Tone::Ink);
}
/// Something round whose edge begins at its top and goes to the right, with a sickle of shade.
pub fn ball(p: &mut Pen, middle: Pos2, edge: &[Pos2], color: Tone, w: f32) {
    p.under(edge, color);
    let n = edge.len();
    let (from, to) = (n / 8, n * 9 / 16);
    let inner = (from..to).rev().map(|i| {
        let t = (i - from) as f32 / (to - from) as f32;
        edge[i] + (middle - edge[i]) * 0.38 * (t * PI).sin()
    });
    let side: Vec<_> = edge[from..to].iter().copied().chain(inner).collect();
    p.under(&side, dark(color));
    p.ring(edge, w, Tone::Ink);
}
pub fn disc(p: &mut Pen, at: Pos2, r: f32, color: Tone, w: f32) {
    let mut edge = arc(at, Vec2::splat(r), 0.0, PI);
    edge.extend(&arc(at, Vec2::splat(r), PI, TAU)[1..24]);
    ball(p, at, &edge, color, w);
}
pub fn dot(p: &mut Pen, at: Pos2, r: f32, color: Tone) {
    let edge: Vec<_> = (0..12).map(|i| hand(at, r, i as f32 / 12.0 * TAU)).collect();
    p.area(&edge, color);
}
/// The same way, farther to one side.
fn beside(way: &[Pos2], by: f32) -> Vec<Pos2> {
    let last = way.len() - 1;
    (0..=last)
        .map(|i| way[i] + (way[(i + 1).min(last)] - way[i.saturating_sub(1)]).normalized().rot90() * by)
        .collect()
}
/// A cord, a bar or a branch: a line with an edge of ink and round ends.
pub fn rope(p: &mut Pen, way: &[Pos2], width: f32, w: f32, color: Tone) {
    for s in [-1.0, 1.0] {
        p.line(&beside(way, s * (width + w) / 2.0), w, Tone::Ink);
    }
    for (width, color) in [(width + w * 2.0, Tone::Ink), (width, color)] {
        p.line(way, width, color);
        for end in way.first().into_iter().chain(way.last()) {
            dot(p, *end, width / 2.0, color);
        }
    }
}
/// A ring one can look through.
pub fn hoop(p: &mut Pen, at: Pos2, r: Vec2, width: f32, w: f32, color: Tone) {
    let around = |more: f32| arc(at, r + Vec2::splat(more), 0.0, TAU)[..24].to_vec();
    p.ring(&around(0.0), width, color);
    for s in [-1.0, 1.0] {
        p.ring(&around(s * width / 2.0), w, Tone::Ink);
    }
}

/// The edge around circles that lie together, seen from a point inside one of them.
pub fn puff(from: Pos2, rounds: &[(f32, f32, f32)]) -> Vec<Pos2> {
    const RAYS: usize = 80;
    (0..RAYS)
        .map(|i| {
            let way = hand(O, 1.0, i as f32 / RAYS as f32 * TAU).to_vec2();
            let far = rounds.iter().filter_map(|(x, y, r)| {
                let to = pos2(*x, *y) - from;
                let along = to.dot(way);
                let under = along * along - to.length_sq() + r * r;
                (under >= 0.0).then(|| along + under.sqrt())
            });
            from + way * far.fold(0.02, f32::max)
        })
        .collect()
}
/// A cloud with a flat foot, about twice as wide as `size`; `at` is the middle of its foot.
pub fn cloud(p: &mut Pen, at: Pos2, size: f32, color: Tone, w: f32) {
    let rounds = [
        (-0.36, -0.2, 0.3),
        (0.36, -0.2, 0.3),
        (-0.68, -0.2, 0.3),
        (-0.3, -0.48, 0.38),
        (0.24, -0.56, 0.42),
        (0.68, -0.26, 0.32),
        (0.0, -0.2, 0.34),
    ];
    let edge: Vec<_> =
        puff(pos2(0.0, -0.25), &rounds).into_iter().map(|q| at + vec2(q.x, q.y.min(0.0)) * size).collect();
    ball(p, at - vec2(0.0, size * 0.35), &edge, color, w);
}

pub fn star(at: Pos2, r: f32, inner: f32, tips: usize) -> Vec<Pos2> {
    (0..tips * 2)
        .map(|i| hand(at, if i % 2 == 0 { r } else { r * inner }, i as f32 * PI / tips as f32))
        .collect()
}
/// A glint with four tips.
pub fn spark(p: &mut Pen, x: f32, y: f32, r: f32) {
    p.shape(&star(pos2(x, y), r, 0.3, 4), Tone::Gold, r * 0.14);
}
/// Long tips around a point, each light on its left and dark on its right.
pub fn rose(p: &mut Pen, at: Pos2, [r, inner]: [f32; 2], tips: usize, from: f32, colors: [Tone; 2], w: f32) {
    let step = TAU / tips as f32;
    for i in 0..tips {
        let a = from + i as f32 * step;
        p.shape(&[at, hand(at, inner, a - step / 2.0), hand(at, r, a)], colors[0], w);
        p.shape(&[at, hand(at, r, a), hand(at, inner, a + step / 2.0)], colors[1], w);
    }
}
/// A flame that stands on a point.
pub fn flame(p: &mut Pen, at: Pos2, size: f32, colors: [Tone; 2]) {
    let edge = [
        (0.0, 0.0),
        (0.27, -0.1),
        (0.34, -0.38),
        (0.16, -0.68),
        (0.06, -1.05),
        (-0.14, -0.7),
        (-0.34, -0.4),
        (-0.27, -0.1),
    ];
    p.shape(&place(at.x, at.y, size, 0.0).closed(&edge), colors[0], size * 0.06);
    p.area(&place(at.x, at.y - size * 0.06, size * 0.52, 0.0).closed(&edge), colors[1]);
}
/// A flash of lightning down from a point.
pub fn bolt(p: &mut Pen, at: Place, w: f32) {
    let edge = [(-0.05, 0.0), (0.27, 0.0), (0.1, 0.4), (0.33, 0.4), (-0.16, 1.1), (0.0, 0.58), (-0.22, 0.58)];
    p.shape(&at.way(&edge), Tone::Gold, w);
}
/// A leaf that grows from its place upwards, with its middle rib.
pub fn leaf(p: &mut Pen, at: Place, color: Tone, w: f32) {
    let right = soft(&[(0.0, -1.0), (0.24, -0.62), (0.22, -0.28), (0.0, 0.0)]);
    p.under(&at.all(&both(O, &right)), color);
    p.under(&at.all(&right), dark(color));
    p.ring(&at.all(&both(O, &right)), w, Tone::Ink);
}
/// The lily of coats of arms and of the north on old maps.
pub fn lily(p: &mut Pen, at: Place, color: Tone, w: f32) {
    for s in [-1.0, 1.0] {
        let side = [
            (0.05, -0.1),
            (0.14, -0.42),
            (0.34, -0.66),
            (0.56, -0.56),
            (0.56, -0.32),
            (0.42, -0.28),
            (0.38, -0.42),
            (0.26, -0.3),
            (0.2, -0.08),
        ];
        p.shape(&at.closed(&side.map(|(x, y)| (x * s, y))), if s > 0.0 { dark(color) } else { color }, w);
    }
    let middle = soft(&[(0.0, -1.0), (0.2, -0.62), (0.1, -0.1), (0.14, 0.2), (0.0, 0.3)]);
    p.shape(&at.all(&both(O, &middle)), color, w);
    p.shape(&at.way(&[(-0.28, -0.14), (0.28, -0.14), (0.28, 0.0), (-0.28, 0.0)]), color, w);
}
