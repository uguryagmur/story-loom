//! What forest, jungle, grassland and swamp share: limbs, crowns, leaves, small things and beasts.
//! In all these files `y` counts upwards from the ground, and a drawing is about 2 wide.

use super::{
    edge::closed,
    pen::{Pen, shade},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};

/// The outline of large things.
pub const W: f32 = 0.042;
/// The outline of small things.
pub const THIN: f32 = 0.026;

pub type Dots<'a> = &'a [(f32, f32)];
/// A way with its width at the beginning and at the end.
pub type Limb<'a> = (Dots<'a>, f32, f32);

pub fn at(x: f32, y: f32) -> Pos2 {
    pos2(x, -y)
}
/// These dots at their place, `s` large and turned by `turn`.
pub fn on(o: Pos2, s: f32, turn: f32, dots: Dots) -> Vec<Pos2> {
    let (sin, cos) = turn.sin_cos();
    dots.iter().map(|(x, y)| o + vec2(x * cos + y * sin, x * sin - y * cos) * s).collect()
}
/// A shape with corners.
pub fn hard(p: &mut Pen, o: Pos2, s: f32, dots: Dots, color: Tone, width: f32) {
    p.shape(&on(o, s, 0.0, dots), color, width);
}
/// A round outline through the dots.
pub fn bend(o: Pos2, s: f32, dots: Dots) -> Vec<Pos2> {
    let dots: Vec<_> = on(o, s, 0.0, dots).iter().map(|d| (d.x, d.y)).collect();
    closed(&dots)
}
pub fn soft(p: &mut Pen, o: Pos2, s: f32, dots: Dots, color: Tone, width: f32) {
    p.shape(&bend(o, s, dots), color, width);
}
pub fn dot(p: &mut Pen, o: Pos2, r: f32, color: Tone) {
    let edge: Vec<_> = (0..10).map(|i| i as f32 / 10.0 * TAU).map(|a| o + Vec2::angled(a) * r).collect();
    p.area(&edge, color);
}
/// A dot with an outline.
pub fn ball(p: &mut Pen, o: Pos2, r: f32, color: Tone, width: f32) {
    let edge: Vec<_> = (0..16).map(|i| i as f32 / 16.0 * TAU).map(|a| o + Vec2::angled(a) * r).collect();
    p.shape(&edge, color, width);
}
/// The ground below a drawing, without an outline.
pub fn ground(p: &mut Pen, o: Pos2, r: Vec2, color: Tone) {
    let edge = p.blob(o, r, 0.14, 48);
    p.area(&edge, color);
}
pub fn pool(p: &mut Pen, o: Pos2, r: Vec2, color: Tone) {
    let edge = p.blob(o, r, 0.16, 44);
    p.shape(&edge, color, W);
}
/// A line between two points that hangs by `low` in its middle; negative rises.
pub fn slack(a: Pos2, b: Pos2, low: f32) -> Vec<Pos2> {
    (0..=10)
        .map(|i| i as f32 / 10.0)
        .map(|t| a + (b - a) * t + vec2(0.0, low * 4.0 * t * (1.0 - t)))
        .collect()
}

