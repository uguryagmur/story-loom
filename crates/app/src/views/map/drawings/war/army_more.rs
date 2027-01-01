//! The other half of the armies.

use super::army_props::*;
use super::pen::{Pen, shade};
use crate::theme::Tone;
use eframe::egui::{Vec2, pos2};
use std::f32::consts::PI;

pub fn more(p: &mut Pen, n: usize) {
    match n {
        8 => {
            // A chariot with driver and archer.
            let s = Spot::new(0.0, 0.0, 1.0, 0.045);
            horse(p, s.inner(1.62, 0.16, 1.0), Gait::Gallop, Tone::Earth, Tone::Coal);
            horse(p, s.inner(1.45, 0.0, 1.0), Gait::Gallop, Tone::Snow, Tone::Rock);
            s.bar(p, &[(0.1, 0.46), (0.8, 0.6), (1.72, 0.86)], 0.06, Tone::Wood);
            let men = [(-0.34, Hat::Greek, Tone::Roof), (0.06, Hat::Hair, Tone::Wall)];
            for (x, hat, coat) in men {
                let trim = if hat == Hat::Hair { Tone::Coal } else { Tone::Roof };
                body(p, s.inner(x, 0.56, 1.0), Look { hat, coat, legs: Tone::Skin, trim });
            }
            p.line(&s.all(&[(0.34, 1.12), (1.3, 1.14), (2.2, 1.1)]), 0.03, Tone::Ink);
            arm(p, s, &[(0.06, 1.22), (0.14, 1.02), (0.36, 1.12)], Tone::Skin);
            spear(p, s, (-0.85, 1.25), (0.55, 1.78), 0.18);
            arm(p, s, &[(-0.36, 1.22), (-0.56, 1.14), (-0.5, 1.38)], Tone::Skin);
            let side = [(-0.62, 0.44), (-0.6, 0.72), (-0.1, 0.78), (0.2, 1.06), (0.34, 1.04), (0.32, 0.44)];
            s.shape(p, &side, Tone::Roof);
            s.area(p, &[(-0.58, 0.47), (-0.58, 0.55), (0.3, 0.55), (0.3, 0.47)], Tone::Gold);
            wheel(p, s.to(-0.16, 0.37), 0.37, 6, 0.045);
        }
        9 => {
            // Musketeers in line, they fire.
            let look = Look { hat: Hat::Tricorne, coat: Tone::Blue, legs: Tone::Wall, trim: Tone::Coal };
            for i in 0..4 {
                let s = Spot::new(i as f32 * -0.34, i as f32 * 0.3, 1.0, 0.04);
                let balls = [(1.24, 0.72, 0.13), (1.42, 0.8, 0.17), (1.62, 0.76, 0.12)];
                smoke(p, s, &balls, Tone::Snow);
                man(p, s, look);
                s.line(p, &[(-0.14, 0.72), (0.14, 0.34)], 1.0);
                s.shape(p, &[(0.04, 0.66), (0.06, 0.74), (0.3, 0.75), (0.34, 0.68)], Tone::Wood);
                s.bar(p, &[(0.26, 0.72), (1.06, 0.72)], 0.05, Tone::Iron);
                s.line(p, &[(1.05, 0.74), (1.2, 0.74)], 0.8);
                arm(p, s, &[(-0.02, 0.66), (0.22, 0.56), (0.5, 0.68)], Tone::Blue);
            }
        }
        10 => {
            // The drummer and the colours.
            p.part = 0.6;
            let look = Look { hat: Hat::Shako, coat: Tone::Roof, legs: Tone::Wall, trim: Tone::Snow };
            let s = Spot::new(0.0, 0.0, 1.0, 0.035);
            let s = s.inner(-0.2, 0.0, 1.0);
            s.bar(p, &[(0.33, 0.36), (0.33, 2.04)], 0.045, Tone::Wood);
            let cloth = [
                (0.33, 2.0),
                (0.62, 2.06),
                (0.94, 1.94),
                (1.3, 2.0),
                (1.32, 1.36),
                (0.96, 1.3),
                (0.66, 1.4),
                (0.33, 1.34),
            ];
            p.shape(&s.all(&cloth), Tone::Gold, s.ink);
            s.area(p, &[(0.82, 1.9), (1.04, 1.66), (0.82, 1.44), (0.6, 1.68)], Tone::Blue);
            man(p, s, look);
            arm(p, s, &[(-0.02, 0.66), (0.08, 0.46), (0.33, 0.46)], Tone::Roof);
            arm(p, s, &[(0.06, 0.68), (0.2, 0.6), (0.33, 0.68)], Tone::Roof);
            let d = s.inner(0.82, 0.0, 1.0);
            man(p, d, look);
            d.line(p, &[(-0.12, 0.74), (0.2, 0.44)], 2.0);
            d.shape(p, &[(0.08, 0.16), (0.08, 0.46), (0.46, 0.46), (0.46, 0.16)], Tone::Blue);
            d.line(p, &[(0.08, 0.18), (0.18, 0.44), (0.27, 0.18), (0.36, 0.44), (0.46, 0.18)], 0.7);
            for y in [0.17, 0.46] {
                d.bar(p, &[(0.06, y), (0.48, y)], 0.05, Tone::Snow);
            }
            for (x, y) in [(0.22, 0.62), (0.34, 0.68)] {
                d.line(p, &[(x, y), (x + 0.12, 0.49)], 1.2);
            }
            arm(p, d, &[(-0.02, 0.66), (0.04, 0.5), (0.22, 0.6)], Tone::Roof);
            arm(p, d, &[(0.08, 0.68), (0.2, 0.62), (0.34, 0.68)], Tone::Roof);
        }
        11 => {
            // A covered wagon of the baggage train.
            let s = Spot::new(0.0, 0.0, 1.0, 0.045);
            horse(p, s.inner(1.72, 0.0, 0.95), Gait::Walk, Tone::Earth, Tone::DarkEarth);
            s.shape(p, &[(1.98, 1.02), (2.12, 0.98), (2.06, 0.58), (1.94, 0.58)], Tone::Roof);
            s.bar(p, &[(0.7, 0.52), (2.0, 0.72)], 0.05, Tone::Wood);
            body(
                p,
                s.inner(0.62, 0.55, 0.85),
                Look { hat: Hat::Hood, coat: Tone::Earth, legs: Tone::Earth, trim: Tone::DarkLeaf },
            );
            p.line(&s.all(&[(0.94, 1.08), (1.4, 1.12), (2.45, 1.08)]), 0.03, Tone::Ink);
            arm(p, s, &[(0.62, 1.1), (0.72, 0.96), (0.94, 1.08)], Tone::Earth);
            let cover = [
                (-0.84, 0.72),
                (-1.02, 1.3),
                (-0.8, 1.62),
                (-0.2, 1.54),
                (0.36, 1.66),
                (0.54, 1.3),
                (0.42, 0.72),
            ];
            p.shape(&Pen::smooth(&s.all(&cover)), Tone::Wall, s.ink);
            s.area(p, &[(0.1, 0.72), (0.18, 1.56), (0.36, 1.6), (0.49, 1.3), (0.4, 0.72)], Tone::Rock);
            for x in [-0.46, 0.0] {
                s.line(p, &[(x, 0.74), (x - 0.06, 1.2), (x + 0.02, 1.56)], 0.8);
            }
            s.shape(p, &[(-0.98, 0.48), (-1.04, 0.84), (0.7, 0.84), (0.66, 0.48)], Tone::Wood);
            s.line(p, &[(-0.98, 0.66), (0.66, 0.66)], 0.8);
            for x in [-0.66, 0.36] {
                wheel(p, s.to(x, 0.34), 0.34, 8, 0.045);
            }
        }
        12 => {
            // Soldiers of today: one kneels, two stand behind him.
            p.part = 0.8;
            let look = Look { hat: Hat::Steel, coat: Tone::Marsh, legs: Tone::Marsh, trim: Tone::Coal };
            for (x, y, low) in [(-0.55, 0.14, false), (0.1, 0.18, false), (0.62, 0.0, true)] {
                let s = Spot::new(x, -y, 1.0, 0.035);
                let a = if low { s.inner(0.0, -0.18, 1.0) } else { s };
                a.shape(p, &[(-0.1, 0.72), (-0.36, 0.7), (-0.38, 0.38), (-0.12, 0.36)], Tone::DarkEarth);
                if low {
                    kneeling(p, s, look)
                } else {
                    man(p, s, look)
                }
                rifle(p, a);
            }
        }
        13 => {
            // A general on his rearing horse, sabre up.
            p.part = 0.7;
            let s = Spot::new(0.0, 0.0, 1.0, 0.045).turned(0.5);
            horse(p, s, Gait::Rear, Tone::Snow, Tone::Rock);
            let coat = Look { hat: Hat::Bicorne, coat: Tone::Blue, legs: Tone::Wall, trim: Tone::Gold };
            let cloak = [
                (0.06, 1.42),
                (-0.2, 1.44),
                (-0.5, 1.28),
                (-0.92, 1.3),
                (-0.78, 1.02),
                (-0.84, 0.84),
                (-0.46, 0.94),
                (-0.14, 1.0),
            ];
            p.shape(&s.soft(&cloak), Tone::Roof, s.ink);
            rider(p, s, coat);
            sword(p, s, (0.5, 1.56), (0.98, 1.94), 0.03);
            arm(p, s, &[(0.03, 1.34), (0.24, 1.36), (0.46, 1.52)], Tone::Blue);
            s.area(p, &[(-0.1, 1.42), (-0.1, 1.35), (0.1, 1.35), (0.1, 1.42)], Tone::Gold);
        }
        14 => {
            // Markers on the map: wooden blocks with flags, and the way they go.
            let way: Vec<_> = (0..=14)
                .map(|i| i as f32 / 14.0)
                .map(|t| pos2(0.25 + t * 1.3, 0.1 - (t * PI).sin() * 0.75))
                .collect();
            p.line(&way, 0.19, Tone::Ink);
            p.line(&way, 0.11, Tone::Lava);
            p.shape(&[pos2(1.36, -0.06), pos2(1.76, -0.12), pos2(1.68, 0.34)], Tone::Lava, 0.04);
            marker(p, Spot::new(-0.25, -0.1, 1.0, 0.045), Tone::Roof, true);
            marker(p, Spot::new(-1.15, 0.75, 1.0, 0.045), Tone::Roof, false);
            marker(p, Spot::new(1.85, 1.0, 1.0, 0.045), Tone::Blue, false);
        }
        _ => horde(p),
    }
}

