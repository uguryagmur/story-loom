//! What people have built, and what moves on the sea.

use super::pen::{Art, Pen};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};

const O: Pos2 = Pos2::ZERO;

pub fn town(n: usize) -> Art {
    let mut p = Pen::new(41, n);
    match n {
        0 => p.house(O, 1.0, Tone::Roof),
        1 => {
            for (x, y, roof) in [
                (0.5, -0.5, Tone::Roof),
                (1.9, -0.42, Tone::Earth),
                (-0.2, 0.3, Tone::Earth),
                (1.2, 0.4, Tone::Roof),
            ] {
                p.house(pos2(x, y), 1.0, roof);
            }
        }
        2 => {
            // A town around its church.
            for (x, y) in [(-0.3, -0.6), (2.6, -0.6), (0.6, -0.8)] {
                p.house(pos2(x, y), 0.9, Tone::Roof);
            }
            p.tower(pos2(2.0, -0.4), 0.5, 1.6, Some(Tone::DarkRock));
            for (i, (x, y)) in [(-0.7, 0.3), (0.5, 0.2), (1.7, 0.35), (2.9, 0.25)].into_iter().enumerate() {
                p.house(pos2(x, y), 1.0, if i % 2 == 0 { Tone::Earth } else { Tone::Roof });
            }
        }
        3 | 4 => {
            // A castle; the second one larger, with pointed roofs.
            let roof = (n == 4).then_some(Tone::Roof);
            if n == 4 {
                p.tower(pos2(0.0, -0.3), 0.6, 2.1, roof);
                p.tower(pos2(-0.7, -0.2), 0.45, 1.5, roof);
                p.tower(pos2(0.7, -0.2), 0.45, 1.6, roof);
            } else {
                p.tower(pos2(0.0, -0.2), 0.7, 1.5, None);
            }
            p.shape(&Pen::block(-1.2, -0.8, 2.4, 0.8), Tone::Wall, 0.035);
            for i in 0..8 {
                p.shape(&Pen::block(-1.14 + i as f32 * 0.3, -0.95, 0.17, 0.16), Tone::Wall, 0.03);
            }
            let gate: Vec<_> = (0..=10)
                .map(|i| i as f32 / 10.0 * PI)
                .map(|a| pos2(-a.cos() * 0.22, -0.3 - a.sin() * 0.22))
                .collect();
            p.area(&[gate.clone(), vec![pos2(0.22, 0.0), pos2(-0.22, 0.0)]].concat(), Tone::Wood);
            p.tower(pos2(-1.3, 0.05), 0.5, 1.25, roof);
            p.tower(pos2(1.3, 0.05), 0.5, 1.25, roof);
        }
        5 => {
            // A lighthouse on its rock.
            p.stone(pos2(0.0, 0.25), 0.75, Tone::Rock);
            let side = |y: f32| 0.34 - 0.13 * y;
            for i in 0..5 {
                let (a, b) = (i as f32 * 0.34, (i + 1) as f32 * 0.34);
                let band = [pos2(-side(a), -a), pos2(side(a), -a), pos2(side(b), -b), pos2(-side(b), -b)];
                p.shape(&band, if i % 2 == 0 { Tone::Roof } else { Tone::Snow }, 0.02);
            }
            p.shape(&Pen::block(-0.16, -1.98, 0.32, 0.28), Tone::Gold, 0.03);
            p.shape(&[pos2(-0.24, -1.98), pos2(0.24, -1.98), pos2(0.0, -2.26)], Tone::Roof, 0.03);
            for (x, y) in [(-0.9, -2.05), (-0.95, -1.75), (0.9, -2.05), (0.95, -1.75)] {
                p.line(&[pos2(x * 0.35, -1.85), pos2(x, y)], 0.03, Tone::Gold);
            }
        }
        6 => {
            // A bridge over a river.
            p.area(&Pen::block(-1.1, 0.1, 2.2, 0.4), Tone::Sea);
            p.waves(pos2(0.0, 0.34), vec2(0.8, 0.08), 4, 0.1, Tone::Foam);
            let top = |x: f32| -0.62 + 0.28 * x * x;
            for i in 0..3 {
                let x = -0.7 + i as f32 * 0.7;
                let arc: Vec<_> = (0..=10)
                    .map(|k| k as f32 / 10.0 * PI)
                    .map(|a| pos2(x - a.cos() * 0.26, 0.16 - a.sin() * 0.42))
                    .collect();
                // The stone around each arch, piece by piece.
                for w in arc.windows(2) {
                    p.area(&[w[0], w[1], pos2(w[1].x, top(w[1].x)), pos2(w[0].x, top(w[0].x))], Tone::Rock);
                }
                p.line(&arc, 0.03, Tone::Ink);
            }
            for x in [-1.05, -0.35, 0.35, 1.05] {
                let (a, b) = (f32::max(x - 0.095, -1.05), f32::min(x + 0.095, 1.05));
                p.area(&[pos2(a, top(a)), pos2(b, top(b)), pos2(b, 0.2), pos2(a, 0.2)], Tone::Rock);
            }
            let way: Vec<_> =
                (0..=14).map(|i| -1.1 + i as f32 * 2.2 / 14.0).map(|x| pos2(x, top(x))).collect();
            p.line(&way, 0.06, Tone::Ink);
        }
        7 => {
            // What is left of a temple.
            p.shape(&Pen::block(-1.1, 0.0, 2.2, 0.14), Tone::Rock, 0.025);
            p.shape(&Pen::block(-1.0, -0.12, 2.0, 0.12), Tone::Wall, 0.025);
            for (x, h) in [(-0.85, 1.0), (-0.42, 1.0), (0.02, 1.0), (0.46, 0.55), (0.84, 0.8)] {
                p.shape(&Pen::block(x - 0.1, -0.12 - h, 0.2, h), Tone::Wall, 0.022);
                p.line(&[pos2(x + 0.03, -0.18), pos2(x + 0.03, -0.06 - h)], 0.02, Tone::DarkRock);
            }
            p.shape(&Pen::block(-1.0, -1.3, 1.16, 0.18), Tone::Wall, 0.025);
            p.stone(pos2(0.62, -0.18), 0.1, Tone::Rock);
        }
        8 => {
            // Tents.
            for (x, y, s, color) in
                [(-0.6, -0.15, 0.8, Tone::Sand), (0.65, -0.1, 0.85, Tone::Roof), (0.0, 0.25, 1.0, Tone::Wall)]
            {
                let q = |a: f32, b: f32| pos2(x + a * s, y - b * s);
                p.shape(&[q(-0.6, 0.0), q(0.0, 0.85), q(0.6, 0.0)], color, 0.03);
                p.area(&[q(-0.14, 0.0), q(0.0, 0.6), q(0.14, 0.0)], Tone::Ink);
                p.line(&[q(0.0, 0.85), q(0.0, 1.05)], 0.03, Tone::Ink);
                p.area(&[q(0.0, 1.05), q(0.24, 0.98), q(0.0, 0.9)], Tone::Lava);
            }
        }
        _ => {
            // A windmill.
            p.shape(
                &[pos2(-0.38, 0.0), pos2(0.38, 0.0), pos2(0.24, -1.1), pos2(-0.24, -1.1)],
                Tone::Wall,
                0.03,
            );
            p.shape(&[pos2(-0.32, -1.08), pos2(0.32, -1.08), pos2(0.0, -1.45)], Tone::Roof, 0.03);
            p.area(&Pen::block(-0.11, -0.34, 0.22, 0.34), Tone::Wood);
            let hub = pos2(0.0, -1.1);
            for i in 0..4 {
                let a = 0.5 + i as f32 * TAU / 4.0;
                let (d, side) = (vec2(a.cos(), a.sin()), vec2(-a.sin(), a.cos()) * 0.17);
                p.shape(
                    &[hub + d * 0.18, hub + d * 0.95, hub + d * 0.95 + side, hub + d * 0.18 + side],
                    Tone::Sand,
                    0.018,
                );
                p.line(&[hub, hub + d * 1.0], 0.04, Tone::Wood);
            }
            p.area(&Pen::oval(hub, Vec2::splat(0.06)), Tone::Ink);
        }
    }
    p.done()
}

