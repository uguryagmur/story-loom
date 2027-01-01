//! Ten waterfalls.

use super::{
    edge::closed,
    ocean_props::{INK, WATER, cracks, fall, froth, ripple, soft, solid, turf, way},
    pen::{Art, Pen},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};
use std::f32::consts::PI;

/// The water below a fall.
fn pool(p: &mut Pen, y: f32, r: f32, high: f32, color: Tone) {
    let edge = p.blob(pos2(0.0, y), vec2(r, high), 0.1, 50);
    p.shape(&edge, color, INK);
}
/// A fall straight down, a little wider at its foot.
fn drop(p: &mut Pen, x: f32, wide: f32, y: f32, to: f32) {
    let (a, b) = (wide * 0.44, wide * 0.52);
    fall(p, [pos2(x - a, y), pos2(x + a, y)], [pos2(x - b, to), pos2(x + b, to)], WATER);
}

/// A step of lime with water to its rim, which bulges forward in bows.
fn terrace(p: &mut Pen, x: f32, y: f32, half: f32, bows: usize, high: f32) {
    let count = bows * 8;
    let rim = |i: usize| {
        let t = i as f32 / count as f32;
        let side = t * 2.0 - 1.0;
        pos2(x + side * half, y + 0.17 * (1.0 - side * side) + 0.075 * (t * bows as f32 * PI).sin().abs())
    };
    let front: Vec<_> = (0..=count).map(rim).collect();
    let low = front.iter().rev().map(|a| pos2(a.x, a.y + high));
    p.shape(&front.iter().copied().chain(low).collect::<Vec<_>>(), Tone::Snow, INK);
    let sunless = count * 3 / 4;
    let dark = front[sunless..].iter().rev().map(|a| pos2(a.x, a.y + high));
    p.area(&front[sunless..].iter().copied().chain(dark).collect::<Vec<_>>(), Tone::Wall);
    for (i, from) in front.iter().enumerate().skip(1).step_by(2).take(count / 2 - 1) {
        let long = high * p.between(0.5, 0.95);
        p.line(
            &[*from, pos2(from.x, from.y + long)],
            0.036,
            [Tone::Shallow, Tone::Sea, Tone::Dune][i / 2 % 3],
        );
    }
    let back = way(&[(x + half * 0.84, y - 0.13), (x, y - 0.17), (x - half * 0.84, y - 0.13)]);
    let pool = [&front[..], &back].concat();
    p.under(&pool, Tone::Sea);
    p.line(&front.iter().map(|a| *a - vec2(0.0, 0.035)).collect::<Vec<_>>(), 0.04, Tone::Snow);
    p.ring(&pool, 0.034, Tone::Ink);
}

