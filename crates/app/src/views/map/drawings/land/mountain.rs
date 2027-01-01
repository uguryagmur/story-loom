//! Ten more mountains: strange shapes, and some with a secret.

use super::{
    continent_props::{bow, grounded, mass, puffs, ribbon, ticks, up},
    pen::{Art, Pen},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};

/// How wide an outline is; the mountains are about 2 wide.
const W: f32 = 0.034;
const ROCK: [Tone; 2] = [Tone::Rock, Tone::DarkRock];

/// Points of something that has its left foot at `x`, and a width and height.
fn placed(list: &[(f32, f32)], x: f32, y: f32, w: f32, h: f32) -> Vec<Pos2> {
    up(&list.iter().map(|(a, b)| (x + a * w, y + b * h)).collect::<Vec<_>>())
}

/// A table of red rock in layers.
fn table(p: &mut Pen, x: f32, w: f32, h: f32) {
    let foot = 0.16 / w;
    let (l, r) = (foot, 1.0 - foot);
    let edge = [
        (0.0, 0.0),
        (l * 0.5, 0.2),
        (l, 0.34),
        (l, 0.97),
        (l + 0.02, 1.0),
        (r - 0.02, 1.0),
        (r, 0.96),
        (r, 0.34),
        (1.0 - l * 0.5, 0.18),
        (1.0, 0.0),
    ];
    p.under(&placed(&edge, x, 0.0, w, h), Tone::Autumn);
    p.area(&placed(&[(l, 0.78), (r, 0.78), (r, 0.66), (l, 0.66)], x, 0.0, w, h), Tone::Gold);
    p.area(&placed(&[(l, 0.52), (r, 0.52), (r, 0.45), (l, 0.45)], x, 0.0, w, h), Tone::Gold);
    let side = r - (r - l) * 0.26;
    p.area(
        &placed(
            &[
                (side, 1.0),
                (r, 1.0),
                (r, 0.34),
                (1.0 - l * 0.5, 0.18),
                (1.0, 0.0),
                (side - 0.04, 0.0),
                (side + 0.02, 0.34),
            ],
            x,
            0.0,
            w,
            h,
        ),
        Tone::Roof,
    );
    p.line(&placed(&[(l, 0.34), (r, 0.34)], x, 0.0, w, h), W * 0.6, Tone::Ink);
    for (t, from, to) in [(0.22, 1.0, 0.7), (0.45, 0.9, 0.4), (0.62, 1.0, 0.74), (0.86, 0.9, 0.45)] {
        let a = l + (r - l) * t;
        p.line(&placed(&[(a, from), (a, to)], x, 0.0, w, h), W * 0.5, Tone::Ink);
    }
    p.ring(&placed(&edge, x, 0.0, w, h), W, Tone::Ink);
}
/// A pillar of rock with pines on its top.
fn needle(p: &mut Pen, x: f32, w: f32, h: f32) {
    for (a, s) in [(0.3, 0.2), (0.68, 0.17), (0.5, 0.24)] {
        p.conifer(pos2(x + a * w, -h * 0.96), s, Tone::DarkLeaf, false);
    }
    let edge = [
        (0.0, 0.0),
        (0.1, 0.3),
        (0.05, 0.5),
        (0.18, 0.72),
        (0.14, 0.9),
        (0.3, 1.0),
        (0.7, 0.99),
        (0.86, 0.9),
        (0.8, 0.7),
        (0.94, 0.5),
        (0.88, 0.25),
        (1.0, 0.0),
    ];
    let dark = [
        (0.7, 0.99),
        (0.86, 0.9),
        (0.8, 0.7),
        (0.94, 0.5),
        (0.88, 0.25),
        (1.0, 0.0),
        (0.55, 0.0),
        (0.64, 0.3),
        (0.54, 0.55),
        (0.62, 0.8),
    ];
    mass(p, &placed(&edge, x, 0.0, w, h), &placed(&dark, x, 0.0, w, h), ROCK, W);
    for (a, b, far) in [(0.3, 0.8, 0.14), (0.4, 0.55, 0.16), (0.24, 0.36, 0.14)] {
        p.line(&placed(&[(a, b), (a + 0.04, b - far)], x, 0.0, w, h), W * 0.5, Tone::Ink);
    }
    let ledge = [(0.02, 0.5), (0.2, 0.55), (0.34, 0.49), (0.2, 0.46)];
    p.shape(&placed(&ledge, x, 0.0, w, h), Tone::Leaf, W * 0.5);
}
/// A mountain whose layers were pushed up into folds.
fn fold(p: &mut Pen, x: f32, w: f32, h: f32) {
    let edge = [
        (0.0, 0.0),
        (0.14, 0.34),
        (0.3, 0.72),
        (0.42, 0.96),
        (0.5, 1.0),
        (0.58, 0.94),
        (0.74, 0.62),
        (0.88, 0.3),
        (1.0, 0.0),
    ];
    let colors = [
        (Tone::Autumn, Tone::Roof),
        (Tone::Wall, Tone::Rock),
        (Tone::Roof, Tone::DarkEarth),
        (Tone::Gold, Tone::Autumn),
        (Tone::Iron, Tone::Coal),
        (Tone::Sand, Tone::Dune),
    ];
    for (i, (light, dark)) in colors.into_iter().enumerate() {
        let far = 1.0 - i as f32 * 0.165;
        let at = |(a, b): (f32, f32)| (0.52 + (a - 0.52) * far, b * far);
        let layer = edge.map(at);
        p.area(&placed(&layer, x, 0.0, w, h), light);
        let right: Vec<_> = layer[4..].iter().copied().chain([at((0.62, 0.0)), at((0.56, 0.5))]).collect();
        p.area(&placed(&right, x, 0.0, w, h), dark);
    }
    p.ring(&placed(&edge, x, 0.0, w, h), W, Tone::Ink);
}

