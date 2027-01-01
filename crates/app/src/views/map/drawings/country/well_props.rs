//! What wells, farms, bridges and wagons share: people, beasts, wheels, walls with light from the left.
//! Everything stands on its `y`; up is less than that, as on the screen.

use super::pen::{Pen, shade};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};

/// The outline of a drawing that is about 2.4 wide.
pub const W: f32 = 0.055;
/// Lines inside of it.
pub const FINE: f32 = 0.032;

pub fn pts(way: &[(f32, f32)]) -> Vec<Pos2> {
    way.iter().map(|(x, y)| pos2(*x, *y)).collect()
}
pub fn soft(way: &[(f32, f32)]) -> Vec<Pos2> {
    Pen::smooth(&pts(way))
}
/// A closed edge with round corners.
pub fn rounded(way: &[(f32, f32)], r: f32) -> Vec<Pos2> {
    let way = pts(way);
    let n = way.len();
    let mut out = vec![];
    for (i, b) in way.iter().enumerate() {
        let to = |c: Pos2| {
            let d = c - *b;
            *b + d.normalized() * r.min(d.length() * 0.48)
        };
        let (a, c) = (to(way[(i + n - 1) % n]), to(way[(i + 1) % n]));
        for k in 0..=4 {
            let t = k as f32 / 4.0;
            let (from, next) = (a + (*b - a) * t, *b + (c - *b) * t);
            out.push(from + (next - from) * t);
        }
    }
    out
}

/// The colour without sun, for everything one can build with.
pub fn dark(color: Tone) -> Tone {
    match color {
        Tone::Wall => Tone::Rock,
        Tone::Wood => Tone::Coal,
        Tone::Iron => Tone::Coal,
        Tone::Lava => Tone::Roof,
        Tone::Shallow => Tone::Sea,
        Tone::Sea => Tone::Deep,
        Tone::Deep => Tone::Blue,
        Tone::Smoke => Tone::Rock,
        other => shade(other),
    }
}
/// The part of an area that is right of `x`.
fn right_of(edge: &[Pos2], x: f32) -> Vec<Pos2> {
    let mut out = vec![];
    for (i, a) in edge.iter().enumerate() {
        let b = edge[(i + 1) % edge.len()];
        if a.x >= x {
            out.push(*a);
        }
        if (a.x >= x) != (b.x >= x) {
            out.push(*a + (b - *a) * ((x - a.x) / (b.x - a.x)));
        }
    }
    out
}
/// An area with an outline, darker right of `cut`.
pub fn solid(p: &mut Pen, edge: &[Pos2], color: Tone, cut: f32, width: f32) {
    p.under(edge, color);
    let side = right_of(edge, cut);
    if side.len() > 2 && dark(color) != color {
        p.under(&side, dark(color));
    }
    p.ring(edge, width, Tone::Ink);
}
pub fn form(p: &mut Pen, edge: &[(f32, f32)], color: Tone, cut: f32) {
    solid(p, &pts(edge), color, cut, W);
}
/// A wall, a box: from its lower left corner.
pub fn block(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, color: Tone) {
    solid(p, &Pen::block(x, y - h, w, h), color, x + w * 0.72, W);
}
/// The same without outline: doors, windows, stripes.
pub fn plain(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, color: Tone) {
    p.area(&Pen::block(x, y - h, w, h), color);
}
/// Something round with a dark sickle at its right.
pub fn ball(p: &mut Pen, x: f32, y: f32, r: (f32, f32), color: Tone) {
    let edge = Pen::oval(pos2(x, y), vec2(r.0, r.1));
    p.under(&edge, color);
    if dark(color) != color {
        let arc = |k: f32, i: i32| {
            let a = i as f32 / 10.0 * 1.9 - 0.75;
            pos2(x + a.cos() * r.0 * k - (1.0 - k) * r.0 * 0.4, y + a.sin() * r.1 * (0.4 + 0.6 * k))
        };
        let sickle: Vec<_> =
            (0..=10).map(|i| arc(1.0, i)).chain((0..=10).rev().map(|i| arc(0.62, i))).collect();
        p.under(&sickle, dark(color));
    }
    p.ring(&edge, W, Tone::Ink);
}
pub fn dot(p: &mut Pen, x: f32, y: f32, r: f32, color: Tone) {
    let edge: Vec<_> =
        (0..12).map(|i| i as f32 / 12.0 * TAU).map(|a| pos2(x + a.cos() * r, y + a.sin() * r)).collect();
    p.area(&edge, color);
}
pub fn line(p: &mut Pen, way: &[(f32, f32)], width: f32, color: Tone) {
    p.line(&pts(way), width, color);
}
/// A beam, a limb: a thick line with an edge of ink.
pub fn beam(p: &mut Pen, way: &[Pos2], width: f32, edge: f32, color: Tone) {
    let [first, second, ..] = way else { return };
    let [.., before, last] = way else { return };
    let mut ink = way.to_vec();
    ink.insert(0, *first + (*first - *second).normalized() * edge);
    ink.push(*last + (*last - *before).normalized() * edge);
    p.line(&ink, width + 2.0 * edge, Tone::Ink);
    p.line(way, width, color);
}
pub fn bar(p: &mut Pen, way: &[(f32, f32)], width: f32, color: Tone) {
    beam(p, &pts(way), width, W * 0.75, color);
}

