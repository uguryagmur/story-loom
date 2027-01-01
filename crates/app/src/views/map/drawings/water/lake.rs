//! Ten lakes, each of its own character.

use super::{
    edge::{closed, within},
    ocean_props::{INK, WATER, boat, cracks, fall, froth, reeds, ripple, scaled, soft, solid, streams, way},
    pen::{Art, Pen},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};
use std::f32::consts::TAU;

const O: Pos2 = Pos2::ZERO;
const ROCK: [Tone; 2] = [Tone::Rock, Tone::DarkRock];

/// Water with a bank around it.
fn water(p: &mut Pen, edge: &[Pos2], bank: Tone, color: Tone) {
    p.ring(edge, 0.17, bank);
    p.shape(edge, color, INK);
}

/// A leaf of a water lily, and its flower.
fn lily(p: &mut Pen, x: f32, y: f32, size: f32, flower: bool) {
    let leaf = (0..=14).map(|i| 0.5 + i as f32 / 14.0 * 5.6);
    let edge: Vec<_> =
        leaf.map(|a| pos2(x + a.cos() * size, y + a.sin() * size * 0.55)).chain([pos2(x, y)]).collect();
    p.shape(&edge, Tone::DarkLeaf, 0.022);
    if flower {
        for (dx, high) in [(-0.6, 0.55), (0.6, 0.55), (0.0, 0.85)] {
            let tip = pos2(x + dx * size, y - high * size);
            p.shape(
                &[pos2(x - 0.3 * size, y - 0.1 * size), tip, pos2(x + 0.3 * size, y - 0.1 * size)],
                Tone::Snow,
                0.016,
            );
        }
    }
}

