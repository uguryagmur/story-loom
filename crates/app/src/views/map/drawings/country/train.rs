//! Engines: on rails, on the road and in the air.

use super::pen::{Art, Pen};
use super::well_props::*;
use crate::theme::Tone;
use eframe::egui::{Vec2, pos2, vec2};

/// The wheel of a car.
pub fn tyre(p: &mut Pen, x: f32, y: f32, r: f32) {
    p.area(&Pen::oval(pos2(x, y), Vec2::splat(r)), Tone::Ink);
    p.area(&Pen::oval(pos2(x, y), Vec2::splat(r * 0.55)), Tone::Rock);
    dot(p, x, y, r * 0.2, Tone::Ink);
}
/// Rails on their sleepers, below `y`.
pub fn rails(p: &mut Pen, half: f32, y: f32) {
    let count = (half * 7.0) as usize;
    for i in 0..count {
        let x = -half + 0.08 + i as f32 * (2.0 * half - 0.16) / (count - 1) as f32;
        line(p, &[(x - 0.07, y + 0.1), (x + 0.07, y + 0.1)], 0.07, Tone::Wood);
    }
    line(p, &[(-half, y + 0.03), (half, y + 0.03)], W, Tone::Ink);
}
/// A pane of glass.
pub fn glass(p: &mut Pen, x: f32, y: f32, w: f32, h: f32) {
    p.shape(&Pen::block(x, y - h, w, h), Tone::Shallow, FINE);
}
/// A steam engine that drives to the right, `x` is its middle.
fn steamer(p: &mut Pen, x: f32, s: f32) {
    let q = |a: f32, b: f32| (x + a * s, b * s);
    let wall = |p: &mut Pen, a: f32, b: f32, w: f32, h: f32, color: Tone| {
        let at = q(a, b);
        block(p, at.0, at.1, w * s, h * s, color);
    };
    for (a, b, r) in [(0.56, -1.5, 0.15), (0.24, -1.72, 0.2), (-0.2, -1.84, 0.25)] {
        let at = q(a, b);
        puff(p, at.0, at.1, r * s, Tone::Smoke);
    }
    form(p, &[q(0.96, -0.32), q(1.38, -0.04), q(0.96, -0.04)], Tone::Lava, x + 2.0);
    wall(p, -0.4, -0.38, 1.1, 0.56, Tone::DarkLeaf);
    let low = q(-0.4, -0.4);
    plain(p, low.0, low.1, 1.1 * s, 0.14 * s, Tone::Pine);
    for a in [-0.08, 0.32] {
        let at = q(a, -0.38);
        plain(p, at.0, at.1, 0.06 * s, 0.56 * s, Tone::Gold);
    }
    wall(p, 0.68, -0.38, 0.34, 0.6, Tone::Coal);
    form(p, &[q(0.76, -0.98), q(0.94, -0.98), q(1.02, -1.36), q(0.68, -1.36)], Tone::Coal, x + 0.88 * s);
    let dome: Vec<_> = arch(x + 0.13 * s, -0.94 * s, 0.14 * s, 0.06 * s);
    solid(p, &dome, Tone::Gold, x + 0.18 * s, W);
    wall(p, -1.06, -0.38, 0.68, 0.96, Tone::DarkLeaf);
    let at = q(-0.9, -0.86);
    p.shape(&Pen::block(at.0, at.1 - 0.3 * s, 0.34 * s, 0.3 * s), Tone::Sand, FINE);
    bar(p, &[q(-1.16, -1.37), q(-0.28, -1.37)], 0.08 * s, Tone::Roof);
    wall(p, -1.1, -0.27, 2.16, 0.13, Tone::Roof);
    let lamp = q(1.07, -0.8);
    ball(p, lamp.0, lamp.1, (0.09 * s, 0.09 * s), Tone::Gold);
    for (a, r) in [(-0.68, 0.3), (-0.02, 0.3), (0.5, 0.18), (0.88, 0.18)] {
        wheel(p, x + a * s, -r * s, r * s, 4, Tone::Roof);
    }
    bar(p, &[q(-0.68, -0.2), q(-0.02, -0.2), q(0.42, -0.26)], 0.04 * s, Tone::Rock);
}
/// A railway carriage, `x` is its left end.
fn carriage(p: &mut Pen, x: f32, w: f32, color: Tone) {
    for a in [0.16, 0.34, 0.66, 0.84] {
        wheel(p, x + w * a, -0.11, 0.11, 2, Tone::Rock);
    }
    block(p, x, -0.18, w, 0.56, color);
    bar(p, &[(x - 0.02, -0.78), (x + w + 0.02, -0.78)], 0.06, Tone::DarkRock);
    for i in 0..4 {
        glass(p, x + w * (0.08 + i as f32 * 0.22), -0.42, w * 0.15, 0.2);
    }
    line(p, &[(x, -0.3), (x + w, -0.3)], FINE, Tone::Gold);
}
pub fn train(n: usize) -> Art {
    let mut pen = Pen::new(205, n);
    let p = &mut pen;
    p.part = 0.7;
    match n {
        // A steam locomotive.
        0 => {
            rails(p, 1.5, 0.0);
            steamer(p, 0.0, 1.0);
        }
        // A whole train with its carriages.
        1 => {
            p.part = 1.0;
            rails(p, 2.2, 0.0);
            line(p, &[(-2.0, -0.26), (1.0, -0.26)], W, Tone::Ink);
            carriage(p, -2.12, 1.1, Tone::Roof);
            carriage(p, -0.94, 1.1, Tone::Roof);
            wheel(p, 0.4, -0.11, 0.11, 2, Tone::Rock);
            wheel(p, 0.64, -0.11, 0.11, 2, Tone::Rock);
            p.area(&soft(&[(0.3, -0.56), (0.42, -0.7), (0.58, -0.66), (0.74, -0.56)]), Tone::Ink);
            block(p, 0.26, -0.18, 0.5, 0.38, Tone::DarkLeaf);
            steamer(p, 1.52, 0.66);
        }
        // A halt in the country, with its clock.
        2 => {
            p.part = 0.8;
            rails(p, 1.5, 0.28);
            block(p, -1.4, 0.24, 2.8, 0.24, Tone::Rock);
            line(p, &[(-1.4, 0.04), (1.4, 0.04)], FINE, Tone::Snow);
            bar(p, &[(-1.3, 0.0), (-1.3, -1.5)], 0.03, Tone::Coal);
            p.shape(&Pen::block(-1.3, -1.52, 0.4, 0.13), Tone::Lava, FINE);
            block(p, -1.05, 0.0, 1.35, 0.8, Tone::Autumn);
            block(p, -0.06, -1.3, 0.16, 0.3, Tone::Rock);
            form(p, &[(-1.22, -0.76), (0.46, -0.76), (0.2, -1.34), (-0.96, -1.34)], Tone::DarkRock, 0.06);
            p.shape(&Pen::block(-0.52, -0.52, 0.28, 0.52), Tone::DarkLeaf, FINE);
            for x in [-0.92, -0.1] {
                glass(p, x, -0.22, 0.26, 0.3);
            }
            for x in [0.64, 1.16] {
                bar(p, &[(x, 0.0), (x, -0.72)], 0.05, Tone::DarkLeaf);
            }
            form(p, &[(0.34, -0.72), (1.38, -0.72), (1.3, -0.9), (0.34, -0.9)], Tone::Roof, 1.12);
            for y in [-0.22, -0.36] {
                bar(p, &[(0.76, y), (1.06, y)], 0.04, Tone::Wood);
            }
            line(p, &[(0.8, -0.2), (0.8, 0.0)], FINE, Tone::Ink);
            line(p, &[(1.02, -0.2), (1.02, 0.0)], FINE, Tone::Ink);
            ball(p, -0.38, -1.06, (0.21, 0.21), Tone::Snow);
            line(p, &[(-0.38, -1.18), (-0.38, -1.06), (-0.29, -1.02)], FINE, Tone::Ink);
        }
        // A fast train of today.
        3 => {
            p.part = 1.0;
            rails(p, 1.8, 0.0);
            plain(p, -1.72, 0.0, 2.6, 0.12, Tone::Coal);
            let body = rounded(
                &[(-1.8, -0.1), (-1.8, -0.84), (0.55, -0.84), (1.05, -0.66), (1.8, -0.24), (1.72, -0.06)],
                0.14,
            );
            p.under(&body, Tone::Snow);
            p.area(&pts(&[(-1.78, -0.12), (-1.78, -0.28), (1.72, -0.28), (1.7, -0.12)]), Tone::Lava);
            p.area(&pts(&[(-1.78, -0.42), (-1.78, -0.66), (0.42, -0.66), (0.42, -0.42)]), Tone::Ink);
            for i in 0..7 {
                plain(p, -1.72 + i as f32 * 0.3, -0.45, 0.22, 0.18, Tone::Shallow);
            }
            p.shape(&pts(&[(0.72, -0.72), (1.02, -0.62), (1.28, -0.46), (0.84, -0.46)]), Tone::Ink, FINE);
            p.ring(&body, W, Tone::Ink);
            line(p, &[(-0.64, -0.1), (-0.64, -0.82)], W, Tone::Ink);
            dot(p, 1.52, -0.34, 0.05, Tone::Gold);
            line(p, &[(-1.3, -0.86), (-1.1, -1.08), (-1.3, -1.26)], FINE, Tone::Ink);
            line(p, &[(-1.8, -1.28), (1.8, -1.28)], FINE, Tone::Ink);
        }
        // A car of today.
        4 => {
            p.part = 0.45;
            let body = rounded(
                &[
                    (-1.2, -0.2),
                    (-1.22, -0.58),
                    (-1.05, -0.7),
                    (-0.64, -1.08),
                    (0.18, -1.08),
                    (0.6, -0.7),
                    (1.08, -0.6),
                    (1.24, -0.42),
                    (1.22, -0.2),
                ],
                0.13,
            );
            solid(p, &body, Tone::Deep, 0.98, W);
            p.shape(
                &pts(&[(-0.84, -0.7), (-0.55, -0.98), (-0.24, -0.98), (-0.24, -0.7)]),
                Tone::Shallow,
                FINE,
            );
            p.shape(&pts(&[(-0.14, -0.7), (-0.14, -0.98), (0.14, -0.98), (0.43, -0.7)]), Tone::Shallow, FINE);
            line(p, &[(-0.19, -0.7), (-0.19, -0.24)], FINE, Tone::Ink);
            line(p, &[(-0.08, -0.58), (0.06, -0.58)], W * 0.8, Tone::Ink);
            p.shape(&Pen::oval(pos2(1.1, -0.48), vec2(0.09, 0.07)), Tone::Gold, FINE);
            plain(p, -1.2, -0.44, 0.1, 0.13, Tone::Lava);
            line(p, &[(-1.2, -0.2), (1.22, -0.2)], 0.08, Tone::Ink);
            tyre(p, -0.72, -0.24, 0.26);
            tyre(p, 0.74, -0.24, 0.26);
        }
        // A car from grandfather's time.
        5 => {
            p.part = 0.5;
            block(p, 0.28, -0.42, 0.78, 0.44, Tone::Roof);
            for x in [0.5, 0.62, 0.74] {
                line(p, &[(x, -0.54), (x, -0.76)], FINE, Tone::Ink);
            }
            block(p, 1.02, -0.38, 0.12, 0.54, Tone::Gold);
            block(p, -0.92, -0.42, 1.2, 0.94, Tone::Roof);
            bar(p, &[(-1.02, -1.38), (0.44, -1.38)], 0.08, Tone::Coal);
            for (x, w) in [(-0.78, 0.4), (-0.24, 0.38)] {
                glass(p, x, -0.88, w, 0.34);
            }
            line(p, &[(-0.31, -0.84), (-0.31, -0.44)], FINE, Tone::Ink);
            dot(p, -0.2, -0.72, 0.04, Tone::Gold);
            tyre(p, -1.06, -0.66, 0.24);
            ball(p, 1.12, -0.8, (0.11, 0.11), Tone::Gold);
            let board = soft(&[
                (-1.14, -0.3),
                (-1.0, -0.56),
                (-0.7, -0.64),
                (-0.4, -0.54),
                (-0.22, -0.28),
                (0.36, -0.28),
                (0.56, -0.54),
                (0.84, -0.64),
                (1.14, -0.54),
                (1.28, -0.3),
            ]);
            p.line(&board, 0.13, Tone::Ink);
            wheel(p, -0.7, -0.29, 0.29, 5, Tone::Wall);
            wheel(p, 0.84, -0.29, 0.29, 5, Tone::Wall);
        }
        // A bus with two floors.
        6 => {
            p.part = 0.6;
            let body =
                rounded(&[(-1.2, -0.18), (-1.2, -1.62), (1.16, -1.62), (1.22, -0.8), (1.22, -0.18)], 0.13);
            solid(p, &body, Tone::Lava, 0.96, W);
            for i in 0..5 {
                glass(p, -1.06 + i as f32 * 0.43, -1.12, 0.35, 0.3);
            }
            for i in 0..3 {
                glass(p, -0.64 + i as f32 * 0.43, -0.5, 0.35, 0.32);
            }
            p.shape(&pts(&[(0.78, -0.46), (0.78, -0.84), (1.19, -0.84), (1.21, -0.46)]), Tone::Shallow, FINE);
            p.shape(&Pen::block(-1.1, -0.84, 0.34, 0.64), Tone::Ink, FINE);
            line(p, &[(-0.93, -0.8), (-0.93, -0.24)], FINE, Tone::Wall);
            line(p, &[(-1.18, -0.98), (1.18, -0.98)], W, Tone::Wall);
            dot(p, 1.12, -0.32, 0.06, Tone::Gold);
            tyre(p, -0.52, -0.22, 0.24);
            tyre(p, 0.72, -0.22, 0.24);
        }
        // A lorry under its tarpaulin.
        7 => {
            p.part = 0.6;
            let load = rounded(&[(-1.4, -0.5), (-1.4, -1.34), (0.4, -1.34), (0.4, -0.5)], 0.14);
            solid(p, &load, Tone::Marsh, 0.1, W);
            for x in [-1.0, -0.56, -0.12] {
                line(p, &[(x, -1.32), (x, -0.52)], FINE, Tone::Ink);
            }
            block(p, -1.44, -0.36, 1.9, 0.2, Tone::Wood);
            plain(p, -1.3, -0.24, 2.5, 0.14, Tone::Ink);
            let cab = rounded(
                &[(0.52, -0.24), (0.52, -1.16), (0.98, -1.16), (1.12, -0.74), (1.42, -0.68), (1.44, -0.24)],
                0.09,
            );
            solid(p, &cab, Tone::Gold, 1.24, W);
            p.shape(&pts(&[(0.64, -0.74), (0.64, -1.04), (0.9, -1.04), (1.0, -0.74)]), Tone::Shallow, FINE);
            line(p, &[(0.7, -0.6), (0.84, -0.6)], W * 0.8, Tone::Ink);
            dot(p, 1.36, -0.48, 0.06, Tone::Snow);
            for x in [-1.05, -0.5, 1.02] {
                tyre(p, x, -0.24, 0.26);
            }
        }
        _ => super::train_more::more(p, n),
    }
    pen.done()
}