/// The edge of a gate: half as wide as `r`, straight for `h`, then round.
pub fn arch(x: f32, y: f32, r: f32, h: f32) -> Vec<Pos2> {
    let bow = (0..=12).map(|i| i as f32 / 12.0 * PI).map(|a| pos2(x - a.cos() * r, y - h - a.sin() * r));
    [pos2(x - r, y)].into_iter().chain(bow).chain([pos2(x + r, y)]).collect()
}
/// A wall below `top`, which goes from left to right, with arches `(x, half width, spring line)`.
pub fn arcade(p: &mut Pen, top: &[Pos2], y: f32, opens: &[(f32, f32, f32)], color: Tone) {
    let (Some(first), Some(last)) = (top.first(), top.last()) else { return };
    let mut edge = top.to_vec();
    edge.push(pos2(last.x, y));
    for (x, r, spring) in opens.iter().rev() {
        edge.extend(arch(*x, y, *r, y - spring).into_iter().rev());
    }
    edge.push(pos2(first.x, y));
    p.under(&edge, color);
    for (x, r, spring) in opens {
        plain(p, x - r - r * 0.22, y, r * 0.22, y - spring, dark(color));
    }
    plain(p, last.x - 0.08, y, 0.08, y - last.y, dark(color));
    p.ring(&edge, W, Tone::Ink);
}
/// Something round that stands: a well, a silo, a barrel. One looks into it a little.
pub fn drum(p: &mut Pen, at: (f32, f32), r: f32, h: f32, color: Tone, inside: Tone) {
    let ((x, y), flat) = (at, r * 0.24);
    let low = (0..=12).map(|i| i as f32 / 12.0 * PI).map(|a| pos2(x + a.cos() * r, y + a.sin() * flat));
    let edge: Vec<_> = [pos2(x - r, y - h), pos2(x + r, y - h)].into_iter().chain(low).collect();
    solid(p, &edge, color, x + r * 0.4, W);
    p.shape(&Pen::oval(pos2(x, y - h), vec2(r, flat)), color, W);
    p.area(&Pen::oval(pos2(x, y - h), vec2(r * 0.74, flat * 0.66)), inside);
}
/// Joints between stones, here and there.
pub fn bricks(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, rows: usize) {
    let high = h / rows as f32;
    for row in 0..rows {
        let low = y - high * (row as f32 + 0.25);
        let from = x + w * (0.08 + 0.5 * (row % 2) as f32 + p.between(0.0, 0.08));
        let long = w * 0.28;
        line(p, &[(from, low), (from + long, low)], FINE * 0.8, Tone::Soft);
        line(p, &[(from + long * 0.5, low), (from + long * 0.5, low - high * 0.55)], FINE * 0.8, Tone::Soft);
    }
}

