//! Bridges, and what else one meets on the road.

use super::pen::{Art, Pen};
use super::well_props::*;
use crate::theme::Tone;
use eframe::egui::{pos2, vec2};

/// Two green banks with the water between them.
fn banks(p: &mut Pen, half: f32, inner: f32, y: f32) {
    river(p, 0.0, y + 0.12, half * 0.96, 0.3);
    for s in [-1.0, 1.0] {
        let edge = [
            (s * half, y),
            (s * inner, y),
            (s * (inner - 0.1), y + 0.2),
            (s * (inner - 0.24), y + 0.45),
            (s * half, y + 0.45),
        ];
        form(p, &edge, Tone::Leaf, if s > 0.0 { half - 0.12 } else { -inner - 0.06 });
    }
}
/// Two rock walls with an abyss between them.
fn cliffs(p: &mut Pen, half: f32, inner: f32, deep: f32) {
    for s in [-1.0, 1.0] {
        let edge = [
            (s * half, 0.0),
            (s * inner, 0.0),
            (s * (inner + 0.06), deep * 0.3),
            (s * (inner - 0.08), deep * 0.45),
            (s * (inner + 0.05), deep * 0.8),
            (s * (inner - 0.02), deep),
            (s * (half - 0.1), deep),
            (s * (half + 0.04), deep * 0.5),
        ];
        form(p, &edge, Tone::Rock, if s > 0.0 { inner + 0.36 } else { -inner - 0.16 });
        let grass = [
            (s * half, 0.0),
            (s * inner, 0.0),
            (s * (inner + 0.04), 0.14),
            (s * (half + inner) * 0.5, 0.09),
            (s * half, 0.16),
        ];
        p.shape(&pts(&grass), Tone::Leaf, FINE);
        line(p, &[(s * (inner + 0.2), deep * 0.5), (s * (inner + 0.28), deep * 0.72)], FINE, Tone::Ink);
    }
}
/// A small steam train that drives to the right, its front wheels at `x`.
fn engine(p: &mut Pen, x: f32, y: f32, s: f32) {
    let q = |a: f32, b: f32| (x + a * s, y + b * s);
    for (i, (a, b)) in [(0.1, 0.75), (-0.35, 1.0), (-0.85, 1.25)].into_iter().enumerate() {
        let at = q(a, -b);
        puff(p, at.0, at.1, (0.16 + i as f32 * 0.05) * s, Tone::Smoke);
    }
    for (left, wide, high, color) in [
        (-1.95, 0.72, 0.42, Tone::Roof),
        (-1.1, 0.72, 0.42, Tone::Roof),
        (-0.25, 0.3, 0.6, Tone::DarkLeaf),
        (0.03, 0.5, 0.34, Tone::DarkLeaf),
    ] {
        let at = q(left, -0.14);
        solid(
            p,
            &Pen::block(at.0, at.1 - high * s, wide * s, high * s),
            color,
            at.0 + wide * s * 0.8,
            FINE * 1.3,
        );
    }
    for a in [-1.85, -1.55, -1.0, -0.7] {
        let at = q(a, -0.3);
        plain(p, at.0, at.1, 0.2 * s, 0.15 * s, Tone::Wall);
    }
    let pipe = q(0.34, -0.46);
    plain(p, pipe.0, pipe.1, 0.12 * s, 0.26 * s, Tone::Ink);
    for a in [-1.78, -1.42, -0.93, -0.57, -0.1, 0.16, 0.4] {
        let at = q(a, -0.08);
        dot(p, at.0, at.1, 0.1 * s, Tone::Ink);
    }
}

