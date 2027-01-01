//! What old peoples have left behind.

use super::pen::{Art, Pen};
use super::ruin_more;
use super::temple_props::*;
use crate::theme::Tone;

pub fn ruin(n: usize) -> Art {
    let mut p = Pen::new(192, n);
    let p = &mut p;
    match n {
        // A circle of standing stones with lintels.
        0 => {
            ground(p, 0.0, 0.04, (1.4, 0.3), Tone::Meadow);
            for x in [-0.62, -0.24, 0.24, 0.62] {
                megalith(p, x, 0.2, 0.2, 0.62, 0.0);
            }
            for x in [-0.43, 0.43] {
                lintel(p, x, 0.82, 0.66, 0.13);
            }
            for x in [-1.16, -0.78, 0.8, 1.16] {
                megalith(p, x, 0.02, 0.24, 0.84, 0.0);
            }
            lintel(p, -0.97, 0.86, 0.72, 0.17);
            megalith(p, -0.24, -0.12, 0.28, 1.14, 0.0);
            megalith(p, 0.26, -0.12, 0.28, 1.14, 0.0);
            lintel(p, 0.01, 1.02, 0.92, 0.2);
            // One that has fallen.
            lit(
                p,
                &[(0.52, -0.2), (1.2, -0.22), (1.24, -0.08), (0.6, 0.0)],
                &[(0.52, -0.2), (1.2, -0.22), (1.22, -0.15), (0.56, -0.11)],
                Tone::Rock,
                INK,
            );
            tufts(p, &[(-1.0, -0.06), (-0.52, -0.16), (0.02, -0.16), (1.3, 0.02)], 0.1, Tone::DarkLeaf);
        }
        // Three pyramids in the sand.
        1 => {
            ground(p, 0.0, 0.0, (1.5, 0.16), Tone::Sand);
            for (x, w, h) in [(0.86, 0.9, 0.66), (-0.82, 1.1, 0.84), (0.08, 1.7, 1.34)] {
                let (l, r, tip, ridge) =
                    ((x - w / 2.0, 0.0), (x + w / 2.0, 0.02), (x, h), (x + w * 0.16, -0.06));
                lit(p, &[l, ridge, r, tip], &[ridge, r, tip], Tone::Dune, INK);
                let on = |t: f32, side: Spot| (tip.0 + (side.0 - tip.0) * t, tip.1 + (side.1 - tip.1) * t);
                for t in [0.32, 0.45, 0.58, 0.71, 0.84] {
                    stroke(p, &[on(t, l), on(t, ridge), on(t, r)], FINE * 0.8, Tone::DarkEarth);
                }
                // The smooth stone that is left at the top.
                lit(
                    p,
                    &[tip, on(0.17, l), on(0.17, ridge), on(0.17, r)],
                    &[tip, on(0.17, ridge), on(0.17, r)],
                    Tone::Gold,
                    FINE,
                );
            }
            poly(p, &[(-0.16, 0.0), (0.04, -0.03), (0.02, 0.14), (-0.12, 0.16)], Tone::Ink, FINE);
            p.palm(at(-1.18, -0.06), 0.66, -0.1);
            p.palm(at(1.06, -0.1), 0.56, 0.12);
            for (x, coat) in [(-0.56, Tone::Roof), (-0.42, Tone::Snow)] {
                figure(p, x, -0.12, 0.26, coat);
            }
        }
        // The sphinx.
        2 => {
            ground(p, 0.0, 0.02, (1.5, 0.12), Tone::Sand);
            let edge = [
                (-0.74, 0.04),
                (1.18, 0.04),
                (1.26, 0.3),
                (1.18, 0.62),
                (0.94, 0.8),
                (0.3, 0.78),
                (-0.1, 0.86),
                (-0.74, 0.8),
            ];
            lit(
                p,
                &edge,
                &[(-0.3, 0.04), (1.18, 0.04), (1.26, 0.3), (0.8, 0.26), (0.2, 0.34), (-0.2, 0.3)],
                Tone::Dune,
                INK,
            );
            soft(
                p,
                &[(0.5, 0.05), (1.2, 0.05), (1.26, 0.3), (1.14, 0.6), (0.84, 0.68), (0.6, 0.48)],
                Tone::Dune,
                INK,
            );
            bow(p, &[(1.2, 0.2), (1.4, 0.08), (1.1, 0.0), (0.86, 0.06)], 0.07, Tone::Ink);
            for (y, x) in [(0.13, -0.34), (0.02, -0.18)] {
                poly(
                    p,
                    &[
                        (x - 1.0, y),
                        (x + 0.8, y),
                        (x + 0.8, y + 0.2),
                        (x - 0.9, y + 0.2),
                        (x - 1.0, y + 0.12),
                    ],
                    Tone::Sand,
                    INK,
                );
                for k in 0..2 {
                    stroke(
                        p,
                        &[(x - 0.96 + k as f32 * 0.09, y), (x - 0.95 + k as f32 * 0.09, y + 0.1)],
                        FINE,
                        Tone::Ink,
                    );
                }
            }
            poly(p, &[(-0.84, 0.3), (-0.16, 0.3), (-0.2, 0.82), (-0.8, 0.82)], Tone::Sand, INK);
            // The head with its cloth.
            let cloth = [
                (-0.96, 0.66),
                (-0.76, 0.58),
                (-0.24, 0.58),
                (-0.04, 0.66),
                (-0.16, 1.2),
                (-0.3, 1.46),
                (-0.5, 1.52),
                (-0.7, 1.46),
                (-0.84, 1.2),
            ];
            lit(
                p,
                &cloth,
                &[(-0.3, 0.58), (-0.24, 0.58), (-0.04, 0.66), (-0.16, 1.2), (-0.3, 1.46), (-0.36, 1.2)],
                Tone::Dune,
                INK,
            );
            for k in 0..5 {
                let y = 0.68 + k as f32 * 0.13;
                let out = 0.42 - k as f32 * 0.026;
                for s in [-1.0, 1.0] {
                    stroke(p, &[(-0.5 + s * 0.22, y + 0.02), (-0.5 + s * out, y)], FINE, Tone::DarkEarth);
                }
            }
            soft(
                p,
                &[
                    (-0.5, 0.68),
                    (-0.34, 0.78),
                    (-0.28, 1.08),
                    (-0.34, 1.3),
                    (-0.66, 1.3),
                    (-0.72, 1.08),
                    (-0.66, 0.78),
                ],
                Tone::Sand,
                FINE,
            );
            for s in [-1.0, 1.0] {
                disc(p, -0.5 + s * 0.1, 1.1, (0.052, 0.03), Tone::Ink, FINE * 0.5);
                stroke(p, &[(-0.5 + s * 0.04, 1.17), (-0.5 + s * 0.17, 1.18)], FINE, Tone::Ink);
            }
            flat(
                p,
                &[(-0.52, 1.08), (-0.47, 1.07), (-0.43, 0.96), (-0.49, 0.98), (-0.56, 0.95)],
                Tone::DarkEarth,
            );
            stroke(p, &[(-0.59, 0.86), (-0.41, 0.86)], 0.035, Tone::Ink);
            stroke(p, &[(0.16, 0.76), (0.22, 0.62), (0.14, 0.52)], FINE, Tone::Ink);
            stroke(p, &[(0.5, 0.78), (0.44, 0.66)], FINE, Tone::Ink);
        }
        // An obelisk, and the broken one at its side.
        3 => {
            ground(p, 0.1, 0.0, (1.1, 0.1), Tone::Sand);
            lit(
                p,
                &[(0.34, 0.0), (0.74, 0.0), (0.72, 0.4), (0.6, 0.52), (0.5, 0.42), (0.36, 0.56)],
                &[(0.6, 0.0), (0.74, 0.0), (0.72, 0.4), (0.6, 0.52)],
                Tone::Dune,
                INK,
            );
            let fallen = [(0.5, -0.08), (1.1, 0.06), (1.26, 0.2), (1.06, 0.26), (0.44, 0.12)];
            lit(p, &fallen, &[(0.5, -0.08), (1.1, 0.06), (1.26, 0.2), (0.48, 0.02)], Tone::Dune, INK);
            wall(p, -0.3, 0.0, 0.9, 0.16, Tone::Dune, INK);
            wall(p, -0.3, 0.16, 0.66, 0.18, Tone::Dune, INK);
            lit(
                p,
                &[(-0.5, 0.34), (-0.1, 0.34), (-0.17, 2.1), (-0.43, 2.1)],
                &[(-0.2, 0.34), (-0.1, 0.34), (-0.17, 2.1), (-0.24, 2.1)],
                Tone::Sand,
                INK,
            );
            gable(p, -0.3, 2.1, 0.26, 0.28, Tone::Gold, INK);
            // Pictures in the stone: sun, water, mountain, eye.
            dot(p, -0.33, 1.88, 0.05, Tone::DarkEarth);
            bow(
                p,
                &[(-0.41, 1.68), (-0.37, 1.72), (-0.33, 1.68), (-0.29, 1.72), (-0.25, 1.68)],
                FINE,
                Tone::DarkEarth,
            );
            flat(p, &[(-0.42, 1.42), (-0.25, 1.42), (-0.33, 1.56)], Tone::DarkEarth);
            p.ring(&Pen::oval(at(-0.34, 1.26), eframe::egui::vec2(0.08, 0.045)), FINE, Tone::DarkEarth);
            dot(p, -0.34, 1.26, 0.025, Tone::DarkEarth);
            for y in [0.5, 1.06] {
                stroke(p, &[(-0.45, y), (-0.22, y)], FINE, Tone::DarkEarth);
            }
            round(
                p,
                -0.34,
                0.6,
                (0.14, 0.3),
                &[(0.5, 0.0), (1.0, 0.3), (0.8, 0.6), (0.3, 0.7), (0.5, 1.0)],
                Tone::DarkEarth,
                FINE * 0.5,
            );
            p.stone(at(0.14, 0.02), 0.11, Tone::Dune);
        }
        // The great window of an abbey, and nothing behind it.
        4 => {
            ground(p, 0.0, 0.0, (1.3, 0.1), Tone::Meadow);
            let top = [
                (-1.06, 0.0),
                (-1.06, 1.06),
                (-0.94, 1.0),
                (-0.84, 1.3),
                (-0.72, 1.24),
                (-0.6, 1.72),
                (-0.34, 1.96),
                (-0.06, 2.1),
                (0.1, 2.0),
                (0.3, 1.92),
                (0.42, 1.66),
                (0.56, 1.6),
                (0.66, 1.16),
                (0.8, 1.1),
                (0.86, 0.74),
                (1.0, 0.68),
                (1.1, 0.4),
                (1.1, 0.0),
            ];
            opened(p, &top, 0.0, &[(-0.82, 0.2, 0.68, true), (-0.02, 0.96, 1.7, true)], Tone::Rock, INK);
            // What is left of the tracery.
            for x in [-0.26, 0.22] {
                let w = 0.48;
                let edge = arch_way(x, 0.0, w, 1.06, true);
                stroke(p, &edge, 0.085, Tone::Ink);
                stroke(p, &edge, 0.04, Tone::Rock);
            }
            let rose = Pen::oval(at(-0.02, 1.22), eframe::egui::Vec2::splat(0.2));
            p.ring(&rose, 0.085, Tone::Ink);
            p.ring(&rose, 0.04, Tone::Rock);
            bricks(
                p,
                &[
                    (-0.72, 0.9),
                    (0.66, 0.9),
                    (0.84, 0.5),
                    (0.62, 0.4),
                    (-0.64, 1.4),
                    (0.3, 1.74),
                    (-0.62, 0.3),
                ],
                0.07,
                Tone::Soft,
            );
            puffs(
                p,
                &[(0.96, 0.1, 0.14), (0.92, 0.3, 0.12), (0.98, 0.5, 0.1), (0.82, 0.16, 0.1)],
                Tone::DarkLeaf,
                FINE,
            );
            puffs(p, &[(-0.54, 1.72, 0.1), (-0.66, 1.56, 0.11), (-0.7, 1.38, 0.09)], Tone::DarkLeaf, FINE);
            stones(p, &[(0.3, 0.02, 0.13), (0.12, -0.02, 0.09), (-1.16, 0.0, 0.1)], Tone::Rock);
            tufts(p, &[(-0.5, -0.02), (-0.16, -0.04), (0.56, -0.02)], 0.1, Tone::DarkLeaf);
        }
        // A statue that has fallen into the desert: the legs still stand.
        5 => {
            ground(p, 0.0, -0.02, (1.46, 0.22), Tone::Sand);
            wall(p, 0.74, 0.0, 0.92, 0.3, Tone::Rock, INK);
            for (x, h) in [(0.52, 0.94), (0.9, 0.72)] {
                poly(
                    p,
                    &[(x - 0.2, 0.3), (x + 0.12, 0.3), (x + 0.12, 0.44), (x - 0.08, 0.46), (x - 0.2, 0.38)],
                    Tone::Rock,
                    FINE,
                );
                let edge = [
                    (x - 0.12, 0.38),
                    (x + 0.12, 0.38),
                    (x + 0.16, 0.3 + h),
                    (x + 0.04, 0.24 + h),
                    (x - 0.04, 0.34 + h),
                    (x - 0.14, 0.26 + h),
                ];
                lit(
                    p,
                    &edge,
                    &[(x + 0.02, 0.38), (x + 0.12, 0.38), (x + 0.16, 0.3 + h), (x + 0.04, 0.24 + h)],
                    Tone::Rock,
                    INK,
                );
            }
            // The head, half in the sand.
            let q = |a: f32, b: f32| (-0.6 + a * 0.9 - b * 0.34, 0.5 + b * 0.9 + a * 0.34);
            let head = [
                q(-0.42, -0.5),
                q(0.42, -0.6),
                q(0.56, 0.0),
                q(0.52, 0.5),
                q(0.3, 0.72),
                q(-0.3, 0.72),
                q(-0.54, 0.5),
                q(-0.56, 0.0),
            ];
            soft(p, &head, Tone::DarkRock, INK);
            soft(
                p,
                &[q(-0.32, -0.46), q(0.32, -0.46), q(0.4, 0.0), q(0.34, 0.42), q(-0.34, 0.42), q(-0.4, 0.0)],
                Tone::Rock,
                FINE,
            );
            poly(p, &[q(-0.56, 0.36), q(0.56, 0.36), q(0.54, 0.52), q(-0.54, 0.52)], Tone::Gold, FINE);
            for s in [-1.0, 1.0] {
                let eye = [q(s * 0.1, 0.06), q(s * 0.18, 0.13), q(s * 0.29, 0.06), q(s * 0.18, 0.02)];
                poly(p, &eye, Tone::Wall, FINE);
                stroke(p, &[q(s * 0.06, 0.18), q(s * 0.2, 0.24), q(s * 0.32, 0.18)], 0.035, Tone::Ink);
            }
            stroke(p, &[q(0.03, 0.14), q(0.1, -0.12), q(-0.03, -0.13)], 0.03, Tone::Ink);
            stroke(p, &[q(-0.15, -0.25), q(0.0, -0.22), q(0.15, -0.25)], 0.035, Tone::Ink);
            stroke(p, &[q(0.3, 0.72), q(0.18, 0.58), q(0.26, 0.48)], FINE, Tone::Ink);
            // The sand over its chin.
            flat(
                p,
                &[
                    (-1.44, -0.02),
                    (-1.24, 0.14),
                    (-0.8, 0.14),
                    (-0.44, 0.1),
                    (-0.1, 0.16),
                    (0.3, 0.02),
                    (0.1, -0.16),
                    (-0.5, -0.2),
                    (-1.0, -0.14),
                ],
                Tone::Sand,
            );
            bow(
                p,
                &[(-1.36, 0.06), (-1.22, 0.15), (-0.8, 0.13), (-0.44, 0.1), (-0.1, 0.16), (0.24, 0.03)],
                FINE,
                Tone::Dune,
            );
            stones(p, &[(0.16, 0.0, 0.1), (1.26, 0.02, 0.09)], Tone::Rock);
            for (x, y) in [(-0.5, -0.06), (0.5, -0.08)] {
                bow(p, &[(x - 0.2, y), (x, y + 0.03), (x + 0.2, y)], FINE, Tone::Dune);
            }
        }
        // A colossus over the way into a harbour.
        6 => {
            for s in [-1.0, 1.0] {
                wall(p, s * 0.72, 0.0, 0.62, 0.4, Tone::Rock, INK);
                wall(p, s * 0.72, 0.4, 0.44, 0.1, Tone::Rock, FINE);
                let leg = [
                    (s * 0.84, 0.5),
                    (s * 0.54, 0.5),
                    (s * 0.4, 0.96),
                    (s * 0.02, 1.42),
                    (s * 0.26, 1.6),
                    (s * 0.62, 1.02),
                ];
                poly(p, &leg, if s > 0.0 { Tone::Autumn } else { Tone::Gold }, INK);
            }
            beam(p, &[(0.24, 2.16), (0.5, 2.0), (0.34, 1.72)], 0.13, Tone::Autumn);
            lit(
                p,
                &[(-0.24, 1.66), (0.24, 1.66), (0.32, 2.24), (-0.32, 2.24)],
                &[(0.08, 1.66), (0.24, 1.66), (0.32, 2.24), (0.12, 2.24)],
                Tone::Gold,
                INK,
            );
            lit(
                p,
                &[(-0.38, 1.3), (-0.12, 1.24), (0.12, 1.24), (0.38, 1.3), (0.25, 1.72), (-0.25, 1.72)],
                &[(0.08, 1.24), (0.38, 1.3), (0.25, 1.72), (0.1, 1.72)],
                Tone::Wall,
                INK,
            );
            beam(p, &[(-0.27, 2.16), (-0.5, 2.36), (-0.44, 2.72)], 0.13, Tone::Gold);
            turned(p, -0.43, 2.72, (0.26, 0.14), &[(0.4, 0.0), (1.0, 1.0)], Tone::Iron, FINE);
            flame(p, -0.43, 2.84, 0.42);
            for k in 0..5 {
                let (b, a) = (0.5 + k as f32 * 0.535).sin_cos();
                let side = (-b * 0.05, a * 0.05);
                let q = |r: f32, t: f32| (a * r + side.0 * t, 2.46 + b * r + side.1 * t);
                poly(p, &[q(0.14, -1.0), q(0.14, 1.0), q(0.4, 0.0)], Tone::Gold, FINE);
            }
            disc(p, 0.0, 2.44, (0.17, 0.2), Tone::Gold, INK);
            for x in [-0.07, 0.07] {
                dot(p, x, 2.46, 0.024, Tone::Ink);
            }
            stroke(p, &[(-0.06, 2.34), (0.06, 2.34)], FINE, Tone::Ink);
            // A ship that sails in below it.
            patch(p, 0.0, -0.12, 2.3, 0.2, Tone::Sea);
            stroke(p, &[(0.0, 0.2), (0.0, 0.86)], 0.04, Tone::Wood);
            poly(p, &[(-0.2, 0.34), (0.2, 0.34), (0.16, 0.78), (-0.16, 0.78)], Tone::Snow, FINE);
            patch(p, 0.0, 0.5, 0.34, 0.1, Tone::Roof);
            poly(p, &[(-0.34, 0.28), (0.34, 0.28), (0.22, 0.04), (-0.22, 0.04)], Tone::Wood, FINE);
            p.waves(at(0.0, -0.02), eframe::egui::vec2(0.9, 0.05), 6, 0.1, Tone::Foam);
        }
        // A tower and its wall that the wood has taken back.
        7 => {
            ground(p, 0.0, 0.0, (1.36, 0.12), Tone::Meadow);
            p.leafy(at(-0.94, 0.02), 1.3, Tone::Leaf);
            let wall_edge = [
                (0.0, 0.0),
                (0.0, 1.0),
                (0.4, 1.04),
                (0.5, 0.84),
                (0.72, 0.9),
                (0.8, 0.62),
                (1.0, 0.66),
                (1.06, 0.44),
                (1.2, 0.36),
                (1.2, 0.0),
            ];
            opened(p, &wall_edge, 0.0, &[(0.64, 0.34, 0.52, false)], Tone::Rock, INK);
            let edge = [
                (-0.56, 0.0),
                (0.26, 0.0),
                (0.24, 1.16),
                (0.14, 1.1),
                (0.08, 1.4),
                (-0.06, 1.34),
                (-0.16, 1.64),
                (-0.24, 1.6),
                (-0.3, 1.86),
                (-0.54, 1.86),
            ];
            lit(
                p,
                &edge,
                &[(0.0, 0.0), (0.26, 0.0), (0.24, 1.16), (0.14, 1.1), (0.08, 1.4), (0.0, 1.36)],
                Tone::Wall,
                INK,
            );
            arch(p, -0.2, 0.0, 0.28, 0.46, Tone::Ink);
            arch(p, -0.3, 1.12, 0.13, 0.3, Tone::Ink);
            bricks(
                p,
                &[
                    (-0.42, 0.7),
                    (-0.16, 0.94),
                    (-0.42, 1.6),
                    (0.12, 0.64),
                    (0.44, 0.7),
                    (1.02, 0.3),
                    (-0.04, 0.56),
                ],
                0.07,
                Tone::Soft,
            );
            puffs(
                p,
                &[
                    (-0.5, 0.1, 0.16),
                    (-0.52, 0.34, 0.14),
                    (-0.46, 0.56, 0.12),
                    (-0.52, 0.76, 0.1),
                    (-0.5, 0.94, 0.08),
                ],
                Tone::DarkLeaf,
                FINE,
            );
            puffs(
                p,
                &[(0.06, 1.38, 0.13), (0.16, 1.2, 0.14), (0.2, 1.0, 0.11), (0.16, 0.82, 0.09)],
                Tone::Leaf,
                FINE,
            );
            puffs(
                p,
                &[(1.16, 0.1, 0.16), (1.08, 0.34, 0.13), (1.0, 0.56, 0.11), (0.96, 0.1, 0.11)],
                Tone::DarkLeaf,
                FINE,
            );
            stones(p, &[(0.34, 0.0, 0.11), (0.5, -0.04, 0.08)], Tone::Rock);
            tufts(p, &[(-0.9, -0.03), (-0.26, -0.06), (0.76, -0.04)], 0.11, Tone::DarkLeaf);
        }
        _ => ruin_more::draw(p, n),
    }
    std::mem::replace(p, Pen::new(0, 0)).done()
}

