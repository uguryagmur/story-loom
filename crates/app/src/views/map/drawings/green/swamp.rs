//! Ten wet places where nobody should leave the path.

use super::swamp_animals::*;
use super::{
    forest_props::{
        THIN, W, at, ball, bare, bend, crow, crowns, dot, ground, hard, hut, leaf, limbs, on, pool, reeds,
        slack, soft,
    },
    pen::{Art, Pen},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, vec2};
use std::f32::consts::{PI, TAU};

pub(super) const O: Pos2 = Pos2::ZERO;

pub fn swamp(n: usize) -> Art {
    let mut p = Pen::new(124, n);
    match n {
        // A hut on stilts, a boat below.
        0 => stilts(&mut p),
        // Cypresses with long moss.
        1 => cypresses(&mut p),
        // A pond with lilies, and a frog.
        2 => lilies(&mut p),
        // A heron in the reeds.
        3 => heron(&mut p),
        // A ferryman in the fog.
        4 => ferryman(&mut p),
        // A way of planks.
        5 => planks(&mut p),
        // Where peat is cut.
        6 => peat(&mut p),
        // A crocodile.
        7 => crocodile(&mut p),
        // A ruin that sinks.
        8 => ruin(&mut p),
        // Lights that lead astray.
        _ => {
            ground(&mut p, at(0.0, 0.02), vec2(1.04, 0.26), Tone::DarkLeaf);
            crowns(
                &mut p,
                &[
                    (-0.72, 0.3, 0.32, 0.3),
                    (0.74, 0.32, 0.32, 0.32),
                    (-0.3, 0.38, 0.36, 0.32),
                    (0.3, 0.4, 0.36, 0.34),
                ],
                Tone::Pine,
                W * 0.8,
            );
            bare(&mut p, at(-0.64, 0.08), 1.25, 1.0, Tone::Coal);
            bare(&mut p, at(0.72, 0.08), 1.1, -1.0, Tone::Coal);
            pool(&mut p, at(0.0, -0.06), vec2(0.72, 0.17), Tone::Deep);
            for (x, y, s) in [(0.03, 0.26, 0.74), (-0.42, 0.08, 0.42), (0.47, 0.08, 0.4)] {
                wisp(&mut p, at(x, y), s);
                p.area(&Pen::oval(at(x, -0.1), vec2(0.24, 0.05) * s), Tone::Ice);
            }
            for (x, y) in [(-0.86, -0.08), (0.88, -0.06), (0.1, -0.26)] {
                p.tuft(at(x, y), 0.18, Tone::Pine);
            }
        }
    }
    p.done()
}

/// A cold light with tongues like a flame, and two eyes.
fn wisp(p: &mut Pen, o: Pos2, s: f32) {
    let body = [
        (0.0, -0.02),
        (-0.3, 0.06),
        (-0.4, 0.34),
        (-0.34, 0.56),
        (-0.46, 0.84),
        (-0.2, 0.66),
        (-0.12, 0.84),
        (0.1, 1.2),
        (0.1, 0.8),
        (0.2, 0.66),
        (0.44, 0.74),
        (0.34, 0.5),
        (0.38, 0.28),
        (0.28, 0.05),
    ];
    soft(p, o, s, &body, Tone::Ice, THIN * 1.2);
    let heart = body.map(|(x, y)| (x * 0.62, y * 0.6 + 0.07));
    p.area(&bend(o, s, &heart), Tone::Snow);
    for x in [-0.1, 0.1] {
        p.area(&Pen::oval(o + vec2(x, -0.32) * s, vec2(0.05, 0.085) * s), Tone::Ink);
    }
}

pub(super) fn ripple(p: &mut Pen, x: f32, y: f32, half: f32) {
    p.line(&slack(at(x - half, y), at(x + half, y), 0.02), THIN * 0.8, Tone::Foam);
}
/// Something stands here in the water.
pub(super) fn rings(p: &mut Pen, x: f32, y: f32, half: f32) {
    let front: Vec<_> = (0..=10)
        .map(|i| i as f32 / 10.0 * PI)
        .map(|a| at(x - a.cos() * half, y - a.sin() * half * 0.24))
        .collect();
    p.line(&front, THIN * 0.8, Tone::Foam);
}

