//! What spells have made, and what one needs for them.

use super::magic_props::*;
use super::pen::{Art, Pen};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{FRAC_PI_2, TAU};

/// A crystal that grows out of the ground.
fn crystal(p: &mut Pen, foot: Place, wide: f32, high: f32, colors: [Tone; 3]) {
    let [l, m, r] = [-wide, wide * 0.15, wide];
    let edge = [(l, 0.0), (l, -high * 0.72), (m, -high), (r, -high * 0.66), (r, 0.0)];
    p.under(&foot.way(&edge), colors[0]);
    p.under(&foot.way(&[(m, 0.0), (m, -high * 0.62), (r, -high * 0.66), (r, 0.0)]), colors[2]);
    p.under(&foot.way(&[(l, -high * 0.72), (m, -high), (r, -high * 0.66), (m, -high * 0.62)]), colors[1]);
    p.line(&foot.way(&[(l, -high * 0.72), (m, -high * 0.62), (r, -high * 0.66)]), 0.022, Tone::Ink);
    p.line(&foot.way(&[(m, -high * 0.62), (m, 0.0)]), 0.022, Tone::Ink);
    p.ring(&foot.way(&edge), 0.045, Tone::Ink);
}

/// A toadstool with white dots.
fn mushroom(p: &mut Pen, at: Pos2, size: f32, cap: Tone) {
    let q = place(at.x, at.y, size, 0.0);
    body(p, at, &q_stem(size), Tone::Wall, size * 0.06);
    let top = [arc(pos2(0.0, -0.5), vec2(0.5, 0.52), -FRAC_PI_2, FRAC_PI_2), way(&[(0.0, -0.38)])].concat();
    p.under(&q.all(&top), cap);
    let side = soft(&[(0.1, -1.0), (0.24, -0.75), (0.18, -0.42), (0.5, -0.5), (0.4, -0.82), (0.1, -1.0)]);
    p.under(&q.all(&side), dark(cap));
    p.ring(&q.all(&top), size * 0.06, Tone::Ink);
    for (x, y, r) in [(-0.24, -0.68, 0.08), (0.04, -0.84, 0.07), (0.1, -0.58, 0.07)] {
        dot(p, q.to(x, y), r * size, Tone::Snow);
    }
}
fn q_stem(size: f32) -> Vec<Pos2> {
    place(0.0, 0.0, size, 0.0).way(&[(0.11, -0.5), (0.12, -0.2), (0.17, 0.0), (0.0, 0.03)])
}

/// Steps of stone below something that stands at the height 0.
fn steps(p: &mut Pen, wide: f32) {
    for (i, more) in [0.0, 0.18].into_iter().enumerate() {
        let (x, y) = (wide + more, i as f32 * 0.15);
        p.shape(&Pen::block(-x, y, x * 2.0, 0.15), Tone::Wall, 0.045);
        p.area(&Pen::block(x * 0.45, y + 0.02, x * 0.53, 0.11), Tone::Rock);
    }
}

