//! Where the dead rest.

use super::grave_more;
use super::pen::{Art, Pen};
use super::temple_props::*;
use crate::theme::Tone;

pub fn grave(n: usize) -> Art {
    let mut p = Pen::new(193, n);
    match n {
        // A single gravestone with flowers.
        0 => {
            p.part = 0.45;
            ground(&mut p, 0.0, 0.0, (0.96, 0.16), Tone::Meadow);
            slab(&mut p, 0.0, 0.0, 1.16, 0.16, Tone::Rock, INK);
            headstone(&mut p, 0.0, 0.16, 0.9, 1.24, Tone::Rock, INK);
            let edge = arch_way(-0.05, 0.28, 0.62, 0.98, false);
            stroke(&mut p, &edge, FINE, Tone::DarkRock);
            cross(&mut p, -0.05, 0.52, 0.56, Tone::Wall, FINE);
            stroke(&mut p, &[(0.34, 1.24), (0.24, 1.1), (0.3, 1.0), (0.22, 0.9)], FINE, Tone::Ink);
            puffs(
                &mut p,
                &[(-0.4, 0.28, 0.1), (-0.42, 0.46, 0.09), (-0.38, 0.62, 0.07)],
                Tone::DarkLeaf,
                FINE,
            );
            tufts(&mut p, &[(-0.7, -0.04), (0.62, 0.0), (0.76, -0.06)], 0.18, Tone::DarkLeaf);
            flowers(&mut p, &[(-0.14, 0.14), (0.02, 0.2), (0.17, 0.13)], 0.07, Tone::Lava);
            flowers(&mut p, &[(-0.05, 0.08), (0.1, 0.06)], 0.055, Tone::Gold);
        }
        // A graveyard behind its iron fence.
        1 => {
            ground(&mut p, 0.0, 0.16, (1.4, 0.3), Tone::Leaf);
            bare_tree(&mut p, 0.98, 0.3, 1.3);
            for (x, y, s) in [(-1.0, 0.34, 0.74), (-0.36, 0.38, 0.6), (0.3, 0.36, 0.72)] {
                if s > 0.73 {
                    cross(&mut p, x, y, s, Tone::Rock, FINE);
                } else {
                    headstone(&mut p, x, y, s * 0.55, s * 0.82, Tone::Rock, FINE);
                }
            }
            headstone(&mut p, -0.68, 0.14, 0.38, 0.58, Tone::Rock, FINE);
            cross(&mut p, 0.0, 0.16, 0.84, Tone::Rock, FINE);
            lit(
                &mut p,
                &[(0.52, 0.16), (0.9, 0.1), (1.0, 0.62), (0.8, 0.72), (0.62, 0.68)],
                &[(0.78, 0.12), (0.9, 0.1), (1.0, 0.62), (0.8, 0.72)],
                Tone::Rock,
                FINE,
            );
            for i in 0..17 {
                let x = -1.28 + i as f32 * 0.16;
                if (-0.3..0.3).contains(&x) {
                    continue;
                }
                stroke(&mut p, &[(x, -0.12), (x, 0.34)], 0.035, Tone::Ink);
                flat(&mut p, &[(x - 0.04, 0.33), (x + 0.04, 0.33), (x, 0.43)], Tone::Ink);
            }
            for s in [-1.0, 1.0] {
                for y in [-0.02, 0.26] {
                    stroke(&mut p, &[(s * 0.32, y), (s * 1.3, y)], 0.035, Tone::Ink);
                }
                wall(&mut p, s * 0.32, -0.14, 0.16, 0.66, Tone::Rock, FINE);
                disc(&mut p, s * 0.32, 0.58, (0.08, 0.08), Tone::Rock, FINE);
            }
            // The path through the open gate.
            flat(&mut p, &[(-0.22, -0.14), (0.22, -0.14), (0.1, 0.14), (-0.1, 0.14)], Tone::Sand);
        }
        // The mausoleum of a great family.
        2 => {
            let y = steps(&mut p, 0.0, 0.0, 2.1, 3, Tone::Rock);
            wall(&mut p, 0.0, y, 1.5, 0.94, Tone::Wall, INK);
            slab(&mut p, 0.0, y, 0.5, 0.72, Tone::Rock, FINE);
            patch(&mut p, 0.0, y, 0.38, 0.64, Tone::DarkLeaf);
            stroke(&mut p, &[(0.0, y), (0.0, y + 0.64)], FINE, Tone::Ink);
            for s in [-1.0, 1.0] {
                dot(&mut p, s * 0.05, y + 0.32, 0.024, Tone::Gold);
                spire_cross(&mut p, s * 0.1, y + 0.4, 0.18, FINE);
                for x in [0.36, 0.66] {
                    column(&mut p, s * x, y, 0.14, 0.94, Tone::Wall);
                }
            }
            wall(&mut p, 0.0, y + 1.2, 0.84, 0.2, Tone::Wall, INK);
            round(&mut p, 0.0, y + 1.4, (0.86, 0.48), &DOME, Tone::Marsh, INK);
            cross(&mut p, 0.0, y + 1.86, 0.3, Tone::Gold, FINE);
            slab(&mut p, 0.0, y + 0.94, 1.66, 0.12, Tone::Wall, INK);
            gable(&mut p, 0.0, y + 1.06, 1.72, 0.36, Tone::Wall, INK);
            skull(&mut p, 0.0, y + 1.1, 0.18);
            for s in [-1.0, 1.0] {
                // An urn on each side.
                let x = s * 1.0;
                wall(&mut p, x, 0.0, 0.26, 0.34, Tone::Rock, FINE);
                round(
                    &mut p,
                    x,
                    0.34,
                    (0.26, 0.4),
                    &[(0.5, 0.0), (0.3, 0.14), (1.0, 0.6), (0.7, 0.78), (0.3, 0.86), (0.0, 1.0)],
                    Tone::Rock,
                    FINE,
                );
                p.conifer(at(s * 1.42, 0.0), 1.1, Tone::DarkLeaf, false);
            }
        }
        // The stair down into a crypt.
        3 => {
            lit(
                &mut p,
                &[(-1.0, 0.0), (1.0, 0.0), (1.0, 0.98), (0.0, 1.66), (-1.0, 0.98)],
                &[(0.72, 0.0), (1.0, 0.0), (1.0, 0.98), (0.0, 1.66), (0.72, 1.0)],
                Tone::Rock,
                INK,
            );
            stroke(&mut p, &[(-1.1, 0.92), (0.0, 1.68), (1.1, 0.92)], 0.16, Tone::Ink);
            stroke(&mut p, &[(-1.06, 0.95), (0.0, 1.68), (1.06, 0.95)], 0.085, Tone::DarkRock);
            cross(&mut p, 0.0, 1.72, 0.4, Tone::Rock, FINE);
            poly(&mut p, &arch_way(0.0, 0.0, 1.16, 1.2, false), Tone::Wall, INK);
            poly(&mut p, &arch_way(0.0, 0.0, 0.94, 1.08, false), Tone::Ink, FINE);
            // The steps get narrower and darker below.
            for (k, color) in [Tone::Coal, Tone::Soft, Tone::DarkRock, Tone::Rock].into_iter().enumerate() {
                let t = k as f32;
                let (w, y) = (0.44 + t * 0.15, 0.36 - t * 0.12);
                slab(&mut p, 0.0, y, w, 0.12, color, FINE);
            }
            skull(&mut p, 0.0, 1.14, 0.26);
            for s in [-1.0, 1.0] {
                // The gate stands open.
                let (a, b) = (s * 0.48, s * 0.76);
                poly(&mut p, &[(a, 0.0), (b, -0.12), (b, 0.84), (a, 0.76)], Tone::DarkRock, FINE);
                for t in [0.25, 0.5, 0.75] {
                    let x = a + (b - a) * t;
                    stroke(&mut p, &[(x, -0.12 * t), (x, 0.76 + 0.08 * t)], 0.035, Tone::Ink);
                }
                stroke(&mut p, &[(a, 0.4), (b, 0.38)], 0.035, Tone::Ink);
                flame(&mut p, s * 0.86, 0.72, 0.28);
                stroke(&mut p, &[(s * 0.86, 0.52), (s * 0.86, 0.74)], 0.06, Tone::Ink);
            }
            tufts(&mut p, &[(-0.98, -0.02), (0.96, -0.02), (-0.82, -0.04)], 0.14, Tone::DarkLeaf);
        }
        // A burial mound with its door of stones.
        4 => {
            let hill = [
                (-1.4, 0.0),
                (-1.2, 0.34),
                (-0.8, 0.72),
                (-0.3, 0.94),
                (0.3, 0.94),
                (0.8, 0.72),
                (1.2, 0.34),
                (1.4, 0.0),
            ];
            let top = Pen::smooth(&way(&hill));
            p.under(&top, Tone::Leaf);
            p.area(&[&top[28..], &way(&[(0.9, 0.0), (0.72, 0.4)])[..]].concat(), Tone::DarkLeaf);
            p.ring(&top, INK, Tone::Ink);
            for i in 0..11 {
                let x = -1.25 + i as f32 * 0.25;
                if x.abs() > 0.3 {
                    p.stone(at(x, 0.04), 0.12, Tone::Rock);
                }
            }
            lit(
                &mut p,
                &[(-0.44, 0.0), (0.44, 0.0), (0.4, 0.66), (-0.4, 0.66)],
                &[(0.3, 0.0), (0.44, 0.0), (0.4, 0.66), (0.28, 0.66)],
                Tone::Rock,
                INK,
            );
            patch(&mut p, 0.0, 0.0, 0.36, 0.5, Tone::Ink);
            lit(
                &mut p,
                &[(-0.54, 0.54), (0.52, 0.52), (0.56, 0.68), (0.44, 0.76), (-0.46, 0.76), (-0.58, 0.66)],
                &[(-0.54, 0.54), (0.52, 0.52), (0.56, 0.68), (-0.56, 0.6)],
                Tone::Rock,
                INK,
            );
            poly(&mut p, &[(-0.3, -0.12), (0.32, -0.12), (0.3, 0.1), (-0.28, 0.1)], Tone::DarkRock, FINE);
            for x in [-0.14, 0.14] {
                let coil: Vec<Spot> = (0..22)
                    .map(|i| i as f32 * 0.5)
                    .map(|a| (x + a.cos() * a * 0.0085, a.sin() * a * 0.0085 - 0.01))
                    .collect();
                stroke(&mut p, &coil, FINE * 0.8, Tone::Wall);
            }
            for (x, h) in [(-0.3, 0.3), (0.0, 0.42), (0.3, 0.3)] {
                lit(
                    &mut p,
                    &[(x - 0.09, 0.92), (x + 0.09, 0.92), (x + 0.06, 0.92 + h), (x - 0.05, 0.9 + h)],
                    &[(x + 0.02, 0.92), (x + 0.09, 0.92), (x + 0.06, 0.92 + h)],
                    Tone::Rock,
                    FINE,
                );
            }
            tufts(&mut p, &[(-0.82, 0.48), (-0.5, 0.74), (0.64, 0.5), (0.94, 0.34)], 0.13, Tone::Pine);
        }
        // A tomb that is cut out of a red cliff.
        5 => {
            let cliff = [
                (-1.2, 0.0),
                (1.2, 0.0),
                (1.1, 0.6),
                (1.18, 1.2),
                (1.0, 1.7),
                (1.04, 2.1),
                (0.6, 2.36),
                (0.1, 2.28),
                (-0.5, 2.44),
                (-1.0, 2.2),
                (-1.12, 1.5),
                (-1.04, 0.9),
            ];
            let shadow = [
                (0.84, 0.0),
                (1.2, 0.0),
                (1.1, 0.6),
                (1.18, 1.2),
                (1.0, 1.7),
                (1.04, 2.1),
                (0.6, 2.36),
                (0.78, 1.8),
                (0.86, 1.0),
            ];
            lit(&mut p, &cliff, &shadow, Tone::Autumn, INK);
            for (x, y) in [(-0.96, 0.5), (-0.98, 1.3), (-0.84, 1.96), (0.5, 2.1)] {
                bow(&mut p, &[(x - 0.1, y), (x, y + 0.05), (x + 0.12, y)], FINE, Tone::Roof);
            }
            slab(&mut p, 0.0, 0.0, 1.6, 2.0, Tone::Roof, FINE);
            patch(&mut p, 0.0, 0.1, 1.44, 0.8, Tone::DarkEarth);
            patch(&mut p, 0.0, 0.1, 0.34, 0.68, Tone::Ink);
            for x in [-0.64, -0.3, 0.3, 0.64] {
                column(&mut p, x, 0.1, 0.14, 0.8, Tone::Sand);
            }
            slab(&mut p, 0.0, 0.9, 1.56, 0.12, Tone::Sand, FINE);
            gable(&mut p, 0.0, 1.02, 0.9, 0.2, Tone::Sand, FINE);
            // Above: a round temple between two halves of a gable.
            for s in [-1.0, 1.0] {
                wall(&mut p, s * 0.58, 1.06, 0.3, 0.52, Tone::Sand, FINE);
                poly(&mut p, &[(s * 0.78, 1.58), (s * 0.38, 1.58), (s * 0.38, 1.8)], Tone::Sand, FINE);
                patch(&mut p, s * 0.58, 1.12, 0.12, 0.34, Tone::DarkEarth);
            }
            wall(&mut p, 0.0, 1.16, 0.44, 0.46, Tone::Sand, FINE);
            arch(&mut p, 0.0, 1.2, 0.16, 0.34, Tone::DarkEarth);
            turned(
                &mut p,
                0.0,
                1.62,
                (0.56, 0.28),
                &[(1.0, 0.0), (1.0, 0.14), (0.24, 0.8), (0.3, 1.0)],
                Tone::Sand,
                FINE,
            );
            round(
                &mut p,
                0.0,
                1.88,
                (0.16, 0.2),
                &[(0.5, 0.0), (1.0, 0.5), (0.4, 0.8), (0.5, 1.0)],
                Tone::Sand,
                FINE,
            );
            slab(&mut p, 0.0, 0.0, 1.76, 0.1, Tone::Sand, FINE);
            figure(&mut p, -0.9, -0.08, 0.32, Tone::Snow);
            figure(&mut p, 0.0, -0.06, 0.3, Tone::Deep);
        }
        // An angel in stone, a memorial with a wreath and lights.
        6 => {
            let y = steps(&mut p, 0.0, 0.0, 1.6, 2, Tone::Rock);
            wall(&mut p, 0.0, y, 0.84, 0.62, Tone::Rock, INK);
            slab(&mut p, 0.0, y + 0.62, 1.0, 0.1, Tone::Rock, INK);
            let y = y + 0.72;
            for s in [-1.0, 1.0] {
                let wing = [
                    (s * 0.08, y + 0.78),
                    (s * 0.3, y + 1.12),
                    (s * 0.62, y + 1.3),
                    (s * 0.74, y + 1.02),
                    (s * 0.68, y + 0.66),
                    (s * 0.5, y + 0.3),
                    (s * 0.34, y + 0.12),
                    (s * 0.26, y + 0.42),
                ];
                soft(&mut p, &wing, if s < 0.0 { Tone::Wall } else { Tone::Rock }, INK);
                for (a, b, c, d) in
                    [(0.3, 0.84, 0.66, 0.98), (0.28, 0.64, 0.64, 0.72), (0.28, 0.46, 0.5, 0.42)]
                {
                    stroke(&mut p, &[(s * a, y + b), (s * c, y + d)], FINE, Tone::Ink);
                }
            }
            round(
                &mut p,
                0.0,
                y,
                (0.62, 0.94),
                &[(1.0, 0.0), (0.78, 0.3), (0.56, 0.6), (0.66, 0.84), (0.3, 1.0)],
                Tone::Wall,
                INK,
            );
            for (a, b) in [(-0.12, -0.08), (0.02, 0.02)] {
                stroke(&mut p, &[(a, y + 0.04), (b, y + 0.44)], FINE, Tone::DarkRock);
            }
            // The head is bowed, the hands are folded.
            disc(&mut p, -0.02, y + 1.02, (0.17, 0.18), Tone::DarkRock, FINE);
            disc(&mut p, -0.04, y + 0.98, (0.115, 0.13), Tone::Wall, FINE);
            for s in [-1.0, 1.0] {
                beam(
                    &mut p,
                    &[(s * 0.17, y + 0.76), (s * 0.19, y + 0.54), (0.0, y + 0.64)],
                    0.07,
                    Tone::Wall,
                );
                stroke(
                    &mut p,
                    &[(s * 0.045 - 0.07, y + 0.98), (s * 0.045 - 0.02, y + 0.98)],
                    FINE * 0.8,
                    Tone::Ink,
                );
            }
            let wreath = Pen::oval(at(0.0, 0.5), eframe::egui::Vec2::splat(0.2));
            p.ring(&wreath, 0.15, Tone::Ink);
            p.ring(&wreath, 0.1, Tone::DarkLeaf);
            for i in 0..8 {
                let (b, a) = (i as f32 * 0.785 + 0.3).sin_cos();
                dot(&mut p, a * 0.2, 0.5 + b * 0.2, 0.028, Tone::Lava);
            }
            poly(
                &mut p,
                &[(-0.03, 0.3), (0.03, 0.3), (0.12, 0.14), (0.0, 0.2), (-0.12, 0.14)],
                Tone::Lava,
                FINE * 0.7,
            );
            for x in [-0.66, 0.66] {
                candle(&mut p, x, 0.09, 0.44);
            }
        }
        // A war cemetery: white crosses in rows, and poppies.
        7 => {
            flat(&mut p, &[(-1.5, -0.14), (1.5, -0.14), (1.06, 0.96), (-1.06, 0.96)], Tone::Meadow);
            for x in [-0.94, 0.94] {
                p.leafy(at(x, 0.9), 0.86, Tone::DarkLeaf);
            }
            // The stone of memory at the end of the way.
            flat(&mut p, &[(-0.2, -0.14), (0.2, -0.14), (0.11, 0.96), (-0.11, 0.96)], Tone::Sand);
            steps(&mut p, 0.0, 0.86, 0.72, 2, Tone::Rock);
            cross(&mut p, 0.0, 1.02, 0.94, Tone::Wall, INK);
            for (y, s) in [(0.74, 0.56), (0.5, 0.7), (0.24, 0.86), (-0.06, 1.06)] {
                for k in 0..3 {
                    for side in [-1.0, 1.0] {
                        let x = side * (0.38 + k as f32 * 0.4) * s;
                        let line = FINE * (0.5 + s * 0.5);
                        ground(&mut p, x, y, (0.15 * s, 0.035), Tone::Leaf);
                        cross(&mut p, x, y, 0.4 * s, Tone::Snow, line);
                    }
                }
            }
            for (x, y) in [
                (-1.06, -0.04),
                (-0.64, -0.06),
                (-0.26, 0.06),
                (0.24, 0.0),
                (0.62, -0.06),
                (1.08, 0.0),
                (1.3, -0.04),
                (-1.3, 0.0),
            ] {
                dot(&mut p, x, y, 0.042, Tone::Lava);
                dot(&mut p, x, y, 0.014, Tone::Ink);
            }
        }
        _ => grave_more::draw(&mut p, n),
    }
    p.done()
}

/// A tree without leaves.
pub fn bare_tree(p: &mut Pen, x: f32, y: f32, h: f32) {
    let q = |a: f32, b: f32| (x + a * h, y + b * h);
    for (way, width) in [
        ([q(0.0, 0.0), q(0.04, 0.3), q(-0.02, 0.6)], 0.1),
        ([q(0.0, 0.4), q(-0.16, 0.6), q(-0.2, 0.86)], 0.055),
        ([q(0.02, 0.36), q(0.18, 0.52), q(0.24, 0.78)], 0.055),
        ([q(-0.02, 0.56), q(0.04, 0.76), q(0.0, 1.0)], 0.05),
        ([q(-0.14, 0.58), q(-0.28, 0.64), q(-0.34, 0.76)], 0.035),
        ([q(0.15, 0.5), q(0.28, 0.54), q(0.36, 0.64)], 0.035),
        ([q(0.01, 0.7), q(0.1, 0.8), q(0.12, 0.92)], 0.03),
    ] {
        bow(p, &way, width * h, Tone::Ink);
    }
}