fn stilts(p: &mut Pen) {
    pool(p, at(0.0, 0.0), vec2(1.04, 0.28), Tone::Deep);
    reeds(p, at(-0.86, 0.1), 0.6);
    for (x, low) in [(-0.46, 0.1), (0.36, 0.1), (-0.56, -0.06), (-0.06, -0.08), (0.46, -0.06)] {
        limbs(p, at(x, low), 1.0, &[(&[(0.0, 0.0), (0.0, 0.62 - low)], 0.07, 0.07)], Tone::Wood, THIN);
        rings(p, x, low, 0.09);
    }
    for (a, b) in [((-0.54, 0.14), (-0.08, 0.54)), ((0.44, 0.14), (-0.04, 0.54))] {
        p.line(&[at(a.0, a.1), at(b.0, b.1)], 0.05, Tone::Ink);
    }
    hard(
        p,
        at(-0.05, 0.56),
        1.0,
        &[(-0.66, 0.0), (0.66, 0.0), (0.66, 0.09), (-0.66, 0.09)],
        Tone::Earth,
        THIN * 1.2,
    );
    hut(p, at(-0.05, 0.65), 1.02, Tone::Dune, W);
    for x in [0.2, 0.32] {
        p.line(&[at(x + 0.06, 0.62), at(x, -0.12)], 0.034, Tone::Ink);
    }
    for k in 0..6 {
        let y = -0.02 + k as f32 * 0.11;
        p.line(&[at(0.21 + y * 0.07, y), at(0.33 + y * 0.07, y)], 0.03, Tone::Ink);
    }
    p.line(&[at(0.52, 1.02), at(0.52, 0.88)], 0.02, Tone::Ink);
    ball(p, at(0.52, 0.85), 0.055, Tone::Gold, THIN * 0.8);
    soft(
        p,
        at(0.7, -0.1),
        1.0,
        &[(-0.27, 0.13), (-0.12, 0.07), (0.12, 0.07), (0.27, 0.13), (0.17, -0.04), (-0.17, -0.04)],
        Tone::Wood,
        THIN,
    );
    reeds(p, at(-0.84, -0.12), 0.44);
    for (x, y) in [(-0.34, -0.16), (0.14, -0.2), (0.7, 0.1)] {
        ripple(p, x, y, 0.1);
    }
}

fn cypresses(p: &mut Pen) {
    pool(p, at(0.0, 0.0), vec2(1.05, 0.25), Tone::Marsh);
    for (x, y, s) in [(-0.62, 0.1, 1.1), (0.68, 0.1, 1.15), (0.02, -0.04, 1.5)] {
        limbs(
            p,
            at(x, y),
            s,
            &[
                (&[(-0.04, 0.24), (-0.12, 0.08), (-0.22, 0.0)], 0.12, 0.05),
                (&[(0.04, 0.24), (0.12, 0.08), (0.22, 0.0)], 0.12, 0.05),
                (&[(0.0, -0.02), (0.0, 0.2), (0.0, 0.5), (0.0, 0.9)], 0.24, 0.07),
                (&[(0.0, 0.52), (-0.18, 0.64), (-0.38, 0.68)], 0.07, 0.03),
                (&[(0.0, 0.58), (0.18, 0.7), (0.38, 0.74)], 0.07, 0.03),
            ],
            Tone::DarkEarth,
            THIN * 1.3,
        );
        let crown = [(-0.32, 0.72, 0.2, 0.1), (0.32, 0.78, 0.2, 0.1), (0.0, 0.9, 0.26, 0.14)]
            .map(|(a, b, w, h)| (x + a * s, y + b * s, w * s, h * s));
        // The moss hangs down in strands.
        for (a, top, far) in [
            (-0.44, 0.7, 0.26),
            (-0.34, 0.7, 0.36),
            (-0.23, 0.72, 0.24),
            (0.2, 0.74, 0.26),
            (0.32, 0.74, 0.38),
            (0.43, 0.76, 0.26),
        ] {
            let beard = [
                (a - 0.045, top),
                (a + 0.045, top),
                (a + 0.03, top - far * 0.6),
                (a, top - far),
                (a - 0.03, top - far * 0.55),
            ];
            hard(p, at(x, y), s, &beard, Tone::Marsh, THIN * 0.7);
        }
        crowns(p, &crown, Tone::DarkLeaf, THIN * 1.3);
        rings(p, x, y - 0.02, 0.3 * s);
    }
    for (x, y, high) in [(-0.34, -0.1, 0.18), (-0.26, -0.13, 0.12), (0.46, -0.1, 0.16)] {
        soft(
            p,
            at(x, y),
            1.0,
            &[(-0.05, 0.0), (-0.02, high), (0.02, high), (0.05, 0.0)],
            Tone::DarkEarth,
            THIN * 0.8,
        );
    }
}

