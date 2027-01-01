//! Signs for what happens in a story.

use super::magic_props::*;
use super::pen::{Art, Pen};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The edge of a heart from the notch at its top to the right.
fn heart() -> Vec<Pos2> {
    (0..48)
        .map(|i| i as f32 / 48.0 * TAU)
        .map(|a| {
            let y = 13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos();
            pos2(a.sin().powi(3), -y / 16.0)
        })
        .collect()
}

/// A mask of the theatre, that laughs or weeps.
fn mask(p: &mut Pen, at: Place, color: Tone, laughs: bool) {
    let right = [
        &way(&[(0.0, -0.62), (0.3, -0.64)])[..],
        &soft(&[(0.6, -0.74), (0.62, -0.1), (0.4, 0.5), (0.0, 0.8)]),
    ]
    .concat();
    p.under(&at.all(&both(O, &right)), color);
    let inner = soft(&[(0.0, 0.8), (0.26, 0.4), (0.4, -0.1), (0.36, -0.66)]);
    p.under(&at.all(&[&right[1..], &inner].concat()), dark(color));
    p.ring(&at.all(&both(O, &right)), 0.04, Tone::Ink);
    let up = if laughs { 1.0 } else { -1.0 };
    for s in [-1.0, 1.0] {
        let eye = [
            (s * 0.12, -0.18),
            (s * 0.27, -0.18 - up * 0.13),
            (s * 0.44, -0.18),
            (s * 0.27, -0.18 - up * 0.02),
        ];
        p.area(&at.closed(&eye), Tone::Ink);
        p.line(
            &at.soft(&[(s * 0.1, -0.4 - up * 0.02), (s * 0.28, -0.48), (s * 0.46, -0.4 + up * 0.04)]),
            0.035,
            Tone::Ink,
        );
    }
    let mouth =
        [(-0.34, 0.28 - up * 0.1), (0.0, 0.3 + up * 0.06), (0.34, 0.28 - up * 0.1), (0.0, 0.34 + up * 0.22)];
    p.area(&at.closed(&mouth), Tone::Ink);
    p.line(&at.way(&[(0.0, -0.14), (0.07, 0.08), (-0.03, 0.1)]), 0.03, Tone::Ink);
}

/// A bone between two points.
fn bone(p: &mut Pen, a: Pos2, b: Pos2) {
    let along = (b - a).normalized();
    let knobs = [(a, 1.0), (a, -1.0), (b, 1.0), (b, -1.0)].map(|(at, s)| at + along.rot90() * 0.11 * s);
    for (more, color) in [(0.045, Tone::Ink), (0.0, Tone::Wall)] {
        knobs.iter().for_each(|k| dot(p, *k, 0.13 + more, color));
        p.line(&[a, b], 0.17 + more * 2.0, color);
    }
}