/// Flat ground below a scene.
pub fn ground(p: &mut Pen, x: f32, y: f32, r: f32, color: Tone) {
    let edge = p.blob(pos2(x, y), vec2(r, r * 0.11), 0.12, 40);
    p.area(&edge, color);
}
pub fn pool(p: &mut Pen, x: f32, y: f32, r: (f32, f32)) {
    let edge = p.blob(pos2(x, y), vec2(r.0, r.1), 0.1, 40);
    p.shape(&edge, Tone::Sea, W);
    p.waves(pos2(x, y), vec2(r.0, r.1) * 0.6, 4, r.0 * 0.13, Tone::Foam);
}
/// Running water from the left to the right, without banks.
pub fn river(p: &mut Pen, x: f32, y: f32, half: f32, deep: f32) {
    let edge: Vec<_> = (0..=24)
        .map(|i| i as f32 / 12.0 - 1.0)
        .map(|t| pos2(x + t * half, y + (t * half * 9.0).sin() * 0.03))
        .chain([pos2(x + half * 0.92, y + deep), pos2(x - half * 0.92, y + deep)])
        .collect();
    p.area(&edge, Tone::Sea);
    p.waves(pos2(x, y + deep * 0.55), vec2(half * 0.75, deep * 0.3), 5, 0.13, Tone::Foam);
}
pub fn bucket(p: &mut Pen, x: f32, y: f32, s: f32) {
    let way = soft(&[(x - s * 0.5, y - s), (x, y - s * 1.55), (x + s * 0.5, y - s)]);
    p.line(&way, FINE, Tone::Ink);
    let edge = [(x - s * 0.52, y - s), (x + s * 0.52, y - s), (x + s * 0.38, y), (x - s * 0.38, y)];
    solid(p, &pts(&edge), Tone::Earth, x + s * 0.15, FINE * 1.2);
    line(p, &[(x - s * 0.46, y - s * 0.62), (x + s * 0.46, y - s * 0.62)], FINE, Tone::Ink);
}
/// A small cloud of steam or smoke.
pub fn puff(p: &mut Pen, x: f32, y: f32, r: f32, color: Tone) {
    let edge: Vec<_> = (0..30)
        .map(|i| i as f32 / 30.0 * TAU)
        .map(|a| (a, r * (0.84 + 0.2 * (a * 2.5 + x * 3.0).sin().abs())))
        .map(|(a, r)| pos2(x + a.cos() * r, y + a.sin() * r * 0.8))
        .collect();
    p.shape(&edge, color, FINE);
}
pub fn sparkle(p: &mut Pen, x: f32, y: f32, r: f32, color: Tone) {
    let edge: Vec<_> = (0..8)
        .map(|i| (i as f32 / 8.0 * TAU, if i % 2 == 0 { r } else { r * 0.3 }))
        .map(|(a, r)| pos2(x + a.cos() * r, y + a.sin() * r))
        .collect();
    p.area(&edge, color);
}
pub fn fence(p: &mut Pen, from: (f32, f32), to: (f32, f32), h: f32, posts: usize) {
    let on = |i: usize| {
        let t = i as f32 / (posts - 1) as f32;
        (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t)
    };
    for k in [0.4, 0.8] {
        bar(p, &[(from.0, from.1 - h * k), (to.0, to.1 - h * k)], h * 0.1, Tone::Earth);
    }
    for (x, y) in (0..posts).map(on) {
        bar(p, &[(x, y), (x, y - h)], h * 0.13, Tone::Earth);
    }
}
pub fn flag(p: &mut Pen, x: f32, y: f32, h: f32, color: Tone) {
    line(p, &[(x, y), (x, y - h)], W * 0.8, Tone::Ink);
    solid(p, &pts(&[(x, y - h), (x + h * 0.6, y - h * 0.78), (x, y - h * 0.56)]), color, x + h, FINE);
}