/// Trunks, branches, roots: one outline around all of them, dark on the right.
pub fn limbs(p: &mut Pen, o: Pos2, s: f32, all: &[Limb], color: Tone, width: f32) {
    let sides: Vec<[Vec<Pos2>; 3]> = all
        .iter()
        .map(|(dots, first, last)| {
            let way = Pen::smooth(&on(o, s, 0.0, dots));
            let n = way.len() - 1;
            let out = |f: f32| -> Vec<Pos2> {
                (0..=n)
                    .step_by(if n > 20 { 2 } else { 1 })
                    .map(|i| {
                        let mut off = (way[(i + 1).min(n)] - way[i.max(1) - 1]).normalized().rot90();
                        if off.x < 0.0 {
                            off = -off;
                        }
                        way[i] + off * f * s * 0.5 * (first + (last - first) * i as f32 / n as f32)
                    })
                    .collect()
            };
            [out(-1.0), out(1.0), out(0.25)]
        })
        .collect();
    let round = |a: &[Pos2], b: &[Pos2]| -> Vec<Pos2> { a.iter().chain(b.iter().rev()).copied().collect() };
    for [left, right, _] in &sides {
        p.ring(&round(left, right), width * 1.6, Tone::Ink);
    }
    for [left, right, _] in &sides {
        p.area(&round(left, right), color);
    }
    for ([_, right, middle], (_, first, _)) in sides.iter().zip(all) {
        if first * s > 0.07 && shade(color) != color {
            p.area(&round(middle, right), shade(color));
        }
    }
}

/// Bushes, crowns, clouds: middle and half size of each, with one outline around all.
pub fn crowns(p: &mut Pen, all: &[(f32, f32, f32, f32)], color: Tone, width: f32) {
    const AROUND: usize = 45;
    let edges: Vec<Vec<Pos2>> = all
        .iter()
        .map(|(x, y, w, h)| {
            let from = p.between(0.0, PI);
            let lobes = (w / h).clamp(0.9, 1.6) * 4.5;
            (0..AROUND)
                .map(|i| {
                    let a = i as f32 / AROUND as f32 * TAU;
                    let far = 0.86 + 0.16 * (a * (lobes + 2.0).round() * 0.5 + from).sin().abs();
                    at(*x, *y) + vec2(a.cos() * w, a.sin() * h) * far
                })
                .collect()
        })
        .collect();
    for e in &edges {
        p.ring(e, width * 1.7, Tone::Ink);
    }
    for (e, (x, y, w, h)) in edges.iter().zip(all) {
        p.under(e, color);
        if shade(color) != color {
            let dark = (AROUND - 4..AROUND + 20).map(|i| e[i % AROUND]);
            let inner = (0..9)
                .map(|i| 2.6 - i as f32 * 0.37)
                .map(|a| at(*x, *y) + vec2(a.cos() * w, a.sin() * h) * 0.6);
            p.under(&dark.chain(inner).collect::<Vec<_>>(), shade(color));
        }
    }
}

/// A point on a bow between two others; its middle is raised.
fn bow(a: Pos2, b: Pos2, high: f32, t: f32) -> Pos2 {
    let over = a + (b - a) * 0.5 - vec2(0.0, high * 2.0);
    a + (over - a) * (2.0 * t * (1.0 - t)) + (b - a) * (t * t)
}
/// A long leaf, pointed at its end.
pub fn leaf(p: &mut Pen, from: Pos2, to: Pos2, high: f32, wide: f32, color: Tone, width: f32) {
    let side = |s: f32| {
        move |k: usize| {
            let t = k as f32 / 9.0;
            let way = (bow(from, to, high, t + 0.04) - bow(from, to, high, t - 0.04)).normalized().rot90();
            bow(from, to, high, t) + way * s * wide * 0.5 * (t.powf(0.8) * PI).sin().max(0.0)
        }
    };
    let edge: Vec<_> = (0..=9).map(side(1.0)).chain((1..9).rev().map(side(-1.0))).collect();
    p.shape(&edge, color, width);
    if wide > 0.1 {
        let vein: Vec<_> = (0..=7).map(|k| bow(from, to, high, k as f32 / 9.0)).collect();
        p.line(&vein, width * 0.6, Tone::Ink);
    }
}
/// A leaf like a feather: fern and palm.
pub fn frond(p: &mut Pen, from: Pos2, to: Pos2, high: f32, wide: f32, color: Tone) {
    const TEETH: usize = 10;
    let side = |s: f32| {
        let mut way = vec![];
        for k in 0..TEETH {
            for (more, far) in [(0.0, 0.22), (0.6, 1.0)] {
                let t = (k as f32 + more) / TEETH as f32;
                let out =
                    (bow(from, to, high, t + 0.04) - bow(from, to, high, t - 0.04)).normalized().rot90();
                let size = ((t * 0.82 + 0.14) * PI).sin() * wide * 0.5 * far;
                way.push(bow(from, to, high, t + (more * 0.1)) + out * s * size);
            }
        }
        way
    };
    let (mut edge, mut back) = (side(1.0), side(-1.0));
    back.reverse();
    edge.push(to);
    edge.append(&mut back);
    p.shape(&edge, color, THIN);
    let vein: Vec<_> = (0..=9).map(|k| bow(from, to, high, k as f32 / 10.0)).collect();
    p.line(&vein, THIN * 0.8, Tone::Ink);
}

