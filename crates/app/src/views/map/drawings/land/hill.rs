//! Ten more hills, and what people and sheep made of them.

use super::{
    continent_props::{Mound, bow, dot, grounded, mass, puffs, raised, ribbon, ticks, up},
    pen::{Art, Pen},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};

/// How wide an outline is; the hills are about 2 wide.
const W: f32 = 0.036;

/// A round door with its frame; `at` is its middle.
fn door(p: &mut Pen, at: Pos2, r: f32, color: Tone) {
    p.shape(&Pen::oval(at, Vec2::splat(r * 1.28)), Tone::Rock, W * 0.8);
    p.shape(&Pen::oval(at, Vec2::splat(r)), color, W * 0.7);
    p.line(&[at - vec2(0.0, r), at + vec2(0.0, r)], W * 0.4, Tone::Ink);
    p.area(&dot(at + vec2(r * 0.25, 0.0), Vec2::splat(r * 0.13)), Tone::Gold);
}
/// A round window with a light behind it.
fn window(p: &mut Pen, at: Pos2, r: f32) {
    p.shape(&dot(at, Vec2::splat(r)), Tone::Gold, W * 0.8);
    p.line(&[at - vec2(r, 0.0), at + vec2(r, 0.0)], W * 0.5, Tone::Ink);
    p.line(&[at - vec2(0.0, r), at + vec2(0.0, r)], W * 0.5, Tone::Ink);
}
/// A sheep on `at`, looking to the left or, with -1, to the right.
fn sheep(p: &mut Pen, at: Pos2, size: f32, to: f32) {
    let q = |x: f32, y: f32| at + vec2(x * to, -y) * size;
    for x in [-0.25, -0.08, 0.16, 0.32] {
        p.line(&[q(x, 0.0), q(x, 0.3)], size * 0.08, Tone::Ink);
    }
    let wool = [(-0.26, 0.48, 0.2), (0.0, 0.58, 0.25), (0.28, 0.5, 0.22), (0.02, 0.38, 0.24)];
    let wool = wool.map(|(x, y, r)| {
        let c = q(x, y);
        (c.x, -c.y, r * size, r * size)
    });
    puffs(p, &wool, Tone::Snow, size * 0.05);
    p.area(&dot(q(-0.5, 0.56), vec2(0.15, 0.13) * size), Tone::Ink);
}