/// A wheel with spokes.
pub fn wheel(p: &mut Pen, x: f32, y: f32, r: f32, spokes: usize, color: Tone) {
    for i in 0..spokes {
        let a = (i as f32 + 0.25) / spokes as f32 * PI;
        let (dx, dy) = (a.cos() * r, a.sin() * r);
        line(p, &[(x - dx, y - dy), (x + dx, y + dy)], r * 0.13, Tone::Ink);
    }
    let edge = Pen::oval(pos2(x, y), Vec2::splat(r * 0.9));
    p.ring(&edge, r * 0.3, Tone::Ink);
    p.ring(&edge, r * 0.14, color);
    dot(p, x, y, r * 0.2, Tone::Ink);
    dot(p, x, y, r * 0.1, color);
}

pub enum Hat {
    Hair(Tone),
    Hood(Tone),
    Brim(Tone),
}
/// Somebody from the hip upwards; the hands are seen from there, in parts of the size.
pub fn torso(p: &mut Pen, at: (f32, f32), s: f32, coat: Tone, hat: &Hat, hands: [(f32, f32); 2]) {
    let q = |x: f32, y: f32| pos2(at.0 + x * s, at.1 + y * s);
    let edge = (s * 0.045).max(0.03);
    let body = [q(-0.13, -0.45), q(0.13, -0.45), q(0.2, 0.0), q(-0.2, 0.0)];
    solid(p, &body, coat, at.0 + s * 0.06, edge);
    for (side, (x, y)) in [-0.11, 0.11].into_iter().zip(hands) {
        let elbow = q((side + x) * 0.55 + side * 0.5, (y - 0.38) * 0.5 + 0.05);
        beam(p, &Pen::smooth(&[q(side, -0.38), elbow, q(x, y)]), s * 0.07, edge * 0.7, coat);
        p.area(&Pen::oval(q(x, y), Vec2::splat(s * 0.05)), Tone::Skin);
    }
    let head = Pen::oval(q(0.0, -0.58), vec2(0.135, 0.145) * s);
    match hat {
        Hat::Hair(color) => {
            p.shape(&head, Tone::Skin, edge);
            let cap: Vec<_> = (0..=8)
                .map(|i| PI + i as f32 / 8.0 * PI)
                .map(|a| q(a.cos() * 0.15, -0.6 + a.sin() * 0.14))
                .chain([q(0.05, -0.64), q(-0.07, -0.63)])
                .collect();
            p.shape(&cap, *color, edge * 0.6);
        }
        Hat::Hood(color) => {
            let hood = [
                (-0.19, -0.42),
                (-0.2, -0.62),
                (-0.11, -0.77),
                (0.02, -0.82),
                (0.14, -0.75),
                (0.2, -0.62),
                (0.19, -0.42),
            ];
            let hood = Pen::smooth(&hood.map(|(x, y)| q(x, y)));
            p.shape(&hood, *color, edge);
            p.area(&Pen::oval(q(0.02, -0.57), vec2(0.1, 0.11) * s), Tone::Skin);
        }
        Hat::Brim(color) => {
            p.shape(&head, Tone::Skin, edge);
            p.shape(&[q(-0.13, -0.66), q(-0.09, -0.84), q(0.09, -0.84), q(0.13, -0.66)], *color, edge);
            p.shape(&Pen::oval(q(0.0, -0.66), vec2(0.25, 0.04) * s), *color, edge * 0.8);
        }
    }
}
/// Somebody standing, `s` high.
pub fn person(p: &mut Pen, at: (f32, f32), s: f32, coat: Tone, hat: &Hat, hands: [(f32, f32); 2]) {
    let q = |x: f32, y: f32| pos2(at.0 + x * s, at.1 + y * s);
    for x in [-0.08, 0.09] {
        p.line(&[q(x, -0.2), q(x, 0.0), q(x + 0.07, 0.0)], s * 0.08, Tone::Ink);
    }
    let skirt = [q(-0.18, -0.32), q(0.18, -0.32), q(0.24, -0.1), q(-0.24, -0.1)];
    solid(p, &skirt, coat, at.0 + s * 0.06, (s * 0.045).max(0.03));
    torso(p, (at.0, at.1 - s * 0.28), s, coat, hat, hands);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Beast {
    Horse,
    /// A horse in gallop.
    Runner,
    Donkey,
    Ox,
    Camel,
    Dog,
}
/// A beast from the side, `s` high at its shoulder; it looks to the left if `s` is negative.
pub fn beast(p: &mut Pen, at: (f32, f32), s: f32, kind: Beast, color: Tone) {
    let size = s.abs();
    let q = |(x, y): (f32, f32)| pos2(at.0 + x * s, at.1 + y * size);
    let edge = (size * 0.045).max(0.03);
    let legs: [[(f32, f32); 3]; 4] = match kind {
        Beast::Runner | Beast::Dog => [
            [(-0.38, -0.6), (-0.72, -0.42), (-1.0, -0.14)],
            [(0.3, -0.6), (0.72, -0.56), (0.86, -0.22)],
            [(-0.34, -0.6), (-0.52, -0.3), (-0.78, -0.02)],
            [(0.34, -0.6), (0.72, -0.4), (1.04, -0.3)],
        ],
        _ => [
            [(-0.28, -0.6), (-0.22, -0.3), (-0.26, 0.0)],
            [(0.24, -0.6), (0.2, -0.3), (0.16, 0.0)],
            [(-0.44, -0.6), (-0.5, -0.3), (-0.46, 0.0)],
            [(0.4, -0.6), (0.42, -0.3), (0.4, 0.0)],
        ],
    };
    let tail = match kind {
        Beast::Runner => [(-0.5, -0.78), (-0.8, -0.86), (-1.05, -0.66)],
        Beast::Dog => [(-0.45, -0.78), (-0.68, -1.0), (-0.52, -1.14)],
        _ => [(-0.5, -0.8), (-0.68, -0.6), (-0.66, -0.3)],
    };
    let hair = match kind {
        Beast::Horse | Beast::Runner => Tone::Ink,
        _ => color,
    };
    beam(p, &Pen::smooth(&tail.map(q)), size * 0.07, edge * 0.8, hair);
    for (i, leg) in legs.into_iter().enumerate() {
        let tone = match color {
            Tone::Autumn if i < 2 => Tone::Wood,
            _ if i < 2 => dark(color),
            _ => color,
        };
        beam(p, &leg.map(q), size * 0.1, edge * 0.8, tone);
    }
    let body: &[(f32, f32)] = match kind {
        Beast::Horse | Beast::Runner | Beast::Donkey => &[
            (-0.52, -0.84),
            (-0.2, -0.9),
            (0.15, -0.9),
            (0.34, -1.08),
            (0.5, -1.4),
            (0.64, -1.44),
            (0.9, -1.16),
            (0.84, -1.04),
            (0.66, -1.12),
            (0.58, -0.9),
            (0.5, -0.58),
            (0.1, -0.46),
            (-0.35, -0.5),
            (-0.56, -0.62),
        ],
        Beast::Ox => &[
            (-0.6, -0.88),
            (-0.2, -0.94),
            (0.2, -1.06),
            (0.45, -1.02),
            (0.68, -1.04),
            (0.84, -0.92),
            (0.98, -0.66),
            (0.86, -0.56),
            (0.68, -0.66),
            (0.5, -0.42),
            (0.0, -0.34),
            (-0.5, -0.44),
            (-0.64, -0.65),
        ],
        Beast::Camel => &[
            (-0.52, -0.84),
            (-0.28, -1.0),
            (-0.04, -1.36),
            (0.2, -1.0),
            (0.42, -0.86),
            (0.58, -0.96),
            (0.66, -1.36),
            (0.8, -1.56),
            (1.08, -1.44),
            (1.06, -1.33),
            (0.86, -1.3),
            (0.8, -0.86),
            (0.56, -0.58),
            (0.1, -0.54),
            (-0.4, -0.56),
            (-0.58, -0.68),
        ],
        Beast::Dog => &[
            (-0.5, -0.82),
            (0.0, -0.84),
            (0.36, -0.94),
            (0.5, -1.14),
            (0.7, -1.16),
            (0.98, -0.98),
            (0.92, -0.88),
            (0.66, -0.84),
            (0.5, -0.54),
            (0.1, -0.5),
            (-0.3, -0.56),
            (-0.52, -0.62),
        ],
    };
    for (x, high) in match kind {
        Beast::Donkey => [(0.5, 0.42), (0.6, 0.36)],
        Beast::Ox | Beast::Camel => [(0.68, 0.1), (0.7, 0.1)],
        _ => [(0.5, 0.18), (0.58, 0.18)],
    } {
        let y = body.iter().map(|b| b.1).fold(0.0, f32::min) + 0.1;
        p.shape(&[(x - 0.05, y), (x - 0.06, y - high), (x + 0.07, y)].map(q), color, edge * 0.8);
    }
    let round = super::edge::closed(body);
    let round: Vec<_> = round.iter().map(|b| q((b.x, b.y))).collect();
    p.shape(&round, color, edge);
    match kind {
        Beast::Horse | Beast::Runner => {
            p.line(
                &Pen::smooth(&[(0.52, -1.44), (0.36, -1.14), (0.14, -0.94)].map(q)),
                size * 0.11,
                Tone::Ink,
            );
        }
        Beast::Ox => {
            let horn = Pen::smooth(&[(0.68, -1.02), (0.8, -1.18), (0.72, -1.36)].map(q));
            beam(p, &horn, size * 0.05, edge * 0.7, Tone::Wall);
        }
        Beast::Dog => {
            let low = [(0.92, -0.88), (0.66, -0.84), (0.5, -0.54), (0.1, -0.5), (0.3, -0.64), (0.6, -0.96)];
            p.area(&low.map(q), Tone::Snow);
            p.area(&Pen::oval(q((0.95, -0.96)), Vec2::splat(size * 0.05)), Tone::Ink);
        }
        _ => {}
    }
    let (x, y) = match kind {
        Beast::Ox => (0.76, -0.84),
        Beast::Camel => (0.84, -1.43),
        Beast::Dog => (0.72, -1.04),
        _ => (0.66, -1.28),
    };
    p.area(&Pen::oval(q((x, y)), Vec2::splat(size * 0.035)), Tone::Ink);
}
/// A sheep or a lamb.
pub fn sheep(p: &mut Pen, at: (f32, f32), s: f32) {
    let size = s.abs();
    let q = |x: f32, y: f32| pos2(at.0 + x * s, at.1 + y * size);
    for x in [-0.32, -0.16, 0.14, 0.3] {
        p.line(&[q(x, -0.3), q(x, 0.0)], size * 0.09, Tone::Ink);
    }
    let wool: Vec<_> = (0..40)
        .map(|i| i as f32 / 40.0 * TAU)
        .map(|a| (a, 0.9 + 0.16 * (a * 5.0).sin().abs()))
        .map(|(a, r)| q(a.cos() * r * 0.52, -0.56 + a.sin() * r * 0.36))
        .collect();
    p.shape(&wool, Tone::Snow, size * 0.05);
    p.area(
        &[q(0.38, -0.84), q(0.5, -0.92), q(0.68, -0.84), q(0.8, -0.58), q(0.66, -0.48), q(0.46, -0.6)],
        Tone::Coal,
    );
    p.line(&[q(0.48, -0.8), q(0.32, -0.72)], size * 0.09, Tone::Coal);
}
