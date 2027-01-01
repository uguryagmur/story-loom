//! Ten places in the hot wet forest.

use super::{
    forest_props::{
        Limb, THIN, W, at, ball, crowns, dot, frond, ground, hard, hut, leaf, limbs, on, pool, slack, soft,
        wanderer,
    },
    pen::{Art, Pen},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};

const O: Pos2 = Pos2::ZERO;

pub fn jungle(n: usize) -> Art {
    let mut p = Pen::new(122, n);
    match n {
        // A giant fern, somebody below it.
        0 => fern(&mut p),
        // A temple in steps that the forest takes back.
        1 => temple(&mut p),
        // Mangroves on their roots in the sea.
        2 => mangroves(&mut p),
        // A banana plant.
        3 => banana(&mut p),
        // A baobab.
        4 => baobab(&mut p),
        // A plant that eats more than flies.
        5 => trap(&mut p),
        // A bridge of ropes above a gorge.
        6 => bridge(&mut p),
        // A river through the jungle, and a canoe.
        7 => river(&mut p),
        // Houses high in a tree.
        8 => tree_houses(&mut p),
        // A head of stone, forgotten.
        _ => idol(&mut p),
    }
    p.done()
}

fn bush(p: &mut Pen, x: f32, y: f32, s: f32) {
    for (i, (a, b)) in
        [(-0.9, 0.35), (0.9, 0.35), (-0.55, 0.85), (0.6, 0.8), (0.02, 1.0)].into_iter().enumerate()
    {
        let color = if i % 2 == 0 { Tone::DarkLeaf } else { Tone::Leaf };
        leaf(p, at(x, y), at(x + a * s, y + b * s), 0.12 * s, 0.34 * s, color, THIN * 0.8);
    }
}

fn fern(p: &mut Pen) {
    p.part = 0.7;
    ground(p, O, vec2(0.8, 0.12), Tone::DarkLeaf);
    for (x, y, high, color) in [
        (-0.3, 1.25, 0.1, Tone::DarkLeaf),
        (0.34, 1.2, 0.1, Tone::DarkLeaf),
        (-0.72, 0.92, 0.26, Tone::DarkLeaf),
        (0.76, 0.9, 0.26, Tone::DarkLeaf),
        (-1.0, 0.36, 0.42, Tone::Leaf),
        (1.0, 0.34, 0.42, Tone::Leaf),
    ] {
        frond(p, at(0.0, 0.06), at(x, y), high, 0.42, color);
    }
    // Young leaves, still rolled up.
    for (x, high, side) in [(-0.05, 0.72, -1.0), (0.1, 0.94, 1.0)] {
        let mut way = vec![at(0.0, 0.04), at(x, high * 0.5)];
        for i in 0..14 {
            let a = i as f32 * 0.62;
            let r = 0.13 - i as f32 * 0.008;
            way.push(at(x + side * (0.13 - a.cos() * r), high + a.sin() * r));
        }
        p.line(&way, 0.1, Tone::Ink);
        p.line(&way, 0.055, Tone::Meadow);
    }
    wanderer(p, at(-0.5, -0.08), 0.36, Tone::Roof);
}

