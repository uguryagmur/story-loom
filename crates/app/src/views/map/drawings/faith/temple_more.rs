//! More houses of faith: on rocks, in deserts, in old tales.

use super::pen::Pen;
use super::temple_props::*;
use crate::theme::Tone;

pub fn draw(p: &mut Pen, n: usize) {
    match n {
        // A monastery high on its crag.
        8 => {
            let rock = [
                (-0.95, 0.0),
                (0.98, 0.0),
                (0.84, 0.5),
                (0.92, 0.8),
                (0.78, 1.3),
                (0.86, 1.62),
                (-0.86, 1.62),
                (-0.74, 1.2),
                (-0.86, 0.85),
                (-0.78, 0.45),
            ];
            let shadow = [
                (0.3, 0.0),
                (0.98, 0.0),
                (0.84, 0.5),
                (0.92, 0.8),
                (0.78, 1.3),
                (0.86, 1.62),
                (0.42, 1.62),
                (0.28, 1.2),
                (0.46, 0.8),
                (0.24, 0.4),
            ];
            lit(p, &rock, &shadow, Tone::Rock, INK);
            for (x, y, h) in [(-0.55, 0.9, 0.5), (-0.1, 0.2, 0.34), (0.1, 0.95, 0.4), (0.6, 0.3, 0.44)] {
                stroke(p, &[(x, y), (x + 0.05, y + h * 0.5), (x, y + h)], FINE, Tone::Soft);
            }
            // The steps up the rock.
            let path = [(-0.3, 0.0), (-0.52, 0.34), (-0.02, 0.66), (-0.36, 1.0), (0.12, 1.3), (-0.02, 1.62)];
            stroke(p, &path, 0.1, Tone::Ink);
            stroke(p, &path, 0.055, Tone::Wall);
            wall(p, -0.52, 1.62, 0.62, 0.42, Tone::Wall, FINE);
            poly(p, &[(-0.9, 2.02), (-0.14, 2.02), (-0.28, 2.24), (-0.76, 2.24)], Tone::Roof, FINE);
            wall(p, 0.56, 1.62, 0.6, 0.5, Tone::Wall, FINE);
            poly(p, &[(0.18, 2.1), (0.94, 2.1), (0.8, 2.34), (0.32, 2.34)], Tone::Roof, FINE);
            for (x, y) in [(-0.68, 1.78), (-0.48, 1.78), (0.42, 1.86), (0.62, 1.86)] {
                arch(p, x, y, 0.09, 0.15, Tone::Ink);
            }
            wall(p, 0.02, 1.62, 0.56, 0.66, Tone::Wall, INK);
            wall(p, 0.02, 2.28, 0.36, 0.2, Tone::Wall, FINE);
            round(p, 0.02, 2.48, (0.46, 0.3), &DOME, Tone::Roof, INK);
            spire_cross(p, 0.02, 2.76, 0.26, 0.04);
            arch(p, 0.0, 1.62, 0.2, 0.36, Tone::Wood);
            arch(p, 0.0, 2.32, 0.09, 0.14, Tone::Ink);
            puffs(p, &[(-0.92, 0.06, 0.12), (-1.08, 0.04, 0.09)], Tone::DarkLeaf, FINE);
            puffs(p, &[(0.98, 0.06, 0.13), (1.14, 0.04, 0.09)], Tone::DarkLeaf, FINE);
        }
        // An Egyptian temple: two sloping towers with a gate, and its colossi.
        9 => {
            for s in [-1.0, 1.0] {
                for x in [0.5, 0.92] {
                    pennant(p, s * x, 1.2, 0.62, 0.22, Tone::Roof);
                }
                let side = [(1.0, 0.0), (0.84, 0.92), (0.98, 1.0)];
                turned(p, s * 0.72, 0.0, (1.0, 1.42), &side, Tone::Sand, INK);
                stroke(p, &[(s * 0.72 - 0.42, 1.3), (s * 0.72 + 0.42, 1.3)], FINE, Tone::Ink);
                for (k, color) in [Tone::Roof, Tone::Deep, Tone::Roof].into_iter().enumerate() {
                    patch(p, s * 0.72, 1.08 + k as f32 * 0.06, 0.8, 0.035, color);
                }
            }
            slab(p, 0.0, 0.0, 0.5, 1.06, Tone::Sand, INK);
            patch(p, 0.0, 0.0, 0.28, 0.76, Tone::Ink);
            // The winged sun above the gate.
            for s in [-1.0, 1.0] {
                poly(
                    p,
                    &[(0.0, 0.87), (s * 0.22, 0.97), (s * 0.22, 0.91), (0.0, 0.81)],
                    Tone::Deep,
                    FINE * 0.7,
                );
            }
            disc(p, 0.0, 0.88, (0.06, 0.06), Tone::Lava, FINE * 0.7);
            for s in [-1.0, 1.0] {
                // A king on his throne.
                let x = s * 0.62;
                slab(p, x, 0.0, 0.42, 0.1, Tone::Dune, FINE);
                slab(p, x, 0.1, 0.34, 0.22, Tone::Dune, FINE);
                poly(
                    p,
                    &[
                        (x - 0.13, 0.1),
                        (x + 0.13, 0.1),
                        (x + 0.13, 0.36),
                        (x + 0.17, 0.62),
                        (x - 0.17, 0.62),
                        (x - 0.13, 0.36),
                    ],
                    Tone::Wall,
                    FINE,
                );
                stroke(p, &[(x, 0.1), (x, 0.34)], FINE, Tone::Ink);
                poly(
                    p,
                    &[(x - 0.15, 0.6), (x + 0.15, 0.6), (x + 0.1, 0.84), (x - 0.1, 0.84)],
                    Tone::Gold,
                    FINE,
                );
                disc(p, x, 0.72, (0.065, 0.08), Tone::Skin, FINE * 0.7);
            }
            ground(p, 0.0, -0.02, (1.34, 0.05), Tone::Dune);
        }
        // A step pyramid of the jungle with its long stair.
        10 => {
            for k in 0..5 {
                wall(p, 0.0, k as f32 * 0.24, 2.5 - k as f32 * 0.37, 0.24, Tone::Rock, INK);
            }
            let y = 1.2;
            lit(
                p,
                &[(-0.36, 0.0), (0.36, 0.0), (0.24, y), (-0.24, y)],
                &[(0.24, 0.0), (0.36, 0.0), (0.24, y), (0.16, y)],
                Tone::Wall,
                INK,
            );
            for k in 1..11 {
                let t = k as f32 / 11.0;
                let w = 0.36 - 0.12 * t;
                stroke(p, &[(-w, t * y), (w, t * y)], FINE * 0.9, Tone::Soft);
            }
            wall(p, 0.0, y, 0.74, 0.34, Tone::Wall, INK);
            patch(p, 0.0, y, 0.18, 0.25, Tone::Ink);
            for s in [-1.0, 1.0] {
                patch(p, s * 0.22, y + 0.06, 0.09, 0.19, Tone::Roof);
                puffs(
                    p,
                    &[(s * 1.28, 0.1, 0.13), (s * 1.12, 0.06, 0.09), (s * 1.42, 0.06, 0.09)],
                    Tone::DarkLeaf,
                    FINE,
                );
            }
            slab(p, 0.0, y + 0.34, 0.86, 0.09, Tone::Roof, INK);
            poly(
                p,
                &[(-0.25, y + 0.43), (0.25, y + 0.43), (0.18, y + 0.72), (-0.18, y + 0.72)],
                Tone::Wall,
                INK,
            );
            for x in [-0.08, 0.08] {
                patch(p, x, y + 0.5, 0.07, 0.13, Tone::Roof);
            }
        }
        // A red gate before a small shrine.
        11 => {
            ground(p, 0.0, 0.0, (1.4, 0.1), Tone::Meadow);
            flat(p, &[(-0.34, -0.1), (0.34, -0.1), (0.16, 0.1), (-0.16, 0.1)], Tone::Wall);
            for k in 0..3 {
                slab(p, 0.0, 0.05 + k as f32 * 0.06, 0.66 - k as f32 * 0.08, 0.06, Tone::Rock, FINE * 0.8);
            }
            slab(p, 0.0, 0.23, 0.56, 0.32, Tone::Wall, FINE);
            patch(p, 0.0, 0.23, 0.2, 0.28, Tone::Wood);
            for s in [-1.0, 1.0] {
                patch(p, s * 0.23, 0.23, 0.05, 0.32, Tone::Wood);
                stroke(p, &[(s * -0.04, 0.84), (s * 0.13, 1.0)], 0.04, Tone::Ink);
            }
            let roof = [
                (-0.5, 0.56),
                (0.0, 0.52),
                (0.5, 0.56),
                (0.32, 0.68),
                (0.2, 0.88),
                (-0.2, 0.88),
                (-0.32, 0.68),
            ];
            lit(
                p,
                &roof,
                &[(0.16, 0.53), (0.5, 0.56), (0.32, 0.68), (0.2, 0.88), (0.08, 0.88)],
                Tone::DarkLeaf,
                FINE,
            );
            for s in [-1.0, 1.0] {
                beam(p, &[(s * 0.86, 0.0), (s * 0.74, 1.5)], 0.13, Tone::Lava);
                slab(p, s * 0.86, -0.02, 0.24, 0.12, Tone::Coal, FINE);
            }
            slab(p, 0.0, 1.14, 1.86, 0.12, Tone::Lava, INK);
            slab(p, 0.0, 1.26, 0.13, 0.22, Tone::Lava, FINE);
            let top = [
                (-1.16, 1.58),
                (-0.5, 1.48),
                (0.5, 1.48),
                (1.16, 1.58),
                (1.22, 1.74),
                (0.5, 1.62),
                (-0.5, 1.62),
                (-1.22, 1.74),
            ];
            poly(p, &top, Tone::Lava, INK);
            poly(
                p,
                &[
                    (-1.22, 1.72),
                    (-0.5, 1.61),
                    (0.5, 1.61),
                    (1.22, 1.72),
                    (1.26, 1.82),
                    (0.5, 1.7),
                    (-0.5, 1.7),
                    (-1.26, 1.82),
                ],
                Tone::Coal,
                FINE,
            );
            for s in [-1.0, 1.0] {
                // A lantern of stone.
                let x = s * 1.2;
                slab(p, x, -0.02, 0.26, 0.07, Tone::Rock, FINE);
                slab(p, x, 0.05, 0.1, 0.28, Tone::Rock, FINE);
                slab(p, x, 0.33, 0.2, 0.16, Tone::Gold, FINE);
                gable(p, x, 0.49, 0.36, 0.16, Tone::Rock, FINE);
            }
        }
        // An altar of stone with its fire.
        12 => {
            p.part = 0.6;
            let y = steps(p, 0.0, 0.0, 2.2, 2, Tone::Rock);
            for s in [-1.0, 1.0] {
                let x = s * 0.86;
                beam(p, &[(x, y), (x, 0.98)], 0.07, Tone::Wood);
                turned(p, x, 0.94, (0.3, 0.16), &[(0.5, 0.0), (1.0, 1.0)], Tone::Iron, FINE);
                flame(p, x, 1.08, 0.42);
            }
            lit(
                p,
                &[(-0.48, y), (0.48, y), (0.42, 0.74), (-0.42, 0.74)],
                &[(0.26, y), (0.48, y), (0.42, 0.74), (0.22, 0.74)],
                Tone::Rock,
                INK,
            );
            wall(p, 0.0, 0.72, 1.24, 0.17, Tone::Rock, INK);
            // The spiral in its front.
            let spiral: Vec<Spot> = (0..30)
                .map(|i| i as f32 * 0.42)
                .map(|a| (-0.04 + a.cos() * a * 0.0145, 0.46 + a.sin() * a * 0.0145))
                .collect();
            stroke(p, &spiral, 0.032, Tone::Ink);
            turned(p, 0.0, 0.89, (0.62, 0.2), &[(0.5, 0.0), (0.9, 0.5), (1.0, 1.0)], Tone::Gold, INK);
            flame(p, 0.0, 1.06, 0.84);
            flame(p, -0.2, 1.06, 0.42);
            flame(p, 0.2, 1.06, 0.46);
            tufts(p, &[(-1.12, 0.0), (1.13, 0.0)], 0.13, Tone::DarkLeaf);
            stroke(p, &[(-0.5, 0.88), (-0.42, 0.8), (-0.45, 0.72)], FINE, Tone::Ink);
        }
        // An Orthodox church under golden onions.
        13 => {
            for s in [-1.0, 1.0] {
                wall(p, s * 0.36, 1.05, 0.2, 0.36, Tone::Snow, FINE);
                onion_dome(p, s * 0.36, 1.41, 0.36, Tone::Deep);
            }
            wall(p, 0.0, 1.05, 0.38, 0.72, Tone::Snow, INK);
            for x in [-0.09, 0.04] {
                arch(p, x, 1.34, 0.07, 0.32, Tone::Ink);
            }
            onion_dome(p, 0.0, 1.77, 0.6, Tone::Gold);
            for s in [-1.0, 1.0] {
                wall(p, s * 0.68, 1.0, 0.24, 0.4, Tone::Snow, FINE);
                arch(p, s * 0.68 - 0.03, 1.08, 0.07, 0.24, Tone::Ink);
                onion_dome(p, s * 0.68, 1.4, 0.42, Tone::Deep);
            }
            // The white cube with its three round gables.
            patch(p, 0.0, 0.0, 1.76, 0.9, Tone::Snow);
            patch(p, 0.76, 0.0, 0.24, 0.9, Tone::Ice);
            for i in 0..3 {
                let x = -0.587 + i as f32 * 0.587;
                let edge = arch_way(x, 0.84, 0.587, 0.34, false);
                flat(p, &edge, if i == 2 { Tone::Ice } else { Tone::Snow });
                stroke(p, &edge[1..edge.len() - 1], INK, Tone::Ink);
                arch(p, x, 0.52, 0.11, 0.38, Tone::Ink);
            }
            stroke(p, &[(-0.88, 0.88), (-0.88, 0.0), (0.88, 0.0), (0.88, 0.88)], INK, Tone::Ink);
            for x in [-0.293, 0.293] {
                stroke(p, &[(x, 0.0), (x, 0.88)], FINE, Tone::Ink);
            }
            slab(p, 0.0, 0.0, 0.5, 0.4, Tone::Snow, FINE);
            gable(p, 0.0, 0.4, 0.6, 0.24, Tone::DarkLeaf, FINE);
            arch(p, 0.0, 0.0, 0.26, 0.34, Tone::Wood);
            slab(p, 0.0, -0.07, 1.96, 0.08, Tone::Rock, FINE);
        }
        // An oracle on her tripod, in the smoke that rises from the cleft.
        14 => {
            let cave = [
                (-1.3, 0.0),
                (1.3, 0.0),
                (1.22, 0.6),
                (1.04, 0.95),
                (0.9, 1.35),
                (0.52, 1.62),
                (0.1, 1.72),
                (-0.4, 1.66),
                (-0.78, 1.4),
                (-0.98, 0.98),
                (-1.24, 0.66),
            ];
            let shadow = [
                (0.76, 0.0),
                (1.3, 0.0),
                (1.22, 0.6),
                (1.04, 0.95),
                (0.9, 1.35),
                (0.52, 1.62),
                (0.1, 1.72),
                (0.46, 1.38),
                (0.8, 0.9),
            ];
            lit(p, &cave, &shadow, Tone::Rock, INK);
            soft(
                p,
                &[
                    (-0.78, 0.02),
                    (0.78, 0.02),
                    (0.8, 0.5),
                    (0.56, 1.1),
                    (0.1, 1.36),
                    (-0.42, 1.2),
                    (-0.76, 0.6),
                ],
                Tone::Coal,
                INK,
            );
            flat(
                p,
                &[
                    (-0.5, 0.18),
                    (-0.16, 0.05),
                    (0.02, 0.13),
                    (0.26, 0.05),
                    (0.5, 0.16),
                    (0.2, 0.24),
                    (-0.1, 0.22),
                ],
                Tone::Lava,
            );
            puffs(
                p,
                &[(-0.44, 0.34, 0.1), (-0.5, 0.58, 0.13), (-0.38, 0.84, 0.14), (-0.5, 1.1, 0.14)],
                Tone::Smoke,
                FINE,
            );
            puffs(
                p,
                &[(0.46, 0.3, 0.1), (0.5, 0.52, 0.12), (0.42, 0.78, 0.13), (0.46, 1.0, 0.11)],
                Tone::Smoke,
                FINE,
            );
            puffs(
                p,
                &[
                    (-0.3, 1.34, 0.2),
                    (-0.05, 1.62, 0.24),
                    (0.26, 1.86, 0.24),
                    (0.6, 2.02, 0.18),
                    (0.88, 2.08, 0.12),
                ],
                Tone::Smoke,
                FINE,
            );
            for x in [-0.2, 0.0, 0.2] {
                stroke(p, &[(x * 0.7, 0.46), (x * 1.25, 0.1)], 0.045, Tone::Gold);
            }
            disc(p, 0.0, 0.46, (0.24, 0.06), Tone::Gold, FINE);
            // She sits, with raised arms.
            for s in [-1.0, 1.0] {
                beam(p, &[(s * 0.1, 0.84), (s * 0.27, 0.86), (s * 0.3, 1.06)], 0.05, Tone::Skin);
            }
            poly(
                p,
                &[(-0.2, 0.22), (0.2, 0.22), (0.2, 0.5), (0.13, 0.92), (-0.13, 0.92), (-0.2, 0.5)],
                Tone::Lava,
                FINE,
            );
            stroke(p, &[(-0.07, 0.24), (-0.05, 0.5)], FINE, Tone::DarkEarth);
            round(
                p,
                0.0,
                0.88,
                (0.28, 0.27),
                &[(1.0, 0.0), (0.84, 0.5), (0.6, 0.9), (0.0, 1.0)],
                Tone::Snow,
                FINE,
            );
            disc(p, 0.0, 1.0, (0.075, 0.09), Tone::Skin, FINE * 0.7);
            for s in [-1.0, 1.0] {
                column(p, s * 0.98, 0.0, 0.2, 1.0, Tone::Wall);
                turned(p, s * 0.98, 1.0, (0.34, 0.14), &[(0.4, 0.0), (1.0, 1.0)], Tone::Gold, FINE);
                flame(p, s * 0.98, 1.12, 0.32);
            }
            steps(p, 0.0, -0.18, 2.5, 2, Tone::Wall);
        }
        // A temple of the sun: a golden disc over a stair, as if it rose there.
        _ => {
            for i in 1..12 {
                let a = i as f32 * std::f32::consts::PI / 12.0;
                let far = if i % 2 == 0 { 1.1 } else { 0.9 };
                let q = |a: f32, r: f32| (a.cos() * r, 1.06 + a.sin() * r);
                poly(p, &[q(a - 0.09, 0.56), q(a + 0.09, 0.56), q(a, far)], Tone::Gold, FINE);
            }
            disc(p, 0.0, 1.06, (0.6, 0.6), Tone::Gold, INK);
            p.ring(&Pen::oval(at(0.0, 1.06), eframe::egui::Vec2::splat(0.47)), FINE, Tone::Autumn);
            // The face of the sun.
            for s in [-1.0, 1.0] {
                disc(p, s * 0.18, 1.18, (0.06, 0.045), Tone::Snow, FINE);
                bow(p, &[(s * 0.09, 1.29), (s * 0.19, 1.33), (s * 0.29, 1.27)], FINE, Tone::Ink);
            }
            stroke(p, &[(0.02, 1.2), (-0.05, 1.03), (0.04, 1.03)], FINE, Tone::Ink);
            bow(p, &[(-0.16, 0.95), (0.0, 0.89), (0.16, 0.95)], 0.035, Tone::Ink);
            for s in [-1.0, 1.0] {
                turned(
                    p,
                    s * 0.86,
                    0.3,
                    (0.44, 0.9),
                    &[(1.0, 0.0), (0.8, 0.9), (1.0, 0.9), (1.0, 1.0)],
                    Tone::Sand,
                    INK,
                );
                patch(p, s * 0.86, 0.5, 0.12, 0.4, Tone::Roof);
                turned(p, s * 0.86, 1.2, (0.34, 0.12), &[(0.5, 0.0), (1.0, 1.0)], Tone::Iron, FINE);
                flame(p, s * 0.86, 1.3, 0.34);
            }
            for (y, w) in [(0.0, 2.5), (0.16, 2.26)] {
                wall(p, 0.0, y, w, 0.16, Tone::Sand, INK);
            }
            slab(p, 0.0, 0.32, 1.28, 0.36, Tone::Sand, INK);
            lit(
                p,
                &[(-0.4, 0.0), (0.4, 0.0), (0.28, 0.68), (-0.28, 0.68)],
                &[(0.26, 0.0), (0.4, 0.0), (0.28, 0.68), (0.18, 0.68)],
                Tone::Wall,
                INK,
            );
            for k in 1..7 {
                let t = k as f32 / 7.0;
                stroke(p, &[(-0.4 + 0.12 * t, t * 0.68), (0.4 - 0.12 * t, t * 0.68)], FINE, Tone::Soft);
            }
            for s in [-1.0, 1.0] {
                figure(p, s * 0.72, 0.0, 0.34, Tone::Snow);
            }
        }
    }
}

/// An onion with the cross of the East on it.
fn onion_dome(p: &mut Pen, x: f32, y: f32, w: f32, color: Tone) {
    round(p, x, y, (w, w * 1.15), &ONION, color, if w > 0.5 { INK } else { FINE });
    let (y, h) = (y + w * 1.12, 0.16 + w * 0.22);
    stroke(p, &[(x, y), (x, y + h)], FINE * 1.2, Tone::Ink);
    for (up, half, slant) in [(0.84, 0.13, 0.0), (0.62, 0.24, 0.0), (0.28, 0.15, 0.07)] {
        stroke(
            p,
            &[(x - half * h, y + (up + slant) * h), (x + half * h, y + (up - slant) * h)],
            FINE,
            Tone::Ink,
        );
    }
}