/// A tree without leaves, 1 high. `side` is 1 or -1 to turn it round.
pub fn bare(p: &mut Pen, o: Pos2, s: f32, side: f32, color: Tone) {
    let ways: [Limb; 7] = [
        (&[(0.0, -0.02), (0.05, 0.3), (-0.03, 0.62), (0.05, 1.0)], 0.17, 0.02),
        (&[(0.02, 0.4), (0.2, 0.55), (0.24, 0.8), (0.36, 0.93)], 0.08, 0.015),
        (&[(0.21, 0.6), (0.36, 0.66), (0.5, 0.64)], 0.045, 0.012),
        (&[(0.0, 0.5), (-0.2, 0.62), (-0.26, 0.84), (-0.2, 0.96)], 0.075, 0.015),
        (&[(-0.19, 0.62), (-0.35, 0.64), (-0.46, 0.76)], 0.045, 0.012),
        (&[(0.02, 0.1), (0.14, 0.02), (0.26, -0.03)], 0.08, 0.02),
        (&[(-0.01, 0.1), (-0.13, 0.02), (-0.24, -0.02)], 0.08, 0.02),
    ];
    let turned: Vec<Vec<(f32, f32)>> =
        ways.iter().map(|(way, ..)| way.iter().map(|(x, y)| (x * side, *y)).collect()).collect();
    let all: Vec<Limb> = turned.iter().zip(ways).map(|(way, (_, a, b))| (way.as_slice(), a, b)).collect();
    limbs(p, o, s, &all, color, THIN);
}

/// A bulrush with its brown head.
pub fn reed(p: &mut Pen, foot: Pos2, high: f32, lean: f32) {
    let top = foot + vec2(lean, -high);
    p.line(&[foot, top], 0.024, Tone::DarkLeaf);
    let (a, b) = (top + vec2(-lean * 0.1, high * 0.08), top + vec2(-lean * 0.33, high * 0.33));
    p.line(&[a, b], 0.085, Tone::Ink);
    p.line(&[a + (b - a) * 0.08, a + (b - a) * 0.92], 0.05, Tone::Wood);
}
/// Reeds and blades beside each other.
pub fn reeds(p: &mut Pen, foot: Pos2, size: f32) {
    for (x, high, lean) in [(-0.16, 0.6, -0.2), (0.14, 0.66, 0.2), (0.0, 0.7, -0.05)] {
        let from = foot + vec2(x * size * 0.5, 0.0);
        leaf(p, from, from + vec2(lean, -high) * size, 0.0, size * 0.1, Tone::Leaf, 0.014);
    }
    for (x, high, lean) in [(-0.1, 0.85, -0.06), (0.03, 1.0, 0.03), (0.15, 0.78, 0.1)] {
        reed(p, foot + vec2(x * size, 0.0), high * size, lean * size);
    }
}

