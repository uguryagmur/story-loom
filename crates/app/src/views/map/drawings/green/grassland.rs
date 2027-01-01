//! Ten open lands: what people grow and what grazes there.

use super::{
    forest_props::{
        Beast, THIN, W, at, ball, beast, crow, crowns, dot, fence, ground, hard, leaf, limbs, on, sheep,
        slack, soft, wanderer,
    },
    pen::{Art, Pen, shade},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, vec2};
use std::f32::consts::TAU;

const O: Pos2 = Pos2::ZERO;

pub fn grassland(n: usize) -> Art {
    let mut p = Pen::new(123, n);
    match n {
        // A vineyard.
        0 => vineyard(&mut p),
        // An orchard: apples, a ladder, a basket.
        1 => orchard(&mut p),
        // Rice on terraces.
        2 => terraces(&mut p),
        // A field of tulips.
        3 => tulips(&mut p),
        // Hay.
        4 => hay(&mut p),
        // A tent of felt on the steppe, and its horse.
        5 => steppe(&mut p),
        // A pasture with its fence.
        6 => {
            ground(&mut p, at(0.0, 0.2), vec2(1.04, 0.42), Tone::Meadow);
            p.leafy(at(0.72, 0.4), 0.85, Tone::Leaf);
            sheep(&mut p, at(-0.76, 0.28), 0.4);
            beast(&mut p, at(0.18, 0.06), 0.84, Beast::Cow, Tone::Snow, W * 0.8);
            for (x, y) in [(-0.84, 0.12), (-0.46, 0.14), (0.7, 0.14), (-0.66, 0.22), (0.86, 0.24)] {
                p.tuft(at(x, y), 0.1, Tone::DarkLeaf);
            }
            fence(&mut p, at(-1.0, -0.12), at(1.0, -0.12), 0.32, 7);
        }
        // Maize, and the one who keeps the birds away.
        7 => maize(&mut p),
        // Lavender up to the house.
        8 => lavender(&mut p),
        // Sunflowers.
        _ => sunflowers(&mut p),
    }
    p.done()
}

fn grapes(p: &mut Pen, x: f32, y: f32, s: f32) {
    for (row, count) in [3, 2, 1].into_iter().enumerate() {
        for i in 0..count {
            let off = i as f32 - (count - 1) as f32 * 0.5;
            ball(p, at(x + off * s * 0.36, y - row as f32 * s * 0.3), s * 0.21, Tone::Purple, THIN * 0.6);
        }
    }
}

fn vineyard(p: &mut Pen) {
    let hill = [
        (-1.05, 0.0),
        (-0.9, 0.36),
        (-0.4, 0.7),
        (0.2, 0.84),
        (0.7, 0.7),
        (1.0, 0.36),
        (1.05, -0.12),
        (0.5, -0.29),
        (-0.5, -0.29),
        (-1.05, -0.12),
    ];
    soft(p, O, 1.0, &hill, Tone::Earth, W);
    // Rows that come down the hill.
    for i in 0..7 {
        let t = i as f32 / 6.0 * 2.0 - 1.0;
        let (top, foot) = (at(0.1 + t * 0.44, 0.76 - (t - 0.1).abs() * 0.1), at(t * 0.96, 0.2));
        for (k, part) in [0.0, 0.33, 0.66, 1.0].into_iter().enumerate() {
            let here = top + (foot - top) * part;
            let size = 0.07 + 0.03 * k as f32;
            crowns(p, &[(here.x, -here.y, size, size * 0.85)], Tone::Leaf, 0.012);
        }
    }
    p.house(at(0.0, 0.8), 0.34, Tone::Roof);
    let cypress = [(0.0, 0.0), (-0.07, 0.2), (0.0, 0.56), (0.07, 0.2)];
    for x in [-0.14, 0.46] {
        soft(p, at(x, 0.78), 1.0, &cypress, Tone::Pine, THIN);
    }
    // The first row, near enough to see what hangs there.
    for y in [0.02, 0.2] {
        p.line(&[at(-0.98, y), at(0.98, y)], 0.022, Tone::Ink);
    }
    for x in [-0.95, -0.32, 0.32, 0.95] {
        hard(
            p,
            at(x, -0.24),
            1.0,
            &[(-0.035, 0.0), (0.035, 0.0), (0.035, 0.56), (-0.035, 0.56)],
            Tone::Wood,
            THIN,
        );
    }
    for x in [-0.64, 0.0, 0.64] {
        limbs(
            p,
            at(x, -0.24),
            1.0,
            &[(&[(0.0, 0.0), (0.03, 0.14), (-0.02, 0.34)], 0.07, 0.05)],
            Tone::Wood,
            THIN,
        );
        crowns(p, &[(x - 0.13, 0.16, 0.18, 0.13), (x + 0.13, 0.16, 0.18, 0.13)], Tone::Leaf, THIN);
        for (off, y) in [(-0.16, 0.08), (0.14, 0.1)] {
            grapes(p, x + off, y, 0.22);
        }
    }
}