pub fn bridge(n: usize) -> Art {
    let mut pen = Pen::new(203, n);
    let p = &mut pen;
    p.part = 0.8;
    match n {
        // A humpback bridge of stone with a single arch.
        0 => {
            p.part = 0.7;
            river(p, 0.0, 0.0, 1.0, 0.3);
            let top = soft(&[(-1.35, -0.42), (-0.75, -0.62), (0.0, -0.98), (0.75, -0.62), (1.35, -0.42)]);
            arcade(p, &top, 0.12, &[(0.0, 0.58, -0.08)], Tone::Rock);
            for i in 0..9 {
                let a = 0.35 + i as f32 * 0.305;
                let (x, y) = (-a.cos(), -a.sin());
                line(p, &[(x * 0.6, y * 0.6 - 0.08), (x * 0.74, y * 0.72 - 0.08)], FINE, Tone::Ink);
            }
            for (x, y) in [(-1.2, -0.2), (-1.02, -0.38), (0.9, -0.2), (1.05, -0.36)] {
                line(p, &[(x, y), (x + 0.16, y)], FINE, Tone::Soft);
            }
            p.line(&top, 0.14, Tone::Ink);
            p.line(&top, 0.06, Tone::Wall);
            for s in [-1.0, 1.0] {
                p.stone(pos2(s * 1.2, 0.18), 0.17, Tone::Rock);
                p.tuft(pos2(s * 0.92, 0.28), 0.28, Tone::DarkLeaf);
            }
        }
        // A covered bridge.
        1 => {
            banks(p, 1.45, 0.85, 0.0);
            p.area(&pts(&[(-1.2, 0.0), (-0.55, 0.0), (-0.86, 0.45), (-1.42, 0.45)]), Tone::Dune);
            form(p, &[(-0.5, -0.02), (-0.5, -0.74), (1.2, -0.62), (1.2, -0.04)], Tone::Roof, 0.95);
            for i in 0..8 {
                let x = -0.38 + i as f32 * 0.2;
                line(p, &[(x, -0.06), (x, -0.6)], FINE, Tone::DarkEarth);
            }
            for x in [-0.28, 0.18, 0.64] {
                p.shape(&Pen::block(x, -0.5, 0.3, 0.24), Tone::Ink, FINE);
            }
            bar(p, &[(-0.5, 0.0), (1.24, -0.02)], 0.07, Tone::Wood);
            form(p, &[(-0.88, -1.26), (0.92, -1.08), (1.34, -0.56), (-0.44, -0.68)], Tone::DarkRock, 2.0);
            line(p, &[(-0.4, -0.96), (0.3, -0.9)], FINE, Tone::Ink);
            line(p, &[(0.35, -0.76), (0.95, -0.72)], FINE, Tone::Ink);
            form(
                p,
                &[(-1.26, 0.02), (-1.26, -0.74), (-0.88, -1.2), (-0.5, -0.74), (-0.5, 0.02)],
                Tone::Roof,
                2.0,
            );
            p.shape(&arch(-0.88, 0.02, 0.26, 0.42), Tone::Ink, W);
            bar(p, &[(-1.36, -0.66), (-0.88, -1.24), (-0.4, -0.66)], 0.07, Tone::Wall);
        }
        // A rope bridge over an abyss.
        2 => {
            cliffs(p, 1.4, 0.85, 1.25);
            let sag = |t: f32, deep: f32| deep * (1.0 - t * t);
            let way = |from: f32, deep: f32| -> Vec<_> {
                (0..=16).map(|i| i as f32 / 8.0 - 1.0).map(|t| pos2(t * 0.92, from + sag(t, deep))).collect()
            };
            for i in 0..11 {
                let t = (i as f32 + 0.5) / 5.5 - 1.0;
                line(p, &[(t * 0.92, -0.5 + sag(t, 0.42)), (t * 0.92, sag(t, 0.38))], FINE, Tone::Wood);
            }
            p.line(&way(0.0, 0.38), 0.13, Tone::Ink);
            for i in 0..15 {
                let t = (i as f32 + 0.5) / 7.5 - 1.0;
                line(
                    p,
                    &[(t * 0.92 - 0.04, sag(t, 0.38)), (t * 0.92 + 0.04, sag(t, 0.38))],
                    0.08,
                    Tone::Dune,
                );
            }
            p.line(&way(-0.5, 0.42), W, Tone::Ink);
            for s in [-1.0, 1.0] {
                line(p, &[(s * 0.95, -0.48), (s * 1.3, 0.0)], FINE, Tone::Ink);
                bar(p, &[(s * 0.95, 0.06), (s * 0.95, -0.6)], 0.09, Tone::Wood);
            }
        }
        // A wooden footbridge with a railing.
        3 => {
            p.part = 0.6;
            river(p, 0.0, 0.05, 1.15, 0.34);
            for (x, lean) in [(-0.62, 0.1), (-0.5, -0.1), (0.5, 0.1), (0.62, -0.1)] {
                bar(p, &[(x - lean, 0.2), (x + lean * 0.3, -0.45)], 0.09, Tone::Wood);
            }
            bar(p, &[(-0.68, -0.05), (-0.45, -0.05)], 0.05, Tone::Wood);
            bar(p, &[(0.45, -0.05), (0.68, -0.05)], 0.05, Tone::Wood);
            let bow =
                |y: f32| soft(&[(-1.3, y), (-0.65, y - 0.26), (0.0, y - 0.34), (0.65, y - 0.26), (1.3, y)]);
            for (x, y) in [(-1.18, -0.22), (-0.62, -0.42), (0.0, -0.5), (0.62, -0.42), (1.18, -0.22)] {
                bar(p, &[(x, y), (x, y - 0.5)], 0.08, Tone::Earth);
            }
            beam(p, &bow(-0.48), 0.05, W * 0.7, Tone::Earth);
            beam(p, &bow(-0.68), 0.06, W * 0.7, Tone::Earth);
            beam(p, &bow(-0.15), 0.13, W * 0.75, Tone::Earth);
            for i in 0..13 {
                let x = -1.14 + i as f32 * 0.19;
                let y = -0.49 + 0.2 * x * x;
                line(p, &[(x, y - 0.06), (x, y + 0.06)], FINE, Tone::Ink);
            }
        }
        // A drawbridge, half down over the moat.
        4 => {
            river(p, 0.35, 0.12, 0.85, 0.3);
            block(p, 0.95, 0.42, 0.5, 0.42, Tone::Leaf);
            block(p, -1.3, 0.42, 1.0, 1.85, Tone::Wall);
            bricks(p, -1.25, 0.1, 0.8, 1.4, 4);
            p.shape(&Pen::block(-1.4, -1.6, 1.2, 0.2), Tone::Rock, W);
            for x in [-1.4, -1.07, -0.74, -0.41] {
                block(p, x, -1.58, 0.21, 0.22, Tone::Wall);
            }
            plain(p, -1.02, -0.85, 0.12, 0.3, Tone::Ink);
            p.shape(&arch(-0.5, 0.0, 0.17, 0.62), Tone::Ink, FINE);
            bar(p, &[(-0.28, -0.02), (0.92, -0.62)], 0.11, Tone::Wood);
            for i in 1..6 {
                let t = i as f32 / 6.0;
                line(
                    p,
                    &[(-0.28 + 1.2 * t, -0.09 - 0.6 * t), (-0.25 + 1.2 * t, 0.04 - 0.6 * t)],
                    FINE,
                    Tone::Ink,
                );
            }
            for (from, to) in [((-0.32, -1.25), (0.84, -0.64)), ((-0.32, -0.98), (0.42, -0.42))] {
                line(p, &[from, to], W * 0.8, Tone::Ink);
            }
            flag(p, -0.8, -1.78, 0.5, Tone::Lava);
        }
        // A suspension bridge.
        5 => {
            p.part = 1.0;
            river(p, 0.0, 0.3, 1.6, 0.36);
            let high = |x: f32| {
                if x.abs() < 0.78 {
                    -0.12 - 0.98 * (x / 0.78).powi(2)
                } else {
                    -1.1 + 1.08 * (x.abs() - 0.78) / 0.82
                }
            };
            for x in [-0.78, 0.78] {
                block(p, x - 0.19, 0.44, 0.38, 0.24, Tone::Rock);
                block(p, x - 0.09, 0.22, 0.18, 1.42, Tone::Lava);
            }
            for i in 0..19 {
                let x = -1.44 + i as f32 * 0.16;
                line(p, &[(x, high(x)), (x, 0.02)], FINE * 0.8, Tone::Ink);
            }
            let cable: Vec<_> = (0..=32).map(|i| i as f32 * 0.1 - 1.6).map(|x| pos2(x, high(x))).collect();
            p.line(&cable, W, Tone::Ink);
            bar(p, &[(-1.6, 0.03), (1.6, 0.03)], 0.07, Tone::Lava);
        }
        // A viaduct between two hills, arch above arch.
        6 => {
            p.part = 1.0;
            for s in [-1.0, 1.0] {
                let hill = soft(&[
                    (s * 1.9, 0.14),
                    (s * 1.72, -0.7),
                    (s * 1.42, -1.14),
                    (s * 1.08, -0.9),
                    (s * 0.84, -0.3),
                    (s * 0.5, 0.14),
                ]);
                solid(p, &hill, Tone::Meadow, if s > 0.0 { 1.5 } else { -1.1 }, W);
            }
            let low: Vec<_> = [-0.5, 0.0, 0.5].map(|x| (x, 0.19, -0.34)).to_vec();
            arcade(p, &pts(&[(-0.78, -0.66), (0.78, -0.66)]), 0.14, &low, Tone::Wall);
            let high: Vec<_> = (0..5).map(|i| (-0.92 + i as f32 * 0.46, 0.17, -0.92)).collect();
            arcade(p, &pts(&[(-1.2, -1.28), (1.2, -1.28)]), -0.66, &high, Tone::Wall);
            block(p, -1.5, -1.24, 3.0, 0.11, Tone::Rock);
            block(p, -0.86, -0.62, 1.72, 0.08, Tone::Rock);
        }
        // A steam train on an iron bridge.
        7 => {
            p.part = 1.0;
            river(p, 0.0, 0.52, 1.5, 0.28);
            for x in [-1.02, 1.02] {
                form(
                    p,
                    &[(x - 0.13, 0.0), (x + 0.13, 0.0), (x + 0.2, 0.66), (x - 0.2, 0.66)],
                    Tone::Rock,
                    x + 0.05,
                );
            }
            engine(p, 0.5, -0.06, 0.62);
            let top = [(-1.35, 0.0), (-0.95, -0.72), (0.95, -0.72), (1.35, 0.0)];
            bar(p, &top, 0.06, Tone::Iron);
            for i in 0..5 {
                let x = -0.95 + i as f32 * 0.475;
                line(p, &[(x, -0.72), (x, 0.0)], W, Tone::Coal);
                if i < 4 {
                    line(
                        p,
                        &[(x, if i < 2 { -0.72 } else { 0.0 }), (x + 0.475, if i < 2 { 0.0 } else { -0.72 })],
                        FINE,
                        Tone::Coal,
                    );
                }
            }
            bar(p, &[(-1.5, 0.05), (1.5, 0.05)], 0.11, Tone::Iron);
        }
        // A broken bridge.
        8 => {
            river(p, 0.0, 0.1, 1.35, 0.34);
            let left = [
                (-1.35, 0.22),
                (-1.35, -0.72),
                (-0.42, -0.84),
                (-0.36, -0.68),
                (-0.48, -0.6),
                (-0.44, -0.5),
                (-0.6, -0.46),
                (-0.74, -0.3),
                (-0.78, 0.22),
            ];
            form(p, &left, Tone::Rock, -0.92);
            let right = [
                (1.35, 0.22),
                (1.35, -0.72),
                (0.62, -0.82),
                (0.66, -0.62),
                (0.76, -0.58),
                (0.72, -0.46),
                (0.82, -0.3),
                (0.84, 0.22),
            ];
            form(p, &right, Tone::Rock, 1.18);
            for (x, y) in
                [(-1.25, -0.4), (-1.1, -0.15), (-0.95, -0.55), (1.0, -0.5), (0.95, -0.1), (1.05, -0.28)]
            {
                line(p, &[(x, y), (x + 0.17, y), (x + 0.17, y + 0.1)], FINE, Tone::Soft);
            }
            bar(p, &[(-1.42, -0.76), (-0.48, -0.88)], 0.08, Tone::Wall);
            bar(p, &[(0.7, -0.86), (1.42, -0.76)], 0.08, Tone::Wall);
            form(
                p,
                &[(-0.2, 0.28), (-0.14, -0.24), (0.02, -0.34), (0.12, -0.18), (0.16, 0.28)],
                Tone::Rock,
                0.02,
            );
            p.stone(pos2(0.44, 0.22), 0.18, Tone::Rock);
            p.stone(pos2(-0.44, 0.3), 0.15, Tone::Rock);
        }
        // A ford: stones to step on, across the river.
        9 => {
            p.part = 0.7;
            let edge = soft(&[(-1.3, -0.5), (-0.7, -0.62), (0.0, -0.52), (0.7, -0.64), (1.3, -0.52)]);
            let low = soft(&[(1.3, 0.5), (0.6, 0.62), (0.0, 0.52), (-0.6, 0.64), (-1.3, 0.5)]);
            let water = [edge.clone(), low.clone()].concat();
            p.area(&water, Tone::Sea);
            p.line(&edge, 0.16, Tone::Ink);
            p.line(&edge, 0.09, Tone::Leaf);
            p.line(&low, 0.16, Tone::Ink);
            p.line(&low, 0.09, Tone::Leaf);
            let path = [(-0.1, -0.6), (0.5, -0.63), (0.42, -0.95), (0.1, -0.95)];
            p.area(&pts(&path), Tone::Dune);
            let path = [(-0.72, 0.6), (0.08, 0.55), (-0.1, 0.98), (-0.85, 0.98)];
            p.area(&pts(&path), Tone::Dune);
            p.waves(pos2(0.0, 0.0), vec2(1.05, 0.38), 12, 0.13, Tone::Foam);
            for (x, y, r) in [
                (0.34, -0.42, 0.13),
                (0.06, -0.24, 0.15),
                (0.16, 0.04, 0.17),
                (-0.2, 0.2, 0.18),
                (-0.3, 0.5, 0.2),
            ] {
                let foam = Pen::oval(pos2(x, y + r * 0.3), vec2(r * 1.5, r * 0.75));
                p.area(&foam, Tone::Shallow);
                p.stone(pos2(x, y), r, Tone::Rock);
            }
            for (x, y) in [(-0.95, -0.52), (1.0, -0.54), (0.75, 0.66), (-1.15, 0.6)] {
                p.tuft(pos2(x, y), 0.34, Tone::DarkLeaf);
            }
        }
        // A signpost where the roads part.
        10 => {
            p.part = 0.5;
            ground(p, 0.0, 0.2, 1.15, Tone::Meadow);
            for s in [-1.0, 1.0] {
                p.area(
                    &pts(&[(s * 0.95, -0.02), (s * 1.15, 0.12), (s * 0.05, 0.36), (-s * 0.34, 0.22)]),
                    Tone::Dune,
                );
            }
            p.area(&pts(&[(-0.3, 0.2), (0.3, 0.2), (0.4, 0.46), (-0.4, 0.46)]), Tone::Dune);
            bar(p, &[(0.0, 0.14), (0.0, -1.85)], 0.13, Tone::Wood);
            for (s, y, lean, long, color) in [
                (1.0, -1.58, -0.05, 0.95, Tone::Earth),
                (-1.0, -1.2, -0.04, 0.9, Tone::Sand),
                (1.0, -0.85, 0.05, 0.75, Tone::Earth),
            ] {
                let sign = [
                    (-s * 0.2, y - 0.13),
                    (s * (long - 0.18), y - 0.13 + lean),
                    (s * long, y + lean),
                    (s * (long - 0.18), y + 0.13 + lean),
                    (-s * 0.2, y + 0.13),
                ];
                form(p, &sign, color, 2.0);
                line(p, &[(0.05 * s, y), (s * (long - 0.35), y + lean * 0.6)], FINE, Tone::Ink);
            }
            p.stone(pos2(-0.26, 0.16), 0.14, Tone::Rock);
            p.stone(pos2(0.24, 0.18), 0.11, Tone::Rock);
            p.tuft(pos2(0.55, 0.05), 0.24, Tone::DarkLeaf);
        }
        // A milestone: an arrow, three strokes, and the road goes on.
        11 => {
            p.part = 0.4;
            let meadow = p.blob(pos2(0.42, -0.14), vec2(1.55, 0.52), 0.1, 40);
            p.area(&meadow, Tone::Meadow);
            let road = [
                (1.0, 0.3),
                (0.72, -0.1),
                (1.0, -0.38),
                (0.88, -0.58),
                (0.98, -0.58),
                (1.24, -0.36),
                (1.1, -0.08),
                (1.75, 0.3),
            ];
            p.shape(&soft(&road), Tone::Dune, W * 0.8);
            block(p, -0.66, 0.14, 1.2, 0.2, Tone::Rock);
            solid(
                p,
                &rounded(&[(-0.46, -0.06), (-0.46, -1.3), (0.34, -1.3), (0.34, -0.06)], 0.2),
                Tone::Rock,
                0.12,
                W,
            );
            line(p, &[(-0.3, -0.72), (0.02, -0.72)], 0.08, Tone::Ink);
            p.area(&pts(&[(0.0, -0.9), (0.2, -0.72), (0.0, -0.54)]), Tone::Ink);
            for x in [-0.28, -0.14, 0.0] {
                line(p, &[(x, -0.42), (x, -0.24)], W, Tone::Ink);
            }
            for (x, s) in [(-0.62, 0.36), (0.5, 0.36)] {
                p.tuft(pos2(x, 0.12), s, Tone::DarkLeaf);
            }
            p.stone(pos2(-0.8, 0.12), 0.13, Tone::Rock);
        }
        // A toll gate with its keeper.
        12 => {
            p.area(&pts(&[(-1.25, 0.0), (1.45, 0.0), (1.55, 0.26), (-1.35, 0.26)]), Tone::Dune);
            block(p, -1.2, 0.04, 0.8, 0.95, Tone::Wall);
            form(p, &[(-1.38, -0.88), (-0.22, -0.88), (-0.8, -1.48)], Tone::Roof, -0.62);
            p.shape(&arch(-0.98, 0.0, 0.13, 0.5), Tone::Wood, FINE);
            p.shape(&Pen::block(-0.72, -0.64, 0.22, 0.24), Tone::Ink, FINE);
            person(p, (0.42, 0.06), 1.0, Tone::Blue, &Hat::Brim(Tone::Ink), [(-0.2, -0.1), (0.3, -0.26)]);
            line(p, &[(0.73, 0.08), (0.73, -1.15)], W * 0.8, Tone::Ink);
            p.shape(&pts(&[(0.66, -1.12), (0.73, -1.36), (0.8, -1.12)]), Tone::Iron, FINE);
            bar(p, &[(-0.16, 0.08), (-0.16, -0.6)], 0.13, Tone::Wood);
            bar(p, &[(1.34, 0.08), (1.34, -0.46)], 0.1, Tone::Wood);
            bar(p, &[(-0.34, -0.42), (1.42, -0.42)], 0.1, Tone::Snow);
            for i in 0..6 {
                plain(p, -0.28 + i as f32 * 0.3, -0.37, 0.15, 0.1, Tone::Lava);
            }
        }
        // A tunnel through a mountain.
        13 => {
            p.peak(pos2(-1.35, 0.0), 2.7, 1.75, 0.24, [Tone::Rock, Tone::DarkRock]);
            p.shape(&arch(0.0, 0.05, 0.56, 0.42), Tone::Wall, W);
            p.shape(&arch(0.0, 0.05, 0.4, 0.42), Tone::Ink, FINE);
            for i in 1..8 {
                let a = i as f32 / 8.0 * std::f32::consts::PI;
                let (x, y) = (-a.cos(), -a.sin());
                line(p, &[(x * 0.41, y * 0.41 - 0.37), (x * 0.55, y * 0.55 - 0.37)], FINE, Tone::Ink);
            }
            p.area(&pts(&[(-0.34, 0.05), (0.34, 0.05), (0.62, 0.52), (-0.62, 0.52)]), Tone::Dune);
            for (y, w) in [(0.1, 0.27), (0.2, 0.34), (0.32, 0.43), (0.45, 0.52)] {
                line(p, &[(-w, y), (w, y)], 0.055, Tone::Wood);
            }
            for s in [-1.0, 1.0] {
                line(p, &[(s * 0.1, -0.2), (s * 0.18, 0.05), (s * 0.38, 0.52)], W, Tone::Ink);
            }
            p.conifer(pos2(-0.95, 0.12), 0.65, Tone::DarkLeaf, false);
            p.conifer(pos2(0.92, 0.12), 0.75, Tone::DarkLeaf, false);
        }
        // A ferry on its rope.
        14 => {
            p.part = 0.9;
            banks(p, 1.6, 1.15, -0.02);
            for s in [-1.0, 1.0] {
                bar(p, &[(s * 1.35, 0.04), (s * 1.35, -0.95)], 0.12, Tone::Wood);
            }
            beast(p, (-0.28, -0.03), 0.52, Beast::Donkey, Tone::DarkRock);
            person(
                p,
                (0.46, -0.03),
                0.92,
                Tone::Roof,
                &Hat::Brim(Tone::Sand),
                [(-0.12, -0.6), (0.26, -0.58)],
            );
            p.line(&soft(&[(-1.35, -0.88), (0.0, -0.78), (1.35, -0.88)]), W, Tone::Ink);
            form(p, &[(-0.85, -0.06), (0.85, -0.06), (0.7, 0.18), (-0.7, 0.18)], Tone::Earth, 0.45);
            for x in [-0.5, -0.1, 0.3] {
                line(p, &[(x, -0.03), (x * 0.94, 0.16)], FINE, Tone::Ink);
            }
            line(p, &[(-0.76, -0.06), (-0.76, -0.84)], FINE, Tone::Ink);
            line(p, &[(0.76, -0.06), (0.76, -0.84)], FINE, Tone::Ink);
        }
        // The road to the gate of a city.
        _ => {
            p.part = 0.9;
            block(p, -1.4, 0.0, 2.8, 0.72, Tone::Wall);
            for i in 0..10 {
                block(p, -1.38 + i as f32 * 0.29, -0.7, 0.16, 0.14, Tone::Wall);
            }
            for (x, y) in [(-1.25, -0.25), (-1.05, -0.5), (1.0, -0.22), (1.1, -0.48)] {
                line(p, &[(x, y), (x + 0.16, y)], FINE, Tone::Soft);
            }
            block(p, -0.5, 0.0, 1.0, 1.1, Tone::Wall);
            form(p, &[(-0.56, -1.08), (0.56, -1.08), (0.4, -1.42), (-0.4, -1.42)], Tone::Roof, 0.22);
            p.tower(pos2(-0.64, 0.04), 0.42, 1.35, Some(Tone::Roof));
            p.tower(pos2(0.64, 0.04), 0.42, 1.35, Some(Tone::Roof));
            p.shape(&arch(0.0, 0.0, 0.3, 0.44), Tone::Ink, W);
            for x in [-0.15, 0.0, 0.15] {
                line(p, &[(x, -0.44), (x, -0.72)], FINE, Tone::Earth);
            }
            line(p, &[(-0.27, -0.52), (0.27, -0.52)], FINE, Tone::Earth);
            let road = [(-0.28, 0.0), (0.28, 0.0), (0.42, 0.3), (0.95, 0.72), (-0.75, 0.72), (-0.45, 0.3)];
            p.shape(&pts(&road), Tone::Dune, W);
            for (x, y) in [
                (-0.1, 0.12),
                (0.12, 0.2),
                (-0.16, 0.32),
                (0.16, 0.4),
                (-0.3, 0.52),
                (0.08, 0.57),
                (0.5, 0.6),
            ] {
                line(p, &[(x - 0.07, y), (x + 0.07, y)], W * 0.8, Tone::Earth);
            }
            for x in [-1.05, 1.05] {
                p.leafy(pos2(x, 0.38), 0.72, Tone::Leaf);
            }
        }
    }
    pen.done()
}