fn temple(p: &mut Pen) {
    ground(p, at(0.0, 0.02), vec2(1.04, 0.2), Tone::DarkLeaf);
    p.palm(at(-0.84, 0.12), 1.05, -0.08);
    p.palm(at(0.84, 0.12), 1.15, 0.06);
    for i in 0..4 {
        let (y, w) = (i as f32 * 0.24, 0.84 - i as f32 * 0.17);
        hard(p, at(0.0, y), 1.0, &[(-w, 0.0), (w, 0.0), (w - 0.07, 0.24), (-w + 0.07, 0.24)], Tone::Rock, W);
        p.area(
            &on(
                at(0.0, y),
                1.0,
                0.0,
                &[(w * 0.62, 0.02), (w - 0.02, 0.02), (w - 0.085, 0.22), (w * 0.62, 0.22)],
            ),
            Tone::DarkRock,
        );
    }
    hard(p, at(0.0, 0.96), 1.0, &[(-0.23, 0.0), (0.23, 0.0), (0.2, 0.28), (-0.2, 0.28)], Tone::Rock, W);
    hard(p, at(0.0, 1.22), 1.0, &[(-0.29, 0.0), (0.29, 0.0), (0.22, 0.12), (-0.22, 0.12)], Tone::DarkRock, W);
    p.area(&on(at(0.0, 0.97), 1.0, 0.0, &[(-0.08, 0.0), (0.08, 0.0), (0.07, 0.2), (-0.07, 0.2)]), Tone::Ink);
    hard(p, O, 1.0, &[(-0.24, 0.0), (0.24, 0.0), (0.13, 0.96), (-0.13, 0.96)], Tone::Wall, THIN);
    for i in 1..11 {
        let (y, w) = (i as f32 * 0.087, 0.24 - i as f32 * 0.01);
        p.line(&[at(-w, y), at(w, y)], 0.014, Tone::Soft);
    }
    // Green hangs over the steps.
    for (x, y, far) in [
        (-0.62, 0.24, 0.17),
        (-0.42, 0.48, 0.3),
        (-0.26, 0.72, 0.18),
        (0.46, 0.48, 0.2),
        (0.34, 0.72, 0.34),
        (0.62, 0.24, 0.17),
        (-0.18, 1.34, 0.28),
    ] {
        vine(p, at(x, y + 0.02), far);
        crowns(p, &[(x, y + 0.03, 0.12, 0.055)], Tone::Leaf, THIN * 0.7);
    }
    for (x, y, s) in [(-0.66, -0.1, 0.32), (0.64, -0.1, 0.34), (-0.98, -0.04, 0.22), (0.98, -0.02, 0.22)] {
        bush(p, x, y, s);
    }
}

/// It hangs from this point, with leaves on both sides.
fn vine(p: &mut Pen, from: Pos2, far: f32) {
    p.line(&[from, from + vec2(0.02, far * 0.5), from + vec2(0.0, far)], 0.024, Tone::Pine);
    for k in 1..=3 {
        let side = if k % 2 == 0 { 0.05 } else { -0.05 };
        let here = from + vec2(0.005, far * k as f32 / 3.0);
        leaf(p, here, here + vec2(side * 1.3, 0.045), 0.0, 0.055, Tone::DarkLeaf, 0.012);
    }
}

fn mangroves(p: &mut Pen) {
    pool(p, at(0.0, -0.02), vec2(1.05, 0.28), Tone::Sea);
    for (x, y, s) in [(0.5, 0.1, 0.86), (-0.4, 0.0, 1.05)] {
        let arcs: Vec<Vec<(f32, f32)>> = [-0.62, -0.4, -0.18, 0.1, 0.34, 0.58]
            .iter()
            .map(|far: &f32| {
                vec![(far * 0.1, 0.5 - far.abs() * 0.12), (far * 0.72, 0.36 - far.abs() * 0.1), (*far, -0.03)]
            })
            .collect();
        let mut all: Vec<Limb> = arcs.iter().map(|a| (a.as_slice(), 0.085, 0.05)).collect();
        all.push((&[(0.0, 0.4), (0.03, 0.7), (0.0, 1.0)], 0.16, 0.1));
        all.push((&[(0.02, 0.64), (0.22, 0.8), (0.34, 0.96)], 0.08, 0.04));
        all.push((&[(0.02, 0.6), (-0.2, 0.78), (-0.34, 0.94)], 0.08, 0.04));
        limbs(p, at(x, y), s, &all, Tone::Wood, W * 0.8);
        let crown = [(-0.36, 1.0, 0.34, 0.2), (0.36, 1.02, 0.34, 0.2), (0.0, 1.16, 0.42, 0.26)]
            .map(|(a, b, w, h)| (x + a * s, y + b * s, w * s, h * s));
        crowns(p, &crown, Tone::Leaf, W * 0.8);
    }
    for (x, y) in [(-0.7, -0.14), (0.1, -0.2), (0.62, -0.1), (-0.1, -0.04)] {
        p.line(&slack(at(x - 0.12, y), at(x + 0.12, y), -0.03), THIN * 0.8, Tone::Foam);
    }
}