/// A leaf that swims, with its notch.
fn pad(p: &mut Pen, x: f32, y: f32, r: f32, color: Tone) {
    let o = at(x, y);
    let round = |r: Vec2, low: f32| -> Vec<Pos2> {
        let mut way: Vec<_> = (0..=22)
            .map(|i| 0.5 + i as f32 / 22.0 * (TAU - 0.5))
            .map(|a| o + vec2(a.cos() * r.x, a.sin() * r.y + low))
            .collect();
        way.push(o + vec2(0.0, low));
        way
    };
    p.area(&round(vec2(r, r * 0.42), 0.035), Tone::Pine);
    p.shape(&round(vec2(r, r * 0.42), 0.0), color, THIN);
    for a in [1.5_f32, 2.6, 3.8, 5.0] {
        p.line(&[o, o + vec2(a.cos() * r * 0.7, a.sin() * r * 0.29)], THIN * 0.5, Tone::Ink);
    }
}
fn lily(p: &mut Pen, x: f32, y: f32, s: f32, color: Tone) {
    for (a, b, c) in [
        (-0.9, 0.3, Tone::Snow),
        (0.9, 0.3, Tone::Snow),
        (-0.6, 0.66, Tone::Snow),
        (0.6, 0.66, Tone::Snow),
        (0.0, 0.84, Tone::Snow),
        (-0.34, 0.5, color),
        (0.34, 0.5, color),
        (0.0, 0.42, color),
    ] {
        leaf(p, at(x, y), at(x + a * s, y + b * s), -0.04 * s, 0.38 * s, c, THIN * 0.8);
    }
    dot(p, at(x, y + 0.06 * s), 0.09 * s, Tone::Gold);
}

fn lilies(p: &mut Pen) {
    pool(p, O, vec2(1.0, 0.52), Tone::Deep);
    for (x, y, r, color) in [
        (-0.1, 0.34, 0.2, Tone::DarkLeaf),
        (0.42, 0.28, 0.24, Tone::Leaf),
        (-0.6, 0.14, 0.26, Tone::Leaf),
        (0.74, -0.02, 0.2, Tone::DarkLeaf),
        (0.1, 0.02, 0.28, Tone::DarkLeaf),
        (-0.38, -0.24, 0.34, Tone::Leaf),
        (0.42, -0.28, 0.27, Tone::Leaf),
    ] {
        pad(p, x, y, r, color);
    }
    lily(p, 0.42, 0.28, 0.24, Tone::Skin);
    lily(p, -0.62, 0.16, 0.28, Tone::Skin);
    lily(p, 0.4, -0.26, 0.36, Tone::Skin);
    // The frog.
    let o = at(-0.4, -0.24);
    for side in [-1.0, 1.0] {
        soft(
            p,
            o,
            1.0,
            &[(side * 0.06, 0.0), (side * 0.24, -0.02), (side * 0.26, 0.1), (side * 0.12, 0.18)],
            Tone::DarkLeaf,
            THIN,
        );
    }
    soft(
        p,
        o,
        1.0,
        &[
            (-0.14, 0.0),
            (-0.16, 0.18),
            (-0.2, 0.3),
            (-0.1, 0.38),
            (0.1, 0.38),
            (0.2, 0.3),
            (0.16, 0.18),
            (0.14, 0.0),
        ],
        Tone::Meadow,
        THIN * 1.3,
    );
    for x in [-0.11, 0.11] {
        ball(p, o + vec2(x, -0.39), 0.06, Tone::Snow, THIN);
        dot(p, o + vec2(x, -0.39), 0.028, Tone::Ink);
    }
    p.line(&slack(o + vec2(-0.13, -0.26), o + vec2(0.13, -0.26), 0.035), THIN * 0.8, Tone::Ink);
    for (x, y) in [(-0.3, 0.1), (0.72, 0.18), (0.02, -0.4), (-0.78, -0.1)] {
        ripple(p, x, y, 0.08);
    }
}