pub fn mushroom(p: &mut Pen, o: Pos2, s: f32, cap: Tone, width: f32) {
    let stem = [(-0.13, 0.0), (-0.09, 0.3), (-0.1, 0.6), (0.1, 0.6), (0.09, 0.3), (0.15, 0.0)];
    soft(p, o, s, &stem, Tone::Wall, width);
    hard(p, o, s, &[(-0.3, 0.56), (0.3, 0.56), (0.18, 0.47), (-0.18, 0.47)], Tone::Sand, width * 0.7);
    let round = |from: f32, to: f32, r: f32| -> Vec<(f32, f32)> {
        (0..=14)
            .map(|i| from + (to - from) * i as f32 / 14.0)
            .map(|a| (-a.cos() * 0.5 * r, 0.54 + a.sin() * 0.46 * r))
            .collect()
    };
    let edge = on(o, s, 0.0, &round(0.0, PI, 1.0));
    p.under(&edge, cap);
    let mut dark = round(PI * 0.6, PI, 1.0);
    dark.extend([(0.34, 0.54), (0.36, 0.68), (0.28, 0.84)]);
    p.area(&on(o, s, 0.0, &dark), shade(cap));
    for (x, y, r) in [(-0.27, 0.68, 0.065), (0.0, 0.79, 0.085), (0.24, 0.66, 0.06), (-0.12, 0.61, 0.035)] {
        let spot: Vec<_> =
            Pen::oval(o + vec2(x, -y) * s, vec2(r, r * 0.8) * s).into_iter().step_by(2).collect();
        p.area(&spot, Tone::Snow);
    }
    p.ring(&edge, width, Tone::Ink);
}

pub fn flame(p: &mut Pen, o: Pos2, s: f32, outer: Tone, inner: Tone, ink: Tone) {
    let way: Dots = &[
        (0.0, 0.0),
        (-0.26, 0.08),
        (-0.3, 0.32),
        (-0.16, 0.56),
        (-0.06, 0.74),
        (0.02, 1.0),
        (0.12, 0.72),
        (0.27, 0.42),
        (0.26, 0.1),
    ];
    let edge = bend(o, s, way);
    p.under(&edge, outer);
    p.ring(&edge, THIN, ink);
    let small: Vec<_> = way.iter().map(|(x, y)| (x * 0.52, y * 0.52 + 0.04)).collect();
    p.area(&bend(o, s, &small), inner);
}

/// What is left of a felled tree.
pub fn stump(p: &mut Pen, o: Pos2, s: f32) {
    hard(
        p,
        o,
        s,
        &[
            (-0.5, -0.05),
            (-0.36, 0.1),
            (-0.34, 0.5),
            (0.34, 0.5),
            (0.36, 0.1),
            (0.52, -0.05),
            (0.15, 0.02),
            (0.0, -0.08),
            (-0.15, 0.02),
        ],
        Tone::Wood,
        THIN,
    );
    p.area(
        &on(o, s, 0.0, &[(0.12, 0.45), (0.33, 0.5), (0.34, 0.1), (0.46, -0.03), (0.16, 0.04)]),
        Tone::DarkEarth,
    );
    p.shape(&Pen::oval(o - vec2(0.0, 0.5 * s), vec2(0.35, 0.14) * s), Tone::Sand, THIN);
    p.ring(&Pen::oval(o - vec2(0.0, 0.5 * s), vec2(0.18, 0.065) * s), THIN * 0.5, Tone::Wood);
}

/// Posts with two rails.
pub fn fence(p: &mut Pen, from: Pos2, to: Pos2, high: f32, posts: usize) {
    for part in [0.38, 0.76] {
        let up = vec2(0.0, high * part);
        p.line(&[from - up, to - up], high * 0.2, Tone::Ink);
        p.line(&[from - up, to - up], high * 0.1, Tone::Earth);
    }
    for i in 0..posts {
        let foot = from + (to - from) * (i as f32 / (posts - 1) as f32);
        let dots = [(-0.09, 0.0), (-0.09, 0.95), (0.0, 1.06), (0.09, 0.95), (0.09, 0.0)];
        hard(p, foot, high, &dots, Tone::Earth, THIN * 0.8);
    }
}