fn banana(p: &mut Pen) {
    p.part = 0.55;
    ground(p, O, vec2(0.6, 0.1), Tone::Leaf);
    for (x, y, high) in [(-0.34, 1.75, 0.02), (0.4, 1.7, 0.02)] {
        leaf(p, at(0.0, 0.95), at(x, y), high, 0.32, Tone::DarkLeaf, W * 0.8);
    }
    limbs(p, O, 1.0, &[(&[(0.0, -0.04), (0.0, 0.5), (0.0, 1.05)], 0.26, 0.15)], Tone::Leaf, W);
    for (x, y) in [(-0.07, 0.1), (0.02, 0.35)] {
        p.line(&[at(x, y), at(x * 0.7, y + 0.35)], THIN * 0.7, Tone::Ink);
    }
    for (x, y, high, color) in [
        (-0.95, 1.2, 0.3, Tone::DarkLeaf),
        (0.95, 1.24, 0.28, Tone::DarkLeaf),
        (-0.84, 0.62, 0.42, Tone::Leaf),
        (0.02, 1.5, 0.0, Tone::Leaf),
    ] {
        leaf(p, at(0.0, 1.0), at(x, y), high, 0.32, color, W * 0.8);
        // The wind has torn it.
        for t in [0.45, 0.62, 0.78] {
            let here = at(x * t, 1.0 + (y - 1.0) * t + high * 4.0 * t * (1.0 - t));
            if x.abs() > 0.5 {
                p.line(&[here, here + vec2(x.signum() * 0.02, 0.12)], THIN * 0.6, Tone::Ink);
            }
        }
    }
    // The fruit hangs on its own stalk.
    let stalk = Pen::smooth(&[at(0.02, 1.04), at(0.3, 1.1), at(0.47, 0.92), at(0.48, 0.3)]);
    p.line(&stalk, 0.1, Tone::Ink);
    p.line(&stalk, 0.055, Tone::Leaf);
    for (row, wide) in [(0, 0.15), (1, 0.19), (2, 0.19), (3, 0.15)] {
        let y = 0.5 + row as f32 * 0.1;
        for k in [-1.0, 1.0, -0.5, 0.5, 0.0] {
            let x = 0.48 + k * wide;
            leaf(
                p,
                at(0.48 + k * 0.05, y - 0.05),
                at(x, y + 0.13),
                -k.abs() * 0.05,
                0.11,
                Tone::Gold,
                THIN * 0.8,
            );
        }
    }
    soft(p, at(0.48, 0.1), 1.0, &[(0.0, 0.0), (-0.08, 0.12), (0.0, 0.26), (0.08, 0.12)], Tone::Purple, THIN);
}

fn baobab(p: &mut Pen) {
    ground(p, O, vec2(1.0, 0.16), Tone::Gold);
    for (x, y) in [(-0.8, -0.02), (0.72, -0.06), (0.9, 0.04), (-0.56, -0.1)] {
        p.tuft(at(x, y), 0.13, Tone::Soft);
    }
    limbs(
        p,
        O,
        1.0,
        &[
            (&[(-0.2, 0.9), (-0.46, 1.06), (-0.74, 1.16)], 0.2, 0.05),
            (&[(0.2, 0.9), (0.46, 1.08), (0.76, 1.14)], 0.2, 0.05),
            (&[(-0.12, 0.94), (-0.26, 1.2), (-0.34, 1.42)], 0.18, 0.05),
            (&[(0.12, 0.94), (0.24, 1.2), (0.36, 1.44)], 0.18, 0.05),
            (&[(0.0, 0.9), (0.0, 1.5)], 0.16, 0.05),
            (&[(-0.48, 1.06), (-0.6, 1.26)], 0.07, 0.03),
            (&[(0.48, 1.08), (0.64, 1.28)], 0.07, 0.03),
            (&[(-0.26, 0.06), (-0.44, 0.02), (-0.58, -0.05)], 0.16, 0.03),
            (&[(0.26, 0.06), (0.44, 0.02), (0.58, -0.05)], 0.16, 0.03),
            (&[(0.0, -0.05), (0.0, 0.3), (0.0, 0.7), (0.0, 1.0)], 0.84, 0.6),
        ],
        Tone::Earth,
        W,
    );
    for (x, y, high) in [(-0.24, 0.14, 0.34), (-0.1, 0.44, 0.32), (0.06, 0.1, 0.24), (0.2, 0.36, 0.36)] {
        p.line(&[at(x, y), at(x * 0.9, y + high)], THIN * 0.8, Tone::Ink);
    }
    for (x, y, w) in [
        (-0.82, 1.18, 0.2),
        (0.84, 1.16, 0.2),
        (-0.62, 1.34, 0.2),
        (0.66, 1.36, 0.2),
        (-0.34, 1.5, 0.22),
        (0.36, 1.52, 0.22),
        (0.0, 1.62, 0.22),
    ] {
        crowns(p, &[(x, y, w, w * 0.55)], Tone::Leaf, THIN * 1.2);
    }
    wanderer(p, at(0.72, -0.02), 0.34, Tone::Roof);
}

