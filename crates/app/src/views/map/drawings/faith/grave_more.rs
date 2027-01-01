//! More places where the dead rest: old peoples, plague and battle.

use super::pen::Pen;
use super::temple_props::*;
use crate::theme::Tone;

pub fn draw(p: &mut Pen, n: usize) {
    match n {
        // A ship burial: the mound is cut open.
        8 => {
            let hill = [
                (-1.5, 0.0),
                (-1.28, 0.6),
                (-0.84, 1.16),
                (0.0, 1.46),
                (0.84, 1.16),
                (1.28, 0.6),
                (1.5, 0.0),
            ];
            let top = Pen::smooth(&way(&hill));
            p.shape(&top, Tone::Leaf, INK);
            soft(
                p,
                &[
                    (-1.3, 0.04),
                    (-1.18, 0.56),
                    (-0.76, 1.04),
                    (0.0, 1.3),
                    (0.76, 1.04),
                    (1.18, 0.56),
                    (1.3, 0.04),
                    (0.0, -0.08),
                ],
                Tone::DarkEarth,
                FINE,
            );
            for (x, y) in [(-1.1, 0.24), (0.0, 1.2), (1.1, 0.26), (0.62, 1.02), (-0.6, 1.02)] {
                disc(p, x, y, (0.05, 0.035), Tone::Earth, FINE * 0.6);
            }
            // The chamber above the deck: the king under his cloth, with his sword.
            poly(p, &[(-0.48, 0.4), (0.48, 0.4), (0.48, 0.8), (0.0, 1.04), (-0.48, 0.8)], Tone::Sand, FINE);
            stroke(p, &[(-0.58, 0.77), (0.0, 1.07), (0.58, 0.77)], 0.07, Tone::Ink);
            soft(
                p,
                &[(-0.16, 0.52), (0.38, 0.52), (0.4, 0.64), (0.3, 0.63), (0.0, 0.7), (-0.18, 0.68)],
                Tone::Roof,
                FINE,
            );
            disc(p, -0.28, 0.63, (0.085, 0.085), Tone::Skin, FINE);
            stroke(p, &[(-0.1, 0.65), (0.28, 0.6)], 0.035, Tone::Snow);
            // The ship.
            for s in [-1.0, 1.0] {
                let stem =
                    [(s * 0.7, 0.3), (s * 0.94, 0.5), (s * 0.99, 0.72), (s * 0.88, 0.84), (s * 0.8, 0.74)];
                bow(p, &stem, 0.13, Tone::Ink);
                bow(p, &stem, 0.08, Tone::Gold);
            }
            soft(
                p,
                &[
                    (-0.96, 0.58),
                    (-0.5, 0.5),
                    (0.5, 0.5),
                    (0.96, 0.58),
                    (0.84, 0.26),
                    (0.46, 0.04),
                    (-0.46, 0.04),
                    (-0.84, 0.26),
                ],
                Tone::Earth,
                INK,
            );
            for y in [0.15, 0.27] {
                bow(p, &[(-0.56 - y, y + 0.12), (-0.3, y), (0.3, y), (0.56 + y, y + 0.12)], FINE, Tone::Ink);
            }
            for i in 0..7 {
                let x = -0.63 + i as f32 * 0.21;
                disc(
                    p,
                    x,
                    0.44 + x * x * 0.14,
                    (0.08, 0.08),
                    if i % 2 == 0 { Tone::Roof } else { Tone::Gold },
                    FINE,
                );
            }
            tufts(p, &[(-1.06, 0.92), (-0.5, 1.32), (0.54, 1.32), (1.08, 0.9)], 0.13, Tone::DarkLeaf);
        }
        // A coffin between candles.
        9 => {
            p.part = 0.5;
            for x in [-0.56, 0.56] {
                slab(p, x, 0.0, 0.2, 0.24, Tone::DarkEarth, FINE);
            }
            // Its side, and the lid seen from above.
            poly(
                p,
                &[(-1.1, 0.5), (-0.5, 0.34), (1.1, 0.46), (1.06, 0.26), (-0.46, 0.12), (-1.06, 0.3)],
                Tone::DarkEarth,
                INK,
            );
            lit(
                p,
                &[(-1.1, 0.5), (-0.5, 0.34), (1.1, 0.46), (1.1, 0.72), (-0.5, 0.92), (-1.1, 0.72)],
                &[(-1.1, 0.5), (-0.5, 0.34), (1.1, 0.46), (1.1, 0.53), (-0.48, 0.45), (-1.1, 0.57)],
                Tone::Wood,
                INK,
            );
            stroke(p, &[(-0.92, 0.62), (0.9, 0.6)], 0.11, Tone::Ink);
            stroke(p, &[(-0.46, 0.44), (-0.42, 0.82)], 0.11, Tone::Ink);
            stroke(p, &[(-0.89, 0.62), (0.87, 0.6)], 0.06, Tone::Gold);
            stroke(p, &[(-0.457, 0.47), (-0.423, 0.79)], 0.06, Tone::Gold);
            for (x, y) in [(-0.2, 0.25), (0.34, 0.29), (0.84, 0.34)] {
                stroke(p, &[(x - 0.08, y), (x + 0.08, y)], 0.045, Tone::Gold);
            }
            flowers(p, &[(0.3, 0.72), (0.44, 0.78), (0.52, 0.68)], 0.075, Tone::Snow);
            flowers(p, &[(0.4, 0.66), (0.24, 0.62)], 0.06, Tone::Lava);
            for x in [-1.3, 1.3] {
                slab(p, x, 0.0, 0.28, 0.07, Tone::Gold, FINE);
                stroke(p, &[(x, 0.04), (x, 0.64)], 0.055, Tone::Ink);
                slab(p, x, 0.62, 0.22, 0.06, Tone::Gold, FINE);
                candle(p, x, 0.68, 0.62);
            }
        }
        // Catacombs: niches full of skulls along a dark passage.
        10 => {
            slab(p, 0.0, 0.0, 2.4, 1.6, Tone::Rock, INK);
            poly(p, &arch_way(0.0, 0.0, 0.84, 1.36, false), Tone::DarkRock, INK);
            poly(p, &arch_way(0.0, 0.1, 0.56, 1.06, false), Tone::Coal, FINE);
            arch(p, 0.0, 0.18, 0.32, 0.76, Tone::Ink);
            flat(p, &[(-0.42, 0.0), (0.42, 0.0), (0.16, 0.18), (-0.16, 0.18)], Tone::Earth);
            for s in [-1.0, 1.0] {
                for (y, what) in [(0.1, 0), (0.6, 1), (1.1, 0)] {
                    slab(p, s * 0.8, y, 0.62, 0.38, Tone::Ink, FINE);
                    if what == 0 {
                        for x in [-0.19, 0.0, 0.19] {
                            skull(p, s * 0.8 + x, y + 0.02, 0.2);
                        }
                    } else {
                        // Somebody in his shroud.
                        soft(
                            p,
                            &[
                                (s * 0.8 - 0.27, y + 0.04),
                                (s * 0.8 + 0.27, y + 0.04),
                                (s * 0.8 + 0.27, y + 0.13),
                                (s * 0.8, y + 0.17),
                                (s * 0.8 - 0.14, y + 0.15),
                                (s * 0.8 - 0.2, y + 0.21),
                                (s * 0.8 - 0.28, y + 0.15),
                            ],
                            Tone::Wall,
                            FINE,
                        );
                        for x in [-0.08, 0.05, 0.17] {
                            stroke(
                                p,
                                &[(s * 0.8 + x, y + 0.04), (s * 0.8 + x + 0.02, y + 0.16)],
                                FINE * 0.8,
                                Tone::Soft,
                            );
                        }
                    }
                }
            }
            stroke(p, &[(-0.34, 0.62), (-0.3, 0.84)], 0.06, Tone::Wood);
            flame(p, -0.3, 0.82, 0.3);
            stroke(p, &[(0.34, 0.62), (0.3, 0.84)], 0.06, Tone::Wood);
            flame(p, 0.3, 0.82, 0.3);
        }
        // A pyre.
        11 => {
            p.part = 0.7;
            ground(p, 0.0, 0.0, (1.3, 0.1), Tone::Earth);
            puffs(
                p,
                &[(0.16, 1.5, 0.16), (0.32, 1.74, 0.2), (0.6, 1.94, 0.2), (0.88, 2.04, 0.14)],
                Tone::Smoke,
                FINE,
            );
            for (x, h) in [(-0.7, 0.7), (-0.36, 1.0), (0.0, 1.3), (0.36, 1.04), (0.7, 0.7)] {
                flame(p, x, 0.5, h);
            }
            // Three layers of logs.
            for k in 0..3 {
                let y = 0.1 + k as f32 * 0.24;
                if k % 2 == 0 {
                    beam(p, &[(-1.06, y), (1.06, y)], 0.17, Tone::Wood);
                    for x in [-1.06, 1.06] {
                        disc(p, x, y, (0.07, 0.11), Tone::Sand, FINE);
                    }
                } else {
                    for i in 0..6 {
                        let x = -0.82 + i as f32 * 0.33;
                        disc(p, x, y, (0.12, 0.12), Tone::Sand, FINE);
                        p.ring(
                            &Pen::oval(at(x, y), eframe::egui::Vec2::splat(0.06)),
                            FINE * 0.7,
                            Tone::Earth,
                        );
                    }
                }
            }
            // Who lies on it, in a white shroud with a red cloth.
            soft(
                p,
                &[
                    (-0.76, 0.7),
                    (0.76, 0.7),
                    (0.84, 0.84),
                    (0.7, 0.86),
                    (0.1, 0.92),
                    (-0.36, 0.94),
                    (-0.52, 0.9),
                    (-0.66, 0.98),
                    (-0.8, 0.88),
                ],
                Tone::Snow,
                INK,
            );
            poly(p, &[(-0.3, 0.69), (0.44, 0.69), (0.44, 0.9), (-0.3, 0.95)], Tone::Roof, FINE);
            for (x, h) in [(-0.92, 0.5), (-0.54, 0.4), (0.0, 0.44), (0.5, 0.42), (0.94, 0.52)] {
                flame(p, x, 0.08, h);
            }
        }
        // A dolmen: a slab on three stones, older than all tales.
        12 => {
            p.part = 0.7;
            ground(p, 0.0, 0.0, (1.4, 0.16), Tone::Meadow);
            poly(p, &[(-0.2, 0.08), (0.24, 0.08), (0.2, 0.72), (-0.16, 0.72)], Tone::DarkRock, FINE);
            lit(
                p,
                &[(-0.92, -0.04), (-0.5, -0.04), (-0.46, 0.4), (-0.54, 0.86), (-0.8, 0.84), (-0.94, 0.4)],
                &[(-0.64, -0.04), (-0.5, -0.04), (-0.46, 0.4), (-0.54, 0.86), (-0.66, 0.84)],
                Tone::Rock,
                INK,
            );
            lit(
                p,
                &[(0.46, -0.06), (0.96, -0.06), (0.9, 0.36), (0.8, 0.76), (0.56, 0.78), (0.44, 0.34)],
                &[(0.76, -0.06), (0.96, -0.06), (0.9, 0.36), (0.8, 0.76), (0.7, 0.76)],
                Tone::Rock,
                INK,
            );
            let slab = [
                (-1.3, 0.94),
                (-1.06, 0.8),
                (0.3, 0.68),
                (1.06, 0.66),
                (1.3, 0.8),
                (1.14, 1.0),
                (0.5, 1.16),
                (-0.5, 1.28),
                (-1.1, 1.18),
            ];
            lit(
                p,
                &slab,
                &[
                    (-1.3, 0.94),
                    (-1.06, 0.8),
                    (0.3, 0.68),
                    (1.06, 0.66),
                    (1.3, 0.8),
                    (1.14, 1.0),
                    (0.3, 0.9),
                    (-0.9, 1.0),
                ],
                Tone::Rock,
                INK,
            );
            puffs(p, &[(-0.9, 1.18, 0.09), (-0.74, 1.24, 0.1), (-0.58, 1.27, 0.07)], Tone::Leaf, FINE);
            stroke(p, &[(0.5, 1.14), (0.42, 1.0), (0.52, 0.92)], FINE, Tone::Ink);
            stroke(p, &[(-0.8, 0.5), (-0.72, 0.4), (-0.76, 0.24)], FINE, Tone::Ink);
            tufts(p, &[(-1.08, 0.0), (-0.36, -0.06), (0.3, -0.06), (1.08, -0.02)], 0.16, Tone::DarkLeaf);
            flowers(p, &[(-0.1, 0.1), (0.06, 0.06)], 0.045, Tone::Purple);
        }
        // A pit of the plague, ringed with stones, and the doctor at it.
        13 => {
            ground(p, 0.0, 0.0, (1.5, 0.34), Tone::Marsh);
            lit(
                p,
                &[(-1.3, 0.1), (-0.4, 0.14), (-0.54, 0.4), (-0.8, 0.58), (-1.02, 0.5), (-1.2, 0.3)],
                &[(-0.7, 0.12), (-0.4, 0.14), (-0.54, 0.4), (-0.8, 0.58), (-0.76, 0.36)],
                Tone::Earth,
                INK,
            );
            shovel(p, (-0.84, 0.36), (-0.7, 1.16), 0.26);
            disc(p, -0.16, 0.0, (0.94, 0.2), Tone::Ink, INK);
            ground(p, -0.16, -0.04, (0.84, 0.13), Tone::DarkEarth);
            // Bundles in white linen.
            for (x, y) in [(-0.56, 0.0), (0.14, 0.02), (-0.2, -0.05)] {
                soft(
                    p,
                    &[
                        (x - 0.26, y - 0.05),
                        (x + 0.24, y - 0.06),
                        (x + 0.28, y + 0.03),
                        (x, y + 0.07),
                        (x - 0.16, y + 0.05),
                        (x - 0.26, y + 0.07),
                    ],
                    Tone::Wall,
                    FINE,
                );
                for a in [-0.1, 0.1] {
                    stroke(p, &[(x + a, y - 0.05), (x + a + 0.02, y + 0.05)], FINE * 0.8, Tone::Soft);
                }
            }
            for i in 0..9 {
                let (b, a) = (std::f32::consts::PI * (1.0 + i as f32 / 8.0)).sin_cos();
                p.stone(at(-0.16 + a * 1.0, b * 0.24), 0.11, Tone::Rock);
            }
            // The doctor with his beak and staff.
            stroke(p, &[(1.36, -0.02), (1.3, 1.1)], 0.055, Tone::Ink);
            round(
                p,
                0.96,
                0.0,
                (0.72, 1.12),
                &[(1.0, 0.0), (0.8, 0.4), (0.62, 0.8), (0.3, 1.0)],
                Tone::Coal,
                INK,
            );
            beam(p, &[(1.12, 0.9), (1.32, 0.68)], 0.1, Tone::Coal);
            disc(p, 0.96, 1.2, (0.17, 0.18), Tone::Coal, FINE);
            lit(
                p,
                &[(0.98, 1.32), (0.84, 1.28), (0.5, 1.02), (0.84, 1.08), (0.98, 1.08)],
                &[(0.5, 1.02), (0.84, 1.08), (0.98, 1.08), (0.86, 1.16)],
                Tone::Wall,
                FINE,
            );
            disc(p, 0.9, 1.22, (0.045, 0.045), Tone::Lava, FINE);
            slab(p, 0.96, 1.36, 0.6, 0.06, Tone::Ink, FINE);
            slab(p, 0.97, 1.42, 0.32, 0.2, Tone::Coal, FINE);
        }
        // The grave of a warrior: a broken sword in a heap of stones, and his helmet.
        14 => {
            p.part = 0.5;
            ground(p, 0.0, 0.0, (1.1, 0.14), Tone::Meadow);
            // The blade is broken off above; its tip lies in the grass.
            let blade = [(-0.1, 0.4), (0.1, 0.4), (0.1, 1.24), (-0.1, 1.24)];
            lit(p, &blade, &[(0.0, 0.4), (0.1, 0.4), (0.1, 1.24), (0.0, 1.24)], Tone::Ice, INK);
            slab(p, 0.0, 1.22, 0.64, 0.12, Tone::Gold, INK);
            slab(p, 0.0, 1.34, 0.12, 0.34, Tone::Wood, FINE);
            for y in [1.42, 1.52, 1.6] {
                stroke(p, &[(-0.06, y), (0.06, y + 0.03)], FINE, Tone::Ink);
            }
            disc(p, 0.0, 1.74, (0.1, 0.1), Tone::Gold, INK);
            // A cloth in the wind at the hilt.
            soft(
                p,
                &[
                    (0.06, 1.38),
                    (0.4, 1.3),
                    (0.66, 1.38),
                    (0.9, 1.24),
                    (0.72, 1.14),
                    (0.42, 1.14),
                    (0.1, 1.24),
                ],
                Tone::Lava,
                FINE,
            );
            slab(p, 0.0, 1.22, 0.64, 0.12, Tone::Gold, INK);
            stones(
                p,
                &[
                    (-0.3, 0.42, 0.19),
                    (0.3, 0.42, 0.19),
                    (0.0, 0.48, 0.18),
                    (-0.52, 0.18, 0.23),
                    (0.54, 0.18, 0.22),
                    (-0.2, 0.18, 0.21),
                    (0.16, 0.16, 0.22),
                ],
                Tone::Rock,
            );
            // The helmet.
            round(
                p,
                -0.72,
                0.04,
                (0.46, 0.4),
                &[(1.0, 0.0), (1.0, 0.4), (0.7, 0.82), (0.0, 1.0)],
                Tone::Iron,
                INK,
            );
            stroke(p, &[(-0.95, 0.16), (-0.49, 0.16)], 0.06, Tone::Gold);
            stroke(p, &[(-0.74, 0.18), (-0.74, 0.02)], 0.06, Tone::Gold);
            lit(
                p,
                &[(0.5, -0.1), (0.9, 0.0), (1.1, 0.12), (0.86, 0.14), (0.46, 0.04)],
                &[(0.5, -0.1), (0.9, 0.0), (1.1, 0.12), (0.48, -0.03)],
                Tone::Ice,
                FINE,
            );
            tufts(p, &[(-0.3, -0.06), (0.24, -0.08), (-1.04, 0.0)], 0.13, Tone::DarkLeaf);
            flowers(p, &[(0.06, 0.02), (-0.08, 0.0)], 0.04, Tone::Lava);
        }
        // A willow whose branches hang over two graves.
        _ => {
            ground(p, 0.0, 0.0, (1.4, 0.16), Tone::Meadow);
            for s in [-1.0, 1.0] {
                bow(p, &[(0.02, 0.9), (s * 0.3, 1.2), (s * 0.66, 1.4)], 0.13, Tone::Ink);
            }
            turned(
                p,
                0.0,
                0.0,
                (0.5, 1.2),
                &[(1.0, 0.0), (0.56, 0.14), (0.44, 0.6), (0.6, 1.0)],
                Tone::Wood,
                INK,
            );
            stroke(p, &[(-0.02, 0.3), (-0.05, 0.7)], FINE, Tone::Ink);
            let crown = [
                (0.0, 1.5, 0.44),
                (-0.5, 1.36, 0.36),
                (0.5, 1.36, 0.36),
                (-0.9, 1.14, 0.26),
                (0.9, 1.14, 0.26),
            ];
            puffs(p, &crown, Tone::DarkLeaf, INK * 0.8);
            // The long branches hang before the crown.
            for i in 0..19 {
                let x = -1.17 + i as f32 * 0.13;
                let low = if x.abs() < 0.24 { 0.94 } else { p.between(0.34, 0.66) };
                let top = 1.84 - x * x * 0.44 - if i % 2 == 0 { 0.0 } else { 0.22 };
                let strand =
                    [(x * 0.66, top), (x * 0.94, top - 0.14), (x * 1.05, (top + low) * 0.5), (x * 1.06, low)];
                bow(p, &strand, 0.125, Tone::Ink);
                bow(p, &strand, 0.085, if i % 3 == 1 { Tone::Meadow } else { Tone::Leaf });
            }
            headstone(p, -0.62, -0.04, 0.44, 0.6, Tone::Rock, INK);
            cross(p, 0.62, -0.04, 0.72, Tone::Rock, INK * 0.8);
            stroke(p, &[(-0.74, 0.34), (-0.54, 0.34)], FINE, Tone::Ink);
            stroke(p, &[(-0.74, 0.24), (-0.54, 0.24)], FINE, Tone::Ink);
            flowers(p, &[(-0.7, 0.04), (-0.58, 0.06), (0.52, 0.02), (0.8, 0.04)], 0.045, Tone::Lava);
            tufts(p, &[(-1.1, -0.02), (0.3, -0.06), (1.06, -0.02)], 0.13, Tone::DarkLeaf);
        }
    }
}
