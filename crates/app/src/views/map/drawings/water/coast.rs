//! Ten places where the land meets the sea.

use super::{
    edge::closed,
    ocean_props::{INK, boat, cracks, froth, ripple, scaled, soft, solid, turf, way},
    pen::{Art, Pen, shade},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};
use std::f32::consts::TAU;

const O: Pos2 = Pos2::ZERO;
const ROCK: [Tone; 2] = [Tone::Rock, Tone::DarkRock];

/// The sea at the foot of something, with its foam.
fn shoal(p: &mut Pen, x: f32, y: f32, r: f32, high: f32) {
    let edge = p.blob(pos2(x, y), vec2(r, high), 0.1, 50);
    p.area(&edge, Tone::Shallow);
    p.area(&scaled(&edge, pos2(x, y), 0.9), Tone::Sea);
}

/// A pillar of rock in the surf with grass on its top.
fn stack(p: &mut Pen, x: f32, y: f32, wide: f32, high: f32) {
    let q = |points: &[(f32, f32)]| {
        way(&points.iter().map(|a| (x + a.0 * wide, y - a.1 * high)).collect::<Vec<_>>())
    };
    let edge = q(&[
        (-0.56, 0.0),
        (-0.42, 0.3),
        (-0.46, 0.52),
        (-0.34, 0.78),
        (-0.36, 1.0),
        (0.3, 1.0),
        (0.36, 0.74),
        (0.3, 0.5),
        (0.46, 0.26),
        (0.56, 0.0),
    ]);
    let dark = q(&[
        (0.3, 1.0),
        (0.36, 0.74),
        (0.3, 0.5),
        (0.46, 0.26),
        (0.56, 0.0),
        (0.12, 0.0),
        (0.06, 0.3),
        (0.12, 0.6),
        (0.02, 1.0),
    ]);
    solid(p, &edge, &dark, Tone::Rock);
    for (from, t) in [(-0.38, 0.66), (-0.42, 0.42), (-0.4, 0.22)] {
        p.line(&q(&[(from, t), (from + 0.34, t - 0.02)]), 0.024, Tone::DarkRock);
    }
    turf(p, x - wide * 0.42, x + wide * 0.38, y - high, Tone::Meadow);
    froth(p, x, y + 0.02, wide * 1.2, 0.07);
}