fn trap(p: &mut Pen) {
    p.part = 0.6;
    ground(p, O, vec2(0.7, 0.12), Tone::DarkEarth);
    for (x, y) in [(-0.8, 0.2), (0.84, 0.24), (-0.6, 0.5), (0.62, 0.52)] {
        leaf(
            p,
            at(0.0, 0.0),
            at(x, y),
            0.18,
            0.26,
            if y > 0.4 { Tone::DarkLeaf } else { Tone::Leaf },
            W * 0.8,
        );
    }
    limbs(p, O, 1.0, &[(&[(0.0, -0.03), (0.2, 0.3), (0.26, 0.6), (0.16, 0.92)], 0.16, 0.12)], Tone::Leaf, W);
    // The mouth is open to the left.
    let o = at(0.06, 1.12);
    hard(p, o, 1.0, &[(0.26, 0.04), (-0.6, 0.38), (-0.6, -0.26), (0.2, -0.1)], Tone::Roof, THIN);
    soft(
        p,
        o,
        1.0,
        &[
            (0.34, 0.12),
            (0.24, 0.4),
            (-0.1, 0.62),
            (-0.52, 0.6),
            (-0.76, 0.42),
            (-0.6, 0.33),
            (-0.2, 0.26),
            (0.1, 0.06),
            (0.22, -0.04),
        ],
        Tone::Leaf,
        W,
    );
    soft(
        p,
        o,
        1.0,
        &[
            (0.34, 0.06),
            (0.1, -0.02),
            (-0.2, -0.1),
            (-0.56, -0.13),
            (-0.72, -0.2),
            (-0.5, -0.36),
            (-0.14, -0.38),
            (0.2, -0.26),
        ],
        Tone::DarkLeaf,
        W,
    );
    for (x, up, low) in [(-0.62, 0.34, -0.14), (-0.46, 0.33, -0.1), (-0.3, 0.3, -0.09), (-0.14, 0.25, -0.05)]
    {
        hard(p, o, 1.0, &[(x - 0.05, up), (x + 0.06, up), (x - 0.01, up - 0.15)], Tone::Snow, THIN * 0.7);
        hard(
            p,
            o,
            1.0,
            &[(x - 0.05, low - 0.02), (x + 0.06, low - 0.02), (x - 0.02, low + 0.12)],
            Tone::Snow,
            THIN * 0.7,
        );
    }
    for (x, y, r) in [(-0.42, 0.5, 0.05), (-0.16, 0.48, 0.065), (0.08, 0.34, 0.05), (0.2, 0.18, 0.035)] {
        dot(p, o + vec2(x, -y), r, Tone::Purple);
    }
    // A second one is still closed.
    limbs(p, O, 1.0, &[(&[(0.05, 0.0), (0.44, 0.24), (0.66, 0.62)], 0.08, 0.06)], Tone::Leaf, THIN);
    soft(
        p,
        at(0.68, 0.6),
        1.0,
        &[(-0.02, 0.0), (-0.16, 0.16), (-0.1, 0.36), (0.06, 0.46), (0.18, 0.3), (0.14, 0.08)],
        Tone::Leaf,
        THIN * 1.3,
    );
    p.line(&Pen::smooth(&[at(0.68, 0.64), at(0.64, 0.82), at(0.73, 1.03)]), THIN, Tone::Ink);
}

