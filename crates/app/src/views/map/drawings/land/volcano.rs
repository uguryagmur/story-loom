//! Ten more volcanoes, and other places where the fire below comes near.

use super::{
    continent_props::{bow, cone, dot, lava, mass, puffs, raised, scaled, swell, ticks, up},
    pen::{Art, Pen, Tree},
};
use crate::theme::Tone;
use eframe::egui::{Vec2, pos2, vec2};

/// How wide an outline is; the drawings are about 2 wide.
const W: f32 = 0.034;
const EARTH: [Tone; 2] = [Tone::Earth, Tone::DarkEarth];
const ROCK: [Tone; 2] = [Tone::Rock, Tone::DarkRock];
const BURNT: [Tone; 2] = [Tone::DarkRock, Tone::Coal];

/// A fountain of lava out of a crack.
fn fountain(p: &mut Pen, x: f32, y: f32, high: f32) {
    let q = |list: &[(f32, f32)]| {
        bow(&list.iter().map(|(a, b)| (x + a * high, y + b * high)).collect::<Vec<_>>())
    };
    let edge = q(&[
        (-0.14, 0.0),
        (-0.16, 0.4),
        (-0.34, 0.62),
        (-0.2, 0.66),
        (-0.1, 0.84),
        (0.0, 1.0),
        (0.08, 0.8),
        (0.2, 0.7),
        (0.32, 0.6),
        (0.17, 0.4),
        (0.14, 0.0),
    ]);
    p.shape(&edge, Tone::Lava, W * 0.7);
    p.area(&q(&[(-0.07, 0.0), (-0.07, 0.4), (0.0, 0.7), (0.07, 0.4), (0.07, 0.0)]), Tone::Gold);
    for (a, b) in [(-0.36, 0.86), (0.34, 0.9), (0.46, 0.5)] {
        p.area(&dot(pos2(x + a * high, -y - b * high), Vec2::splat(0.03)), Tone::Lava);
    }
}