pub fn waterfall(n: usize) -> Art {
    let mut p = Pen::new(105, n);
    p.part = [0.5, 0.9, 0.8, 0.8, 0.7, 0.7, 0.7, 0.8, 0.8, 1.0][n];
    match n {
        // Tall and thin, from a notch high in the rock.
        0 => {
            let edge = way(&[
                (-0.62, 1.0),
                (-0.54, 0.4),
                (-0.58, -0.2),
                (-0.46, -0.8),
                (-0.4, -1.3),
                (-0.22, -1.56),
                (-0.08, -1.3),
                (0.08, -1.3),
                (0.22, -1.66),
                (0.4, -1.4),
                (0.46, -0.8),
                (0.56, -0.2),
                (0.52, 0.4),
                (0.64, 1.0),
            ]);
            let dark = way(&[
                (0.22, -1.64),
                (0.4, -1.4),
                (0.46, -0.8),
                (0.56, -0.2),
                (0.52, 0.4),
                (0.62, 0.98),
                (0.26, 0.98),
                (0.3, 0.2),
                (0.22, -0.6),
            ]);
            solid(&mut p, &edge, &dark, Tone::Rock);
            cracks(
                &mut p,
                &[(-0.36, -0.9), (-0.44, -0.2), (-0.3, 0.3), (0.3, -0.9), (0.38, -0.1), (-0.28, -0.4)],
            );
            pool(&mut p, 1.04, 0.72, 0.2, Tone::Sea);
            drop(&mut p, 0.0, 0.15, -1.32, 1.0);
            froth(&mut p, 0.0, 1.0, 0.34, 0.1);
            for (x, y, size) in [(-0.52, 1.0, 0.42), (-0.36, 1.06, 0.3), (0.52, 1.02, 0.38)] {
                p.conifer(pos2(x, y), size, Tone::DarkLeaf, false);
            }
        }
        // A horseshoe: a whole river falls into a round gorge.
        1 => {
            let lip = |t: f32| pos2(t * 0.78, -0.42 + 0.44 * t * t);
            let line = |off: f32| -> Vec<Pos2> {
                (0..=20).map(|i| lip(i as f32 / 10.0 - 1.0) + vec2(0.0, off)).collect()
            };
            let (top, low) = (line(0.0), line(0.62));
            p.shape(
                &[&way(&[(-0.9, -0.74), (0.9, -0.74)])[..], &top.iter().rev().copied().collect::<Vec<_>>()]
                    .concat(),
                Tone::Sea,
                INK,
            );
            p.area(&[&low[..], &way(&[(0.9, 0.86), (0.0, 0.96), (-0.9, 0.86)])].concat(), Tone::Deep);
            p.area(&top.iter().copied().chain(low.iter().rev().copied()).collect::<Vec<_>>(), Tone::Shallow);
            for i in 1..26 {
                let from = lip(i as f32 / 13.0 - 1.0);
                let long = p.between(0.38, 0.6);
                p.line(
                    &[from, from + vec2(0.0, long)],
                    0.03,
                    if i % 2 == 0 { Tone::Foam } else { Tone::Sea },
                );
            }
            p.line(&top, 0.036, Tone::Ink);
            for (i, at) in low.iter().enumerate().step_by(2) {
                let r = 0.1 + 0.03 * (i % 3) as f32;
                p.area(&Pen::oval(*at, vec2(r, r * 0.8)), Tone::Foam);
            }
            for side in [-1.0, 1.0] {
                let q = |points: &[(f32, f32)]| {
                    way(&points.iter().map(|a| (a.0 * side, a.1)).collect::<Vec<_>>())
                };
                let rock = q(&[
                    (0.74, 0.0),
                    (1.1, -0.06),
                    (1.16, 0.44),
                    (1.1, 0.86),
                    (0.84, 0.88),
                    (0.72, 0.64),
                    (0.78, 0.36),
                ]);
                p.shape(&rock, if side > 0.0 { Tone::DarkRock } else { Tone::Rock }, INK);
                p.shape(
                    &q(&[(0.74, 0.04), (0.6, -0.3), (0.78, -0.74), (1.08, -0.72), (1.14, 0.04), (0.94, 0.1)]),
                    Tone::Meadow,
                    INK,
                );
            }
            cracks(&mut p, &[(-0.98, 0.26), (-0.9, 0.56), (0.92, 0.26), (0.98, 0.54)]);
            for (x, y) in [(-0.92, -0.2), (0.94, -0.24)] {
                p.conifer(pos2(x, y), 0.36, Tone::DarkLeaf, false);
            }
            ripple(&mut p, -0.3, 0.76, 0.3, Tone::Foam);
            ripple(&mut p, 0.26, 0.82, 0.3, Tone::Foam);
        }
        // Hidden in the forest.
        2 => {
            for (x, size) in [(-0.6, 0.9), (-0.2, 1.0), (0.24, 0.94), (0.64, 0.88)] {
                p.conifer(pos2(x, -0.1), size, Tone::DarkLeaf, false);
            }
            let bank = closed(&[
                (-0.9, 0.56),
                (-0.84, 0.0),
                (-0.5, -0.24),
                (0.0, -0.2),
                (0.5, -0.26),
                (0.86, 0.0),
                (0.92, 0.56),
                (0.0, 0.66),
            ]);
            p.shape(&bank, Tone::Leaf, INK);
            p.shape(
                &closed(&[(-0.4, 0.56), (-0.36, 0.0), (0.0, -0.1), (0.36, 0.0), (0.42, 0.56)]),
                Tone::DarkRock,
                0.034,
            );
            pool(&mut p, 0.6, 0.66, 0.18, Tone::Sea);
            drop(&mut p, 0.0, 0.4, -0.12, 0.54);
            froth(&mut p, 0.0, 0.55, 0.44, 0.08);
            p.stone(pos2(-0.44, 0.56), 0.14, Tone::Rock);
            p.stone(pos2(0.48, 0.6), 0.16, Tone::Rock);
            p.leafy(pos2(-0.8, 0.66), 0.86, Tone::Leaf);
            p.leafy(pos2(0.84, 0.66), 0.92, Tone::DarkLeaf);
            p.tuft(pos2(-0.5, 0.78), 0.16, Tone::DarkLeaf);
        }
        // From a cliff into the sea.
        3 => {
            let sea = p.blob(pos2(0.1, 0.84), vec2(1.1, 0.24), 0.06, 60);
            p.area(&sea, Tone::Sea);
            let edge = way(&[
                (-1.0, 0.86),
                (-1.0, -0.6),
                (0.2, -0.6),
                (0.16, -0.3),
                (0.24, 0.0),
                (0.12, 0.3),
                (0.2, 0.6),
                (0.32, 0.86),
            ]);
            let dark = way(&[
                (0.18, -0.6),
                (0.16, -0.3),
                (0.24, 0.0),
                (0.12, 0.3),
                (0.2, 0.6),
                (0.3, 0.85),
                (-0.24, 0.85),
                (-0.3, 0.2),
                (-0.16, -0.3),
            ]);
            solid(&mut p, &edge, &dark, Tone::Rock);
            cracks(&mut p, &[(-0.84, -0.2), (-0.6, 0.24), (-0.8, 0.5), (-0.42, -0.16), (-0.06, 0.2)]);
            turf(&mut p, -1.02, 0.2, -0.58, Tone::Meadow);
            // The stream shoots over the edge.
            let out = soft(&[(-0.5, -0.68), (0.1, -0.68), (0.46, -0.52), (0.62, 0.0), (0.66, 0.84)]);
            let back = soft(&[(0.32, 0.84), (0.34, 0.1), (0.28, -0.4), (0.1, -0.55), (-0.5, -0.56)]);
            p.shape(&[&out[..], &back].concat(), Tone::Shallow, 0.034);
            p.line(
                &soft(&[(-0.3, -0.62), (0.12, -0.61), (0.38, -0.4), (0.48, 0.1), (0.5, 0.8)]),
                0.035,
                Tone::Foam,
            );
            p.line(&soft(&[(0.5, -0.3), (0.58, 0.1), (0.6, 0.6)]), 0.03, Tone::Sea);
            p.line(&soft(&[(0.36, -0.14), (0.4, 0.2), (0.4, 0.7)]), 0.03, Tone::Sea);
            froth(&mut p, 0.5, 0.84, 0.5, 0.11);
            froth(&mut p, -0.5, 0.88, 0.96, 0.07);
            for (x, y) in [(0.88, 0.8), (-0.1, 0.99), (0.6, 1.0)] {
                ripple(&mut p, x, y, 0.3, Tone::Foam);
            }
            p.conifer(pos2(-0.8, -0.62), 0.44, Tone::DarkLeaf, false);
            p.conifer(pos2(-0.56, -0.64), 0.34, Tone::DarkLeaf, false);
            for (x, y) in [(0.74, -0.5), (0.94, -0.3)] {
                p.line(
                    &soft(&[
                        (x - 0.1, y - 0.04),
                        (x - 0.04, y - 0.06),
                        (x, y),
                        (x + 0.04, y - 0.06),
                        (x + 0.1, y - 0.04),
                    ]),
                    0.03,
                    Tone::Ink,
                );
            }
        }
        // Frozen in its fall.
        4 => {
            let edge = way(&[
                (-0.96, 0.86),
                (-0.88, 0.3),
                (-0.94, -0.2),
                (-0.84, -0.7),
                (0.84, -0.7),
                (0.92, -0.2),
                (0.88, 0.3),
                (0.98, 0.86),
            ]);
            let dark = way(&[
                (0.6, -0.7),
                (0.84, -0.7),
                (0.92, -0.2),
                (0.88, 0.3),
                (0.96, 0.85),
                (0.64, 0.85),
                (0.68, 0.1),
            ]);
            solid(&mut p, &edge, &dark, Tone::DarkRock);
            pool(&mut p, 0.9, 1.06, 0.2, Tone::Ice);
            for (i, (x, wide, to)) in [
                (-0.52, 0.2, 0.3),
                (0.56, 0.2, 0.16),
                (-0.34, 0.24, 0.66),
                (0.38, 0.24, 0.56),
                (-0.14, 0.28, 0.92),
                (0.16, 0.28, 0.88),
                (0.0, 0.24, 0.5),
                (-0.68, 0.14, -0.06),
                (0.72, 0.12, -0.14),
            ]
            .into_iter()
            .enumerate()
            {
                let half = wide / 2.0;
                let cone = way(&[
                    (x - half, -0.7),
                    (x + half, -0.7),
                    (x + half * 0.7, to - 0.34),
                    (x, to),
                    (x - half * 0.7, to - 0.34),
                ]);
                p.shape(&cone, if i % 2 == 0 { Tone::Ice } else { Tone::Snow }, 0.032);
                p.line(
                    &way(&[(x - half * 0.3, -0.56), (x - half * 0.2, to - 0.3)]),
                    0.034,
                    if i % 2 == 0 { Tone::Snow } else { Tone::Sea },
                );
            }
            turf(&mut p, -0.92, 0.92, -0.68, Tone::Snow);
            p.line(&way(&[(-0.7, 0.96), (-0.46, 0.9), (-0.3, 1.0)]), 0.028, Tone::Deep);
            p.line(&way(&[(0.3, 0.98), (0.5, 0.92), (0.74, 0.98)]), 0.028, Tone::Deep);
            p.conifer(pos2(-0.68, -0.74), 0.46, Tone::DarkLeaf, true);
            p.conifer(pos2(0.66, -0.74), 0.4, Tone::DarkLeaf, true);
        }
        // A cave behind the water, with a light in it.
        5 => {
            let edge = way(&[
                (-1.0, 0.86),
                (-0.92, 0.3),
                (-0.98, -0.2),
                (-0.86, -0.72),
                (0.86, -0.72),
                (0.94, -0.2),
                (0.9, 0.3),
                (1.0, 0.86),
            ]);
            let dark = way(&[
                (0.74, -0.7),
                (0.86, -0.72),
                (0.94, -0.2),
                (0.9, 0.3),
                (0.98, 0.85),
                (0.78, 0.85),
                (0.8, 0.1),
            ]);
            solid(&mut p, &edge, &dark, Tone::Rock);
            p.shape(
                &soft(&[
                    (-0.6, 0.84),
                    (-0.58, 0.3),
                    (-0.36, -0.14),
                    (0.1, -0.26),
                    (0.5, -0.08),
                    (0.7, 0.34),
                    (0.72, 0.84),
                ]),
                Tone::Ink,
                INK,
            );
            p.area(
                &closed(&[(0.16, 0.8), (0.18, 0.3), (0.4, 0.14), (0.58, 0.36), (0.6, 0.8)]),
                Tone::DarkEarth,
            );
            p.area(
                &closed(&[(0.26, 0.8), (0.28, 0.46), (0.42, 0.34), (0.52, 0.5), (0.52, 0.8)]),
                Tone::Autumn,
            );
            p.shape(&Pen::block(0.29, 0.56, 0.22, 0.15), Tone::Wood, 0.03);
            p.shape(
                &soft(&[(0.28, 0.56), (0.32, 0.46), (0.4, 0.43), (0.48, 0.46), (0.52, 0.56)]),
                Tone::Gold,
                0.03,
            );
            pool(&mut p, 0.9, 1.1, 0.19, Tone::Sea);
            p.shape(
                &closed(&[(0.14, 0.76), (0.44, 0.7), (0.78, 0.76), (0.7, 0.86), (0.2, 0.86)]),
                Tone::Rock,
                0.034,
            );
            turf(&mut p, -0.94, 0.94, -0.7, Tone::Meadow);
            drop(&mut p, -0.2, 0.6, -0.84, 0.86);
            froth(&mut p, -0.2, 0.88, 0.64, 0.1);
            cracks(&mut p, &[(-0.76, -0.3), (-0.82, 0.2), (0.42, -0.46), (0.76, -0.2)]);
            ripple(&mut p, 0.5, 0.97, 0.3, Tone::Foam);
            p.leafy(pos2(0.62, -0.74), 0.5, Tone::Leaf);
        }
        // Steps of lime, one basin below the other.
        6 => {
            let hill = closed(&[
                (-1.06, 0.84),
                (-1.0, 0.2),
                (-0.7, -0.24),
                (-0.46, -0.8),
                (0.1, -1.06),
                (0.56, -0.86),
                (0.76, -0.3),
                (1.04, 0.16),
                (1.1, 0.84),
                (0.0, 0.94),
            ]);
            p.shape(&hill, Tone::Leaf, INK);
            pool(&mut p, 0.84, 1.14, 0.22, Tone::Sea);
            let steps =
                [(0.16, -0.72, 0.32, 2), (-0.16, -0.34, 0.46, 3), (0.2, 0.04, 0.6, 3), (-0.1, 0.44, 0.78, 4)];
            for (x, y, half, bows) in steps {
                terrace(&mut p, x, y, half, bows, 0.22);
            }
            // The water runs over from step to step.
            for (x, y, wide, to) in [
                (0.16, -0.94, 0.16, -0.78),
                (0.06, -0.56, 0.24, -0.26),
                (0.02, -0.14, 0.28, 0.14),
                (-0.06, 0.26, 0.32, 0.54),
                (-0.1, 0.64, 0.4, 0.94),
            ] {
                drop(&mut p, x, wide, y, to);
                froth(&mut p, x, to, wide * 1.1, 0.055);
            }
            p.conifer(pos2(-0.66, 0.06), 0.46, Tone::DarkLeaf, false);
            p.conifer(pos2(0.72, -0.26), 0.44, Tone::DarkLeaf, false);
            p.conifer(pos2(0.94, 0.42), 0.46, Tone::DarkLeaf, false);
        }
        // From an island that floats in the air.
        7 => {
            let rock = way(&[
                (-0.96, -0.1),
                (-0.76, 0.16),
                (-0.6, 0.2),
                (-0.46, 0.48),
                (-0.28, 0.54),
                (-0.1, 0.98),
                (0.06, 0.66),
                (0.24, 0.6),
                (0.42, 0.3),
                (0.66, 0.22),
                (0.96, -0.1),
            ]);
            let dark = way(&[
                (0.1, -0.06),
                (0.94, -0.1),
                (0.66, 0.2),
                (0.42, 0.28),
                (0.24, 0.58),
                (0.06, 0.64),
                (-0.08, 0.94),
                (-0.04, 0.5),
                (0.14, 0.24),
            ]);
            solid(&mut p, &rock, &dark, Tone::Earth);
            p.shape(
                &closed(&[
                    (-1.0, -0.12),
                    (-0.6, -0.3),
                    (0.0, -0.36),
                    (0.6, -0.3),
                    (1.0, -0.12),
                    (0.6, 0.06),
                    (0.0, 0.1),
                    (-0.6, 0.06),
                ]),
                Tone::Meadow,
                INK,
            );
            p.tower(pos2(-0.1, -0.2), 0.26, 0.5, Some(Tone::Blue));
            p.leafy(pos2(-0.56, -0.06), 0.56, Tone::Leaf);
            p.leafy(pos2(0.78, -0.1), 0.4, Tone::DarkLeaf);
            p.area(
                &closed(&[
                    (0.06, -0.14),
                    (0.26, -0.22),
                    (0.5, -0.18),
                    (0.6, -0.04),
                    (0.56, 0.06),
                    (0.32, 0.08),
                    (0.24, -0.04),
                ]),
                Tone::Sea,
            );
            fall(&mut p, [pos2(0.32, 0.04), pos2(0.58, 0.02)], [pos2(0.3, 1.0), pos2(0.64, 1.0)], WATER);
            froth(&mut p, 0.47, 1.02, 0.46, 0.13);
            froth(&mut p, 0.47, 1.12, 0.28, 0.1);
            for (x, y, r) in [(-0.72, 0.56, 0.11), (-0.46, 0.84, 0.07)] {
                p.stone(pos2(x, y), r, Tone::Earth);
            }
        }
        // Twins on both sides of a rock, below a rainbow.
        8 => {
            let edge =
                way(&[(-1.0, 0.8), (-0.94, 0.3), (-0.98, -0.3), (0.96, -0.3), (0.92, 0.3), (1.0, 0.8)]);
            p.shape(&edge, Tone::DarkRock, INK);
            for side in [-0.8, 0.8] {
                turf(&mut p, side - 0.2, side + 0.2, -0.28, Tone::Meadow);
            }
            pool(&mut p, 0.86, 1.1, 0.24, Tone::Sea);
            drop(&mut p, -0.44, 0.34, -0.42, 0.8);
            drop(&mut p, 0.44, 0.34, -0.42, 0.8);
            let spire = way(&[
                (-0.24, 0.84),
                (-0.2, 0.2),
                (-0.24, -0.3),
                (-0.1, -0.66),
                (0.08, -0.7),
                (0.24, -0.3),
                (0.2, 0.2),
                (0.28, 0.84),
            ]);
            solid(
                &mut p,
                &spire,
                &way(&[(0.08, -0.68), (0.24, -0.3), (0.2, 0.2), (0.26, 0.83), (0.06, 0.83), (0.1, 0.1)]),
                Tone::Rock,
            );
            cracks(&mut p, &[(-0.12, -0.2), (-0.1, 0.3)]);
            p.conifer(pos2(-0.02, -0.64), 0.46, Tone::DarkLeaf, false);
            for (k, color) in [Tone::Lava, Tone::Gold, Tone::Leaf, Tone::Blue].into_iter().enumerate() {
                let r = 0.9 - k as f32 * 0.06;
                let bow: Vec<_> = (0..=24)
                    .map(|i| i as f32 / 24.0 * PI)
                    .map(|a| pos2(-a.cos() * r, 0.84 - a.sin() * r * 0.74))
                    .collect();
                p.line(&bow, 0.064, color);
            }
            for x in [-0.56, 0.56] {
                froth(&mut p, x, 0.82, 0.62, 0.11);
            }
            ripple(&mut p, 0.0, 0.98, 0.34, Tone::Foam);
        }
        // Very wide and low: many strands between green islets.
        _ => {
            p.area(
                &closed(&[(-1.9, -0.3), (-1.4, -0.56), (0.0, -0.66), (1.4, -0.56), (1.9, -0.3), (0.0, -0.2)]),
                Tone::Sea,
            );
            let wall = way(&[(-1.9, 0.36), (-1.84, -0.28), (1.84, -0.28), (1.9, 0.36)]);
            p.shape(&wall, Tone::DarkRock, 0.08);
            for (x, wide) in [(-1.4, 0.46), (-0.72, 0.56), (0.08, 0.7), (0.84, 0.46), (1.46, 0.42)] {
                drop(&mut p, x, wide, -0.34, 0.34);
            }
            let sea = closed(&[
                (-2.0, 0.42),
                (-1.4, 0.3),
                (0.0, 0.34),
                (1.4, 0.3),
                (2.0, 0.42),
                (1.3, 0.66),
                (0.0, 0.72),
                (-1.3, 0.66),
            ]);
            p.shape(&sea, Tone::Sea, 0.08);
            for (x, wide) in
                [(-1.78, 0.26), (-1.07, 0.26), (-0.34, 0.24), (0.5, 0.24), (1.15, 0.22), (1.79, 0.24)]
            {
                turf(&mut p, x - wide * 0.6, x + wide * 0.6, -0.3, Tone::Leaf);
            }
            for (x, size) in [(-1.76, 0.56), (-1.08, 0.5), (1.14, 0.5), (1.78, 0.56)] {
                p.palm(pos2(x, -0.36), size, if x < 0.0 { -0.1 } else { 0.1 });
            }
            froth(&mut p, 0.0, 0.36, 3.5, 0.12);
            for x in [-1.1, -0.2, 0.7, 1.3] {
                ripple(&mut p, x, 0.54, 0.34, Tone::Foam);
            }
        }
    }
    p.done()
}