fn bridge(p: &mut Pen) {
    hard(p, O, 1.0, &[(-0.7, 0.0), (0.7, 0.0), (0.6, 0.22), (-0.6, 0.22)], Tone::Sea, THIN);
    for (x, y) in [(-0.16, 0.08), (0.16, 0.14), (0.1, 0.04)] {
        p.line(&slack(at(x - 0.1, y), at(x + 0.1, y), -0.02), THIN * 0.7, Tone::Foam);
    }
    for side in [-1.0, 1.0] {
        let way =
            |dots: &[(f32, f32)]| -> Vec<(f32, f32)> { dots.iter().map(|(x, y)| (x * side, *y)).collect() };
        let cliff = way(&[
            (1.04, -0.04),
            (0.3, -0.04),
            (0.36, 0.2),
            (0.44, 0.34),
            (0.4, 0.6),
            (0.5, 0.86),
            (1.04, 0.86),
        ]);
        hard(p, O, 1.0, &cliff, Tone::Earth, W);
        let dark = if side < 0.0 {
            way(&[
                (0.32, -0.02),
                (0.38, 0.2),
                (0.46, 0.34),
                (0.42, 0.6),
                (0.52, 0.84),
                (0.66, 0.84),
                (0.6, 0.4),
                (0.56, -0.02),
            ])
        } else {
            way(&[(1.02, -0.02), (0.84, -0.02), (0.76, 0.4), (0.86, 0.84), (1.02, 0.84)])
        };
        p.area(&on(O, 1.0, 0.0, &dark), Tone::DarkEarth);
        for (x, y, far) in [(0.66, 0.26, 0.14), (0.72, 0.56, 0.16), (0.56, 0.1, 0.12)] {
            p.line(&on(O, 1.0, 0.0, &way(&[(x, y), (x + far, y + 0.03)])), THIN * 0.8, Tone::Ink);
        }
        p.palm(at(side * 0.84, 0.92), 0.8, side * 0.06);
        let grass = way(&[
            (1.06, 0.78),
            (0.94, 0.72),
            (0.82, 0.8),
            (0.7, 0.68),
            (0.58, 0.8),
            (0.46, 0.76),
            (0.46, 0.9),
            (0.7, 0.96),
            (1.06, 0.95),
        ]);
        soft(p, O, 1.0, &grass, Tone::Leaf, THIN * 1.3);
        bush(p, side * 0.94, 0.9, 0.2);
    }
    let deck = slack(at(-0.5, 0.88), at(0.5, 0.88), 0.2);
    let rope = slack(at(-0.52, 1.2), at(0.52, 1.2), 0.22);
    for (a, b) in deck.iter().zip(&rope) {
        p.line(&[*a, *b], THIN * 0.7, Tone::Ink);
    }
    p.line(&deck, 0.1, Tone::Ink);
    for w in deck.windows(2) {
        let plank = [w[0] + (w[1] - w[0]) * 0.1, w[0] + (w[1] - w[0]) * 0.86];
        p.line(&plank, 0.058, Tone::Dune);
    }
    p.line(&rope, 0.036, Tone::Ink);
    for x in [-0.52, 0.52] {
        hard(
            p,
            at(x, 0.84),
            1.0,
            &[(-0.04, 0.0), (0.04, 0.0), (0.04, 0.42), (-0.04, 0.42)],
            Tone::Wood,
            THIN,
        );
    }
}

