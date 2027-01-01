//! Forts: strong places from the hill with its ditch to the bunker, and single pieces of walls.

use super::army_props::*;
use super::fort_more::more;
use super::pen::{Art, Pen, shade};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};

pub fn fort(n: usize) -> Art {
    let mut pen = Pen::new(144, n);
    let p = &mut pen;
    let s = Spot::new(0.0, 0.0, 1.0, 0.045);
    match n {
        0 => motte(p, s),
        1 => star(p),
        2 => hill_fort(p),
        3 => {
            // A fort of logs with two watchtowers.
            for x in [-1.25, 1.25] {
                for k in [-0.3, 0.3] {
                    s.bar(p, &[(x + k, 0.0), (x + k, 1.95)], 0.09, Tone::Wood);
                }
            }
            p.house(pos2(-0.5, -0.5), 0.9, Tone::Earth);
            flag(p, s.inner(0.05, 1.3, 0.95), Tone::Blue);
            stakes(p, pos2(-1.7, 0.0), pos2(-0.35, 0.0), 0.95, 9, 0.035);
            stakes(p, pos2(0.35, 0.0), pos2(1.7, 0.0), 0.95, 9, 0.035);
            for x in [-1.25, 1.25] {
                s.shape(
                    p,
                    &[(x - 0.42, 1.2), (x - 0.42, 1.56), (x + 0.42, 1.56), (x + 0.42, 1.2)],
                    Tone::Earth,
                );
                s.line(p, &[(x - 0.42, 1.38), (x + 0.42, 1.38)], 0.8);
                s.shape(p, &[(x - 0.52, 1.9), (x, 2.3), (x + 0.52, 1.9)], Tone::DarkEarth);
            }
            // The gate.
            s.shape(p, &[(-0.33, 0.0), (-0.33, 0.9), (0.33, 0.9), (0.33, 0.0)], Tone::Wood);
            s.line(p, &[(0.0, 0.0), (0.0, 0.9)], 1.0);
            for x in [-0.3, 0.03] {
                s.line(p, &[(x, 0.1), (x + 0.27, 0.8)], 0.9);
            }
            for x in [-0.4, 0.4] {
                s.bar(p, &[(x, 0.0), (x, 1.2)], 0.14, Tone::DarkEarth);
            }
            s.bar(p, &[(-0.56, 1.14), (0.56, 1.14)], 0.14, Tone::DarkEarth);
        }
        4 => gatehouse(p, s),
        5 => {
            // A straight piece of wall: others fit to both of its ends.
            p.part = 0.6;
            teeth(p, -1.47, -0.96, 2.94, 7, Tone::Wall, 0.045);
            s.shape(p, &[(-1.5, 0.0), (-1.5, 0.96), (1.5, 0.96), (1.5, 0.0)], Tone::Wall);
            s.area(p, &[(-1.47, 0.02), (-1.47, 0.16), (1.47, 0.16), (1.47, 0.02)], Tone::Rock);
            s.line(p, &[(-1.5, 0.8), (1.5, 0.8)], 0.9);
            for x in [-1.0, 0.0, 1.0] {
                s.area(
                    p,
                    &[(x - 0.04, 0.34), (x - 0.04, 0.64), (x + 0.04, 0.64), (x + 0.04, 0.34)],
                    Tone::Ink,
                );
            }
            for x in [-0.5, 0.5] {
                bricks(p, s.to(x, 0.48), vec2(0.34, 0.24), 6, 0.08, 0.03);
            }
        }
        6 => corner(p, s),
        7 => {
            // A round tower.
            p.part = 0.5;
            round_tower(p, s, 1.0, 1.9);
            s.area(p, &[(-0.07, 1.1), (-0.07, 1.45), (0.07, 1.45), (0.07, 1.1)], Tone::Ink);
            s.area(p, &[(0.2, 0.62), (0.2, 0.92), (0.3, 0.92), (0.3, 0.62)], Tone::Ink);
            p.shape(&arch(s.to(-0.1, -0.09), 0.34, 0.52), Tone::Wood, 0.04);
            bricks(p, s.to(-0.22, 1.0), vec2(0.18, 0.55), 7, 0.07, 0.025);
        }
        _ => more(p, n),
    }
    pen.done()
}