pub fn volcano(n: usize) -> Art {
    let mut p = Pen::new(115, n);
    p.part = [1.0, 1.0, 1.0, 0.8, 1.0, 0.8, 0.5, 0.8, 0.8, 1.0][n];
    match n {
        // Its ashes darken the whole sky, and lightning is in them.
        0 => {
            let ash = [
                (0.0, 0.78, 0.12, 0.14),
                (0.02, 0.98, 0.16, 0.16),
                (-0.02, 1.18, 0.2, 0.16),
                (-0.9, 1.5, 0.24, 0.13),
                (-0.6, 1.5, 0.3, 0.2),
                (-0.25, 1.5, 0.34, 0.25),
                (0.2, 1.52, 0.36, 0.26),
                (0.6, 1.5, 0.32, 0.2),
                (0.92, 1.48, 0.25, 0.13),
                (-0.35, 1.7, 0.3, 0.17),
                (0.1, 1.76, 0.34, 0.19),
                (0.45, 1.68, 0.26, 0.16),
            ];
            puffs(&mut p, &ash, Tone::DarkRock, W * 0.8);
            for (x, y, r) in [(-0.45, 1.62, 0.2), (-0.05, 1.72, 0.24), (0.35, 1.62, 0.18), (-0.05, 1.12, 0.1)]
            {
                let way: Vec<_> = (0..=8)
                    .map(|i| 2.6 + i as f32 * 0.2)
                    .map(|a| pos2(x + a.cos() * r, -y + a.sin() * r * 0.7))
                    .collect();
                p.line(&way, W * 0.7, Tone::Smoke);
            }
            for (x, y, s) in [(-0.56, 1.34, 1.0), (0.56, 1.34, -1.0)] {
                let bolt = [
                    (0.0, 0.0),
                    (-0.12, -0.26),
                    (0.0, -0.24),
                    (-0.1, -0.52),
                    (0.14, -0.16),
                    (0.03, -0.18),
                    (0.12, 0.0),
                ];
                p.shape(&up(&bolt.map(|(a, b)| (x + a * s, y + b))), Tone::Gold, W * 0.6);
            }
            cone(&mut p, (-0.75, 0.0), vec2(1.5, 0.72), 0.11, BURNT, Tone::Lava);
            lava(
                &mut p,
                &[(0.0, 0.68, 0.06), (-0.06, 0.45, 0.05), (0.03, 0.25, 0.07), (-0.05, 0.0, 0.1)],
                0.0,
                W * 0.5,
            );
        }
        // Asleep for so long that woods and a village are on it.
        1 => {
            cone(&mut p, (-1.1, 0.0), vec2(2.2, 0.95), 0.17, [Tone::Meadow, Tone::Leaf], Tone::DarkLeaf);
            p.area(&Pen::oval(pos2(0.0, -0.93), vec2(0.24, 0.05)), Tone::Leaf);
            let slopes = [
                (-0.38, 0.62),
                (-0.14, 0.66),
                (0.14, 0.62),
                (0.38, 0.56),
                (-0.56, 0.4),
                (-0.28, 0.42),
                (0.02, 0.44),
                (0.3, 0.38),
                (0.58, 0.34),
            ];
            for (i, (x, y)) in slopes.into_iter().enumerate() {
                let size = 0.25 + 0.05 * (i % 3) as f32;
                match [Tree::Conifer(Tone::DarkLeaf), Tree::Leafy(Tone::Leaf)][i % 2] {
                    Tree::Conifer(color) => p.conifer(pos2(x, -y), size, color, false),
                    _ => p.leafy(pos2(x, -y), size, Tone::DarkLeaf),
                }
            }
            for (x, y, s, roof) in [
                (-0.66, 0.1, 0.24, Tone::Roof),
                (0.34, 0.12, 0.24, Tone::Earth),
                (-0.3, 0.03, 0.28, Tone::Earth),
                (0.06, 0.05, 0.27, Tone::Roof),
                (0.66, 0.02, 0.25, Tone::Roof),
            ] {
                p.house(pos2(x, -y), s, roof);
            }
        }
        // A broad mountain whose river of lava runs into the sea.
        2 => {
            let edge = bow(&[
                (-1.3, 0.0),
                (-0.9, 0.22),
                (-0.45, 0.48),
                (-0.2, 0.56),
                (0.15, 0.56),
                (0.5, 0.44),
                (0.95, 0.2),
                (1.3, 0.0),
            ]);
            let dark = bow(&[
                (0.15, 0.56),
                (0.5, 0.44),
                (0.95, 0.2),
                (1.3, 0.0),
                (0.7, 0.0),
                (0.5, 0.24),
                (0.15, 0.56),
            ]);
            mass(&mut p, &edge, &dark, BURNT, W);
            p.shape(&Pen::oval(pos2(-0.03, -0.56), vec2(0.2, 0.05)), Tone::Lava, W * 0.7);
            let sea = p.blob(pos2(0.0, 0.14), vec2(1.45, 0.24), 0.14, 50);
            p.area(&sea, Tone::Sea);
            lava(
                &mut p,
                &[
                    (-0.02, 0.54, 0.04),
                    (0.14, 0.42, 0.05),
                    (-0.16, 0.28, 0.07),
                    (-0.02, 0.1, 0.1),
                    (-0.3, -0.06, 0.17),
                ],
                -0.2,
                W * 0.6,
            );
            lava(&mut p, &[(-0.12, 0.27, 0.04), (-0.45, 0.2, 0.04), (-0.62, 0.06, 0.05)], 0.0, W * 0.4);
            puffs(
                &mut p,
                &[
                    (-0.5, -0.1, 0.14, 0.1),
                    (-0.3, -0.07, 0.16, 0.13),
                    (-0.1, -0.11, 0.14, 0.09),
                    (-0.44, 0.06, 0.08, 0.07),
                ],
                Tone::Foam,
                W * 0.6,
            );
            swell(&mut p, pos2(0.2, 0.14), 0.8, W * 0.6, Tone::Foam);
            swell(&mut p, pos2(-0.5, 0.27), 1.0, W * 0.6, Tone::Foam);
        }
        // Cut open: the chamber, the chimney and the layers of old ashes.
        3 => {
            puffs(
                &mut p,
                &[(0.05, 1.05, 0.1, 0.09), (0.14, 1.2, 0.14, 0.12), (0.3, 1.36, 0.19, 0.14)],
                Tone::Smoke,
                W * 0.6,
            );
            for (y, h, color) in
                [(0.0, 0.26, Tone::Earth), (-0.26, 0.24, Tone::Dune), (-0.5, 0.36, Tone::DarkEarth)]
            {
                p.area(&up(&[(-1.0, y), (1.0, y), (1.0, y - h), (-1.0, y - h)]), color);
                p.line(&up(&[(-1.0, y), (1.0, y)]), W * 0.5, Tone::Ink);
            }
            p.ring(&up(&[(-1.0, 0.0), (1.0, 0.0), (1.0, -0.86), (-1.0, -0.86)]), W, Tone::Ink);
            let cone = bow(&[
                (-0.85, 0.0),
                (-0.5, 0.28),
                (-0.27, 0.62),
                (-0.14, 0.95),
                (0.14, 0.95),
                (0.27, 0.62),
                (0.5, 0.28),
                (0.85, 0.0),
            ]);
            for (i, color) in [Tone::DarkRock, Tone::Rock, Tone::DarkRock, Tone::Wall].into_iter().enumerate()
            {
                let f = 1.0 - 0.2 * i as f32;
                let layer: Vec<_> =
                    cone.iter().map(|e| pos2(e.x * f, e.y * (1.0 - 0.06 * i as f32))).collect();
                p.area(&layer, color);
            }
            p.ring(&cone, W, Tone::Ink);
            let chamber = [
                (-0.06, 0.95),
                (-0.05, 0.3),
                (-0.08, -0.25),
                (-0.45, -0.4),
                (-0.5, -0.6),
                (-0.2, -0.74),
                (0.2, -0.72),
                (0.52, -0.6),
                (0.42, -0.38),
                (0.08, -0.25),
                (0.05, 0.3),
                (0.06, 0.95),
            ];
            lava(&mut p, &[(0.0, -0.1, 0.03), (0.2, 0.12, 0.03), (0.42, 0.34, 0.03)], 0.0, W * 0.5);
            p.shape(&bow(&chamber), Tone::Lava, W * 0.8);
            p.area(
                &bow(&[
                    (0.0, 0.8),
                    (-0.025, 0.2),
                    (-0.04, -0.34),
                    (-0.3, -0.5),
                    (0.0, -0.62),
                    (0.32, -0.5),
                    (0.04, -0.34),
                    (0.025, 0.2),
                    (0.0, 0.8),
                ]),
                Tone::Gold,
            );
        }
        // The rim of an old crater stands in the sea, a young cone in its middle.
        4 => {
            let all = p.blob(pos2(0.0, 0.08), vec2(1.3, 0.78), 0.12, 60);
            p.area(&all, Tone::Shallow);
            p.ring(&scaled(&all, pos2(0.0, 0.08), 0.94), W * 0.5, Tone::Sea);
            let rim = Pen::oval(pos2(0.0, -0.08), vec2(1.05, 0.5));
            raised(&mut p, &rim, 0.24, Tone::Meadow, EARTH, W);
            // The inner wall is seen at the far side only.
            p.shape(&Pen::oval(pos2(0.0, -0.06), vec2(0.8, 0.34)), Tone::DarkEarth, W);
            let water: Vec<_> = Pen::oval(pos2(0.0, -0.02), vec2(0.78, 0.29));
            p.area(&water, Tone::Deep);
            puffs(
                &mut p,
                &[(0.04, 0.5, 0.06, 0.05), (0.1, 0.62, 0.08, 0.07), (0.2, 0.75, 0.11, 0.09)],
                Tone::Smoke,
                W * 0.6,
            );
            cone(&mut p, (-0.36, -0.1), vec2(0.72, 0.5), 0.12, ROCK, Tone::Lava);
            // Here the sea came in.
            let (west, east) =
                ([(0.42, -0.23), (0.56, -0.35), (0.56, -0.59)], [(0.88, -0.45), (0.88, -0.2), (0.66, -0.13)]);
            let gap: Vec<_> = west.into_iter().chain(east).chain([(0.6, -0.04), (0.38, -0.14)]).collect();
            p.area(&up(&gap), Tone::Deep);
            p.line(&up(&west), W, Tone::Ink);
            p.line(&up(&east), W, Tone::Ink);
            swell(&mut p, pos2(0.6, 0.34), 0.22, W * 0.6, Tone::Foam);
            swell(&mut p, pos2(-0.66, 0.08), 0.3, W * 0.6, Tone::Foam);
            for (x, s) in [(-0.34, 0.1), (-0.2, 0.12), (-0.08, 0.1)] {
                p.house(pos2(x - 0.16, -0.5), s, Tone::Blue);
            }
        }
        // The ground is torn, and fire stands in the crack.
        5 => {
            let ground = p.blob(pos2(0.0, 0.0), vec2(1.25, 0.42), 0.25, 50);
            raised(&mut p, &ground, 0.12, Tone::DarkRock, [Tone::Coal, Tone::Ink], W);
            let crack = [
                (-1.0, -0.12, 0.01),
                (-0.6, 0.02, 0.07),
                (-0.2, -0.04, 0.1),
                (0.25, 0.06, 0.1),
                (0.65, 0.02, 0.07),
                (1.0, 0.14, 0.01),
            ];
            lava(&mut p, &crack, -1.0, W);
            for (x, y, h) in [(0.68, 0.02, 0.5), (0.26, 0.05, 0.85), (-0.62, 0.0, 0.55), (-0.18, -0.04, 1.05)]
            {
                fountain(&mut p, x, y, h);
            }
            for way in [
                [(-0.5, -0.05), (-0.56, -0.2), (-0.44, -0.3)],
                [(0.3, -0.03), (0.42, -0.16), (0.36, -0.28)],
                [(0.5, 0.1), (0.62, 0.22), (0.56, 0.32)],
                [(-0.5, 0.1), (-0.66, 0.2), (-0.6, 0.3)],
            ] {
                p.line(&up(&way), W * 0.7, Tone::Ink);
            }
        }
        // Hot water shoots out of a basin with coloured rims.
        6 => {
            let at = pos2(0.0, 0.0);
            let edge = p.blob(at, vec2(1.05, 0.34), 0.16, 60);
            p.shape(&edge, Tone::Gold, W);
            p.area(&scaled(&edge, at, 0.86), Tone::Autumn);
            p.area(&scaled(&edge, at, 0.74), Tone::Foam);
            p.area(&scaled(&edge, at, 0.64), Tone::Deep);
            p.area(&scaled(&edge, at, 0.4), Tone::Sea);
            let steam = [
                (-0.3, 1.5, 0.22, 0.17),
                (0.0, 1.66, 0.28, 0.22),
                (0.32, 1.52, 0.24, 0.18),
                (-0.18, 1.3, 0.2, 0.16),
                (0.2, 1.28, 0.22, 0.16),
            ];
            puffs(&mut p, &steam, Tone::Foam, W * 0.7);
            let jet = bow(&[
                (-0.12, 0.0),
                (-0.09, 0.6),
                (-0.16, 1.0),
                (-0.42, 1.24),
                (-0.5, 1.0),
                (-0.56, 1.22),
                (-0.34, 1.46),
                (-0.1, 1.4),
                (0.0, 1.56),
                (0.12, 1.4),
                (0.34, 1.44),
                (0.56, 1.18),
                (0.5, 0.98),
                (0.42, 1.22),
                (0.16, 1.0),
                (0.09, 0.6),
                (0.12, 0.0),
            ]);
            p.shape(&jet, Tone::Shallow, W);
            for way in [[(-0.03, 0.1), (-0.02, 0.7), (-0.1, 1.2)], [(0.04, 0.05), (0.04, 0.6), (0.1, 1.15)]] {
                p.line(&bow(&way), W * 0.9, Tone::Foam);
            }
            for (x, y) in [(-0.5, 0.8), (0.52, 0.78), (-0.36, 0.55), (0.38, 0.5), (0.24, 0.76), (-0.25, 0.85)]
            {
                p.area(&dot(pos2(x, -y), vec2(0.022, 0.036)), Tone::Sea);
            }
            for (x, y, s) in
                [(-0.96, 0.02, 0.13), (-0.74, -0.24, 0.1), (0.94, -0.06, 0.14), (0.66, -0.27, 0.09)]
            {
                p.stone(pos2(x, -y), s, Tone::Rock);
            }
        }
        // Below the waves, where new land begins.
        7 => {
            p.area(&up(&[(-1.1, 0.95), (1.1, 0.95), (1.1, 0.0), (-1.1, 0.0)]), Tone::Sea);
            p.area(&up(&[(-1.1, 0.5), (1.1, 0.5), (1.1, 0.0), (-1.1, 0.0)]), Tone::Deep);
            puffs(
                &mut p,
                &[
                    (-0.16, 1.02, 0.16, 0.1),
                    (0.06, 1.1, 0.2, 0.16),
                    (0.28, 1.02, 0.16, 0.1),
                    (0.1, 1.32, 0.15, 0.12),
                    (0.24, 1.48, 0.11, 0.09),
                ],
                Tone::Foam,
                W * 0.6,
            );
            p.area(&up(&[(-0.4, 0.95), (0.5, 0.95), (0.5, 0.86), (-0.4, 0.86)]), Tone::Sea);
            swell(&mut p, pos2(-1.1, -0.95), 2.2, W * 1.3, Tone::Ink);
            swell(&mut p, pos2(-1.0, -0.85), 2.0, W * 0.6, Tone::Foam);
            cone(&mut p, (-0.75, 0.0), vec2(1.5, 0.55), 0.12, BURNT, Tone::Lava);
            lava(
                &mut p,
                &[(-0.04, 0.53, 0.05), (-0.1, 0.34, 0.04), (-0.05, 0.18, 0.05), (-0.16, 0.02, 0.06)],
                0.0,
                W * 0.5,
            );
            for (x, y, r) in [
                (-0.08, 0.66, 0.05),
                (0.08, 0.7, 0.065),
                (0.0, 0.8, 0.045),
                (0.16, 0.8, 0.04),
                (-0.14, 0.78, 0.035),
            ] {
                p.shape(&dot(pos2(x, -y), Vec2::splat(r)), Tone::Foam, W * 0.4);
            }
            p.shape(
                &bow(&[
                    (-1.1, 0.0),
                    (-1.1, 0.1),
                    (-0.8, 0.08),
                    (-0.4, 0.03),
                    (0.0, 0.05),
                    (0.5, 0.03),
                    (0.85, 0.1),
                    (1.1, 0.06),
                    (1.1, 0.0),
                ]),
                Tone::Dune,
                W * 0.6,
            );
            for (x, s) in [(-0.82, 1.0), (0.84, -1.0)] {
                let y = 0.42;
                p.shape(
                    &bow(&[
                        (x - 0.12 * s, y),
                        (x, y + 0.06),
                        (x + 0.1 * s, y),
                        (x + 0.18 * s, y + 0.06),
                        (x + 0.18 * s, y - 0.06),
                        (x + 0.1 * s, y),
                        (x, y - 0.06),
                        (x - 0.12 * s, y),
                    ]),
                    Tone::Gold,
                    W * 0.5,
                );
            }
        }
        // Young red cones of cinders in a row, on black sand.
        8 => {
            let sand = p.blob(pos2(0.05, 0.02), vec2(1.35, 0.2), 0.2, 50);
            p.area(&sand, Tone::Coal);
            for (x, y, w, h, colors) in [
                (0.35, 0.06, 0.8, 0.46, [Tone::Roof, Tone::DarkEarth]),
                (-1.15, 0.04, 0.9, 0.5, [Tone::Autumn, Tone::Roof]),
                (-0.5, 0.0, 1.05, 0.66, [Tone::Roof, Tone::DarkEarth]),
                (0.62, -0.06, 0.6, 0.3, [Tone::Autumn, Tone::Roof]),
            ] {
                cone(&mut p, (x, y), vec2(w, h), 0.19, colors, Tone::Coal);
            }
            for x in [-0.85, -0.6, 0.3, 0.45] {
                p.stone(pos2(x, 0.06), 0.06, Tone::DarkRock);
            }
        }
        // The seat of a dark lord: a black tower above the glowing crater.
        _ => {
            puffs(
                &mut p,
                &[
                    (-0.62, 1.28, 0.22, 0.08),
                    (-0.4, 1.36, 0.22, 0.13),
                    (-0.14, 1.3, 0.22, 0.09),
                    (0.3, 1.5, 0.2, 0.08),
                    (0.52, 1.56, 0.2, 0.12),
                    (0.76, 1.5, 0.2, 0.08),
                ],
                Tone::DarkRock,
                W * 0.6,
            );
            let edge = [
                (-1.1, 0.0),
                (-0.94, 0.3),
                (-0.8, 0.36),
                (-0.66, 0.72),
                (-0.62, 1.02),
                (-0.5, 0.84),
                (-0.4, 0.94),
                (-0.3, 0.72),
                (0.3, 0.72),
                (0.42, 0.98),
                (0.5, 0.84),
                (0.64, 1.08),
                (0.68, 0.7),
                (0.84, 0.4),
                (0.94, 0.32),
                (1.1, 0.0),
            ];
            let dark = [
                (0.3, 0.72),
                (0.42, 0.98),
                (0.5, 0.84),
                (0.64, 1.08),
                (0.68, 0.7),
                (0.84, 0.4),
                (0.94, 0.32),
                (1.1, 0.0),
                (0.5, 0.0),
                (0.56, 0.3),
                (0.36, 0.5),
            ];
            p.shape(&Pen::oval(pos2(0.0, -0.72), vec2(0.44, 0.12)), Tone::Lava, W * 0.7);
            let tower = [
                (-0.16, 0.6),
                (-0.12, 1.3),
                (-0.22, 1.42),
                (-0.2, 1.66),
                (-0.1, 1.5),
                (0.0, 1.84),
                (0.1, 1.5),
                (0.2, 1.66),
                (0.22, 1.42),
                (0.12, 1.3),
                (0.16, 0.6),
            ];
            let side =
                [(0.03, 0.6), (0.03, 1.72), (0.1, 1.5), (0.2, 1.66), (0.22, 1.42), (0.12, 1.3), (0.16, 0.6)];
            mass(&mut p, &up(&tower), &up(&side), [Tone::Iron, Tone::Coal], W * 0.8);
            p.area(&dot(pos2(-0.02, -1.4), vec2(0.045, 0.07)), Tone::Lava);
            for y in [1.14, 0.94] {
                p.area(&dot(pos2(-0.04, -y), vec2(0.022, 0.04)), Tone::Gold);
            }
            mass(&mut p, &up(&edge), &up(&dark), BURNT, W);
            lava(
                &mut p,
                &[
                    (0.0, 0.72, 0.16),
                    (0.02, 0.56, 0.07),
                    (-0.1, 0.36, 0.06),
                    (0.04, 0.16, 0.08),
                    (-0.04, 0.0, 0.12),
                ],
                0.0,
                W * 0.5,
            );
            lava(
                &mut p,
                &[(-0.02, 0.5, 0.03), (-0.34, 0.34, 0.035), (-0.4, 0.14, 0.04), (-0.56, 0.0, 0.05)],
                0.0,
                W * 0.4,
            );
            ticks(
                &mut p,
                &[
                    (-0.62, 0.66, 0.03, -0.2),
                    (-0.78, 0.26, 0.04, -0.14),
                    (0.3, 0.36, 0.04, -0.18),
                    (0.72, 0.5, 0.04, -0.2),
                ],
                W * 0.6,
            );
        }
    }
    p.done()
}