/// The hull of a ship, its deck from `-1` to `1`.
pub fn hull(p: &mut Pen, deep: f32) {
    let low: Vec<_> = (0..=10)
        .map(|i| i as f32 / 10.0 * PI)
        .map(|a| pos2(a.cos() * 0.8, a.sin().max(0.0).powf(0.6) * deep))
        .collect();
    let edge = [vec![pos2(-1.05, -0.14), pos2(1.1, -0.2)], low].concat();
    p.area(&edge, Tone::Wood);
    p.ring(&edge, 0.03, Tone::Ink);
    p.line(&[pos2(-0.95, deep * 0.35), pos2(0.95, deep * 0.3)], 0.025, Tone::Ink);
}
/// A full sail between two heights at a mast.
pub fn sail(p: &mut Pen, x: f32, top: f32, low: f32, w: f32, color: Tone) {
    let belly = (low - top) * 0.16;
    let side = |s: f32| {
        Pen::smooth(&[
            pos2(x + s * w * 0.8, top),
            pos2(x + s * w * 1.08, (top + low) / 2.0),
            pos2(x + s * w, low),
        ])
    };
    let foot = Pen::smooth(&[pos2(x + w, low), pos2(x, low - belly), pos2(x - w, low)]);
    let edge: Vec<_> = side(1.0).into_iter().chain(foot).chain(side(-1.0).into_iter().rev()).collect();
    p.area(&edge, color);
    p.ring(&edge, 0.025, Tone::Ink);
}
pub fn water(p: &mut Pen, y: f32) {
    for (k, x) in [(0.0, 1.3), (0.13, 1.0)] {
        let way: Vec<_> = (0..=40)
            .map(|i| i as f32 / 40.0 * 2.0 - 1.0)
            .map(|t| pos2(t * x, y + k + (t * x * 11.0).sin() * 0.04))
            .collect();
        p.line(&way, 0.04, Tone::Deep);
    }
}