/// A tower like a drum, its foot on the origin.
fn round_tower(p: &mut Pen, s: Spot, wide: f32, high: f32) {
    let r = wide / 2.0;
    // Lines around the drum are bows.
    let bow = |r: f32, y: f32, deep: f32| -> Vec<(f32, f32)> {
        (0..=10).map(|i| PI - i as f32 / 10.0 * PI).map(|a| (a.cos() * r, y - a.sin() * deep)).collect()
    };
    let deep = wide * 0.1;
    let mut wall = bow(r * 1.1, 0.0, deep);
    wall.extend([(r, high * 0.25), (r, high), (-r, high), (-r, high * 0.25)]);
    s.shape(p, &wall, Tone::Wall);
    s.area(
        p,
        &[
            (r * 0.45, -deep * 0.8),
            (r * 0.45, high),
            (r * 0.96, high),
            (r * 0.96, high * 0.25),
            (r * 1.05, 0.0),
        ],
        Tone::Rock,
    );
    // The top is wider, on small stones.
    let (low, top, big) = (high * 0.98, high + wide * 0.2, r * 1.2);
    let back: Vec<_> =
        (0..=10).map(|i| i as f32 / 10.0 * PI).map(|a| (a.cos() * big, top + a.sin() * deep)).collect();
    s.shape(p, &[bow(big, top, deep), back].concat(), Tone::DarkRock);
    let mut ring = bow(big, low, deep);
    ring.extend(bow(big, top, deep).into_iter().rev());
    s.shape(p, &ring, Tone::Wall);
    s.area(
        p,
        &[
            (r * 0.5, low - deep * 0.7),
            (r * 0.5, top - deep * 0.85),
            (big * 0.97, top - deep * 0.15),
            (big * 0.97, low - deep * 0.1),
        ],
        Tone::Rock,
    );
    for i in 0..5 {
        let (a, b) = (PI - (i as f32 + 0.16) / 5.0 * PI, PI - (i as f32 + 0.84) / 5.0 * PI);
        let at = |a: f32, up: f32| (a.cos() * big, top - a.sin() * deep + up);
        let tooth = [at(a, -0.02), at(a, wide * 0.19), at(b, wide * 0.19), at(b, -0.02)];
        s.shape(p, &tooth, if i < 3 { Tone::Wall } else { Tone::Rock });
    }
}