/// A bank of fog that thins out at both ends.
fn fog(p: &mut Pen, x: f32, y: f32, half: f32, high: f32, color: Tone) {
    let side = if x < 0.0 { -1.0 } else { 1.0 };
    let dots = [
        (-1.3, -0.2),
        (-0.8, 0.5),
        (-0.35, 0.6),
        (0.1, 1.3),
        (0.5, 0.7),
        (0.85, 0.6),
        (1.35, 0.1),
        (0.7, -0.6),
        (0.2, -0.5),
        (-0.3, -1.0),
        (-0.8, -0.5),
    ]
    .map(|(a, b)| (a * half * side, b * high));
    soft(p, at(x, y), 1.0, &dots, color, THIN * 0.8);
}

fn ferryman(p: &mut Pen) {
    bare(p, at(-0.68, 0.16), 1.3, 1.0, Tone::DarkRock);
    bare(p, at(0.72, 0.16), 1.4, -1.0, Tone::DarkRock);
    bare(p, at(0.24, 0.26), 0.9, 1.0, Tone::Rock);
    fog(p, 0.5, 0.56, 0.42, 0.085, Tone::Smoke);
    fog(p, -0.56, 0.44, 0.4, 0.1, Tone::Snow);
    pool(p, at(0.0, 0.02), vec2(1.02, 0.22), Tone::Deep);
    fog(p, 0.52, 0.26, 0.48, 0.1, Tone::Snow);
    fog(p, -0.5, 0.2, 0.5, 0.08, Tone::Smoke);
    // He stands at the end of his boat.
    p.line(&[at(0.44, -0.14), at(0.2, 1.06)], 0.05, Tone::Ink);
    p.line(&[at(0.44, -0.14), at(0.2, 1.06)], 0.022, Tone::Dune);
    hard(
        p,
        at(0.1, 0.06),
        1.0,
        &[(-0.2, 0.0), (-0.15, 0.44), (-0.11, 0.62), (0.0, 0.8), (0.11, 0.62), (0.15, 0.44), (0.18, 0.0)],
        Tone::Coal,
        W * 0.8,
    );
    soft(
        p,
        at(0.08, 0.62),
        1.0,
        &[(-0.055, 0.0), (-0.04, 0.1), (0.02, 0.12), (0.055, 0.02), (0.0, -0.04)],
        Tone::Ink,
        0.01,
    );
    p.line(&[at(0.12, 0.5), at(0.3, 0.52)], 0.1, Tone::Ink);
    p.line(&[at(0.12, 0.5), at(0.28, 0.52)], 0.055, Tone::Coal);
    soft(
        p,
        at(0.0, -0.02),
        1.0,
        &[
            (-0.66, 0.26),
            (-0.48, 0.12),
            (0.0, 0.07),
            (0.34, 0.12),
            (0.5, 0.24),
            (0.4, -0.04),
            (0.0, -0.09),
            (-0.44, -0.05),
        ],
        Tone::Wood,
        W,
    );
    p.line(&[at(-0.6, 0.2), at(-0.6, 0.48), at(-0.48, 0.48)], 0.036, Tone::Ink);
    ball(p, at(-0.47, 0.38), 0.08, Tone::Gold, THIN);
    fog(p, -0.6, -0.14, 0.36, 0.07, Tone::Snow);
    fog(p, 0.56, -0.16, 0.38, 0.075, Tone::Snow);
}

fn planks(p: &mut Pen) {
    ground(p, at(0.0, 0.34), vec2(1.04, 0.56), Tone::Marsh);
    for (x, y, r) in [(-0.6, 0.2, 0.28), (0.66, 0.42, 0.26), (-0.36, 0.7, 0.24), (0.66, 0.0, 0.24)] {
        pool(p, at(x, y), vec2(r, r * 0.4), Tone::Deep);
    }
    bare(p, at(-0.76, 0.5), 0.8, 1.0, Tone::DarkEarth);
    reeds(p, at(0.5, 0.64), 0.5);
    reeds(p, at(0.88, 0.34), 0.56);
    let way = Pen::smooth(&[
        at(0.2, 0.88),
        at(0.0, 0.72),
        at(0.2, 0.5),
        at(0.2, 0.24),
        at(-0.16, 0.02),
        at(-0.1, -0.3),
    ]);
    let n = way.len() - 1;
    let end = |i: usize, s: f32| way[i] + vec2(s * (0.07 + 0.24 * i as f32 / n as f32), 0.0);
    for (i, t) in way.windows(2).enumerate().step_by(2) {
        let low = (t[1] - t[0]) * 1.55;
        let plank = [end(i, -1.0), end(i, 1.0), end(i, 1.0) + low, end(i, -1.0) + low];
        let under: Vec<_> = plank.iter().map(|q| *q + vec2(0.0, 0.05)).collect();
        p.area(&under, Tone::Ink);
        p.shape(&plank, if i % 4 == 0 { Tone::Dune } else { Tone::Earth }, THIN * 0.9);
    }
    for (i, s) in [(8, 1.1), (18, -1.1), (26, 1.1), (n, -1.06)] {
        let foot = end(i.min(n), s);
        let high = 0.24 + 0.3 * i as f32 / n as f32;
        p.line(&[foot + vec2(0.0, 0.06), foot - vec2(0.0, high)], 0.08, Tone::Ink);
        p.line(&[foot + vec2(0.0, 0.05), foot - vec2(0.0, high - 0.02)], 0.04, Tone::Wood);
        if s < 0.0 {
            ball(p, foot - vec2(0.0, high + 0.05), 0.075, Tone::Gold, THIN);
        }
    }
    reeds(p, at(-0.82, -0.02), 0.6);
    reeds(p, at(0.6, -0.16), 0.56);
}