/// A rifle of today at the shoulder, and the arms that hold it.
fn rifle(p: &mut Pen, s: Spot) {
    s.shape(p, &[(-0.02, 0.58), (0.0, 0.72), (0.2, 0.74), (0.5, 0.74), (0.5, 0.66), (0.2, 0.64)], Tone::Coal);
    s.line(p, &[(0.5, 0.71), (0.78, 0.71)], 1.5);
    s.line(p, &[(0.34, 0.66), (0.38, 0.52)], 2.0);
    s.line(p, &[(0.2, 0.74), (0.22, 0.8), (0.34, 0.8)], 1.2);
    arm(p, s, &[(-0.03, 0.66), (0.08, 0.5), (0.22, 0.6)], Tone::Marsh);
    arm(p, s, &[(0.08, 0.64), (0.26, 0.52), (0.46, 0.64)], Tone::Marsh);
}

/// A block of wood with the sign of horse or foot on it and a pennant.
fn marker(p: &mut Pen, s: Spot, color: Tone, horse: bool) {
    s.shape(p, &[(-0.5, 0.42), (-0.32, 0.62), (0.68, 0.62), (0.5, 0.42)], Tone::Sand);
    s.shape(p, &[(0.5, 0.0), (0.5, 0.42), (0.68, 0.62), (0.68, 0.18)], shade(color));
    s.shape(p, &[(-0.5, 0.0), (-0.5, 0.42), (0.5, 0.42), (0.5, 0.0)], color);
    for way in
        [[(-0.36, 0.06), (0.36, 0.36)], [(-0.36, 0.36), (0.36, 0.06)]].iter().take(if horse { 1 } else { 2 })
    {
        p.line(&s.all(way), 0.05, Tone::Wall);
    }
    pennant(p, s.inner(0.05, 0.52, 0.85), color);
}

