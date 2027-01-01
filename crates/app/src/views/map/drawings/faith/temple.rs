//! Houses of faith, old and new.

use super::pen::{Art, Pen};
use super::temple_more;
use super::temple_props::*;
use crate::theme::Tone;

pub fn temple(n: usize) -> Art {
    let mut p = Pen::new(191, n);
    match n {
        // A Greek temple with its gable and columns.
        0 => {
            let y = steps(&mut p, 0.0, 0.0, 2.4, 3, Tone::Wall);
            patch(&mut p, 0.0, y, 1.84, 0.98, Tone::DarkRock);
            patch(&mut p, 0.0, y, 0.34, 0.74, Tone::Ink);
            for i in 0..6 {
                column(&mut p, -0.9 + i as f32 * 0.36, y, 0.17, 0.98, Tone::Wall);
            }
            let y = y + 0.98;
            slab(&mut p, 0.0, y, 2.14, 0.2, Tone::Wall, INK);
            for i in 0..11 {
                patch(&mut p, -0.9 + i as f32 * 0.18, y + 0.04, 0.05, 0.12, Tone::DarkRock);
            }
            gable(&mut p, 0.0, y + 0.2, 2.36, 0.56, Tone::Wall, INK);
            poly(&mut p, &[(-0.76, y + 0.28), (0.76, y + 0.28), (0.0, y + 0.62)], Tone::Roof, FINE);
            disc(&mut p, 0.0, y + 0.4, (0.1, 0.1), Tone::Gold, FINE);
            for x in [-1.1, 0.0, 1.1] {
                let up = if x == 0.0 { 0.74 } else { 0.22 };
                round(&mut p, x, y + up, (0.16, 0.2), &ONION, Tone::Gold, FINE);
            }
        }
        // A village church with its steeple.
        1 => {
            wall(&mut p, 1.0, 0.0, 0.5, 0.56, Tone::Wall, INK);
            lit(
                &mut p,
                &[(0.78, 0.56), (1.34, 0.56), (1.06, 0.95), (0.78, 0.95)],
                &[(1.1, 0.56), (1.34, 0.56), (1.06, 0.95)],
                Tone::Roof,
                INK,
            );
            slab(&mut p, 0.24, 0.0, 1.2, 0.76, Tone::Wall, INK);
            poly(&mut p, &[(-0.4, 0.74), (0.96, 0.74), (0.84, 1.34), (-0.4, 1.34)], Tone::Roof, INK);
            for (y, from) in [(0.94, -0.2), (1.14, -0.05)] {
                for i in 0..4 {
                    let x = from + i as f32 * 0.27;
                    stroke(&mut p, &[(x, y), (x + 0.13, y)], FINE, Tone::DarkEarth);
                }
            }
            for x in [0.0, 0.34, 0.68] {
                arch(&mut p, x, 0.2, 0.15, 0.36, Tone::Ink);
            }
            arch(&mut p, 1.03, 0.16, 0.13, 0.28, Tone::Ink);
            wall(&mut p, -0.6, 0.0, 0.62, 1.55, Tone::Wall, INK);
            gable(&mut p, -0.6, 1.53, 0.82, 1.0, Tone::DarkRock, INK);
            spire_cross(&mut p, -0.6, 2.5, 0.32, 0.045);
            arch(&mut p, -0.64, 0.0, 0.3, 0.48, Tone::Wood);
            disc(&mut p, -0.66, 0.86, (0.12, 0.12), Tone::Snow, FINE);
            stroke(&mut p, &[(-0.66, 0.94), (-0.66, 0.86), (-0.6, 0.83)], FINE, Tone::Ink);
            arch(&mut p, -0.66, 1.14, 0.2, 0.3, Tone::Ink);
            tufts(&mut p, &[(-1.02, 0.0), (1.36, 0.0)], 0.12, Tone::DarkLeaf);
        }
        // A cathedral with two towers and a rose window.
        2 => {
            for s in [-1.0, 1.0] {
                // The flying buttresses at its sides.
                wall(&mut p, s * 1.22, 0.0, 0.2, 0.82, Tone::Wall, FINE);
                gable(&mut p, s * 1.22, 0.82, 0.26, 0.3, Tone::DarkRock, FINE);
                bow(&mut p, &[(s * 1.2, 0.72), (s * 1.08, 0.98), (s * 0.9, 1.14)], 0.07, Tone::Ink);
            }
            wall(&mut p, 0.0, 0.0, 0.9, 1.34, Tone::Wall, INK);
            gable(&mut p, 0.0, 1.34, 0.92, 0.5, Tone::Wall, INK);
            spire_cross(&mut p, 0.0, 1.82, 0.26, 0.04);
            gothic(&mut p, 0.0, 1.42, 0.14, 0.24, Tone::Ink);
            for s in [-1.0, 1.0] {
                wall(&mut p, s * 0.7, 0.0, 0.56, 1.84, Tone::Wall, INK);
                for x in [-0.13, 0.11] {
                    gothic(&mut p, s * 0.7 + x, 1.26, 0.14, 0.46, Tone::Ink);
                }
                gothic(&mut p, s * 0.7 - 0.01, 0.7, 0.22, 0.42, Tone::Deep);
                slab(&mut p, s * 0.7, 1.13, 0.6, 0.05, Tone::Wall, FINE);
                for x in [-0.27, 0.27] {
                    gable(&mut p, s * 0.7 + x, 1.84, 0.13, 0.3, Tone::DarkRock, FINE);
                }
                gable(&mut p, s * 0.7, 1.84, 0.46, 0.94, Tone::DarkRock, INK);
                poly(&mut p, &arch_way(s * 0.7, 0.0, 0.34, 0.52, true), Tone::Wood, FINE);
            }
            poly(&mut p, &arch_way(0.0, 0.0, 0.5, 0.68, true), Tone::Rock, FINE);
            gothic(&mut p, 0.0, 0.0, 0.34, 0.54, Tone::Wood);
            stroke(&mut p, &[(0.0, 0.0), (0.0, 0.5)], FINE, Tone::Ink);
            disc(&mut p, 0.0, 1.0, (0.25, 0.25), Tone::Deep, INK);
            for i in 0..8 {
                let (b, a) = (i as f32 * 0.785).sin_cos();
                stroke(&mut p, &[(0.0, 1.0), (a * 0.24, 1.0 + b * 0.24)], FINE, Tone::Wall);
                dot(
                    &mut p,
                    a * 0.15,
                    1.0 + b * 0.15,
                    0.035,
                    if i % 2 == 0 { Tone::Lava } else { Tone::Gold },
                );
            }
            dot(&mut p, 0.0, 1.0, 0.06, Tone::Gold);
        }
        // A mosque with its domes between slender minarets.
        3 => {
            for s in [-1.0, 1.0] {
                let x = s * 1.14;
                wall(&mut p, x, 0.0, 0.2, 1.72, Tone::Wall, FINE);
                for y in [0.98, 1.5] {
                    turned(
                        &mut p,
                        x,
                        y,
                        (0.34, 0.12),
                        &[(0.6, 0.0), (1.0, 0.6), (1.0, 1.0)],
                        Tone::Rock,
                        FINE,
                    );
                }
                gable(&mut p, x, 1.72, 0.24, 0.5, Tone::Deep, FINE);
                moon(&mut p, x, 2.27, 0.06);
            }
            for s in [-1.0, 1.0] {
                round(&mut p, s * 0.62, 0.7, (0.56, 0.3), &DOME, Tone::Deep, FINE);
            }
            wall(&mut p, 0.0, 0.7, 0.98, 0.3, Tone::Wall, INK);
            for i in 0..5 {
                arch(&mut p, -0.36 + i as f32 * 0.18, 0.76, 0.08, 0.17, Tone::Ink);
            }
            round(&mut p, 0.0, 1.0, (1.0, 0.72), &DOME, Tone::Deep, INK);
            stroke(&mut p, &[(0.0, 1.7), (0.0, 1.86)], FINE, Tone::Ink);
            moon(&mut p, 0.0, 1.95, 0.1);
            slab(&mut p, 0.0, 0.0, 1.9, 0.72, Tone::Wall, INK);
            for x in [-0.78, -0.48, 0.48, 0.78] {
                gothic(&mut p, x, 0.12, 0.17, 0.44, Tone::Ink);
            }
            slab(&mut p, 0.0, 0.0, 0.58, 0.86, Tone::Ice, INK);
            poly(&mut p, &arch_way(0.0, 0.0, 0.4, 0.7, true), Tone::Deep, FINE);
            gothic(&mut p, 0.0, 0.0, 0.22, 0.44, Tone::Ink);
        }
        // A pagoda with five roofs that turn up at their ends.
        4 => {
            slab(&mut p, 0.0, 0.0, 1.66, 0.14, Tone::Rock, INK);
            let mut y = 0.14;
            for i in 0..5 {
                let w = 1.06 - i as f32 * 0.15;
                let h = if i == 0 { 0.36 } else { 0.22 };
                slab(&mut p, 0.0, y, w, h, Tone::Wall, FINE);
                for k in 0..4 {
                    patch(&mut p, (k as f32 / 3.0 - 0.5) * (w - 0.06), y, 0.06, h, Tone::Roof);
                }
                patch(&mut p, 0.0, y, w * 0.2, h * 0.8, Tone::Ink);
                y += h;
                let (e, top) = (w / 2.0 + 0.32, w / 2.0 - 0.04);
                let up = [(e, 0.1), (e * 0.8, 0.07), (top, 0.22)];
                let right: Vec<Spot> = up.iter().map(|(a, b)| (*a, y + b)).collect();
                let left = right.iter().rev().map(|(a, b)| (-a, *b));
                let under = [(-e * 0.8, y - 0.02), (e * 0.8, y - 0.02)];
                let edge: Vec<_> = under.into_iter().chain(right.iter().copied()).chain(left).collect();
                let shadow =
                    [(e * 0.3, y - 0.02), under[1], right[0], right[1], right[2], (top * 0.4, y + 0.22)];
                lit(&mut p, &edge, &shadow, Tone::DarkRock, INK);
                y += 0.2;
            }
            stroke(&mut p, &[(0.0, y), (0.0, y + 0.6)], 0.045, Tone::Ink);
            for k in 0..5 {
                let r = 0.12 - k as f32 * 0.014;
                slab(&mut p, 0.0, y + 0.08 + k as f32 * 0.085, r * 2.0, 0.035, Tone::Gold, FINE * 0.7);
            }
            dot(&mut p, 0.0, y + 0.6, 0.05, Tone::Gold);
        }
        // A Hindu temple: the tall curved tower behind its porches.
        5 => {
            for (y, w) in [(0.0, 2.5), (0.12, 2.34)] {
                slab(&mut p, 0.0, y, w, 0.12, Tone::Dune, INK);
            }
            let tower = [(1.0, 0.0), (0.98, 0.3), (0.88, 0.58), (0.68, 0.82), (0.42, 1.0)];
            wall(&mut p, 0.55, 0.24, 1.06, 0.46, Tone::Sand, INK);
            round(&mut p, 0.55, 0.7, (1.0, 1.5), &tower, Tone::Sand, INK);
            for (k, y) in [0.94, 1.18, 1.42, 1.66, 1.88].into_iter().enumerate() {
                let w = [0.47, 0.45, 0.415, 0.36, 0.29][k];
                stroke(&mut p, &[(0.55 - w, y), (0.55 + w, y)], FINE, Tone::Autumn);
            }
            poly(&mut p, &[(0.41, 0.7), (0.69, 0.7), (0.61, 2.18), (0.49, 2.18)], Tone::Dune, FINE);
            gable(&mut p, 0.55, 0.7, 0.42, 0.34, Tone::Dune, FINE);
            disc(&mut p, 0.55, 2.24, (0.28, 0.08), Tone::Dune, INK);
            round(&mut p, 0.55, 2.3, (0.22, 0.32), &ONION, Tone::Gold, FINE);
            pennant(&mut p, 0.55, 2.56, 0.34, 0.3, Tone::Autumn);
            arch(&mut p, 0.55, 0.24, 0.24, 0.38, Tone::Ink);
            // The hall and the porch, each with a roof of steps.
            for (x, w, h, roofs) in [(-0.28, 0.72, 0.44, 5), (-0.86, 0.5, 0.36, 3)] {
                wall(&mut p, x, 0.24, w, h, Tone::Sand, INK);
                for k in 0..roofs {
                    let part = 1.0 - k as f32 / (roofs as f32 + 0.6);
                    slab(&mut p, x, 0.24 + h + k as f32 * 0.1, (w + 0.14) * part, 0.1, Tone::Dune, FINE);
                }
                round(&mut p, x, 0.24 + h + roofs as f32 * 0.1, (0.15, 0.2), &ONION, Tone::Gold, FINE);
                for s in [-1.0, 1.0] {
                    patch(&mut p, x + s * w * 0.22, 0.24, w * 0.24, h * 0.7, Tone::Ink);
                }
            }
            for k in 0..3 {
                slab(
                    &mut p,
                    -1.2 + k as f32 * 0.06,
                    k as f32 * 0.08,
                    0.26 - k as f32 * 0.06,
                    0.08,
                    Tone::Dune,
                    FINE,
                );
            }
        }
        // A Buddhist stupa behind its carved gate.
        6 => {
            slab(&mut p, 0.0, 0.0, 2.4, 0.16, Tone::Rock, INK);
            wall(&mut p, 0.0, 0.16, 2.1, 0.24, Tone::Wall, INK);
            round(&mut p, 0.0, 0.4, (1.84, 1.02), &DOME, Tone::Snow, INK);
            slab(&mut p, 0.0, 1.36, 0.44, 0.2, Tone::Wall, INK);
            for x in [-0.12, 0.0, 0.12] {
                stroke(&mut p, &[(x, 1.38), (x, 1.54)], FINE, Tone::DarkRock);
            }
            stroke(&mut p, &[(0.0, 1.56), (0.0, 2.14)], 0.05, Tone::Ink);
            for (y, w) in [(1.66, 0.5), (1.82, 0.38), (1.98, 0.25)] {
                round(&mut p, 0.0, y, (w, 0.11), &DOME, Tone::Gold, FINE);
            }
            for i in 0..13 {
                let x = -1.14 + i as f32 * 0.19;
                slab(&mut p, x, 0.0, 0.06, 0.36, Tone::Wall, FINE * 0.8);
            }
            for y in [0.12, 0.25] {
                slab(&mut p, 0.0, y, 2.4, 0.05, Tone::Wall, FINE * 0.8);
            }
            patch(&mut p, 0.0, 0.0, 0.5, 0.4, Tone::Ink);
            for s in [-1.0, 1.0] {
                slab(&mut p, s * 0.28, 0.0, 0.11, 1.02, Tone::Sand, FINE);
            }
            for y in [0.62, 0.8, 0.98] {
                let edge = [
                    (-0.5, y - 0.05),
                    (0.0, y + 0.02),
                    (0.5, y - 0.05),
                    (0.5, y + 0.03),
                    (0.0, y + 0.1),
                    (-0.5, y + 0.03),
                ];
                poly(&mut p, &edge, Tone::Sand, FINE);
            }
            wheel(&mut p, 0.0, 1.17, 0.085, Tone::Gold);
        }
        // A synagogue with the tablets on its gable and a star in its round window.
        7 => {
            for s in [-1.0, 1.0] {
                let x = s * 0.88;
                wall(&mut p, x, 0.0, 0.44, 1.5, Tone::Wall, INK);
                for y in [0.3, 0.6, 0.9, 1.2] {
                    patch(&mut p, x, y, 0.4, 0.07, Tone::Autumn);
                }
                arch(&mut p, x, 0.22, 0.16, 0.42, Tone::Ink);
                arch(&mut p, x, 0.92, 0.16, 0.4, Tone::Ink);
                slab(&mut p, x, 1.5, 0.52, 0.08, Tone::Wall, FINE);
                round(&mut p, x, 1.58, (0.46, 0.56), &ONION, Tone::DarkLeaf, INK);
                dot(&mut p, x, 2.16, 0.045, Tone::Gold);
            }
            let front = [
                (-0.66, 0.0),
                (0.66, 0.0),
                (0.66, 1.3),
                (0.42, 1.3),
                (0.3, 1.52),
                (-0.3, 1.52),
                (-0.42, 1.3),
                (-0.66, 1.3),
            ];
            poly(&mut p, &front, Tone::Wall, INK);
            for y in [0.22, 0.44] {
                patch(&mut p, 0.0, y, 1.27, 0.07, Tone::Autumn);
            }
            for s in [-1.0, 1.0] {
                headstone(&mut p, s * 0.1, 1.52, 0.2, 0.32, Tone::Snow, FINE);
                arch(&mut p, s * 0.42, 0.0, 0.24, 0.46, Tone::Wood);
                arch(&mut p, s * 0.5, 0.74, 0.14, 0.38, Tone::Deep);
            }
            poly(&mut p, &arch_way(0.0, 0.0, 0.34, 0.56, false), Tone::Wood, FINE);
            stroke(&mut p, &[(0.0, 0.0), (0.0, 0.54)], FINE, Tone::Ink);
            disc(&mut p, 0.0, 1.0, (0.32, 0.32), Tone::Ice, INK);
            for up in [1.0, -1.0] {
                let star = [(0.0, 1.0 + up * 0.25), (0.217, 1.0 - up * 0.125), (-0.217, 1.0 - up * 0.125)];
                p.ring(&way(&star), 0.05, Tone::Blue);
            }
        }
        _ => temple_more::draw(&mut p, n),
    }
    p.done()
}

/// The crescent on a dome, open to above.
fn moon(p: &mut Pen, x: f32, y: f32, r: f32) {
    let outer = (0..=12).map(|i| 2.5 + i as f32 * 0.37).map(|a| (x + a.cos() * r, y + a.sin() * r));
    let inner = (0..=12)
        .rev()
        .map(|i| 2.5 + i as f32 * 0.37)
        .map(|a| (x + a.cos() * r * 0.7, y + r * 0.34 + a.sin() * r * 0.72));
    let edge: Vec<_> = outer.chain(inner).collect();
    p.shape(&way(&edge), Tone::Gold, r * 0.2);
}
