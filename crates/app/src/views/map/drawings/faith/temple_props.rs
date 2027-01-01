//! What the drawings of faith, ruins, graves and mines share. Here `y` counts upwards from the ground,
//! and things are given by the middle of their foot.

use super::edge;
use super::pen::{Pen, shade};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};

/// The outline of a large shape in a drawing that is about 2.2 wide.
pub const INK: f32 = 0.045;
/// The outline of small things, and lines inside of large ones.
pub const FINE: f32 = 0.025;

pub type Spot = (f32, f32);

pub fn at(x: f32, y: f32) -> Pos2 {
    pos2(x, -y)
}
pub fn way(points: &[Spot]) -> Vec<Pos2> {
    points.iter().map(|(x, y)| at(*x, *y)).collect()
}
/// The colour of the side without sun, also for those the pen leaves as they are.
pub fn dark(color: Tone) -> Tone {
    match color {
        Tone::Wall => Tone::Rock,
        Tone::Wood => Tone::DarkEarth,
        Tone::DarkEarth | Tone::Iron => Tone::Coal,
        Tone::Sea => Tone::Deep,
        Tone::Ice => Tone::Sea,
        Tone::Deep => Tone::Blue,
        Tone::Lava => Tone::Roof,
        Tone::Smoke => Tone::Rock,
        other => shade(other),
    }
}

// --- plain shapes ----------------------------------------------------------------------

/// Any shape with an outline.
pub fn poly(p: &mut Pen, edge: &[Spot], color: Tone, line: f32) {
    p.shape(&way(edge), color, line);
}
/// Any shape without one.
pub fn flat(p: &mut Pen, edge: &[Spot], color: Tone) {
    p.area(&way(edge), color);
}
/// A shape whose part without sun is given, too.
pub fn lit(p: &mut Pen, edge: &[Spot], shadow: &[Spot], color: Tone, line: f32) {
    p.under(&way(edge), color);
    p.area(&way(shadow), dark(color));
    p.ring(&way(edge), line, Tone::Ink);
}
/// A soft shape through these points.
pub fn soft(p: &mut Pen, edge: &[Spot], color: Tone, line: f32) {
    p.shape(&curve(edge), color, line);
}
pub fn curve(edge: &[Spot]) -> Vec<Pos2> {
    edge::closed(&edge.iter().map(|(x, y)| (*x, -*y)).collect::<Vec<_>>())
}
pub fn stroke(p: &mut Pen, points: &[Spot], width: f32, color: Tone) {
    p.line(&way(points), width, color);
}
/// A soft line.
pub fn bow(p: &mut Pen, points: &[Spot], width: f32, color: Tone) {
    p.line(&Pen::smooth(&way(points)), width, color);
}
/// A beam or a limb: a coloured line with an outline.
pub fn beam(p: &mut Pen, points: &[Spot], width: f32, color: Tone) {
    let points = way(points);
    let (first, last) = (points[0], points[points.len() - 1]);
    let (a, b) = ((first - points[1]).normalized(), (last - points[points.len() - 2]).normalized());
    let mut long = points.clone();
    let end = long.len() - 1;
    long[0] = first + a * FINE;
    long[end] = last + b * FINE;
    p.line(&long, width + 2.0 * FINE, Tone::Ink);
    p.line(&points, width, color);
}
pub fn slab(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, color: Tone, line: f32) {
    p.shape(&Pen::block(x - w / 2.0, -y - h, w, h), color, line);
}
/// A slab without an outline.
pub fn patch(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, color: Tone) {
    p.area(&Pen::block(x - w / 2.0, -y - h, w, h), color);
}
/// A standing block with its dark side.
pub fn wall(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, color: Tone, line: f32) {
    let (l, r, t) = (x - w / 2.0, x + w / 2.0, y + h);
    let s = r - w * 0.28;
    lit(p, &[(l, y), (r, y), (r, t), (l, t)], &[(s, y), (r, y), (r, t), (s, t)], color, line);
}
pub fn disc(p: &mut Pen, x: f32, y: f32, r: Spot, color: Tone, line: f32) {
    p.shape(&Pen::oval(at(x, y), vec2(r.0, r.1)), color, line);
}
pub fn dot(p: &mut Pen, x: f32, y: f32, r: f32, color: Tone) {
    p.area(&Pen::oval(at(x, y), Vec2::splat(r)), color);
}
/// A flat piece of ground below things.
pub fn ground(p: &mut Pen, x: f32, y: f32, r: Spot, color: Tone) {
    p.area(&Pen::oval(at(x, y), vec2(r.0, r.1)), color);
}
/// Round things that have grown together, with one outline: smoke, ivy, bushes.
pub fn puffs(p: &mut Pen, spots: &[(f32, f32, f32)], color: Tone, line: f32) {
    for (x, y, r) in spots {
        dot(p, *x, *y, r + line, Tone::Ink);
    }
    for (x, y, r) in spots {
        dot(p, *x, *y, *r, color);
    }
}
/// A body that is the same left and right, from half widths and heights between 0 and 1.
pub fn turned(p: &mut Pen, x: f32, y: f32, size: Spot, side: &[Spot], color: Tone, line: f32) {
    body(p, x, y, size, &way(side), color, line);
}
/// The same with a soft side: domes, onions, bells.
pub fn round(p: &mut Pen, x: f32, y: f32, size: Spot, side: &[Spot], color: Tone, line: f32) {
    body(p, x, y, size, &Pen::smooth(&way(side)), color, line);
}
fn body(p: &mut Pen, x: f32, y: f32, size: Spot, side: &[Pos2], color: Tone, line: f32) {
    let to = |s: f32| move |q: &Pos2| at(x + s * q.x * size.0 / 2.0, y - q.y * size.1);
    let edge: Vec<_> = side.iter().map(to(1.0)).chain(side.iter().rev().map(to(-1.0))).collect();
    p.under(&edge, color);
    let shadow: Vec<_> = side.iter().map(to(1.0)).chain(side.iter().rev().map(to(0.4))).collect();
    p.area(&shadow, dark(color));
    p.ring(&edge, line, Tone::Ink);
}
pub const DOME: [Spot; 6] = [(1.0, 0.0), (0.97, 0.3), (0.82, 0.62), (0.55, 0.86), (0.25, 0.97), (0.0, 1.0)];
pub const ONION: [Spot; 7] =
    [(0.62, 0.0), (0.95, 0.2), (0.98, 0.4), (0.6, 0.64), (0.22, 0.8), (0.07, 0.92), (0.0, 1.0)];