fn orchard(p: &mut Pen) {
    ground(p, at(0.0, 0.18), vec2(1.04, 0.4), Tone::Meadow);
    for (x, y, s) in
        [(-0.66, 0.42, 0.72), (0.0, 0.46, 0.72), (0.66, 0.42, 0.72), (-0.44, -0.04, 1.02), (0.5, -0.04, 1.02)]
    {
        limbs(
            p,
            at(x, y),
            s,
            &[
                (&[(0.0, 0.0), (0.0, 0.4)], 0.12, 0.09),
                (&[(0.0, 0.26), (0.14, 0.42)], 0.05, 0.04),
                (&[(0.0, 0.26), (-0.14, 0.42)], 0.05, 0.04),
            ],
            Tone::Wood,
            THIN,
        );
        crowns(p, &[(x, y + s * 0.64, s * 0.4, s * 0.32)], Tone::Leaf, W * 0.8);
        for (a, b) in [(-0.24, 0.66), (-0.08, 0.8), (-0.06, 0.5), (0.1, 0.64), (0.24, 0.74), (0.22, 0.5)] {
            ball(p, at(x + a * s, y + b * s), 0.048 * s, Tone::Lava, THIN * 0.6);
        }
    }
    for side in [0.0, 0.14] {
        p.line(&[at(-0.06 + side, -0.14), at(0.2 + side * 0.6, 0.66)], 0.034, Tone::Ink);
    }
    for k in 0..7 {
        let t = 0.08 + k as f32 * 0.13;
        p.line(
            &[at(-0.06 + 0.26 * t, -0.14 + 0.8 * t), at(0.08 + 0.2 * t, -0.14 + 0.8 * t)],
            0.03,
            Tone::Ink,
        );
    }
    for (x, y) in [(-0.1, 0.17), (0.0, 0.2), (0.1, 0.17)] {
        ball(p, at(x - 0.06, y - 0.2), 0.055, Tone::Lava, THIN * 0.7);
    }
    hard(
        p,
        at(-0.06, -0.24),
        1.0,
        &[(-0.13, 0.0), (0.13, 0.0), (0.18, 0.18), (-0.18, 0.18)],
        Tone::Dune,
        THIN,
    );
    p.line(&[at(-0.22, -0.14), at(0.1, -0.14)], THIN * 0.6, Tone::Ink);
}

fn terraces(p: &mut Pen) {
    let shape = p.blob(O, vec2(1.0, 1.0), 0.2, 54);
    let colors = [Tone::Leaf, Tone::Shallow, Tone::Meadow, Tone::Shallow, Tone::Leaf];
    for (i, color) in colors.into_iter().enumerate() {
        let k = i as f32;
        let (o, r) = (at(0.06 * k, 0.21 * k), vec2(1.0 - 0.175 * k, 0.4 - 0.066 * k));
        let low: Vec<_> = shape.iter().map(|e| o + vec2(e.x * r.x, e.y * r.y + 0.12)).collect();
        let top: Vec<_> = shape.iter().map(|e| o + e.to_vec2() * r).collect();
        p.shape(&low, Tone::DarkEarth, W);
        p.shape(&top, Tone::Earth, THIN);
        let field: Vec<_> = shape.iter().map(|e| o + e.to_vec2() * r * 0.93).collect();
        p.area(&field, color);
        // Young rice in rows along the edge.
        for j in 0..9 {
            let a = 0.3 + j as f32 * 0.32;
            let here = o + vec2(a.cos() * r.x * 0.76, a.sin() * r.y * 0.74);
            if i < 4 {
                p.tuft(here, 0.07, if i % 2 == 0 { Tone::DarkLeaf } else { Tone::Pine });
            }
        }
    }
    p.palm(at(0.44, 0.86), 0.5, 0.1);
    p.house(at(0.1, 0.84), 0.26, Tone::Gold);
    wanderer(p, at(-0.44, 0.1), 0.28, Tone::Blue);
}

