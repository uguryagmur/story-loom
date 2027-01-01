//! Ornaments of maps, and the tools of those who draw them or find their way by them.

use super::magic_props::*;
use super::pen::{Art, Pen};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const LIGHT: [Tone; 2] = [Tone::Snow, Tone::DarkRock];
const GOLD: [Tone; 2] = [Tone::Sand, Tone::Gold];

/// Small lines around a circle.
fn ticks(p: &mut Pen, at: Pos2, [from, to]: [f32; 2], count: usize, w: f32) {
    for i in 0..count {
        let a = i as f32 * TAU / count as f32;
        p.line(&[hand(at, from, a), hand(at, to, a)], w, Tone::Ink);
    }
}
/// A needle that turns around a point, its north red.
fn needle(p: &mut Pen, at: Pos2, r: f32, a: f32) {
    for (a, color) in [(a + PI, Tone::Snow), (a, Tone::Lava)] {
        p.shape(
            &[hand(at, r * 0.16, a - FRAC_PI_2), hand(at, r, a), hand(at, r * 0.16, a + FRAC_PI_2)],
            color,
            0.03,
        );
    }
    disc(p, at, r * 0.13, Tone::Gold, 0.025);
}
/// A pair of dividers: how far its legs are from each other, and how high it is.
fn dividers(p: &mut Pen, foot: Pos2, half: f32, high: f32) {
    let top = foot - vec2(0.0, high);
    for s in [-1.0, 1.0] {
        let leg = |t: f32, side: f32| top + vec2(s * half * t + side, high * t);
        p.shape(
            &[leg(0.0, -0.09), leg(0.62, -0.06), leg(0.62, 0.06), leg(0.0, 0.09)],
            if s < 0.0 { Tone::Gold } else { Tone::Autumn },
            0.035,
        );
        p.shape(&[leg(0.6, -0.055), leg(1.0, 0.0), leg(0.6, 0.055)], Tone::Iron, 0.03);
    }
    disc(p, top, 0.17, Tone::Gold, 0.04);
    dot(p, top, 0.05, Tone::Ink);
    rope(p, &[top - vec2(0.0, 0.18), top - vec2(0.0, 0.3)], 0.07, 0.03, Tone::Gold);
}
/// A bar whose parts are dark and light in turn.
fn scale(p: &mut Pen, x: f32, y: f32, wide: f32, high: f32, parts: usize) {
    let part = wide / parts as f32;
    for i in 0..parts {
        for k in 0..2 {
            let color = if (i + k) % 2 == 0 { Tone::Ink } else { Tone::Snow };
            p.area(&Pen::block(x + i as f32 * part, y + k as f32 * high / 2.0, part, high / 2.0), color);
        }
    }
    p.ring(&Pen::block(x, y, wide, high), 0.03, Tone::Ink);
}