// --- openings --------------------------------------------------------------------------

/// The line of an arch from its left foot over its top to its right foot.
pub fn arch_way(x: f32, y: f32, w: f32, h: f32, pointed: bool) -> Vec<Spot> {
    let r = w / 2.0;
    let high = if pointed { w * 0.8 } else { r };
    let over = (0..=10).map(|i| i as f32 / 10.0).map(|t| {
        if pointed {
            // Two arcs that meet at the tip.
            let side = if t < 0.5 { -1.0 } else { 1.0 };
            let (up, out) = ((1.0 - (1.0 - 2.0 * t).abs()) * PI / 3.0).sin_cos();
            (x + side * r * (2.0 * out - 1.0), y + h - high + high * up / (PI / 3.0).sin())
        } else {
            (x - (t * PI).cos() * r, y + h - high + (t * PI).sin() * high)
        }
    });
    [(x - r, y)].into_iter().chain(over).chain([(x + r, y)]).collect()
}
/// A door or window with a round top.
pub fn arch(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, color: Tone) {
    flat(p, &arch_way(x, y, w, h, false), color);
}
/// A door or window with a pointed top.
pub fn gothic(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, color: Tone) {
    flat(p, &arch_way(x, y, w, h, true), color);
}
/// A wall on `y` one can look through: `top` is its edge from the left foot to the right foot, `holes`
/// are its arches from left to right, each with middle, width, height.
pub fn opened(p: &mut Pen, top: &[Spot], y: f32, holes: &[Hole], color: Tone, line: f32) {
    let mut edge = top.to_vec();
    for (x, w, h, pointed) in holes.iter().rev() {
        edge.extend(arch_way(*x, y, *w, *h, *pointed).into_iter().rev());
    }
    p.under(&way(&edge), color);
    for (x, w, h, pointed) in holes {
        // The inner side of the arch.
        let all = arch_way(*x, y, *w, *h, *pointed);
        let half = &all[..=all.len() / 2];
        let deep = half.iter().rev().map(|(a, b)| (a + (x - a) * 0.34, *b));
        p.area(&way(&half.iter().copied().chain(deep).collect::<Vec<_>>()), dark(color));
    }
    p.ring(&way(&edge), line, Tone::Ink);
}
pub type Hole = (f32, f32, f32, bool);

// --- parts of buildings ----------------------------------------------------------------

