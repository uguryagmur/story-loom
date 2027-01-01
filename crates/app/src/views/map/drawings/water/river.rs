//! Ten rivers, and what people build on them.

use super::{
    edge::closed,
    ocean_props::{INK, boat, froth, glint, reeds, ripple, soft, solid, streams, way},
    pen::{Art, Pen},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::TAU;

/// A tall narrow tree, as they stand in rows along canals.
fn poplar(p: &mut Pen, x: f32, y: f32, size: f32) {
    p.line(&way(&[(x, y), (x, y - size * 0.3)]), 0.05, Tone::Wood);
    let (r, at) = (size * 0.17, pos2(x, y - size * 0.58));
    let edge = Pen::oval(at, vec2(r, size * 0.42));
    let dark: Vec<_> = (21..36).map(|i| edge[i % 28]).collect();
    solid(p, &edge, &dark, Tone::Leaf);
}

/// The wheel of a mill.
fn wheel(p: &mut Pen, at: Pos2, r: f32) {
    let on = |k: usize, far: f32| at + Vec2::angled(k as f32 / 10.0 * TAU) * r * far;
    for k in 0..10 {
        p.line(&[at, on(k, 1.0)], 0.03, Tone::Ink);
        p.line(&[on(k, 0.84), on(k, 1.2)], 0.075, Tone::Ink);
    }
    for (far, wide, color) in [(0.92, 0.11, Tone::Ink), (0.92, 0.055, Tone::Wood)] {
        p.ring(&Pen::oval(at, Vec2::splat(r * far)), wide, color);
    }
    p.area(&Pen::oval(at, Vec2::splat(r * 0.2)), Tone::Ink);
}

/// A pair of gates of a lock, closed against the higher water on the left.
fn gates(p: &mut Pen, x: f32) {
    for side in [-1.0, 1.0] {
        let line = way(&[(x - 0.16, 0.0), (x + 0.04, side * 0.3)]);
        p.line(&line, 0.11, Tone::Ink);
        p.line(&line, 0.055, Tone::Wood);
        let beam = way(&[(x + 0.02, side * 0.3), (x + 0.22, side * 0.6)]);
        p.line(&beam, 0.11, Tone::Ink);
        p.line(&beam, 0.05, Tone::Snow);
    }
}

pub fn river(n: usize) -> Art {
    let mut p = Pen::new(104, n);
    p.part = [1.0, 0.9, 0.9, 0.8, 0.7, 0.9, 1.0, 0.7, 0.6, 0.6][n];
    match n {
        // A delta: a green fan with many arms, and the sea before it.
        0 => {
            p.area(
                &closed(&[
                    (-1.2, 0.4),
                    (-0.9, 0.1),
                    (0.0, 0.5),
                    (0.9, 0.1),
                    (1.2, 0.4),
                    (0.8, 0.84),
                    (0.0, 1.06),
                    (-0.8, 0.84),
                ]),
                Tone::Shallow,
            );
            let fan = closed(&[
                (0.0, -0.6),
                (0.2, -0.36),
                (0.5, -0.1),
                (0.86, 0.08),
                (1.0, 0.28),
                (0.86, 0.5),
                (0.66, 0.56),
                (0.44, 0.72),
                (0.16, 0.74),
                (-0.1, 0.82),
                (-0.36, 0.7),
                (-0.62, 0.64),
                (-0.84, 0.48),
                (-1.0, 0.26),
                (-0.82, 0.04),
                (-0.5, -0.12),
                (-0.2, -0.36),
            ]);
            p.shape(&fan, Tone::Leaf, INK);
            streams(
                &mut p,
                &[
                    &[
                        (0.1, -1.0, 0.17),
                        (-0.06, -0.76, 0.17),
                        (0.0, -0.44, 0.17),
                        (0.1, -0.1, 0.1),
                        (0.0, 0.2, 0.09),
                        (0.06, 0.5, 0.09),
                        (0.0, 0.84, 0.12),
                    ],
                    &[
                        (0.0, -0.44, 0.1),
                        (-0.24, -0.14, 0.09),
                        (-0.5, 0.06, 0.08),
                        (-0.7, 0.1, 0.07),
                        (-1.02, 0.3, 0.1),
                    ],
                    &[
                        (0.02, -0.4, 0.1),
                        (0.3, -0.12, 0.08),
                        (0.52, 0.1, 0.07),
                        (0.74, 0.14, 0.07),
                        (1.02, 0.34, 0.1),
                    ],
                    &[(-0.3, -0.08, 0.06), (-0.36, 0.2, 0.06), (-0.56, 0.38, 0.06), (-0.62, 0.7, 0.09)],
                    &[(-0.36, 0.2, 0.05), (-0.24, 0.44, 0.05), (-0.3, 0.78, 0.08)],
                    &[(0.34, -0.08, 0.06), (0.34, 0.2, 0.06), (0.56, 0.36, 0.06), (0.66, 0.62, 0.09)],
                    &[(0.05, 0.46, 0.05), (0.22, 0.56, 0.05), (0.32, 0.8, 0.08)],
                ],
                Tone::Sea,
            );
            ripple(&mut p, -0.46, 0.87, 0.24, Tone::Deep);
            ripple(&mut p, 0.54, 0.84, 0.24, Tone::Deep);
        }
        // An old loop that the river has left.
        1 => {
            let old = [
                (-0.34, -0.12, 0.02),
                (-0.5, -0.5, 0.17),
                (-0.14, -0.84, 0.19),
                (0.26, -0.68, 0.18),
                (0.3, -0.32, 0.16),
                (0.1, -0.12, 0.02),
            ];
            p.area(
                &closed(&[
                    (-0.6, -0.1),
                    (-0.72, -0.6),
                    (-0.2, -1.04),
                    (0.4, -0.86),
                    (0.54, -0.3),
                    (0.2, 0.0),
                ]),
                Tone::Meadow,
            );
            streams(&mut p, &[&old], Tone::Deep);
            streams(
                &mut p,
                &[&[
                    (-1.0, -0.1, 0.18),
                    (-0.66, 0.2, 0.19),
                    (-0.2, 0.18, 0.2),
                    (0.3, 0.1, 0.2),
                    (0.64, 0.3, 0.21),
                    (1.0, 0.1, 0.22),
                ]],
                Tone::Sea,
            );
            glint(&mut p, &[(-0.86, 0.06), (-0.66, 0.2), (-0.4, 0.2)]);
            glint(&mut p, &[(0.06, 0.13), (0.34, 0.12), (0.56, 0.24)]);
            p.leafy(pos2(-0.14, -0.36), 0.36, Tone::Leaf);
            p.leafy(pos2(0.06, -0.3), 0.3, Tone::DarkLeaf);
            reeds(&mut p, pos2(-0.64, -0.26), 0.26);
        }
        // A straight canal with a barge and a row of poplars.
        2 => {
            for i in 0..7 {
                poplar(&mut p, -0.84 + i as f32 * 0.28, -0.18, 0.6);
            }
            p.area(&Pen::block(-1.0, -0.24, 2.0, 0.6), Tone::Meadow);
            p.area(&Pen::block(-1.0, -0.17, 2.0, 0.44), Tone::Rock);
            p.area(&Pen::block(-1.0, -0.1, 2.0, 0.3), Tone::Sea);
            for y in [-0.17, -0.1, 0.2, 0.27] {
                p.line(&way(&[(-1.0, y), (1.0, y)]), 0.032, Tone::Ink);
            }
            for i in 0..9 {
                let x = -0.9 + i as f32 * 0.225;
                p.line(&way(&[(x, 0.2), (x, 0.27)]), 0.024, Tone::Ink);
            }
            p.shape(&way(&[(-0.5, 0.0), (0.38, 0.0), (0.3, 0.13), (-0.42, 0.13)]), Tone::Wood, 0.034);
            p.shape(&Pen::block(-0.38, -0.12, 0.42, 0.13), Tone::Roof, 0.032);
            for x in [-0.3, -0.16] {
                p.area(&Pen::block(x, -0.08, 0.07, 0.06), Tone::Wall);
            }
            p.stone(pos2(0.2, -0.03), 0.06, Tone::Earth);
            glint(&mut p, &[(0.5, 0.05), (0.9, 0.05)]);
            glint(&mut p, &[(-0.94, 0.08), (-0.62, 0.08)]);
        }
        // Rapids: white water between rocks.
        3 => {
            streams(
                &mut p,
                &[&[
                    (-1.0, -0.22, 0.44),
                    (-0.5, -0.02, 0.5),
                    (0.0, -0.08, 0.56),
                    (0.5, 0.06, 0.52),
                    (1.0, -0.04, 0.5),
                ]],
                Tone::Sea,
            );
            for (x, y, wide) in [
                (-0.74, -0.2, 0.3),
                (-0.5, 0.12, 0.34),
                (-0.1, -0.24, 0.36),
                (0.1, 0.1, 0.4),
                (0.62, -0.1, 0.36),
                (0.74, 0.17, 0.26),
            ] {
                for (k, off) in [(1.0, 0.0), (0.6, 0.07)] {
                    p.line(
                        &soft(&[
                            (x - wide * k * 0.5, y + off),
                            (x, y + off - 0.05),
                            (x + wide * k * 0.5, y + off + 0.03),
                        ]),
                        0.045,
                        Tone::Foam,
                    );
                }
            }
            for (x, y, r) in [
                (-0.62, -0.06, 0.12),
                (-0.24, -0.06, 0.16),
                (-0.3, 0.12, 0.09),
                (0.22, -0.16, 0.13),
                (0.38, 0.1, 0.16),
                (0.74, 0.0, 0.11),
            ] {
                froth(&mut p, x + 0.04, y + r * 0.6, r * 2.0, 0.07);
                p.stone(pos2(x, y), r, if r > 0.14 { Tone::Rock } else { Tone::DarkRock });
            }
        }
        // A brook in a meadow with a small bridge.
        4 => {
            let ground = p.blob(Pos2::ZERO, vec2(1.0, 0.56), 0.1, 70);
            p.area(&ground, Tone::Meadow);
            streams(
                &mut p,
                &[&[
                    (-0.96, -0.2, 0.09),
                    (-0.66, 0.06, 0.1),
                    (-0.34, -0.14, 0.11),
                    (0.0, 0.06, 0.12),
                    (0.3, 0.22, 0.13),
                    (0.62, 0.06, 0.13),
                    (0.96, 0.18, 0.14),
                ]],
                Tone::Sea,
            );
            glint(&mut p, &[(-0.8, -0.06), (-0.66, 0.05), (-0.52, 0.0)]);
            glint(&mut p, &[(0.4, 0.2), (0.6, 0.07), (0.74, 0.09)]);
            let bow = |y: f32| {
                soft(&[
                    (-0.3, y + 0.1),
                    (-0.16, y - 0.03),
                    (0.02, y - 0.08),
                    (0.2, y - 0.03),
                    (0.34, y + 0.1),
                ])
            };
            let (back, front) = (bow(-0.06), bow(0.14));
            p.shape(
                &front.iter().copied().chain(back.iter().rev().copied()).collect::<Vec<_>>(),
                Tone::Wood,
                0.036,
            );
            for i in (3..front.len() - 2).step_by(3) {
                p.line(&[front[i], back[i]], 0.022, Tone::Ink);
            }
            for side in [&back, &front] {
                let rail: Vec<_> = side.iter().map(|a| *a - vec2(0.0, 0.17)).collect();
                for i in [1, 9, 19, 27] {
                    p.line(&[side[i], rail[i]], 0.034, Tone::Ink);
                }
                p.line(&rail, 0.04, Tone::Ink);
            }
            for (x, y) in [(-0.6, -0.26), (0.66, -0.16), (-0.4, 0.34), (0.5, 0.42)] {
                p.tuft(pos2(x, y), 0.13, Tone::DarkLeaf);
            }
            p.leafy(pos2(-0.74, 0.34), 0.46, Tone::Leaf);
            p.stone(pos2(0.44, -0.04), 0.08, Tone::Rock);
        }
        // From a spring in the rocks to a broad river.
        5 => {
            let ground = closed(&[
                (-0.34, -0.6),
                (0.4, -0.6),
                (0.66, -0.2),
                (0.8, 0.3),
                (0.9, 0.86),
                (0.0, 0.98),
                (-0.9, 0.86),
                (-0.76, 0.3),
                (-0.6, -0.1),
            ]);
            p.area(&ground, Tone::Meadow);
            streams(
                &mut p,
                &[&[
                    (0.0, -0.66, 0.06),
                    (0.14, -0.4, 0.09),
                    (-0.14, -0.14, 0.14),
                    (-0.06, 0.12, 0.2),
                    (0.24, 0.38, 0.28),
                    (0.06, 0.68, 0.4),
                    (0.04, 0.97, 0.54),
                ]],
                Tone::Sea,
            );
            for (x, y, r) in [(-0.3, -0.72, 0.24), (0.32, -0.7, 0.26), (0.02, -0.92, 0.28)] {
                p.stone(pos2(x, y), r, Tone::Rock);
            }
            p.area(&Pen::oval(pos2(0.01, -0.69), vec2(0.1, 0.11)), Tone::Ink);
            p.line(&way(&[(0.01, -0.68), (0.03, -0.54)]), 0.09, Tone::Foam);
            glint(&mut p, &[(-0.1, -0.1), (-0.08, 0.08), (0.02, 0.2)]);
            glint(&mut p, &[(0.24, 0.42), (0.14, 0.58), (0.02, 0.7)]);
            glint(&mut p, &[(-0.06, 0.74), (-0.1, 0.84), (-0.1, 0.92)]);
            p.conifer(pos2(-0.56, 0.24), 0.5, Tone::DarkLeaf, false);
            p.conifer(pos2(0.56, 0.1), 0.44, Tone::DarkLeaf, false);
            p.conifer(pos2(0.66, 0.68), 0.5, Tone::DarkLeaf, false);
        }
        // Many arms that part and meet again between banks of gravel.
        6 => {
            let bed = closed(&[
                (-1.0, -0.12),
                (-0.66, -0.34),
                (-0.3, -0.38),
                (0.0, -0.46),
                (0.5, -0.36),
                (0.9, -0.24),
                (1.04, 0.06),
                (0.8, 0.24),
                (0.4, 0.34),
                (0.0, 0.46),
                (-0.4, 0.4),
                (-0.76, 0.26),
            ]);
            p.shape(&bed, Tone::Sand, 0.03);
            streams(
                &mut p,
                &[
                    &[
                        (-1.3, -0.06, 0.2),
                        (-1.0, 0.0, 0.17),
                        (-0.7, -0.16, 0.1),
                        (-0.3, -0.24, 0.1),
                        (0.1, -0.06, 0.1),
                        (0.5, -0.22, 0.1),
                        (1.0, 0.0, 0.17),
                        (1.3, -0.04, 0.2),
                    ],
                    &[
                        (-0.96, 0.0, 0.12),
                        (-0.66, 0.1, 0.1),
                        (-0.3, 0.24, 0.1),
                        (0.1, 0.26, 0.09),
                        (0.5, 0.1, 0.1),
                        (0.96, 0.0, 0.12),
                    ],
                    &[(-0.66, 0.1, 0.08), (-0.36, 0.02, 0.08), (0.1, -0.06, 0.08), (0.5, 0.1, 0.09)],
                    &[(-0.3, -0.24, 0.07), (0.1, -0.29, 0.07), (0.5, -0.22, 0.07)],
                    &[(-0.3, 0.24, 0.07), (-0.14, 0.1, 0.06), (0.1, -0.06, 0.07)],
                ],
                Tone::Sea,
            );
            for (x, y) in
                [(-0.44, -0.08), (0.22, 0.14), (0.66, -0.06), (-0.1, 0.38), (0.1, -0.18), (0.56, 0.24)]
            {
                p.area(&Pen::oval(pos2(x, y), vec2(0.045, 0.03)), Tone::DarkRock);
            }
        }
        // A lock in a canal, with its keeper's house.
        7 => {
            p.area(&Pen::block(-1.0, -0.66, 2.0, 1.32), Tone::Meadow);
            p.shape(&Pen::block(-0.66, -0.42, 1.36, 0.84), Tone::Rock, 0.034);
            for (x, wide, color) in
                [(-1.0, 0.56, Tone::Deep), (-0.44, 0.9, Tone::Sea), (0.46, 0.54, Tone::Shallow)]
            {
                p.area(&Pen::block(x, -0.28, wide, 0.56), color);
            }
            for y in [-0.28, 0.28] {
                p.line(&way(&[(-1.0, y), (1.0, y)]), INK, Tone::Ink);
            }
            for i in 0..6 {
                let x = -0.5 + i as f32 * 0.22;
                p.line(&way(&[(x, 0.28), (x, 0.42)]), 0.022, Tone::Ink);
                p.line(&way(&[(x, -0.28), (x, -0.42)]), 0.022, Tone::Ink);
            }
            gates(&mut p, -0.36);
            gates(&mut p, 0.46);
            froth(&mut p, 0.58, 0.0, 0.14, 0.06);
            boat(&mut p, pos2(0.0, 0.05), 0.25, None);
            ripple(&mut p, -0.78, 0.0, 0.24, Tone::Foam);
            ripple(&mut p, 0.84, 0.06, 0.2, Tone::Foam);
            p.house(pos2(0.02, -0.48), 0.36, Tone::Roof);
        }
        // A ford: the road goes through the water, and stones lead over it.
        8 => {
            let road = |p: &mut Pen, points: &[(f32, f32)]| p.shape(&way(points), Tone::Dune, 0.034);
            road(&mut p, &[(-0.02, -0.8), (0.28, -0.8), (0.3, -0.1), (-0.16, -0.1)]);
            road(&mut p, &[(-0.24, 0.1), (0.36, 0.1), (0.5, 0.86), (-0.32, 0.86)]);
            streams(
                &mut p,
                &[&[
                    (-1.0, -0.12, 0.34),
                    (-0.5, 0.04, 0.36),
                    (0.06, 0.0, 0.44),
                    (0.5, -0.04, 0.38),
                    (1.0, 0.1, 0.36),
                ]],
                Tone::Sea,
            );
            p.area(&way(&[(-0.18, -0.19), (0.3, -0.19), (0.37, 0.19), (-0.26, 0.19)]), Tone::Shallow);
            for x in [-0.06, 0.14] {
                p.line(&way(&[(x + 0.05, -0.76), (x, -0.24)]), 0.03, Tone::DarkEarth);
                p.line(&way(&[(x, 0.24), (x + 0.02 + x * 0.5, 0.82)]), 0.03, Tone::DarkEarth);
            }
            for (x, y) in [(0.46, -0.18), (0.5, -0.02), (0.48, 0.14)] {
                p.stone(pos2(x, y), 0.085, Tone::Rock);
            }
            ripple(&mut p, 0.04, 0.0, 0.3, Tone::Foam);
            ripple(&mut p, -0.68, 0.0, 0.26, Tone::Foam);
            ripple(&mut p, 0.8, 0.06, 0.2, Tone::Foam);
            p.leafy(pos2(-0.48, -0.2), 0.5, Tone::Leaf);
            p.tuft(pos2(-0.6, 0.42), 0.14, Tone::DarkLeaf);
            p.tuft(pos2(0.72, 0.46), 0.14, Tone::DarkLeaf);
        }
        // A mill at the river.
        _ => {
            p.area(
                &closed(&[(-1.0, 0.1), (-0.5, -0.12), (0.6, -0.12), (1.0, 0.1), (0.5, 0.2), (-0.5, 0.2)]),
                Tone::Meadow,
            );
            p.house(pos2(-0.5, 0.06), 0.94, Tone::Roof);
            p.leafy(pos2(-0.76, 0.1), 0.62, Tone::Leaf);
            streams(
                &mut p,
                &[&[
                    (-1.0, 0.24, 0.26),
                    (-0.5, 0.3, 0.28),
                    (0.1, 0.27, 0.3),
                    (0.6, 0.34, 0.3),
                    (1.0, 0.28, 0.32),
                ]],
                Tone::Sea,
            );
            wheel(&mut p, pos2(0.58, -0.04), 0.34);
            p.area(&closed(&[(0.14, 0.32), (0.56, 0.27), (0.92, 0.3), (0.9, 0.38), (0.2, 0.38)]), Tone::Sea);
            froth(&mut p, 0.58, 0.3, 0.5, 0.07);
            ripple(&mut p, -0.6, 0.3, 0.3, Tone::Foam);
            ripple(&mut p, -0.1, 0.34, 0.26, Tone::Foam);
        }
    }
    p.done()
}
