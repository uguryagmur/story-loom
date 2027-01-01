//! Ten woods, each with a story of its own.

use super::{
    forest_props::{
        Limb, THIN, W, at, bare, crow, crowns, fence, flame, ground, hard, leaf, limbs, mushroom, on, soft,
        stump, wanderer,
    },
    pen::{Art, Pen},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};

const O: Pos2 = Pos2::ZERO;

pub fn forest(n: usize) -> Art {
    let mut p = Pen::new(121, n);
    match n {
        // A giant tree, the oldest of all; firs stand at its foot like grass.
        0 => giant(&mut p),
        // Birches.
        1 => birches(&mut p),
        // A dead wood with crows.
        2 => {
            ground(&mut p, at(0.0, 0.0), vec2(1.02, 0.2), Tone::Smoke);
            bare(&mut p, at(0.62, 0.08), 1.15, -1.0, Tone::Rock);
            bare(&mut p, at(-0.64, 0.06), 1.05, 1.0, Tone::Rock);
            bare(&mut p, at(0.0, -0.08), 1.5, 1.0, Tone::Coal);
            crow(&mut p, at(0.06, 1.38), 0.36, Tone::Ink);
            crow(&mut p, at(-0.68, 1.04), 0.32, Tone::Ink);
            p.stone(at(-0.36, -0.1), 0.1, Tone::Rock);
            p.stone(at(0.42, -0.12), 0.08, Tone::Rock);
        }
        // The wood is on fire.
        3 => {
            crowns(
                &mut p,
                &[(0.5, 1.5, 0.4, 0.2), (0.08, 1.32, 0.36, 0.22), (-0.25, 1.1, 0.3, 0.2)],
                Tone::Smoke,
                W * 0.7,
            );
            ground(&mut p, O, vec2(1.02, 0.17), Tone::Coal);
            p.conifer(at(-0.78, 0.06), 1.0, Tone::DarkLeaf, false);
            p.conifer(at(0.8, 0.06), 1.1, Tone::DarkLeaf, false);
            for (x, high) in [(-0.38, 0.95), (0.06, 1.25), (0.42, 1.0)] {
                let twigs: [Limb; 3] = [
                    (&[(0.0, 0.0), (0.0, 1.0)], 0.1, 0.02),
                    (&[(0.0, 0.55), (0.16, 0.68)], 0.04, 0.015),
                    (&[(0.0, 0.68), (-0.14, 0.8)], 0.04, 0.015),
                ];
                limbs(&mut p, at(x, 0.0), high, &twigs, Tone::Coal, THIN);
            }
            for (x, y, s) in [
                (-0.56, 0.0, 0.62),
                (0.6, 0.0, 0.7),
                (-0.18, 0.02, 0.85),
                (0.26, 0.02, 0.8),
                (-0.38, -0.08, 0.5),
                (0.04, -0.1, 0.6),
                (0.44, -0.08, 0.46),
            ] {
                flame(&mut p, at(x, y), s, Tone::Lava, Tone::Gold, Tone::Ink);
            }
        }
        // Mushrooms higher than the trees, and small lights between them.
        4 => {
            ground(&mut p, O, vec2(1.02, 0.2), Tone::Leaf);
            for (x, y, s) in [(-0.94, 0.08, 0.5), (-0.32, 0.12, 0.6), (0.38, 0.12, 0.66), (0.95, 0.06, 0.52)]
            {
                p.conifer(at(x, y), s, Tone::Pine, false);
            }
            mushroom(&mut p, at(0.66, -0.02), 0.84, Tone::Purple, W * 0.8);
            mushroom(&mut p, at(-0.66, -0.02), 0.78, Tone::Gold, W * 0.8);
            mushroom(&mut p, at(0.0, -0.08), 1.4, Tone::Roof, W);
            mushroom(&mut p, at(0.34, -0.13), 0.28, Tone::Roof, THIN * 0.8);
            mushroom(&mut p, at(-0.33, -0.14), 0.24, Tone::Roof, THIN * 0.8);
            for (x, y) in [(-0.9, 0.98), (-0.5, 1.15), (0.58, 1.12), (0.95, 0.95), (0.3, 0.3), (-0.28, 0.36)]
            {
                let far = |r: f32| {
                    [
                        (0.0, r),
                        (r * 0.25, r * 0.25),
                        (r, 0.0),
                        (r * 0.25, -r * 0.25),
                        (0.0, -r),
                        (-r * 0.25, -r * 0.25),
                        (-r, 0.0),
                        (-r * 0.25, r * 0.25),
                    ]
                };
                hard(&mut p, at(x, y), 1.0, &far(0.09), Tone::Gold, THIN * 0.6);
            }
        }
        // A path goes into the dark wood, and something looks out.
        5 => dark_wood(&mut p),
        // A cabin in the winter wood.
        6 => cabin(&mut p),
        // An avenue in autumn.
        7 => {
            ground(&mut p, at(0.0, 0.2), vec2(1.05, 0.38), Tone::Gold);
            p.shape(&[at(-0.4, -0.18), at(0.4, -0.18), at(0.05, 0.5), at(-0.05, 0.5)], Tone::Sand, THIN);
            let colors = [Tone::Roof, Tone::Gold, Tone::Autumn, Tone::Roof, Tone::Autumn];
            for i in 0..5 {
                let t = (i as f32 / 4.0).powf(1.4);
                for side in [-1.0, 1.0] {
                    let foot = at(side * (0.15 + 0.66 * t), 0.48 - 0.5 * t);
                    p.leafy(foot, 0.36 + 0.86 * t, colors[(i + (side > 0.0) as usize) % 5]);
                }
            }
            for (x, y) in
                [(-0.44, -0.12), (0.5, -0.1), (0.2, 0.02), (-0.16, 0.1), (-0.1, -0.12), (0.34, -0.14)]
            {
                leaf(&mut p, at(x, y), at(x + 0.09, y + 0.03), 0.0, 0.05, Tone::Autumn, 0.01);
            }
            wanderer(&mut p, at(0.02, 0.06), 0.32, Tone::Blue);
        }
        // Where wood is cut.
        8 => logging(&mut p),
        // Bamboo.
        _ => bamboo(&mut p),
    }
    p.done()
}