fn tulip(p: &mut Pen, x: f32, y: f32, s: f32, color: Tone) {
    let o = at(x, y);
    leaf(p, o, o + vec2(-0.26, -0.6) * s, -0.06 * s, 0.17 * s, Tone::Leaf, THIN * 0.8);
    leaf(p, o, o + vec2(0.28, -0.5) * s, -0.06 * s, 0.17 * s, Tone::DarkLeaf, THIN * 0.8);
    p.line(&on(o, s, 0.0, &[(0.0, 0.0), (0.0, 0.74)]), 0.055 * s + 0.03, Tone::Ink);
    p.line(&on(o, s, 0.0, &[(0.0, 0.0), (0.0, 0.74)]), 0.055 * s, Tone::Leaf);
    let cup = [
        (0.0, 0.64),
        (-0.18, 0.72),
        (-0.22, 0.92),
        (-0.2, 1.14),
        (-0.1, 0.98),
        (0.0, 1.18),
        (0.1, 0.98),
        (0.2, 1.14),
        (0.22, 0.92),
        (0.18, 0.72),
    ];
    hard(p, o, s, &cup, color, THIN * 1.2);
    p.area(
        &on(o, s, 0.0, &[(0.07, 0.69), (0.16, 0.74), (0.2, 0.92), (0.185, 1.08), (0.1, 0.95)]),
        shade(color),
    );
}

fn tulips(p: &mut Pen) {
    // Coloured stripes up to the horizon.
    let colors = [Tone::Lava, Tone::Gold, Tone::Purple, Tone::Snow, Tone::Lava, Tone::Gold, Tone::Purple];
    let n = colors.len() as f32;
    let far = |t: f32| at(-0.62 + 1.24 * t, 1.16);
    let near = |t: f32| at(-1.2 + 2.4 * t, 0.0);
    for (i, color) in colors.into_iter().enumerate() {
        let (a, b) = (i as f32 / n, (i as f32 + 0.72) / n);
        p.shape(&[near(a), near((i + 1) as f32 / n), far((i + 1) as f32 / n), far(a)], Tone::Leaf, 0.012);
        p.shape(&[near(a), near(b), far(b), far(a)], color, 0.016);
        for k in 1..9 {
            let t = k as f32 / 9.0;
            let (l, r) = (near(a) + (far(a) - near(a)) * t, near(b) + (far(b) - near(b)) * t);
            p.line(&slack(l, r, 0.02), 0.012, if color == Tone::Snow { Tone::Rock } else { shade(color) });
        }
    }
    p.ring(&[near(0.0), near(1.0), far(1.0), far(0.0)], THIN, Tone::Ink);
    for (i, (x, y)) in
        [(-0.98, -0.16), (-0.5, -0.22), (0.0, -0.18), (0.5, -0.22), (0.98, -0.16)].into_iter().enumerate()
    {
        tulip(p, x, y, 0.66, [Tone::Gold, Tone::Lava, Tone::Snow, Tone::Roof, Tone::Gold][i]);
    }
}

