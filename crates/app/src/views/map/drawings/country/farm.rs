//! Farms, mills, and what stands in the fields.

use super::pen::{Art, Pen};
use super::well_props::*;
use crate::theme::Tone;
use eframe::egui::{Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};

/// The four sails of a mill.
fn sails(p: &mut Pen, x: f32, y: f32, r: f32, turn: f32) {
    let hub = pos2(x, y);
    for i in 0..4 {
        let d = Vec2::angled(turn + i as f32 * TAU / 4.0) * r;
        let side = d.rot90() * 0.24;
        let (near, far) = (hub + d * 0.24, hub + d);
        p.shape(&[near, far, far + side, near + side], Tone::Wall, FINE);
        for k in [0.43, 0.62, 0.81] {
            p.line(&[hub + d * k, hub + d * k + side], FINE * 0.8, Tone::Ink);
        }
        p.line(&[near + side * 0.5, far + side * 0.5], FINE * 0.8, Tone::Ink);
        beam(p, &[hub, hub + d * 1.03], 0.045, FINE, Tone::Wood);
    }
    ball(p, x, y, (0.09, 0.09), Tone::Wood);
}
fn hen(p: &mut Pen, x: f32, y: f32, s: f32, color: Tone) {
    let q = |a: f32, b: f32| pos2(x + a * s, y + b * s.abs());
    for a in [-0.05, 0.12] {
        p.line(&[q(a, -0.3), q(a, 0.0), q(a + 0.12, 0.0)], FINE, Tone::Autumn);
    }
    let body = [
        (-0.62, -0.9),
        (-0.35, -0.68),
        (0.1, -0.66),
        (0.2, -1.0),
        (0.38, -1.06),
        (0.5, -0.9),
        (0.42, -0.45),
        (0.1, -0.22),
        (-0.32, -0.34),
    ];
    let body: Vec<_> = super::edge::closed(&body).iter().map(|b| q(b.x, b.y)).collect();
    p.area(&Pen::oval(q(0.32, -1.1), Vec2::splat(s.abs() * 0.13)), Tone::Lava);
    p.shape(&body, color, FINE * 1.1);
    p.area(&[q(0.48, -0.95), q(0.7, -0.85), q(0.48, -0.78)], Tone::Gold);
    p.line(&Pen::smooth(&[q(-0.25, -0.55), q(0.0, -0.4), q(0.16, -0.55)]), FINE, Tone::Ink);
    p.area(&Pen::oval(q(0.36, -0.9), Vec2::splat(s.abs() * 0.05)), Tone::Ink);
}
/// A barn from the front, its foot in the middle at `x`.
fn barn(p: &mut Pen, x: f32, y: f32, s: f32) {
    let q = |a: f32, b: f32| (x + a * s, y + b * s);
    form(
        p,
        &[
            q(-0.85, 0.0),
            q(-0.85, -0.85),
            q(-0.6, -1.3),
            q(0.0, -1.6),
            q(0.6, -1.3),
            q(0.85, -0.85),
            q(0.85, 0.0),
        ],
        Tone::Roof,
        x + 0.6 * s,
    );
    let roof = [q(-0.98, -0.78), q(-0.68, -1.34), q(0.0, -1.68), q(0.68, -1.34), q(0.98, -0.78)];
    line(p, &roof, 0.13 * s + W * 1.3, Tone::Ink);
    line(p, &roof, 0.13 * s, Tone::DarkRock);
    for (w, h, low) in [(0.76, 0.72, 0.0), (0.36, 0.3, -0.95)] {
        let (left, foot) = q(-w / 2.0, low);
        p.shape(&Pen::block(left, foot - h * s, w * s, h * s), Tone::DarkEarth, W * 0.8);
        let (right, top) = (left + w * s, foot - h * s);
        for way in [[(left, foot), (right, top)], [(left, top), (right, foot)]] {
            line(p, &way, 0.05 * s, Tone::Wall);
        }
        p.ring(&Pen::block(left, top, w * s, h * s), 0.055 * s, Tone::Wall);
    }
}
fn haystack(p: &mut Pen, x: f32, y: f32, s: f32) {
    let edge = rounded(
        &[
            (x - 0.6 * s, y),
            (x - 0.66 * s, y - 0.45 * s),
            (x - 0.4 * s, y - 0.95 * s),
            (x, y - 1.15 * s),
            (x + 0.4 * s, y - 0.95 * s),
            (x + 0.66 * s, y - 0.45 * s),
            (x + 0.6 * s, y),
        ],
        0.2 * s,
    );
    bar(p, &[(x, y - 0.9 * s), (x, y - 1.24 * s)], 0.05 * s, Tone::Wood);
    solid(p, &edge, Tone::Gold, x + 0.24 * s, W);
    for (a, b) in [
        (-0.3, -0.3),
        (-0.05, -0.55),
        (0.12, -0.2),
        (-0.15, -0.9),
        (0.3, -0.45),
        (-0.42, -0.6),
        (0.14, -0.78),
        (-0.16, -0.14),
    ] {
        line(p, &[(x + a * s, y + b * s), (x + (a - 0.07) * s, y + (b + 0.17) * s)], FINE, Tone::Wood);
    }
}
fn hive(p: &mut Pen, x: f32, y: f32, s: f32) {
    let q = |a: f32, b: f32| (x + a * s, y + b * s);
    let edge = [
        q(-0.38, 0.0),
        q(-0.42, -0.4),
        q(-0.28, -0.8),
        q(0.0, -0.98),
        q(0.28, -0.8),
        q(0.42, -0.4),
        q(0.38, 0.0),
    ];
    solid(p, &rounded(&edge, 0.2 * s), Tone::Gold, x + 0.16 * s, W);
    for (b, w) in [(-0.22, 0.39), (-0.42, 0.4), (-0.62, 0.35), (-0.8, 0.24)] {
        p.line(&soft(&[q(-w, b), q(0.0, b + 0.07), q(w, b)]), FINE, Tone::Wood);
    }
    p.area(&arch(x, y, 0.09 * s, 0.05 * s), Tone::Ink);
}
/// A sack of grain.
fn sack(p: &mut Pen, x: f32, y: f32, s: f32) {
    let edge = [
        (-0.4, 0.0),
        (-0.5, -0.5),
        (-0.16, -0.9),
        (-0.28, -1.12),
        (0.28, -1.12),
        (0.16, -0.9),
        (0.5, -0.5),
        (0.4, 0.0),
    ];
    let edge: Vec<_> = edge.iter().map(|(a, b)| (x + a * s, y + b * s)).collect();
    solid(p, &rounded(&edge, 0.12 * s), Tone::Sand, x + 0.18 * s, FINE * 1.3);
    line(p, &[(x - 0.16 * s, y - 0.9 * s), (x + 0.16 * s, y - 0.9 * s)], FINE, Tone::Ink);
}