/// A column with foot and head.
pub fn column(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, color: Tone) {
    wall(p, x, y, w, h, color, FINE);
    slab(p, x, y, w * 1.35, h * 0.06, color, FINE);
    slab(p, x, y + h * 0.92, w * 1.45, h * 0.08, color, FINE);
}
/// Steps that get narrower, and how high they are together.
pub fn steps(p: &mut Pen, x: f32, y: f32, w: f32, count: usize, color: Tone) -> f32 {
    const HIGH: f32 = 0.09;
    for i in 0..count {
        slab(p, x, y + i as f32 * HIGH, w - i as f32 * 0.16, HIGH, color, FINE);
    }
    y + count as f32 * HIGH
}
/// A three-cornered roof or gable with its dark half.
pub fn gable(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, color: Tone, line: f32) {
    let (l, r, tip) = ((x - w / 2.0, y), (x + w / 2.0, y), (x, y + h));
    lit(p, &[l, r, tip], &[(x + w * 0.16, y), r, tip], color, line);
}
/// Short lines of a wall here and there.
pub fn bricks(p: &mut Pen, spots: &[Spot], size: f32, color: Tone) {
    for (x, y) in spots {
        stroke(p, &[(x - size, *y), (x + size, *y), (x + size, y - size * 0.8)], FINE * 0.8, color);
    }
}
/// A cross standing on its foot.
pub fn cross(p: &mut Pen, x: f32, y: f32, h: f32, color: Tone, line: f32) {
    let (a, b) = (h * 0.09, h * 0.3);
    let (low, up) = (y + h * 0.56, y + h * 0.74);
    let half = [(a, y), (a, low), (b, low), (b, up), (a, up), (a, y + h)];
    let edge: Vec<_> =
        half.iter().map(|(u, v)| (x + u, *v)).chain(half.iter().rev().map(|(u, v)| (x - u, *v))).collect();
    poly(p, &edge, color, line);
}
/// A thin cross of metal on a roof.
pub fn spire_cross(p: &mut Pen, x: f32, y: f32, h: f32, width: f32) {
    stroke(p, &[(x, y), (x, y + h)], width, Tone::Ink);
    stroke(p, &[(x - h * 0.28, y + h * 0.66), (x + h * 0.28, y + h * 0.66)], width, Tone::Ink);
}
/// A pennant that flies to the right.
pub fn pennant(p: &mut Pen, x: f32, y: f32, h: f32, size: f32, color: Tone) {
    stroke(p, &[(x, y), (x, y + h)], FINE * 1.3, Tone::Ink);
    poly(p, &[(x, y + h), (x + size, y + h - size * 0.25), (x, y + h - size * 0.55)], color, FINE * 0.7);
}

// --- fire, people, plants --------------------------------------------------------------

pub fn flame(p: &mut Pen, x: f32, y: f32, h: f32) {
    let to = |s: f32, e: &[Spot]| e.iter().map(|(a, b)| (x + a * h * s, y + b * h * s)).collect::<Vec<_>>();
    let edge = [
        (0.0, 0.0),
        (-0.26, 0.1),
        (-0.3, 0.36),
        (-0.12, 0.66),
        (-0.04, 1.0),
        (0.14, 0.72),
        (0.18, 0.52),
        (0.3, 0.34),
        (0.22, 0.08),
    ];
    soft(p, &to(1.0, &edge), Tone::Lava, h * 0.05);
    p.area(&curve(&to(0.56, &edge)), Tone::Gold);
}
/// Smoke that rises and drifts to the right.
pub fn smoke(p: &mut Pen, x: f32, y: f32, s: f32) {
    let spots = [(0.0, 0.0, 0.1), (0.06, 0.2, 0.14), (0.2, 0.42, 0.18), (0.44, 0.6, 0.2), (0.7, 0.68, 0.15)];
    puffs(p, &spots.map(|(a, b, r)| (x + a * s, y + b * s, r * s)), Tone::Smoke, FINE);
}
/// Somebody in a long coat.
pub fn figure(p: &mut Pen, x: f32, y: f32, h: f32, coat: Tone) {
    let line = h * 0.055;
    let side = [(1.0, 0.0), (0.7, 0.6), (0.62, 0.86), (0.3, 1.0)];
    turned(p, x, y, (h * 0.46, h * 0.76), &side, coat, line);
    disc(p, x, y + h * 0.86, (h * 0.13, h * 0.14), Tone::Skin, line);
}
/// Somebody at work with a pick over the shoulder; `side` is 1 when he looks to the right.
pub fn miner(p: &mut Pen, x: f32, y: f32, h: f32, side: f32, coat: Tone) {
    let q = |a: f32, b: f32| (x + a * h * side, y + b * h);
    let line = h * 0.05;
    for a in [-0.1, 0.1] {
        beam(p, &[q(a, 0.02), q(a * 0.6, 0.36)], h * 0.09, Tone::Coal);
    }
    let (head, grip) = (q(-0.3, 0.98), q(0.28, 0.42));
    poly(p, &[q(-0.17, 0.32), q(0.17, 0.32), q(0.19, 0.7), q(-0.19, 0.7)], coat, line);
    beam(p, &[grip, head], h * 0.04, Tone::Wood);
    bow(p, &[q(-0.52, 0.78), q(-0.32, 0.99), q(-0.06, 1.08)], h * 0.1, Tone::Ink);
    beam(p, &[q(0.12, 0.64), q(0.3, 0.46)], h * 0.07, coat);
    disc(p, x + 0.05 * h * side, y + 0.82 * h, (h * 0.13, h * 0.13), Tone::Skin, line);
    poly(p, &[q(-0.14, 0.85), q(0.26, 0.85), q(0.17, 0.96), q(0.05, 1.01), q(-0.1, 0.96)], Tone::Gold, line);
}
pub fn flowers(p: &mut Pen, spots: &[Spot], r: f32, color: Tone) {
    for (x, y) in spots {
        stroke(p, &[(*x, y - r * 3.0), (*x, *y)], r * 0.5, Tone::DarkLeaf);
        dot(p, *x, *y, r, color);
    }
}
pub fn tufts(p: &mut Pen, spots: &[Spot], size: f32, color: Tone) {
    for (x, y) in spots {
        p.tuft(at(*x, *y), size, color);
    }
}
pub fn stones(p: &mut Pen, spots: &[(f32, f32, f32)], color: Tone) {
    for (x, y, size) in spots {
        p.stone(at(*x, *y), *size, color);
    }
}