pub fn mountain(n: usize) -> Art {
    let mut p = Pen::new(114, n);
    p.part = [1.0, 0.8, 1.0, 0.9, 0.9, 0.8, 0.7, 1.0, 0.8, 1.0][n];
    match n {
        // Red tables of rock in the desert.
        0 => {
            let sand = p.blob(pos2(1.15, 0.03), vec2(1.3, 0.14), 0.15, 50);
            p.area(&sand, Tone::Sand);
            table(&mut p, 1.45, 0.72, 0.78);
            table(&mut p, 0.0, 1.35, 1.02);
            table(&mut p, 2.05, 0.46, 0.46);
            p.stone(pos2(1.42, -0.02), 0.09, Tone::Autumn);
            for x in [0.3, 1.0, 1.75] {
                p.tuft(pos2(x, 0.1), 0.1, Tone::DarkLeaf);
            }
        }
        // Needles of rock with trees on their tops.
        1 => {
            for (x, w, h) in
                [(0.34, 0.36, 1.5), (1.2, 0.34, 1.3), (0.0, 0.4, 0.95), (0.72, 0.44, 1.75), (1.46, 0.38, 0.8)]
            {
                needle(&mut p, x, w, h);
            }
            let green = [
                (-0.02, 0.02, 0.2, 0.12),
                (0.3, 0.05, 0.24, 0.14),
                (0.7, 0.03, 0.24, 0.12),
                (1.1, 0.06, 0.24, 0.15),
                (1.5, 0.03, 0.24, 0.13),
                (1.8, 0.02, 0.16, 0.1),
            ];
            puffs(&mut p, &green, Tone::DarkLeaf, W * 0.7);
        }
        // A road winds up to the pass between two peaks.
        2 => {
            p.peak(pos2(-1.2, 0.0), 1.35, 1.3, 0.35, ROCK);
            p.peak(pos2(-0.12, 0.0), 1.32, 1.15, 0.35, ROCK);
            let slope = bow(&[
                (-1.2, 0.0),
                (-0.8, 0.12),
                (-0.35, 0.34),
                (-0.04, 0.5),
                (0.2, 0.42),
                (0.6, 0.2),
                (1.2, 0.0),
            ]);
            p.shape(&slope, Tone::Meadow, W * 0.8);
            let road = grounded(
                ribbon(&[
                    (-0.34, -0.14, 0.13),
                    (-0.2, 0.02, 0.1),
                    (0.14, 0.07, 0.065),
                    (0.38, 0.14, 0.05),
                    (0.0, 0.2, 0.05),
                    (-0.24, 0.27, 0.04),
                    (0.0, 0.36, 0.03),
                    (-0.03, 0.5, 0.02),
                ]),
                0.0,
            );
            p.shape(&road, Tone::Sand, W * 0.5);
            p.conifer(pos2(-0.75, -0.02), 0.36, Tone::DarkLeaf, false);
            p.conifer(pos2(-0.56, -0.06), 0.3, Tone::DarkLeaf, false);
            p.conifer(pos2(0.74, -0.02), 0.34, Tone::DarkLeaf, false);
        }
        // Two tops on one mountain, and the glacier between them.
        3 => {
            let edge = [
                (-1.1, 0.0),
                (-0.9, 0.3),
                (-0.78, 0.42),
                (-0.62, 0.86),
                (-0.42, 1.3),
                (-0.3, 1.12),
                (-0.16, 1.02),
                (0.06, 1.0),
                (0.2, 1.08),
                (0.38, 1.26),
                (0.54, 0.96),
                (0.68, 0.62),
                (0.9, 0.34),
                (1.1, 0.0),
            ];
            let dark = [
                (0.38, 1.26),
                (0.54, 0.92),
                (0.68, 0.62),
                (0.9, 0.34),
                (1.1, 0.0),
                (0.42, 0.0),
                (0.52, 0.34),
                (0.34, 0.66),
            ];
            p.under(&up(&edge), Tone::Rock);
            p.area(&up(&dark), Tone::DarkRock);
            p.area(
                &up(&[(-0.42, 1.3), (-0.3, 1.12), (-0.16, 1.02), (-0.16, 0.55), (-0.3, 0.3), (-0.34, 0.7)]),
                Tone::DarkRock,
            );
            for cap in [
                [(-0.56, 1.0), (-0.42, 1.3), (-0.26, 1.06), (-0.36, 0.92), (-0.42, 1.06), (-0.5, 0.9)],
                [(0.24, 1.12), (0.38, 1.26), (0.5, 0.99), (0.42, 0.86), (0.36, 0.98), (0.28, 0.84)],
            ] {
                p.area(&up(&cap), Tone::Snow);
            }
            let ice = [
                (-0.27, 1.07),
                (-0.16, 1.02),
                (0.06, 1.0),
                (0.2, 1.08),
                (0.14, 0.82),
                (0.2, 0.58),
                (0.34, 0.36),
                (0.36, 0.2),
                (0.2, 0.1),
                (-0.04, 0.07),
                (-0.24, 0.14),
                (-0.3, 0.3),
                (-0.16, 0.56),
                (-0.14, 0.82),
            ];
            p.shape(&up(&ice), Tone::Ice, W * 0.7);
            p.area(
                &up(&[
                    (-0.25, 1.06),
                    (-0.16, 1.02),
                    (0.06, 1.0),
                    (0.18, 1.06),
                    (0.1, 0.8),
                    (0.03, 0.88),
                    (-0.05, 0.74),
                    (-0.1, 0.84),
                ]),
                Tone::Snow,
            );
            for (x, y, far) in [
                (-0.08, 0.62, 0.14),
                (0.02, 0.5, 0.16),
                (-0.16, 0.38, 0.2),
                (0.1, 0.3, 0.2),
                (-0.14, 0.22, 0.2),
                (0.08, 0.17, 0.16),
            ] {
                p.line(&up(&[(x, y), (x + far * 0.5, y - 0.035), (x + far, y + 0.01)]), W * 0.7, Tone::Deep);
            }
            p.ring(&up(&edge), W, Tone::Ink);
            ticks(
                &mut p,
                &[
                    (-0.7, 0.42, 0.06, -0.18),
                    (-0.5, 0.66, 0.05, -0.2),
                    (-0.84, 0.22, 0.05, -0.12),
                    (0.66, 0.4, 0.06, -0.15),
                ],
                W * 0.5,
            );
        }
        // The great gate of a people under the mountain.
        4 => {
            p.peak(pos2(-1.15, 0.0), 1.1, 0.95, 0.3, ROCK);
            p.peak(pos2(0.1, 0.0), 1.1, 0.85, 0.3, ROCK);
            p.peak(pos2(-0.95, 0.06), 1.9, 1.65, 0.3, ROCK);
            p.shape(
                &up(&[(-0.44, -0.06), (-0.44, 0.58), (0.0, 0.86), (0.44, 0.58), (0.44, -0.06)]),
                Tone::DarkRock,
                W,
            );
            p.shape(
                &bow(&[(-0.24, -0.02), (-0.24, 0.36), (0.0, 0.58), (0.24, 0.36), (0.24, -0.02)]),
                Tone::Ink,
                W,
            );
            p.shape(
                &bow(&[(-0.16, -0.02), (-0.15, 0.32), (0.0, 0.48), (0.15, 0.32), (0.16, -0.02)]),
                Tone::Gold,
                W * 0.3,
            );
            p.line(&up(&[(0.0, 0.46), (0.0, 0.0)]), W * 0.7, Tone::Ink);
            for x in [-0.36, 0.36] {
                p.shape(
                    &up(&[(x - 0.055, 0.0), (x - 0.055, 0.5), (x + 0.055, 0.5), (x + 0.055, 0.0)]),
                    Tone::Wall,
                    W * 0.6,
                );
                p.shape(
                    &up(&[(x - 0.1, 0.48), (x - 0.1, 0.56), (x + 0.1, 0.56), (x + 0.1, 0.48)]),
                    Tone::Wall,
                    W * 0.6,
                );
            }
            for (i, w) in [0.5, 0.6, 0.7].into_iter().enumerate() {
                let y = -0.07 * i as f32;
                p.shape(&up(&[(-w, y), (w, y), (w, y - 0.07), (-w, y - 0.07)]), Tone::Rock, W * 0.6);
            }
        }
        // A bald dome of granite above the jungle and the bay.
        5 => {
            let back = bow(&[(0.25, 0.0), (0.4, 0.4), (0.68, 0.62), (0.95, 0.52), (1.15, 0.2), (1.25, 0.0)]);
            let dark = bow(&[
                (0.68, 0.62),
                (0.95, 0.52),
                (1.15, 0.2),
                (1.25, 0.0),
                (0.8, 0.0),
                (0.84, 0.3),
                (0.68, 0.62),
            ]);
            mass(&mut p, &back, &dark, [Tone::Leaf, Tone::DarkLeaf], W);
            let dome = bow(&[
                (-0.78, 0.0),
                (-0.74, 0.5),
                (-0.56, 1.05),
                (-0.24, 1.38),
                (0.06, 1.34),
                (0.3, 1.0),
                (0.44, 0.5),
                (0.5, 0.0),
            ]);
            let dark = bow(&[
                (0.0, 1.37),
                (0.06, 1.34),
                (0.3, 1.0),
                (0.44, 0.5),
                (0.5, 0.0),
                (0.05, 0.0),
                (0.14, 0.5),
                (0.1, 1.0),
                (0.0, 1.37),
            ]);
            mass(&mut p, &dome, &dark, ROCK, W);
            for way in [
                [(-0.46, 1.0), (-0.56, 0.7), (-0.58, 0.4)],
                [(-0.24, 1.16), (-0.32, 0.8), (-0.33, 0.46)],
                [(-0.04, 1.1), (-0.08, 0.76), (-0.07, 0.5)],
            ] {
                p.line(&bow(&way), W * 0.6, Tone::DarkRock);
            }
            p.area(
                &bow(&[(-0.5, 1.14), (-0.24, 1.36), (0.0, 1.35), (-0.1, 1.24), (-0.26, 1.27), (-0.5, 1.14)]),
                Tone::Leaf,
            );
            p.line(&dome, W, Tone::Ink);
            let sea = p.blob(pos2(0.2, 0.1), vec2(1.3, 0.17), 0.12, 50);
            p.area(&sea, Tone::Sea);
            let green: Vec<_> = (0..9)
                .map(|i| i as f32)
                .map(|i| (-0.84 + i * 0.26, 0.05 + 0.03 * (i * 2.0).sin(), 0.19, 0.13))
                .collect();
            puffs(&mut p, &green, Tone::DarkLeaf, W * 0.7);
            p.waves(pos2(0.2, 0.19), vec2(0.8, 0.04), 5, 0.12, Tone::Foam);
        }
        // A horn that leans over, too steep for snow on its dark side.
        6 => {
            let edge = [
                (-1.0, 0.0),
                (-0.72, 0.28),
                (-0.56, 0.36),
                (-0.36, 0.72),
                (-0.2, 1.1),
                (0.0, 1.46),
                (0.16, 1.62),
                (0.36, 1.66),
                (0.28, 1.46),
                (0.34, 1.2),
                (0.44, 0.84),
                (0.6, 0.52),
                (0.82, 0.3),
                (1.05, 0.0),
            ];
            let dark = [
                (0.36, 1.66),
                (0.28, 1.46),
                (0.34, 1.2),
                (0.44, 0.84),
                (0.6, 0.52),
                (0.82, 0.3),
                (1.05, 0.0),
                (0.16, 0.0),
                (0.02, 0.36),
                (0.14, 0.7),
                (0.06, 1.0),
                (0.16, 1.34),
            ];
            p.under(&up(&edge), Tone::Rock);
            p.area(&up(&dark), Tone::DarkRock);
            let snow = [
                (-0.3, 0.87),
                (-0.2, 1.1),
                (0.0, 1.46),
                (0.16, 1.62),
                (0.36, 1.66),
                (0.16, 1.34),
                (0.06, 1.0),
                (0.0, 1.08),
                (-0.06, 0.84),
                (-0.14, 1.0),
                (-0.2, 0.78),
            ];
            p.area(&up(&snow), Tone::Snow);
            p.area(
                &up(&[
                    (-0.72, 0.28),
                    (-0.56, 0.36),
                    (-0.46, 0.54),
                    (-0.34, 0.4),
                    (-0.3, 0.46),
                    (-0.2, 0.26),
                    (-0.36, 0.34),
                    (-0.42, 0.2),
                    (-0.52, 0.28),
                    (-0.62, 0.14),
                ]),
                Tone::Snow,
            );
            p.ring(&up(&edge), W, Tone::Ink);
            p.line(
                &up(&[(0.36, 1.66), (0.16, 1.34), (0.06, 1.0), (0.14, 0.7), (0.02, 0.36)]),
                W * 0.6,
                Tone::Ink,
            );
            ticks(
                &mut p,
                &[
                    (-0.16, 0.66, 0.05, -0.18),
                    (-0.32, 0.18, 0.06, -0.12),
                    (0.34, 0.66, 0.06, -0.2),
                    (0.3, 0.34, 0.05, -0.16),
                ],
                W * 0.5,
            );
        }
        // Coloured layers in folds.
        7 => {
            fold(&mut p, 0.1, 1.0, 0.8);
            fold(&mut p, 1.25, 1.1, 0.9);
            fold(&mut p, 0.55, 1.3, 0.62);
        }
        // A thousand steps to the temple on the top.
        8 => {
            let edge = [
                (-1.05, 0.0),
                (-0.84, 0.36),
                (-0.7, 0.5),
                (-0.56, 0.86),
                (-0.42, 1.06),
                (-0.36, 1.25),
                (0.36, 1.25),
                (0.44, 1.02),
                (0.58, 0.84),
                (0.7, 0.48),
                (0.86, 0.32),
                (1.05, 0.0),
            ];
            let dark = [
                (0.36, 1.25),
                (0.44, 1.02),
                (0.58, 0.84),
                (0.7, 0.48),
                (0.86, 0.32),
                (1.05, 0.0),
                (0.4, 0.0),
                (0.46, 0.4),
                (0.24, 0.8),
                (0.28, 1.25),
            ];
            mass(&mut p, &up(&edge), &up(&dark), [Tone::Earth, Tone::DarkEarth], W);
            let stairs = [(-0.2, 0.0), (-0.08, 1.25), (0.08, 1.25), (0.2, 0.0)];
            p.shape(&up(&stairs), Tone::Wall, W * 0.6);
            for i in 1..13 {
                let y = 1.25 * (1.0 - (1.0 - i as f32 / 13.0).powf(1.25));
                let w = 0.2 - 0.12 * y / 1.25;
                p.line(&up(&[(-w, y), (w, y)]), W * 0.45, Tone::Soft);
            }
            p.shape(&up(&[(-0.34, 1.25), (-0.34, 1.32), (0.34, 1.32), (0.34, 1.25)]), Tone::Rock, W * 0.7);
            p.area(&up(&[(-0.26, 1.32), (-0.26, 1.58), (0.26, 1.58), (0.26, 1.32)]), Tone::Ink);
            for x in [-0.25, -0.085, 0.085, 0.25] {
                p.shape(
                    &up(&[(x - 0.035, 1.32), (x - 0.035, 1.58), (x + 0.035, 1.58), (x + 0.035, 1.32)]),
                    Tone::Snow,
                    W * 0.4,
                );
            }
            p.shape(&up(&[(-0.38, 1.57), (0.0, 1.82), (0.38, 1.57)]), Tone::Gold, W * 0.8);
            puffs(
                &mut p,
                &[(-0.98, 0.72, 0.2, 0.07), (-0.72, 0.76, 0.2, 0.11), (-0.5, 0.71, 0.16, 0.06)],
                Tone::Snow,
                W * 0.6,
            );
            puffs(
                &mut p,
                &[(0.6, 0.98, 0.18, 0.06), (0.8, 1.02, 0.18, 0.1), (1.0, 0.97, 0.18, 0.06)],
                Tone::Snow,
                W * 0.6,
            );
            ticks(
                &mut p,
                &[
                    (-0.6, 0.5, 0.05, -0.2),
                    (-0.4, 0.84, 0.04, -0.2),
                    (-0.72, 0.24, 0.06, -0.14),
                    (-0.38, 0.36, 0.04, -0.18),
                ],
                W * 0.5,
            );
        }
        // Dark peaks that rise out of the fog.
        _ => {
            let dark = [Tone::DarkRock, Tone::Coal];
            p.peak(pos2(-1.2, 0.0), 0.95, 0.95, 0.0, dark);
            p.peak(pos2(0.3, 0.0), 0.95, 1.12, 0.0, dark);
            puffs(
                &mut p,
                &[
                    (-0.95, 0.44, 0.34, 0.07),
                    (-0.55, 0.5, 0.36, 0.1),
                    (0.5, 0.52, 0.5, 0.09),
                    (1.0, 0.46, 0.34, 0.07),
                ],
                Tone::Smoke,
                W * 0.5,
            );
            p.peak(pos2(-0.62, 0.0), 1.15, 1.5, 0.0, dark);
            puffs(
                &mut p,
                &[(0.2, 0.74, 0.34, 0.07), (0.45, 0.8, 0.24, 0.08), (0.66, 0.74, 0.24, 0.05)],
                Tone::Foam,
                W * 0.5,
            );
            let low = [
                (-1.1, 0.06, 0.36, 0.1),
                (-0.72, 0.14, 0.36, 0.14),
                (-0.25, 0.1, 0.4, 0.17),
                (0.25, 0.14, 0.4, 0.14),
                (0.7, 0.1, 0.4, 0.17),
                (1.14, 0.06, 0.32, 0.1),
                (0.0, 0.02, 1.0, 0.1),
            ];
            puffs(&mut p, &low, Tone::Foam, W * 0.6);
            for (x, y, far) in [(-0.9, 0.08, 0.4), (-0.1, 0.14, 0.45), (0.5, 0.05, 0.4)] {
                p.line(&bow(&[(x, y), (x + far * 0.5, y + 0.04), (x + far, y)]), W * 0.6, Tone::Smoke);
            }
        }
    }
    p.done()
}