/// Somebody on the way, with hat and staff.
pub fn wanderer(p: &mut Pen, o: Pos2, s: f32, coat: Tone) {
    let w = (s * 0.07).min(THIN);
    p.line(&on(o, s, 0.0, &[(0.34, 0.0), (0.3, 0.95)]), s * 0.06, Tone::Wood);
    hard(p, o, s, &[(-0.24, 0.0), (-0.13, 0.66), (0.13, 0.66), (0.24, 0.0)], coat, w);
    p.line(&on(o, s, 0.0, &[(0.06, 0.56), (0.31, 0.5)]), s * 0.1, coat);
    ball(p, o - vec2(0.0, 0.76 * s), 0.13 * s, Tone::Skin, w);
    hard(p, o, s, &[(-0.27, 0.81), (0.27, 0.81), (0.1, 0.89), (0.0, 1.04), (-0.1, 0.89)], Tone::Sand, w);
}

/// A hut of wood with a thick roof; `o` is the middle of its floor, it is 1 wide.
pub fn hut(p: &mut Pen, o: Pos2, s: f32, roof: Tone, width: f32) {
    hard(p, o, s, &[(-0.38, 0.0), (0.38, 0.0), (0.38, 0.5), (-0.38, 0.5)], Tone::Earth, width);
    p.area(&on(o, s, 0.0, &[(0.18, 0.01), (0.36, 0.01), (0.36, 0.5), (0.18, 0.5)]), Tone::DarkEarth);
    for x in [-0.27, 0.27] {
        p.line(&on(o, s, 0.0, &[(x, 0.0), (x, 0.42)]), width * 0.5, Tone::Ink);
    }
    p.area(&on(o, s, 0.0, &[(-0.12, 0.0), (0.1, 0.0), (0.1, 0.34), (-0.12, 0.34)]), Tone::Ink);
    hard(
        p,
        o,
        s,
        &[(-0.56, 0.38), (-0.18, 0.95), (0.18, 0.95), (0.56, 0.38), (0.28, 0.43), (0.0, 0.38), (-0.28, 0.43)],
        roof,
        width,
    );
    p.area(
        &on(o, s, 0.0, &[(0.1, 0.93), (0.17, 0.93), (0.51, 0.41), (0.28, 0.45), (0.18, 0.43)]),
        shade(roof),
    );
    for (a, b) in [((-0.14, 0.84), (-0.27, 0.56)), ((0.02, 0.84), (0.0, 0.54))] {
        p.line(&on(o, s, 0.0, &[a, b]), width * 0.5, Tone::Ink);
    }
}