fn peat(p: &mut Pen) {
    // The bog, and the wall where they cut.
    hard(
        p,
        O,
        1.0,
        &[(-1.02, 0.1), (-0.96, 0.56), (-0.3, 0.68), (0.5, 0.66), (1.0, 0.5), (1.02, 0.1)],
        Tone::Marsh,
        W,
    );
    let steps = [
        (-1.02, -0.18),
        (-1.02, 0.38),
        (-0.36, 0.38),
        (-0.36, 0.16),
        (0.3, 0.16),
        (0.3, 0.38),
        (1.02, 0.38),
        (1.02, -0.18),
    ];
    hard(p, O, 1.0, &steps, Tone::DarkEarth, W);
    hard(p, O, 1.0, &[(-0.36, 0.16), (0.3, 0.16), (0.3, 0.38), (-0.36, 0.38)], Tone::Coal, THIN);
    hard(p, O, 1.0, &[(-0.36, 0.0), (0.3, 0.0), (0.3, 0.16), (-0.36, 0.16)], Tone::Earth, THIN);
    for (a, b) in [(-1.02, -0.36), (0.3, 1.02)] {
        p.area(&on(O, 1.0, 0.0, &[(a, 0.3), (b, 0.3), (b, 0.38), (a, 0.38)]), Tone::DarkLeaf);
        for (x, y, far) in [(0.0, 0.2, 0.55), (0.62, 0.22, 0.3), (0.2, 0.08, 0.7), (0.05, -0.01, 0.4)] {
            let from = a + (b - a) * x;
            p.line(&slack(at(from, y), at(from + (b - a) * far, y), 0.012), THIN * 0.8, Tone::Ink);
        }
    }
    hard(p, O, 1.0, &[(-1.02, -0.2), (1.02, -0.2), (1.02, -0.06), (-1.02, -0.06)], Tone::Deep, W);
    for x in [-0.66, 0.0, 0.62] {
        ripple(p, x, -0.13, 0.12);
    }
    // Bricks of peat, piled up to dry.
    for (x, y, s) in [(0.1, 0.56, 0.72), (-0.64, 0.46, 1.0), (0.68, 0.46, 1.0)] {
        for (row, count) in [4, 3, 2, 1].into_iter().enumerate() {
            for i in 0..count {
                let left = x + (i as f32 - count as f32 * 0.5) * 0.17 * s;
                let turn = [0.1, -0.08, 0.03][(row * 2 + i) % 3];
                let middle = at(left + 0.085 * s, y + (row as f32 * 0.115 + 0.055) * s);
                let brick =
                    on(middle, s, turn, &[(-0.08, -0.05), (0.085, -0.055), (0.075, 0.055), (-0.085, 0.05)]);
                p.shape(&brick, if (row + i) % 2 == 0 { Tone::Wood } else { Tone::DarkEarth }, THIN * 0.9);
            }
        }
    }
    // The spade in the step.
    hard(
        p,
        at(-0.06, 0.08),
        1.0,
        &[(-0.1, 0.24), (0.1, 0.24), (0.1, 0.06), (0.0, -0.02), (-0.1, 0.06)],
        Tone::Iron,
        THIN,
    );
    limbs(
        p,
        at(-0.06, 0.3),
        1.0,
        &[(&[(0.0, 0.0), (0.0, 0.66)], 0.045, 0.045), (&[(-0.1, 0.66), (0.1, 0.66)], 0.05, 0.05)],
        Tone::Dune,
        THIN,
    );
}

