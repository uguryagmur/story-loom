//! Who travels by land, and with what.

use super::pen::{Art, Pen};
use super::well_props::*;
use crate::theme::Tone;
use eframe::egui::{Vec2, pos2, vec2};

/// Somebody who sits, the near leg down to the front.
fn rider(p: &mut Pen, at: (f32, f32), s: f32, coat: Tone, hat: &Hat, hands: [(f32, f32); 2]) {
    let leg = [(0.0, -0.04), (0.2, 0.06), (0.16, 0.32), (0.26, 0.33)];
    let leg: Vec<_> = leg.iter().map(|(x, y)| pos2(at.0 + x * s, at.1 + y * s)).collect();
    beam(p, &leg, s * 0.09, FINE, Tone::DarkEarth);
    torso(p, at, s, coat, hat, hands);
}
fn staff(p: &mut Pen, x: f32, y: f32, h: f32) {
    beam(p, &pts(&[(x, y), (x + 0.03, y - h)]), 0.035, 0.022, Tone::Earth);
}
/// A bundle with a cord around it.
fn bundle(p: &mut Pen, x: f32, y: f32, r: (f32, f32), color: Tone) {
    let edge =
        rounded(&[(x - r.0, y + r.1), (x - r.0, y - r.1), (x + r.0, y - r.1), (x + r.0, y + r.1)], r.1 * 0.9);
    solid(p, &edge, color, x + r.0 * 0.45, FINE * 1.3);
    line(p, &[(x - r.0 * 0.3, y - r.1), (x - r.0 * 0.3, y + r.1)], FINE, Tone::Ink);
}
fn fire(p: &mut Pen, x: f32, y: f32, s: f32) {
    for (k, color) in [(1.0, Tone::Lava), (0.6, Tone::Gold)] {
        let flame = [
            (-0.3, 0.0),
            (-0.34, -0.4),
            (-0.16, -0.66),
            (-0.1, -0.5),
            (0.02, -1.05),
            (0.16, -0.56),
            (0.24, -0.68),
            (0.34, -0.3),
            (0.28, 0.0),
        ];
        let flame: Vec<_> = flame.iter().map(|(a, b)| (x + a * s * k, y + b * s * k)).collect();
        let edge = super::edge::closed(&flame);
        if k > 0.9 {
            p.shape(&edge, color, W * 0.8);
        } else {
            p.area(&edge, color);
        }
    }
    bar(p, &[(x - 0.32 * s, y + 0.1 * s), (x + 0.32 * s, y - 0.04 * s)], 0.1 * s, Tone::Wood);
    bar(p, &[(x - 0.32 * s, y - 0.04 * s), (x + 0.32 * s, y + 0.1 * s)], 0.1 * s, Tone::Wood);
}

