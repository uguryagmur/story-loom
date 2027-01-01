//! What people dig out of the ground, and how.

use super::mine_more;
use super::pen::{Art, Pen};
use super::temple_props::*;
use crate::theme::Tone;

pub fn mine(n: usize) -> Art {
    let mut p = Pen::new(194, n);
    match n {
        // The entrance of a mine in a green hill.
        0 => {
            let hill = [
                (-1.3, 0.0),
                (-1.16, 0.5),
                (-0.8, 0.96),
                (-0.3, 1.34),
                (0.2, 1.42),
                (0.7, 1.16),
                (1.1, 0.66),
                (1.3, 0.0),
            ];
            let top = Pen::smooth(&way(&hill));
            p.under(&top, Tone::Leaf);
            p.area(&[&top[28..], &way(&[(0.8, 0.0), (0.66, 0.7)])[..]].concat(), Tone::DarkLeaf);
            p.ring(&top, INK, Tone::Ink);
            soft(
                &mut p,
                &[(-0.8, 0.0), (0.8, 0.0), (0.74, 0.6), (0.44, 1.06), (-0.4, 1.06), (-0.74, 0.6)],
                Tone::DarkRock,
                FINE,
            );
            portal(&mut p, 0.0, 0.0, 0.86, 0.84);
            // A lantern under the lintel.
            stroke(&mut p, &[(0.2, 0.8), (0.2, 0.66)], FINE, Tone::Wall);
            slab(&mut p, 0.2, 0.5, 0.13, 0.17, Tone::Gold, FINE);
            rails(&mut p, 0.0, 0.1, 0.17, 0.34);
            stones(
                &mut p,
                &[(-0.7, 0.04, 0.16), (-0.94, -0.02, 0.11), (0.74, 0.02, 0.17), (0.98, -0.04, 0.1)],
                Tone::Rock,
            );
            p.conifer(at(-0.84, 0.86), 0.74, Tone::DarkLeaf, false);
            p.conifer(at(0.66, 1.12), 0.62, Tone::DarkLeaf, false);
            tufts(&mut p, &[(-1.0, 0.4), (0.98, 0.42), (0.0, 1.2)], 0.12, Tone::Pine);
        }
        // A cart full of ore on its rails.
        1 => {
            p.part = 0.5;
            for i in 0..6 {
                slab(&mut p, -1.0 + i as f32 * 0.4, -0.16, 0.2, 0.1, Tone::DarkEarth, FINE);
            }
            slab(&mut p, 0.0, -0.06, 2.4, 0.06, Tone::Iron, FINE);
            for (x, y, r, color) in [
                (-0.5, 1.12, 0.22, Tone::DarkRock),
                (0.5, 1.12, 0.23, Tone::Rock),
                (-0.18, 1.26, 0.25, Tone::Rock),
                (0.2, 1.26, 0.22, Tone::Gold),
                (-0.34, 1.08, 0.16, Tone::Gold),
                (0.02, 1.08, 0.2, Tone::DarkRock),
            ] {
                p.stone(at(x, y), r, color);
            }
            lit(
                &mut p,
                &[(-0.92, 1.04), (0.92, 1.04), (0.66, 0.28), (-0.66, 0.28)],
                &[(0.52, 1.04), (0.92, 1.04), (0.66, 0.28), (0.4, 0.28)],
                Tone::Earth,
                INK,
            );
            for y in [0.53, 0.78] {
                let w = 0.66 + (y - 0.28) * 0.34;
                stroke(&mut p, &[(-w, y), (w, y)], FINE, Tone::Ink);
            }
            for (a, b) in [(-0.9, -0.65), (0.0, 0.0), (0.9, 0.65)] {
                beam(&mut p, &[(a, 1.02), (b, 0.3)], 0.09, Tone::Iron);
                for t in [0.16, 0.84] {
                    dot(&mut p, a + (b - a) * t, 1.02 - 0.72 * t, 0.024, Tone::Ink);
                }
            }
            slab(&mut p, 0.0, 1.0, 1.96, 0.11, Tone::Iron, INK);
            slab(&mut p, 0.0, 0.22, 1.5, 0.1, Tone::Coal, FINE);
            for x in [-0.44, 0.44] {
                wheel(&mut p, x, 0.2, 0.18, Tone::Iron);
            }
            stones(&mut p, &[(1.1, 0.04, 0.1)], Tone::Gold);
        }
        // A mountain full of gold.
        2 => {
            let edge = [
                (-1.3, 0.0),
                (1.3, 0.0),
                (1.08, 0.5),
                (0.8, 0.84),
                (0.66, 1.3),
                (0.36, 1.44),
                (0.1, 1.86),
                (-0.24, 1.6),
                (-0.5, 1.18),
                (-0.8, 1.0),
                (-1.02, 0.46),
            ];
            let shadow = [
                (0.6, 0.0),
                (1.3, 0.0),
                (1.08, 0.5),
                (0.8, 0.84),
                (0.66, 1.3),
                (0.36, 1.44),
                (0.1, 1.86),
                (0.16, 1.3),
                (0.44, 0.9),
            ];
            lit(&mut p, &edge, &shadow, Tone::Rock, INK);
            for vein in [
                &[(0.1, 1.72), (-0.06, 1.46), (0.06, 1.24), (-0.1, 1.04)][..],
                &[(-0.06, 1.46), (-0.26, 1.28), (-0.3, 1.08)],
                &[(-0.96, 0.44), (-0.78, 0.6), (-0.72, 0.84)],
                &[(0.84, 0.2), (0.74, 0.46), (0.9, 0.62)],
                &[(0.42, 1.34), (0.42, 1.12), (0.58, 0.92)],
            ] {
                stroke(&mut p, vein, 0.12, Tone::Ink);
                stroke(&mut p, vein, 0.07, Tone::Gold);
            }
            portal(&mut p, -0.16, 0.0, 0.72, 0.76);
            for (x, y, r) in [(-0.3, 0.1, 0.12), (-0.02, 0.08, 0.1), (-0.16, 0.16, 0.12)] {
                p.stone(at(x, y), r, Tone::Gold);
            }
            cart(&mut p, 0.74, -0.14, 0.72, Tone::Gold);
            stones(&mut p, &[(0.26, -0.04, 0.09), (-0.72, -0.02, 0.12), (-0.9, -0.06, 0.08)], Tone::Gold);
            pick(&mut p, (-1.0, -0.06), (-0.8, 0.5), 0.44);
        }
        // A silver mine cut open: shafts, ladders, galleries.
        3 => {
            lit(
                &mut p,
                &[(-1.3, -1.3), (1.3, -1.3), (1.3, 0.0), (-1.3, 0.0)],
                &[(1.08, -1.3), (1.3, -1.3), (1.3, 0.0), (1.14, 0.0)],
                Tone::DarkEarth,
                INK,
            );
            patch(&mut p, 0.0, -0.1, 2.6, 0.12, Tone::Leaf);
            stroke(&mut p, &[(-1.3, 0.02), (1.3, 0.02)], INK, Tone::Ink);
            // The veins.
            for vein in [
                &[(-1.24, -0.7), (-0.86, -0.64), (-0.62, -0.76), (-0.36, -0.68)][..],
                &[(0.2, -0.64), (0.5, -0.74), (0.84, -0.66), (1.2, -0.76)],
                &[(-0.1, -1.22), (0.3, -1.18), (0.7, -1.24), (1.16, -1.16)],
                &[(0.5, -0.2), (0.8, -0.16), (1.2, -0.22)],
            ] {
                stroke(&mut p, vein, 0.11, Tone::Ink);
                stroke(&mut p, vein, 0.065, Tone::Ice);
            }
            for (x, y, w, h) in
                [(-0.1, -1.1, 0.26, 1.16), (-0.36, -0.56, 1.5, 0.38), (0.36, -1.12, 1.36, 0.38)]
            {
                patch(&mut p, x, y, w + 2.0 * FINE, h + 2.0 * FINE, Tone::Ink);
            }
            for (x, y, w, h) in
                [(-0.1, -1.07, 0.22, 1.1), (-0.36, -0.53, 1.46, 0.36), (0.36, -1.09, 1.32, 0.36)]
            {
                patch(&mut p, x, y, w, h, Tone::Sand);
            }
            for x in [-0.17, -0.03] {
                stroke(&mut p, &[(x, -1.08), (x, 0.2)], 0.04, Tone::Ink);
            }
            for k in 0..10 {
                let y = -1.0 + k as f32 * 0.12;
                stroke(&mut p, &[(-0.17, y), (-0.03, y)], 0.03, Tone::Ink);
            }
            for (x, y) in [(-0.94, -0.53), (-0.5, -0.53), (0.24, -0.53), (0.2, -1.09), (0.9, -1.09)] {
                stroke(&mut p, &[(x, y), (x, y + 0.36)], 0.05, Tone::Wood);
            }
            miner(&mut p, -0.74, -0.53, 0.3, -1.0, Tone::Deep);
            cart(&mut p, 0.58, -1.09, 0.36, Tone::Ice);
            miner(&mut p, 0.82, -1.09, 0.29, 1.0, Tone::Roof);
            // The house over the shaft.
            for s in [-1.0, 1.0] {
                beam(&mut p, &[(-0.1 + s * 0.32, 0.04), (-0.1 + s * 0.26, 0.46)], 0.07, Tone::Wood);
            }
            stroke(&mut p, &[(-0.1, 0.4), (-0.1, 0.06)], FINE, Tone::Ink);
            beam(&mut p, &[(-0.44, 0.32), (0.24, 0.32)], 0.1, Tone::Earth);
            gable(&mut p, -0.1, 0.46, 0.94, 0.36, Tone::Roof, INK);
            p.house(at(0.6, 0.04), 0.46, Tone::Earth);
            p.conifer(at(-0.92, 0.04), 0.66, Tone::DarkLeaf, false);
        }
        // A colliery: the winding tower, its engine house and the coal.
        4 => {
            smoke(&mut p, 0.84, 1.72, 0.7);
            turned(
                &mut p,
                0.84,
                0.5,
                (0.26, 1.2),
                &[(1.0, 0.0), (0.72, 0.92), (0.96, 0.92), (0.96, 1.0)],
                Tone::Roof,
                FINE,
            );
            slab(&mut p, 0.62, 0.0, 1.16, 0.62, Tone::Roof, INK);
            poly(&mut p, &[(-0.02, 0.6), (1.28, 0.6), (1.14, 0.9), (0.14, 0.9)], Tone::DarkRock, INK);
            for x in [0.34, 0.66, 0.98] {
                arch(&mut p, x, 0.16, 0.16, 0.32, Tone::Gold);
                stroke(&mut p, &[(x, 0.16), (x, 0.47)], FINE, Tone::Ink);
            }
            // The tower.
            stroke(&mut p, &[(-0.3, 1.7), (0.3, 0.8)], 0.06, Tone::Ink);
            for (way, width) in [
                ([(-0.56, 1.62), (0.14, 0.0)], 0.07),
                ([(-0.84, 0.0), (-0.68, 1.62)], 0.07),
                ([(-0.34, 0.0), (-0.42, 1.62)], 0.07),
            ] {
                beam(&mut p, &way, width, Tone::Iron);
            }
            for k in 0..4 {
                let y = k as f32 * 0.38 + 0.08;
                let (a, b) = (-0.83 + y * 0.1, -0.35 - y * 0.05);
                stroke(&mut p, &[(a, y), (b, y + 0.34), (a + 0.03, y + 0.34), (b, y)], FINE, Tone::Ink);
            }
            slab(&mut p, -0.5, 1.58, 0.72, 0.1, Tone::Iron, INK);
            wheel(&mut p, -0.48, 1.9, 0.27, Tone::Lava);
            soft(
                &mut p,
                &[(-1.5, 0.0), (-1.32, 0.3), (-1.08, 0.56), (-0.9, 0.42), (-0.66, 0.0), (-1.1, -0.04)],
                Tone::Coal,
                INK,
            );
            stones(
                &mut p,
                &[(-1.3, 0.06, 0.12), (-1.06, 0.1, 0.13), (-0.8, 0.04, 0.12), (-1.12, 0.32, 0.11)],
                Tone::Coal,
            );
            for (x, y) in [(-1.2, 0.2), (-1.0, 0.4), (-0.92, 0.24)] {
                stroke(&mut p, &[(x, y), (x + 0.07, y + 0.05)], 0.03, Tone::Smoke);
            }
            stroke(&mut p, &[(-1.5, -0.03), (1.36, -0.03)], INK, Tone::Ink);
        }
        // A cave of gems.
        5 => {
            let edge = [
                (-1.3, 0.0),
                (1.3, 0.0),
                (1.24, 0.56),
                (1.0, 0.94),
                (0.84, 1.3),
                (0.4, 1.56),
                (-0.2, 1.64),
                (-0.7, 1.4),
                (-0.96, 1.0),
                (-1.22, 0.62),
            ];
            lit(
                &mut p,
                &edge,
                &[
                    (0.9, 0.0),
                    (1.3, 0.0),
                    (1.24, 0.56),
                    (1.0, 0.94),
                    (0.84, 1.3),
                    (0.4, 1.56),
                    (0.66, 1.1),
                    (0.86, 0.6),
                ],
                Tone::DarkRock,
                INK,
            );
            soft(
                &mut p,
                &[
                    (-0.94, 0.02),
                    (0.94, 0.02),
                    (0.9, 0.56),
                    (0.6, 1.1),
                    (0.0, 1.3),
                    (-0.56, 1.12),
                    (-0.9, 0.6),
                ],
                Tone::Ink,
                FINE,
            );
            for (x, w, h, lean, color) in [
                (-0.3, 0.3, 0.84, -0.22, Tone::Purple),
                (0.34, 0.28, 0.76, 0.26, Tone::Deep),
                (0.02, 0.36, 1.08, 0.02, Tone::Ice),
                (-0.6, 0.22, 0.5, -0.4, Tone::Lava),
                (0.66, 0.22, 0.46, 0.4, Tone::Leaf),
                (-0.18, 0.24, 0.44, -0.16, Tone::Gold),
                (0.24, 0.24, 0.42, 0.14, Tone::Lava),
            ] {
                crystal(&mut p, x, 0.04, w, h, lean, color);
            }
            crystal(&mut p, 1.0, 0.86, 0.17, 0.36, 0.5, Tone::Purple);
            crystal(&mut p, -0.9, 1.04, 0.17, 0.36, -0.5, Tone::Deep);
            crystal(&mut p, -0.76, 1.24, 0.14, 0.26, -0.2, Tone::Ice);
            stones(
                &mut p,
                &[(-0.86, 0.02, 0.15), (0.88, 0.02, 0.16), (-0.5, -0.02, 0.09), (0.56, -0.02, 0.1)],
                Tone::Rock,
            );
            for (x, y) in [(-0.44, 1.0), (0.5, 1.02), (0.34, 1.14)] {
                flat(
                    &mut p,
                    &[
                        (x, y - 0.07),
                        (x + 0.02, y - 0.02),
                        (x + 0.07, y),
                        (x + 0.02, y + 0.02),
                        (x, y + 0.07),
                        (x - 0.02, y + 0.02),
                        (x - 0.07, y),
                        (x - 0.02, y - 0.02),
                    ],
                    Tone::Foam,
                );
            }
        }
        // A salt mine: white rock, blocks and sacks.
        6 => {
            let edge = [
                (-1.24, 0.0),
                (1.1, 0.0),
                (1.12, 0.64),
                (0.86, 0.74),
                (0.84, 1.16),
                (0.5, 1.24),
                (0.44, 1.54),
                (-0.3, 1.58),
                (-0.36, 1.3),
                (-0.8, 1.24),
                (-0.86, 0.8),
                (-1.2, 0.72),
            ];
            lit(
                &mut p,
                &edge,
                &[
                    (0.66, 0.0),
                    (1.1, 0.0),
                    (1.12, 0.64),
                    (0.86, 0.74),
                    (0.84, 1.16),
                    (0.5, 1.24),
                    (0.44, 1.54),
                    (0.24, 1.55),
                    (0.28, 1.1),
                    (0.62, 1.04),
                ],
                Tone::Snow,
                INK,
            );
            for w in [
                &[(-1.2, 0.72), (-0.5, 0.74)][..],
                &[(-0.8, 1.22), (-0.36, 1.3), (0.1, 1.24)],
                &[(-0.1, 1.4), (0.16, 1.4)],
                &[(-1.1, 0.36), (-0.7, 0.36)],
            ] {
                stroke(&mut p, w, FINE, Tone::Sea);
            }
            portal(&mut p, -0.1, 0.0, 0.76, 0.8);
            soft(
                &mut p,
                &[(-1.5, -0.1), (-1.4, 0.1), (-1.1, 0.44), (-0.86, 0.26), (-0.6, -0.08), (-1.1, -0.16)],
                Tone::Snow,
                INK,
            );
            bow(&mut p, &[(-1.06, 0.34), (-0.92, 0.14), (-0.78, 0.0)], FINE, Tone::Sea);
            shovel(&mut p, (-1.14, 0.18), (-1.3, 0.9), 0.24);
            for (x, y) in [(0.62, -0.14), (0.98, -0.14), (0.78, 0.15)] {
                // Blocks of salt.
                poly(
                    &mut p,
                    &[(x - 0.16, y + 0.28), (x + 0.16, y + 0.28), (x + 0.24, y + 0.35), (x - 0.08, y + 0.35)],
                    Tone::Snow,
                    FINE,
                );
                poly(
                    &mut p,
                    &[(x + 0.16, y), (x + 0.24, y + 0.07), (x + 0.24, y + 0.35), (x + 0.16, y + 0.28)],
                    Tone::Sea,
                    FINE,
                );
                slab(&mut p, x, y, 0.32, 0.28, Tone::Ice, FINE);
            }
            for x in [0.1, 0.36] {
                round(
                    &mut p,
                    x,
                    -0.16,
                    (0.28, 0.42),
                    &[(0.8, 0.0), (1.0, 0.3), (0.7, 0.66), (0.2, 0.8), (0.55, 1.0)],
                    Tone::Sand,
                    FINE,
                );
                stroke(&mut p, &[(x - 0.05, 0.17), (x + 0.05, 0.17)], 0.035, Tone::Ink);
            }
        }
        // An open pit, step by step into the depth.
        7 => {
            p.shape(&Pen::oval(at(0.0, 0.0), eframe::egui::vec2(1.4, 0.78)), Tone::Dune, INK);
            for (k, color) in [Tone::Sand, Tone::Autumn, Tone::Dune, Tone::Earth].into_iter().enumerate() {
                let t = k as f32;
                let (r, y) = (1.24 - t * 0.27, -0.03 - t * 0.065);
                // The steep side of a step, then its floor.
                disc(&mut p, 0.0, y, (r, r * 0.55), Tone::DarkEarth, FINE);
                disc(&mut p, 0.0, y - 0.075, (r - 0.07, (r - 0.07) * 0.5), color, FINE);
            }
            disc(&mut p, 0.0, -0.33, (0.27, 0.1), Tone::Sea, FINE);
            // The road that winds down.
            let road = [
                (1.3, 0.2),
                (0.96, 0.02),
                (0.84, -0.22),
                (0.44, -0.42),
                (-0.1, -0.46),
                (-0.5, -0.32),
                (-0.52, -0.16),
                (-0.28, -0.09),
            ];
            bow(&mut p, &road, 0.13, Tone::Ink);
            bow(&mut p, &road, 0.085, Tone::Wall);
            // A digger on the edge, and a truck on the road.
            let q = |a: f32, b: f32| (-0.7 + a, 0.42 + b);
            beam(&mut p, &[q(0.1, 0.24), q(0.42, 0.62), q(0.74, 0.3)], 0.075, Tone::Gold);
            poly(&mut p, &[q(0.62, 0.32), q(0.86, 0.3), q(0.84, 0.08), q(0.72, 0.12)], Tone::Iron, FINE);
            slab(&mut p, -0.72, 0.56, 0.5, 0.24, Tone::Gold, INK);
            slab(&mut p, -0.64, 0.8, 0.26, 0.24, Tone::Gold, FINE);
            patch(&mut p, -0.61, 0.84, 0.14, 0.14, Tone::Ice);
            beam(&mut p, &[q(-0.24, 0.07), q(0.2, 0.07)], 0.12, Tone::Coal);
            poly(&mut p, &[(0.62, -0.28), (1.0, -0.22), (1.08, 0.0), (0.6, -0.04)], Tone::Gold, FINE);
            slab(&mut p, 0.54, -0.28, 0.17, 0.22, Tone::Gold, FINE);
            for x in [0.58, 0.88] {
                disc(&mut p, x, -0.28, (0.075, 0.075), Tone::Coal, FINE);
            }
        }
        _ => mine_more::draw(&mut p, n),
    }
    p.done()
}