/// A bird that sits, looking left.
pub fn crow(p: &mut Pen, o: Pos2, s: f32, color: Tone) {
    let body = [
        (-0.52, 0.56),
        (-0.32, 0.6),
        (-0.28, 0.74),
        (-0.08, 0.74),
        (0.02, 0.56),
        (0.3, 0.3),
        (0.62, 0.02),
        (0.24, 0.08),
        (-0.02, 0.04),
        (-0.24, 0.24),
        (-0.32, 0.5),
    ];
    hard(p, o, s, &body, color, THIN * 0.5);
    dot(p, o + vec2(-0.18, -0.64) * s, 0.04 * s, Tone::Snow);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Beast {
    Horse,
    Cow,
}
/// Horse or cow, looking left; `s` is about its length.
pub fn beast(p: &mut Pen, o: Pos2, s: f32, kind: Beast, color: Tone, width: f32) {
    for (a, b) in [(-0.24, 0.3), (0.26, 0.3)] {
        let leg = [(a, b), (a + 0.02, 0.03), (a + 0.1, 0.03), (a + 0.14, b)];
        hard(p, o, s, &leg, shade(color), width);
    }
    let horse: Dots = &[
        (-0.8, 0.72),
        (-0.76, 0.64),
        (-0.66, 0.66),
        (-0.54, 0.74),
        (-0.46, 0.5),
        (-0.42, 0.34),
        (-0.42, 0.0),
        (-0.32, 0.0),
        (-0.28, 0.32),
        (0.18, 0.34),
        (0.32, 0.26),
        (0.36, 0.0),
        (0.46, 0.0),
        (0.46, 0.3),
        (0.52, 0.5),
        (0.46, 0.66),
        (0.3, 0.7),
        (-0.16, 0.66),
        (-0.34, 0.9),
        (-0.46, 1.0),
        (-0.48, 1.08),
        (-0.56, 0.98),
    ];
    let cow: Dots = &[
        (-0.84, 0.5),
        (-0.82, 0.42),
        (-0.7, 0.42),
        (-0.58, 0.5),
        (-0.5, 0.36),
        (-0.42, 0.28),
        (-0.42, 0.0),
        (-0.32, 0.0),
        (-0.28, 0.26),
        (0.2, 0.26),
        (0.34, 0.28),
        (0.36, 0.0),
        (0.46, 0.0),
        (0.48, 0.3),
        (0.5, 0.7),
        (0.4, 0.74),
        (-0.3, 0.72),
        (-0.5, 0.78),
        (-0.5, 0.84),
        (-0.64, 0.78),
    ];
    hard(p, o, s, if kind == Beast::Horse { horse } else { cow }, color, width);
    if kind == Beast::Horse {
        p.area(
            &on(o, s, 0.0, &[(-0.46, 1.02), (-0.3, 0.92), (-0.06, 0.66), (-0.24, 0.66), (-0.38, 0.84)]),
            Tone::Ink,
        );
        p.line(&on(o, s, 0.0, &[(0.48, 0.64), (0.6, 0.5), (0.58, 0.2)]), s * 0.08, Tone::Ink);
        dot(p, o + vec2(-0.58, -0.86) * s, 0.025 * s, Tone::Ink);
        return;
    }
    for spot in [
        &[(-0.28, 0.7), (-0.02, 0.71), (-0.04, 0.5), (-0.16, 0.42), (-0.3, 0.54)][..],
        &[(0.18, 0.71), (0.4, 0.71), (0.48, 0.64), (0.46, 0.44), (0.3, 0.4), (0.2, 0.54)],
        &[(-0.5, 0.78), (-0.62, 0.77), (-0.58, 0.6), (-0.5, 0.62)],
    ] {
        p.area(&on(o, s, 0.0, spot), Tone::Wood);
    }
    p.line(&on(o, s, 0.0, &[(-0.6, 0.78), (-0.68, 0.84), (-0.66, 0.92)]), s * 0.045, Tone::Ink);
    p.line(&on(o, s, 0.0, &[(0.49, 0.68), (0.58, 0.56), (0.56, 0.3)]), s * 0.045, Tone::Ink);
    soft(p, o, s, &[(0.14, 0.28), (0.18, 0.18), (0.28, 0.18), (0.32, 0.29)], Tone::Skin, width * 0.7);
    dot(p, o + vec2(-0.66, -0.64) * s, 0.025 * s, Tone::Ink);
}
pub fn sheep(p: &mut Pen, o: Pos2, s: f32) {
    for x in [-0.24, -0.1, 0.16, 0.3] {
        p.line(&on(o, s, 0.0, &[(x, 0.0), (x, 0.3)]), s * 0.08, Tone::Ink);
    }
    crowns(p, &[(o.x, -o.y + 0.46 * s, 0.5 * s, 0.32 * s)], Tone::Snow, THIN * 0.8);
    soft(
        p,
        o,
        s,
        &[(-0.4, 0.72), (-0.56, 0.68), (-0.68, 0.42), (-0.56, 0.36), (-0.4, 0.5)],
        Tone::Coal,
        THIN * 0.7,
    );
}