pub fn wagon(n: usize) -> Art {
    let mut pen = Pen::new(204, n);
    let p = &mut pen;
    p.part = 0.7;
    match n {
        // A covered wagon.
        0 => {
            p.part = 0.6;
            ground(p, 0.0, 0.02, 1.3, Tone::Meadow);
            bar(p, &[(0.9, -0.42), (1.35, -0.1)], 0.06, Tone::Wood);
            let cover = soft(&[
                (-1.05, -0.86),
                (-1.24, -1.5),
                (-0.7, -1.66),
                (0.0, -1.58),
                (0.72, -1.68),
                (1.28, -1.52),
                (1.0, -0.86),
            ]);
            solid(p, &cover, Tone::Wall, 0.66, W);
            for (x, lean) in [(-0.66, -0.06), (-0.02, 0.0), (0.62, 0.08)] {
                p.line(
                    &soft(&[(x, -0.88), (x + lean * 0.3, -1.25), (x + lean, -1.64)]),
                    FINE,
                    Tone::DarkRock,
                );
            }
            form(p, &[(-1.12, -0.9), (1.08, -0.9), (0.98, -0.45), (-1.0, -0.45)], Tone::Wood, 0.62);
            line(p, &[(-1.05, -0.68), (1.02, -0.68)], FINE, Tone::Ink);
            wheel(p, -0.62, -0.4, 0.42, 5, Tone::Earth);
            wheel(p, 0.66, -0.34, 0.35, 5, Tone::Earth);
        }
        // A coach with its horses.
        1 => {
            p.part = 0.9;
            beast(p, (1.18, -0.05), 0.72, Beast::Horse, Tone::Wood);
            beast(p, (1.0, 0.02), 0.74, Beast::Horse, Tone::Earth);
            line(p, &[(1.4, -0.62), (0.2, -0.5)], FINE, Tone::Ink);
            line(p, &[(1.5, -0.85), (0.1, -1.0)], FINE, Tone::Ink);
            block(p, -0.1, -0.46, 0.42, 0.14, Tone::DarkEarth);
            let body = rounded(
                &[(-1.32, -1.25), (-0.08, -1.25), (-0.14, -0.5), (-0.4, -0.32), (-1.0, -0.32), (-1.28, -0.5)],
                0.14,
            );
            solid(p, &body, Tone::Roof, -0.36, W);
            bar(p, &[(-1.38, -1.28), (-0.02, -1.28)], 0.06, Tone::Gold);
            bundle(p, -0.95, -1.44, (0.24, 0.11), Tone::Earth);
            p.shape(&Pen::block(-0.9, -1.12, 0.4, 0.72), Tone::Roof, FINE);
            for (x, w) in [(-0.84, 0.28), (-1.2, 0.2), (-0.4, 0.18)] {
                p.shape(&Pen::block(x, -1.08, w, 0.3), Tone::Shallow, FINE);
            }
            dot(p, -0.56, -0.66, 0.04, Tone::Gold);
            rider(p, (0.06, -0.62), 0.72, Tone::Blue, &Hat::Brim(Tone::Ink), [(0.2, -0.3), (0.32, -0.28)]);
            wheel(p, -1.0, -0.32, 0.34, 5, Tone::Gold);
            wheel(p, 0.0, -0.26, 0.28, 5, Tone::Gold);
        }
        // An ox before a cart full of hay.
        2 => {
            p.part = 0.8;
            bar(p, &[(-0.2, -0.52), (1.2, -0.62)], 0.06, Tone::Wood);
            beast(p, (0.85, 0.0), 0.82, Beast::Ox, Tone::Wall);
            line(p, &[(1.18, -0.9), (1.24, -0.44)], 0.07, Tone::Ink);
            let hay = soft(&[
                (-1.5, -0.74),
                (-1.56, -1.12),
                (-1.2, -1.42),
                (-0.75, -1.5),
                (-0.3, -1.38),
                (0.02, -1.08),
                (-0.06, -0.74),
            ]);
            solid(p, &hay, Tone::Gold, -0.36, W);
            for (x, y) in [(-1.3, -0.95), (-1.05, -1.2), (-0.8, -0.95), (-0.55, -1.25), (-0.3, -1.0)] {
                line(p, &[(x, y), (x - 0.06, y + 0.15)], FINE, Tone::Wood);
            }
            form(p, &[(-1.6, -0.8), (0.1, -0.8), (0.04, -0.5), (-1.5, -0.5)], Tone::Earth, -0.28);
            for x in [-1.3, -0.95, -0.55, -0.2] {
                line(p, &[(x, -0.78), (x, -0.52)], FINE, Tone::Ink);
            }
            wheel(p, -0.75, -0.44, 0.45, 5, Tone::Wood);
        }
        // A caravan in the desert.
        3 => {
            p.part = 1.0;
            let dune = soft(&[
                (-2.1, 0.12),
                (-1.3, -0.04),
                (-0.4, 0.02),
                (0.6, -0.03),
                (1.4, 0.02),
                (2.1, 0.12),
                (1.2, 0.26),
                (-1.2, 0.26),
            ]);
            p.area(&dune, Tone::Sand);
            for (i, x) in [-1.3, 0.0, 1.3].into_iter().enumerate() {
                let s = 0.82;
                if i < 2 {
                    line(p, &[(x + 0.82, -1.08), (x + 1.12, -0.84)], FINE, Tone::Ink);
                }
                beast(p, (x, 0.06), s, Beast::Camel, Tone::Dune);
                let cloth = [
                    (x - 0.3, -0.74),
                    (x - 0.04, -1.06),
                    (x + 0.22, -0.74),
                    (x + 0.24, -0.44),
                    (x - 0.32, -0.44),
                ];
                solid(p, &pts(&cloth), [Tone::Roof, Tone::Purple, Tone::Blue][i], x + 0.12, W * 0.8);
                line(p, &[(x - 0.3, -0.54), (x + 0.22, -0.54)], FINE, Tone::Gold);
                if i == 2 {
                    rider(
                        p,
                        (x - 0.04, -0.94),
                        0.72,
                        Tone::Snow,
                        &Hat::Hood(Tone::Snow),
                        [(0.22, -0.2), (0.28, -0.18)],
                    );
                } else {
                    bundle(p, x - 0.04, -1.06, (0.26, 0.12), Tone::Earth);
                }
            }
        }
        // A lonely rider.
        4 => {
            p.part = 0.5;
            ground(p, 0.05, 0.02, 0.95, Tone::Meadow);
            beast(p, (0.0, 0.0), 1.0, Beast::Horse, Tone::Autumn);
            bundle(p, -0.36, -0.95, (0.18, 0.1), Tone::DarkLeaf);
            form(p, &[(-0.24, -0.95), (0.2, -0.95), (0.16, -0.68), (-0.2, -0.68)], Tone::Roof, 0.5);
            line(p, &[(0.34, -1.16), (0.78, -1.1)], FINE, Tone::Ink);
            let cloak = soft(&[(-0.08, -1.36), (-0.34, -1.1), (-0.5, -0.66), (-0.1, -0.84)]);
            solid(p, &cloak, Tone::DarkLeaf, 1.0, W * 0.8);
            rider(
                p,
                (0.0, -0.9),
                1.0,
                Tone::DarkLeaf,
                &Hat::Brim(Tone::DarkEarth),
                [(0.3, -0.22), (0.34, -0.26)],
            );
        }
        // Pilgrims with their staffs.
        5 => {
            p.part = 0.6;
            p.area(&pts(&[(-1.3, -0.02), (1.3, -0.02), (1.4, 0.16), (-1.4, 0.16)]), Tone::Dune);
            for (x, s, coat) in
                [(-0.88, 1.2, Tone::DarkRock), (0.0, 1.35, Tone::Earth), (0.88, 1.25, Tone::Wood)]
            {
                staff(p, x + 0.38 * s, 0.07, 1.08 * s);
                person(p, (x, 0.05), s, coat, &Hat::Hood(coat), [(-0.2, -0.08), (0.28, -0.26)]);
                line(p, &[(x - 0.12 * s, -0.68 * s), (x + 0.16 * s, -0.34 * s)], FINE, Tone::Ink);
                ball(p, x + 0.14 * s, -0.24 * s, (0.09, 0.1), Tone::Sand);
            }
            line(p, &[(0.54, -1.36), (0.62, -1.3)], FINE, Tone::Ink);
            p.shape(&Pen::oval(pos2(0.63, -1.22), vec2(0.06, 0.09)), Tone::Gold, FINE);
        }
        // A sledge behind its dogs.
        6 => {
            p.part = 0.9;
            let snow = soft(&[
                (-1.8, 0.1),
                (-1.0, 0.02),
                (0.2, 0.06),
                (1.6, 0.0),
                (2.4, 0.1),
                (1.6, 0.24),
                (-1.2, 0.24),
            ]);
            p.area(&snow, Tone::Ice);
            line(p, &[(-0.5, -0.32), (0.45, -0.34), (1.75, -0.4)], FINE, Tone::Roof);
            for (x, color) in [(0.62, Tone::DarkRock), (1.78, Tone::Coal)] {
                beast(p, (x, 0.08), 0.68, Beast::Dog, color);
                line(p, &[(x + 0.17, -0.53), (x + 0.12, -0.28)], W, Tone::Roof);
            }
            person(p, (-1.5, -0.02), 1.15, Tone::Blue, &Hat::Hood(Tone::Sand), [(0.2, -0.3), (0.33, -0.28)]);
            bar(p, &[(-1.3, -0.1), (-1.12, -0.68)], 0.05, Tone::Wood);
            bundle(p, -0.78, -0.42, (0.36, 0.17), Tone::Roof);
            bundle(p, -0.86, -0.7, (0.22, 0.11), Tone::Earth);
            bar(p, &[(-1.22, -0.22), (-0.3, -0.22)], 0.05, Tone::Wood);
            for x in [-1.1, -0.5] {
                line(p, &[(x, -0.2), (x, 0.02)], W, Tone::Ink);
            }
            beam(
                p,
                &soft(&[(-1.6, 0.04), (-0.4, 0.04), (-0.14, -0.06), (-0.14, -0.3)]),
                0.05,
                FINE,
                Tone::Wood,
            );
        }
        // A litter and its bearers.
        7 => {
            person(p, (-1.1, 0.0), 1.2, Tone::Earth, &Hat::Hair(Tone::Ink), [(-0.16, -0.2), (0.2, -0.2)]);
            person(p, (1.1, 0.0), 1.2, Tone::Earth, &Hat::Hair(Tone::Ink), [(-0.2, -0.2), (0.16, -0.2)]);
            block(p, -0.6, -0.24, 1.2, 0.95, Tone::Purple);
            p.area(&Pen::block(-0.28, -1.12, 0.56, 0.72), Tone::Ink);
            ball(p, 0.0, -0.84, (0.13, 0.15), Tone::Skin);
            form(p, &[(-0.2, -0.4), (-0.12, -0.68), (0.12, -0.68), (0.2, -0.4)], Tone::Gold, 0.06);
            for s in [-1.0, 1.0] {
                let curtain = soft(&[
                    (s * 0.56, -1.14),
                    (s * 0.04, -1.14),
                    (s * 0.2, -0.84),
                    (s * 0.4, -0.72),
                    (s * 0.34, -0.4),
                    (s * 0.56, -0.4),
                ]);
                p.shape(&curtain, Tone::Roof, FINE);
            }
            form(
                p,
                &[(-0.72, -1.16), (0.72, -1.16), (0.3, -1.46), (0.0, -1.58), (-0.3, -1.46)],
                Tone::Gold,
                0.3,
            );
            ball(p, 0.0, -1.62, (0.08, 0.08), Tone::Roof);
            bar(p, &[(-1.45, -0.46), (1.45, -0.46)], 0.07, Tone::Wood);
        }
        // The home of a tinker, with his pans.
        8 => {
            ground(p, 0.0, 0.02, 1.3, Tone::Meadow);
            block(p, 0.36, -1.58, 0.13, 0.34, Tone::Iron);
            puff(p, 0.3, -2.1, 0.14, Tone::Smoke);
            puff(p, 0.08, -2.32, 0.18, Tone::Smoke);
            form(p, &[(-0.9, -1.42), (0.9, -1.42), (0.74, -0.48), (-0.74, -0.48)], Tone::DarkLeaf, 0.5);
            let roof = soft(&[(-1.1, -1.4), (-0.8, -1.64), (0.0, -1.78), (0.8, -1.64), (1.1, -1.4)]);
            solid(p, &roof, Tone::Roof, 0.56, W);
            line(p, &[(-1.05, -1.4), (1.05, -1.4)], 0.08, Tone::Gold);
            p.shape(&Pen::block(-0.28, -1.2, 0.4, 0.36), Tone::Shallow, W * 0.8);
            for x in [-0.44, 0.13] {
                p.shape(&Pen::block(x, -1.22, 0.15, 0.4), Tone::Gold, FINE);
            }
            line(p, &[(-0.08, -1.2), (-0.08, -0.84)], FINE, Tone::Ink);
            line(p, &[(-0.76, -0.62), (0.76, -0.62)], W, Tone::Gold);
            for (x, r) in [(-0.68, 0.11), (0.5, 0.09), (0.72, 0.12)] {
                line(p, &[(x, -1.3), (x, -1.02)], FINE, Tone::Ink);
                ball(p, x, -0.98 + r * 0.4, (r, r), Tone::Autumn);
            }
            bar(p, &[(0.74, -0.5), (1.35, -0.12)], 0.05, Tone::Wood);
            for i in 0..3 {
                bar(
                    p,
                    &[
                        (-0.86 - i as f32 * 0.11, -0.44 + i as f32 * 0.15),
                        (-1.06 - i as f32 * 0.11, -0.44 + i as f32 * 0.15),
                    ],
                    0.04,
                    Tone::Earth,
                );
            }
            wheel(p, -0.52, -0.38, 0.38, 6, Tone::Gold);
            wheel(p, 0.54, -0.33, 0.33, 6, Tone::Gold);
        }
        // A hot-air balloon.
        9 => {
            p.part = 0.6;
            let side = |k: f32| {
                [
                    (0.0, -2.7),
                    (0.62 * k, -2.54),
                    (0.96 * k, -2.0),
                    (0.84 * k, -1.44),
                    (0.4 * k, -0.98),
                    (0.2 * k, -0.82),
                ]
            };
            let gore = |a: f32, b: f32| -> Vec<_> {
                soft(&side(a)).into_iter().chain(soft(&side(b)).into_iter().rev()).collect()
            };
            for (a, b, color) in [
                (-1.0, -0.62, Tone::Roof),
                (-0.62, -0.2, Tone::Gold),
                (-0.2, 0.24, Tone::Roof),
                (0.24, 0.66, Tone::Gold),
                (0.66, 1.0, Tone::DarkEarth),
            ] {
                p.shape(&gore(a, b), color, FINE);
            }
            p.ring(&gore(-1.0, 1.0), W, Tone::Ink);
            for s in [-1.0, 1.0] {
                line(p, &[(s * 0.19, -0.82), (s * 0.22, -0.36)], FINE, Tone::Ink);
            }
            p.area(&pts(&[(-0.07, -0.62), (0.0, -0.84), (0.07, -0.62)]), Tone::Lava);
            torso(p, (-0.04, -0.14), 0.62, Tone::Blue, &Hat::Hair(Tone::Wood), [(-0.2, -0.3), (0.3, -0.44)]);
            form(p, &[(-0.29, -0.32), (0.29, -0.32), (0.23, 0.04), (-0.23, 0.04)], Tone::Earth, 0.1);
            line(p, &[(-0.26, -0.14), (0.26, -0.14)], FINE, Tone::Ink);
        }
        // Travellers around their fire.
        10 => {
            p.part = 0.8;
            ground(p, 0.0, 0.08, 1.5, Tone::Meadow);
            p.conifer(pos2(-0.62, -0.1), 1.5, Tone::DarkLeaf, false);
            p.conifer(pos2(0.7, -0.1), 1.3, Tone::Pine, false);
            for (s, coat, hat) in
                [(-1.0, Tone::Roof, Hat::Hood(Tone::Roof)), (1.0, Tone::Blue, Hat::Hair(Tone::Autumn))]
            {
                bar(p, &[(s * 1.4, -0.06), (s * 0.78, -0.06)], 0.17, Tone::Wood);
                let leg = [(s * 1.08, -0.22), (s * 0.78, -0.26), (s * 0.74, 0.1), (s * 0.66, 0.1)];
                bar(p, &leg, 0.09, Tone::DarkEarth);
                torso(p, (s * 1.08, -0.16), 1.15, coat, &hat, [(-s * 0.36, -0.2), (-s * 0.4, -0.28)]);
            }
            for s in [-1.0, 1.0] {
                bar(p, &[(s * 0.42, 0.14), (-s * 0.04, -1.08)], 0.04, Tone::Wood);
            }
            line(p, &[(0.0, -1.0), (0.0, -0.78)], FINE, Tone::Ink);
            fire(p, 0.0, 0.1, 0.62);
            let pot = soft(&[(-0.2, -0.82), (-0.22, -0.62), (0.0, -0.5), (0.22, -0.62), (0.2, -0.82)]);
            solid(p, &pot, Tone::Iron, 0.06, W * 0.8);
        }
        // A backpack, a hat and a staff.
        11 => {
            p.part = 0.4;
            bar(p, &[(0.95, 0.04), (0.72, -2.2)], 0.08, Tone::Wood);
            line(p, &[(0.66, -1.9), (0.86, -1.92)], W, Tone::Sand);
            let bag = rounded(
                &[(-0.68, 0.0), (-0.74, -1.25), (-0.4, -1.55), (0.4, -1.55), (0.74, -1.25), (0.68, 0.0)],
                0.22,
            );
            solid(p, &bag, Tone::Earth, 0.38, W);
            for x in [-0.88, 0.62] {
                let pocket = rounded(&[(x, -0.08), (x, -0.62), (x + 0.26, -0.62), (x + 0.26, -0.08)], 0.09);
                solid(p, &pocket, Tone::Earth, x + 0.16, W);
            }
            let flap = rounded(
                &[(-0.76, -1.2), (-0.42, -1.6), (0.42, -1.6), (0.76, -1.2), (0.6, -0.8), (-0.6, -0.8)],
                0.16,
            );
            solid(p, &flap, Tone::DarkLeaf, 0.38, W);
            p.shape(
                &rounded(&[(-0.42, -0.1), (-0.42, -0.56), (0.42, -0.56), (0.42, -0.1)], 0.1),
                Tone::Sand,
                W,
            );
            for x in [-0.32, 0.32] {
                line(p, &[(x, -1.52), (x, -0.62)], 0.1, Tone::Ink);
                p.shape(&Pen::block(x - 0.08, -0.84, 0.16, 0.15), Tone::Gold, FINE);
            }
            bar(p, &[(-0.72, -1.7), (0.72, -1.7)], 0.24, Tone::Roof);
            for x in [-0.34, 0.34] {
                line(p, &[(x, -1.88), (x, -1.52)], W, Tone::Ink);
            }
            p.ring(&Pen::oval(pos2(-0.72, -1.7), Vec2::splat(0.06)), FINE, Tone::Ink);
        }
        // A pedlar and his donkey.
        12 => {
            p.part = 0.6;
            ground(p, 0.0, 0.02, 1.35, Tone::Sand);
            beast(p, (-0.42, 0.0), 0.95, Beast::Donkey, Tone::DarkRock);
            line(p, &[(0.32, -1.04), (0.76, -0.64)], FINE, Tone::Ink);
            bundle(p, -0.5, -1.02, (0.38, 0.15), Tone::Roof);
            bundle(p, -0.5, -1.28, (0.26, 0.12), Tone::Blue);
            form(p, &[(-0.82, -0.84), (-0.2, -0.84), (-0.26, -0.4), (-0.76, -0.4)], Tone::Sand, -0.4);
            for y in [-0.7, -0.55] {
                line(p, &[(-0.8, y), (-0.23, y)], FINE, Tone::Wood);
            }
            line(p, &[(-0.16, -0.95), (-0.12, -0.72)], FINE, Tone::Ink);
            ball(p, -0.1, -0.64, (0.1, 0.11), Tone::Autumn);
            person(
                p,
                (0.98, 0.02),
                1.28,
                Tone::Purple,
                &Hat::Brim(Tone::Gold),
                [(-0.18, -0.24), (0.3, -0.24)],
            );
            staff(p, 1.38, 0.05, 1.3);
        }
        // A lion in the wagon of a circus.
        13 => {
            p.part = 0.65;
            block(p, -1.15, -0.4, 2.3, 1.2, Tone::Lava);
            p.area(&Pen::block(-0.92, -1.42, 1.84, 0.82), Tone::Ink);
            bar(p, &[(-0.64, -0.82), (-0.86, -1.06), (-0.76, -1.2)], 0.03, Tone::Gold);
            p.shape(
                &rounded(&[(-0.68, -0.62), (-0.66, -0.98), (0.3, -1.06), (0.36, -0.62)], 0.16),
                Tone::Gold,
                FINE,
            );
            let mane = p.blob(pos2(0.36, -1.02), Vec2::splat(0.32), 0.14, 24);
            p.shape(&mane, Tone::Autumn, FINE);
            p.area(&Pen::oval(pos2(0.38, -1.02), vec2(0.17, 0.18)), Tone::Gold);
            for x in [0.31, 0.45] {
                dot(p, x, -1.07, 0.025, Tone::Ink);
            }
            p.area(&pts(&[(0.33, -1.0), (0.43, -1.0), (0.38, -0.94)]), Tone::Ink);
            for i in 0..8 {
                let x = -0.84 + i as f32 * 0.24;
                line(p, &[(x, -1.42), (x, -0.6)], W * 0.7, Tone::Wall);
            }
            p.ring(&Pen::block(-0.92, -1.42, 1.84, 0.82), 0.07, Tone::Gold);
            let crown = soft(&[
                (-1.3, -1.58),
                (-0.9, -1.7),
                (-0.5, -1.72),
                (0.0, -2.0),
                (0.5, -1.72),
                (0.9, -1.7),
                (1.3, -1.58),
            ]);
            solid(p, &crown, Tone::Gold, 0.5, W);
            sparkle(p, 0.0, -1.76, 0.12, Tone::Lava);
            flag(p, 0.0, -1.95, 0.46, Tone::Blue);
            bar(p, &[(1.15, -0.44), (1.5, -0.2)], 0.05, Tone::Wood);
            for x in [-0.66, 0.66] {
                wheel(p, x, -0.36, 0.36, 6, Tone::Gold);
            }
        }
        // A messenger in gallop, the letter in his hand.
        14 => {
            p.part = 0.6;
            for (x, y, r) in [(-1.3, -0.08, 0.13), (-1.02, -0.02, 0.1), (-1.52, -0.02, 0.09)] {
                puff(p, x, y, r, Tone::Sand);
            }
            beast(p, (0.0, -0.06), 1.0, Beast::Runner, Tone::Rock);
            let cape = soft(&[
                (-0.02, -1.46),
                (-0.42, -1.5),
                (-0.74, -1.34),
                (-1.12, -1.42),
                (-0.86, -1.1),
                (-0.5, -1.04),
                (-0.1, -1.0),
            ]);
            solid(p, &cape, Tone::Lava, 1.0, W);
            form(p, &[(-0.24, -1.0), (0.2, -1.0), (0.16, -0.74), (-0.2, -0.74)], Tone::Blue, 1.0);
            line(p, &[(0.3, -1.2), (0.76, -1.2)], FINE, Tone::Ink);
            rider(p, (0.02, -0.96), 1.0, Tone::Blue, &Hat::Hair(Tone::Wood), [(0.3, -0.24), (0.38, -0.66)]);
            p.shape(&pts(&[(0.28, -1.78), (0.62, -1.84), (0.65, -1.62), (0.31, -1.56)]), Tone::Snow, W * 0.8);
            line(p, &[(0.29, -1.77), (0.48, -1.68), (0.61, -1.82)], FINE, Tone::Ink);
            dot(p, 0.48, -1.67, 0.045, Tone::Lava);
        }
        // A family that had to leave, with all they have on a handcart.
        _ => {
            p.part = 0.8;
            p.area(&pts(&[(-1.6, -0.02), (1.6, -0.02), (1.7, 0.14), (-1.7, 0.14)]), Tone::Dune);
            person(p, (-1.38, 0.04), 1.2, Tone::Purple, &Hat::Hood(Tone::Roof), [(0.2, -0.28), (0.04, -0.2)]);
            ball(p, -1.22, -0.68, (0.13, 0.11), Tone::Wall);
            person(
                p,
                (1.3, 0.04),
                1.25,
                Tone::DarkEarth,
                &Hat::Brim(Tone::Coal),
                [(-0.24, -0.1), (0.14, -0.04)],
            );
            bar(p, &[(0.2, -0.5), (1.08, -0.5)], 0.05, Tone::Wood);
            block(p, -0.72, -0.62, 0.5, 0.42, Tone::Wood);
            bundle(p, 0.02, -0.76, (0.28, 0.16), Tone::Blue);
            bundle(p, -0.32, -1.16, (0.34, 0.14), Tone::Wall);
            for s in [0.0, 0.26] {
                line(p, &[(0.0 + s, -0.92), (0.05 + s, -1.3)], W, Tone::Wood);
            }
            line(p, &[(0.02, -1.24), (0.3, -1.24)], W, Tone::Wood);
            line(p, &[(-0.02, -1.0), (0.3, -1.0)], W, Tone::Wood);
            form(p, &[(-0.86, -0.64), (0.38, -0.64), (0.3, -0.4), (-0.76, -0.4)], Tone::Earth, 0.1);
            wheel(p, -0.25, -0.3, 0.34, 5, Tone::Wood);
            person(
                p,
                (0.74, 0.1),
                0.76,
                Tone::DarkLeaf,
                &Hat::Hair(Tone::Wood),
                [(-0.24, -0.1), (0.28, -0.3)],
            );
        }
    }
    pen.done()
}
