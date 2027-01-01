//! More of what people dig out of the ground: stone, gems of the dwarves, gold of the rivers.

use super::pen::Pen;
use super::temple_props::*;
use crate::theme::Tone;

pub fn draw(p: &mut Pen, n: usize) {
    match n {
        // A quarry with its crane.
        8 => {
            let edge = [
                (-1.4, 0.0),
                (1.3, 0.0),
                (1.3, 0.24),
                (0.56, 0.24),
                (0.56, 0.56),
                (0.1, 0.56),
                (0.1, 0.94),
                (-0.36, 0.94),
                (-0.36, 1.34),
                (-1.4, 1.34),
            ];
            p.under(&way(&edge), Tone::Wall);
            // The steps have light above and shade in front.
            for (l, r, y, h) in [
                (-1.4, -0.36, 0.94, 0.32),
                (-1.4, 0.1, 0.56, 0.3),
                (-1.4, 0.56, 0.24, 0.24),
                (-1.4, 1.3, 0.0, 0.16),
            ] {
                patch(p, (l + r) / 2.0, y, r - l, h, Tone::Rock);
                stroke(p, &[(l, y + h), (r, y + h)], FINE, Tone::Ink);
                stroke(p, &[(l, y), (r, y)], FINE, Tone::Ink);
            }
            for (x, y, h) in [
                (-1.0, 0.94, 0.32),
                (-0.66, 0.94, 0.32),
                (-1.16, 0.56, 0.3),
                (-0.74, 0.56, 0.3),
                (-0.3, 0.56, 0.3),
                (-0.96, 0.24, 0.24),
                (-0.5, 0.24, 0.24),
                (-0.04, 0.24, 0.24),
                (0.3, 0.24, 0.24),
                (-0.7, 0.0, 0.16),
                (0.0, 0.0, 0.16),
            ] {
                stroke(p, &[(x, y), (x, y + h)], FINE, Tone::DarkRock);
            }
            p.ring(&way(&edge), INK, Tone::Ink);
            p.conifer(at(-1.12, 1.32), 0.56, Tone::DarkLeaf, false);
            p.leafy(at(-0.76, 1.32), 0.5, Tone::Leaf);
            // The crane with a block at its rope.
            beam(p, &[(0.98, 0.24), (0.98, 1.3)], 0.09, Tone::Wood);
            beam(p, &[(1.24, 0.24), (0.98, 0.8)], 0.06, Tone::Wood);
            beam(p, &[(1.16, 0.96), (0.28, 1.62)], 0.09, Tone::Wood);
            stroke(p, &[(0.98, 1.3), (0.36, 1.58)], FINE, Tone::Ink);
            stroke(p, &[(0.34, 1.56), (0.34, 1.16)], 0.035, Tone::Ink);
            wheel(p, 1.02, 0.72, 0.2, Tone::Earth);
            stroke(p, &[(0.18, 1.0), (0.34, 1.18), (0.5, 1.0)], FINE, Tone::Ink);
            wall(p, 0.34, 0.74, 0.44, 0.27, Tone::Wall, INK);
            wall(p, 0.56, -0.12, 0.46, 0.26, Tone::Wall, INK);
            wall(p, 1.06, -0.12, 0.42, 0.24, Tone::Wall, INK);
            miner(p, -0.14, 0.56, 0.42, 1.0, Tone::Roof);
            miner(p, 0.08, -0.06, 0.42, -1.0, Tone::Deep);
        }
        // A shaft with its winch and bucket.
        9 => {
            p.part = 0.6;
            ground(p, 0.0, 0.0, (1.16, 0.18), Tone::Meadow);
            for s in [-1.0, 1.0] {
                beam(p, &[(s * 0.62, 0.1), (s * 0.62, 1.46)], 0.11, Tone::Wood);
            }
            disc(p, 0.0, 0.4, (0.56, 0.13), Tone::Ink, INK);
            stroke(p, &[(0.0, 1.0), (0.0, 0.72)], 0.05, Tone::Ink);
            bow(p, &[(-0.16, 0.62), (0.0, 0.78), (0.16, 0.62)], 0.035, Tone::Ink);
            stones(p, &[(-0.08, 0.64, 0.09), (0.08, 0.64, 0.08)], Tone::Gold);
            turned(p, 0.0, 0.34, (0.4, 0.3), &[(0.72, 0.0), (1.0, 1.0)], Tone::Earth, FINE);
            stroke(p, &[(-0.17, 0.54), (0.17, 0.54)], 0.035, Tone::Iron);
            // The round wall of stones.
            let front =
                Pen::smooth(&way(&[(-0.58, 0.4), (-0.4, 0.31), (0.0, 0.27), (0.4, 0.31), (0.58, 0.4)]));
            let low =
                Pen::smooth(&way(&[(0.62, 0.0), (0.42, -0.1), (0.0, -0.14), (-0.42, -0.1), (-0.62, 0.0)]));
            p.under(&[front.clone(), low.clone()].concat(), Tone::Rock);
            p.area(&[&front[18..], &low[..10]].concat(), Tone::DarkRock);
            for (y, from) in [(0.13, 0), (0.26, 1)] {
                bow(
                    p,
                    &[(-0.6, y + 0.12 - 0.05), (0.0, y - 0.05 - 0.03), (0.6, y + 0.12 - 0.05)],
                    FINE,
                    Tone::Ink,
                );
                for k in 0..4 {
                    let x = -0.45 + k as f32 * 0.24 + from as f32 * 0.11;
                    let y = y + x * x * 0.3 - 0.08;
                    stroke(p, &[(x, y), (x, y - 0.12)], FINE, Tone::Ink);
                }
            }
            p.ring(&[front, low].concat(), INK, Tone::Ink);
            // The drum with the rope, and its crank.
            beam(p, &[(-0.72, 1.06), (0.78, 1.06)], 0.07, Tone::Iron);
            slab(p, 0.0, 0.95, 0.72, 0.22, Tone::Earth, FINE);
            for k in 0..6 {
                let x = -0.14 + k as f32 * 0.06;
                stroke(p, &[(x, 0.96), (x + 0.02, 1.16)], 0.03, Tone::Wall);
            }
            beam(p, &[(0.8, 1.06), (0.84, 0.8), (1.02, 0.8)], 0.06, Tone::Iron);
            lit(
                p,
                &[(-0.98, 1.38), (0.98, 1.38), (0.66, 1.84), (-0.66, 1.84)],
                &[(0.5, 1.38), (0.98, 1.38), (0.66, 1.84), (0.4, 1.84)],
                Tone::Roof,
                INK,
            );
            for x in [-0.6, -0.2, 0.2, 0.6] {
                stroke(p, &[(x, 1.4), (x * 0.76, 1.82)], FINE, Tone::DarkEarth);
            }
            stones(p, &[(-0.84, 0.0, 0.14), (-1.02, -0.04, 0.1), (0.86, -0.02, 0.13)], Tone::Rock);
        }
        // A mine that has fallen in.
        10 => {
            let edge = [
                (-1.3, 0.0),
                (1.3, 0.0),
                (1.2, 0.5),
                (0.96, 0.94),
                (0.6, 1.34),
                (0.3, 1.22),
                (0.06, 1.0),
                (-0.2, 1.26),
                (-0.6, 1.4),
                (-0.96, 1.0),
                (-1.2, 0.5),
            ];
            lit(
                p,
                &edge,
                &[(0.86, 0.0), (1.3, 0.0), (1.2, 0.5), (0.96, 0.94), (0.6, 1.34), (0.64, 1.0), (0.84, 0.6)],
                Tone::Earth,
                INK,
            );
            flat(p, &[(-0.64, 0.0), (0.66, 0.0), (0.56, 0.7), (0.2, 0.86), (-0.5, 0.94)], Tone::Ink);
            // The timbers are broken.
            beam(p, &[(-0.6, 0.0), (-0.54, 0.92)], 0.12, Tone::Wood);
            beam(p, &[(0.66, 0.0), (0.44, 0.54)], 0.12, Tone::Wood);
            beam(p, &[(-0.74, 0.96), (0.06, 0.72)], 0.13, Tone::Wood);
            poly(p, &[(0.0, 0.66), (0.14, 0.58), (0.12, 0.7), (0.2, 0.72), (0.06, 0.82)], Tone::Sand, FINE);
            beam(p, &[(0.74, 0.9), (0.24, 0.34)], 0.13, Tone::Wood);
            stones(
                p,
                &[
                    (-0.1, 0.52, 0.17),
                    (0.2, 0.42, 0.16),
                    (-0.34, 0.34, 0.19),
                    (0.02, 0.28, 0.2),
                    (0.4, 0.2, 0.19),
                    (-0.5, 0.06, 0.2),
                    (-0.16, 0.06, 0.22),
                    (0.22, 0.02, 0.2),
                    (0.58, 0.0, 0.18),
                    (0.88, -0.04, 0.12),
                    (-0.84, -0.04, 0.13),
                ],
                Tone::Rock,
            );
            stones(p, &[(0.06, 1.0, 0.15), (-0.14, 1.12, 0.1), (0.3, 1.1, 0.11)], Tone::Rock);
            // Who comes here is warned.
            stroke(p, &[(-1.1, -0.12), (-1.06, 0.66)], 0.07, Tone::Ink);
            poly(p, &[(-1.36, 0.34), (-0.8, 0.38), (-0.82, 0.74), (-1.38, 0.7)], Tone::Sand, INK);
            skull(p, -1.09, 0.41, 0.25);
            lit(
                p,
                &[(0.9, 0.02), (1.3, 0.14), (1.24, 0.4), (0.82, 0.3)],
                &[(0.9, 0.02), (1.3, 0.14), (1.28, 0.24), (0.88, 0.12)],
                Tone::Iron,
                FINE,
            );
            disc(p, 1.0, -0.02, (0.09, 0.09), Tone::DarkRock, FINE);
            disc(p, 1.26, 0.06, (0.09, 0.09), Tone::DarkRock, FINE);
        }
        // A heap of ore and a wheelbarrow.
        11 => {
            p.part = 0.6;
            let heap = [
                (-1.3, 0.0),
                (0.66, 0.0),
                (0.4, 0.42),
                (0.06, 0.8),
                (-0.26, 1.04),
                (-0.56, 0.84),
                (-0.96, 0.46),
            ];
            lit(
                p,
                &heap,
                &[(0.1, 0.0), (0.66, 0.0), (0.4, 0.42), (0.06, 0.8), (-0.26, 1.04), (-0.06, 0.5)],
                Tone::DarkEarth,
                INK,
            );
            let rows: [(f32, &[f32]); 4] = [
                (0.84, &[-0.26]),
                (0.58, &[-0.5, -0.06]),
                (0.32, &[-0.78, -0.34, 0.12]),
                (0.06, &[-1.08, -0.62, -0.16, 0.34]),
            ];
            for (k, (y, xs)) in rows.into_iter().enumerate() {
                for (i, x) in xs.iter().enumerate() {
                    let color = [Tone::Rock, Tone::Autumn, Tone::DarkRock][(k + i) % 3];
                    p.stone(at(*x, y), 0.21, color);
                }
            }
            for (x, y) in [(-0.3, 0.88), (-0.84, 0.36), (0.1, 0.34), (-0.16, 0.1), (-0.5, 0.62)] {
                disc(p, x, y, (0.045, 0.035), Tone::Gold, FINE * 0.7);
            }
            // The barrow.
            beam(p, &[(0.72, 0.3), (1.72, 0.52)], 0.07, Tone::Wood);
            beam(p, &[(1.32, 0.4), (1.4, 0.0)], 0.07, Tone::Wood);
            for (x, y, r) in [(0.92, 0.72, 0.13), (1.26, 0.72, 0.13), (1.08, 0.8, 0.15)] {
                p.stone(at(x, y), r, Tone::Autumn);
            }
            lit(
                p,
                &[(0.68, 0.74), (1.56, 0.68), (1.34, 0.32), (0.86, 0.32)],
                &[(1.3, 0.7), (1.56, 0.68), (1.34, 0.32), (1.18, 0.32)],
                Tone::Earth,
                INK,
            );
            wheel(p, 0.76, 0.19, 0.19, Tone::Iron);
        }
        // Pick and shovel, crossed below a miner's helmet.
        12 => {
            p.part = 0.4;
            shovel(p, (0.84, -0.9), (-0.72, 0.78), 0.56);
            pick(p, (-0.84, -0.9), (0.66, 0.7), 1.1);
            // The helmet with its lamp.
            round(p, 0.0, 0.26, (1.0, 0.56), &DOME, Tone::Gold, INK);
            poly(p, &[(-0.1, 0.28), (0.1, 0.28), (0.07, 0.86), (-0.07, 0.86)], Tone::Gold, FINE);
            poly(p, &[(-0.66, 0.16), (0.66, 0.16), (0.52, 0.3), (-0.52, 0.3)], Tone::Gold, INK);
            disc(p, 0.0, 0.46, (0.17, 0.17), Tone::Iron, INK);
            disc(p, 0.0, 0.46, (0.1, 0.1), Tone::Snow, FINE);
        }
        // Somebody who washes gold out of a river.
        13 => {
            flat(
                p,
                &[
                    (-1.5, 0.3),
                    (-0.8, 0.42),
                    (0.1, 0.34),
                    (0.8, 0.44),
                    (1.5, 0.34),
                    (1.5, -0.3),
                    (0.6, -0.42),
                    (-0.5, -0.36),
                    (-1.5, -0.44),
                ],
                Tone::Sea,
            );
            p.waves(at(0.3, -0.06), eframe::egui::vec2(0.9, 0.26), 9, 0.14, Tone::Foam);
            soft(
                p,
                &[(-1.5, 0.24), (-1.5, 0.5), (-0.8, 0.56), (-0.1, 0.36), (-0.3, 0.1), (-0.9, 0.06)],
                Tone::Dune,
                FINE,
            );
            p.conifer(at(-1.32, 0.46), 0.9, Tone::DarkLeaf, false);
            // The wooden channel on its legs.
            for (x, y) in [(0.66, 0.64), (1.3, 0.86)] {
                beam(p, &[(x - 0.1, 0.1), (x, y)], 0.06, Tone::Wood);
                beam(p, &[(x + 0.12, 0.1), (x, y)], 0.06, Tone::Wood);
            }
            poly(p, &[(0.3, 0.5), (1.5, 0.9), (1.5, 1.08), (0.3, 0.68)], Tone::Earth, INK);
            stroke(p, &[(0.34, 0.7), (1.48, 1.08)], 0.05, Tone::Shallow);
            bow(p, &[(0.34, 0.66), (0.2, 0.54), (0.16, 0.16)], 0.08, Tone::Foam);
            // He kneels at the bank with his pan.
            soft(
                p,
                &[(-0.94, 0.3), (-0.3, 0.28), (-0.22, 0.44), (-0.4, 0.56), (-0.7, 0.62), (-0.96, 0.5)],
                Tone::Blue,
                INK,
            );
            lit(
                p,
                &[(-0.92, 0.5), (-0.5, 0.5), (-0.34, 0.96), (-0.44, 1.08), (-0.74, 1.04), (-0.92, 0.8)],
                &[(-0.66, 0.5), (-0.5, 0.5), (-0.34, 0.96), (-0.44, 1.08), (-0.56, 0.9)],
                Tone::Lava,
                INK,
            );
            turned(p, 0.0, 0.34, (0.6, 0.15), &[(0.6, 0.0), (1.0, 1.0)], Tone::Iron, INK);
            for (x, y) in [(-0.12, 0.51), (0.02, 0.53), (0.13, 0.51)] {
                disc(p, x, y, (0.055, 0.045), Tone::Gold, FINE * 0.7);
            }
            beam(p, &[(-0.5, 0.94), (-0.42, 0.66), (-0.24, 0.5)], 0.11, Tone::Lava);
            dot(p, -0.24, 0.49, 0.06, Tone::Skin);
            disc(p, -0.44, 1.2, (0.16, 0.17), Tone::Skin, FINE);
            soft(
                p,
                &[(-0.5, 1.12), (-0.3, 1.14), (-0.3, 1.0), (-0.42, 0.94), (-0.54, 1.02)],
                Tone::Rock,
                FINE,
            );
            dot(p, -0.34, 1.23, 0.02, Tone::Ink);
            poly(
                p,
                &[(-0.8, 1.24), (-0.1, 1.3), (-0.24, 1.38), (-0.32, 1.54), (-0.58, 1.52), (-0.64, 1.34)],
                Tone::Wood,
                INK,
            );
            stones(
                p,
                &[(-1.1, -0.16, 0.15), (0.9, -0.22, 0.14), (1.14, -0.16, 0.1), (0.5, 0.06, 0.1)],
                Tone::Rock,
            );
        }
        // The gate of a dwarf mine, as high as the mountain.
        14 => {
            let edge = [
                (-1.4, 0.0),
                (1.4, 0.0),
                (1.2, 0.7),
                (1.04, 1.0),
                (0.9, 1.6),
                (0.56, 1.84),
                (0.34, 2.3),
                (0.06, 2.52),
                (-0.24, 2.14),
                (-0.6, 1.94),
                (-0.8, 1.4),
                (-1.08, 1.06),
                (-1.2, 0.6),
            ];
            lit(
                p,
                &edge,
                &[
                    (0.9, 0.0),
                    (1.4, 0.0),
                    (1.2, 0.7),
                    (1.04, 1.0),
                    (0.9, 1.6),
                    (0.56, 1.84),
                    (0.34, 2.3),
                    (0.06, 2.52),
                    (0.16, 2.0),
                    (0.66, 1.3),
                ],
                Tone::DarkRock,
                INK,
            );
            flat(
                p,
                &[(0.34, 2.3), (0.06, 2.52), (-0.24, 2.14), (-0.06, 2.2), (0.04, 2.08), (0.16, 2.24)],
                Tone::Snow,
            );
            stroke(p, &[(0.34, 2.3), (0.06, 2.52), (-0.24, 2.14)], INK, Tone::Ink);
            // The carved frame, with corners, as dwarves like it.
            poly(
                p,
                &[(-0.74, 0.0), (0.74, 0.0), (0.74, 1.3), (0.44, 1.66), (-0.44, 1.66), (-0.74, 1.3)],
                Tone::Rock,
                INK,
            );
            poly(
                p,
                &[(-0.42, 0.0), (0.42, 0.0), (0.42, 0.86), (0.24, 1.08), (-0.24, 1.08), (-0.42, 0.86)],
                Tone::Gold,
                INK,
            );
            poly(
                p,
                &[(-0.3, 0.0), (0.3, 0.0), (0.3, 0.8), (0.16, 0.96), (-0.16, 0.96), (-0.3, 0.8)],
                Tone::Lava,
                FINE,
            );
            poly(
                p,
                &[(-0.17, 0.0), (0.17, 0.0), (0.17, 0.62), (0.08, 0.72), (-0.08, 0.72), (-0.17, 0.62)],
                Tone::Ink,
                FINE,
            );
            // Hammer and anvil above the door.
            poly(
                p,
                &[
                    (-0.24, 1.36),
                    (-0.1, 1.24),
                    (-0.12, 1.16),
                    (0.12, 1.16),
                    (0.1, 1.24),
                    (0.24, 1.3),
                    (0.24, 1.36),
                ],
                Tone::Coal,
                FINE,
            );
            stroke(p, &[(0.0, 1.38), (0.0, 1.54)], 0.045, Tone::Ink);
            slab(p, 0.0, 1.47, 0.24, 0.11, Tone::Gold, FINE);
            for s in [-1.0, 1.0] {
                slab(p, s * 0.58, 0.0, 0.17, 1.24, Tone::DarkRock, FINE);
                for y in [0.3, 0.66, 1.02] {
                    poly(
                        p,
                        &[
                            (s * 0.58 - 0.07, y),
                            (s * 0.58, y - 0.09),
                            (s * 0.58 + 0.07, y),
                            (s * 0.58, y + 0.09),
                        ],
                        Tone::Gold,
                        FINE * 0.7,
                    );
                }
                // A dwarf of stone with his axe.
                let x = s * 1.0;
                wall(p, x, -0.06, 0.48, 0.18, Tone::Rock, FINE);
                let axe = x + s * 0.27;
                beam(p, &[(axe, 0.12), (axe, 0.9)], 0.045, Tone::Wood);
                poly(
                    p,
                    &[(axe - 0.03, 0.88), (axe + s * 0.17, 0.96), (axe + s * 0.17, 0.66), (axe - 0.03, 0.74)],
                    Tone::Iron,
                    FINE,
                );
                poly(
                    p,
                    &[(x - 0.21, 0.12), (x + 0.21, 0.12), (x + 0.24, 0.58), (x - 0.24, 0.58)],
                    Tone::Rock,
                    FINE,
                );
                disc(p, x, 0.66, (0.13, 0.13), Tone::Rock, FINE);
                poly(
                    p,
                    &[(x - 0.14, 0.64), (x + 0.14, 0.64), (x + 0.1, 0.38), (x, 0.24), (x - 0.1, 0.38)],
                    Tone::Wall,
                    FINE,
                );
                round(p, x, 0.69, (0.32, 0.2), &DOME, Tone::Iron, FINE);
            }
            steps(p, 0.0, -0.18, 1.5, 2, Tone::Rock);
        }
        // A mining village below its mine.
        _ => {
            let edge = [
                (-1.5, 0.0),
                (1.5, 0.0),
                (1.28, 0.5),
                (1.0, 0.86),
                (0.84, 1.3),
                (0.46, 1.66),
                (0.2, 1.5),
                (-0.14, 1.24),
                (-0.5, 1.02),
                (-1.0, 0.6),
            ];
            lit(
                p,
                &edge,
                &[
                    (1.0, 0.0),
                    (1.5, 0.0),
                    (1.28, 0.5),
                    (1.0, 0.86),
                    (0.84, 1.3),
                    (0.46, 1.66),
                    (0.56, 1.2),
                    (0.84, 0.7),
                ],
                Tone::Rock,
                INK,
            );
            portal(p, 0.34, 0.76, 0.42, 0.42);
            // The track on its trestle, down to the sheds.
            for (x, y) in [(0.06, 0.66), (-0.3, 0.56), (-0.66, 0.46)] {
                beam(p, &[(x - 0.05, 0.1), (x, y)], 0.045, Tone::Wood);
                beam(p, &[(x + 0.09, 0.1), (x, y)], 0.045, Tone::Wood);
            }
            beam(p, &[(-0.9, 0.42), (0.14, 0.72), (0.62, 0.73)], 0.07, Tone::Earth);
            cart(p, -0.2, 0.63, 0.34, Tone::Gold);
            p.conifer(at(1.02, 0.6), 0.6, Tone::DarkLeaf, false);
            p.conifer(at(1.24, 0.34), 0.66, Tone::DarkLeaf, false);
            smoke(p, -1.18, 0.98, 0.5);
            slab(p, -1.18, 0.5, 0.13, 0.42, Tone::DarkRock, FINE);
            for (x, y, s, roof) in [
                (-1.5, 0.06, 0.64, Tone::Roof),
                (0.5, 0.1, 0.56, Tone::Earth),
                (-0.56, -0.1, 0.66, Tone::Earth),
                (0.3, -0.24, 0.72, Tone::Roof),
            ] {
                p.house(at(x, y), s, roof);
            }
            miner(p, -0.78, -0.24, 0.42, 1.0, Tone::Deep);
            stones(p, &[(1.24, 0.0, 0.14), (1.42, -0.04, 0.1), (-1.02, -0.1, 0.09)], Tone::Rock);
        }
    }
}