fn giant(p: &mut Pen) {
    ground(p, O, vec2(1.0, 0.16), Tone::Meadow);
    crowns(p, &[(-0.62, 1.12, 0.42, 0.3), (0.62, 1.14, 0.42, 0.3)], Tone::DarkLeaf, W);
    limbs(
        p,
        O,
        1.0,
        &[
            (&[(-0.3, 0.06), (-0.52, 0.03), (-0.74, -0.08)], 0.2, 0.03),
            (&[(0.3, 0.06), (0.52, 0.04), (0.74, -0.06)], 0.2, 0.03),
            (&[(-0.12, 0.08), (-0.24, -0.04), (-0.3, -0.16)], 0.2, 0.04),
            (&[(0.14, 0.08), (0.26, -0.04), (0.36, -0.14)], 0.2, 0.04),
            (&[(0.0, 0.0), (0.0, 0.16), (0.0, 0.5), (0.0, 1.1)], 0.66, 0.3),
            (&[(-0.06, 0.6), (-0.3, 0.78), (-0.58, 1.0)], 0.2, 0.08),
            (&[(0.06, 0.6), (0.3, 0.78), (0.58, 1.0)], 0.2, 0.08),
        ],
        Tone::Wood,
        W,
    );
    crowns(
        p,
        &[
            (-0.32, 1.36, 0.42, 0.34),
            (0.34, 1.38, 0.42, 0.34),
            (0.0, 1.6, 0.46, 0.34),
            (0.0, 1.2, 0.34, 0.24),
        ],
        Tone::Leaf,
        W,
    );
    soft(
        p,
        at(-0.05, 0.2),
        1.0,
        &[(-0.1, 0.0), (-0.08, 0.2), (0.0, 0.28), (0.08, 0.18), (0.09, 0.0)],
        Tone::Ink,
        THIN,
    );
    for (x, y, high) in [(0.16, 0.24, 0.3), (-0.2, 0.3, 0.2), (0.06, 0.58, 0.16)] {
        p.line(&[at(x, y), at(x * 0.86, y + high)], THIN * 0.7, Tone::Ink);
    }
    for (x, y, s) in [(-0.86, 0.02, 0.34), (-0.62, -0.1, 0.28), (0.84, 0.0, 0.36), (0.6, -0.12, 0.27)] {
        p.conifer(at(x, y), s, Tone::DarkLeaf, false);
    }
}