// --- graves ----------------------------------------------------------------------------

/// A gravestone with a round head.
pub fn headstone(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, color: Tone, line: f32) {
    let edge = arch_way(x, y, w, h, false);
    let shadow: Vec<_> = edge[7..]
        .iter()
        .copied()
        .chain(edge[7..].iter().rev().map(|(a, b)| (x + (a - x) * 0.45, *b - w * 0.03)))
        .collect();
    lit(p, &edge, &shadow, color, line);
}
pub fn skull(p: &mut Pen, x: f32, y: f32, s: f32) {
    let q = |a: f32, b: f32| (x + a * s, y + b * s);
    let edge = [
        q(-0.28, 0.0),
        q(0.28, 0.0),
        q(0.3, 0.26),
        q(0.5, 0.42),
        q(0.46, 0.8),
        q(0.2, 1.0),
        q(-0.2, 1.0),
        q(-0.46, 0.8),
        q(-0.5, 0.42),
        q(-0.3, 0.26),
    ];
    poly(p, &edge, Tone::Snow, s * 0.07);
    for a in [-0.22, 0.22] {
        dot(p, x + a * s, y + 0.5 * s, s * 0.13, Tone::Ink);
    }
    flat(p, &[q(-0.06, 0.26), q(0.06, 0.26), q(0.0, 0.38)], Tone::Ink);
    for a in [-0.1, 0.1] {
        stroke(p, &[q(a, 0.0), q(a, 0.16)], s * 0.05, Tone::Ink);
    }
}
pub fn candle(p: &mut Pen, x: f32, y: f32, h: f32) {
    slab(p, x, y, h * 0.24, h * 0.62, Tone::Snow, h * 0.06);
    flame(p, x, y + h * 0.66, h * 0.4);
}

// --- mines -----------------------------------------------------------------------------