pub fn farm(n: usize) -> Art {
    let mut pen = Pen::new(202, n);
    let p = &mut pen;
    p.part = 0.7;
    match n {
        // A red barn.
        0 => {
            p.part = 0.6;
            ground(p, 0.0, 0.03, 1.2, Tone::Meadow);
            barn(p, 0.0, 0.0, 1.0);
        }
        // A farmstead: house, barn and field.
        1 => {
            p.part = 1.0;
            ground(p, 0.0, 0.1, 1.55, Tone::Meadow);
            p.leafy(pos2(-1.25, 0.0), 1.15, Tone::Leaf);
            barn(p, 0.92, -0.02, 0.58);
            block(p, -0.95, 0.02, 1.15, 0.5, Tone::Wall);
            block(p, -0.1, -0.85, 0.16, 0.34, Tone::Rock);
            form(p, &[(-1.1, -0.46), (0.35, -0.46), (0.1, -1.0), (-0.85, -1.0)], Tone::Dune, 0.02);
            plain(p, -0.48, 0.0, 0.2, 0.34, Tone::Wood);
            for x in [-0.82, -0.12] {
                plain(p, x, -0.16, 0.18, 0.17, Tone::Ink);
            }
            let field = pts(&[(-0.9, 0.2), (0.95, 0.2), (1.35, 0.62), (-1.3, 0.62)]);
            p.shape(&field, Tone::Gold, W);
            for i in 0..6 {
                let t = i as f32 / 6.0 + 0.08;
                line(p, &[(-0.9 + 1.85 * t, 0.22), (-1.3 + 2.65 * t, 0.6)], FINE, Tone::Wood);
            }
        }
        // A watermill at its stream.
        2 => {
            p.part = 0.85;
            river(p, 0.3, 0.02, 1.25, 0.28);
            block(p, -1.15, 0.1, 1.35, 0.62, Tone::Rock);
            bricks(p, -1.1, 0.05, 1.0, 0.5, 2);
            block(p, -1.1, -0.52, 1.25, 0.5, Tone::Wall);
            for x in [-0.8, -0.2] {
                line(p, &[(x, -0.52), (x, -1.02)], W, Tone::Wood);
            }
            form(p, &[(-1.3, -0.98), (0.36, -0.98), (0.08, -1.62), (-1.02, -1.62)], Tone::Roof, 0.0);
            plain(p, -0.64, -0.68, 0.22, 0.2, Tone::Ink);
            plain(p, -1.0, 0.06, 0.26, 0.42, Tone::Wood);
            let hub = pos2(0.6, -0.42);
            for i in 0..12 {
                let d = Vec2::angled(i as f32 / 12.0 * TAU);
                beam(p, &[hub + d * 0.5, hub + d * 0.7], 0.07, FINE, Tone::Earth);
            }
            wheel(p, hub.x, hub.y, 0.58, 4, Tone::Earth);
            bar(p, &[(0.06, -1.02), (0.55, -1.02)], 0.06, Tone::Sea);
            let fall = soft(&[(0.56, -1.02), (0.9, -0.98), (1.18, -0.6), (1.24, 0.06)]);
            p.line(&fall, 0.13, Tone::Deep);
            p.line(&fall, 0.07, Tone::Shallow);
        }
        // A post mill: the whole wooden house turns on its post.
        3 => {
            ground(p, 0.1, 0.05, 1.0, Tone::Meadow);
            for x in [-0.42, 0.42] {
                bar(p, &[(x, 0.0), (0.0, -0.7)], 0.08, Tone::Wood);
            }
            bar(p, &[(0.0, 0.02), (0.0, -0.8)], 0.15, Tone::Wood);
            bar(p, &[(0.3, -0.8), (1.15, 0.0)], 0.07, Tone::Wood);
            form(
                p,
                &[(-0.42, -0.62), (0.42, -0.62), (0.42, -1.5), (0.0, -1.88), (-0.42, -1.5)],
                Tone::Earth,
                0.16,
            );
            for x in [-0.24, 0.02, 0.26] {
                line(p, &[(x, -0.66), (x, -1.5)], FINE, Tone::Ink);
            }
            line(p, &[(-0.54, -1.4), (0.0, -1.92), (0.54, -1.4)], 0.13, Tone::Ink);
            sails(p, 0.0, -1.42, 1.08, 0.6);
        }
        // A Dutch mill with its gallery.
        4 => {
            form(p, &[(-0.5, 0.0), (0.5, 0.0), (0.44, -0.8), (-0.44, -0.8)], Tone::Roof, 0.2);
            plain(p, -0.14, -0.02, 0.28, 0.44, Tone::Ink);
            form(p, &[(-0.42, -0.8), (0.42, -0.8), (0.25, -1.9), (-0.25, -1.9)], Tone::DarkLeaf, 0.12);
            plain(p, -0.08, -1.1, 0.16, 0.2, Tone::Wall);
            for s in [-1.0, 1.0] {
                line(p, &[(s * 0.46, -0.5), (s * 0.74, -0.8)], W, Tone::Ink);
            }
            bar(p, &[(-0.78, -0.8), (0.78, -0.8)], 0.06, Tone::Wall);
            line(p, &[(-0.78, -1.02), (0.78, -1.02)], FINE, Tone::Wall);
            for i in 0..7 {
                let x = -0.78 + i as f32 * 0.26;
                line(p, &[(x, -0.82), (x, -1.04)], FINE, Tone::Ink);
            }
            let cap = soft(&[(-0.34, -1.88), (-0.28, -2.14), (0.0, -2.28), (0.28, -2.14), (0.34, -1.88)]);
            solid(p, &cap, Tone::Coal, 1.0, W);
            sails(p, 0.0, -2.0, 1.18, 0.26);
        }
        // A granary on stone feet, safe from mice.
        5 => {
            ground(p, 0.0, 0.06, 1.3, Tone::Meadow);
            for x in [-0.72, 0.0, 0.72] {
                form(
                    p,
                    &[(x - 0.12, 0.05), (x + 0.12, 0.05), (x + 0.08, -0.3), (x - 0.08, -0.3)],
                    Tone::Rock,
                    x + 0.03,
                );
                form(
                    p,
                    &[(x - 0.2, -0.26), (x + 0.2, -0.26), (x + 0.1, -0.38), (x - 0.1, -0.38)],
                    Tone::Rock,
                    x + 0.06,
                );
            }
            block(p, -0.92, -0.38, 1.84, 0.82, Tone::Earth);
            for y in [-0.58, -0.79, -1.0] {
                line(p, &[(-0.9, y), (0.9, y)], FINE, Tone::Ink);
            }
            form(p, &[(-1.15, -1.14), (1.15, -1.14), (0.7, -1.85), (-0.7, -1.85)], Tone::Dune, 0.5);
            line(p, &[(-0.9, -1.38), (0.9, -1.38)], FINE, Tone::Wood);
            line(p, &[(-0.76, -1.62), (0.76, -1.62)], FINE, Tone::Wood);
            p.shape(&Pen::block(-0.2, -1.04, 0.4, 0.64), Tone::Ink, W * 0.8);
            p.area(&pts(&[(-0.18, -0.42), (0.18, -0.42), (0.06, -0.7), (-0.1, -0.66)]), Tone::Gold);
            for x in [-0.16, 0.14] {
                bar(p, &[(x - 0.1, 0.12), (x, -0.42)], 0.04, Tone::Sand);
            }
            for y in [-0.05, -0.22] {
                line(p, &[(-0.22, y), (0.1, y)], W, Tone::Sand);
            }
            sack(p, 0.62, 0.14, 0.34);
            sack(p, 0.96, 0.14, 0.36);
        }
        // Two silos of today.
        6 => {
            p.part = 0.6;
            ground(p, 0.0, 0.1, 1.15, Tone::Meadow);
            for (x, r, h, color) in [(0.42, 0.42, 1.95, Tone::Iron), (-0.44, 0.46, 1.45, Tone::Snow)] {
                let low =
                    (0..=12).map(|i| i as f32 / 12.0 * PI).map(|a| pos2(x + a.cos() * r, a.sin() * 0.1));
                let dome = (0..=12).map(|i| PI + i as f32 / 12.0 * PI);
                let dome: Vec<_> = dome.map(|a| pos2(x + a.cos() * r, a.sin() * r * 0.8 - h)).collect();
                let body: Vec<_> = low.chain([pos2(x - r, -h), pos2(x + r, -h)]).collect();
                solid(p, &body, color, x + r * 0.35, W);
                solid(p, &dome, Tone::Roof, x + r * 0.35, W);
                for i in 1..4 {
                    let y = -h * i as f32 / 4.0;
                    p.line(&soft(&[(x - r, y), (x, y + 0.08), (x + r, y)]), FINE, Tone::Ink);
                }
            }
            for x in [-0.72, -0.54] {
                line(p, &[(x, 0.04), (x, -1.45)], FINE, Tone::Ink);
            }
            for i in 0..10 {
                let y = -0.08 - i as f32 * 0.14;
                line(p, &[(-0.72, y), (-0.54, y)], FINE, Tone::Ink);
            }
            bar(p, &[(-0.44, -1.84), (0.42, -2.32)], 0.07, Tone::Gold);
        }
        // Beehives of straw and their bees.
        7 => {
            p.part = 0.5;
            ground(p, 0.0, 0.05, 1.3, Tone::Meadow);
            for x in [-0.8, 0.8] {
                bar(p, &[(x, 0.04), (x, -0.3)], 0.12, Tone::Wood);
            }
            block(p, -1.1, -0.3, 2.2, 0.12, Tone::Earth);
            for (x, s) in [(-0.7, 0.8), (0.72, 0.8), (0.0, 1.05)] {
                hive(p, x, -0.42, s);
            }
            for (x, y) in [(-0.62, -1.5), (0.6, -1.42), (1.15, -1.1), (-1.12, -1.2)] {
                for side in [-0.03, 0.06] {
                    p.shape(&Pen::oval(pos2(x + side, y - 0.09), vec2(0.045, 0.08)), Tone::Snow, 0.02);
                }
                p.shape(&Pen::oval(pos2(x, y), vec2(0.11, 0.07)), Tone::Gold, FINE);
                line(p, &[(x, y - 0.06), (x, y + 0.06)], FINE, Tone::Ink);
            }
            for (x, color) in
                [(-0.45, Tone::Lava), (-0.2, Tone::Purple), (0.25, Tone::Lava), (0.45, Tone::Snow)]
            {
                line(p, &[(x, 0.06), (x, -0.12)], FINE, Tone::Pine);
                dot(p, x, -0.16, 0.06, color);
            }
        }
        // An orchard with ripe apples.
        8 => {
            p.part = 0.85;
            ground(p, 0.0, 0.1, 1.4, Tone::Meadow);
            for (x, y, s) in [(0.0, -0.25, 1.35), (-0.85, 0.05, 1.6), (0.85, 0.05, 1.6)] {
                p.leafy(pos2(x, y), s, Tone::Leaf);
                for (a, b) in
                    [(-0.16, -0.8), (0.1, -0.84), (-0.2, -0.58), (0.02, -0.64), (0.18, -0.6), (0.0, -0.46)]
                {
                    p.shape(&Pen::oval(pos2(x + a * s, y + b * s), Vec2::splat(0.055)), Tone::Lava, 0.02);
                }
            }
            for x in [0.3, 0.5] {
                bar(p, &[(x, 0.18), (x + 0.22, -0.85)], 0.04, Tone::Sand);
            }
            for i in 0..5 {
                let t = i as f32 * 0.19;
                line(p, &[(0.34 + t * 0.21, 0.02 - t), (0.54 + t * 0.21, 0.02 - t)], W, Tone::Sand);
            }
            let basket = [(-0.36, -0.12), (0.14, -0.12), (0.07, 0.2), (-0.29, 0.2)];
            for x in [-0.25, -0.1, 0.05] {
                p.shape(&Pen::oval(pos2(x, -0.14), Vec2::splat(0.08)), Tone::Lava, FINE);
            }
            form(p, &basket, Tone::Earth, -0.02);
        }
        // A scarecrow, and the crow that does not care.
        9 => {
            p.part = 0.5;
            bar(p, &[(0.0, 0.0), (0.0, -1.3)], 0.09, Tone::Wood);
            bar(p, &[(-0.98, -1.25), (0.98, -1.25)], 0.08, Tone::Wood);
            for s in [-1.0, 1.0] {
                for k in [-0.07, 0.0, 0.07] {
                    line(p, &[(s * 0.76, -1.25), (s * 0.95, -1.25 + k * 1.6)], FINE, Tone::Gold);
                }
            }
            let coat = [
                (-0.8, -1.38),
                (0.8, -1.38),
                (0.78, -1.08),
                (0.32, -1.06),
                (0.42, -0.42),
                (0.24, -0.5),
                (0.12, -0.36),
                (-0.04, -0.48),
                (-0.2, -0.36),
                (-0.4, -0.44),
                (-0.32, -1.06),
                (-0.78, -1.08),
            ];
            form(p, &coat, Tone::Blue, 0.9);
            p.shape(&Pen::block(-0.24, -0.84, 0.2, 0.2), Tone::Gold, FINE);
            p.shape(&Pen::block(0.08, -1.1, 0.18, 0.18), Tone::Roof, FINE);
            ball(p, 0.0, -1.62, (0.25, 0.27), Tone::Sand);
            for x in [-0.1, 0.08] {
                dot(p, x, -1.66, 0.035, Tone::Ink);
            }
            p.line(&soft(&[(-0.12, -1.54), (-0.01, -1.48), (0.1, -1.54)]), FINE, Tone::Ink);
            form(p, &[(-0.24, -1.8), (-0.16, -2.2), (0.06, -2.3), (0.22, -1.8)], Tone::Earth, 0.06);
            p.shape(&Pen::oval(pos2(0.0, -1.8), vec2(0.5, 0.07)), Tone::Earth, W);
            let crow = [
                (0.38, -1.34),
                (0.66, -1.7),
                (0.78, -1.82),
                (0.9, -1.74),
                (1.04, -1.69),
                (0.9, -1.64),
                (0.84, -1.46),
                (0.66, -1.38),
            ];
            p.area(&pts(&crow), Tone::Ink);
            dot(p, 0.82, -1.73, 0.02, Tone::Snow);
            for i in 0..9 {
                let x = -1.0 + i as f32 * 0.25;
                let high = p.between(0.3, 0.42);
                line(p, &[(x, 0.04), (x + 0.03, -high)], FINE, Tone::Wood);
                let ear = Pen::oval(pos2(x + 0.04, -high - 0.08), vec2(0.055, 0.13));
                p.shape(&ear, Tone::Gold, 0.02);
            }
        }
        // A farmer behind his plough and his ox.
        10 => {
            p.part = 0.8;
            let soil = [(-1.55, 0.02), (1.65, 0.02), (1.8, 0.34), (-1.7, 0.34)];
            p.area(&pts(&soil), Tone::DarkEarth);
            for y in [0.12, 0.23] {
                p.line(&soft(&[(-1.6, y), (-0.8, y + 0.02), (0.2, y - 0.02), (1.7, y)]), FINE, Tone::Ink);
            }
            beast(p, (0.95, 0.03), 0.82, Beast::Ox, Tone::Autumn);
            person(
                p,
                (-1.15, 0.03),
                1.1,
                Tone::DarkLeaf,
                &Hat::Brim(Tone::Sand),
                [(0.24, -0.16), (0.36, -0.2)],
            );
            bar(p, &[(-0.82, -0.55), (-0.5, -0.2), (0.5, -0.38)], 0.06, Tone::Wood);
            bar(p, &[(0.5, -0.38), (1.32, -0.62)], 0.025, Tone::Sand);
            form(p, &[(-0.52, -0.32), (-0.12, -0.28), (0.08, 0.12), (-0.3, 0.06)], Tone::Iron, -0.1);
            line(p, &[(1.28, -0.92), (1.36, -0.42)], 0.07, Tone::Ink);
        }
        // Haystacks and a fork.
        11 => {
            p.part = 0.6;
            ground(p, 0.0, 0.06, 1.35, Tone::Meadow);
            haystack(p, 0.18, -0.16, 0.95);
            haystack(p, -0.62, 0.03, 1.1);
            haystack(p, 0.9, 0.05, 0.8);
            bar(p, &[(0.1, 0.1), (0.38, -1.0)], 0.045, Tone::Earth);
            for way in [
                [(0.38, -1.02), (0.3, -1.12), (0.34, -1.36)],
                [(0.38, -1.02), (0.42, -1.2), (0.45, -1.38)],
                [(0.38, -1.02), (0.53, -1.08), (0.56, -1.32)],
            ] {
                line(p, &way, 0.04, Tone::Ink);
            }
        }
        // A henhouse and its hens.
        12 => {
            p.part = 0.55;
            ground(p, 0.1, 0.1, 1.45, Tone::Meadow);
            for x in [-0.95, 0.05] {
                bar(p, &[(x, 0.06), (x, -0.5)], 0.08, Tone::Wood);
            }
            block(p, -1.08, -0.38, 1.26, 0.72, Tone::Roof);
            form(p, &[(-1.28, -1.05), (0.38, -1.05), (0.14, -1.55), (-1.04, -1.55)], Tone::DarkRock, 0.02);
            p.shape(&arch(-0.1, -0.4, 0.17, 0.26), Tone::Ink, FINE);
            p.shape(&Pen::block(-0.88, -0.9, 0.34, 0.26), Tone::Gold, FINE);
            bar(p, &[(-0.1, -0.38), (0.62, 0.1)], 0.07, Tone::Earth);
            for i in 1..5 {
                let t = i as f32 / 5.0;
                line(
                    p,
                    &[(-0.1 + 0.72 * t, -0.48 + 0.48 * t), (-0.1 + 0.72 * t, -0.34 + 0.48 * t)],
                    FINE,
                    Tone::Ink,
                );
            }
            hen(p, 1.08, 0.1, 0.7, Tone::Snow);
            hen(p, -0.46, 0.24, 0.56, Tone::Autumn);
            hen(p, 0.36, 0.36, -0.44, Tone::Gold);
            for (x, y) in [(0.72, 0.28), (0.84, 0.22), (0.9, 0.32)] {
                dot(p, x, y, 0.025, Tone::Autumn);
            }
        }
        // A sheepfold with its shepherd.
        13 => {
            p.part = 0.8;
            ground(p, 0.0, 0.05, 1.5, Tone::Meadow);
            fence(p, (-0.95, -0.3), (1.4, -0.3), 0.45, 7);
            person(
                p,
                (-1.15, 0.05),
                1.15,
                Tone::Earth,
                &Hat::Brim(Tone::DarkEarth),
                [(-0.22, -0.1), (0.3, -0.2)],
            );
            let crook = soft(&[(-0.78, 0.08), (-0.8, -1.2), (-0.72, -1.38), (-0.58, -1.32), (-0.6, -1.18)]);
            p.line(&crook, W, Tone::Ink);
            for (x, y, s) in [(-0.05, 0.02, 0.62), (1.02, -0.02, -0.66), (0.5, 0.3, 0.7)] {
                sheep(p, (x, y), s);
            }
        }
        // A greenhouse.
        14 => {
            ground(p, 0.0, 0.05, 1.35, Tone::Meadow);
            let glass =
                [(-1.15, 0.0), (-1.15, -0.72), (-0.72, -1.25), (0.72, -1.25), (1.15, -0.72), (1.15, 0.0)];
            form(p, &glass, Tone::Ice, 2.0);
            p.area(&pts(&[(-1.1, -0.72), (1.1, -0.72), (0.7, -1.2), (-0.7, -1.2)]), Tone::Foam);
            for (x, s) in [(-0.88, 0.5), (-0.5, 0.6), (0.5, 0.62), (0.88, 0.5)] {
                let bush = p.blob(pos2(x, -0.3), vec2(0.19, s * 0.5), 0.25, 24);
                p.area(&bush, if s > 0.55 { Tone::DarkLeaf } else { Tone::Leaf });
                for (a, b) in [(-0.06, -0.4), (0.07, -0.28), (-0.03, -0.18)] {
                    dot(p, x + a, b, 0.045, Tone::Lava);
                }
            }
            for x in [-0.7, -0.28, 0.28, 0.7] {
                line(p, &[(x, 0.0), (x, -0.72), (x * 0.66, -1.25)], W * 0.8, Tone::Ink);
            }
            line(p, &[(-1.15, -0.72), (1.15, -0.72)], W, Tone::Ink);
            p.ring(&pts(&glass), W, Tone::Ink);
            p.shape(&Pen::block(-0.24, -0.62, 0.48, 0.62), Tone::Foam, W * 0.8);
            line(p, &[(0.0, 0.0), (0.0, -0.62)], W * 0.8, Tone::Ink);
            block(p, -1.2, 0.06, 0.95, 0.15, Tone::Roof);
            block(p, 0.25, 0.06, 0.95, 0.15, Tone::Roof);
        }
        // A wine press between its vines.
        _ => {
            p.part = 0.65;
            ground(p, 0.0, 0.12, 1.5, Tone::Meadow);
            for s in [-1.0, 1.0] {
                bar(p, &[(s * 0.52, 0.02), (s * 0.52, -1.25)], 0.12, Tone::Wood);
            }
            bar(p, &[(0.0, -0.7), (0.0, -1.66)], 0.09, Tone::Iron);
            bar(p, &[(-0.64, -1.25), (0.64, -1.25)], 0.16, Tone::Earth);
            bar(p, &[(-0.44, -1.66), (0.44, -1.66)], 0.06, Tone::Wood);
            drum(p, (0.0, -0.1), 0.4, 0.55, Tone::Earth, Tone::Purple);
            block(p, -0.26, -0.68, 0.52, 0.1, Tone::Wood);
            for x in [-0.24, -0.08, 0.08, 0.24] {
                line(p, &[(x, -0.02), (x, -0.5)], FINE, Tone::Ink);
            }
            for y in [-0.1, -0.42] {
                p.line(&soft(&[(-0.4, y), (0.0, y + 0.1), (0.4, y)]), W, Tone::Ink);
            }
            block(p, -0.68, 0.14, 1.36, 0.14, Tone::Wood);
            line(p, &[(0.58, 0.06), (0.86, 0.1), (0.9, 0.2)], 0.07, Tone::Purple);
            for s in [-1.0, 1.0] {
                let x = s * 1.2;
                bar(p, &[(x, 0.1), (x, -1.15)], 0.06, Tone::Earth);
                for (a, b, r) in [(0.0, -0.95, 0.26), (-0.14, -0.66, 0.22), (0.14, -0.6, 0.22)] {
                    let leaf = p.blob(pos2(x + a, b), Vec2::splat(r), 0.25, 24);
                    p.shape(&leaf, Tone::Leaf, W * 0.8);
                }
                for (a, b) in [(-0.16, -0.5), (0.14, -0.4)] {
                    for (i, j) in [(-1.0, 0.0), (0.0, 0.0), (1.0, 0.0), (-0.5, 1.0), (0.5, 1.0), (0.0, 2.0)] {
                        p.shape(
                            &Pen::oval(pos2(x + a + i * 0.075, b + j * 0.07), Vec2::splat(0.05)),
                            Tone::Purple,
                            0.02,
                        );
                    }
                }
            }
            bucket(p, 0.9, 0.3, 0.28);
        }
    }
    pen.done()
}