fn motte(p: &mut Pen, s: Spot) {
    // The yard with its houses.
    let yard = |a: f32| pos2(1.0 + a.cos() * 1.1, 0.02 + a.sin() * 0.42);
    let edge: Vec<_> = (0..30).map(|i| yard(i as f32 / 30.0 * TAU)).collect();
    p.shape(&edge, Tone::Meadow, 0.04);
    for i in 0..6 {
        let a = |i: usize| PI + 0.7 + i as f32 / 6.0 * 2.5;
        stakes(p, yard(a(i)), yard(a(i + 1)), 0.34, 4, 0.028);
    }
    p.house(pos2(0.75, -0.02), 0.5, Tone::Gold);
    p.house(pos2(1.42, -0.02), 0.45, Tone::Gold);
    // The mound, the tower on it.
    let hill = [
        (-2.0, -0.25),
        (-1.72, 0.08),
        (-1.4, 0.72),
        (-1.15, 0.95),
        (-0.35, 0.95),
        (-0.1, 0.72),
        (0.26, 0.08),
        (0.5, -0.25),
        (-0.7, -0.38),
    ];
    p.shape(&s.soft(&hill), Tone::Leaf, 0.045);
    p.area(
        &s.soft(&[(-0.42, 0.9), (-0.14, 0.7), (0.2, 0.08), (0.38, -0.2), (-0.1, -0.28), (-0.4, 0.3)]),
        Tone::DarkLeaf,
    );
    stakes(p, s.to(-1.25, 0.98), s.to(-0.25, 0.98), 0.34, 9, 0.03);
    let t = s.inner(-0.75, 1.0, 1.0);
    t.shape(p, &[(-0.3, 0.0), (-0.28, 0.95), (0.28, 0.95), (0.3, 0.0)], Tone::Earth);
    t.area(p, &[(0.1, 0.0), (0.1, 0.92), (0.26, 0.92), (0.28, 0.0)], Tone::DarkEarth);
    t.area(p, &[(-0.1, 0.5), (-0.1, 0.72), (0.04, 0.72), (0.04, 0.5)], Tone::Ink);
    t.shape(p, &[(-0.4, 0.92), (-0.4, 1.18), (0.4, 1.18), (0.4, 0.92)], Tone::Earth);
    t.shape(p, &[(-0.48, 1.16), (0.0, 1.62), (0.48, 1.16)], Tone::Roof);
    stakes(p, s.to(-1.3, 0.84), s.to(-0.2, 0.84), 0.34, 10, 0.03);
    // The steps up, the fence in front.
    s.bar(p, &[(-0.3, 0.84), (0.42, -0.12)], 0.17, Tone::Sand);
    for i in 1..8 {
        let (x, y) = (-0.3 + i as f32 * 0.09, 0.84 - i as f32 * 0.12);
        s.line(p, &[(x - 0.06, y - 0.05), (x + 0.06, y + 0.05)], 0.8);
    }
    for i in 0..5 {
        let a = |i: usize| 2.35 - i as f32 / 5.0 * 2.35;
        if i != 1 {
            stakes(p, yard(a(i)), yard(a(i + 1)), 0.34, 4, 0.028);
        }
    }
}

/// A star fort seen from above: water, walls with points, houses and a flag.
fn star(p: &mut Pen) {
    // The outline with its five points, `out` is how far it is from the walls.
    let ring = |out: f32, up: f32| -> Vec<Pos2> {
        let mut edge = vec![];
        for i in 0..5 {
            let a = i as f32 / 5.0 * TAU - TAU / 4.0;
            for (off, far) in [(-0.22, 0.74), (-0.37, 0.92), (0.0, 1.28), (0.37, 0.92), (0.22, 0.74)] {
                let far = far + out;
                edge.push(pos2((a + off).cos() * far * 1.35, (a + off).sin() * far * 0.9 - up));
            }
        }
        edge
    };
    p.shape(&ring(0.32, -0.08), Tone::Meadow, 0.04);
    p.shape(&ring(0.17, -0.08), Tone::Sea, 0.03);
    p.shape(&ring(0.0, -0.1), Tone::Roof, 0.045);
    p.shape(&ring(0.0, 0.06), Tone::Wall, 0.04);
    p.shape(&ring(-0.11, 0.06), Tone::Leaf, 0.028);
    p.area(&Pen::oval(pos2(0.0, -0.04), vec2(0.62, 0.4)), Tone::Sand);
    // The bridge to the gate.
    p.shape(&[pos2(-0.1, 0.56), pos2(0.1, 0.56), pos2(0.12, 1.06), pos2(-0.12, 1.06)], Tone::Wood, 0.035);
    p.house(pos2(-0.5, -0.06), 0.42, Tone::Roof);
    flag(p, Spot::new(0.0, 0.1, 0.85, 0.035), Tone::Blue);
    p.house(pos2(0.12, 0.26), 0.42, Tone::DarkRock);
}