/// The dark way into a mountain between three timbers.
pub fn portal(p: &mut Pen, x: f32, y: f32, w: f32, h: f32) {
    let r = w / 2.0;
    flat(p, &[(x - r, y), (x + r, y), (x + r * 0.86, y + h), (x - r * 0.86, y + h)], Tone::Ink);
    for s in [-1.0, 1.0] {
        beam(p, &[(x + s * r, y), (x + s * r * 0.86, y + h)], w * 0.13, Tone::Wood);
    }
    beam(p, &[(x - r * 1.25, y + h), (x + r * 1.25, y + h)], w * 0.15, Tone::Earth);
}
/// Rails that come towards us out of a portal at `y`.
pub fn rails(p: &mut Pen, x: f32, y: f32, w: f32, long: f32) {
    let on = |t: f32, s: f32| (x + s * w * (0.5 + 0.5 * t), y - long * t);
    for t in [0.14, 0.38, 0.64, 0.92] {
        stroke(p, &[on(t, -1.35), on(t, 1.35)], 0.03 + 0.03 * t, Tone::DarkEarth);
    }
    for s in [-1.0, 1.0] {
        stroke(p, &[on(0.0, s), on(1.0, s)], 0.04, Tone::Ink);
    }
}
/// A wheel with spokes, seen from its side.
pub fn wheel(p: &mut Pen, x: f32, y: f32, r: f32, color: Tone) {
    for i in 0..4 {
        let (b, a) = (i as f32 * TAU / 8.0 + 0.2).sin_cos();
        stroke(p, &[(x - a * r, y - b * r), (x + a * r, y + b * r)], r * 0.11, Tone::Ink);
    }
    let edge = Pen::oval(at(x, y), Vec2::splat(r));
    p.ring(&edge, r * 0.3, Tone::Ink);
    p.ring(&edge, r * 0.14, color);
    dot(p, x, y, r * 0.2, Tone::Ink);
}
/// A cart for rails, `s` wide, with what is in it.
pub fn cart(p: &mut Pen, x: f32, y: f32, s: f32, load: Tone) {
    let q = |a: f32, b: f32| (x + a * s, y + b * s);
    let line = (s * 0.045).max(0.018);
    let lumps = [(-0.26, 0.72, 0.13), (0.24, 0.72, 0.14), (0.0, 0.8, 0.17)];
    for (a, b, r) in lumps {
        let (a, b) = q(a, b);
        p.stone(at(a, b), r * s, load);
    }
    let edge = [q(-0.5, 0.7), q(0.5, 0.7), q(0.36, 0.2), q(-0.36, 0.2)];
    lit(p, &edge, &[q(0.24, 0.7), q(0.5, 0.7), q(0.36, 0.2), q(0.18, 0.2)], Tone::Iron, line);
    stroke(p, &[q(-0.54, 0.7), q(0.54, 0.7)], line * 2.2, Tone::Ink);
    for a in [-0.22, 0.22] {
        let (a, b) = q(a, 0.13);
        disc(p, a, b, (s * 0.12, s * 0.12), Tone::DarkRock, line);
        dot(p, a, b, s * 0.035, Tone::Ink);
    }
}
/// A pick: its handle from foot to head, `size` is the width of its iron.
pub fn pick(p: &mut Pen, foot: Spot, head: Spot, size: f32) {
    let d = (at(head.0, head.1) - at(foot.0, foot.1)).normalized();
    let side = d.rot90();
    let q = |a: f32, b: f32| at(head.0, head.1) + (side * a + d * b) * size;
    beam(p, &[foot, head], size * 0.1, Tone::Earth);
    let outer = Pen::smooth(&[q(-0.52, -0.22), q(-0.28, 0.04), q(0.0, 0.11), q(0.28, 0.04), q(0.52, -0.22)]);
    let inner =
        Pen::smooth(&[q(0.52, -0.22), q(0.25, -0.09), q(0.0, -0.05), q(-0.25, -0.09), q(-0.52, -0.22)]);
    p.shape(&[outer, inner].concat(), Tone::Iron, size * 0.045);
}
/// A shovel with its blade at `tip`.
pub fn shovel(p: &mut Pen, tip: Spot, grip: Spot, size: f32) {
    let d = (at(grip.0, grip.1) - at(tip.0, tip.1)).normalized();
    let side = d.rot90();
    let end = at(tip.0, tip.1);
    let q = |a: f32, b: f32| end + (side * a + d * b) * size;
    let neck = end + d * size * 0.8;
    beam(p, &[(neck.x, -neck.y), grip], size * 0.15, Tone::Earth);
    let hand = at(grip.0, grip.1);
    let (a, b) = (hand - side * size * 0.24, hand + side * size * 0.24);
    beam(p, &[(a.x, -a.y), (b.x, -b.y)], size * 0.12, Tone::Wood);
    p.shape(
        &[q(0.0, 0.0), q(0.3, 0.25), q(0.34, 0.95), q(-0.34, 0.95), q(-0.3, 0.25)],
        Tone::Iron,
        size * 0.07,
    );
}
/// A crystal that grows out of `x, y` and leans.
pub fn crystal(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, lean: f32, color: Tone) {
    let q = |a: f32, b: f32| (x + a * w + b * h * lean, y + b * h);
    let edge = [q(-0.4, 0.0), q(0.4, 0.0), q(0.5, 0.7), q(0.05, 1.0), q(-0.5, 0.75)];
    lit(p, &edge, &[q(0.1, 0.0), q(0.4, 0.0), q(0.5, 0.7), q(0.05, 1.0), q(0.1, 0.68)], color, FINE);
    stroke(p, &[q(-0.28, 0.12), q(-0.32, 0.64)], w * 0.1, Tone::Foam);
}