fn birches(p: &mut Pen) {
    ground(p, O, vec2(1.0, 0.2), Tone::Meadow);
    for (i, (x, y, s)) in
        [(-0.34, 0.1, 1.35), (0.4, 0.1, 1.45), (-0.76, -0.02, 1.25), (0.04, -0.08, 1.6), (0.78, -0.03, 1.3)]
            .into_iter()
            .enumerate()
    {
        let crown = if i % 2 == 0 { Tone::Gold } else { Tone::Meadow };
        crowns(p, &[(x, y + s * 0.76, s * 0.2, s * 0.28)], crown, THIN * 1.3);
        limbs(
            p,
            at(x, y),
            s,
            &[
                (&[(0.0, 0.0), (0.012, 0.4), (0.0, 0.86)], 0.085, 0.015),
                (&[(0.0, 0.56), (0.1, 0.72)], 0.03, 0.01),
                (&[(0.0, 0.62), (-0.1, 0.78)], 0.03, 0.01),
            ],
            Tone::Snow,
            THIN,
        );
        for (k, high) in [0.07, 0.16, 0.25, 0.36, 0.46].into_iter().enumerate() {
            let side = if k % 2 == 0 { -0.036 } else { 0.04 };
            p.line(
                &[at(x + side * s, y + high * s), at(x + side * 0.05 * s, y + (high + 0.012) * s)],
                0.035,
                Tone::Ink,
            );
        }
    }
    for (x, y) in [(-0.5, -0.1), (0.36, -0.12), (-0.2, 0.0), (0.58, 0.04)] {
        p.tuft(at(x, y), 0.13, Tone::DarkLeaf);
    }
}

fn dark_wood(p: &mut Pen) {
    ground(p, at(0.0, 0.05), vec2(1.02, 0.25), Tone::DarkLeaf);
    for (x, y, s) in [
        (-0.3, 0.42, 1.0),
        (0.3, 0.42, 1.05),
        (0.0, 0.46, 1.15),
        (-0.56, 0.3, 1.05),
        (0.58, 0.3, 1.0),
        (-0.82, 0.12, 0.95),
        (0.84, 0.12, 1.0),
    ] {
        p.conifer(at(x, y), s, Tone::Pine, false);
    }
    soft(
        p,
        at(0.0, 0.06),
        1.0,
        &[(-0.44, 0.0), (-0.46, 0.5), (-0.2, 0.86), (0.2, 0.86), (0.46, 0.5), (0.44, 0.0)],
        Tone::Ink,
        W,
    );
    for (x, y, s) in [(-0.17, 0.62, 1.0), (0.2, 0.5, 0.8), (-0.02, 0.36, 0.6)] {
        for side in [-1.0, 1.0] {
            let eye = on(
                at(x, y),
                s * side,
                0.0,
                &[(0.02, -0.02 * side), (0.1, 0.05 * side), (0.09, -0.025 * side)],
            );
            p.area(&eye, Tone::Gold);
        }
    }
    let path = [
        at(-0.05, 0.2),
        at(0.08, 0.2),
        at(0.22, 0.06),
        at(0.14, -0.1),
        at(0.34, -0.32),
        at(-0.28, -0.32),
        at(-0.2, -0.08),
        at(0.02, 0.06),
    ];
    p.shape(&path, Tone::Sand, THIN);
    for side in [-1.0, 1.0] {
        let way =
            |dots: &[(f32, f32)]| -> Vec<(f32, f32)> { dots.iter().map(|(x, y)| (x * side, *y)).collect() };
        let parts = [
            way(&[(0.5, -0.06), (0.52, 0.34), (0.46, 0.66), (0.24, 0.92), (0.04, 0.98)]),
            way(&[(0.5, 0.58), (0.66, 0.78), (0.7, 0.96)]),
            way(&[(0.4, 0.76), (0.44, 0.96), (0.36, 1.1)]),
            way(&[(0.47, 0.5), (0.34, 0.58), (0.26, 0.7)]),
            way(&[(0.52, 0.06), (0.66, -0.04), (0.78, -0.1)]),
            way(&[(0.5, 0.06), (0.42, -0.06), (0.36, -0.12)]),
        ];
        let size = [(0.22, 0.03), (0.09, 0.02), (0.07, 0.02), (0.05, 0.015), (0.1, 0.02), (0.1, 0.02)];
        let all: Vec<_> = parts.iter().zip(size).map(|(w, (a, b))| (w.as_slice(), a, b)).collect();
        limbs(p, O, 1.0, &all, Tone::DarkEarth, THIN * 1.2);
    }
}