/// Rings of banks around a hill, round huts on its top.
fn hill_fort(p: &mut Pen) {
    for (i, (r, y)) in [(1.9, 0.0), (1.5, -0.27), (1.1, -0.54)].into_iter().enumerate() {
        let at = pos2(0.0, y);
        // A bank: its steep side, then the flat step on it.
        let (low, top) =
            (Pen::oval(at, vec2(r, r * 0.33)), Pen::oval(at - vec2(0.0, 0.2), vec2(r * 0.9, r * 0.28)));
        let bank: Vec<Pos2> = low[..15].iter().chain(top[14..].iter()).chain([&top[0]]).copied().collect();
        p.shape(&bank, Tone::DarkLeaf, 0.045);
        p.shape(&top, if i == 2 { Tone::Land } else { Tone::Meadow }, 0.035);
        for k in 2..12 {
            p.line(&[low[k + 1], low[k + 1] + (top[k + 1] - low[k + 1]) * 0.6], 0.025, Tone::Pine);
        }
    }
    let on = |a: f32| pos2(a.cos() * 0.97, -0.74 + a.sin() * 0.29);
    for i in 0..6 {
        let a = |i: usize| PI + i as f32 / 6.0 * PI;
        stakes(p, on(a(i)), on(a(i + 1)), 0.26, 4, 0.026);
    }
    for (x, y, size) in [(-0.45, -0.8, 0.5), (0.4, -0.82, 0.5), (0.0, -0.64, 0.62)] {
        let h = Spot::new(x, y, size, 0.035);
        h.shape(p, &[(-0.42, 0.0), (-0.42, 0.34), (0.42, 0.34), (0.42, 0.0), (0.0, -0.06)], Tone::Wall);
        h.area(p, &[(-0.12, -0.03), (-0.12, 0.3), (0.12, 0.3), (0.12, -0.03)], Tone::Ink);
        h.shape(p, &[(-0.6, 0.28), (0.0, 1.0), (0.6, 0.28), (0.0, 0.2)], Tone::Gold);
        h.area(p, &[(0.14, 0.26), (0.02, 0.94), (0.54, 0.3)], Tone::Dune);
    }
    for i in 0..6 {
        let a = |i: usize| PI - i as f32 / 6.0 * PI;
        if i != 2 && i != 3 {
            stakes(p, on(a(i)), on(a(i + 1)), 0.26, 4, 0.026);
        }
    }
    // The way up.
    let way = [
        (-0.12, -0.5),
        (0.14, -0.5),
        (0.1, -0.2),
        (0.34, 0.1),
        (0.3, 0.62),
        (-0.14, 0.64),
        (-0.1, 0.14),
        (-0.22, -0.16),
    ];
    p.shape(&way.map(|(x, y)| pos2(x, y)), Tone::Sand, 0.03);
}

fn gatehouse(p: &mut Pen, s: Spot) {
    p.part = 0.8;
    s.shape(p, &[(-0.62, 0.0), (-0.62, 1.5), (0.62, 1.5), (0.62, 0.0)], Tone::Wall);
    teeth(p, -0.5, -1.5, 1.0, 4, Tone::Wall, 0.045);
    bricks(p, s.to(0.0, 1.27), vec2(0.38, 0.13), 5, 0.07, 0.03);
    p.shape(&arch(s.to(0.0, 0.0), 0.84, 1.08), Tone::Ink, 0.045);
    // The iron gate, half up.
    for i in 0..5 {
        let x = -0.3 + i as f32 * 0.15;
        let top = 0.66 + (0.42_f32 * 0.42 - x * x).sqrt();
        s.line(p, &[(x, 0.52), (x, top)], 0.1);
        p.line(&s.all(&[(x, 0.5), (x, top - 0.03)]), 0.045, Tone::Iron);
        s.area(p, &[(x - 0.045, 0.52), (x + 0.045, 0.52), (x, 0.4)], Tone::Iron);
    }
    for y in [0.62, 0.8] {
        p.line(&s.all(&[(-0.38, y), (0.38, y)]), 0.045, Tone::Iron);
    }
    round_tower(p, s.inner(-0.88, 0.0, 1.0), 0.72, 1.65);
    round_tower(p, s.inner(0.88, 0.0, 1.0), 0.72, 1.65);
    for x in [-0.94, 0.8] {
        s.area(p, &[(x, 0.95), (x, 1.28), (x + 0.1, 1.28), (x + 0.1, 0.95)], Tone::Ink);
    }
    // Water, and the bridge on its chains.
    p.shape(&s.all(&[(-1.5, -0.1), (-1.7, -0.55), (1.7, -0.55), (1.5, -0.1)]), Tone::Sea, 0.04);
    p.waves(s.to(-1.0, -0.32), vec2(0.4, 0.1), 3, 0.11, Tone::Foam);
    p.waves(s.to(1.05, -0.32), vec2(0.35, 0.1), 3, 0.11, Tone::Foam);
    s.shape(p, &[(-0.42, 0.0), (-0.56, -0.66), (0.56, -0.66), (0.42, 0.0)], Tone::Wood);
    for i in 1..5 {
        let y = i as f32 * -0.13;
        s.line(p, &[(-0.42 + y * 0.2, y), (0.42 - y * 0.2, y)], 0.8);
    }
    for k in [-1.0, 1.0] {
        s.line(p, &[(k * 0.47, 0.96), (k * 0.54, -0.5)], 1.0);
    }
}

