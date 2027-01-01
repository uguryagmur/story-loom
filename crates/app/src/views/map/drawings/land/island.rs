//! Ten more islands: shapes from the air, rocks from the side, and two from fairy tales.

use super::{
    continent_props::{
        bow, dot, gull, mass, puffs, raised, ribbon, scaled, shallows, shore, surf, swell, ticks, up,
    },
    edge::{closed, rugged},
    pen::{Art, Pen},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};

/// How wide an outline is; the islands are about 2 wide.
const W: f32 = 0.034;
const ROCK: [Tone; 2] = [Tone::Rock, Tone::DarkRock];

/// A rock that stands in the sea, with grass on it: middle, half width, height.
fn stack(p: &mut Pen, x: f32, y: f32, w: f32, h: f32) {
    let q = |list: &[(f32, f32)]| up(&list.iter().map(|(a, b)| (x + a * w, y + b * h)).collect::<Vec<_>>());
    let edge = q(&[
        (-1.0, 0.0),
        (-0.78, 0.2),
        (-0.86, 0.42),
        (-0.66, 0.6),
        (-0.74, 0.84),
        (-0.6, 1.0),
        (0.55, 1.0),
        (0.72, 0.8),
        (0.62, 0.6),
        (0.84, 0.36),
        (0.76, 0.18),
        (1.0, 0.0),
    ]);
    let dark = q(&[
        (0.55, 1.0),
        (0.72, 0.8),
        (0.62, 0.6),
        (0.84, 0.36),
        (0.76, 0.18),
        (1.0, 0.0),
        (0.15, 0.0),
        (0.3, 0.3),
        (0.05, 0.55),
        (0.2, 0.9),
    ]);
    mass(p, &edge, &dark, ROCK, W);
    for (a, b) in [(-0.45, 0.7), (-0.5, 0.35), (-0.15, 0.5)] {
        p.line(&q(&[(a, b), (a + 0.1, b - 0.16)]), W * 0.5, Tone::Ink);
    }
    let grass = q(&[
        (-0.78, 0.94),
        (-0.55, 1.03),
        (-0.1, 1.07),
        (0.4, 1.05),
        (0.74, 0.94),
        (0.42, 0.9),
        (0.2, 0.84),
        (-0.1, 0.91),
        (-0.4, 0.85),
    ]);
    p.shape(&grass, Tone::Leaf, W * 0.8);
}