pub fn magic(n: usize) -> Art {
    let mut pen = Pen::new(211, n);
    let p = &mut pen;
    match n {
        0 => {
            // A portal: an arch of stone with a whirl of light in it.
            let middle = pos2(0.0, -0.85);
            let arch = |r: f32| [arc(middle, Vec2::splat(r), 0.0, FRAC_PI_2), way(&[(r, 0.0)])].concat();
            body(p, O, &arch(0.9), Tone::Rock, 0.05);
            p.shape(&both(O, &arch(0.58)), Tone::Purple, 0.045);
            for k in 0..3 {
                let turn = |t: f32| hand(pos2(0.0, -0.78), 0.04 + 0.46 * t, k as f32 * TAU / 3.0 + t * 3.6);
                let arm: Vec<_> = (0..=16).map(|i| turn(i as f32 / 16.0)).collect();
                p.line(&arm, 0.065, Tone::Ice);
            }
            dot(p, pos2(0.0, -0.78), 0.09, Tone::Snow);
            for i in -3..=3 {
                let a = (i as f32 + 0.5 * (i as f32).signum()) * 0.42;
                p.line(&[hand(middle, 0.58, a), hand(middle, 0.9, a)], 0.03, Tone::Ink);
            }
            for s in [-1.0, 1.0] {
                p.line(&[pos2(s * 0.58, -0.42), pos2(s * 0.9, -0.42)], 0.03, Tone::Ink);
                dot(p, pos2(s * 0.74, -0.62), 0.055, Tone::Gold);
                dot(p, pos2(s * 0.74, -0.2), 0.055, Tone::Gold);
            }
            p.shape(&star(hand(middle, 0.76, 0.0), 0.15, 0.45, 4), Tone::Gold, 0.02);
            steps(p, 1.02);
        }
        1 => {
            // Crystals that grow out of the rock.
            let cold = [Tone::Ice, Tone::Snow, Tone::Sea];
            let warm = [Tone::Shallow, Tone::Ice, Tone::Purple];
            crystal(p, place(-0.28, -0.05, 1.0, -0.3), 0.17, 1.25, warm);
            crystal(p, place(0.35, -0.05, 1.0, 0.32), 0.18, 1.2, cold);
            crystal(p, place(0.0, 0.0, 1.0, 0.02), 0.25, 1.75, [Tone::Ice, Tone::Snow, Tone::Deep]);
            crystal(p, place(-0.5, 0.05, 1.0, -0.62), 0.14, 0.8, cold);
            crystal(p, place(0.55, 0.05, 1.0, 0.66), 0.14, 0.75, warm);
            crystal(p, place(0.24, 0.08, 1.0, 0.14), 0.15, 0.72, warm);
            for (x, size) in [(-0.62, 0.26), (0.68, 0.28), (-0.2, 0.24), (0.25, 0.22)] {
                p.stone(pos2(x, 0.1), size, Tone::Rock);
            }
        }
        2 => {
            // A circle for a spell on the ground, with candles around it.
            let flat = vec2(1.1, 0.5);
            let on = |r: f32, a: f32| pos2(a.sin() * flat.x * r, -a.cos() * flat.y * r);
            p.shape(&Pen::oval(O, flat * 1.08), Tone::Purple, 0.05);
            for r in [0.94, 0.42] {
                p.ring(&Pen::oval(O, flat * r), 0.035, Tone::Gold);
            }
            let tips: Vec<_> = (0..7).map(|i| on(0.94, (i * 3) as f32 * TAU / 7.0)).collect();
            p.ring(&tips, 0.035, Tone::Gold);
            for (x, high) in [(-0.2, 0.95), (0.2, 0.95)] {
                p.line(&[pos2(x, 0.02), pos2(x, -high)], 0.04, Tone::Ice);
            }
            spark(p, 0.0, -1.32, 0.24);
            let mut feet: Vec<_> = (0..7).map(|i| on(1.0, i as f32 * TAU / 7.0)).collect();
            feet.sort_by(|a, b| a.y.total_cmp(&b.y));
            for at in feet {
                p.shape(&Pen::block(at.x - 0.065, at.y - 0.24, 0.13, 0.28), Tone::Snow, 0.03);
                flame(p, at - vec2(0.0, 0.26), 0.25, [Tone::Lava, Tone::Gold]);
            }
        }
        3 => {
            // An island that floats, with its own brook.
            let under = [
                (-1.02, 0.0),
                (-0.84, 0.28),
                (-0.56, 0.36),
                (-0.42, 0.72),
                (-0.16, 0.84),
                (0.04, 1.28),
                (0.22, 0.82),
                (0.46, 0.66),
                (0.6, 0.36),
                (0.9, 0.24),
                (1.02, 0.0),
            ];
            p.under(&way(&under), Tone::Earth);
            p.under(&[&way(&under[5..])[..], &way(&[(0.3, 0.1), (0.12, 0.5)])].concat(), Tone::DarkEarth);
            p.ring(&way(&under), 0.045, Tone::Ink);
            p.line(&way(&[(-0.5, 0.25), (-0.36, 0.4), (-0.3, 0.6)]), 0.025, Tone::Ink);
            p.shape(&Pen::oval(O, vec2(1.06, 0.2)), Tone::Meadow, 0.045);
            let fall = [(0.42, 0.02), (0.68, 0.0), (0.72, 0.5), (0.7, 1.0), (0.5, 1.0), (0.48, 0.5)];
            p.shape(&way(&fall), Tone::Sea, 0.03);
            for (x, y) in [(0.55, 0.15), (0.63, 0.35), (0.57, 0.62)] {
                p.line(&[pos2(x, y), pos2(x, y + 0.26)], 0.03, Tone::Foam);
            }
            p.conifer(pos2(-0.72, 0.0), 0.75, Tone::DarkLeaf, false);
            p.house(pos2(-0.45, 0.06), 0.48, Tone::Roof);
            p.leafy(pos2(0.3, 0.04), 0.85, Tone::Leaf);
            p.stone(pos2(-0.72, 0.85), 0.17, Tone::Earth);
            p.stone(pos2(-0.38, 1.12), 0.1, Tone::Earth);
            cloud(p, pos2(0.72, 1.16), 0.42, Tone::Snow, 0.035);
            cloud(p, pos2(-0.98, 0.5), 0.34, Tone::Snow, 0.035);
        }
        4 => {
            // The staff and the hat of a wizard.
            disc(p, pos2(0.63, -1.72), 0.2, Tone::Sea, 0.04);
            let staff = [
                (0.72, 0.02),
                (0.66, -0.6),
                (0.72, -1.2),
                (0.94, -1.62),
                (0.84, -2.02),
                (0.5, -2.06),
                (0.34, -1.8),
                (0.44, -1.56),
            ];
            rope(p, &soft(&staff), 0.1, 0.04, Tone::Wood);
            p.shape(&Pen::oval(pos2(-0.3, -0.1), vec2(0.82, 0.19)), Tone::Purple, 0.045);
            let cone = [
                (-0.78, -0.16),
                (-0.64, -0.62),
                (-0.5, -1.05),
                (-0.3, -1.36),
                (0.02, -1.42),
                (0.16, -1.2),
                (-0.02, -1.18),
                (-0.04, -0.9),
                (0.06, -0.55),
                (0.18, -0.16),
                (-0.3, -0.06),
            ];
            p.under(&way(&cone), Tone::Purple);
            let side = [&way(&cone[3..10])[..], &way(&[(-0.1, -0.1), (-0.2, -0.6), (-0.22, -1.1)])].concat();
            p.under(&side, Tone::Blue);
            p.ring(&way(&cone), 0.045, Tone::Ink);
            let band =
                [(-0.78, -0.16), (-0.72, -0.34), (-0.3, -0.25), (0.13, -0.34), (0.18, -0.16), (-0.3, -0.06)];
            p.shape(&way(&band), Tone::Gold, 0.03);
            p.area(&star(pos2(-0.44, -0.68), 0.14, 0.42, 5), Tone::Gold);
            p.area(&star(pos2(-0.2, -1.02), 0.09, 0.42, 5), Tone::Gold);
            for a in [-1.9, -1.2, -0.5, 0.2, 0.9] {
                let orb = pos2(0.63, -1.75);
                p.line(&[hand(orb, 0.48, a), hand(orb, 0.64, a)], 0.04, Tone::Gold);
            }
        }
        5 => {
            // A cauldron over its fire.
            for s in [-1.0, 1.0] {
                rope(p, &[pos2(s * 0.5, -0.2), pos2(s * 0.66, 0.28)], 0.07, 0.035, Tone::Iron);
            }
            rope(p, &[pos2(-0.5, 0.3), pos2(0.4, 0.22)], 0.1, 0.03, Tone::Wood);
            rope(p, &[pos2(0.5, 0.3), pos2(-0.4, 0.22)], 0.1, 0.03, Tone::Wood);
            for (x, size) in [(-0.3, 0.46), (0.3, 0.46), (0.0, 0.56)] {
                flame(p, pos2(x, 0.24), size, [Tone::Lava, Tone::Gold]);
            }
            let side = soft(&[(0.62, -1.06), (0.86, -0.72), (0.8, -0.34), (0.46, -0.06), (0.0, -0.02)]);
            body(p, O, &side, Tone::Iron, 0.05);
            p.shape(&Pen::oval(pos2(0.0, -1.06), vec2(0.78, 0.19)), Tone::Iron, 0.05);
            p.shape(&Pen::oval(pos2(0.0, -1.06), vec2(0.64, 0.12)), Tone::Leaf, 0.035);
            for (x, y, r) in [(-0.25, -1.16, 0.15), (0.13, -1.2, 0.2), (0.38, -1.1, 0.1), (0.3, -1.6, 0.09)] {
                disc(p, pos2(x, y), r, Tone::Meadow, 0.03);
            }
            for (x, s) in [(-0.35, 1.0), (0.02, -1.0)] {
                let steam = [(x, -1.5), (x + s * 0.12, -1.68), (x - s * 0.1, -1.88), (x + s * 0.06, -2.1)];
                p.line(&soft(&steam), 0.055, Tone::DarkLeaf);
            }
        }
        6 => {
            // A standing stone whose old signs glow.
            let floor = p.blob(pos2(0.0, 0.04), vec2(1.0, 0.2), 0.14, 40);
            p.area(&floor, Tone::Meadow);
            let edge = [
                (-0.52, 0.02),
                (-0.6, -0.8),
                (-0.44, -1.5),
                (-0.06, -1.78),
                (0.36, -1.6),
                (0.54, -0.95),
                (0.56, 0.04),
            ];
            p.under(&way(&edge), Tone::Rock);
            p.under(
                &way(&[
                    (-0.06, -1.78),
                    (0.36, -1.6),
                    (0.54, -0.95),
                    (0.56, 0.04),
                    (0.34, 0.03),
                    (0.34, -0.95),
                    (0.18, -1.5),
                ]),
                Tone::DarkRock,
            );
            p.ring(&way(&edge), 0.05, Tone::Ink);
            let signs = [
                curl(pos2(-0.3, -1.25), 0.2, FRAC_PI_2, 1.0),
                way(&[(-0.34, -0.78), (-0.2, -0.95), (-0.06, -0.78), (0.08, -0.95), (0.22, -0.78)]),
                arc(pos2(-0.04, -0.38), Vec2::splat(0.18), 0.5, TAU - 0.5),
                way(&[(-0.04, -0.42), (-0.04, -0.34)]),
            ];
            for (width, color) in [(0.13, Tone::Deep), (0.06, Tone::Snow)] {
                signs.iter().for_each(|s| p.line(s, width, color));
            }
            for (x, y, a) in
                [(-0.74, -1.2, -1.2), (-0.62, -1.68, -0.8), (0.64, -1.64, 0.8), (0.74, -1.15, 1.2)]
            {
                p.line(&[pos2(x, y), hand(pos2(x, y), 0.22, a)], 0.05, Tone::Deep);
            }
            p.stone(pos2(0.72, 0.02), 0.17, Tone::Rock);
            for (x, size) in [(-0.68, 0.24), (-0.46, 0.18), (0.42, 0.2)] {
                p.tuft(pos2(x, 0.12), size, Tone::DarkLeaf);
            }
        }
        7 => {
            // An enchanted tree: it has a face, and lights hang in it.
            let trunk = soft(&[(0.2, -1.1), (0.22, -0.5), (0.34, -0.14), (0.66, 0.04)]);
            body(p, O, &[&trunk[..], &way(&[(0.2, -0.02), (0.0, 0.06)])].concat(), Tone::Earth, 0.045);
            for s in [-1.0, 1.0] {
                p.area(&Pen::oval(pos2(s * 0.1, -0.56), vec2(0.06, 0.075)), Tone::Ink);
                dot(p, pos2(s * 0.1, -0.55), 0.03, Tone::Gold);
                p.line(&way(&[(s * 0.19, -0.7), (s * 0.04, -0.65)]), 0.03, Tone::Ink);
            }
            p.area(&Pen::oval(pos2(0.0, -0.26), vec2(0.09, 0.07)), Tone::Ink);
            let rounds = [
                (-0.62, -1.2, 0.36),
                (-0.4, -1.62, 0.38),
                (0.1, -1.82, 0.42),
                (0.55, -1.52, 0.4),
                (0.68, -1.14, 0.3),
                (0.0, -1.24, 0.42),
            ];
            let middle = pos2(0.0, -1.35);
            ball(p, middle, &puff(middle, &rounds), Tone::Purple, 0.05);
            for (x, y, long) in
                [(-0.66, -1.3, 0.55), (-0.3, -1.5, 0.3), (0.16, -1.7, 0.36), (0.62, -1.2, 0.5)]
            {
                p.line(&[pos2(x, y), pos2(x, y + long)], 0.022, Tone::Ink);
                disc(p, pos2(x, y + long), 0.09, Tone::Gold, 0.025);
            }
            spark(p, -0.95, -1.9, 0.14);
            spark(p, 0.98, -1.86, 0.17);
        }
        8 => {
            // A ring of toadstools, and a fairy dances in it.
            let floor = p.blob(O, vec2(1.25, 0.58), 0.1, 50);
            p.area(&floor, Tone::Meadow);
            p.area(&Pen::oval(O, vec2(0.7, 0.28)), Tone::Leaf);
            let mut feet: Vec<_> = (0..9)
                .map(|i| i as f32 * TAU / 9.0 + 0.35)
                .map(|a| pos2(a.sin() * 1.02, -a.cos() * 0.44))
                .collect();
            feet.sort_by(|a, b| a.y.total_cmp(&b.y));
            for (i, at) in feet.iter().enumerate() {
                if i == 4 {
                    for (x, lean) in [(-0.04, -0.8_f32), (0.04, 0.8), (-0.04, -1.9), (0.04, 1.9)] {
                        let size = if lean.abs() > 1.0 { 0.3 } else { 0.46 };
                        leaf(p, place(x, -0.5, size, lean), Tone::Ice, 0.022);
                    }
                    p.shape(&way(&[(0.0, -0.58), (0.16, -0.18), (-0.16, -0.18)]), Tone::Lava, 0.025);
                    disc(p, pos2(0.0, -0.66), 0.11, Tone::Skin, 0.025);
                    for x in [-0.05, 0.05] {
                        p.line(&[pos2(x, -0.17), pos2(x, 0.02)], 0.035, Tone::Ink);
                    }
                }
                mushroom(
                    p,
                    *at,
                    0.42 + 0.05 * (i % 3) as f32,
                    if i % 3 == 1 { Tone::Autumn } else { Tone::Lava },
                );
            }
            for (x, y) in [(-0.62, -0.95), (0.6, -1.0), (0.0, -1.15)] {
                spark(p, x, y, 0.11);
            }
        }
        9 => {
            // The sword in the stone.
            for a in [-1.15, -0.75, 0.75, 1.15] {
                let middle = pos2(0.0, -1.1);
                p.line(&[hand(middle, 0.55, a), hand(middle, 0.85, a)], 0.045, Tone::Gold);
            }
            p.stone(O, 0.95, Tone::Rock);
            p.area(&Pen::oval(pos2(0.0, -0.4), vec2(0.24, 0.07)), Tone::Ink);
            p.shape(&Pen::block(-0.11, -1.4, 0.22, 1.01), Tone::Snow, 0.04);
            p.area(&Pen::block(0.0, -1.38, 0.09, 0.97), Tone::Iron);
            rope(p, &way(&[(-0.38, -1.4), (0.38, -1.4)]), 0.1, 0.035, Tone::Gold);
            p.shape(&Pen::block(-0.065, -1.82, 0.13, 0.36), Tone::Roof, 0.035);
            for y in [-1.56, -1.68] {
                p.line(&[pos2(-0.06, y), pos2(0.06, y - 0.05)], 0.025, Tone::Ink);
            }
            disc(p, pos2(0.0, -1.9), 0.11, Tone::Gold, 0.035);
            for (x, size) in [(-0.85, 0.3), (-0.6, 0.22), (0.8, 0.28), (0.55, 0.2)] {
                p.tuft(pos2(x, 0.66), size, Tone::DarkLeaf);
            }
        }
        10 => {
            // A ball of crystal with mist and a star in it.
            let foot = way(&[(0.36, -0.5), (0.3, -0.34), (0.6, -0.12), (0.66, 0.0), (0.0, 0.0)]);
            body(p, O, &foot, Tone::Gold, 0.045);
            let middle = pos2(0.0, -1.1);
            disc(p, middle, 0.74, Tone::Ice, 0.05);
            for (y, s) in [(-0.82, 1.0), (-1.04, -1.0)] {
                let mist = [(-0.5 * s, y), (-0.2 * s, y - 0.12), (0.1 * s, y + 0.04), (0.36 * s, y - 0.08)];
                p.line(&soft(&mist), 0.1, Tone::Purple);
            }
            spark(p, 0.06, -1.3, 0.25);
            p.line(&arc(middle, Vec2::splat(0.58), -1.5, -0.6), 0.07, Tone::Snow);
            p.shape(&Pen::oval(pos2(0.0, -0.42), vec2(0.42, 0.09)), Tone::Gold, 0.04);
            for x in [-0.25, 0.0, 0.25] {
                disc(p, pos2(x, -0.1), 0.055, Tone::Lava, 0.02);
            }
        }
        11 => {
            // The tower of a sorcerer in a thunderstorm.
            let rock = way(&[(0.34, -0.42), (0.52, -0.2), (0.8, -0.12), (0.98, 0.08), (0.0, 0.1)]);
            body(p, O, &rock, Tone::DarkRock, 0.045);
            p.tower(pos2(0.34, -0.3), 0.28, 0.62, Some(Tone::Purple));
            p.tower(pos2(0.0, -0.3), 0.46, 1.15, Some(Tone::Purple));
            p.shape(&Pen::block(-0.31, -1.02, 0.62, 0.11), Tone::Wall, 0.03);
            p.area(&Pen::block(-0.07, -1.26, 0.14, 0.2), Tone::Gold);
            p.area(&Pen::block(-0.09, -0.52, 0.18, 0.24), Tone::Wood);
            bolt(p, place(-0.5, -2.1, 0.95, 0.12), 0.035);
            bolt(p, place(0.52, -2.1, 0.68, -0.15), 0.03);
            cloud(p, pos2(-0.34, -2.0), 0.58, Tone::Iron, 0.045);
            cloud(p, pos2(0.42, -2.04), 0.5, Tone::Iron, 0.045);
        }
        12 => {
            // An open book of spells; its signs rise out of it.
            for s in [-1.0, 1.0] {
                let cover = [(0.0, -0.4), (s * 1.06, -0.58), (s * 1.2, 0.36), (0.0, 0.48)];
                p.shape(&way(&cover), Tone::Purple, 0.045);
                let top = soft(&[(0.0, -0.42), (s * 0.35, -0.62), (s * 0.98, -0.58)]);
                let low = soft(&[(s * 1.1, 0.22), (s * 0.42, 0.18), (0.0, 0.38)]);
                p.shape(&[top, low].concat(), if s < 0.0 { Tone::Snow } else { Tone::Wall }, 0.04);
            }
            for i in 0..5 {
                let y = -0.42 + i as f32 * 0.13;
                p.line(&soft(&[(-0.9, y), (-0.5, y - 0.03), (-0.16, y + 0.1)]), 0.035, Tone::Soft);
            }
            p.ring(&Pen::oval(pos2(0.54, -0.2), vec2(0.3, 0.24)), 0.035, Tone::Roof);
            p.ring(&star(pos2(0.54, -0.2), 0.25, 0.45, 5), 0.03, Tone::Roof);
            p.line(&soft(&[(-0.02, -0.5), (-0.3, -0.8), (0.24, -1.05), (0.0, -1.35)]), 0.05, Tone::Purple);
            for (x, y, r) in [
                (0.02, -1.42, 0.26),
                (-0.5, -1.02, 0.17),
                (0.52, -1.0, 0.2),
                (-0.34, -1.5, 0.11),
                (0.46, -1.46, 0.12),
            ] {
                spark(p, x, y, r);
            }
        }
        13 => {
            // Lights that lead astray in the swamp.
            let floor = p.blob(O, vec2(1.3, 0.42), 0.16, 50);
            p.area(&floor, Tone::Marsh);
            p.area(&Pen::oval(pos2(0.12, 0.06), vec2(0.9, 0.22)), Tone::Deep);
            p.waves(pos2(0.12, 0.1), vec2(0.6, 0.1), 5, 0.14, Tone::Foam);
            let tree = [
                (0.13, vec![(-0.86, 0.06), (-0.82, -0.5), (-0.92, -0.95), (-0.74, -1.4)]),
                (0.07, vec![(-0.84, -0.6), (-0.6, -0.9), (-0.5, -1.25)]),
                (0.07, vec![(-0.9, -0.9), (-1.12, -1.1), (-1.2, -1.36)]),
                (0.05, vec![(-0.6, -0.9), (-0.36, -0.98)]),
            ];
            for (more, color) in [(0.06, Tone::Ink), (0.0, Tone::DarkEarth)] {
                tree.iter().for_each(|(width, way)| p.line(&soft(way), width + more, color));
            }
            for (x, y, size) in [(-0.24, -0.2, 0.62), (0.3, -0.5, 0.8), (0.76, -0.14, 0.54)] {
                let light = [
                    (0.0, 0.0),
                    (0.3, -0.14),
                    (0.3, -0.46),
                    (0.44, -0.72),
                    (0.14, -0.66),
                    (0.2, -1.12),
                    (-0.1, -0.78),
                    (-0.24, -0.9),
                    (-0.24, -0.56),
                    (-0.34, -0.4),
                    (-0.26, -0.1),
                ];
                p.shape(&place(x, y, size, 0.0).closed(&light), Tone::Sea, 0.03);
                p.area(&place(x, y - size * 0.05, size * 0.6, 0.0).closed(&light), Tone::Snow);
                p.area(&Pen::oval(pos2(x, 0.08), vec2(size * 0.3, 0.035)), Tone::Ice);
            }
            for (x, high) in [(0.98, 0.7), (1.1, 0.88), (1.2, 0.6)] {
                p.line(&[pos2(x, 0.16), pos2(x + 0.04, 0.16 - high)], 0.035, Tone::DarkLeaf);
                p.area(&Pen::oval(pos2(x + 0.04, 0.16 - high), vec2(0.045, 0.13)), Tone::Wood);
            }
            p.tuft(pos2(-0.6, 0.24), 0.26, Tone::DarkLeaf);
            p.tuft(pos2(0.45, 0.32), 0.24, Tone::DarkLeaf);
        }
        14 => {
            // A gate to the stars: a ring of metal with another sky in it.
            let middle = pos2(0.0, -0.86);
            disc(p, middle, 1.0, Tone::Iron, 0.05);
            p.shape(&Pen::oval(middle, Vec2::splat(0.72)), Tone::Blue, 0.045);
            let band: Vec<_> = [(-0.62, -0.62), (-0.1, -0.84), (0.5, -1.28)].into();
            p.line(&soft(&band), 0.2, Tone::Purple);
            for (x, y, r) in [(-0.3, -1.2, 0.17), (0.26, -0.6, 0.2), (0.16, -1.34, 0.11), (-0.34, -0.5, 0.1)]
            {
                p.area(&star(middle + vec2(x, y + 0.86), r, 0.3, 4), Tone::Gold);
            }
            for (x, y) in [(-0.5, -0.9), (0.46, -0.98), (0.0, -0.98), (-0.06, -0.52), (-0.02, -1.48)] {
                dot(p, pos2(x, y), 0.035, Tone::Snow);
            }
            for i in -3..=3 {
                let at = hand(middle, 0.86, i as f32 * 0.76);
                p.shape(&star(at, 0.11, 0.7, 4), if i == 0 { Tone::Lava } else { Tone::Gold }, 0.03);
            }
            steps(p, 0.85);
        }
        _ => {
            // A potion, and a smaller one beside it.
            let small = way(&[(0.1, -0.85), (0.1, -0.62), (0.24, -0.5), (0.24, 0.0), (0.0, 0.0)]);
            p.shape(&Pen::block(0.59, -1.0, 0.2, 0.2), Tone::Earth, 0.035);
            body(p, pos2(0.69, 0.0), &small, Tone::Ice, 0.045);
            let green = way(&[(0.22, -0.36), (0.22, -0.02), (0.0, -0.02)]);
            p.area(&both(pos2(0.69, 0.0), &green), Tone::Leaf);
            let middle = pos2(-0.2, -0.58);
            let neck = way(&[(-0.02, -1.55), (-0.02, -1.12)]);
            let round = arc(middle, Vec2::splat(0.58), 0.32, TAU - 0.32);
            let edge = [&neck[..], &round, &way(&[(-0.38, -1.12), (-0.38, -1.55)])].concat();
            p.shape(&Pen::block(-0.34, -1.74, 0.28, 0.24), Tone::Earth, 0.04);
            p.under(&edge, Tone::Ice);
            p.area(&arc(middle, Vec2::splat(0.52), 1.35, TAU - 1.35), Tone::Purple);
            p.area(
                &[
                    arc(middle, Vec2::splat(0.52), 1.35, 3.3),
                    soft(&[(-0.2, -0.1), (0.08, -0.35), (0.1, -0.68)]),
                ]
                .concat(),
                Tone::Blue,
            );
            p.ring(&edge, 0.05, Tone::Ink);
            p.shape(&Pen::block(-0.44, -1.58, 0.48, 0.1), Tone::Ice, 0.04);
            for (x, y, r) in
                [(-0.36, -0.42, 0.08), (-0.14, -0.3, 0.05), (-0.18, -0.58, 0.06), (-0.22, -0.86, 0.04)]
            {
                dot(p, pos2(x, y), r, Tone::Snow);
            }
            p.line(&arc(middle, Vec2::splat(0.43), -1.25, -0.5), 0.06, Tone::Snow);
        }
    }
    pen.part = [1.0, 0.7, 0.8, 1.0, 0.6, 0.6, 0.6, 0.8, 0.9, 0.7, 0.5, 1.0, 0.6, 1.0, 1.0, 0.45][n.min(15)];
    pen.done()
}