pub fn hill(n: usize) -> Art {
    let mut p = Pen::new(113, n);
    p.part = [0.6, 0.9, 0.7, 0.9, 0.6, 1.0, 0.8, 0.9, 0.9, 0.6][n];
    match n {
        // Small folk live in it: round doors, lit windows, a smoking chimney.
        0 => {
            puffs(
                &mut p,
                &[(0.5, 0.98, 0.07, 0.06), (0.58, 1.1, 0.09, 0.08), (0.7, 1.22, 0.11, 0.09)],
                Tone::Smoke,
                W * 0.5,
            );
            p.shape(&up(&[(0.41, 0.5), (0.41, 0.88), (0.57, 0.88), (0.57, 0.5)]), Tone::Roof, W * 0.8);
            let hill = Mound::new(0.0, 0.0, 1.05, 0.85);
            hill.draw(&mut p, Tone::Meadow, W);
            p.leafy(pos2(-0.3, -0.72), 0.48, Tone::DarkLeaf);
            door(&mut p, pos2(-0.05, -0.26), 0.2, Tone::DarkLeaf);
            window(&mut p, pos2(-0.5, -0.28), 0.1);
            window(&mut p, pos2(0.36, -0.28), 0.1);
            door(&mut p, pos2(0.68, -0.16), 0.11, Tone::Roof);
            for (x, y) in [(-0.74, 0.1), (-0.6, 0.06), (-0.36, 0.08), (0.3, 0.06), (0.44, 0.08)] {
                p.tuft(pos2(x, -y + 0.05), 0.08, Tone::DarkLeaf);
                p.area(&dot(pos2(x, -y - 0.04), Vec2::splat(0.026)), Tone::Lava);
            }
        }
        // Rice on steps, the sky in their water.
        1 => {
            for i in 0..5 {
                let f = i as f32;
                let (x, y) = (0.05 * (f * 2.0).sin(), -0.2 * f);
                let edge = p.blob(pos2(x, y), vec2(1.1 - 0.2 * f, 0.34 - 0.055 * f), 0.13, 40);
                raised(&mut p, &edge, 0.16, Tone::Leaf, [Tone::Earth, Tone::DarkEarth], W * 0.8);
                let water: Vec<_> = edge.iter().map(|e| pos2(x, y) + (*e - pos2(x, y)) * 0.9).collect();
                p.area(&water, if i % 2 == 0 { Tone::Shallow } else { Tone::Meadow });
                if i % 2 == 0 && i < 4 {
                    for k in 0..5 {
                        let a = 0.5 + k as f32 * 0.53;
                        let at = pos2(x, y) + vec2(a.cos() * (1.0 - 0.2 * f), a.sin() * (0.27 - 0.05 * f));
                        p.tuft(at, 0.08, Tone::DarkLeaf);
                    }
                }
            }
            p.house(pos2(-0.06, -0.8), 0.24, Tone::Dune);
        }
        // One great old tree, and the path up to it.
        2 => {
            let edge = bow(&[
                (-1.1, 0.0),
                (-0.75, 0.16),
                (-0.3, 0.44),
                (0.1, 0.52),
                (0.5, 0.4),
                (0.85, 0.14),
                (1.1, 0.0),
            ]);
            let dark = grounded(
                bow(&[
                    (0.1, 0.52),
                    (0.5, 0.4),
                    (0.85, 0.14),
                    (1.1, 0.0),
                    (0.55, 0.0),
                    (0.45, 0.2),
                    (0.1, 0.52),
                ]),
                0.0,
            );
            p.under(&edge, Tone::Meadow);
            p.area(&dark, Tone::Leaf);
            p.line(&edge, W, Tone::Ink);
            p.area(
                &grounded(
                    ribbon(&[
                        (-0.5, -0.12, 0.13),
                        (-0.38, 0.03, 0.1),
                        (-0.1, 0.12, 0.07),
                        (-0.25, 0.22, 0.05),
                        (0.02, 0.32, 0.035),
                        (0.0, 0.48, 0.02),
                    ]),
                    0.0,
                ),
                Tone::Sand,
            );
            p.leafy(pos2(0.1, -0.46), 1.25, Tone::DarkLeaf);
            p.line(&up(&[(0.1, 0.46), (0.1, 0.9), (-0.06, 1.1)]), 0.1, Tone::Wood);
            p.line(&up(&[(0.1, 0.84), (0.26, 1.06)]), 0.06, Tone::Wood);
            for (x, y) in [(-0.72, 0.06), (0.35, 0.12), (0.75, 0.05)] {
                p.tuft(pos2(x, -y), 0.1, Tone::DarkLeaf);
            }
        }
        // Rows of vines below the house of the wine grower.
        3 => {
            p.house(pos2(0.0, -0.66), 0.42, Tone::Roof);
            p.conifer(pos2(-0.14, -0.68), 0.46, Tone::DarkLeaf, false);
            let hill = Mound::new(0.0, 0.0, 1.1, 0.76);
            hill.draw(&mut p, Tone::Sand, W);
            for row in 0..8 {
                let t = 0.1 + row as f32 * 0.114;
                p.line(&[hill.on(t, 0.32), hill.on(t, 0.9)], W * 0.5, Tone::Wood);
                for k in 0..5 {
                    let far = 0.34 + k as f32 * 0.13;
                    let (at, r) = (hill.on(t, far), 0.045 + 0.011 * k as f32);
                    p.shape(
                        &dot(at, Vec2::splat(r)),
                        if row < 5 { Tone::Leaf } else { Tone::DarkLeaf },
                        W * 0.5,
                    );
                    if k > 1 {
                        p.area(&dot(at + vec2(0.0, r * 0.35), Vec2::splat(r * 0.3)), Tone::Purple);
                    }
                }
            }
        }
        // A king of old lies in it, behind a door of three stones.
        4 => {
            let hill = Mound::new(0.0, 0.0, 1.15, 0.72);
            hill.draw(&mut p, Tone::Leaf, W);
            let front = bow(&[(-0.52, 0.0), (-0.42, 0.34), (0.0, 0.56), (0.42, 0.34), (0.52, 0.0)]);
            p.shape(&front, Tone::Earth, W * 0.8);
            p.area(&up(&[(-0.18, 0.0), (-0.18, 0.34), (0.18, 0.34), (0.18, 0.0)]), Tone::Ink);
            for (x, color) in [(-0.3, Tone::Rock), (0.16, Tone::DarkRock)] {
                p.shape(
                    &up(&[(x - 0.01, -0.02), (x + 0.02, 0.35), (x + 0.14, 0.36), (x + 0.16, -0.02)]),
                    color,
                    W * 0.8,
                );
            }
            p.shape(
                &up(&[(-0.38, 0.34), (-0.34, 0.48), (0.05, 0.52), (0.36, 0.47), (0.4, 0.34)]),
                Tone::Rock,
                W * 0.8,
            );
            for x in [-0.98, -0.78, -0.58, 0.58, 0.78, 0.98] {
                p.stone(pos2(x, -0.03), 0.1, Tone::Rock);
            }
            ticks(
                &mut p,
                &[(-0.5, 0.5, -0.05, -0.1), (-0.15, 0.65, -0.01, -0.06), (0.3, 0.62, 0.03, -0.08)],
                W * 0.5,
            );
        }
        // Ramparts around a fort of the old tribes.
        5 => {
            for (i, (y, w)) in [(0.0, 1.1), (0.2, 0.84), (0.4, 0.58)].into_iter().enumerate() {
                let edge = Pen::oval(pos2(0.0, -y - 0.1), vec2(w, w * 0.2));
                raised(
                    &mut p,
                    &edge,
                    0.2,
                    [Tone::Meadow, Tone::Meadow, Tone::Sand][i],
                    [Tone::Leaf, Tone::DarkLeaf],
                    W * 0.9,
                );
            }
            for (x, y, s) in [(-0.3, 0.55, 0.3), (0.28, 0.55, 0.3), (0.0, 0.5, 0.38)] {
                p.shape(
                    &up(&[
                        (x - s * 0.4, y),
                        (x - s * 0.4, y + s * 0.3),
                        (x + s * 0.4, y + s * 0.3),
                        (x + s * 0.4, y),
                    ]),
                    Tone::Wall,
                    W * 0.6,
                );
                p.shape(
                    &up(&[(x - s * 0.55, y + s * 0.25), (x, y + s), (x + s * 0.55, y + s * 0.25)]),
                    Tone::Dune,
                    W * 0.7,
                );
            }
            // The stakes in front, with a way in.
            for i in 0..=14 {
                let a = std::f32::consts::PI * (1.0 - i as f32 / 14.0);
                let (x, y) = (a.cos() * 0.57, 0.5 - a.sin() * 0.11);
                if i != 7 {
                    let stake = [
                        (x - 0.04, y - 0.02),
                        (x - 0.04, y + 0.17),
                        (x, y + 0.23),
                        (x + 0.04, y + 0.17),
                        (x + 0.04, y - 0.02),
                    ];
                    p.shape(&up(&stake), if i < 9 { Tone::Earth } else { Tone::DarkEarth }, W * 0.5);
                }
            }
            p.area(
                &ribbon(&[(0.0, 0.38, 0.045), (-0.06, 0.22, 0.05), (0.05, 0.05, 0.06), (-0.05, -0.2, 0.08)]),
                Tone::Sand,
            );
        }
        // Heather in flower, grey stones and a pine bent by the wind.
        6 => {
            Mound::new(0.55, 0.06, 0.62, 0.42).draw(&mut p, Tone::Marsh, W);
            let hill = Mound::new(-0.2, 0.0, 0.95, 0.56);
            hill.draw(&mut p, Tone::Purple, W);
            for (t, far, r) in [
                (0.22, 0.55, 0.13),
                (0.42, 0.72, 0.16),
                (0.62, 0.5, 0.15),
                (0.8, 0.72, 0.1),
                (0.34, 0.25, 0.12),
            ] {
                let patch = p.blob(hill.on(t, far), vec2(r, r * 0.5), 0.3, 16);
                p.area(&patch, Tone::Marsh);
            }
            for at in p.scatter(pos2(-0.2, -0.2), vec2(0.72, 0.17), 16) {
                p.tuft(at, 0.085, Tone::Pine);
                for (x, y) in [(-0.04, -0.06), (-0.01, -0.1), (0.02, -0.08), (0.045, -0.045)] {
                    p.area(&dot(at + vec2(x, y), Vec2::splat(0.018)), Tone::Skin);
                }
            }
            p.stone(pos2(-0.66, -0.08), 0.13, Tone::Rock);
            p.stone(pos2(0.3, -0.08), 0.16, Tone::Rock);
            p.line(&bow(&[(-0.3, 0.52), (-0.28, 0.72), (-0.16, 0.9), (0.02, 1.0)]), 0.06, Tone::Ink);
            puffs(
                &mut p,
                &[(0.02, 1.0, 0.24, 0.08), (0.2, 1.1, 0.2, 0.07), (0.16, 0.86, 0.18, 0.06)],
                Tone::DarkLeaf,
                W * 0.7,
            );
        }
        // A green hill full of sheep, with a fence at its foot.
        7 => {
            Mound::new(0.62, 0.05, 0.6, 0.42).draw(&mut p, Tone::Leaf, W);
            Mound::new(-0.2, 0.0, 0.95, 0.64).draw(&mut p, Tone::Meadow, W);
            for (x, y, s, to) in [
                (-0.3, 0.6, 0.34, 1.0),
                (0.72, 0.43, 0.26, -1.0),
                (0.12, 0.34, 0.32, -1.0),
                (-0.62, 0.22, 0.34, 1.0),
                (-0.16, 0.16, 0.38, 1.0),
            ] {
                sheep(&mut p, pos2(x, -y), s, to);
            }
            for y in [0.08, 0.17] {
                p.line(&up(&[(0.3, y), (1.2, y)]), W, Tone::Wood);
            }
            for i in 0..5 {
                let x = 0.34 + i as f32 * 0.2;
                p.shape(
                    &up(&[(x - 0.025, -0.03), (x - 0.025, 0.24), (x + 0.025, 0.24), (x + 0.025, -0.03)]),
                    Tone::Earth,
                    W * 0.4,
                );
            }
        }
        // A white horse that the ancients cut into the chalk.
        8 => {
            Mound::new(0.0, 0.0, 1.05, 0.95).draw(&mut p, Tone::Leaf, W);
            let lines: [(&[(f32, f32)], f32); 7] = [
                (&[(0.5, 0.42), (0.36, 0.5), (0.1, 0.46), (-0.16, 0.52), (-0.28, 0.66), (-0.38, 0.74)], 0.12),
                (&[(-0.36, 0.75), (-0.48, 0.68), (-0.62, 0.55)], 0.085),
                (&[(-0.16, 0.5), (-0.34, 0.4), (-0.54, 0.38)], 0.055),
                (&[(-0.1, 0.48), (-0.18, 0.3), (-0.34, 0.16)], 0.055),
                (&[(0.38, 0.48), (0.3, 0.3), (0.16, 0.18)], 0.055),
                (&[(0.42, 0.46), (0.5, 0.3), (0.46, 0.14)], 0.055),
                (&[(0.46, 0.46), (0.62, 0.5), (0.74, 0.38)], 0.05),
            ];
            for (way, width) in lines {
                p.line(&bow(way), width, Tone::Snow);
            }
            for (x, y) in [(-0.35, 0.87), (-0.27, 0.84)] {
                p.line(&up(&[(-0.34, 0.74), (x, y)]), 0.04, Tone::Snow);
            }
            p.area(&dot(pos2(-0.45, -0.7), Vec2::splat(0.018)), Tone::DarkLeaf);
            for (x, s) in [(-0.94, 0.26), (-0.8, 0.2), (0.92, 0.28)] {
                p.leafy(pos2(x, 0.04), s, Tone::DarkLeaf);
            }
        }
        // Old granite in heaps on a bare top.
        _ => {
            Mound::new(0.0, 0.0, 1.15, 0.5).draw(&mut p, Tone::Marsh, W);
            let heaps: [&[(f32, f32, f32, f32)]; 3] = [
                &[(0.42, 0.34, 0.3, 0.2), (0.45, 0.52, 0.24, 0.17), (0.42, 0.68, 0.27, 0.13)],
                &[(-0.62, 0.28, 0.24, 0.18), (-0.6, 0.45, 0.19, 0.15)],
                &[
                    (-0.1, 0.36, 0.4, 0.22),
                    (-0.13, 0.57, 0.33, 0.2),
                    (-0.06, 0.76, 0.36, 0.17),
                    (-0.12, 0.92, 0.26, 0.17),
                    (-0.06, 1.08, 0.3, 0.13),
                ],
            ];
            for (x, y, w, h) in heaps.into_iter().flatten().copied() {
                let edge = bow(&[
                    (x - w, y + h * 0.5),
                    (x - w * 0.9, y + h * 0.95),
                    (x, y + h * 1.04),
                    (x + w * 0.9, y + h * 0.95),
                    (x + w, y + h * 0.5),
                    (x + w * 0.88, y + h * 0.05),
                    (x, y),
                    (x - w * 0.9, y + h * 0.05),
                    (x - w, y + h * 0.5),
                ]);
                let dark = up(&[
                    (x + w * 0.5, y + h),
                    (x + w * 0.92, y + h * 0.93),
                    (x + w, y + h * 0.5),
                    (x + w * 0.88, y + h * 0.05),
                    (x + w * 0.35, y + h * 0.02),
                    (x + w * 0.55, y + h * 0.5),
                ]);
                mass(&mut p, &edge, &dark, [Tone::Rock, Tone::DarkRock], W * 0.9);
            }
            p.stone(pos2(-0.75, -0.06), 0.1, Tone::Rock);
            p.stone(pos2(0.62, -0.08), 0.13, Tone::Rock);
            for (x, y) in [(-0.4, 0.14), (0.1, 0.12), (0.9, 0.06)] {
                p.tuft(pos2(x, -y), 0.1, Tone::DarkLeaf);
            }
        }
    }
    p.done()
}