/// Two walls that meet, seen from outside.
fn corner(p: &mut Pen, s: Spot) {
    p.part = 0.6;
    for k in [-1.0, 1.0] {
        let color = if k < 0.0 { Tone::Wall } else { Tone::Rock };
        let on = |x: f32, y: f32| (k * x, y + x * 0.3);
        for i in 0..4 {
            let x = 1.15 - i as f32 * 0.32;
            s.shape(p, &[on(x, 0.94), on(x, 1.14), on(x + 0.19, 1.14), on(x + 0.19, 0.94)], color);
        }
        s.shape(p, &[on(0.0, 0.0), on(0.0, 0.96), on(1.4, 0.96), on(1.4, 0.0)], color);
        s.area(p, &[on(0.02, 0.02), on(0.02, 0.15), on(1.38, 0.15), on(1.38, 0.02)], shade(Tone::Rock));
        s.line(p, &[on(0.0, 0.82), on(1.4, 0.82)], 0.9);
        for x in [0.6, 1.08] {
            s.area(p, &[on(x, 0.32), on(x, 0.6), on(x + 0.08, 0.6), on(x + 0.08, 0.32)], Tone::Ink);
        }
        for (x, y) in [(0.34, 0.66), (0.8, 0.7), (0.78, 0.3), (1.16, 0.24), (0.36, 0.28)] {
            p.line(
                &s.all(&[on(x, y), on(x + 0.14, y)]),
                0.03,
                if k < 0.0 { Tone::DarkRock } else { Tone::Soft },
            );
        }
    }
    // Large stones up the edge, and the corner of the battlements.
    for i in 0..4 {
        let (y, a, b) = (0.02 + i as f32 * 0.2, 0.14 + (i % 2) as f32 * 0.07, 0.21 - (i % 2) as f32 * 0.07);
        s.shape(p, &[(0.0, y), (-a, y + a * 0.3), (-a, y + 0.18 + a * 0.3), (0.0, y + 0.18)], Tone::Snow);
        s.shape(p, &[(0.0, y), (b, y + b * 0.3), (b, y + 0.18 + b * 0.3), (0.0, y + 0.18)], Tone::DarkRock);
    }
    s.shape(p, &[(0.0, 0.94), (-0.17, 0.99), (-0.17, 1.2), (0.0, 1.15)], Tone::Wall);
    s.shape(p, &[(0.0, 0.94), (0.17, 0.99), (0.17, 1.2), (0.0, 1.15)], Tone::Rock);
    p.area(&round(s.to(0.0, 1.0), Vec2::splat(0.02)), Tone::Ink);
}