pub fn island(n: usize) -> Art {
    let mut p = Pen::new(112, n);
    p.part = [1.0, 0.9, 0.6, 1.0, 0.55, 0.9, 1.0, 0.7, 0.7, 1.0][n];
    match n {
        // Shaped like a skull: two lakes are its eyes, bays between its teeth.
        0 => {
            let half = [
                (0.3, -0.98),
                (0.68, -0.78),
                (0.9, -0.4),
                (0.88, 0.0),
                (0.7, 0.26),
                (0.52, 0.36),
                (0.52, 0.72),
                (0.42, 0.88),
                (0.32, 0.78),
                (0.28, 0.58),
                (0.23, 0.8),
                (0.13, 0.93),
                (0.05, 0.8),
            ];
            let other = half.iter().rev().map(|(x, y)| (-x, *y));
            let middle = [(0.0, 0.58)];
            let all: Vec<_> = half.into_iter().chain(middle).chain(other).collect();
            let edge = rugged(&mut p, &closed(&all), 0.025);
            shallows(&mut p, std::slice::from_ref(&edge), W * 0.6);
            shore(&mut p, &edge, Tone::Sand, W);
            let eyes: [&[(f32, f32)]; 3] = [
                &[(-0.6, -0.2), (-0.38, -0.34), (-0.15, -0.18), (-0.2, 0.06), (-0.45, 0.12), (-0.62, 0.02)],
                &[(0.6, -0.2), (0.38, -0.34), (0.15, -0.18), (0.2, 0.06), (0.45, 0.12), (0.62, 0.02)],
                &[(0.0, 0.14), (0.12, 0.34), (0.0, 0.31), (-0.12, 0.34)],
            ];
            for eye in eyes {
                p.shape(&closed(eye), Tone::Deep, W * 0.8);
            }
            p.palm(pos2(-0.2, -0.5), 0.36, -0.15);
            p.palm(pos2(0.08, -0.46), 0.42, 0.12);
        }
        // A heart with a green middle, for lovers and poets.
        1 => {
            let heart = closed(&[
                (0.0, -0.5),
                (0.22, -0.78),
                (0.58, -0.84),
                (0.9, -0.6),
                (0.94, -0.22),
                (0.72, 0.16),
                (0.36, 0.52),
                (0.0, 0.92),
                (-0.36, 0.52),
                (-0.72, 0.16),
                (-0.94, -0.22),
                (-0.9, -0.6),
                (-0.58, -0.84),
                (-0.22, -0.78),
            ]);
            let edge = rugged(&mut p, &heart, 0.02);
            shallows(&mut p, std::slice::from_ref(&edge), W * 0.6);
            shore(&mut p, &edge, Tone::Sand, W);
            p.area(&scaled(&heart, pos2(0.0, -0.1), 0.76), Tone::Leaf);
            for (x, y) in [(-0.48, -0.25), (0.46, -0.3), (-0.12, 0.05), (0.2, 0.16)] {
                p.leafy(pos2(x, y), 0.4, Tone::DarkLeaf);
            }
        }
        // A steep rock, and what is left of the castle on it.
        2 => {
            surf(&mut p, pos2(0.0, 0.05), vec2(1.25, 0.34));
            let rock = [
                (-0.95, 0.0),
                (-0.82, 0.2),
                (-0.86, 0.38),
                (-0.6, 0.55),
                (-0.5, 0.78),
                (0.5, 0.78),
                (0.62, 0.52),
                (0.84, 0.36),
                (0.78, 0.16),
                (0.98, 0.0),
                (0.4, -0.08),
                (-0.4, -0.08),
            ];
            let dark = [
                (0.5, 0.78),
                (0.62, 0.52),
                (0.84, 0.36),
                (0.78, 0.16),
                (0.98, 0.0),
                (0.4, -0.08),
                (0.18, -0.08),
                (0.32, 0.25),
                (0.18, 0.5),
                (0.26, 0.78),
            ];
            // The walls behind the grass: a broken tower, a gate, a stump.
            let tower = [
                (-0.42, 0.7),
                (-0.42, 1.55),
                (-0.3, 1.5),
                (-0.24, 1.62),
                (-0.12, 1.4),
                (-0.04, 1.34),
                (-0.04, 0.7),
            ];
            let side = [(-0.14, 0.7), (-0.14, 1.43), (-0.12, 1.4), (-0.04, 1.34), (-0.04, 0.7)];
            let wall = [
                (-0.04, 0.7),
                (-0.04, 1.08),
                (0.1, 1.12),
                (0.2, 1.02),
                (0.34, 1.0),
                (0.4, 0.88),
                (0.48, 0.86),
                (0.48, 0.7),
            ];
            mass(&mut p, &up(&wall), &up(&wall[5..]), [Tone::Wall, Tone::Rock], W);
            mass(&mut p, &up(&tower), &up(&side), [Tone::Wall, Tone::Rock], W);
            p.area(&bow(&[(0.08, 0.7), (0.08, 0.86), (0.16, 0.95), (0.24, 0.86), (0.24, 0.7)]), Tone::Ink);
            p.area(&up(&[(-0.3, 1.12), (-0.3, 1.3), (-0.2, 1.3), (-0.2, 1.12)]), Tone::Ink);
            mass(&mut p, &up(&rock), &up(&dark), ROCK, W);
            let grass = [
                (-0.64, 0.72),
                (-0.3, 0.84),
                (0.1, 0.81),
                (0.4, 0.84),
                (0.64, 0.7),
                (0.4, 0.62),
                (0.2, 0.68),
                (-0.1, 0.6),
                (-0.35, 0.68),
            ];
            p.shape(&up(&grass), Tone::Leaf, W * 0.8);
            ticks(
                &mut p,
                &[
                    (-0.55, 0.42, 0.06, -0.18),
                    (-0.25, 0.48, 0.05, -0.2),
                    (-0.62, 0.15, 0.1, -0.1),
                    (-0.05, 0.3, 0.06, -0.18),
                ],
                W * 0.6,
            );
            gull(&mut p, 0.55, 1.35, 0.13);
            gull(&mut p, 0.82, 1.15, 0.1);
        }
        // A long narrow island before a coast, still water behind it and breakers in front.
        3 => {
            let strip = ribbon(&[
                (-1.5, -0.3, 0.03),
                (-1.1, 0.02, 0.13),
                (-0.4, 0.2, 0.15),
                (0.4, 0.2, 0.14),
                (1.1, 0.02, 0.14),
                (1.5, -0.3, 0.03),
            ]);
            let still = ribbon(&[
                (-1.5, -0.32, 0.04),
                (-0.75, 0.2, 0.16),
                (0.0, 0.34, 0.16),
                (0.75, 0.2, 0.16),
                (1.5, -0.32, 0.04),
            ]);
            p.area(&still, Tone::Shallow);
            shallows(&mut p, std::slice::from_ref(&strip), W * 0.6);
            shore(&mut p, &strip, Tone::Sand, W);
            p.area(
                &ribbon(&[(-1.0, 0.06, 0.02), (-0.4, 0.2, 0.06), (0.4, 0.2, 0.06), (1.0, 0.06, 0.02)]),
                Tone::Meadow,
            );
            for y in [-0.06, -0.2] {
                let far = 1.1 + y;
                p.line(
                    &bow(&[
                        (-far, y - 0.32),
                        (-far * 0.45, y - 0.04),
                        (far * 0.45, y - 0.04),
                        (far, y - 0.32),
                    ]),
                    W * 0.7,
                    Tone::Sea,
                );
            }
            p.palm(pos2(-0.72, -0.14), 0.5, -0.16);
            p.palm(pos2(-0.5, -0.18), 0.42, 0.14);
            for (i, (y, w)) in [(0.18, 0.1), (0.34, 0.09), (0.5, 0.08)].into_iter().enumerate() {
                let band =
                    [(0.62 - w, y), (0.62 + w, y), (0.63 + w - 0.02, y + 0.16), (0.61 - w + 0.02, y + 0.16)];
                p.shape(&up(&band), [Tone::Roof, Tone::Snow][i % 2], W * 0.6);
            }
            p.shape(&up(&[(0.56, 0.66), (0.68, 0.66), (0.68, 0.76), (0.56, 0.76)]), Tone::Gold, W * 0.6);
            p.shape(&up(&[(0.52, 0.76), (0.72, 0.76), (0.62, 0.9)]), Tone::Roof, W * 0.6);
        }
        // Steep towers of rock where the gulls breed.
        4 => {
            surf(&mut p, pos2(0.05, 0.04), vec2(1.2, 0.3));
            stack(&mut p, 0.1, 0.1, 0.3, 1.25);
            stack(&mut p, -0.5, 0.0, 0.36, 1.75);
            stack(&mut p, 0.68, -0.04, 0.26, 0.8);
            for (x, y, s) in [(0.25, 1.75, 0.15), (0.62, 1.5, 0.12), (0.7, 1.95, 0.11)] {
                gull(&mut p, x, y, s);
            }
            swell(&mut p, pos2(-0.95, 0.14), 0.8, W * 0.7, Tone::Sea);
            swell(&mut p, pos2(0.2, 0.2), 0.7, W * 0.7, Tone::Sea);
        }
        // White to the edge, where the ice breaks off into the sea.
        5 => {
            surf(&mut p, pos2(0.0, 0.2), vec2(1.3, 0.72));
            let edge = p.blob(pos2(0.0, -0.05), vec2(1.0, 0.44), 0.35, 44);
            raised(&mut p, &edge, 0.26, Tone::Snow, [Tone::Ice, Tone::Sea], W);
            p.peak(pos2(-0.62, 0.0), 0.95, 0.85, 0.6, ROCK);
            p.peak(pos2(0.05, 0.06), 0.62, 0.5, 0.6, ROCK);
            for (x, y, s) in [(-0.52, 0.16, 0.32), (-0.3, 0.22, 0.36), (0.56, 0.14, 0.34)] {
                p.conifer(pos2(x, y), s, Tone::DarkLeaf, true);
            }
            for (x, y, r) in [(-0.95, 0.62, 0.14), (0.98, 0.56, 0.16), (0.3, 0.78, 0.12)] {
                let floe = p.blob(pos2(x, y), vec2(r, r * 0.45), 0.3, 12);
                raised(&mut p, &floe, 0.06, Tone::Snow, [Tone::Ice, Tone::Sea], W * 0.7);
            }
        }
        // Two islands that a bar of sand ties together at low tide.
        6 => {
            let both = closed(&[
                (-1.1, 0.0),
                (-0.98, -0.34),
                (-0.6, -0.46),
                (-0.3, -0.28),
                (-0.1, -0.07),
                (0.16, -0.05),
                (0.36, -0.2),
                (0.66, -0.3),
                (0.96, -0.1),
                (1.0, 0.22),
                (0.68, 0.4),
                (0.36, 0.28),
                (0.14, 0.09),
                (-0.1, 0.07),
                (-0.28, 0.26),
                (-0.6, 0.42),
                (-0.95, 0.32),
            ]);
            let edge = rugged(&mut p, &both, 0.025);
            shallows(&mut p, std::slice::from_ref(&edge), W * 0.6);
            shore(&mut p, &edge, Tone::Sand, W);
            for (x, y, r) in [(-0.67, 0.0, 0.33), (0.66, 0.06, 0.25)] {
                let green = p.blob(pos2(x, y), vec2(r, r * 0.84), 0.2, 30);
                p.area(&green, Tone::Meadow);
            }
            p.peak(pos2(-0.98, 0.1), 0.6, 0.55, 0.0, [Tone::Earth, Tone::DarkEarth]);
            p.leafy(pos2(-0.45, 0.2), 0.3, Tone::DarkLeaf);
            p.leafy(pos2(0.56, 0.12), 0.42, Tone::Leaf);
            p.leafy(pos2(0.76, 0.2), 0.38, Tone::DarkLeaf);
        }
        // The old turtle that sailors take for land.
        7 => {
            let fin = bow(&[
                (-0.45, 0.05),
                (-0.62, -0.1),
                (-0.72, -0.34),
                (-0.5, -0.3),
                (-0.2, -0.12),
                (-0.05, 0.05),
            ]);
            p.shape(&fin, Tone::DarkLeaf, W);
            p.shape(
                &bow(&[(0.5, 0.05), (0.72, -0.08), (0.95, -0.3), (1.0, -0.1), (0.85, 0.08)]),
                Tone::DarkLeaf,
                W,
            );
            let head = [
                (-0.7, 0.02),
                (-0.95, 0.06),
                (-1.12, 0.2),
                (-1.32, 0.2),
                (-1.46, 0.32),
                (-1.4, 0.5),
                (-1.2, 0.56),
                (-1.02, 0.46),
                (-0.88, 0.32),
                (-0.66, 0.28),
            ];
            p.shape(&bow(&head), Tone::Leaf, W);
            p.area(&dot(pos2(-1.24, -0.42), vec2(0.04, 0.045)), Tone::Ink);
            p.line(&bow(&[(-1.42, 0.3), (-1.3, 0.3), (-1.2, 0.34)]), W * 0.6, Tone::Ink);
            let shell = bow(&[
                (-0.95, 0.05),
                (-0.8, 0.38),
                (-0.45, 0.66),
                (0.0, 0.76),
                (0.45, 0.66),
                (0.82, 0.38),
                (0.98, 0.05),
            ]);
            let dark =
                bow(&[(0.45, 0.66), (0.82, 0.38), (0.98, 0.05), (0.6, 0.05), (0.56, 0.3), (0.38, 0.55)]);
            for (i, x) in [-0.5, -0.24, 0.3, 0.55].into_iter().enumerate() {
                let y = -0.58 - 0.1 * f32::from(u8::from(i == 1 || i == 2));
                p.leafy(pos2(x, y), 0.44 + 0.06 * (i % 2) as f32, [Tone::Leaf, Tone::DarkLeaf][i % 2]);
            }
            p.house(pos2(-0.12, -0.75), 0.28, Tone::Roof);
            mass(&mut p, &shell, &dark, [Tone::Earth, Tone::DarkEarth], W);
            let plates: [&[(f32, f32)]; 6] = [
                &[
                    (-0.2, 0.52),
                    (0.2, 0.52),
                    (0.3, 0.3),
                    (0.16, 0.1),
                    (-0.16, 0.1),
                    (-0.3, 0.3),
                    (-0.2, 0.52),
                ],
                &[(-0.3, 0.3), (-0.58, 0.3), (-0.68, 0.1)],
                &[(0.3, 0.3), (0.58, 0.3), (0.68, 0.1)],
                &[(-0.58, 0.3), (-0.68, 0.42)],
                &[(0.58, 0.3), (0.68, 0.44)],
                &[(0.2, 0.52), (0.26, 0.6)],
            ];
            plates.iter().for_each(|plate| p.line(&up(plate), W * 0.6, Tone::Ink));
            let grass = bow(&[
                (-0.72, 0.47),
                (-0.4, 0.69),
                (0.0, 0.78),
                (0.4, 0.69),
                (0.74, 0.46),
                (0.5, 0.54),
                (0.3, 0.52),
                (0.1, 0.62),
                (-0.1, 0.55),
                (-0.35, 0.6),
                (-0.5, 0.49),
                (-0.72, 0.47),
            ]);
            p.shape(&grass, Tone::Meadow, W * 0.8);
            swell(&mut p, pos2(-1.5, -0.02), 2.7, W * 1.2, Tone::Deep);
            swell(&mut p, pos2(-1.2, 0.1), 2.0, W * 1.2, Tone::Deep);
        }
        // An island that floats in the sky and loses its brook over the edge.
        8 => {
            let rock = [
                (-0.95, 0.0),
                (-0.78, -0.3),
                (-0.5, -0.42),
                (-0.42, -0.75),
                (-0.16, -0.85),
                (0.0, -1.3),
                (0.14, -0.95),
                (0.34, -0.8),
                (0.42, -0.5),
                (0.72, -0.36),
                (0.95, 0.0),
            ];
            let dark = [
                (0.0, -1.3),
                (0.14, -0.95),
                (0.34, -0.8),
                (0.42, -0.5),
                (0.72, -0.36),
                (0.95, 0.0),
                (0.4, -0.05),
                (0.2, -0.4),
                (0.1, -0.7),
            ];
            mass(&mut p, &up(&rock), &up(&dark), [Tone::Earth, Tone::DarkEarth], W);
            ticks(
                &mut p,
                &[
                    (-0.6, -0.2, 0.08, -0.14),
                    (-0.3, -0.3, 0.06, -0.25),
                    (-0.1, -0.6, 0.04, -0.25),
                    (0.05, -0.28, 0.05, -0.2),
                ],
                W * 0.6,
            );
            let top = p.blob(pos2(0.0, -0.02), vec2(1.0, 0.24), 0.16, 40);
            p.shape(&top, Tone::Meadow, W);
            p.area(&ribbon(&[(-0.1, 0.12, 0.03), (-0.3, 0.02, 0.05), (-0.42, -0.14, 0.09)]), Tone::Sea);
            p.shape(
                &up(&[(-0.52, -0.16), (-0.32, -0.18), (-0.34, -0.95), (-0.5, -0.9)]),
                Tone::Shallow,
                W * 0.6,
            );
            p.line(&up(&[(-0.42, -0.24), (-0.42, -0.8)]), W * 0.7, Tone::Foam);
            p.tower(pos2(0.1, -0.05), 0.24, 0.62, Some(Tone::Purple));
            p.leafy(pos2(0.52, 0.02), 0.6, Tone::DarkLeaf);
            p.leafy(pos2(-0.64, -0.02), 0.46, Tone::Leaf);
            p.stone(pos2(0.72, 0.78), 0.12, Tone::Earth);
            p.stone(pos2(-0.78, 0.72), 0.09, Tone::Earth);
            puffs(
                &mut p,
                &[(0.5, -1.16, 0.16, 0.1), (0.7, -1.1, 0.2, 0.14), (0.9, -1.17, 0.15, 0.09)],
                Tone::Snow,
                W * 0.7,
            );
        }
        // Where the treasure lies: a path of dashes to a red cross.
        _ => {
            let soft = closed(&[
                (-1.0, 0.1),
                (-0.85, -0.35),
                (-0.45, -0.4),
                (-0.25, -0.7),
                (0.2, -0.72),
                (0.4, -0.45),
                (0.85, -0.5),
                (1.05, -0.1),
                (0.75, 0.2),
                (0.8, 0.55),
                (0.35, 0.68),
                (0.1, 0.45),
                (-0.3, 0.5),
                (-0.55, 0.72),
                (-0.9, 0.5),
            ]);
            let edge = rugged(&mut p, &soft, 0.04);
            shallows(&mut p, std::slice::from_ref(&edge), W * 0.6);
            shore(&mut p, &edge, Tone::Sand, W);
            p.area(&scaled(&soft, pos2(0.0, -0.05), 0.68), Tone::Meadow);
            p.peak(pos2(-0.35, -0.16), 0.62, 0.62, 0.0, ROCK);
            let way: Vec<Pos2> = bow(&[
                (-0.62, -0.42),
                (-0.5, -0.14),
                (-0.2, -0.16),
                (0.1, -0.24),
                (0.34, -0.05),
                (0.52, 0.0),
            ]);
            for step in way.chunks(4) {
                p.line(&step[..step.len().min(3)], W * 1.1, Tone::Ink);
            }
            for s in [-1.0, 1.0] {
                p.line(&[pos2(0.62, -0.12 * s - 0.04), pos2(0.86, 0.12 * s - 0.04)], W * 2.2, Tone::Lava);
            }
            p.palm(pos2(-0.66, 0.04), 0.46, -0.14);
            p.palm(pos2(0.34, 0.52), 0.4, -0.12);
            p.stone(pos2(-0.02, 0.24), 0.1, Tone::Rock);
        }
    }
    p.done()
}