fn cabin(p: &mut Pen) {
    let floor = p.blob(at(0.0, 0.02), vec2(1.04, 0.28), 0.14, 48);
    p.shape(&floor, Tone::Snow, THIN);
    for (x, y, s) in [(-0.3, 0.2, 1.1), (0.34, 0.2, 1.2), (0.74, 0.1, 1.05), (-0.74, 0.08, 1.2)] {
        p.conifer(at(x, y), s, Tone::DarkLeaf, true);
    }
    crowns(
        p,
        &[(0.37, 1.02, 0.09, 0.07), (0.47, 1.19, 0.13, 0.09), (0.62, 1.38, 0.17, 0.11)],
        Tone::Smoke,
        THIN * 0.8,
    );
    let o = at(0.05, -0.08);
    hard(p, o, 1.0, &[(0.22, 0.6), (0.22, 0.98), (0.38, 0.98), (0.38, 0.6)], Tone::Rock, THIN);
    hard(p, o, 1.0, &[(-0.42, 0.0), (0.42, 0.0), (0.42, 0.5), (-0.42, 0.5)], Tone::Wood, W);
    for y in [0.11, 0.21, 0.31, 0.41] {
        p.line(&on(o, 1.0, 0.0, &[(-0.42, y), (0.42, y)]), THIN * 0.6, Tone::Ink);
    }
    hard(p, o, 1.0, &[(-0.3, 0.0), (-0.3, 0.36), (-0.1, 0.36), (-0.1, 0.0)], Tone::DarkEarth, THIN);
    hard(p, o, 1.0, &[(0.08, 0.14), (0.08, 0.34), (0.3, 0.34), (0.3, 0.14)], Tone::Gold, THIN);
    p.line(&on(o, 1.0, 0.0, &[(0.19, 0.14), (0.19, 0.34)]), THIN * 0.7, Tone::Ink);
    hard(
        p,
        o,
        1.0,
        &[
            (-0.58, 0.42),
            (-0.3, 0.84),
            (0.3, 0.84),
            (0.58, 0.42),
            (0.42, 0.47),
            (0.24, 0.42),
            (0.04, 0.48),
            (-0.18, 0.42),
            (-0.38, 0.47),
        ],
        Tone::Snow,
        W,
    );
    p.area(
        &on(o, 1.0, 0.0, &[(0.12, 0.82), (0.29, 0.82), (0.54, 0.45), (0.42, 0.49), (0.26, 0.45)]),
        Tone::Ice,
    );
    fence(p, at(-0.95, -0.08), at(-0.5, -0.14), 0.2, 4);
}

