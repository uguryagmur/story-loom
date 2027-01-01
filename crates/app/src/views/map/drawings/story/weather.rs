//! What the sky does.

use super::magic_props::*;
use super::pen::{Art, Pen};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// A calm face as on old maps.
fn face(p: &mut Pen, at: Place) {
    for s in [-1.0, 1.0] {
        p.line(&at.soft(&[(s * 0.14, -0.24), (s * 0.3, -0.32), (s * 0.46, -0.22)]), 0.035, Tone::Ink);
        p.area(
            &at.closed(&[(s * 0.17, -0.08), (s * 0.3, -0.16), (s * 0.43, -0.08), (s * 0.3, -0.02)]),
            Tone::Ink,
        );
        p.area(&Pen::oval(at.to(s * 0.44, 0.2), Vec2::splat(0.075)), Tone::Autumn);
    }
    p.line(&at.way(&[(0.02, -0.1), (0.07, 0.14), (-0.04, 0.16)]), 0.035, Tone::Ink);
    p.line(&at.soft(&[(-0.24, 0.32), (0.0, 0.42), (0.24, 0.32)]), 0.045, Tone::Ink);
}

fn flake(p: &mut Pen, at: Pos2, r: f32, w: f32) {
    for i in 0..6 {
        let a = i as f32 * TAU / 6.0;
        p.line(&[at, hand(at, r, a)], w, Tone::Deep);
        let fork = hand(at, r * 0.55, a);
        p.line(&[hand(fork, r * 0.34, a - 0.8), fork, hand(fork, r * 0.34, a + 0.8)], w * 0.8, Tone::Deep);
    }
}

fn drop(p: &mut Pen, x: f32, y: f32, size: f32) {
    let right = soft(&[(0.0, -1.0), (0.2, -0.5), (0.3, -0.2), (0.18, 0.06), (0.0, 0.12)]);
    p.shape(&place(x, y, size, 0.25).all(&both(O, &right)), Tone::Deep, 0.03);
}

/// Wind: a line that runs to the right and rolls in at its end.
fn gust(p: &mut Pen, from: Pos2, long: f32, size: f32, width: f32, color: Tone) {
    let side = size.signum();
    let end = from + vec2(long, 0.0);
    let way: Vec<_> = (0..8)
        .map(|i| i as f32 / 8.0)
        .map(|t| from + vec2(long * t, (t * PI).sin() * size * 0.5))
        .chain(curl(end, size.abs(), if side > 0.0 { 0.0 } else { PI }, -side))
        .collect();
    p.line(&way, width, color);
}

/// The outline of a moon that is not full.
fn crescent(at: Pos2, r: f32) -> Vec<Pos2> {
    let mut edge = arc(at, Vec2::splat(r), 0.45, 0.45 - 1.45 * PI);
    let (a, b) = (edge[0], edge[24]);
    let middle = a + (b - a) * 0.5;
    let out = (b - a).normalized().rot90() * r * 0.62;
    edge.extend((1..14).map(|i| i as f32 / 14.0).map(|t| {
        let side = (b - a) * 0.5 * (t * PI).cos();
        middle + side - out * (t * PI).sin() * if out.x > 0.0 { 1.0 } else { -1.0 }
    }));
    edge
}