pub fn coast(n: usize) -> Art {
    let mut p = Pen::new(102, n);
    p.part = [0.7, 1.0, 1.0, 1.0, 0.8, 0.9, 0.8, 1.0, 0.7, 0.7][n];
    match n {
        // Sea stacks.
        0 => {
            shoal(&mut p, 0.0, 0.08, 1.1, 0.3);
            stack(&mut p, 0.1, -0.02, 0.34, 0.66);
            stack(&mut p, -0.5, 0.08, 0.5, 1.2);
            stack(&mut p, 0.62, 0.12, 0.44, 0.92);
            ripple(&mut p, 0.05, 0.2, 0.3, Tone::Foam);
        }
        // A fjord between steep walls.
        1 => {
            p.peak(pos2(-0.55, -0.1), 1.1, 0.8, 0.45, ROCK);
            p.area(&way(&[(-0.2, -0.12), (0.2, -0.12), (0.9, 0.56), (0.0, 0.64), (-0.9, 0.56)]), Tone::Sea);
            p.area(&way(&[(-0.04, -0.06), (0.06, -0.06), (0.34, 0.54), (-0.28, 0.54)]), Tone::Deep);
            let left = way(&[
                (-1.0, 0.56),
                (-1.02, -0.72),
                (-0.84, -0.98),
                (-0.66, -0.8),
                (-0.5, -0.52),
                (-0.34, -0.4),
                (-0.12, -0.08),
                (-0.3, 0.06),
                (-0.34, 0.2),
                (-0.62, 0.34),
                (-0.66, 0.5),
            ]);
            let shadow = way(&[
                (-0.66, -0.8),
                (-0.5, -0.52),
                (-0.34, -0.4),
                (-0.12, -0.08),
                (-0.3, 0.06),
                (-0.34, 0.2),
                (-0.56, -0.1),
            ]);
            solid(&mut p, &left, &shadow, Tone::Rock);
            let right = way(&[
                (1.0, 0.56),
                (1.02, -0.86),
                (0.8, -1.08),
                (0.62, -0.78),
                (0.44, -0.62),
                (0.3, -0.34),
                (0.1, -0.08),
                (0.26, 0.04),
                (0.34, 0.22),
                (0.6, 0.32),
                (0.68, 0.5),
            ]);
            solid(
                &mut p,
                &right,
                &way(&[(1.0, 0.54), (1.0, -0.85), (0.8, -1.06), (0.74, -0.5), (0.84, -0.1), (0.76, 0.5)]),
                Tone::Rock,
            );
            p.area(
                &way(&[
                    (-1.0, -0.6),
                    (-1.0, -0.72),
                    (-0.84, -0.95),
                    (-0.68, -0.79),
                    (-0.76, -0.62),
                    (-0.86, -0.72),
                ]),
                Tone::Snow,
            );
            p.area(
                &way(&[
                    (0.98, -0.66),
                    (1.0, -0.85),
                    (0.8, -1.05),
                    (0.66, -0.8),
                    (0.76, -0.76),
                    (0.84, -0.84),
                ]),
                Tone::Snow,
            );
            p.area(
                &way(&[(-0.98, 0.54), (-0.98, 0.2), (-0.72, 0.26), (-0.64, 0.34), (-0.68, 0.5)]),
                Tone::DarkLeaf,
            );
            p.area(&way(&[(0.98, 0.54), (0.98, 0.16), (0.74, 0.22), (0.62, 0.34), (0.7, 0.5)]), Tone::Pine);
            cracks(&mut p, &[(-0.84, -0.4), (-0.7, -0.1), (0.5, -0.36), (0.56, -0.04)]);
            boat(&mut p, pos2(0.0, 0.34), 0.24, Some(Tone::Roof));
            ripple(&mut p, -0.34, 0.5, 0.26, Tone::Foam);
            ripple(&mut p, 0.4, 0.48, 0.26, Tone::Foam);
        }
        // A lagoon behind a long bar of sand.
        2 => {
            let sea = p.blob(O, vec2(1.05, 0.66), 0.05, 70);
            p.area(&sea, Tone::Sea);
            let lagoon = closed(&[
                (-0.92, -0.1),
                (-0.5, -0.4),
                (0.5, -0.4),
                (0.95, -0.06),
                (0.6, 0.24),
                (0.0, 0.34),
                (-0.6, 0.26),
            ]);
            p.area(&lagoon, Tone::Shallow);
            let land = closed(&[
                (-1.0, -0.14),
                (-0.94, -0.5),
                (-0.4, -0.72),
                (0.4, -0.72),
                (0.96, -0.46),
                (1.0, -0.1),
                (0.78, -0.22),
                (0.4, -0.34),
                (0.0, -0.28),
                (-0.4, -0.38),
                (-0.76, -0.24),
            ]);
            p.shape(&land, Tone::Leaf, INK);
            p.line(
                &soft(&[
                    (-0.92, -0.16),
                    (-0.74, -0.3),
                    (-0.4, -0.43),
                    (0.0, -0.33),
                    (0.4, -0.39),
                    (0.76, -0.28),
                    (0.92, -0.16),
                ]),
                0.07,
                Tone::Sand,
            );
            for bar in [
                &[
                    (-0.98, 0.0),
                    (-0.84, 0.16),
                    (-0.5, 0.3),
                    (-0.06, 0.34),
                    (-0.08, 0.45),
                    (-0.56, 0.44),
                    (-0.94, 0.24),
                ][..],
                &[
                    (0.18, 0.34),
                    (0.6, 0.24),
                    (0.9, 0.06),
                    (1.0, 0.04),
                    (0.94, 0.24),
                    (0.62, 0.4),
                    (0.2, 0.44),
                ],
            ] {
                p.shape(&closed(bar), Tone::Sand, INK);
            }
            p.line(&soft(&[(-0.9, 0.36), (-0.5, 0.55), (-0.1, 0.56)]), 0.03, Tone::Foam);
            p.line(&soft(&[(0.24, 0.55), (0.6, 0.5), (0.9, 0.34)]), 0.03, Tone::Foam);
            for (x, y, size, lean) in
                [(-0.66, 0.32, 0.5, -0.16), (-0.46, 0.38, 0.42, 0.16), (0.62, 0.3, 0.48, 0.14)]
            {
                p.palm(pos2(x, y), size, lean);
            }
            boat(&mut p, pos2(0.12, 0.0), 0.2, Some(Tone::Snow));
        }
        // A spit that bends like a hook around quiet water.
        3 => {
            let sea = p.blob(pos2(0.0, 0.0), vec2(1.1, 0.72), 0.06, 70);
            p.area(&sea, Tone::Sea);
            let edge = closed(&[
                (-1.08, -0.5),
                (-0.8, -0.62),
                (-0.5, -0.42),
                (0.0, -0.4),
                (0.5, -0.34),
                (0.84, -0.08),
                (0.86, 0.26),
                (0.6, 0.48),
                (0.26, 0.44),
                (0.24, 0.34),
                (0.5, 0.32),
                (0.64, 0.14),
                (0.58, -0.04),
                (0.34, -0.16),
                (-0.1, -0.18),
                (-0.5, -0.1),
                (-0.78, 0.2),
                (-1.06, 0.26),
            ]);
            p.ring(&edge, 0.2, Tone::Shallow);
            p.shape(&edge, Tone::Sand, INK);
            p.area(
                &closed(&[
                    (-1.02, -0.42),
                    (-0.8, -0.52),
                    (-0.5, -0.32),
                    (-0.56, -0.18),
                    (-0.82, 0.1),
                    (-1.0, 0.16),
                ]),
                Tone::Meadow,
            );
            for (x, y) in [(-0.24, -0.26), (0.06, -0.24), (0.34, -0.2), (0.7, 0.08)] {
                p.tuft(pos2(x, y), 0.11, Tone::DarkLeaf);
            }
            p.house(pos2(-0.9, -0.1), 0.24, Tone::Roof);
            ripple(&mut p, 0.1, 0.1, 0.28, Tone::Foam);
            ripple(&mut p, -0.3, 0.36, 0.28, Tone::Foam);
            p.line(&soft(&[(0.1, -0.54), (0.6, -0.48), (0.96, -0.18)]), 0.03, Tone::Foam);
        }
        // Chalk cliffs with an arch and a needle.
        4 => {
            shoal(&mut p, 0.05, 0.1, 1.15, 0.24);
            let edge = way(&[
                (-1.0, 0.1),
                (-1.0, -0.84),
                (-0.5, -0.88),
                (0.02, -0.76),
                (0.26, -0.6),
                (0.44, -0.3),
                (0.5, 0.06),
                (0.3, 0.06),
                (0.24, -0.2),
                (0.1, -0.34),
                (-0.06, -0.24),
                (-0.12, 0.08),
            ]);
            let dark = way(&[
                (0.02, -0.74),
                (0.26, -0.58),
                (0.43, -0.3),
                (0.48, 0.05),
                (0.31, 0.05),
                (0.26, -0.2),
                (0.14, -0.35),
                (0.06, -0.46),
            ]);
            solid(&mut p, &edge, &dark, Tone::Snow);
            for y in [-0.6, -0.4, -0.2] {
                p.line(&way(&[(-0.94, y), (-0.6, y + 0.03), (-0.24, y - 0.01)]), 0.026, Tone::Rock);
            }
            let top = soft(&[(-1.02, -0.8), (-0.5, -0.84), (0.02, -0.72), (0.3, -0.52)]);
            let back = soft(&[(0.24, -0.68), (0.0, -0.86), (-0.5, -1.0), (-1.02, -0.96)]);
            p.shape(&[top, back].concat(), Tone::Meadow, 0.036);
            solid(
                &mut p,
                &way(&[(0.68, 0.1), (0.74, -0.3), (0.84, -0.68), (0.94, -0.3), (1.02, 0.1)]),
                &way(&[(0.86, 0.09), (0.85, -0.64), (0.93, -0.3), (1.0, 0.09)]),
                Tone::Snow,
            );
            froth(&mut p, -0.56, 0.1, 0.84, 0.07);
            froth(&mut p, 0.4, 0.08, 0.2, 0.06);
            froth(&mut p, 0.85, 0.12, 0.36, 0.06);
            ripple(&mut p, 0.1, 0.22, 0.3, Tone::Foam);
        }
        // A bay with a beach, like a horseshoe.
        5 => {
            let land = closed(&[
                (-0.72, 0.6),
                (-1.0, 0.3),
                (-1.0, -0.3),
                (-0.6, -0.72),
                (0.1, -0.8),
                (0.74, -0.66),
                (1.04, -0.2),
                (0.98, 0.36),
                (0.7, 0.6),
                (0.5, 0.38),
                (0.6, 0.0),
                (0.4, -0.3),
                (0.0, -0.42),
                (-0.4, -0.3),
                (-0.6, 0.02),
                (-0.48, 0.38),
            ]);
            p.area(
                &closed(&[
                    (-0.62, 0.4),
                    (-0.6, -0.2),
                    (0.0, -0.46),
                    (0.6, -0.2),
                    (0.62, 0.4),
                    (0.4, 0.74),
                    (-0.4, 0.74),
                ]),
                Tone::Shallow,
            );
            p.area(
                &closed(&[
                    (-0.36, 0.4),
                    (-0.34, 0.0),
                    (0.0, -0.18),
                    (0.34, 0.0),
                    (0.38, 0.4),
                    (0.24, 0.62),
                    (-0.24, 0.62),
                ]),
                Tone::Sea,
            );
            p.shape(&land, Tone::Sand, INK);
            let green = closed(&[
                (-0.72, 0.46),
                (-0.92, 0.26),
                (-0.9, -0.28),
                (-0.54, -0.62),
                (0.1, -0.7),
                (0.68, -0.58),
                (0.94, -0.18),
                (0.9, 0.3),
                (0.7, 0.48),
                (0.68, 0.34),
                (0.76, -0.04),
                (0.5, -0.42),
                (0.0, -0.54),
                (-0.5, -0.42),
                (-0.74, 0.0),
                (-0.66, 0.34),
            ]);
            p.area(&green, Tone::Leaf);
            for (x, y) in [(-0.74, -0.16), (-0.5, -0.44), (0.56, -0.42), (0.84, 0.0)] {
                p.leafy(pos2(x, y), 0.36, Tone::DarkLeaf);
            }
            p.house(pos2(-0.1, -0.52), 0.24, Tone::Roof);
            boat(&mut p, pos2(0.0, 0.3), 0.26, Some(Tone::Snow));
        }
        // Skerries: low smooth rocks, and a red cabin on the largest.
        6 => {
            let sea = p.blob(pos2(0.0, 0.04), vec2(1.1, 0.56), 0.1, 70);
            p.area(&sea, Tone::Sea);
            for (x, y, r, high) in [
                (-0.5, -0.24, 0.26, 0.12),
                (0.62, -0.2, 0.3, 0.16),
                (0.02, 0.02, 0.52, 0.26),
                (-0.72, 0.18, 0.24, 0.13),
                (0.72, 0.24, 0.26, 0.13),
                (-0.16, 0.42, 0.3, 0.13),
            ] {
                let q = |points: &[(f32, f32)]| {
                    soft(&points.iter().map(|a| (x + a.0 * r, y - a.1 * high)).collect::<Vec<_>>())
                };
                p.area(&Pen::oval(pos2(x, y), vec2(r * 1.18, 0.07)), Tone::Foam);
                let edge = q(&[
                    (-1.0, 0.0),
                    (-0.8, 0.5),
                    (-0.3, 0.95),
                    (0.3, 0.9),
                    (0.75, 0.55),
                    (1.0, 0.0),
                    (0.0, -0.18),
                    (-1.0, 0.0),
                ]);
                let dark =
                    q(&[(0.3, 0.88), (0.75, 0.52), (0.96, 0.0), (0.3, -0.12), (0.5, 0.3), (0.3, 0.88)]);
                solid(&mut p, &edge, &dark, if r < 0.27 { Tone::DarkRock } else { Tone::Rock });
            }
            p.conifer(pos2(0.3, -0.16), 0.42, Tone::DarkLeaf, false);
            let at = pos2(-0.2, -0.16);
            p.shape(&Pen::block(at.x, at.y - 0.2, 0.34, 0.2), Tone::Roof, 0.034);
            p.shape(
                &way(&[
                    (at.x - 0.05, at.y - 0.18),
                    (at.x + 0.06, at.y - 0.38),
                    (at.x + 0.28, at.y - 0.38),
                    (at.x + 0.39, at.y - 0.18),
                ]),
                Tone::Coal,
                0.034,
            );
            p.area(&Pen::block(at.x + 0.06, at.y - 0.14, 0.07, 0.08), Tone::Snow);
            p.area(&Pen::block(at.x + 0.2, at.y - 0.14, 0.07, 0.14), Tone::Snow);
        }
        // Flats at low tide, with their channels and a boat that waits for the water.
        7 => {
            let edge = p.blob(O, vec2(1.0, 0.6), 0.14, 80);
            p.area(&scaled(&edge, O, 1.1), Tone::Shallow);
            p.shape(&edge, Tone::Earth, 0.034);
            p.area(&scaled(&edge, O, 0.86), Tone::Dune);
            let channels: [(&[(f32, f32)], f32); 7] = [
                (&[(0.08, 0.68), (0.0, 0.34), (0.14, 0.06), (0.0, -0.18), (0.08, -0.4)], 0.13),
                (&[(0.0, 0.34), (-0.3, 0.2), (-0.46, 0.0), (-0.72, -0.06)], 0.085),
                (&[(-0.46, 0.0), (-0.42, -0.2), (-0.54, -0.34)], 0.055),
                (&[(0.14, 0.06), (0.4, 0.02), (0.58, -0.16), (0.8, -0.16)], 0.085),
                (&[(0.4, 0.02), (0.56, 0.16), (0.78, 0.16)], 0.055),
                (&[(0.58, -0.16), (0.56, -0.32), (0.66, -0.42)], 0.05),
                (&[(0.0, -0.18), (-0.18, -0.3), (-0.2, -0.44)], 0.055),
            ];
            for (line, wide) in channels {
                p.line(&soft(line), wide + 0.05, Tone::DarkEarth);
            }
            for (line, wide) in channels {
                p.line(&soft(line), wide, Tone::Sea);
            }
            for (x, y) in [(-0.6, 0.24), (-0.2, 0.04), (0.34, 0.36), (0.3, -0.2)] {
                p.line(&soft(&[(x - 0.1, y), (x, y - 0.025), (x + 0.1, y)]), 0.026, Tone::DarkEarth);
            }
            p.line(&way(&[(-0.34, 0.28), (-0.22, -0.14)]), 0.045, Tone::Ink);
            let q = |x: f32, y: f32| pos2(-0.34 + x * 0.3 + y * 0.08, 0.38 + y * 0.3 + x * 0.09);
            p.shape(&[q(-0.9, -0.3), q(0.95, -0.3), q(0.6, 0.14), q(-0.55, 0.14)], Tone::Roof, 0.036);
        }
        // A cave of smugglers in the cliff.
        8 => {
            shoal(&mut p, 0.0, 0.16, 1.12, 0.32);
            let edge = way(&[
                (-1.0, 0.1),
                (-0.94, -0.3),
                (-0.98, -0.62),
                (-0.84, -0.94),
                (-0.3, -1.0),
                (0.3, -0.98),
                (0.84, -0.9),
                (0.96, -0.56),
                (0.92, -0.24),
                (1.02, 0.1),
            ]);
            let dark = way(&[
                (0.42, -0.96),
                (0.84, -0.9),
                (0.96, -0.56),
                (0.92, -0.24),
                (1.0, 0.09),
                (0.56, 0.09),
                (0.64, -0.3),
                (0.5, -0.6),
            ]);
            solid(&mut p, &edge, &dark, Tone::Rock);
            turf(&mut p, -0.88, 0.88, -0.94, Tone::Meadow);
            let mouth = soft(&[
                (-0.52, 0.12),
                (-0.48, -0.26),
                (-0.24, -0.56),
                (0.06, -0.62),
                (0.34, -0.44),
                (0.48, -0.14),
                (0.5, 0.12),
            ]);
            p.shape(&mouth, Tone::Ink, INK);
            p.area(
                &closed(&[(-0.5, 0.12), (-0.2, -0.04), (0.2, -0.04), (0.5, 0.12), (0.3, 0.32), (-0.3, 0.32)]),
                Tone::Deep,
            );
            boat(&mut p, pos2(-0.06, 0.1), 0.28, None);
            p.line(&way(&[(0.16, 0.06), (0.16, -0.2)]), 0.03, Tone::Wood);
            p.area(&Pen::oval(pos2(0.16, -0.22), vec2(0.1, 0.1)), Tone::Autumn);
            p.area(&Pen::oval(pos2(0.16, -0.22), vec2(0.055, 0.055)), Tone::Gold);
            cracks(&mut p, &[(-0.76, -0.6), (-0.7, -0.24), (0.68, -0.64), (0.74, -0.2)]);
            froth(&mut p, -0.76, 0.12, 0.4, 0.07);
            froth(&mut p, 0.76, 0.12, 0.4, 0.07);
            ripple(&mut p, 0.1, 0.34, 0.3, Tone::Foam);
        }
        // A causeway of basalt columns that goes down into the sea.
        _ => {
            shoal(&mut p, 0.1, 0.24, 1.15, 0.3);
            let rows: [(f32, &[f32]); 3] = [
                (0.0, &[1.02, 1.14, 0.96, 0.84, 0.88, 0.62, 0.44, 0.3, 0.18]),
                (0.14, &[0.86, 0.92, 0.7, 0.74, 0.5, 0.42, 0.24, 0.16, 0.1]),
                (0.28, &[0.62, 0.52, 0.56, 0.36, 0.28, 0.16, 0.12, 0.08, 0.05]),
            ];
            for (row, (y, highs)) in rows.into_iter().enumerate() {
                for (i, high) in highs.iter().enumerate() {
                    let (x, r) = (-0.94 + i as f32 * 0.215 + (row % 2) as f32 * 0.107, 0.118);
                    let corner = |k: usize| {
                        let a = k as f32 / 6.0 * TAU;
                        vec2(a.cos() * r, a.sin() * r * 0.5)
                    };
                    let top = pos2(x, y - high);
                    let low = vec2(0.0, *high);
                    let front = [top + corner(3), top + corner(2), top + corner(1), top + corner(0)];
                    let body: Vec<_> =
                        front.iter().copied().chain(front.iter().rev().map(|a| *a + low)).collect();
                    p.shape(&body, Tone::DarkRock, 0.03);
                    p.area(&[front[2], front[3], front[3] + low, front[2] + low], shade(Tone::DarkRock));
                    p.line(&[front[2], front[2] + low], 0.02, Tone::Ink);
                    let lid: Vec<_> = (0..6).map(|k| top + corner(k)).collect();
                    p.shape(&lid, Tone::Rock, 0.03);
                }
            }
            froth(&mut p, 0.0, 0.33, 1.9, 0.075);
            ripple(&mut p, 0.3, 0.44, 0.3, Tone::Foam);
        }
    }
    p.done()
}
