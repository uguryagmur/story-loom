//! More of what old peoples have left behind.

use super::pen::Pen;
use super::temple_props::*;
use crate::theme::Tone;

pub fn draw(p: &mut Pen, n: usize) {
    match n {
        // An aqueduct that ends in the air.
        8 => {
            ground(p, 0.0, 0.0, (1.5, 0.08), Tone::Meadow);
            let low = [
                (-1.4, 0.0),
                (-1.4, 0.92),
                (1.02, 0.92),
                (1.08, 0.7),
                (1.24, 0.6),
                (1.18, 0.4),
                (1.3, 0.2),
                (1.3, 0.0),
            ];
            let holes = [-1.0, -0.36, 0.28, 0.92].map(|x| (x, 0.44, 0.76, false));
            opened(p, &low, 0.0, &holes[..], Tone::Rock, INK);
            slab(p, -0.18, 0.9, 2.5, 0.07, Tone::Wall, FINE);
            let high = [
                (-1.4, 0.97),
                (-1.4, 1.48),
                (0.36, 1.48),
                (0.4, 1.34),
                (0.52, 1.3),
                (0.56, 1.1),
                (0.66, 0.97),
            ];
            let holes = [-1.24, -0.92, -0.6, -0.28, 0.04, 0.36].map(|x| (x, 0.21, 0.37, false));
            opened(p, &high, 0.97, &holes[..], Tone::Rock, INK * 0.8);
            slab(p, -0.52, 1.46, 1.84, 0.1, Tone::Wall, FINE);
            // Water still falls from its end.
            bow(p, &[(0.36, 1.52), (0.52, 1.46), (0.6, 1.2), (0.62, 0.98)], 0.05, Tone::Sea);
            bricks(p, &[(-0.68, 0.5), (-0.04, 0.3), (0.6, 0.56), (-0.68, 0.16)], 0.05, Tone::Soft);
            puffs(p, &[(0.6, 0.84, 0.1), (0.62, 0.68, 0.1), (0.56, 0.54, 0.07)], Tone::DarkLeaf, FINE);
            stones(p, &[(1.06, 0.0, 0.11), (1.4, 0.0, 0.09), (0.9, -0.02, 0.07)], Tone::Rock);
        }
        // An amphitheatre, high at one side and broken at the other.
        9 => {
            // The inner side with its rows of seats.
            soft(
                p,
                &[
                    (-1.2, 0.96),
                    (-0.9, 1.3),
                    (-0.3, 1.5),
                    (0.4, 1.44),
                    (0.96, 1.16),
                    (1.2, 0.78),
                    (0.8, 0.5),
                    (-0.8, 0.5),
                ],
                Tone::DarkRock,
                INK,
            );
            for (r, y) in [(0.96, 1.14), (0.84, 1.0)] {
                bow(
                    p,
                    &[
                        (-r, y - 0.14),
                        (-r * 0.5, y + 0.1),
                        (0.0, y + 0.18),
                        (r * 0.5, y + 0.08),
                        (r, y - 0.18),
                    ],
                    FINE,
                    Tone::Wall,
                );
            }
            // The front: three storeys on a curve, fewer and fewer to the right.
            let base = |x: f32| 0.24 * (x / 1.24).powi(2);
            let round = |from: f32, to: f32, up: f32| {
                (0..=10).map(move |i| from + (to - from) * i as f32 / 10.0).map(move |x| (x, base(x) + up))
            };
            let broken =
                [(0.5, 0.9), (0.56, 0.72), (0.72, 0.76), (0.8, 0.62), (1.0, 0.66), (1.08, 0.5), (1.24, 0.56)];
            let edge: Vec<Spot> = round(-1.24, 0.12, 1.14)
                .chain([(0.16, 1.0), (0.3, 0.98), (0.36, 0.82)])
                .chain(broken)
                .chain(round(1.24, -1.24, 0.0))
                .collect();
            p.under(&way(&edge), Tone::Wall);
            p.area(&way(&[&broken[3..], &round(1.24, 0.66, 0.0).collect::<Vec<_>>()].concat()), Tone::Rock);
            for (row, last) in [(0, 9), (1, 6), (2, 4)] {
                for k in 0..last {
                    let a = -1.28 + k as f32 * 0.32;
                    let (x, w) = (a.sin() * 1.2, 0.05 + 0.15 * a.cos());
                    arch(p, x, base(x) + 0.07 + row as f32 * 0.36, w, 0.25, Tone::Ink);
                }
                let to = [1.2, 0.5, 0.12][row];
                stroke(p, &round(-1.22, to, 0.36 + row as f32 * 0.36).collect::<Vec<_>>(), FINE, Tone::Ink);
            }
            p.ring(&way(&edge), INK, Tone::Ink);
            stones(p, &[(1.12, 0.06, 0.12), (1.3, 0.16, 0.09), (0.9, 0.0, 0.08)], Tone::Wall);
        }
        // Great heads of stone that look over an island.
        10 => {
            soft(
                p,
                &[
                    (-1.4, 0.0),
                    (-1.1, 0.16),
                    (0.0, 0.24),
                    (1.1, 0.16),
                    (1.4, 0.0),
                    (0.8, -0.14),
                    (-0.8, -0.14),
                ],
                Tone::Meadow,
                FINE,
            );
            for (x, y, s, hat) in
                [(-0.84, 0.12, 0.94, false), (0.86, 0.1, 0.86, false), (0.0, 0.02, 1.24, true)]
            {
                let q = |a: f32, b: f32| (x + a * s, y + b * s);
                let edge = [
                    q(-0.34, 0.0),
                    q(0.34, 0.0),
                    q(0.24, 0.24),
                    q(0.3, 0.36),
                    q(0.27, 0.9),
                    q(0.24, 1.14),
                    q(-0.24, 1.14),
                    q(-0.27, 0.9),
                    q(-0.3, 0.36),
                    q(-0.24, 0.24),
                ];
                lit(
                    p,
                    &edge,
                    &[
                        q(0.16, 0.0),
                        q(0.34, 0.0),
                        q(0.24, 0.24),
                        q(0.3, 0.36),
                        q(0.27, 0.9),
                        q(0.24, 1.14),
                        q(0.17, 1.14),
                        q(0.2, 0.5),
                    ],
                    Tone::Rock,
                    INK,
                );
                for a in [-1.0, 1.0] {
                    poly(
                        p,
                        &[q(a * 0.28, 0.5), q(a * 0.35, 0.52), q(a * 0.34, 0.88), q(a * 0.27, 0.88)],
                        Tone::Rock,
                        FINE,
                    );
                    flat(
                        p,
                        &[q(a * 0.05, 0.86), q(a * 0.23, 0.84), q(a * 0.2, 0.7), q(a * 0.08, 0.74)],
                        Tone::Ink,
                    );
                }
                flat(p, &[q(-0.25, 0.86), q(0.25, 0.86), q(0.25, 0.94), q(-0.25, 0.94)], Tone::DarkRock);
                poly(
                    p,
                    &[q(-0.05, 0.9), q(0.05, 0.9), q(0.1, 0.5), q(0.0, 0.46), q(-0.1, 0.5)],
                    Tone::Rock,
                    FINE,
                );
                stroke(p, &[q(-0.14, 0.36), q(0.0, 0.38), q(0.14, 0.36)], 0.05 * s, Tone::Ink);
                stroke(p, &[q(-0.17, 0.25), q(0.0, 0.22), q(0.17, 0.25)], FINE, Tone::DarkRock);
                if hat {
                    wall(p, x, y + 1.14 * s, 0.62 * s, 0.22 * s, Tone::Roof, INK);
                    slab(p, x, y + 1.36 * s, 0.26 * s, 0.08 * s, Tone::Roof, FINE);
                }
            }
            tufts(p, &[(-1.18, 0.06), (-0.44, 0.06), (0.46, 0.06), (1.22, 0.04)], 0.13, Tone::DarkLeaf);
        }
        // Totem poles: a bird over a bear over a frog.
        11 => {
            ground(p, 0.0, 0.0, (1.1, 0.1), Tone::Meadow);
            for s in [-1.0, 1.0] {
                // The smaller ones at the sides.
                let x = s * 0.78;
                wall(p, x, 0.0, 0.36, 1.26, Tone::Wood, INK);
                let colors = if s < 0.0 { [Tone::Deep, Tone::Roof] } else { [Tone::Gold, Tone::DarkLeaf] };
                face(p, x, 0.12, 0.42, colors[0], s < 0.0);
                face(p, x, 0.68, 0.42, colors[1], s > 0.0);
                poly(
                    p,
                    &[
                        (x - 0.22, 1.26),
                        (x + 0.22, 1.26),
                        (x + 0.3, 1.52),
                        (x + 0.08, 1.4),
                        (x, 1.56),
                        (x - 0.08, 1.4),
                        (x - 0.3, 1.52),
                    ],
                    colors[0],
                    FINE,
                );
            }
            for s in [-1.0, 1.0] {
                let wing = [
                    (s * 0.2, 1.8),
                    (s * 1.16, 2.02),
                    (s * 1.12, 1.84),
                    (s * 1.0, 1.78),
                    (s * 0.94, 1.64),
                    (s * 0.78, 1.64),
                    (s * 0.7, 1.52),
                    (s * 0.2, 1.48),
                ];
                poly(p, &wing, Tone::Deep, INK);
                stroke(p, &[(s * 0.26, 1.72), (s * 0.94, 1.86)], 0.05, Tone::Snow);
                stroke(p, &[(s * 0.26, 1.6), (s * 0.78, 1.72)], 0.05, Tone::Roof);
            }
            wall(p, 0.0, 0.0, 0.5, 1.98, Tone::Wood, INK);
            face(p, 0.0, 0.1, 0.58, Tone::DarkLeaf, false);
            face(p, 0.0, 0.76, 0.58, Tone::Roof, true);
            // The head of the eagle.
            soft(
                p,
                &[(-0.3, 1.44), (0.3, 1.44), (0.34, 1.86), (0.2, 2.16), (-0.2, 2.16), (-0.34, 1.86)],
                Tone::Snow,
                INK,
            );
            for x in [-0.14, 0.14] {
                disc(p, x, 1.94, (0.07, 0.07), Tone::Gold, FINE);
                dot(p, x, 1.94, 0.03, Tone::Ink);
            }
            poly(p, &[(-0.1, 1.86), (0.1, 1.86), (0.06, 1.66), (0.0, 1.56), (-0.06, 1.66)], Tone::Gold, FINE);
            tufts(p, &[(-1.02, -0.02), (-0.4, -0.04), (0.42, -0.04), (1.04, -0.02)], 0.12, Tone::DarkLeaf);
        }
        // An arch for an old victory.
        12 => {
            slab(p, 0.0, -0.08, 2.4, 0.1, Tone::Rock, FINE);
            let top = [(-1.04, 0.0), (-1.04, 1.28), (1.04, 1.28), (1.04, 0.0)];
            opened(
                p,
                &top,
                0.0,
                &[(-0.68, 0.32, 0.68, false), (0.0, 0.56, 1.06, false), (0.68, 0.32, 0.68, false)],
                Tone::Wall,
                INK,
            );
            for x in [-0.68, 0.68] {
                disc(p, x, 0.98, (0.12, 0.12), Tone::Rock, FINE);
                dot(p, x, 0.98, 0.05, Tone::DarkRock);
            }
            for x in [-0.94, -0.4, 0.4, 0.94] {
                column(p, x, 0.0, 0.12, 1.22, Tone::Wall);
            }
            slab(p, 0.0, 1.24, 2.3, 0.14, Tone::Wall, INK);
            let attic = [
                (-1.0, 1.38),
                (1.0, 1.38),
                (1.0, 1.52),
                (0.86, 1.56),
                (0.8, 1.74),
                (0.62, 1.7),
                (0.52, 1.84),
                (-1.0, 1.84),
            ];
            lit(
                p,
                &attic,
                &[(0.7, 1.38), (1.0, 1.38), (1.0, 1.52), (0.86, 1.56), (0.8, 1.74), (0.7, 1.72)],
                Tone::Wall,
                INK,
            );
            slab(p, -0.1, 1.46, 0.9, 0.26, Tone::Rock, FINE);
            // Warriors in the relief.
            for i in 0..5 {
                let x = -0.44 + i as f32 * 0.17;
                dot(p, x, 1.65, 0.035, Tone::Soft);
                patch(p, x, 1.49, 0.07, 0.12, Tone::Soft);
            }
            stroke(p, &[(0.3, 1.24), (0.22, 1.16), (0.3, 1.06), (0.24, 0.98)], FINE, Tone::Ink);
            puffs(p, &[(0.94, 1.5, 0.11), (1.02, 1.32, 0.11), (1.04, 1.14, 0.08)], Tone::DarkLeaf, FINE);
            tufts(p, &[(-0.66, 1.84), (-0.2, 1.84)], 0.11, Tone::DarkLeaf);
            stones(p, &[(1.2, -0.02, 0.1)], Tone::Wall);
        }
        // An excavation with a mosaic, a column and those who brush them free.
        13 => {
            for s in [-1.0, 1.0] {
                stroke(p, &[(-0.92 + s * 0.42, 0.6), (-0.92 + s * 0.42, 1.22)], 0.05, Tone::Wood);
            }
            poly(p, &[(-1.5, 1.14), (-0.34, 1.14), (-0.54, 1.48), (-1.3, 1.48)], Tone::Snow, INK);
            slab(p, -0.92, 0.66, 0.54, 0.1, Tone::Wood, FINE);
            poly(p, &[(-1.56, -0.12), (1.5, -0.12), (1.34, 0.72), (-1.36, 0.72)], Tone::Dune, INK);
            // The pit, its far side in layers.
            poly(p, &[(-1.18, 0.04), (1.1, 0.04), (0.98, 0.58), (-1.02, 0.58)], Tone::Earth, INK);
            for (y, color) in [(0.4, Tone::DarkEarth), (0.5, Tone::Autumn)] {
                patch(p, -0.02, y, 1.98, 0.05, color);
            }
            poly(p, &[(-1.18, 0.04), (1.1, 0.04), (1.02, 0.34), (-1.08, 0.34)], Tone::Sand, FINE);
            for i in 0..5 {
                for k in 0..3 {
                    let color = if (i + k) % 2 == 0 { Tone::Deep } else { Tone::Wall };
                    let (x, y) = (-0.52 + i as f32 * 0.15 - k as f32 * 0.02, 0.08 + k as f32 * 0.08);
                    poly(
                        p,
                        &[(x, y), (x + 0.15, y), (x + 0.17, y + 0.08), (x + 0.02, y + 0.08)],
                        color,
                        FINE * 0.5,
                    );
                }
            }
            column(p, 0.64, 0.14, 0.2, 0.84, Tone::Wall);
            column(p, 0.96, 0.18, 0.18, 0.4, Tone::Wall);
            round(
                p,
                0.38,
                0.1,
                (0.22, 0.34),
                &[(0.3, 0.0), (1.0, 0.5), (0.4, 0.82), (0.6, 1.0)],
                Tone::Roof,
                FINE,
            );
            for x in [-1.0, -0.84] {
                stroke(p, &[(x, 0.08), (x + 0.02, 0.78)], 0.045, Tone::Wood);
            }
            for k in 0..5 {
                let y = 0.16 + k as f32 * 0.12;
                stroke(p, &[(-1.0, y), (-0.82, y)], 0.035, Tone::Wood);
            }
            // One kneels with a brush, one digs.
            poly(
                p,
                &[(-0.78, 0.1), (-0.42, 0.1), (-0.5, 0.3), (-0.52, 0.46), (-0.74, 0.44)],
                Tone::Lava,
                FINE,
            );
            beam(p, &[(-0.56, 0.38), (-0.36, 0.24)], 0.05, Tone::Lava);
            disc(p, -0.57, 0.54, (0.085, 0.09), Tone::Skin, FINE);
            poly(p, &[(-0.74, 0.58), (-0.4, 0.58), (-0.49, 0.68), (-0.65, 0.68)], Tone::Sand, FINE);
            figure(p, 0.1, 0.62, 0.62, Tone::Blue);
            poly(p, &[(-0.08, 1.18), (0.28, 1.18), (0.18, 1.3), (0.02, 1.3)], Tone::Sand, FINE);
            shovel(p, (0.34, 0.62), (0.28, 1.16), 0.2);
            lit(
                p,
                &[(0.96, 0.62), (1.46, 0.56), (1.34, 0.76), (1.22, 0.86), (1.1, 0.78)],
                &[(1.28, 0.58), (1.46, 0.56), (1.34, 0.76), (1.22, 0.86)],
                Tone::Earth,
                FINE,
            );
        }
        // A city that the dunes have buried.
        14 => {
            lit(
                p,
                &[(-1.1, 0.0), (-0.66, 0.0), (-0.8, 1.14), (-0.92, 1.06), (-1.0, 1.2), (-1.2, 1.12)],
                &[(-0.82, 0.0), (-0.66, 0.0), (-0.8, 1.14), (-0.92, 1.06)],
                Tone::Wall,
                INK,
            );
            arch(p, -1.0, 0.72, 0.13, 0.26, Tone::Ink);
            wall(p, 0.0, 0.1, 0.94, 0.72, Tone::Wall, INK);
            round(p, 0.0, 0.82, (0.9, 0.6), &DOME, Tone::Deep, INK);
            // The hole in the dome.
            poly(
                p,
                &[(-0.2, 1.02), (0.02, 0.96), (0.1, 1.14), (-0.04, 1.3), (-0.12, 1.2), (-0.24, 1.2)],
                Tone::Ink,
                FINE,
            );
            stroke(p, &[(0.0, 1.42), (0.04, 1.62)], 0.045, Tone::Ink);
            for x in [-0.28, 0.0, 0.28] {
                arch(p, x, 0.4, 0.14, 0.32, Tone::Ink);
            }
            // A minaret-like tower that leans.
            let q = |a: f32, b: f32| (0.92 + a + b * 0.16, 0.1 + b);
            lit(
                p,
                &[q(-0.14, 0.0), q(0.14, 0.0), q(0.12, 1.3), q(-0.12, 1.3)],
                &[q(0.03, 0.0), q(0.14, 0.0), q(0.12, 1.3), q(0.03, 1.3)],
                Tone::Wall,
                INK,
            );
            poly(p, &[q(-0.2, 1.3), q(0.2, 1.26), q(0.2, 1.38), q(-0.2, 1.42)], Tone::Rock, FINE);
            poly(p, &[q(-0.15, 1.4), q(0.15, 1.38), q(0.03, 1.76)], Tone::Roof, INK);
            arch(p, 1.06, 0.86, 0.1, 0.24, Tone::Ink);
            column(p, 0.6, 0.1, 0.13, 0.6, Tone::Wall);
            column(p, -0.56, 0.1, 0.13, 0.46, Tone::Wall);
            for (edge, color) in [
                (
                    [(-1.5, 0.2), (-1.0, 0.6), (-0.5, 0.36), (0.0, 0.3), (0.6, 0.5), (1.1, 0.5), (1.5, 0.16)],
                    Tone::Dune,
                ),
                (
                    [
                        (-1.5, 0.02),
                        (-1.1, 0.16),
                        (-0.5, 0.34),
                        (-0.1, 0.44),
                        (0.3, 0.22),
                        (0.9, 0.12),
                        (1.5, 0.0),
                    ],
                    Tone::Sand,
                ),
            ] {
                let top = Pen::smooth(&way(&edge));
                let low = way(&[(1.5, -0.1), (1.0, -0.16), (-1.0, -0.16), (-1.5, -0.1)]);
                p.area(&[top.clone(), low].concat(), color);
                p.line(&top, FINE * 1.4, Tone::Ink);
            }
            for (x, y) in [(-0.9, 0.0), (0.0, 0.1), (0.8, -0.04)] {
                bow(p, &[(x - 0.24, y), (x, y + 0.05), (x + 0.24, y)], FINE, Tone::Dune);
            }
        }
        // A rune stone with its serpent.
        _ => {
            p.part = 0.5;
            ground(p, 0.0, 0.0, (0.94, 0.12), Tone::Meadow);
            let edge = [
                (-0.58, 0.0),
                (0.6, 0.0),
                (0.66, 0.6),
                (0.56, 1.24),
                (0.3, 1.62),
                (-0.1, 1.7),
                (-0.44, 1.5),
                (-0.62, 1.0),
                (-0.66, 0.5),
            ];
            let shadow = [
                (0.42, 0.0),
                (0.6, 0.0),
                (0.66, 0.6),
                (0.56, 1.24),
                (0.3, 1.62),
                (0.1, 1.67),
                (0.4, 1.2),
                (0.5, 0.6),
            ];
            lit(p, &edge, &shadow, Tone::Rock, INK);
            let snake = [
                (-0.1, 0.5),
                (-0.36, 0.3),
                (-0.48, 0.6),
                (-0.44, 1.06),
                (-0.24, 1.4),
                (0.06, 1.48),
                (0.34, 1.24),
                (0.42, 0.8),
                (0.38, 0.34),
                (0.12, 0.34),
                (-0.02, 0.62),
                (0.16, 0.84),
            ];
            bow(p, &snake, 0.17, Tone::Ink);
            bow(p, &snake, 0.11, Tone::Roof);
            // The scales on its back.
            let back = Pen::smooth(&way(&snake));
            for w in back.windows(2).skip(3).step_by(3) {
                let side = (w[1] - w[0]).normalized().rot90() * 0.04;
                p.line(&[w[0] - side, w[0] + side], FINE * 0.8, Tone::Ink);
            }
            soft(
                p,
                &[(0.08, 0.84), (0.16, 0.76), (0.28, 0.84), (0.34, 1.0), (0.24, 0.98), (0.14, 0.94)],
                Tone::Roof,
                FINE,
            );
            dot(p, 0.22, 0.89, 0.024, Tone::Snow);
            // A wheel of the sun in the middle.
            let (x, y) = (-0.1, 1.0);
            p.ring(&Pen::oval(at(x, y), eframe::egui::Vec2::splat(0.18)), 0.04, Tone::Ink);
            stroke(p, &[(x - 0.18, y), (x + 0.18, y)], 0.035, Tone::Ink);
            stroke(p, &[(x, y - 0.18), (x, y + 0.18)], 0.035, Tone::Ink);
            puffs(p, &[(-0.58, 0.08, 0.12), (-0.66, 0.24, 0.08), (-0.44, 0.04, 0.08)], Tone::DarkLeaf, FINE);
            tufts(p, &[(-0.24, -0.02), (0.26, -0.03), (0.7, 0.0)], 0.15, Tone::DarkLeaf);
            p.stone(at(0.72, 0.0), 0.1, Tone::Rock);
        }
    }
}