fn river(p: &mut Pen) {
    p.part = 1.3;
    ground(p, at(0.0, 0.3), vec2(1.05, 0.56), Tone::DarkLeaf);
    let bank = [
        (0.1, 0.84),
        (0.3, 0.7),
        (0.0, 0.5),
        (-0.26, 0.3),
        (0.06, 0.06),
        (0.0, -0.26),
        (0.66, -0.24),
        (0.62, 0.1),
        (0.3, 0.3),
        (0.42, 0.5),
        (0.52, 0.72),
        (0.24, 0.84),
    ];
    soft(p, O, 1.0, &bank, Tone::Sea, W);
    let trees: [(f32, f32, f32, u8); 19] = [
        (-0.1, 0.78, 0.44, 1),
        (0.7, 0.76, 0.46, 1),
        (-0.36, 0.7, 0.44, 0),
        (0.94, 0.62, 0.42, 2),
        (-0.6, 0.62, 0.5, 2),
        (0.66, 0.52, 0.44, 0),
        (-0.16, 0.56, 0.4, 1),
        (-0.88, 0.5, 0.44, 1),
        (-0.42, 0.42, 0.44, 1),
        (0.9, 0.34, 0.48, 1),
        (-0.72, 0.3, 0.5, 0),
        (0.56, 0.28, 0.44, 2),
        (-0.98, 0.2, 0.42, 2),
        (-0.42, 0.14, 0.42, 2),
        (0.84, 0.1, 0.44, 0),
        (-0.7, 0.02, 0.48, 1),
        (-0.2, -0.06, 0.48, 0),
        (0.92, -0.06, 0.42, 1),
        (-0.48, -0.16, 0.5, 2),
    ];
    for (x, y, s, kind) in trees {
        match kind {
            0 => p.palm(at(x, y), s * 1.15, 0.1),
            1 => p.leafy(at(x, y), s, Tone::DarkLeaf),
            _ => p.leafy(at(x, y), s, Tone::Leaf),
        }
    }
    for (x, y) in [(0.3, 0.58), (0.0, 0.3), (0.4, -0.14), (0.2, 0.44)] {
        p.line(&slack(at(x - 0.08, y), at(x + 0.08, y), -0.02), THIN * 0.7, Tone::Foam);
    }
    wanderer(p, at(0.28, 0.06), 0.24, Tone::Roof);
    soft(
        p,
        at(0.28, 0.02),
        1.0,
        &[(-0.27, 0.1), (-0.14, 0.05), (0.12, 0.05), (0.27, 0.1), (0.16, -0.04), (-0.14, -0.04)],
        Tone::Wood,
        THIN,
    );
}

fn tree_houses(p: &mut Pen) {
    ground(p, O, vec2(0.84, 0.13), Tone::Leaf);
    crowns(p, &[(-0.6, 1.5, 0.4, 0.28), (0.62, 1.52, 0.4, 0.28), (0.0, 1.72, 0.56, 0.34)], Tone::DarkLeaf, W);
    limbs(
        p,
        O,
        1.0,
        &[
            (&[(-0.1, 0.06), (-0.3, 0.02), (-0.46, -0.06)], 0.16, 0.03),
            (&[(0.1, 0.06), (0.32, 0.02), (0.48, -0.06)], 0.16, 0.03),
            (&[(0.0, 0.0), (0.02, 0.6), (0.0, 1.5)], 0.36, 0.2),
            (&[(0.0, 1.0), (-0.3, 1.24), (-0.6, 1.44)], 0.13, 0.06),
            (&[(0.02, 1.06), (0.3, 1.26), (0.6, 1.46)], 0.13, 0.06),
        ],
        Tone::Wood,
        W,
    );
    for (x, y, s, half) in [(0.44, 0.96, 0.6, 0.42), (-0.4, 0.54, 0.74, 0.5)] {
        for a in [-0.6, 0.6] {
            p.line(&[at(x + a * half, y), at(x * 0.18, y - 0.26)], THIN * 2.4, Tone::Ink);
            p.line(&[at(x + a * half, y), at(x * 0.18, y - 0.26)], THIN, Tone::Earth);
        }
        hard(
            p,
            at(x, y),
            1.0,
            &[(-half, -0.07), (half, -0.07), (half, 0.0), (-half, 0.0)],
            Tone::Dune,
            THIN * 1.2,
        );
        hut(p, at(x, y), s, Tone::Gold, W * 0.8);
    }
    // Ladders up to them.
    for (x, low, top) in [(-0.74, 0.0, 0.54), (0.2, 0.52, 0.94)] {
        for side in [-0.06, 0.06] {
            p.line(&[at(x + side, low), at(x + side, top)], 0.03, Tone::Ink);
        }
        for k in 0..((top - low) / 0.1) as usize {
            let y = low + 0.06 + k as f32 * 0.1;
            p.line(&[at(x - 0.06, y), at(x + 0.06, y)], 0.026, Tone::Ink);
        }
    }
    crowns(p, &[(0.26, 1.62, 0.34, 0.22), (-0.24, 1.6, 0.34, 0.22)], Tone::Leaf, THIN * 1.3);
    for (x, far) in [(-0.84, 0.3), (0.86, 0.34), (0.06, 0.3)] {
        vine(p, at(x, 1.42), far);
    }
    bush(p, 0.56, -0.04, 0.24);
}