pub fn sign(n: usize) -> Art {
    let mut pen = Pen::new(212, n);
    let p = &mut pen;
    match n {
        0 => {
            // A riddle: the mark of a question.
            let hook = [
                (-0.45, -1.2),
                (-0.34, -1.58),
                (0.04, -1.76),
                (0.42, -1.58),
                (0.48, -1.2),
                (0.24, -0.9),
                (0.02, -0.7),
                (0.0, -0.4),
            ];
            rope(p, &soft(&hook), 0.3, 0.055, Tone::Gold);
            let side =
                [(0.14, -1.72), (0.48, -1.52), (0.55, -1.2), (0.32, -0.86), (0.1, -0.66), (0.09, -0.4)];
            p.line(&soft(&side), 0.09, Tone::Autumn);
            disc(p, O, 0.21, Tone::Gold, 0.055);
        }
        1 => {
            // The prints of somebody's boots.
            for i in 0..4 {
                let s = if i % 2 == 0 { -1.0 } else { 1.0 };
                let at = hand(hand(O, i as f32 * 0.56, 0.75), 0.27 * s, 0.75 + FRAC_PI_2);
                let at = place(at.x, at.y, 0.6, 0.75 + s * 0.12);
                let sole = [
                    (0.0, -1.0),
                    (0.26, -0.86),
                    (0.3, -0.52),
                    (0.18, -0.14),
                    (-0.16, -0.14),
                    (-0.24, -0.5),
                    (-0.24, -0.84),
                ];
                p.shape(&at.closed(&sole.map(|(x, y)| (-s * x, y))), Tone::DarkEarth, 0.04);
                p.shape(
                    &at.closed(&[(-0.17, 0.0), (0.17, 0.0), (0.18, 0.24), (0.0, 0.36), (-0.18, 0.24)]),
                    Tone::DarkEarth,
                    0.04,
                );
                for y in [-0.78, -0.6, -0.42] {
                    p.line(&at.way(&[(-0.13, y), (0.13, y)]), 0.04, Tone::Sand);
                }
            }
        }
        2 => {
            // A dagger.
            let at = place(0.0, 0.0, 1.0, 0.7);
            p.shape(
                &at.way(&[(-0.15, 0.0), (-0.15, 0.85), (0.0, 1.25), (0.15, 0.85), (0.15, 0.0)]),
                Tone::Snow,
                0.045,
            );
            p.area(&at.way(&[(0.0, 0.02), (0.0, 1.18), (0.13, 0.84), (0.13, 0.02)]), Tone::Iron);
            p.line(&at.way(&[(0.0, 0.05), (0.0, 1.1)]), 0.025, Tone::Ink);
            p.shape(&at.way(&[(-0.09, 0.0), (-0.12, -0.55), (0.12, -0.55), (0.09, 0.0)]), Tone::Roof, 0.045);
            for y in [-0.14, -0.27, -0.4] {
                p.line(&at.way(&[(-0.1, y), (0.1, y - 0.06)]), 0.03, Tone::Ink);
            }
            rope(
                p,
                &at.soft(&[(-0.42, 0.1), (-0.3, 0.0), (0.0, -0.02), (0.3, 0.0), (0.42, 0.1)]),
                0.1,
                0.04,
                Tone::Gold,
            );
            disc(p, at.to(0.0, -0.64), 0.14, Tone::Gold, 0.04);
            dot(p, at.to(0.0, -0.64), 0.06, Tone::Lava);
        }
        3 => {
            // A crown.
            p.shape(&Pen::oval(pos2(0.0, -0.42), vec2(0.8, 0.2)), Tone::Autumn, 0.04);
            let right = [
                (0.0, -1.05),
                (0.24, -0.45),
                (0.56, -0.95),
                (0.7, -0.4),
                (1.0, -0.78),
                (0.84, 0.0),
                (0.45, 0.1),
                (0.0, 0.13),
            ];
            let edge = both(O, &way(&right));
            p.under(&edge, Tone::Gold);
            p.under(
                &way(&[(0.7, -0.4), (1.0, -0.78), (0.84, 0.0), (0.5, 0.08), (0.56, -0.36)]),
                Tone::Autumn,
            );
            p.under(&way(&[(0.0, -1.05), (0.24, -0.45), (0.1, -0.3)]), Tone::Autumn);
            p.under(&way(&[(0.56, -0.95), (0.7, -0.4), (0.56, -0.36)]), Tone::Autumn);
            p.ring(&edge, 0.05, Tone::Ink);
            p.line(&soft(&[(-0.87, -0.22), (0.0, -0.08), (0.87, -0.22)]), 0.035, Tone::Ink);
            for (x, y) in [(0.0, -1.05), (0.56, -0.95), (-0.56, -0.95), (1.0, -0.78), (-1.0, -0.78)] {
                disc(p, pos2(x, y), 0.1, Tone::Lava, 0.035);
            }
            for (x, y, color) in [
                (-0.6, -0.05, Tone::Deep),
                (-0.3, 0.0, Tone::Lava),
                (0.0, 0.02, Tone::Deep),
                (0.3, 0.0, Tone::Lava),
                (0.6, -0.05, Tone::Deep),
            ] {
                p.shape(&star(pos2(x, y), 0.085, 0.72, 4), color, 0.025);
            }
        }
        4 => {
            // Love.
            ball(p, pos2(0.0, -0.1), &heart(), Tone::Lava, 0.055);
            p.line(&arc(pos2(-0.44, -0.34), Vec2::splat(0.36), -1.7, -0.3), 0.09, Tone::Snow);
            dot(p, pos2(-0.78, -0.08), 0.045, Tone::Snow);
        }
        5 => {
            // A broken heart.
            let all = heart();
            let zig = way(&[(0.0, 0.6), (-0.16, 0.38), (0.12, 0.16), (-0.14, -0.06)]);
            for s in [-1.0, 1.0] {
                let at = place(s * 0.13, 0.0, 1.0, s * 0.13);
                let half = if s > 0.0 { all[..=24].to_vec() } else { [&all[24..], &all[..1]].concat() };
                let crack: Vec<_> = if s > 0.0 { zig.clone() } else { zig.iter().rev().copied().collect() };
                p.under(&at.all(&[half.clone(), crack.clone()].concat()), Tone::Lava);
                if s > 0.0 {
                    let inner = half[4..20].iter().rev().map(|q| pos2(q.x * 0.66, q.y * 0.72));
                    p.under(
                        &at.all(&half[4..20].iter().copied().chain(inner).collect::<Vec<_>>()),
                        Tone::Roof,
                    );
                }
                p.ring(&at.all(&[half, crack].concat()), 0.05, Tone::Ink);
            }
            p.line(&arc(pos2(-0.6, -0.34), Vec2::splat(0.34), -1.7, -0.5), 0.08, Tone::Snow);
            for (x, y) in [(-0.3, 0.98), (0.32, 0.92)] {
                p.shape(&star(pos2(x, y), 0.09, 0.5, 3), Tone::Lava, 0.03);
            }
        }
        6 => {
            // An eye: somebody watches.
            let edge = [
                soft(&[(-1.0, 0.05), (-0.5, -0.38), (0.1, -0.48), (0.6, -0.28), (1.0, 0.05)]),
                soft(&[(0.9, 0.1), (0.5, 0.38), (0.0, 0.46), (-0.5, 0.34), (-0.9, 0.1)]),
            ]
            .concat();
            p.under(&edge, Tone::Snow);
            disc(p, pos2(0.0, -0.02), 0.41, Tone::Deep, 0.045);
            for i in 0..12 {
                let a = i as f32 * TAU / 12.0;
                p.line(&[hand(pos2(0.0, -0.02), 0.25, a), hand(pos2(0.0, -0.02), 0.35, a)], 0.025, Tone::Ice);
            }
            dot(p, pos2(0.0, -0.02), 0.2, Tone::Ink);
            dot(p, pos2(-0.11, -0.14), 0.075, Tone::Snow);
            p.ring(&edge, 0.05, Tone::Ink);
            p.line(&edge[..29], 0.1, Tone::Ink);
            for (x, y, a) in [
                (-0.66, -0.3, -0.7),
                (-0.34, -0.46, -0.35),
                (0.04, -0.52, 0.0),
                (0.4, -0.44, 0.35),
                (0.72, -0.24, 0.7),
            ] {
                p.line(&[pos2(x, y), hand(pos2(x, y), 0.22, a)], 0.06, Tone::Ink);
            }
            p.line(&soft(&[(-0.5, 0.56), (0.0, 0.66), (0.5, 0.56)]), 0.04, Tone::Soft);
        }
        7 => {
            // A key.
            let at = place(-0.5, -0.5, 1.0, -PI / 4.0);
            rope(p, &at.way(&[(0.0, 0.35), (0.0, 1.55)]), 0.13, 0.045, Tone::Gold);
            for y in [1.14, 1.42] {
                p.shape(
                    &at.way(&[(0.07, y - 0.08), (0.36, y - 0.08), (0.36, y + 0.08), (0.07, y + 0.08)]),
                    Tone::Gold,
                    0.045,
                );
            }
            p.line(&at.way(&[(0.03, 0.5), (0.03, 1.55)]), 0.045, Tone::Autumn);
            for (x, y) in [(-0.21, 0.06), (0.21, 0.06), (0.0, -0.28)] {
                hoop(p, at.to(x, y), Vec2::splat(0.2), 0.14, 0.045, Tone::Gold);
            }
            rope(p, &at.way(&[(-0.14, 0.42), (0.14, 0.42)]), 0.08, 0.04, Tone::Gold);
        }
        8 => {
            // The masks of the theatre.
            for (x, s) in [(-0.95, 1.0), (1.0, -1.0)] {
                let ribbon = soft(&[(x, -0.3), (x + s * 0.02, 0.2), (x - s * 0.18, 0.5), (x, 0.9)]);
                p.line(&ribbon, 0.1, Tone::Ink);
                p.line(&ribbon, 0.05, Tone::Lava);
            }
            mask(p, place(0.46, 0.14, 0.95, 0.16), Tone::Sea, false);
            mask(p, place(-0.38, -0.06, 1.0, -0.14), Tone::Gold, true);
        }
        9 => {
            // The scales of justice.
            let foot =
                way(&[(0.07, -1.5), (0.07, -0.24), (0.2, -0.16), (0.46, -0.08), (0.5, 0.0), (0.0, 0.0)]);
            body(p, O, &foot, Tone::Gold, 0.04);
            let ends = [pos2(-0.86, -1.24), pos2(0.86, -1.46)];
            for (end, deep) in ends.into_iter().zip([0.78, 0.78]) {
                let pan = end + vec2(0.0, deep);
                for s in [-1.0, 1.0] {
                    p.line(&[end, pan + vec2(s * 0.36, 0.0)], 0.03, Tone::Ink);
                }
                let bowl: Vec<_> = arc(pan, vec2(0.42, 0.24), FRAC_PI_2, PI * 1.5);
                ball(p, pan, &bowl, Tone::Gold, 0.04);
            }
            rope(p, &[ends[0], pos2(0.0, -1.42), ends[1]], 0.08, 0.035, Tone::Gold);
            disc(p, pos2(0.0, -1.56), 0.13, Tone::Gold, 0.04);
        }
        10 => {
            // An hourglass: time runs out.
            for x in [-0.62, 0.62] {
                p.shape(&Pen::block(x - 0.055, -0.95, 0.11, 1.9), Tone::Wood, 0.035);
            }
            let side =
                soft(&[(0.44, -0.88), (0.44, -0.5), (0.07, -0.02), (0.07, 0.02), (0.44, 0.5), (0.44, 0.88)]);
            body(p, O, &side, Tone::Ice, 0.04);
            p.area(&both(O, &way(&[(0.33, -0.42), (0.05, -0.04)])), Tone::Autumn);
            p.line(&way(&[(0.0, -0.05), (0.0, 0.5)]), 0.045, Tone::Autumn);
            p.area(&both(O, &soft(&[(0.0, 0.3), (0.2, 0.55), (0.38, 0.72), (0.38, 0.86)])), Tone::Autumn);
            p.line(&soft(&[(-0.34, -0.8), (-0.35, -0.55), (-0.27, -0.4)]), 0.05, Tone::Snow);
            for y in [-1.1, 0.9] {
                p.shape(&Pen::block(-0.82, y, 1.64, 0.2), Tone::Wood, 0.045);
                p.area(&Pen::block(0.3, y + 0.02, 0.5, 0.16), Tone::Coal);
            }
        }
        11 => {
            // A ring with its stone.
            let middle = pos2(0.0, 0.2);
            hoop(p, middle, Vec2::splat(0.66), 0.2, 0.045, Tone::Gold);
            p.line(&arc(middle, Vec2::splat(0.69), 0.9, 3.4), 0.1, Tone::Autumn);
            p.shape(&way(&[(-0.24, -0.34), (-0.34, -0.6), (0.34, -0.6), (0.24, -0.34)]), Tone::Gold, 0.04);
            let gem = [(-0.24, -1.16), (0.24, -1.16), (0.44, -0.92), (0.0, -0.42), (-0.44, -0.92)];
            p.under(&way(&gem), Tone::Sea);
            p.area(&way(&[(-0.24, -1.16), (-0.44, -0.92), (-0.16, -0.92)]), Tone::Ice);
            p.area(&way(&[(-0.16, -0.92), (0.16, -0.92), (0.0, -1.16)]), Tone::Ice);
            p.area(&way(&[(0.16, -0.92), (0.44, -0.92), (0.0, -0.42)]), Tone::Deep);
            p.ring(&way(&gem), 0.045, Tone::Ink);
            p.line(&way(&[(-0.44, -0.92), (0.44, -0.92)]), 0.025, Tone::Ink);
            p.line(&way(&[(-0.16, -0.92), (0.0, -0.42), (0.16, -0.92)]), 0.025, Tone::Ink);
            spark(p, -0.72, -1.14, 0.18);
            spark(p, 0.7, -1.3, 0.14);
        }
        12 => {
            // A letter with its seal.
            let at = place(0.0, 0.0, 1.0, -0.07);
            p.shape(&at.way(&[(-1.0, -0.62), (1.0, -0.62), (1.0, 0.62), (-1.0, 0.62)]), Tone::Wall, 0.05);
            p.area(&at.way(&[(0.97, -0.59), (0.97, 0.59), (-0.94, 0.59), (0.0, 0.0)]), Tone::Sand);
            for s in [-1.0, 1.0] {
                p.line(&at.way(&[(s * 0.98, 0.6), (s * 0.2, 0.0)]), 0.03, Tone::Ink);
            }
            p.shape(&at.way(&[(-1.0, -0.62), (1.0, -0.62), (0.12, 0.14), (-0.12, 0.14)]), Tone::Snow, 0.04);
            let seal = p.blob(at.to(0.0, 0.12), Vec2::splat(0.27), 0.16, 22);
            p.shape(&seal, Tone::Roof, 0.04);
            p.area(&Pen::oval(at.to(-0.01, 0.11), Vec2::splat(0.18)), Tone::Lava);
            p.area(&star(at.to(-0.01, 0.11), 0.14, 0.45, 5), Tone::Roof);
        }
        13 => {
            // A magnifying glass over a trace.
            let at = place(-0.25, -0.25, 1.0, -PI / 4.0);
            p.shape(&at.way(&[(-0.07, 0.6), (0.07, 0.6), (0.07, 0.86), (-0.07, 0.86)]), Tone::Gold, 0.04);
            rope(p, &at.way(&[(0.0, 0.95), (0.0, 1.45)]), 0.17, 0.045, Tone::Wood);
            p.shape(&Pen::oval(at.to(0.0, 0.0), Vec2::splat(0.64)), Tone::Foam, 0.05);
            for r in [0.1, 0.2, 0.3, 0.4] {
                let gap = 0.5 + (r * 31.0_f32).sin() * 0.4;
                p.line(&arc(pos2(-0.25, -0.2), vec2(r * 0.8, r), gap - 2.9, gap + 2.0), 0.045, Tone::Soft);
            }
            hoop(p, at.to(0.0, 0.0), Vec2::splat(0.64), 0.14, 0.045, Tone::Gold);
            p.line(&arc(at.to(0.0, 0.0), Vec2::splat(0.5), -1.5, -0.7), 0.06, Tone::Snow);
        }
        14 => {
            // Danger: a skull over crossed bones.
            bone(p, pos2(-0.85, -0.12), pos2(0.85, 0.66));
            bone(p, pos2(0.85, -0.12), pos2(-0.85, 0.66));
            let right = [
                &soft(&[(0.0, -1.15), (0.42, -1.05), (0.66, -0.68), (0.6, -0.28), (0.36, -0.1)])[..],
                &way(&[(0.34, 0.24), (0.0, 0.28)]),
            ]
            .concat();
            let edge = both(O, &right);
            p.under(&edge, Tone::Snow);
            let inner = soft(&[(0.16, 0.26), (0.24, -0.1), (0.48, -0.3), (0.5, -0.7), (0.2, -1.1)]);
            p.under(&[&right[4..], &inner].concat(), Tone::Rock);
            p.ring(&edge, 0.05, Tone::Ink);
            for s in [-1.0, 1.0] {
                p.area(&Pen::oval(pos2(s * 0.27, -0.5), vec2(0.17, 0.19)), Tone::Ink);
            }
            p.area(&way(&[(0.0, -0.32), (0.09, -0.14), (-0.09, -0.14)]), Tone::Ink);
            for x in [-0.17, 0.0, 0.17] {
                p.line(&[pos2(x, 0.04), pos2(x, 0.26)], 0.035, Tone::Ink);
            }
        }
        _ => {
            // The flag of those who have arrived, at the end of their way.
            let hill = [
                soft(&[(-1.15, 0.2), (-0.6, -0.12), (0.1, -0.4), (0.7, -0.14), (1.1, 0.2)]),
                way(&[(0.0, 0.28)]),
            ]
            .concat();
            p.under(&hill, Tone::Meadow);
            p.under(
                &[soft(&[(0.1, -0.4), (0.7, -0.14), (1.1, 0.2)]), way(&[(0.5, 0.24), (0.4, -0.1)])].concat(),
                Tone::Leaf,
            );
            p.ring(&hill, 0.045, Tone::Ink);
            for (x, y, lean) in
                [(-0.72, 0.1, 1.2), (-0.42, 0.06, 1.5), (-0.18, -0.06, 0.8), (-0.02, -0.22, 0.6)]
            {
                let at = pos2(x, y);
                p.line(&[at, hand(at, 0.15, lean)], 0.06, Tone::Roof);
            }
            rope(p, &way(&[(0.1, -0.34), (0.1, -1.7)]), 0.06, 0.03, Tone::Wood);
            let top = [(0.15, -1.64), (0.45, -1.74), (0.75, -1.58), (1.1, -1.66)];
            let low = [(0.9, -1.36), (1.08, -1.04), (0.75, -0.98), (0.45, -1.14), (0.15, -1.04)];
            let flag = [&soft(&top)[..], &way(&low[..1]), &soft(&low[1..])].concat();
            p.under(&flag, Tone::Lava);
            p.under(
                &[soft(&top[2..]), way(&[(0.9, -1.36), (1.08, -1.04), (0.75, -0.98)])].concat(),
                Tone::Roof,
            );
            p.ring(&flag, 0.04, Tone::Ink);
            disc(p, pos2(0.1, -1.76), 0.08, Tone::Gold, 0.03);
            p.tuft(pos2(-0.9, 0.18), 0.2, Tone::DarkLeaf);
            p.tuft(pos2(0.62, 0.1), 0.2, Tone::DarkLeaf);
        }
    }
    pen.part =
        [0.4, 0.5, 0.45, 0.5, 0.4, 0.4, 0.5, 0.45, 0.55, 0.55, 0.45, 0.4, 0.45, 0.5, 0.5, 0.6][n.min(15)];
    pen.done()
}