pub fn lake(n: usize) -> Art {
    let mut p = Pen::new(103, n);
    p.part = [1.0, 0.9, 1.0, 0.8, 0.8, 0.9, 0.6, 0.6, 0.7, 0.6][n];
    match n {
        // Twin lakes with a short stream between them.
        0 => {
            let (a, b) = (
                p.blob(pos2(-0.56, -0.16), vec2(0.46, 0.4), 0.22, 60),
                p.blob(pos2(0.56, 0.16), vec2(0.5, 0.34), 0.25, 60),
            );
            for edge in [&a, &b] {
                p.ring(edge, 0.17, Tone::Meadow);
            }
            for edge in [&a, &b] {
                p.ring(edge, INK, Tone::Ink);
            }
            streams(
                &mut p,
                &[&[(-0.3, -0.08, 0.12), (-0.06, 0.1, 0.1), (0.1, -0.02, 0.1), (0.3, 0.1, 0.13)]],
                Tone::Sea,
            );
            for (edge, at) in [(&a, pos2(-0.56, -0.16)), (&b, pos2(0.56, 0.16))] {
                // Over the ends of the stream.
                p.area(&scaled(edge, at, 0.96), Tone::Sea);
                p.area(&scaled(edge, at, 0.55), Tone::Deep);
                ripple(&mut p, at.x, at.y, 0.24, Tone::Foam);
            }
            p.conifer(pos2(0.0, -0.1), 0.36, Tone::DarkLeaf, false);
            p.conifer(pos2(0.16, -0.16), 0.3, Tone::Leaf, false);
        }
        // A tarn below snowy peaks, which are mirrored in it.
        1 => {
            p.peak(pos2(-1.0, 0.0), 0.95, 0.72, 0.4, ROCK);
            p.peak(pos2(0.1, 0.0), 0.9, 0.62, 0.38, ROCK);
            p.peak(pos2(-0.55, 0.05), 1.15, 1.05, 0.42, ROCK);
            let edge = p.blob(pos2(0.0, 0.3), vec2(1.02, 0.32), 0.06, 60);
            water(&mut p, &edge, Tone::Meadow, Tone::Sea);
            p.area(&way(&[(-0.5, 0.08), (0.52, 0.08), (0.2, 0.34), (0.06, 0.52), (-0.16, 0.34)]), Tone::Deep);
            p.area(&way(&[(-0.1, 0.38), (0.18, 0.36), (0.06, 0.52)]), Tone::Foam);
            ripple(&mut p, -0.6, 0.32, 0.26, Tone::Foam);
            ripple(&mut p, 0.58, 0.34, 0.26, Tone::Foam);
            p.stone(pos2(-0.86, 0.46), 0.13, Tone::Rock);
            p.conifer(pos2(0.88, 0.2), 0.4, Tone::DarkLeaf, false);
        }
        // A salt lake that dries up, with a crust that breaks.
        2 => {
            let edge = p.blob(O, vec2(1.0, 0.62), 0.18, 80);
            p.shape(&edge, Tone::Snow, INK);
            p.ring(&within(&edge, 0.06), 0.05, Tone::Dune);
            p.area(&scaled(&edge, O, 0.58), Tone::Skin);
            p.area(&scaled(&edge, O, 0.48), Tone::Shallow);
            p.area(&scaled(&edge, O, 0.3), Tone::Sea);
            // The crust breaks into plates with six corners.
            for row in -4..=4 {
                for col in -6..=6 {
                    let at = pos2((col as f32 + (row & 1) as f32 * 0.5) * 0.24, row as f32 * 0.135);
                    let far = vec2(at.x, at.y / 0.62).length();
                    if (0.58..0.86).contains(&far) {
                        let corner = |k: usize| {
                            let a = (k as f32 + 0.5) / 6.0 * TAU;
                            at + vec2(a.cos() * 0.135, a.sin() * 0.088)
                        };
                        p.ring(&(0..6).map(corner).collect::<Vec<_>>(), 0.02, Tone::Dune);
                    }
                }
            }
            // Heaps of salt.
            for (x, y, r) in [(-0.52, 0.34, 0.16), (-0.24, 0.42, 0.19), (0.62, 0.26, 0.16)] {
                let heap = soft(&[
                    (x - r, y),
                    (x - r * 0.45, y - r * 0.8),
                    (x, y - r * 1.25),
                    (x + r * 0.45, y - r * 0.8),
                    (x + r, y),
                ]);
                let dark = [&heap[14..], &way(&[(x + r * 0.2, y)])].concat();
                solid(&mut p, &heap, &dark, Tone::Snow);
            }
        }
        // A reservoir behind its dam.
        3 => {
            let edge = closed(&[
                (-0.72, 0.1),
                (-0.95, -0.3),
                (-0.7, -0.62),
                (-0.4, -0.45),
                (-0.2, -0.8),
                (0.15, -0.9),
                (0.28, -0.55),
                (0.7, -0.68),
                (0.96, -0.35),
                (0.72, 0.1),
                (0.0, 0.26),
            ]);
            water(&mut p, &edge, Tone::Leaf, Tone::Sea);
            p.area(
                &closed(&[(-0.5, -0.15), (-0.1, -0.5), (0.5, -0.3), (0.45, 0.0), (0.0, 0.05)]),
                Tone::Deep,
            );
            ripple(&mut p, -0.2, -0.25, 0.26, Tone::Foam);
            ripple(&mut p, 0.3, -0.1, 0.26, Tone::Foam);
            p.shape(
                &closed(&[(-0.42, 0.78), (0.0, 0.72), (0.42, 0.78), (0.3, 0.98), (-0.3, 0.98)]),
                Tone::Sea,
                INK,
            );
            let top = soft(&[(-0.9, 0.0), (-0.45, 0.16), (0.0, 0.22), (0.45, 0.16), (0.9, 0.0)]);
            let low = soft(&[(0.56, 0.7), (0.3, 0.8), (0.0, 0.83), (-0.3, 0.8), (-0.56, 0.7)]);
            let dark = [&top[18..], &low[..8], &way(&[(0.3, 0.26)])].concat();
            solid(&mut p, &[&top[..], &low].concat(), &dark, Tone::Rock);
            p.line(&top, 0.11, Tone::Ink);
            p.line(&top, 0.06, Tone::Wall);
            for x in [-0.24, 0.0, 0.24] {
                fall(
                    &mut p,
                    [pos2(x - 0.05, 0.42), pos2(x + 0.05, 0.42)],
                    [pos2(x - 0.07, 0.84), pos2(x + 0.07, 0.84)],
                    WATER,
                );
            }
            froth(&mut p, 0.0, 0.84, 0.62, 0.07);
        }
        // A dark lake in the moor.
        4 => {
            let ground = p.blob(O, vec2(1.0, 0.58), 0.16, 70);
            p.shape(&ground, Tone::Marsh, 0.034);
            let edge = p.blob(pos2(0.0, 0.04), vec2(0.76, 0.36), 0.35, 70);
            p.shape(&edge, Tone::Iron, INK);
            p.area(&scaled(&edge, pos2(0.0, 0.1), 0.62), Tone::Coal);
            for (x, y, wide) in [(-0.3, 0.1, 0.4), (0.24, 0.0, 0.34), (0.1, 0.2, 0.3)] {
                p.line(&way(&[(x - wide / 2.0, y), (x + wide / 2.0, y)]), 0.035, Tone::Smoke);
            }
            // A dead tree at the bank.
            for (from, to, wide) in [
                ((0.56, -0.16), (0.52, -0.96), 0.1),
                ((0.53, -0.56), (0.84, -0.9), 0.06),
                ((0.54, -0.42), (0.26, -0.72), 0.06),
                ((0.38, -0.6), (0.36, -0.86), 0.04),
                ((0.7, -0.76), (0.92, -0.74), 0.04),
            ] {
                p.line(&way(&[from, to]), wide, Tone::Ink);
            }
            reeds(&mut p, pos2(-0.72, 0.12), 0.44);
            reeds(&mut p, pos2(-0.46, -0.16), 0.34);
            reeds(&mut p, pos2(0.66, 0.36), 0.38);
            p.tuft(pos2(-0.2, 0.5), 0.14, Tone::DarkLeaf);
        }
        // A frozen lake with cracks and a hole for fishing.
        5 => {
            let edge = p.blob(O, vec2(1.0, 0.6), 0.22, 80);
            p.ring(&edge, 0.24, Tone::Ink);
            p.ring(&edge, 0.17, Tone::Snow);
            p.shape(&edge, Tone::Ice, 0.034);
            for line in [
                &[(-0.8, -0.1), (-0.5, -0.02), (-0.34, -0.16), (-0.02, -0.06), (0.2, -0.2), (0.36, -0.42)][..],
                &[(-0.02, -0.06), (0.12, 0.14), (0.02, 0.3), (0.12, 0.5)],
                &[(-0.5, -0.02), (-0.56, 0.18), (-0.42, 0.36)],
            ] {
                p.line(&way(line), 0.034, Tone::Deep);
            }
            for (x, y) in [(-0.3, 0.16), (0.5, -0.2), (0.66, 0.26)] {
                p.line(&way(&[(x - 0.12, y + 0.05), (x + 0.12, y - 0.05)]), 0.045, Tone::Snow);
            }
            p.shape(&Pen::oval(pos2(0.42, 0.1), vec2(0.15, 0.085)), Tone::Blue, 0.032);
            for (x, y, size) in [(-0.86, -0.18, 0.5), (-0.62, -0.34, 0.46), (0.86, 0.02, 0.5)] {
                p.conifer(pos2(x, y), size, Tone::DarkLeaf, true);
            }
        }
        // A pond with water lilies, a jetty and a boat.
        6 => {
            let edge = p.blob(O, vec2(1.0, 0.64), 0.12, 80);
            water(&mut p, &edge, Tone::Leaf, Tone::Sea);
            p.ring(&within(&edge, 0.07), 0.028, Tone::Shallow);
            p.shape(&way(&[(0.13, -0.76), (0.35, -0.76), (0.35, 0.02), (0.13, 0.02)]), Tone::Wood, 0.036);
            for y in [-0.66, -0.56, -0.46, -0.36, -0.26, -0.16, -0.06] {
                p.line(&way(&[(0.14, y), (0.34, y)]), 0.02, Tone::Ink);
            }
            for (x, y) in [(0.11, -0.34), (0.37, -0.34), (0.11, 0.06), (0.37, 0.06)] {
                p.line(&way(&[(x, y), (x, y - 0.17)]), 0.065, Tone::Ink);
            }
            boat(&mut p, pos2(0.68, -0.06), 0.27, None);
            for (x, y, size, flower) in [
                (-0.62, -0.1, 0.13, false),
                (-0.36, 0.1, 0.16, true),
                (-0.66, 0.16, 0.12, true),
                (-0.3, 0.38, 0.13, false),
                (0.04, 0.32, 0.15, true),
            ] {
                lily(&mut p, x, y, size, flower);
            }
            reeds(&mut p, pos2(-0.66, -0.38), 0.4);
            reeds(&mut p, pos2(0.78, 0.46), 0.36);
        }
        // A lake of legends: an arm lifts a sword out of the water.
        7 => {
            let edge = p.blob(pos2(0.0, 0.3), vec2(1.0, 0.4), 0.14, 80);
            water(&mut p, &edge, Tone::Meadow, Tone::Sea);
            p.area(&Pen::oval(pos2(0.0, 0.3), vec2(0.66, 0.22)), Tone::Deep);
            for r in [0.44, 0.27] {
                p.ring(&Pen::oval(pos2(0.0, 0.3), vec2(r, r * 0.36)), 0.03, Tone::Foam);
            }
            p.shape(
                &way(&[(-0.055, -0.46), (0.055, -0.46), (0.055, -1.1), (0.0, -1.24), (-0.055, -1.1)]),
                Tone::Snow,
                0.034,
            );
            p.area(&way(&[(0.0, -0.46), (0.045, -0.46), (0.045, -1.1), (0.0, -1.2)]), Tone::Iron);
            p.shape(&Pen::block(-0.2, -0.47, 0.4, 0.08), Tone::Gold, 0.032);
            p.line(&way(&[(0.0, -0.4), (0.0, -0.18)]), 0.07, Tone::Ink);
            p.shape(
                &soft(&[
                    (-0.13, 0.32),
                    (-0.09, 0.05),
                    (-0.08, -0.18),
                    (0.08, -0.18),
                    (0.09, 0.05),
                    (0.13, 0.32),
                ]),
                Tone::Foam,
                0.034,
            );
            p.shape(
                &closed(&[(-0.08, -0.2), (-0.09, -0.33), (0.0, -0.38), (0.09, -0.33), (0.08, -0.2)]),
                Tone::Skin,
                0.03,
            );
            p.shape(&closed(&[(-0.16, 0.32), (0.0, 0.26), (0.16, 0.32), (0.0, 0.37)]), Tone::Foam, 0.02);
            reeds(&mut p, pos2(-0.8, 0.4), 0.46);
            reeds(&mut p, pos2(0.82, 0.42), 0.4);
            p.stone(pos2(-0.5, 0.66), 0.13, Tone::Rock);
        }
        // A hot spring in coloured rings, with steam.
        8 => {
            let edge = p.blob(O, vec2(1.0, 0.56), 0.2, 80);
            p.shape(&edge, Tone::Roof, INK);
            for (far, color) in [
                (0.88, Tone::Autumn),
                (0.76, Tone::Gold),
                (0.64, Tone::Meadow),
                (0.54, Tone::Shallow),
                (0.42, Tone::Sea),
                (0.28, Tone::Blue),
            ] {
                p.area(&scaled(&edge, O, far), color);
            }
            for (x, y, high) in [(-0.28, -0.06, 0.62), (0.02, -0.1, 0.8), (0.3, -0.04, 0.58)] {
                let steam: Vec<_> = (0..=20)
                    .map(|i| i as f32 / 20.0)
                    .map(|t| pos2(x + (t * 8.0).sin() * 0.06, y - t * high))
                    .collect();
                p.line(&steam, 0.11, Tone::Soft);
                p.line(&steam, 0.065, Tone::Snow);
            }
            p.stone(pos2(-0.84, 0.3), 0.13, Tone::Earth);
            p.stone(pos2(0.8, 0.34), 0.15, Tone::Earth);
        }
        // A sinkhole: clear water deep below the forest floor.
        _ => {
            let edge = p.blob(O, vec2(1.0, 0.62), 0.1, 72);
            p.shape(&edge, Tone::Leaf, INK);
            let hole = scaled(&edge, O, 0.78);
            p.shape(&hole, Tone::Rock, INK);
            // The wall on the right has no sun.
            let dark = [&hole[54..], &hole[..14]].concat();
            let inner = scaled(&dark, pos2(0.0, 0.3), 0.72).into_iter().rev();
            p.area(&dark.iter().copied().chain(inner).collect::<Vec<_>>(), Tone::DarkRock);
            let pool: Vec<_> = scaled(&hole, pos2(0.0, 0.42), 0.72);
            p.shape(&pool, Tone::Deep, INK);
            p.area(&scaled(&pool, pos2(0.0, 0.16), 0.66), Tone::Blue);
            cracks(&mut p, &[(-0.4, -0.38), (0.16, -0.4), (0.5, -0.22)]);
            for (i, x) in [-0.56, -0.24, -0.06, 0.34].into_iter().enumerate() {
                let high = [0.34, 0.5, 0.3, 0.44][i];
                let y = -0.44 + x * x * 0.3;
                p.line(&soft(&[(x, y), (x + 0.03, y + high * 0.5), (x - 0.01, y + high)]), 0.042, Tone::Pine);
            }
            ripple(&mut p, 0.0, 0.2, 0.3, Tone::Foam);
            p.leafy(pos2(-0.84, 0.04), 0.5, Tone::DarkLeaf);
            p.leafy(pos2(0.84, 0.0), 0.56, Tone::Leaf);
            p.leafy(pos2(0.5, -0.4), 0.4, Tone::DarkLeaf);
        }
    }
    p.done()
}