fn idol(p: &mut Pen) {
    ground(p, O, vec2(1.0, 0.18), Tone::DarkLeaf);
    frond(p, at(-0.5, 0.1), at(-1.0, 0.94), 0.12, 0.34, Tone::DarkLeaf);
    frond(p, at(0.5, 0.1), at(1.02, 0.9), 0.12, 0.34, Tone::DarkLeaf);
    let ear = |side: f32| {
        on(O, 1.0, 0.0, &[(side * 0.5, 0.3), (side * 0.72, 0.32), (side * 0.74, 0.86), (side * 0.5, 0.9)])
    };
    p.shape(&ear(-1.0), Tone::Rock, W);
    p.shape(&ear(1.0), Tone::DarkRock, W);
    let head = [
        (-0.5, -0.06),
        (-0.56, 0.4),
        (-0.56, 0.9),
        (-0.46, 1.3),
        (-0.2, 1.46),
        (0.2, 1.46),
        (0.46, 1.3),
        (0.56, 0.9),
        (0.56, 0.4),
        (0.5, -0.06),
    ];
    soft(p, O, 1.0, &head, Tone::Rock, W);
    p.area(
        &on(
            O,
            1.0,
            0.0,
            &[(0.34, -0.06), (0.49, -0.04), (0.55, 0.4), (0.55, 0.9), (0.44, 1.28), (0.3, 1.38), (0.38, 0.8)],
        ),
        Tone::DarkRock,
    );
    hard(p, O, 1.0, &[(-0.56, 0.98), (0.56, 0.98), (0.51, 1.18), (-0.51, 1.18)], Tone::DarkRock, THIN);
    for x in [-0.36, -0.12, 0.12, 0.36] {
        ball(p, at(x, 1.08), 0.055, Tone::Rock, THIN * 0.7);
    }
    // Brows, eyes, nose, mouth.
    for side in [-1.0, 1.0] {
        p.area(
            &on(
                O,
                1.0,
                0.0,
                &[(side * 0.1, 0.84), (side * 0.44, 0.9), (side * 0.42, 0.66), (side * 0.13, 0.64)],
            ),
            Tone::Soft,
        );
        soft(
            p,
            at(side * 0.28, 0.72),
            1.0,
            &[(-0.13, 0.0), (0.0, 0.07), (0.13, 0.0), (0.0, -0.06)],
            Tone::Wall,
            THIN * 0.8,
        );
        p.line(
            &on(O, 1.0, 0.0, &[(side * 0.08, 0.84), (side * 0.3, 0.92), (side * 0.47, 0.86)]),
            W,
            Tone::Ink,
        );
    }
    hard(
        p,
        O,
        1.0,
        &[(-0.07, 0.84), (0.07, 0.84), (0.17, 0.46), (0.0, 0.4), (-0.17, 0.46)],
        Tone::Rock,
        THIN * 1.1,
    );
    p.area(&on(O, 1.0, 0.0, &[(0.03, 0.82), (0.065, 0.82), (0.15, 0.47), (0.03, 0.42)]), Tone::DarkRock);
    soft(
        p,
        at(0.0, 0.23),
        1.0,
        &[(-0.26, 0.0), (-0.1, 0.09), (0.0, 0.07), (0.1, 0.09), (0.26, 0.0), (0.0, -0.1)],
        Tone::DarkRock,
        THIN,
    );
    p.line(&on(at(0.0, 0.23), 1.0, 0.0, &[(-0.25, 0.0), (0.0, 0.015), (0.25, 0.0)]), THIN, Tone::Ink);
    p.line(&[at(-0.4, 0.6), at(-0.33, 0.48), at(-0.38, 0.36)], THIN * 0.8, Tone::Ink);
    crowns(
        p,
        &[(-0.28, 1.42, 0.3, 0.13), (0.24, 1.44, 0.34, 0.14), (0.0, 1.52, 0.24, 0.12)],
        Tone::Leaf,
        W * 0.8,
    );
    for (x, far) in [(-0.48, 0.66), (-0.3, 0.3), (0.34, 0.34), (0.5, 0.84)] {
        vine(p, at(x, 1.36), far);
    }
    for (x, y, s) in [(-0.62, -0.1, 0.34), (0.62, -0.1, 0.36), (0.14, -0.13, 0.2)] {
        bush(p, x, y, s);
    }
    p.stone(pos2(-0.24, 0.1), 0.09, Tone::Rock);
}