fn logging(p: &mut Pen) {
    ground(p, at(0.0, 0.02), vec2(1.04, 0.3), Tone::Meadow);
    for (x, y, s) in [(-0.84, 0.2, 1.0), (-0.52, 0.22, 1.15), (-0.2, 0.24, 0.95)] {
        p.conifer(at(x, y), s, Tone::DarkLeaf, false);
    }
    // The pile: each log goes back to the right.
    const R: f32 = 0.125;
    let back = vec2(0.5, -0.2);
    for (row, count) in [3, 2, 1].into_iter().enumerate() {
        for i in (0..count).rev() {
            let end = at(0.02 + R * row as f32 + i as f32 * R * 2.0, 0.05 + row as f32 * R * 1.75);
            let side = back.normalized().rot90() * R;
            let body = [end - side, end - side + back, end + side + back, end + side];
            p.shape(&body, Tone::Wood, W * 0.9);
            p.area(
                &[end + side * 0.1, end + side * 0.1 + back, end + side + back, end + side],
                Tone::DarkEarth,
            );
            p.shape(&Pen::oval(end, vec2(R, R)), Tone::Sand, W * 0.8);
            p.ring(&Pen::oval(end, vec2(R, R) * 0.5), THIN * 0.5, Tone::Wood);
        }
    }
    stump(p, at(-0.78, -0.08), 0.3);
    stump(p, at(0.86, -0.1), 0.26);
    stump(p, at(-0.38, -0.2), 0.5);
    // The axe in the largest stump.
    p.line(&[at(-0.4, 0.07), at(-0.12, 0.5)], 0.085, Tone::Ink);
    p.line(&[at(-0.4, 0.07), at(-0.13, 0.485)], 0.045, Tone::Sand);
    hard(
        p,
        at(-0.4, 0.06),
        1.0,
        &[(-0.07, -0.06), (-0.14, 0.14), (-0.02, 0.2), (0.09, 0.14), (0.04, 0.05)],
        Tone::Iron,
        THIN,
    );
}

fn bamboo(p: &mut Pen) {
    ground(p, O, vec2(0.86, 0.16), Tone::Meadow);
    let stalks: [(f32, f32, f32, f32, Tone); 8] = [
        (-0.5, 0.08, 1.35, -0.1, Tone::DarkLeaf),
        (0.1, 0.1, 1.6, 0.05, Tone::DarkLeaf),
        (0.56, 0.08, 1.3, 0.13, Tone::DarkLeaf),
        (-0.2, 0.04, 1.65, -0.04, Tone::DarkLeaf),
        (-0.68, -0.04, 1.1, -0.14, Tone::Leaf),
        (0.34, -0.02, 1.5, 0.09, Tone::Leaf),
        (-0.34, -0.06, 1.45, -0.08, Tone::Leaf),
        (0.04, -0.08, 1.7, 0.02, Tone::Leaf),
    ];
    for (i, (x, y, high, lean, color)) in stalks.into_iter().enumerate() {
        let way = [(0.0, 0.0), (lean * 0.3, high * 0.5), (lean, high)];
        limbs(p, at(x, y), 1.0, &[(&way, 0.1, 0.045)], color, THIN);
        for k in 1..6 {
            let t = k as f32 / 6.0;
            let middle = at(x + lean * (t * t * 0.8 + t * 0.2), y + high * t);
            p.line(&[middle - vec2(0.065, 0.0), middle + vec2(0.065, 0.0)], THIN, Tone::Ink);
        }
        for (k, t) in [0.99, 0.72, 0.5].into_iter().enumerate() {
            let from = at(x + lean * t, y + high * t);
            let side = if (i + k) % 2 == 0 { 1.0 } else { -1.0 };
            for (far, down) in [(0.3, -0.06), (0.26, 0.12), (0.13, 0.22)] {
                leaf(
                    p,
                    from,
                    from + vec2(far * side, down),
                    0.03,
                    0.085,
                    if k == 1 { Tone::DarkLeaf } else { Tone::Leaf },
                    0.016,
                );
            }
        }
    }
    let shoot = |x: f32| [pos2(x - 0.06, 0.1), pos2(x, -0.18), pos2(x + 0.07, 0.1)];
    for x in [-0.14, 0.52] {
        p.shape(&shoot(x), Tone::Earth, THIN);
    }
}