/// A great stone on its end, a bit narrower at the top.
pub fn megalith(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, lean: f32) {
    let [a, b, c, d] = [0; 4].map(|_| p.between(-0.05, 0.05));
    let q = |u: f32, v: f32| (x + u * w + v * lean, y + v * h);
    let top =
        [q(0.5 + d, 0.45), q(0.43 + b, 0.94), q(0.25, 1.0 + c * 0.4), q(-0.34, 0.99), q(-0.44 + a, 0.92)];
    let edge = [&[q(-0.52, 0.0), q(0.52, 0.0)][..], &top, &[q(-0.48 - c, 0.5)]].concat();
    let shadow = [&[q(0.2, 0.0), q(0.52, 0.0)][..], &top[..3], &[q(0.14, 0.5)]].concat();
    lit(p, &edge, &shadow, Tone::Rock, INK * 0.85);
}
/// The stone that lies on two others; `x, y` is the middle of its lower side.
fn lintel(p: &mut Pen, x: f32, y: f32, w: f32, h: f32) {
    let (l, r, a) = (x - w / 2.0, x + w / 2.0, p.between(-0.02, 0.02));
    let edge = [
        (l + 0.02, y),
        (r - 0.02, y + a),
        (r, y + h * 0.6),
        (r - 0.04, y + h),
        (l + 0.05, y + h + a),
        (l, y + h * 0.5),
    ];
    let shadow = [(l + 0.02, y), (r - 0.02, y + a), (r, y + h * 0.6), (l, y + h * 0.36)];
    lit(p, &edge, &shadow, Tone::Rock, INK * 0.85);
}