fn ruin(p: &mut Pen) {
    pool(p, at(0.0, 0.02), vec2(1.05, 0.3), Tone::Deep);
    // A tower that leans.
    let (o, lean) = (at(-0.48, 0.0), -0.17);
    p.shape(
        &on(
            o,
            1.0,
            lean,
            &[
                (-0.25, 0.0),
                (0.25, 0.0),
                (0.25, 1.0),
                (0.12, 0.94),
                (0.06, 1.12),
                (-0.06, 1.16),
                (-0.1, 1.3),
                (-0.25, 1.3),
            ],
        ),
        Tone::Rock,
        W,
    );
    p.area(
        &on(o, 1.0, lean, &[(0.08, 0.0), (0.235, 0.0), (0.235, 0.97), (0.12, 0.91), (0.08, 1.02)]),
        Tone::DarkRock,
    );
    for y in [0.36, 0.78] {
        p.area(
            &on(o, 1.0, lean, &[(-0.1, y), (0.04, y), (0.04, y + 0.16), (-0.03, y + 0.23), (-0.1, y + 0.16)]),
            Tone::Ink,
        );
    }
    for (x, y) in [(-0.2, 0.26), (-0.18, 0.68), (-0.2, 1.1), (-0.06, 0.64)] {
        p.line(&on(o, 1.0, lean, &[(x, y), (x + 0.1, y)]), THIN * 0.7, Tone::Ink);
    }
    // An arch, half of it gone.
    let part = |from: f32, to: f32, foot: [(f32, f32); 2]| -> Vec<(f32, f32)> {
        let round = |r: f32| {
            (0..=8)
                .map(move |i| from + (to - from) * i as f32 / 8.0)
                .map(move |a| (0.44 - a.cos() * r, 0.62 + a.sin() * r))
        };
        foot.into_iter().chain(round(0.42)).chain(round(0.24).collect::<Vec<_>>().into_iter().rev()).collect()
    };
    hard(p, O, 1.0, &part(0.0, 1.8, [(0.2, 0.0), (0.02, 0.0)]), Tone::Rock, W * 0.9);
    hard(p, O, 1.0, &part(PI, 2.45, [(0.68, 0.0), (0.86, 0.0)]), Tone::Rock, W * 0.9);
    for x in [0.14, 0.8] {
        p.area(&on(O, 1.0, 0.0, &[(x, 0.0), (x + 0.045, 0.0), (x + 0.045, 0.6), (x, 0.6)]), Tone::DarkRock);
    }
    for a in [0.4_f32, 0.85, 1.3, 2.75] {
        let on_arch = |r: f32| at(0.44 - a.cos() * r, 0.62 + a.sin() * r);
        p.line(&[on_arch(0.25), on_arch(0.41)], THIN * 0.8, Tone::Ink);
    }
    for x in [0.11, 0.77] {
        hard(
            p,
            at(x, 0.56),
            1.0,
            &[(-0.12, 0.0), (0.12, 0.0), (0.12, 0.08), (-0.12, 0.08)],
            Tone::Wall,
            THIN,
        );
    }
    // The water stands in front of their feet.
    let front: Vec<_> =
        (0..=12).map(|i| i as f32 / 12.0 * PI).map(|a| at(-a.cos() * 0.9, 0.06 - a.sin() * 0.24)).collect();
    p.area(&front, Tone::Deep);
    for (x, half) in [(-0.48, 0.32), (0.11, 0.15), (0.77, 0.15)] {
        rings(p, x, 0.06, half);
    }
    for (x, y, w) in [(-0.86, 1.28, 0.13), (-0.44, 0.99, 0.11), (0.16, 0.95, 0.11), (0.84, 0.78, 0.08)] {
        crowns(p, &[(x, y, w, w * 0.5)], Tone::Leaf, THIN * 0.7);
    }
    crow(p, at(0.44, 1.03), 0.24, Tone::Coal);
    reeds(p, at(0.94, 0.0), 0.5);
    reeds(p, at(-0.9, -0.06), 0.46);
    pad(p, 0.34, -0.1, 0.12, Tone::Leaf);
    pad(p, -0.1, -0.14, 0.1, Tone::DarkLeaf);
}