pub fn weather(n: usize) -> Art {
    let mut pen = Pen::new(213, n);
    let p = &mut pen;
    match n {
        0 => {
            // The sun with its face.
            for i in 0..16 {
                let a = i as f32 * TAU / 16.0;
                let (side, far) = if i % 2 == 0 { (0.16, 1.08) } else { (0.13, 0.9) };
                let ray = [
                    hand(O, 0.58, a - side),
                    hand(O, 0.76, a - side * 0.4),
                    hand(O, far, a),
                    hand(O, 0.74, a + side * 0.5),
                    hand(O, 0.58, a + side),
                ];
                p.shape(&ray, if i % 2 == 0 { Tone::Gold } else { Tone::Autumn }, 0.035);
            }
            disc(p, O, 0.62, Tone::Gold, 0.05);
            face(p, place(0.0, 0.0, 0.92, 0.0));
        }
        1 => {
            // The moon and two stars.
            let edge = crescent(O, 1.0);
            p.under(&edge, Tone::Sand);
            p.ring(&edge, 0.055, Tone::Ink);
            for (x, y, r) in [(-0.62, 0.2, 0.13), (-0.48, -0.5, 0.1), (-0.2, 0.72, 0.09)] {
                p.ring(&Pen::oval(pos2(x, y), Vec2::splat(r)), 0.03, Tone::Dune);
            }
            for (x, y, r) in [(0.42, -0.34, 0.27), (0.72, 0.16, 0.16)] {
                p.shape(&star(pos2(x, y), r, 0.42, 5), Tone::Gold, 0.035);
            }
        }
        2 => {
            // Fair clouds.
            cloud(p, pos2(0.6, -0.5), 0.56, Tone::Smoke, 0.045);
            cloud(p, pos2(-0.28, 0.0), 0.92, Tone::Snow, 0.05);
            cloud(p, pos2(0.72, 0.28), 0.48, Tone::Snow, 0.045);
        }
        3 => {
            // Rain.
            for (x, y) in [
                (-0.62, 0.42),
                (-0.2, 0.42),
                (0.22, 0.42),
                (0.64, 0.42),
                (-0.46, 0.84),
                (-0.04, 0.84),
                (0.38, 0.84),
            ] {
                drop(p, x, y, 0.28);
            }
            cloud(p, O, 1.0, Tone::Smoke, 0.05);
        }
        4 => {
            // A thunderstorm.
            for (x, high) in [(-0.72, 0.5), (-0.48, 0.34), (0.5, 0.36), (0.74, 0.52)] {
                p.line(&[pos2(x, 0.1), pos2(x - high * 0.3, 0.1 + high)], 0.05, Tone::Deep);
            }
            bolt(p, place(-0.06, -0.12, 1.1, 0.0), 0.045);
            cloud(p, pos2(0.3, -0.18), 0.86, Tone::Coal, 0.05);
            cloud(p, pos2(-0.28, 0.0), 0.8, Tone::Iron, 0.05);
        }
        5 => {
            // Snow falls.
            for (x, y, r) in [
                (-0.6, 0.36, 0.22),
                (0.02, 0.44, 0.26),
                (0.62, 0.34, 0.22),
                (-0.32, 0.86, 0.2),
                (0.36, 0.9, 0.2),
            ] {
                flake(p, pos2(x, y), r, 0.05);
            }
            cloud(p, O, 0.98, Tone::Snow, 0.05);
        }
        6 => {
            // Fog between the trees.
            for (x, y, size) in [
                (-0.3, -0.25, 1.05),
                (0.42, -0.25, 1.15),
                (-0.8, 0.0, 1.05),
                (0.08, 0.1, 1.2),
                (0.84, 0.05, 1.05),
            ] {
                p.conifer(pos2(x, y), size, Tone::DarkLeaf, false);
            }
            for (x, y, long, color) in [
                (-0.3, -0.32, 0.72, Tone::Foam),
                (0.42, -0.14, 0.72, Tone::Smoke),
                (-0.2, 0.03, 0.94, Tone::Foam),
                (0.14, 0.2, 0.96, Tone::Smoke),
            ] {
                let top =
                    [(x - long, y), (x - long * 0.5, y - 0.1), (x + long * 0.2, y - 0.07), (x + long, y)];
                let low =
                    [(x + long, y), (x + long * 0.4, y + 0.1), (x - long * 0.3, y + 0.06), (x - long, y)];
                let bank = [soft(&top), soft(&low)].concat();
                p.under(&bank, color);
                p.ring(&bank, 0.022, Tone::Soft);
            }
        }
        7 => {
            // The wind with its cheeks full, as on old maps.
            let hair = [
                (-0.85, -0.05, 0.3),
                (-0.78, -0.48, 0.32),
                (-0.45, -0.72, 0.3),
                (-0.08, -0.72, 0.26),
                (-0.72, 0.36, 0.3),
                (-0.4, 0.58, 0.26),
                (-0.4, 0.0, 0.5),
            ];
            let middle = pos2(-0.45, 0.0);
            ball(p, middle, &puff(middle, &hair), Tone::Snow, 0.045);
            let side = [
                (-0.5, -0.42),
                (-0.2, -0.56),
                (0.08, -0.48),
                (0.16, -0.26),
                (0.36, -0.08),
                (0.18, 0.02),
                (0.3, 0.12),
                (0.28, 0.26),
                (0.12, 0.42),
                (-0.2, 0.5),
                (-0.5, 0.36),
                (-0.62, 0.0),
            ];
            p.shape(&place(0.0, 0.0, 1.0, 0.0).closed(&side), Tone::Skin, 0.045);
            p.area(&Pen::oval(pos2(-0.1, 0.18), vec2(0.2, 0.17)), Tone::Autumn);
            p.line(&soft(&[(-0.3, 0.24), (-0.2, 0.38), (0.02, 0.36)]), 0.035, Tone::Ink);
            p.area(&Pen::oval(pos2(0.29, 0.19), vec2(0.045, 0.06)), Tone::Ink);
            p.line(&soft(&[(-0.14, -0.16), (-0.02, -0.1), (0.1, -0.16)]), 0.045, Tone::Ink);
            p.line(&soft(&[(-0.16, -0.32), (0.0, -0.38), (0.13, -0.3)]), 0.045, Tone::Ink);
            p.line(&curl(pos2(-0.5, -0.5), 0.16, -1.2, 1.0), 0.035, Tone::Ink);
            p.line(&curl(pos2(-0.66, 0.3), 0.15, -1.6, 1.0), 0.035, Tone::Ink);
            gust(p, pos2(0.44, 0.08), 0.62, 0.17, 0.055, Tone::Deep);
            gust(p, pos2(0.46, 0.2), 0.9, 0.13, 0.055, Tone::Deep);
            gust(p, pos2(0.44, 0.32), 0.56, -0.17, 0.055, Tone::Deep);
        }
        8 => {
            // A tornado.
            let turns = [
                (0.0, 0.74),
                (0.06, 0.6),
                (0.0, 0.46),
                (-0.1, 0.34),
                (-0.04, 0.24),
                (0.08, 0.16),
                (0.06, 0.1),
                (0.0, 0.05),
            ];
            let at = |i: usize| pos2(turns[i].0, -1.2 + i as f32 * 0.24);
            let right: Vec<_> = (0..8).map(|i| (at(i).x + turns[i].1, at(i).y)).collect();
            let left: Vec<_> = (0..8).rev().map(|i| (at(i).x - turns[i].1, at(i).y)).collect();
            let inner: Vec<_> = (0..8).rev().map(|i| (at(i).x + turns[i].1 * 0.35, at(i).y)).collect();
            p.under(&[soft(&right), soft(&left)].concat(), Tone::Smoke);
            p.under(&[soft(&right), soft(&inner)].concat(), Tone::DarkRock);
            p.ring(&[soft(&right), soft(&left)].concat(), 0.045, Tone::Ink);
            for (i, turn) in turns.iter().enumerate().take(7).skip(1) {
                p.line(&arc(at(i), vec2(turn.1, 0.09), FRAC_PI_2, PI * 1.35), 0.035, Tone::Ink);
            }
            let dust = [
                (-0.44, 0.52, 0.16),
                (-0.18, 0.46, 0.18),
                (0.14, 0.46, 0.2),
                (0.44, 0.52, 0.16),
                (0.0, 0.56, 0.3),
            ];
            ball(p, pos2(0.0, 0.54), &puff(pos2(0.0, 0.54), &dust), Tone::Sand, 0.04);
            cloud(p, pos2(0.0, -1.1), 0.98, Tone::Iron, 0.05);
            for (x, y, lean) in [(0.5, -0.1, 0.5), (-0.56, -0.2, -0.3), (0.42, 0.22, 1.0)] {
                p.shape(
                    &place(x, y, 0.1, lean).way(&[(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)]),
                    Tone::Wood,
                    0.03,
                );
            }
        }
        9 => {
            // A rainbow.
            let colors = [Tone::Lava, Tone::Autumn, Tone::Gold, Tone::Leaf, Tone::Deep, Tone::Purple];
            let bow = |r: f32| arc(O, Vec2::splat(r), -FRAC_PI_2, FRAC_PI_2);
            for (i, color) in colors.into_iter().enumerate() {
                let r = 1.0 - i as f32 * 0.085;
                p.area(&[bow(r), bow(r - 0.09).into_iter().rev().collect()].concat(), color);
            }
            p.line(&bow(1.0), 0.045, Tone::Ink);
            p.line(&bow(0.49), 0.045, Tone::Ink);
            cloud(p, pos2(-0.74, 0.14), 0.44, Tone::Snow, 0.045);
            cloud(p, pos2(0.74, 0.14), 0.44, Tone::Snow, 0.045);
        }
        10 => {
            // A picture of stars: the bear.
            let bear = way(&[
                (-1.1, -0.4),
                (-0.68, -0.56),
                (-0.34, -0.3),
                (0.1, -0.14),
                (0.2, 0.34),
                (0.86, 0.3),
                (0.98, -0.28),
            ]);
            p.line(&bear, 0.035, Tone::Deep);
            p.line(&[bear[6], bear[3]], 0.035, Tone::Deep);
            for (i, at) in bear.iter().enumerate() {
                p.shape(&star(*at, if i % 3 == 0 { 0.2 } else { 0.16 }, 0.42, 5), Tone::Gold, 0.03);
            }
            for (x, y) in [(-0.9, 0.2), (-0.3, 0.3), (0.5, -0.6), (0.5, 0.08), (-0.2, -0.76), (0.9, 0.66)] {
                p.area(&star(pos2(x, y), 0.07, 0.35, 4), Tone::Deep);
            }
        }
        11 => {
            // A comet.
            let head = pos2(-0.66, 0.5);
            let tail = |tips: &[(f32, f32)], r: f32| -> Vec<Pos2> {
                let round = arc(head, Vec2::splat(r), 0.75 + FRAC_PI_2, 0.75 + PI * 1.5);
                [round, way(tips)].concat()
            };
            p.shape(
                &tail(
                    &[(0.3, -0.72), (0.14, -0.3), (1.1, -0.95), (0.42, -0.08), (0.95, -0.2), (0.2, 0.22)],
                    0.4,
                ),
                Tone::Ice,
                0.045,
            );
            p.area(
                &tail(&[(0.0, -0.3), (0.0, -0.08), (0.66, -0.6), (0.1, 0.08), (0.3, 0.02)], 0.32),
                Tone::Sea,
            );
            p.shape(&star(head, 0.36, 0.55, 8), Tone::Gold, 0.04);
            dot(p, head, 0.14, Tone::Snow);
            for (x, y, r) in [(-0.7, -0.55, 0.15), (0.72, 0.5, 0.17), (-0.2, -0.85, 0.1)] {
                spark(p, x, y, r);
            }
        }
        12 => {
            // The sun behind the moon.
            for i in 0..12 {
                let a = i as f32 * TAU / 12.0;
                let far = if i % 2 == 0 { 1.1 } else { 0.94 };
                p.shape(
                    &[hand(O, 0.7, a - 0.17), hand(O, far, a), hand(O, 0.7, a + 0.17)],
                    Tone::Gold,
                    0.035,
                );
            }
            disc(p, O, 0.74, Tone::Gold, 0.045);
            disc(p, pos2(0.06, 0.02), 0.6, Tone::Coal, 0.045);
            for (x, y, r) in [(-0.2, -0.14, 0.12), (0.0, 0.26, 0.09), (0.12, -0.26, 0.07)] {
                p.ring(&Pen::oval(pos2(x, y), Vec2::splat(r)), 0.03, Tone::Ink);
            }
            p.area(&star(pos2(-0.44, -0.44), 0.26, 0.25, 4), Tone::Snow);
        }
        13 => {
            // A blizzard bends the trees.
            let ground = [
                soft(&[(-1.1, 0.2), (-0.5, 0.02), (0.1, 0.1), (0.6, -0.04), (1.1, 0.18)]),
                way(&[(0.0, 0.3)]),
            ]
            .concat();
            for (x, y, size) in [(-0.62, 0.1, 1.0), (0.02, 0.14, 1.25), (0.62, 0.06, 0.9)] {
                let at = place(x, y, size, 0.3);
                p.line(&[at.to(0.0, 0.0), at.to(0.0, -0.3)], 0.08, Tone::Wood);
                let right = [
                    (0.0, -1.0),
                    (0.2, -0.66),
                    (0.12, -0.64),
                    (0.3, -0.4),
                    (0.18, -0.38),
                    (0.36, -0.14),
                    (0.0, -0.08),
                ];
                let edge = at.all(&both(O, &way(&right)));
                p.under(&edge, Tone::DarkLeaf);
                p.under(&at.way(&[(0.0, -1.0), (-0.2, -0.66), (0.02, -0.72)]), Tone::Snow);
                p.under(&at.way(&[(-0.14, -0.62), (-0.3, -0.4), (0.0, -0.48)]), Tone::Snow);
                p.under(&at.way(&[(-0.19, -0.37), (-0.36, -0.14), (0.04, -0.22)]), Tone::Snow);
                p.ring(&edge, 0.04, Tone::Ink);
            }
            p.shape(&ground, Tone::Snow, 0.045);
            for (x, y, long, size) in [
                (-1.15, -0.9, 0.9, 0.15),
                (-1.2, -0.56, 1.7, 0.16),
                (-1.1, -0.2, 1.3, -0.14),
                (0.3, -1.05, 0.55, 0.14),
            ] {
                gust(p, pos2(x, y), long, size, 0.055, Tone::Deep);
            }
            for (x, y) in [
                (-0.7, -1.12),
                (0.86, -0.28),
                (-0.96, -0.38),
                (0.06, -1.2),
                (1.0, -0.72),
                (-0.28, -0.72),
                (-0.34, -0.3),
            ] {
                p.shape(&Pen::oval(pos2(x, y), Vec2::splat(0.055)), Tone::Snow, 0.022);
            }
        }
        14 => {
            // A wall of sand comes over the dunes.
            p.palm(pos2(0.84, 0.08), 0.85, 0.34);
            let middle = pos2(-0.4, -0.3);
            let far = [
                (-0.9, -0.86, 0.3),
                (-0.5, -1.06, 0.32),
                (-0.06, -1.1, 0.28),
                (0.24, -0.9, 0.22),
                (-0.3, -0.5, 0.6),
            ];
            ball(p, middle, &puff(middle, &far), Tone::Sand, 0.045);
            let near = [
                (-1.0, -0.2, 0.28),
                (-0.92, -0.56, 0.28),
                (-0.5, -0.68, 0.3),
                (-0.06, -0.76, 0.28),
                (0.22, -0.56, 0.24),
                (0.26, -0.2, 0.24),
                (-0.4, -0.2, 0.5),
            ];
            ball(p, middle, &puff(middle, &near), Tone::Dune, 0.045);
            for (x, y, long, size) in [
                (-0.98, -0.5, 0.62, 0.13),
                (-0.8, -0.22, 1.5, 0.14),
                (-0.3, -0.72, 0.9, 0.13),
                (-0.66, -0.04, 0.6, 0.1),
            ] {
                gust(p, pos2(x, y), long, size, 0.045, Tone::DarkEarth);
            }
            let dune = [
                soft(&[(-1.25, 0.24), (-0.7, -0.08), (-0.1, 0.1), (0.5, -0.04), (1.25, 0.24)]),
                way(&[(0.0, 0.32)]),
            ]
            .concat();
            p.under(&dune, Tone::Sand);
            p.under(
                &[soft(&[(0.5, -0.04), (1.25, 0.24)]), way(&[(0.3, 0.28), (0.62, 0.16)])].concat(),
                Tone::Dune,
            );
            p.ring(&dune, 0.045, Tone::Ink);
        }
        _ => {
            // Night over a sleeping house.
            let sky = [
                (-0.7, -0.5, 0.42),
                (-0.36, -0.94, 0.42),
                (0.24, -1.02, 0.44),
                (0.72, -0.6, 0.42),
                (0.0, -0.5, 0.6),
                (-0.8, -0.2, 0.3),
                (0.8, -0.2, 0.3),
            ];
            let edge: Vec<_> =
                puff(pos2(0.0, -0.5), &sky).into_iter().map(|q| pos2(q.x, q.y.min(0.05))).collect();
            p.shape(&edge, Tone::Blue, 0.05);
            p.shape(&place(-0.42, -0.84, 1.0, 0.0).all(&crescent(O, 0.3)), Tone::Sand, 0.03);
            for (x, y, r) in [(0.3, -1.12, 0.14), (0.72, -0.68, 0.12), (0.1, -0.66, 0.1), (-0.86, -0.42, 0.1)]
            {
                p.area(&star(pos2(x, y), r, 0.35, 4), Tone::Gold);
            }
            for (x, y) in
                [(0.0, -1.24), (0.5, -0.86), (-0.02, -0.92), (0.94, -0.46), (-0.34, -0.44), (0.42, -0.5)]
            {
                dot(p, pos2(x, y), 0.028, Tone::Snow);
            }
            let hill = [
                soft(&[(-1.2, 0.2), (-0.6, -0.14), (0.0, -0.1), (0.5, -0.2), (1.2, 0.2)]),
                way(&[(0.0, 0.26)]),
            ]
            .concat();
            p.shape(&hill, Tone::DarkLeaf, 0.045);
            p.house(pos2(0.22, 0.0), 0.44, Tone::Roof);
            for x in [0.28, 0.535] {
                p.area(&Pen::block(x, -0.16, 0.065, 0.075), Tone::Gold);
            }
            p.conifer(pos2(-0.5, 0.04), 0.5, Tone::Pine, false);
            p.conifer(pos2(-0.28, 0.08), 0.4, Tone::Pine, false);
        }
    }
    pen.part = [0.8, 0.6, 0.9, 0.7, 0.8, 0.7, 1.0, 0.9, 0.8, 0.9, 0.9, 0.7, 0.7, 1.0, 1.0, 1.0][n.min(15)];
    pen.done()
}