/// A carved face on a pole, with teeth or a wide mouth.
fn face(p: &mut Pen, x: f32, y: f32, s: f32, color: Tone, teeth: bool) {
    let q = |a: f32, b: f32| (x + a * s, y + b * s);
    for side in [-1.0, 1.0] {
        poly(
            p,
            &[q(side * 0.26, 0.9), q(side * 0.5, 0.84), q(side * 0.48, 1.08), q(side * 0.32, 1.1)],
            color,
            FINE,
        );
    }
    slab(p, x, y, s * 1.02, s * 0.98, color, FINE * 1.3);
    for side in [-1.0, 1.0] {
        disc(p, x + side * 0.24 * s, y + 0.66 * s, (0.15 * s, 0.12 * s), Tone::Snow, FINE);
        dot(p, x + side * 0.22 * s, y + 0.66 * s, 0.06 * s, Tone::Ink);
    }
    slab(p, x, y + 0.14 * s, 0.74 * s, 0.24 * s, if teeth { Tone::Snow } else { Tone::Lava }, FINE);
    if teeth {
        for k in [-0.18, 0.0, 0.18] {
            stroke(p, &[q(k, 0.14), q(k, 0.38)], FINE, Tone::Ink);
        }
    }
    poly(p, &[q(-0.07, 0.64), q(0.07, 0.64), q(0.13, 0.46), q(-0.13, 0.46)], Tone::Gold, FINE * 0.7);
}