pub fn compass(n: usize) -> Art {
    let mut pen = Pen::new(215, n);
    let p = &mut pen;
    match n {
        0 => {
            // A great rose with sixteen tips.
            disc(p, O, 0.78, Tone::Deep, 0.04);
            p.shape(&Pen::oval(O, Vec2::splat(0.64)), Tone::Wall, 0.03);
            rose(p, O, [0.64, 0.2], 8, PI / 8.0, [Tone::Ice, Tone::Sea], 0.018);
            rose(p, O, [0.84, 0.2], 4, PI / 4.0, GOLD, 0.02);
            rose(p, O, [1.08, 0.2], 4, 0.0, [Tone::Snow, Tone::Roof], 0.024);
            disc(p, O, 0.1, Tone::Gold, 0.025);
        }
        1 => {
            // A light rose whose north is a lily.
            p.ring(&arc(O, Vec2::splat(0.62), 0.0, TAU)[..24], 0.035, Tone::Ink);
            p.ring(&arc(O, Vec2::splat(0.54), 0.0, TAU)[..24], 0.018, Tone::Ink);
            rose(p, O, [0.52, 0.13], 4, PI / 4.0, [Tone::Sand, Tone::Dune], 0.022);
            rose(p, O, [0.86, 0.15], 4, 0.0, LIGHT, 0.026);
            lily(p, place(0.0, -0.9, 0.44, 0.0), Tone::Deep, 0.028);
            for a in [1.0, 2.0, 3.0] {
                dot(p, hand(O, 0.95, a * FRAC_PI_2), 0.045, Tone::Ink);
            }
        }
        2 => {
            // A plain scale.
            scale(p, -1.0, -0.06, 2.0, 0.16, 8);
            for i in 0..=4 {
                let x = -1.0 + i as f32 * 0.5;
                p.line(&way(&[(x, -0.06), (x, -0.2)]), 0.03, Tone::Ink);
                if i % 2 == 0 {
                    p.shape(
                        &place(x, -0.26, 0.07, 0.0).way(&[(0.0, -1.0), (0.8, 0.0), (0.0, 1.0), (-0.8, 0.0)]),
                        Tone::Roof,
                        0.02,
                    );
                }
            }
        }
        3 => {
            // A scale on a ribbon, measured with dividers.
            for s in [-1.0, 1.0] {
                p.shape(
                    &way(&[
                        (s * 0.7, 0.0),
                        (s * 1.16, 0.0),
                        (s * 1.02, 0.2),
                        (s * 1.16, 0.4),
                        (s * 0.7, 0.4),
                    ]),
                    Tone::Roof,
                    0.035,
                );
                p.shape(&way(&[(s * 0.9, 0.28), (s * 0.72, 0.4), (s * 0.72, 0.26)]), Tone::DarkEarth, 0.025);
            }
            p.shape(&Pen::block(-0.9, -0.16, 1.8, 0.44), Tone::Wall, 0.04);
            scale(p, -0.75, 0.02, 1.5, 0.14, 6);
            dividers(p, pos2(0.0, 0.02), 0.5, 1.0);
        }
        4 => {
            // An ornament for the corner of a map.
            for (by, width) in [(0.0, 0.06), (0.13, 0.03)] {
                p.line(&way(&[(by, 2.0), (by, by), (2.0, by)]), width, Tone::Ink);
            }
            let stem = soft(&[(0.3, 0.3), (0.62, 0.5), (0.96, 0.4), (1.24, 0.3)]);
            let grow = |flip: bool| -> Vec<Vec<Pos2>> {
                let lines = [
                    [stem.clone(), curl(pos2(1.24, 0.3), 0.2, 2.6, 1.0)].concat(),
                    curl(pos2(0.72, 0.5), 0.2, 2.5, 1.0),
                    soft(&[(1.2, 0.3), (1.5, 0.26), (1.86, 0.3)]),
                ];
                lines.map(|l| if flip { l.iter().map(|q| pos2(q.y, q.x)).collect() } else { l }).to_vec()
            };
            for flip in [false, true] {
                grow(flip).iter().for_each(|l| p.line(l, 0.05, Tone::DarkLeaf));
                for (x, y, lean, size) in [
                    (0.9, 0.42, 0.9, 0.24),
                    (1.5, 0.27, 2.2, 0.28),
                    (1.64, 0.27, 0.9, 0.22),
                    (1.84, 0.3, 1.6, 0.26),
                ] {
                    let at =
                        if flip { place(y, x, size, -FRAC_PI_2 - lean) } else { place(x, y, size, lean) };
                    leaf(p, at, Tone::Leaf, 0.025);
                }
            }
            p.shape(&star(pos2(0.34, 0.34), 0.3, 0.6, 8), Tone::Roof, 0.035);
            disc(p, pos2(0.34, 0.34), 0.12, Tone::Gold, 0.03);
        }
        5 => {
            // An arrow to the north.
            p.ring(&arc(pos2(0.0, 0.1), Vec2::splat(0.58), 0.0, TAU)[..24], 0.045, Tone::Ink);
            p.shape(&way(&[(0.0, -1.0), (-0.42, 0.72), (0.0, 0.44)]), Tone::Snow, 0.045);
            p.shape(&way(&[(0.0, -1.0), (0.42, 0.72), (0.0, 0.44)]), Tone::Roof, 0.045);
            for a in [1.0, 2.0, 3.0] {
                let a = a * FRAC_PI_2;
                p.line(&[hand(pos2(0.0, 0.1), 0.58, a), hand(pos2(0.0, 0.1), 0.72, a)], 0.045, Tone::Ink);
            }
            p.shape(&star(pos2(0.0, -1.2), 0.15, 0.42, 5), Tone::Gold, 0.03);
        }
        6 => {
            // A compass for the pocket, its lid open.
            hoop(p, pos2(0.0, -1.66), Vec2::splat(0.14), 0.05, 0.03, Tone::Gold);
            p.shape(&Pen::oval(pos2(0.0, -0.9), vec2(0.72, 0.62)), Tone::Gold, 0.05);
            p.shape(&Pen::oval(pos2(0.0, -0.9), vec2(0.58, 0.49)), Tone::Autumn, 0.03);
            p.area(&star(pos2(0.0, -0.98), 0.3, 0.3, 4), Tone::Gold);
            p.shape(&Pen::block(-0.16, -0.5, 0.32, 0.16), Tone::Autumn, 0.035);
            let middle = pos2(0.0, 0.26);
            disc(p, middle, 0.76, Tone::Gold, 0.05);
            p.shape(&arc(middle, Vec2::splat(0.61), 0.0, TAU)[..24], Tone::Snow, 0.035);
            ticks(p, middle, [0.48, 0.57], 12, 0.03);
            needle(p, middle, 0.47, 0.6);
        }
        7 => {
            // A sextant.
            let eye = pos2(0.0, -1.0);
            let bow = |r: f32, from: f32, to: f32| arc(eye, Vec2::splat(r), from, to);
            for a in [PI - 0.56, PI + 0.56] {
                rope(p, &[eye, hand(eye, 1.56, a)], 0.09, 0.035, Tone::Gold);
            }
            rope(p, &bow(0.82, PI - 0.5, PI + 0.5), 0.06, 0.03, Tone::Gold);
            p.shape(
                &[bow(1.7, PI - 0.66, PI + 0.66), bow(1.46, PI + 0.66, PI - 0.66)].concat(),
                Tone::Gold,
                0.045,
            );
            p.area(&[bow(1.66, PI - 0.63, PI + 0.63), bow(1.59, PI + 0.63, PI - 0.63)].concat(), Tone::Snow);
            for i in -8..=8 {
                let a = PI + i as f32 * 0.075;
                p.line(
                    &[hand(eye, if i % 4 == 0 { 1.5 } else { 1.56 }, a), hand(eye, 1.67, a)],
                    0.025,
                    Tone::Ink,
                );
            }
            rope(p, &[eye, hand(eye, 1.74, PI - 0.16)], 0.08, 0.035, Tone::Autumn);
            p.shape(
                &place(-0.62, -0.5, 1.0, -0.12).way(&[
                    (-0.34, -0.1),
                    (0.3, -0.07),
                    (0.3, 0.07),
                    (-0.34, 0.1),
                ]),
                Tone::Wood,
                0.04,
            );
            p.shape(
                &place(-0.62, -0.5, 1.0, -0.12).way(&[
                    (-0.44, -0.13),
                    (-0.3, -0.13),
                    (-0.3, 0.13),
                    (-0.44, 0.13),
                ]),
                Tone::Gold,
                0.035,
            );
            p.shape(
                &place(0.48, -0.5, 1.0, 0.0).way(&[(-0.1, -0.16), (0.1, -0.16), (0.1, 0.16), (-0.1, 0.16)]),
                Tone::Ice,
                0.035,
            );
            p.shape(
                &place(0.02, -1.12, 1.0, 0.3).way(&[
                    (-0.11, -0.17),
                    (0.11, -0.17),
                    (0.11, 0.17),
                    (-0.11, 0.17),
                ]),
                Tone::Ice,
                0.035,
            );
            disc(p, eye, 0.1, Tone::Gold, 0.035);
        }
        8 => {
            // A globe on its foot.
            body(
                p,
                pos2(0.0, 0.0),
                &way(&[(0.08, -0.5), (0.08, -0.2), (0.34, -0.12), (0.5, 0.0), (0.0, 0.0)]),
                Tone::Wood,
                0.045,
            );
            let middle = pos2(0.0, -1.14);
            rope(p, &arc(middle, Vec2::splat(0.82), 0.4, PI + 0.4), 0.08, 0.035, Tone::Gold);
            p.line(&[hand(middle, 0.9, 0.4), hand(middle, 0.9, PI + 0.4)], 0.05, Tone::Ink);
            disc(p, middle, 0.68, Tone::Sea, 0.05);
            let lands = [
                vec![
                    (-0.5, -1.36),
                    (-0.34, -1.62),
                    (-0.06, -1.7),
                    (0.02, -1.5),
                    (-0.14, -1.34),
                    (-0.1, -1.16),
                    (-0.3, -1.1),
                ],
                vec![(-0.26, -0.98), (0.02, -0.98), (0.06, -0.78), (-0.1, -0.56), (-0.2, -0.74)],
                vec![(0.22, -1.5), (0.44, -1.5), (0.56, -1.2), (0.42, -0.92), (0.26, -1.08), (0.16, -1.28)],
            ];
            for land in lands {
                p.shape(&place(0.0, 0.0, 1.0, 0.0).closed(&land), Tone::Meadow, 0.025);
            }
            for y in [-0.3, 0.0, 0.3] {
                let half = (0.68_f32 * 0.68 - y * y).sqrt();
                p.line(&arc(middle + vec2(0.0, y), vec2(half, 0.1), FRAC_PI_2, PI * 1.5), 0.02, Tone::Ink);
            }
            p.ring(&Pen::oval(middle, vec2(0.3, 0.68)), 0.02, Tone::Ink);
            disc(p, hand(middle, 0.9, 0.4), 0.075, Tone::Gold, 0.03);
        }
        9 => {
            // An astrolabe.
            hoop(p, pos2(0.0, -1.18), Vec2::splat(0.14), 0.05, 0.03, Tone::Gold);
            p.shape(&both(O, &way(&[(0.1, -1.06), (0.3, -0.84), (0.0, -0.84)])), Tone::Autumn, 0.04);
            disc(p, O, 0.92, Tone::Gold, 0.05);
            p.shape(&arc(O, Vec2::splat(0.72), 0.0, TAU)[..24], Tone::Sand, 0.035);
            ticks(p, O, [0.74, 0.88], 24, 0.025);
            for (y, r) in [(-0.12, 0.6), (-0.3, 0.38), (-0.42, 0.18)] {
                p.ring(&Pen::oval(pos2(0.0, y), Vec2::splat(r)), 0.022, Tone::Soft);
            }
            p.ring(&Pen::oval(pos2(0.0, 0.2), Vec2::splat(0.4)), 0.1, Tone::Ink);
            p.ring(&Pen::oval(pos2(0.0, 0.2), Vec2::splat(0.4)), 0.05, Tone::Gold);
            for a in [-1.0, -0.3, 0.4, 2.2, 3.9] {
                leaf(
                    p,
                    place(hand(pos2(0.0, 0.2), 0.42, a).x, hand(pos2(0.0, 0.2), 0.42, a).y, 0.2, a),
                    Tone::Roof,
                    0.022,
                );
            }
            p.shape(
                &[
                    hand(O, 0.86, 0.9),
                    hand(O, 0.08, 0.9 + FRAC_PI_2),
                    hand(O, 0.86, 0.9 + PI),
                    hand(O, 0.08, 0.9 - FRAC_PI_2),
                ],
                Tone::Iron,
                0.035,
            );
            disc(p, O, 0.09, Tone::Gold, 0.03);
        }
        10 => {
            // A sundial on its pillar.
            let pillar =
                way(&[(0.24, -0.9), (0.2, -0.7), (0.24, -0.24), (0.42, -0.16), (0.42, 0.0), (0.0, 0.0)]);
            body(p, O, &pillar, Tone::Wall, 0.045);
            p.shape(&arc(pos2(0.0, -0.94), vec2(0.92, 0.36), 0.0, TAU)[..24], Tone::DarkRock, 0.045);
            let flat = vec2(0.92, 0.34);
            let middle = pos2(0.0, -1.04);
            p.shape(&arc(middle, flat, 0.0, TAU)[..24], Tone::Rock, 0.045);
            p.shape(&arc(middle, flat * 0.84, 0.0, TAU)[..24], Tone::Wall, 0.025);
            let on = |a: f32, r: f32| middle + vec2(a.sin() * flat.x, -a.cos() * flat.y) * r;
            p.area(&[middle, on(1.75, 0.74), on(2.05, 0.7)], Tone::DarkRock);
            for i in 0..12 {
                let a = i as f32 * TAU / 12.0;
                p.line(&[on(a, 0.64), on(a, 0.8)], 0.035, Tone::Ink);
            }
            p.shape(&way(&[(-0.42, -1.0), (0.2, -1.0), (0.24, -1.72)]), Tone::Gold, 0.045);
            p.area(&way(&[(0.0, -1.03), (0.18, -1.03), (0.21, -1.6)]), Tone::Autumn);
            p.tuft(pos2(-0.5, 0.02), 0.24, Tone::DarkLeaf);
            p.tuft(pos2(0.54, 0.02), 0.22, Tone::DarkLeaf);
        }
        11 => {
            // A piece for the border of a map.
            p.shape(&Pen::block(-1.2, -0.22, 2.4, 0.44), Tone::Wall, 0.035);
            for s in [-1.0, 1.0] {
                for i in 0..12 {
                    let color = if (i % 2 == 0) == (s > 0.0) { Tone::Ink } else { Tone::Snow };
                    p.area(&Pen::block(-1.2 + i as f32 * 0.2, s * 0.18 - 0.04, 0.2, 0.08), color);
                }
                p.line(&way(&[(-1.2, s * 0.14), (1.2, s * 0.14)]), 0.02, Tone::Ink);
                p.line(&way(&[(-1.2, s * 0.22), (1.2, s * 0.22)]), 0.03, Tone::Ink);
                let run: Vec<_> = (0..=48)
                    .map(|i| i as f32 / 48.0)
                    .map(|t| pos2(s * (0.2 + t), (t * TAU * 2.0).sin() * 0.06))
                    .collect();
                p.line(&run, 0.03, Tone::DarkLeaf);
                for (i, side) in [(6, -1.0), (18, 1.0), (30, -1.0), (42, 1.0)] {
                    leaf(
                        p,
                        place(run[i].x, side * 0.07, 0.13, if side > 0.0 { s * 0.9 } else { s * 2.2 }),
                        Tone::Leaf,
                        0.016,
                    );
                }
            }
            p.shape(&star(O, 0.36, 0.55, 8), Tone::Roof, 0.03);
            disc(p, O, 0.15, Tone::Gold, 0.028);
        }
        12 => {
            // The winds, with the lines by which ships sail.
            for i in 0..32 {
                let a = i as f32 * TAU / 32.0;
                let (far, color) = match i % 4 {
                    0 => (1.16, Tone::Ink),
                    2 => (1.06, Tone::Leaf),
                    _ => (0.96, Tone::Roof),
                };
                p.line(&[hand(O, 0.3, a), hand(O, far, a)], if i % 4 == 0 { 0.035 } else { 0.026 }, color);
            }
            p.ring(&arc(O, Vec2::splat(0.82), 0.0, TAU)[..24], 0.03, Tone::Ink);
            for i in 0..8 {
                let at = hand(O, 0.82, i as f32 * TAU / 8.0);
                disc(
                    p,
                    at,
                    if i % 2 == 0 { 0.13 } else { 0.1 },
                    if i % 2 == 0 { Tone::Gold } else { Tone::Deep },
                    0.028,
                );
            }
            p.shape(&star(O, 0.52, 0.66, 16), Tone::Gold, 0.03);
            disc(p, O, 0.33, Tone::Sand, 0.03);
            for s in [-1.0, 1.0] {
                dot(p, pos2(s * 0.12, -0.06), 0.035, Tone::Ink);
            }
            p.line(&soft(&[(-0.13, 0.1), (0.0, 0.16), (0.13, 0.1)]), 0.03, Tone::Ink);
        }
        13 => {
            // Dividers that step along a course.
            let arcs = [(-0.9, -0.3), (-0.3, 0.3), (0.3, 0.9)];
            for (a, b) in arcs {
                let bow: Vec<_> =
                    arc(pos2((a + b) / 2.0, 0.0), vec2((b - a) / 2.0, 0.16), -FRAC_PI_2, FRAC_PI_2);
                for dash in bow.chunks(5).map(|c| &c[..c.len().min(4)]).filter(|c| c.len() > 1) {
                    p.line(dash, 0.035, Tone::Roof);
                }
            }
            p.line(&way(&[(-1.0, 0.0), (1.0, 0.0)]), 0.035, Tone::Ink);
            for x in [-0.9, -0.3, 0.3, 0.9] {
                p.line(&way(&[(x, -0.06), (x, 0.06)]), 0.035, Tone::Ink);
            }
            dividers(p, pos2(0.0, 0.0), 0.3, 1.5);
            p.line(&arc(pos2(0.0, -1.5), Vec2::splat(0.72), PI - 0.17, PI + 0.17), 0.05, Tone::Ink);
        }
        14 => {
            // The spoon of lodestone that turns to the south, on its plate of bronze.
            p.shape(
                &way(&[(-1.1, 0.0), (-0.66, -0.56), (0.66, -0.56), (1.1, 0.0), (1.1, 0.14), (-1.1, 0.14)]),
                Tone::Autumn,
                0.045,
            );
            p.shape(&way(&[(-1.1, 0.0), (-0.66, -0.56), (0.66, -0.56), (1.1, 0.0)]), Tone::Gold, 0.04);
            let middle = pos2(0.0, -0.27);
            p.ring(&Pen::oval(middle, vec2(0.66, 0.215)), 0.03, Tone::Ink);
            p.shape(&Pen::oval(middle, vec2(0.5, 0.16)), Tone::Sand, 0.03);
            for i in 0..16 {
                let a = (i as f32 + 0.5) * TAU / 16.0;
                let on = |r: f32| middle + vec2(a.sin() * 0.66, -a.cos() * 0.215) * r;
                p.line(&[on(0.82), on(0.96)], 0.025, Tone::Ink);
            }
            let handle = soft(&[(0.1, -0.44), (0.34, -0.5), (0.6, -0.68), (0.84, -0.72)]);
            rope(p, &handle, 0.09, 0.04, Tone::Coal);
            let bowl = [arc(pos2(-0.1, -0.46), vec2(0.34, 0.25), FRAC_PI_2, PI * 1.5), way(&[(-0.1, -0.54)])]
                .concat();
            p.shape(&bowl, Tone::Coal, 0.045);
            p.shape(&Pen::oval(pos2(-0.1, -0.48), vec2(0.34, 0.11)), Tone::Iron, 0.04);
            p.line(&arc(pos2(-0.1, -0.44), vec2(0.25, 0.16), PI + 0.5, PI + 1.2), 0.035, Tone::Smoke);
        }
        _ => {
            // The rings of the sky around a small earth.
            body(
                p,
                O,
                &way(&[(0.08, -0.4), (0.08, -0.2), (0.3, -0.13), (0.48, 0.0), (0.0, 0.0)]),
                Tone::Wood,
                0.045,
            );
            let middle = pos2(0.0, -1.12);
            p.line(&[hand(middle, 0.98, 0.4), hand(middle, 0.98, PI + 0.4)], 0.05, Tone::Ink);
            let at = place(middle.x, middle.y, 1.0, 0.4);
            let tilted = |r: Vec2, from: f32, to: f32| at.all(&arc(O, r, from, to));
            for (y, x) in [(0.0, 0.74), (-0.4, 0.62), (0.4, 0.62)] {
                let half: Vec<_> = tilted(vec2(x, 0.17), -FRAC_PI_2, FRAC_PI_2);
                let by = at.to(0.0, y) - middle;
                p.line(&half.iter().map(|q| *q + by).collect::<Vec<_>>(), 0.04, Tone::DarkEarth);
            }
            disc(p, middle, 0.24, Tone::Sea, 0.04);
            p.area(&Pen::oval(middle + vec2(-0.05, -0.06), vec2(0.1, 0.07)), Tone::Meadow);
            for (y, x) in [(0.0, 0.74), (-0.4, 0.62), (0.4, 0.62)] {
                let half: Vec<_> = tilted(vec2(x, 0.17), FRAC_PI_2, PI * 1.5);
                let by = at.to(0.0, y) - middle;
                rope(p, &half.iter().map(|q| *q + by).collect::<Vec<_>>(), 0.05, 0.028, Tone::Gold);
            }
            hoop(p, middle, Vec2::splat(0.78), 0.09, 0.04, Tone::Gold);
            for a in [0.4, PI + 0.4] {
                disc(p, hand(middle, 0.96, a), 0.07, Tone::Gold, 0.03);
            }
        }
    }
    pen.part = [1.0, 0.8, 0.7, 0.9, 0.8, 0.5, 0.5, 0.6, 0.6, 0.6, 0.6, 0.9, 1.0, 0.6, 0.6, 0.6][n.min(15)];
    pen.done()
}
