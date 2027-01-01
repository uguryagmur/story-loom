//! Ships of war, from the trireme to the ironclad.

use super::pen::{Art, Pen};
use super::ship_props::{FINE, Hand, Spot};
use super::warship_more;
use crate::theme::Tone;

pub fn warship(n: usize) -> Art {
    let mut p = Pen::new(164, n);
    let parts = [1.0, 0.8, 0.9, 0.9, 0.8, 0.8, 0.8, 1.0, 0.9, 1.0, 0.8, 0.6, 0.8, 1.0, 1.0, 0.9];
    p.part = parts[n.min(15)];
    if n > 6 {
        return warship_more::more(p, n);
    }
    let mut h = Hand::new(&mut p).bold(if n == 1 || n == 5 { 1.15 } else { 1.5 });
    match n {
        // A ship of the line with three rows of guns.
        0 => {
            h.bar((1.3, -0.85), (2.2, -1.4), 0.06, Tone::Wood);
            h.lateen((2.1, -1.35), (1.0, -2.6), (1.2, -1.15), Tone::Snow);
            for (x, top) in [(-1.1, -2.9), (0.9, -3.0), (-0.1, -3.3)] {
                h.mast(x, -0.7, top - 0.2);
                h.sail(x, top + 1.2, -1.15, 0.52, Tone::Snow);
                h.sail(x, top + 0.5, top + 1.1, 0.43, Tone::Snow);
                h.sail(x, top, top + 0.42, 0.31, Tone::Snow);
                h.pennant(x, top - 0.3, 0.45, Tone::Blue);
            }
            let hull = [
                (-1.85, -1.3),
                (-1.3, -1.18),
                (-1.2, -0.95),
                (1.1, -0.88),
                (1.65, -1.04),
                (1.35, 0.12),
                (-1.5, 0.12),
            ];
            h.poly(&hull, Tone::DarkEarth);
            for (y, from, to) in [(-0.72, -1.66, 1.5), (-0.46, -1.6, 1.44), (-0.2, -1.55, 1.39)] {
                h.line(&[(from, y), (to, y)], 0.15, Tone::Gold);
                h.row((from + 0.3, y), (to - 0.2, y), 9, 0.12, Tone::Ink);
            }
            h.rim(&hull);
            h.block(-1.72, -1.16, 0.3, 0.2, Tone::Sand);
            h.sea(-2.0, 2.0, 0.04);
        }
        // A galleon from behind, with the windows of its cabins.
        1 => {
            h.mast(0.0, -1.6, -3.1);
            h.sail(0.0, -2.35, -1.45, 1.05, Tone::Wall);
            h.sail(0.0, -2.98, -2.45, 0.7, Tone::Wall);
            h.pennant(0.0, -3.4, 0.5, Tone::Lava);
            let hull = [
                (-0.5, 0.12),
                (-0.85, -0.25),
                (-0.92, -0.65),
                (-0.7, -1.1),
                (-0.62, -1.65),
                (0.62, -1.65),
                (0.7, -1.1),
                (0.92, -0.65),
                (0.85, -0.25),
                (0.5, 0.12),
            ];
            h.poly(&hull, Tone::Wood);
            h.plain(
                &[
                    (0.4, -1.62),
                    (0.6, -1.62),
                    (0.67, -1.1),
                    (0.89, -0.65),
                    (0.82, -0.26),
                    (0.5, 0.08),
                    (0.3, 0.08),
                    (0.56, -0.6),
                ],
                Tone::DarkEarth,
            );
            h.poly(&[(-0.72, -1.62), (-0.4, -1.86), (0.0, -1.96), (0.4, -1.86), (0.72, -1.62)], Tone::Gold);
            for (y, w, count) in [(-1.32, 0.52, 4), (-0.88, 0.6, 5)] {
                for i in 0..count {
                    let x = -w + 0.08 + i as f32 * (w * 2.0 - 0.16) / (count - 1) as f32;
                    h.block(x - 0.085, y - 0.13, 0.17, 0.26, Tone::Sand);
                    h.line(&[(x, y - 0.12), (x, y + 0.12)], FINE, Tone::Ink);
                }
                h.bar((-w - 0.18, y + 0.2), (w + 0.18, y + 0.2), 0.07, Tone::Gold);
            }
            for x in [-0.5, 0.5] {
                h.block(x - 0.12, -0.5, 0.24, 0.22, Tone::Ink);
                h.disc(x, -0.39, 0.08, Tone::Iron);
            }
            h.bar((0.0, -0.6), (0.0, 0.1), 0.13, Tone::Earth);
            for (x, y) in [(-0.62, -1.82), (0.0, -2.1), (0.62, -1.82)] {
                h.line(&[(x, y), (x, y + 0.18)], 0.05, Tone::Ink);
                h.bit(
                    &[(x - 0.09, y - 0.18), (x + 0.09, y - 0.18), (x + 0.06, y + 0.04), (x - 0.06, y + 0.04)],
                    Tone::Gold,
                );
            }
            h.sea(-1.35, 1.35, 0.02);
        }
        // A trireme with its ram and the eye at its bow.
        2 => {
            h.mast(0.1, -0.4, -1.85);
            h.sail(0.1, -1.7, -0.75, 0.72, Tone::Wall);
            h.disc(0.02, -1.25, 0.24, Tone::Roof);
            h.disc(0.02, -1.25, 0.12, Tone::Gold);
            h.hose(
                &[(-1.5, -0.3), (-1.85, -0.7), (-1.75, -1.2), (-1.4, -1.3), (-1.35, -1.08)],
                0.12,
                Tone::Roof,
            );
            let hull = [
                (-1.75, -0.6),
                (-1.4, -0.46),
                (1.3, -0.46),
                (1.55, -0.62),
                (1.72, -1.05),
                (1.9, -1.0),
                (1.8, -0.5),
                (1.72, -0.2),
                (2.3, -0.1),
                (2.3, 0.04),
                (1.5, 0.14),
                (-1.3, 0.14),
            ];
            h.poly(&hull, Tone::Wood);
            h.poly(&[(1.78, -0.2), (2.4, -0.12), (2.4, 0.04), (1.7, 0.06)], Tone::Gold);
            h.line(&[(-1.55, -0.38), (1.66, -0.38)], 0.09, Tone::Roof);
            h.soft(&[(1.32, -0.2), (1.5, -0.3), (1.68, -0.2), (1.5, -0.12)], Tone::Snow);
            h.dot(1.51, -0.21, 0.055, Tone::Ink);
            h.sea(-1.9, 2.5, 0.1);
            h.oars((-1.05, -0.26), 1.2, 10, 0.5);
        }
        // A galley with lateen sails, a cannon at the bow and a tent for its master.
        3 => {
            h.mast(-0.35, -0.4, -1.9);
            h.mast(0.75, -0.4, -1.7);
            striped(&mut h, (0.35, -0.75), (-0.75, -2.35), (-1.1, -0.85));
            striped(&mut h, (1.45, -0.7), (0.45, -2.1), (0.15, -0.8));
            h.pennant(-0.72, -2.55, 0.5, Tone::Gold);
            h.pennant(0.48, -2.3, 0.45, Tone::Gold);
            h.bar((1.5, -0.42), (2.3, -0.56), 0.07, Tone::Wood);
            h.soft(
                &[(-1.75, -0.45), (-1.72, -0.9), (-1.45, -1.06), (-1.12, -0.9), (-1.05, -0.45)],
                Tone::Roof,
            );
            h.line(&[(-1.55, -0.94), (-1.58, -0.5)], 0.05, Tone::Gold);
            h.line(&[(-1.3, -0.94), (-1.27, -0.5)], 0.05, Tone::Gold);
            h.poly(
                &[
                    (-1.95, -0.72),
                    (-1.7, -0.48),
                    (1.1, -0.42),
                    (1.15, -0.62),
                    (1.6, -0.62),
                    (1.75, -0.4),
                    (1.4, 0.14),
                    (-1.45, 0.14),
                ],
                Tone::Autumn,
            );
            h.bar((1.3, -0.56), (1.85, -0.62), 0.12, Tone::Coal);
            h.line(&[(-1.72, -0.34), (1.6, -0.3)], 0.07, Tone::Gold);
            h.sea(-2.05, 2.1, 0.1);
            h.oars((-0.95, -0.22), 1.2, 8, 0.46);
        }
        // A turtle ship: a roof full of spikes and the head of a dragon.
        4 => {
            for x in [-0.55, 0.4] {
                h.mast(x, -0.9, -2.35);
                let cloth = [(x - 0.42, -2.2), (x + 0.36, -2.3), (x + 0.44, -1.25), (x - 0.42, -1.2)];
                h.poly(&cloth, Tone::Sand);
                h.plain(
                    &[(x + 0.16, -2.25), (x + 0.33, -2.27), (x + 0.41, -1.28), (x + 0.2, -1.26)],
                    Tone::Dune,
                );
                for k in 1..4 {
                    let y = -2.22 + k as f32 * 0.25;
                    h.line(&[(x - 0.42, y), (x + 0.4, y - 0.05)], FINE, Tone::Ink);
                }
            }
            for i in 0..9 {
                let a = (i as f32 + 0.6) / 9.2 * std::f32::consts::PI;
                let (x, y) = (-a.cos() * 1.2, -0.5 - a.sin() * 0.62);
                h.bit(
                    &[(x - 0.07, y + 0.05), (x - a.cos() * 0.14, y - 0.24), (x + 0.07, y + 0.05)],
                    Tone::Iron,
                );
            }
            let roof = [
                (-1.35, -0.45),
                (-1.15, -0.8),
                (-0.7, -1.06),
                (0.0, -1.15),
                (0.7, -1.06),
                (1.15, -0.8),
                (1.35, -0.45),
            ];
            h.poly(&roof, Tone::DarkLeaf);
            h.plain(&[(0.7, -1.03), (1.12, -0.78), (1.3, -0.48), (0.8, -0.48)], Tone::Pine);
            for (x, y) in [
                (-0.85, -0.66),
                (-0.42, -0.66),
                (0.0, -0.66),
                (0.42, -0.66),
                (0.85, -0.66),
                (-0.62, -0.88),
                (-0.2, -0.92),
                (0.22, -0.92),
                (0.64, -0.88),
            ] {
                h.bit(
                    &[
                        (x - 0.12, y),
                        (x - 0.06, y - 0.09),
                        (x + 0.06, y - 0.09),
                        (x + 0.12, y),
                        (x + 0.06, y + 0.09),
                        (x - 0.06, y + 0.09),
                    ],
                    Tone::Leaf,
                );
            }
            h.poly(&[(-1.5, -0.5), (1.5, -0.5), (1.2, 0.14), (-1.25, 0.14)], Tone::Wood);
            h.row((-1.05, -0.3), (1.05, -0.3), 6, 0.16, Tone::Ink);
            // The head spits smoke.
            h.cloud(&[(2.02, -1.0, 0.1), (2.2, -1.08, 0.14), (2.42, -1.06, 0.1)], Tone::Smoke);
            h.hose(&[(1.25, -0.35), (1.55, -0.5), (1.55, -0.9)], 0.2, Tone::Leaf);
            h.poly(
                &[
                    (1.4, -0.88),
                    (1.42, -1.15),
                    (1.28, -1.36),
                    (1.6, -1.2),
                    (1.98, -1.1),
                    (1.94, -1.0),
                    (1.72, -0.98),
                    (1.9, -0.86),
                    (1.65, -0.8),
                ],
                Tone::Leaf,
            );
            h.dot(1.6, -1.07, 0.045, Tone::Ink);
            h.sea(-1.7, 1.75, 0.1);
            h.oars((-0.8, -0.16), 1.0, 6, 0.4);
        }
        // A fire ship drifts burning at its enemy.
        5 => {
            h.cloud(
                &[(-0.75, -2.5, 0.24), (-1.1, -2.62, 0.28), (-1.45, -2.55, 0.18), (-0.45, -2.3, 0.2)],
                Tone::Coal,
            );
            h.bar((0.9, -0.6), (1.6, -1.0), 0.06, Tone::Coal);
            h.bar((-0.5, -0.5), (-0.5, -2.2), 0.06, Tone::Coal);
            h.bar((0.5, -0.5), (0.5, -2.3), 0.06, Tone::Coal);
            h.poly(
                &[
                    (0.08, -2.1),
                    (0.94, -2.1),
                    (1.0, -1.5),
                    (0.82, -1.7),
                    (0.7, -1.3),
                    (0.5, -1.6),
                    (0.3, -1.2),
                    (0.2, -1.55),
                    (0.0, -1.4),
                ],
                Tone::Dune,
            );
            h.bar((-0.02, -2.1), (1.02, -2.1), 0.05, Tone::Coal);
            h.flame(-0.5, -1.15, 1.25);
            h.flame(0.78, -1.45, 0.62);
            h.flame(-0.85, -0.7, 0.9);
            h.flame(0.55, -0.45, 1.05);
            h.flame(0.0, -0.45, 1.3);
            h.poly(
                &[
                    (-1.25, -0.95),
                    (-0.72, -0.85),
                    (-0.62, -0.5),
                    (0.6, -0.45),
                    (1.25, -0.72),
                    (0.92, 0.12),
                    (-0.98, 0.12),
                ],
                Tone::Coal,
            );
            h.line(&[(-1.12, -0.42), (1.06, -0.32)], 0.05, Tone::Ink);
            for x in [-0.7, -0.15, 0.4] {
                h.block(x, -0.27, 0.2, 0.17, Tone::Lava);
            }
            h.flame(-0.38, -0.3, 0.45);
            h.flame(0.78, -0.3, 0.42);
            h.sea(-1.5, 1.5, 0.02);
        }
        // An ironclad, more a fort than a ship.
        _ => {
            h.cloud(
                &[(0.0, -1.75, 0.14), (-0.28, -1.92, 0.2), (-0.65, -2.0, 0.24), (-1.02, -1.98, 0.16)],
                Tone::Coal,
            );
            h.block(0.0, -1.6, 0.3, 0.85, Tone::Coal);
            h.block(-0.05, -1.62, 0.4, 0.12, Tone::Iron);
            h.mast(-1.45, -0.2, -1.2);
            h.poly(&[(-1.45, -1.2), (-1.95, -1.15), (-1.9, -0.85), (-1.45, -0.88)], Tone::Blue);
            h.block(0.72, -1.05, 0.34, 0.25, Tone::DarkRock);
            let fort = [(-1.3, -0.18), (-0.9, -0.88), (1.0, -0.88), (1.4, -0.18)];
            h.poly(&fort, Tone::Iron);
            h.plain(&[(0.72, -0.85), (0.98, -0.85), (1.35, -0.21), (0.95, -0.21)], Tone::Coal);
            h.line(&[(-1.1, -0.55), (1.2, -0.55)], FINE, Tone::Ink);
            for x in [-0.78, -0.28, 0.22, 0.72] {
                h.block(x - 0.12, -0.5, 0.24, 0.22, Tone::Ink);
                h.bar((x, -0.38), (x + 0.26, -0.33), 0.11, Tone::DarkRock);
            }
            for i in 0..10 {
                h.dot(-0.85 + i as f32 * 0.19, -0.74, 0.025, Tone::Ink);
            }
            h.poly(&[(-1.85, -0.2), (1.85, -0.2), (2.2, 0.02), (1.7, 0.14), (-1.7, 0.14)], Tone::DarkRock);
            h.sea(-2.15, 2.3, 0.04);
        }
    }
    p.done()
}

/// A three-cornered sail with stripes from its yard to its foot.
fn striped(h: &mut Hand, low: Spot, high: Spot, held: Spot) {
    h.lateen(low, high, held, Tone::Snow);
    let on = |a: Spot, b: Spot, t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    for t in [0.2, 0.5, 0.78] {
        let foot = |t| {
            let (x, y) = on(low, held, t);
            (x, y - 0.1)
        };
        h.plain(&[on(low, high, t), on(low, high, t + 0.12), foot(t + 0.12), foot(t)], Tone::Roof);
    }
    h.bar(low, high, 0.035, Tone::Wood);
}