fn hay(p: &mut Pen) {
    ground(p, at(0.06, 0.0), vec2(1.2, 0.28), Tone::Meadow);
    for (x, y, s) in [(-0.1, 0.24, 0.78), (0.64, 0.12, 0.92), (-0.5, -0.06, 1.1)] {
        let o = at(x, y);
        p.line(&on(o, s, 0.0, &[(0.0, 0.8), (0.0, 1.12)]), 0.05, Tone::Ink);
        let heap = [
            (-0.44, 0.0),
            (-0.46, 0.2),
            (-0.36, 0.52),
            (-0.16, 0.86),
            (0.0, 0.98),
            (0.16, 0.86),
            (0.36, 0.52),
            (0.46, 0.2),
            (0.44, 0.0),
            (0.2, -0.05),
            (-0.2, -0.05),
        ];
        soft(p, o, s, &heap, Tone::Gold, W);
        p.area(
            &on(
                o,
                s,
                0.0,
                &[
                    (0.02, 0.94),
                    (0.14, 0.84),
                    (0.33, 0.52),
                    (0.43, 0.2),
                    (0.41, 0.02),
                    (0.16, -0.02),
                    (0.2, 0.4),
                ],
            ),
            Tone::Dune,
        );
        for (a, b) in [
            (-0.3, 0.14),
            (-0.1, 0.1),
            (0.12, 0.16),
            (0.3, 0.1),
            (-0.2, 0.4),
            (0.0, 0.36),
            (0.18, 0.44),
            (-0.08, 0.62),
            (0.08, 0.66),
        ] {
            p.line(&on(o, s, 0.0, &[(a * 0.8, b + 0.14), (a, b)]), THIN * 0.7, Tone::Wood);
        }
    }
    // The fork in the ground.
    p.line(&[at(0.2, -0.16), at(0.3, 0.44)], 0.05, Tone::Ink);
    p.line(&[at(0.2, -0.16), at(0.3, 0.44)], 0.02, Tone::Dune);
    for x in [-0.1, 0.0, 0.1] {
        p.line(&on(at(0.3, 0.42), 1.0, 0.16, &[(0.0, 0.0), (x, 0.05), (x, 0.28)]), 0.03, Tone::Ink);
    }
    for (x, y) in [(0.86, -0.06), (0.52, -0.12), (-0.94, 0.06), (0.02, -0.14)] {
        p.tuft(at(x, y), 0.11, Tone::DarkLeaf);
    }
}

fn steppe(p: &mut Pen) {
    ground(p, at(0.0, 0.02), vec2(1.04, 0.22), Tone::Gold);
    for (x, y, s) in [(-0.02, 0.98, 0.07), (0.08, 1.1, 0.1), (0.24, 1.24, 0.13)] {
        crowns(p, &[(x - 0.3, y, s, s * 0.75)], Tone::Smoke, THIN * 0.8);
    }
    let o = at(-0.34, 0.0);
    hard(p, o, 1.0, &[(-0.6, 0.0), (0.6, 0.0), (0.6, 0.44), (-0.6, 0.44)], Tone::Wall, W);
    p.area(&on(o, 1.0, 0.0, &[(0.34, 0.02), (0.58, 0.02), (0.58, 0.44), (0.34, 0.44)]), Tone::Rock);
    hard(
        p,
        o,
        1.0,
        &[(-0.66, 0.42), (0.66, 0.42), (0.46, 0.68), (0.14, 0.88), (-0.14, 0.88), (-0.46, 0.68)],
        Tone::Snow,
        W,
    );
    p.area(
        &on(o, 1.0, 0.0, &[(0.36, 0.44), (0.62, 0.44), (0.44, 0.66), (0.14, 0.85), (0.06, 0.85)]),
        Tone::Ice,
    );
    hard(p, o, 1.0, &[(-0.15, 0.87), (0.15, 0.87), (0.11, 0.95), (-0.11, 0.95)], Tone::Wood, THIN);
    for y in [0.13, 0.36] {
        p.line(&on(o, 1.0, 0.0, &[(-0.59, y), (0.59, y)]), 0.045, Tone::Roof);
    }
    for x in [-0.4, 0.4] {
        p.line(&on(o, 1.0, 0.0, &[(x * 0.3, 0.86), (x, 0.44)]), THIN * 0.7, Tone::Soft);
    }
    hard(p, o, 1.0, &[(-0.15, -0.02), (0.15, -0.02), (0.15, 0.38), (-0.15, 0.38)], Tone::Roof, THIN * 1.2);
    hard(p, o, 1.0, &[(-0.06, 0.1), (0.0, 0.18), (0.06, 0.1), (0.0, 0.02)], Tone::Gold, THIN * 0.5);
    beast(p, at(0.76, -0.08), 0.6, Beast::Horse, Tone::Earth, THIN * 1.2);
    for (x, y) in [(-0.9, -0.12), (0.06, -0.13), (0.92, 0.0), (0.3, 0.1), (-0.5, -0.15)] {
        p.tuft(at(x, y), 0.13, Tone::Soft);
    }
}