pub fn ship(n: usize) -> Art {
    let mut p = Pen::new(42, n);
    match n {
        0 => {
            for x in [-0.55, 0.05, 0.62] {
                p.line(&[pos2(x, -0.1), pos2(x, -1.5)], 0.05, Tone::Wood);
                sail(&mut p, x, -0.85, -0.3, 0.3, Tone::Snow);
                sail(&mut p, x, -1.35, -0.93, 0.23, Tone::Snow);
                p.area(&[pos2(x, -1.5), pos2(x - 0.24, -1.56), pos2(x, -1.64)], Tone::Lava);
            }
            hull(&mut p, 0.42);
            water(&mut p, 0.38);
        }
        1 => {
            p.line(&[pos2(0.0, -0.1), pos2(0.0, -1.5)], 0.06, Tone::Wood);
            p.shape(&[pos2(0.08, -1.45), pos2(0.08, -0.25), pos2(0.9, -0.25)], Tone::Snow, 0.03);
            p.shape(&[pos2(-0.08, -1.3), pos2(-0.08, -0.25), pos2(-0.65, -0.25)], Tone::Sand, 0.03);
            hull(&mut p, 0.34);
            water(&mut p, 0.32);
        }
        2 => {
            // A long ship with a striped sail and shields.
            p.line(&[pos2(0.0, -0.1), pos2(0.0, -1.4)], 0.06, Tone::Wood);
            sail(&mut p, 0.0, -1.3, -0.4, 0.55, Tone::Snow);
            for x in [-0.38, -0.02, 0.32] {
                p.area(&Pen::block(x, -1.22, 0.14, 0.68), Tone::Roof);
            }
            for s in [-1.0, 1.0] {
                let stem = Pen::smooth(&[
                    pos2(s * 0.9, 0.0),
                    pos2(s * 1.2, -0.35),
                    pos2(s * 1.16, -0.75),
                    pos2(s * 1.34, -0.8),
                ]);
                p.line(&stem, 0.09, Tone::Ink);
                p.line(&stem, 0.05, Tone::Wood);
            }
            hull(&mut p, 0.3);
            for i in 0..6 {
                let color = if i % 2 == 0 { Tone::Gold } else { Tone::Roof };
                p.shape(&Pen::oval(pos2(-0.75 + i as f32 * 0.3, -0.04), Vec2::splat(0.11)), color, 0.02);
            }
            water(&mut p, 0.28);
        }
        3 => {
            // A whale.
            let back = [
                (-1.0, 0.1),
                (-0.9, -0.3),
                (-0.4, -0.5),
                (0.2, -0.35),
                (0.7, 0.0),
                (1.0, 0.05),
                (0.7, 0.2),
                (0.0, 0.3),
                (-0.7, 0.3),
            ];
            let edge = Pen::smooth(&back.map(|(x, y)| pos2(x, y)));
            p.area(&edge, Tone::Deep);
            p.ring(&edge, 0.03, Tone::Ink);
            p.shape(
                &[pos2(0.92, 0.04), pos2(1.1, -0.4), pos2(1.2, -0.12), pos2(1.5, -0.16), pos2(1.1, 0.16)],
                Tone::Deep,
                0.03,
            );
            p.area(&Pen::oval(pos2(-0.72, 0.0), Vec2::splat(0.035)), Tone::Ink);
            p.line(&Pen::smooth(&[pos2(-0.98, 0.14), pos2(-0.7, 0.16), pos2(-0.5, 0.06)]), 0.025, Tone::Ink);
            for s in [-1.0, 1.0] {
                p.line(
                    &Pen::smooth(&[
                        pos2(-0.55, -0.5),
                        pos2(-0.55 + s * 0.06, -0.8),
                        pos2(-0.55 + s * 0.25, -0.85),
                        pos2(-0.55 + s * 0.32, -0.68),
                    ]),
                    0.05,
                    Tone::Sea,
                );
            }
            water(&mut p, 0.34);
        }
        4 => {
            // The serpent of old charts.
            for (x, r) in [(0.95, 0.26), (0.38, 0.36), (-0.3, 0.44)] {
                let arc: Vec<_> = (0..=14)
                    .map(|i| i as f32 / 14.0 * PI)
                    .map(|a| pos2(x - a.cos() * r, 0.2 - a.sin() * r * 1.3))
                    .collect();
                p.line(&arc, 0.25, Tone::Ink);
                p.line(&arc, 0.2, Tone::DarkLeaf);
            }
            let neck = Pen::smooth(&[
                pos2(-0.85, 0.25),
                pos2(-1.0, -0.2),
                pos2(-0.9, -0.7),
                pos2(-1.15, -0.95),
                pos2(-1.4, -0.85),
            ]);
            p.line(&neck, 0.27, Tone::Ink);
            p.line(&neck, 0.22, Tone::DarkLeaf);
            p.area(&Pen::oval(pos2(-1.22, -0.98), Vec2::splat(0.04)), Tone::Snow);
            p.line(&[pos2(-1.5, -0.82), pos2(-1.68, -0.78), pos2(-1.76, -0.84)], 0.03, Tone::Lava);
            p.line(&[pos2(1.2, 0.2), pos2(1.4, -0.1), pos2(1.5, 0.0)], 0.1, Tone::DarkLeaf);
            water(&mut p, 0.26);
        }
        5 => {
            // A compass.
            p.shape(&Pen::oval(O, Vec2::splat(0.72)), Tone::Wall, 0.03);
            p.ring(&Pen::oval(O, Vec2::splat(0.6)), 0.014, Tone::Ink);
            for (from, far) in [(0.5, 0.66), (0.0, 1.0)] {
                for i in 0..4 {
                    let a = (i as f32 + from) * TAU / 4.0;
                    let to = |a: f32, r: f32| pos2(a.sin() * r, -a.cos() * r);
                    p.shape(&[O, to(a - TAU / 8.0, 0.17), to(a, far)], Tone::Snow, 0.014);
                    p.shape(
                        &[O, to(a, far), to(a + TAU / 8.0, 0.17)],
                        if i == 0 && from == 0.0 { Tone::Roof } else { Tone::DarkRock },
                        0.014,
                    );
                }
            }
        }
        6 => {
            // An anchor.
            let parts = [
                vec![pos2(0.0, -0.8), pos2(0.0, 0.8)],
                vec![pos2(-0.35, -0.5), pos2(0.35, -0.5)],
                (0..=12)
                    .map(|i| i as f32 / 12.0 * PI)
                    .map(|a| pos2(-a.cos() * 0.66, 0.16 + a.sin() * 0.64))
                    .collect(),
            ];
            for w in &parts {
                p.line(w, 0.15, Tone::Ink);
            }
            for w in &parts {
                p.line(w, 0.09, Tone::DarkRock);
            }
            for s in [-1.0, 1.0] {
                p.shape(
                    &[pos2(s * 0.66, -0.12), pos2(s * 0.86, 0.26), pos2(s * 0.48, 0.22)],
                    Tone::DarkRock,
                    0.03,
                );
            }
            p.ring(&Pen::oval(pos2(0.0, -0.95), Vec2::splat(0.16)), 0.07, Tone::Ink);
        }
        _ => {
            // A rowing boat.
            hull(&mut p, 0.36);
            p.area(&Pen::oval(pos2(0.0, -0.17), vec2(0.9, 0.07)), Tone::DarkEarth);
            // The oars, over the side.
            for x in [-0.35, 0.4] {
                let (hand, blade) = (pos2(x + 0.25, -0.42), pos2(x - 0.3, 0.36));
                p.line(&[hand, blade], 0.085, Tone::Ink);
                p.line(&[hand, blade], 0.045, Tone::Sand);
                let wide = (blade - hand).normalized();
                let side = wide.rot90() * 0.085;
                p.shape(
                    &[blade - side, blade + wide * 0.26 - side, blade + wide * 0.26 + side, blade + side],
                    Tone::Sand,
                    0.025,
                );
            }
            water(&mut p, 0.36);
        }
    }
    p.done()
}