/// Orcs with axes and a ragged banner.
fn horde(p: &mut Pen) {
    let s = Spot::new(0.9, -0.3, 1.0, 0.04);
    s.bar(p, &[(0.0, 0.2), (0.0, 1.9)], 0.06, Tone::Wood);
    s.bar(p, &[(-0.42, 1.68), (0.42, 1.68)], 0.06, Tone::Wood);
    let rag = [
        (-0.34, 1.66),
        (0.34, 1.66),
        (0.36, 0.95),
        (0.2, 1.1),
        (0.1, 0.85),
        (-0.04, 1.06),
        (-0.2, 0.82),
        (-0.34, 1.02),
    ];
    s.shape(p, &rag, Tone::Coal);
    // A clawed paw on the cloth.
    s.area(p, &[(-0.12, 1.2), (0.0, 1.34), (0.12, 1.2), (0.0, 1.12)], Tone::Lava);
    for x in [-0.16, 0.0, 0.16] {
        s.area(p, &[(x - 0.04, 1.38), (x * 1.3, 1.56), (x + 0.04, 1.38)], Tone::Lava);
    }
    for (x, y, coat, tool) in [
        (-0.32, 0.3, Tone::DarkEarth, 2),
        (1.45, 0.3, Tone::Coal, 0),
        (0.0, 0.0, Tone::Coal, 0),
        (0.9, 0.0, Tone::DarkEarth, 2),
        (1.75, 0.0, Tone::Coal, 1),
    ] {
        let s = Spot::new(x, -y, 1.0, 0.04);
        let look = Look { hat: Hat::Orc, coat, legs: Tone::DarkLeaf, trim: Tone::Coal };
        let hand = (0.38, 0.72);
        match tool {
            0 => {
                // An axe.
                s.bar(p, &[(0.34, 0.5), (0.5, 1.28)], 0.05, Tone::Wood);
                s.shape(p, &[(0.44, 1.02), (0.7, 0.86), (0.78, 1.22), (0.5, 1.2)], Tone::Iron);
            }
            1 => {
                // A crooked blade.
                s.shape(p, &[(0.35, 0.7), (0.42, 1.0), (0.66, 1.3), (0.62, 0.98), (0.46, 0.68)], Tone::Iron);
            }
            _ => spear(p, s, (0.3, 0.2), (0.5, 1.45), 0.22),
        }
        man(p, s, look);
        s.bar(p, &[(0.0, 0.66), (0.2, 0.56), hand], 0.11, Tone::Leaf);
        p.shape(&round(s.to(hand.0, hand.1), Vec2::splat(0.06)), Tone::Leaf, s.ink);
        if tool != 1 {
            s.disc(p, -0.12, 0.44, 0.2, Tone::Wood);
            s.disc(p, -0.12, 0.44, 0.06, Tone::Iron);
        }
    }
}