fn maize(p: &mut Pen) {
    ground(p, O, vec2(1.02, 0.16), Tone::Earth);
    let stalk = |p: &mut Pen, x: f32, y: f32, s: f32, side: f32| {
        let o = at(x, y);
        for (k, high) in [0.2, 0.42, 0.62].into_iter().enumerate() {
            let turn = if k % 2 == 0 { side } else { -side };
            let from = o - vec2(0.0, high * s);
            leaf(
                p,
                from,
                from + vec2(turn * 0.27, 0.05) * s,
                0.13 * s,
                0.1 * s,
                if k == 1 { Tone::DarkLeaf } else { Tone::Leaf },
                THIN * 0.7,
            );
        }
        limbs(p, o, s, &[(&[(0.0, 0.0), (0.0, 0.9)], 0.05, 0.03)], Tone::Leaf, THIN * 0.7);
        for lean in [-0.1, 0.0, 0.1] {
            p.line(&on(o, s, 0.0, &[(0.0, 0.88), (lean, 1.08)]), 0.03, Tone::Autumn);
        }
        for (turn, high) in [(side, 0.44), (-side, 0.3)] {
            let (from, to) = (o + vec2(0.01 * turn, -high) * s, o + vec2(0.13 * turn, -high - 0.26) * s);
            leaf(p, from, to, 0.0, 0.15 * s, Tone::Gold, THIN * 0.8);
            leaf(p, from, from + vec2(0.13 * turn, -0.12) * s, 0.0, 0.08 * s, Tone::Leaf, THIN * 0.7);
        }
    };
    for (i, x) in [-0.84, -0.48, 0.48, 0.84].into_iter().enumerate() {
        stalk(p, x, 0.08, 1.05, if i % 2 == 0 { 1.0 } else { -1.0 });
    }
    // The scarecrow.
    let o = at(0.0, -0.04);
    limbs(
        p,
        o,
        1.0,
        &[(&[(0.0, 0.0), (0.0, 1.1)], 0.07, 0.07), (&[(-0.56, 0.92), (0.56, 0.92)], 0.055, 0.055)],
        Tone::Wood,
        THIN,
    );
    for side in [-1.0, 1.0] {
        for (a, b) in [(0.6, 0.98), (0.64, 0.91), (0.59, 0.84)] {
            p.line(&on(o, 1.0, 0.0, &[(side * 0.44, 0.91), (side * a, b)]), 0.03, Tone::Dune);
        }
    }
    let coat = [
        (-0.46, 1.01),
        (0.46, 1.01),
        (0.46, 0.79),
        (0.2, 0.78),
        (0.24, 0.36),
        (0.1, 0.43),
        (0.0, 0.34),
        (-0.1, 0.43),
        (-0.24, 0.36),
        (-0.2, 0.78),
        (-0.46, 0.79),
    ];
    hard(p, o, 1.0, &coat, Tone::Blue, W * 0.8);
    hard(p, o, 1.0, &[(0.02, 0.56), (0.14, 0.58), (0.13, 0.7), (0.01, 0.68)], Tone::Roof, THIN * 0.6);
    ball(p, at(0.0, 1.12), 0.15, Tone::Sand, THIN * 1.2);
    for x in [-0.055, 0.055] {
        dot(p, at(x, 1.13), 0.02, Tone::Ink);
    }
    p.line(&slack(at(-0.06, 1.06), at(0.06, 1.06), 0.02), 0.018, Tone::Ink);
    hard(
        p,
        o,
        1.0,
        &[(-0.28, 1.24), (0.28, 1.24), (0.13, 1.31), (0.07, 1.52), (-0.1, 1.48), (-0.13, 1.31)],
        Tone::Wood,
        W * 0.8,
    );
    crow(p, at(0.36, 0.96), 0.24, Tone::Coal);
    for (x, s, side) in [(-0.66, 0.84, -1.0), (0.66, 0.84, 1.0)] {
        stalk(p, x, -0.1, s, side);
    }
}

fn lavender(p: &mut Pen) {
    hard(p, O, 1.0, &[(-1.05, -0.1), (1.05, -0.1), (0.72, 0.66), (-0.72, 0.66)], Tone::Dune, THIN);
    for (x, s) in [(-0.62, 0.5), (-0.42, 0.62)] {
        soft(p, at(x, 0.64), s, &[(0.0, 0.0), (-0.13, 0.3), (0.0, 1.0), (0.13, 0.3)], Tone::Pine, THIN);
    }
    p.house(at(0.1, 0.64), 0.46, Tone::Roof);
    for i in 0..5 {
        let t = i as f32 / 4.0 * 2.0 - 1.0;
        // Each row is one long bush with a wavy edge.
        let side = |s: f32| {
            move |k: usize| {
                let part = k as f32 / 16.0;
                let wide = (0.165 - 0.115 * part) * (0.88 + 0.16 * (k % 2) as f32);
                at(t * (0.86 - 0.34 * part) + s * wide, 0.02 + 0.64 * part.powf(0.8))
            }
        };
        let edge: Vec<_> = (0..=16).map(side(-1.0)).chain((0..=16).rev().map(side(1.0))).collect();
        p.shape(&edge, Tone::Purple, THIN);
        for k in 2..15 {
            let here = side(0.0)(k);
            let size = 0.1 - 0.0045 * k as f32;
            for x in [-0.5, 0.5] {
                p.line(
                    &[here + vec2(x * size, 0.0), here + vec2(x * size * 1.3, -size * 0.6)],
                    0.016,
                    if x < 0.0 { Tone::Ice } else { Tone::Ink },
                );
            }
        }
        // Its near end: blossoms on their stems.
        for k in 0..7 {
            let lean = k as f32 / 6.0 * 2.0 - 1.0;
            let foot = at(t * 0.88 + lean * 0.05, -0.16);
            let top = foot + vec2(lean * 0.13, -0.3 + lean.abs() * 0.07);
            p.line(&[foot, top], 0.018, Tone::DarkLeaf);
            p.line(&[foot + (top - foot) * 0.48, top + (top - foot) * 0.06], 0.07, Tone::Ink);
            p.line(&[foot + (top - foot) * 0.52, top + (top - foot) * 0.02], 0.045, Tone::Purple);
        }
    }
}

fn sunflowers(p: &mut Pen) {
    ground(p, O, vec2(0.96, 0.14), Tone::Leaf);
    for (x, y, high, r) in [
        (-0.34, 0.06, 0.94, 0.2),
        (0.36, 0.06, 1.0, 0.2),
        (-0.72, -0.02, 0.84, 0.25),
        (0.74, -0.02, 0.8, 0.25),
        (0.0, -0.06, 1.3, 0.33),
    ] {
        let o = at(x, y);
        for (side, part) in [(-1.0, 0.24), (1.0, 0.38), (-1.0, 0.54)] {
            let from = o - vec2(0.0, high * part);
            leaf(
                p,
                from,
                from + vec2(side * 0.32, -0.08),
                0.05,
                0.19,
                if side < 0.0 { Tone::Leaf } else { Tone::DarkLeaf },
                THIN * 0.9,
            );
        }
        limbs(p, o, 1.0, &[(&[(0.0, 0.0), (0.0, high)], 0.065, 0.055)], Tone::Leaf, THIN);
        let face = o - vec2(0.0, high);
        for (count, far, color, turn) in [(13, 1.25, Tone::Autumn, 0.24), (13, 1.1, Tone::Gold, 0.0)] {
            let edge: Vec<_> = (0..count * 4)
                .map(|i| {
                    let a = i as f32 / (count * 4) as f32 * TAU + turn;
                    face + vec2(a.cos(), a.sin()) * r * far * [0.66, 0.9, 1.0, 0.9][i % 4]
                })
                .collect();
            p.shape(&edge, color, THIN);
        }
        ball(p, face, r * 0.5, Tone::Wood, THIN);
        for a in (0..6).map(|i| i as f32 * 1.05) {
            dot(p, face + vec2(a.cos(), a.sin()) * r * 0.28, r * 0.05, Tone::Gold);
        }
    }
}
