//! Battles: the engines of a siege, and the signs of a fight.

use super::army_props::*;
use super::battle_more::more;
use super::pen::{Art, Pen};
use crate::theme::Tone;
use eframe::egui::{Vec2, pos2, vec2};

pub fn battle(n: usize) -> Art {
    let mut pen = Pen::new(143, n);
    let p = &mut pen;
    let s = Spot::new(0.0, 0.0, 1.0, 0.045);
    match n {
        0 => {
            // Two swords, crossed.
            p.part = 0.5;
            for s in [Spot::new(-0.72, 0.72, 1.0, 0.055).left(), Spot::new(0.72, 0.72, 1.0, 0.055)] {
                let s = s.turned(0.785);
                s.shape(p, &[(-0.11, 0.0), (-0.09, 1.75), (0.0, 2.0), (0.09, 1.75), (0.11, 0.0)], Tone::Snow);
                s.area(p, &[(0.01, 0.0), (0.01, 1.93), (0.07, 1.74), (0.085, 0.0)], Tone::Iron);
                s.bar(p, &[(0.0, 0.0), (0.0, -0.42)], 0.13, Tone::Roof);
                for y in [-0.14, -0.26] {
                    s.line(p, &[(-0.06, y), (0.06, y - 0.05)], 0.7);
                }
                s.shape(
                    p,
                    &[(-0.38, 0.1), (-0.4, -0.04), (0.0, -0.08), (0.4, -0.04), (0.38, 0.1), (0.0, 0.04)],
                    Tone::Gold,
                );
                s.disc(p, 0.0, -0.48, 0.12, Tone::Gold);
            }
        }
        1 => trebuchet(p, s),
        2 => {
            // A catapult on wheels, its arm up.
            p.part = 0.7;
            wheel(p, s.to(0.8, 0.34), 0.28, 6, 0.045);
            s.bar(p, &[(0.5, 0.5), (0.36, 1.45)], 0.14, Tone::DarkEarth);
            s.bar(p, &[(-0.42, 0.62), (0.18, 1.5), (0.3, 1.9)], 0.12, Tone::Earth);
            let cup = s.inner(0.36, 2.02, 1.0).turned(-0.5);
            cup.disc(p, 0.0, 0.16, 0.2, Tone::Rock);
            cup.shape(p, &[(-0.3, 0.14), (-0.18, -0.1), (0.18, -0.1), (0.3, 0.14)], Tone::Wood);
            s.bar(p, &[(1.0, 0.5), (0.52, 1.42)], 0.1, Tone::Wood);
            s.bar(p, &[(0.34, 0.5), (0.34, 1.5)], 0.14, Tone::Wood);
            s.bar(p, &[(0.16, 1.46), (0.58, 1.46)], 0.2, Tone::Roof);
            s.bar(p, &[(-1.15, 0.52), (1.15, 0.52)], 0.24, Tone::Wood);
            // The twisted rope that drives it, the winch behind.
            s.disc(p, -0.42, 0.6, 0.2, Tone::Dune);
            s.line(p, &[(-0.54, 0.7), (-0.3, 0.5)], 1.0);
            s.line(p, &[(-0.54, 0.5), (-0.3, 0.7)], 1.0);
            s.disc(p, -1.0, 0.62, 0.13, Tone::Dune);
            s.line(p, &[(-1.18, 0.85), (-0.82, 0.4)], 1.5);
            s.line(p, &[(-0.9, 0.66), (0.0, 1.22)], 0.9);
            for x in [-0.78, 0.68] {
                wheel(p, s.to(x, 0.32), 0.32, 6, 0.045);
            }
            for (x, y) in [(1.28, 0.13), (1.56, 0.13), (1.42, 0.36)] {
                s.disc(p, x, y, 0.15, Tone::Rock);
            }
        }
        3 => siege_tower(p, s),
        4 => {
            // A ram under its roof.
            p.part = 0.8;
            for x in [-0.9, 0.9] {
                s.bar(p, &[(x, 0.4), (x * 0.94, 1.5)], 0.12, Tone::DarkEarth);
            }
            s.bar(p, &[(-1.1, 0.42), (1.1, 0.42)], 0.16, Tone::DarkEarth);
            for x in [-0.6, 0.6] {
                s.line(p, &[(x, 1.5), (x - 0.06, 0.9)], 1.6);
            }
            s.bar(p, &[(-1.45, 0.82), (1.35, 0.94)], 0.25, Tone::Earth);
            for x in [-0.66, 0.54] {
                let y = 0.88 + x * 0.043;
                s.line(p, &[(x, y - 0.12), (x, y + 0.12)], 2.4);
            }
            // The head of iron.
            s.shape(
                p,
                &[
                    (1.28, 1.12),
                    (1.5, 1.16),
                    (1.66, 1.12),
                    (1.96, 0.97),
                    (1.66, 0.8),
                    (1.5, 0.76),
                    (1.28, 0.78),
                ],
                Tone::Iron,
            );
            s.line(p, &[(1.5, 1.14), (1.5, 0.78)], 1.0);
            for x in [-0.34, 0.24] {
                s.bar(p, &[(x, 0.42), (x, 0.74)], 0.08, Tone::Wood);
            }
            for x in [-0.85, 0.0, 0.85] {
                wheel(p, s.to(x, 0.3), 0.3, 6, 0.045);
            }
            s.shape(p, &[(-1.35, 1.3), (-0.95, 2.0), (0.95, 2.0), (1.35, 1.3)], Tone::Autumn);
            s.area(p, &[(0.72, 1.34), (0.56, 1.96), (0.93, 1.96), (1.28, 1.34)], Tone::Roof);
            s.line(p, &[(-1.15, 1.64), (1.15, 1.64)], 0.9);
            for x in [-0.8, -0.27, 0.27, 0.8] {
                s.line(p, &[(x * 1.1, 1.32), (x, 1.64)], 0.9);
            }
            for x in [-0.5, 0.0, 0.5] {
                s.line(p, &[(x, 1.66), (x * 0.92, 1.98)], 0.9);
            }
        }
        5 => {
            // A ballista: a giant crossbow on its stand.
            p.part = 0.6;
            for x in [-0.55, 0.55] {
                s.bar(p, &[(0.0, 0.95), (x, 0.0)], 0.11, Tone::DarkEarth);
            }
            s.bar(p, &[(-0.38, 0.32), (0.38, 0.32)], 0.08, Tone::DarkEarth);
            s.bar(p, &[(0.0, 0.1), (0.0, 1.1)], 0.16, Tone::Wood);
            let b = s.inner(0.0, 1.1, 1.0).turned(0.35);
            b.bar(p, &[(-1.2, 0.0), (0.75, 0.0)], 0.2, Tone::Wood);
            p.line(&b.all(&[(0.2, 1.05), (-0.62, 0.06), (0.2, -0.95)]), 0.045, Tone::Ink);
            for k in [1.0, -0.92] {
                let limb = b.all(&[(0.56, 0.2 * k), (0.5, 0.62 * k), (0.2, 1.08 * k)]);
                bar(p, &Pen::smooth(&limb), 0.1, Tone::Earth, 0.045);
                b.shape(
                    p,
                    &[(0.38, 0.1 * k), (0.38, 0.36 * k), (0.74, 0.36 * k), (0.74, 0.1 * k)],
                    Tone::Dune,
                );
                b.line(p, &[(0.5, 0.12 * k), (0.5, 0.34 * k)], 0.9);
                b.line(p, &[(0.62, 0.12 * k), (0.62, 0.34 * k)], 0.9);
            }
            b.bar(p, &[(-0.62, 0.05), (1.2, 0.05)], 0.075, Tone::Sand);
            b.shape(p, &[(1.14, 0.17), (1.55, 0.05), (1.14, -0.07)], Tone::Iron);
            b.shape(p, &[(-0.62, 0.08), (-0.7, 0.24), (-0.4, 0.2), (-0.26, 0.08)], Tone::Roof);
            b.disc(p, -1.08, 0.0, 0.16, Tone::Dune);
            b.line(p, &[(-1.28, 0.22), (-0.88, -0.22)], 1.6);
        }
        6 => {
            // Three guns that fire, a gunner at each.
            let look = Look { hat: Hat::Tricorne, coat: Tone::Roof, legs: Tone::Wall, trim: Tone::Roof };
            for i in 0..3 {
                let s = s.inner(i as f32 * -0.5, 1.5 - i as f32 * 0.75, 1.0);
                smoke(p, s, &[(1.05, 0.68, 0.16), (1.28, 0.8, 0.22), (1.55, 0.74, 0.17)], Tone::Snow);
                let m = s.inner(-0.62, 0.12, 0.95);
                man(p, m, look);
                cannon(p, s, if i == 1 { Tone::Coal } else { Tone::Iron });
                m.bar(p, &[(0.2, 0.72), (0.66, 0.66)], 0.035, Tone::Wood);
                arm(p, m, &[(0.0, 0.66), (0.12, 0.54), (0.28, 0.72)], Tone::Roof);
            }
            for (x, y) in [(0.62, 0.08), (0.84, 0.08), (1.06, 0.08), (0.73, 0.26), (0.95, 0.26), (0.84, 0.44)]
            {
                s.disc(p, x - 0.3, y - 0.02, 0.11, Tone::Coal);
            }
        }
        7 => breach(p, s),
        _ => more(p, n),
    }
    pen.done()
}

fn trebuchet(p: &mut Pen, s: Spot) {
    p.part = 0.9;
    // The long arm, the sling and its stone.
    p.line(&s.all(&[(-1.3, 2.62), (-1.78, 2.2), (-1.72, 1.9)]), 0.04, Tone::Ink);
    p.line(&s.all(&[(-1.3, 2.62), (-1.5, 2.1), (-1.72, 1.9)]), 0.04, Tone::Ink);
    s.disc(p, -1.72, 1.9, 0.17, Tone::Rock);
    for x in [-0.66, 0.5] {
        s.bar(p, &[(x + 0.16, 0.12), (0.06, 1.66)], 0.1, Tone::DarkEarth);
    }
    s.bar(p, &[(0.56, 1.15), (0.0, 1.6), (-1.32, 2.66)], 0.13, Tone::Earth);
    for (x, y) in [(-0.5, 2.0), (-0.9, 2.32)] {
        s.line(p, &[(x - 0.05, y - 0.07), (x + 0.05, y + 0.07)], 2.0);
    }
    // The weight.
    s.line(p, &[(0.56, 1.15), (0.3, 0.9)], 1.4);
    s.line(p, &[(0.56, 1.15), (0.84, 0.9)], 1.4);
    s.shape(p, &[(0.22, 0.9), (0.3, 0.38), (0.84, 0.38), (0.92, 0.9)], Tone::DarkRock);
    s.area(p, &[(0.66, 0.41), (0.68, 0.87), (0.88, 0.87), (0.81, 0.41)], Tone::Soft);
    s.line(p, &[(0.25, 0.64), (0.88, 0.64)], 1.2);
    for x in [-0.72, 0.78] {
        s.bar(p, &[(x, 0.08), (0.0, 1.66)], 0.13, Tone::Wood);
    }
    s.bar(p, &[(-0.44, 0.66), (0.1, 0.66)], 0.08, Tone::Wood);
    s.disc(p, 0.0, 1.6, 0.13, Tone::Iron);
    s.bar(p, &[(-1.3, 0.08), (1.1, 0.08)], 0.17, Tone::Wood);
    s.disc(p, -0.98, 0.3, 0.17, Tone::Dune);
    s.line(p, &[(-1.2, 0.5), (-0.76, 0.1)], 1.6);
    s.line(p, &[(-1.2, 0.1), (-0.76, 0.5)], 1.6);
}

fn siege_tower(p: &mut Pen, s: Spot) {
    let look = Look { hat: Hat::Cone, coat: Tone::Blue, legs: Tone::Earth, trim: Tone::Blue };
    flag(p, s.inner(-0.4, 2.7, 0.8), Tone::Gold);
    for x in [-0.15, 0.25] {
        let m = s.inner(x, 2.4, 0.75);
        spear(p, m, (0.22, 0.3), (0.3, 1.3), 0.2);
        body(p, m, look);
    }
    // The bridge that falls on the wall.
    s.bar(p, &[(0.56, 1.72), (1.4, 1.84)], 0.1, Tone::Wood);
    s.line(p, &[(0.5, 2.35), (1.34, 1.88)], 1.2);
    s.shape(p, &[(-0.86, 0.3), (-0.6, 2.6), (0.56, 2.6), (0.82, 0.3)], Tone::Earth);
    s.area(p, &[(0.36, 0.33), (0.26, 2.57), (0.54, 2.57), (0.79, 0.33)], Tone::DarkEarth);
    for (y, half) in [(0.85, 0.79), (1.45, 0.73), (2.05, 0.66)] {
        s.bar(p, &[(-half, y), (half - 0.04, y)], 0.1, Tone::Wood);
    }
    for (x, y) in [(-0.42, 1.0), (0.1, 1.0), (-0.38, 2.18), (0.1, 2.18)] {
        s.shape(p, &[(x, y), (x, y + 0.22), (x + 0.14, y + 0.22), (x + 0.14, y)], Tone::Ink);
    }
    // One who storms out of the door.
    s.shape(p, &[(0.1, 1.5), (0.1, 2.0), (0.52, 2.0), (0.54, 1.5)], Tone::Ink);
    for x in [-0.5, -0.24] {
        s.line(p, &[(x - 0.04, 0.34), (x + 0.04, 0.8)], 1.2);
    }
    for y in [0.46, 0.62] {
        s.line(p, &[(-0.52, y), (-0.24, y)], 1.0);
    }
    let m = s.inner(0.82, 1.78, 0.62);
    man(p, m, look);
    sword(p, m, (0.4, 0.84), (0.66, 1.3), 0.035);
    arm(p, m, &[(0.0, 0.66), (0.2, 0.68), (0.38, 0.82)], Tone::Blue);
    for i in 0..4 {
        let x = -0.68 + i as f32 * 0.34;
        s.shape(p, &[(x, 2.56), (x, 2.8), (x + 0.2, 2.8), (x + 0.2, 2.56)], Tone::Earth);
    }
    s.bar(p, &[(-0.98, 0.34), (0.94, 0.34)], 0.14, Tone::Wood);
    for x in [-0.62, 0.58] {
        wheel(p, s.to(x, 0.26), 0.26, 6, 0.045);
    }
}

/// A town wall, shot to pieces, and the first who climbs in.
fn breach(p: &mut Pen, s: Spot) {
    smoke(p, s, &[(-0.1, 1.05, 0.22), (0.2, 1.3, 0.28), (-0.12, 1.6, 0.2), (0.16, 1.85, 0.15)], Tone::Smoke);
    teeth(p, -1.9, -1.3, 1.1, 4, Tone::Wall, 0.045);
    teeth(p, 1.0, -1.3, 0.9, 3, Tone::Wall, 0.045);
    let left = [
        (-1.9, 0.0),
        (-1.9, 1.3),
        (-0.72, 1.3),
        (-0.62, 1.12),
        (-0.74, 0.96),
        (-0.48, 0.8),
        (-0.54, 0.6),
        (-0.3, 0.4),
        (-0.2, 0.0),
    ];
    let right = [
        (1.9, 0.0),
        (1.9, 1.3),
        (0.92, 1.3),
        (0.84, 1.08),
        (0.94, 0.9),
        (0.66, 0.74),
        (0.7, 0.5),
        (0.44, 0.34),
        (0.4, 0.0),
    ];
    s.shape(p, &left, Tone::Wall);
    s.shape(p, &right, Tone::Wall);
    // The thickness of the wall shows in the gap.
    s.shape(
        p,
        &[
            (-0.72, 1.3),
            (-0.62, 1.12),
            (-0.74, 0.96),
            (-0.48, 0.8),
            (-0.54, 0.6),
            (-0.3, 0.4),
            (-0.2, 0.0),
            (0.0, 0.0),
            (-0.1, 0.44),
            (-0.34, 0.64),
            (-0.28, 0.86),
            (-0.54, 1.02),
            (-0.46, 1.3),
        ],
        Tone::DarkRock,
    );
    for x in [-1.3, 1.45] {
        bricks(p, s.to(x, 0.68), vec2(0.42, 0.45), 7, 0.1, 0.03);
    }
    for (x, y, r) in [
        (-0.5, 0.05, 0.2),
        (0.75, 0.05, 0.22),
        (0.45, 0.2, 0.2),
        (-0.14, 0.12, 0.22),
        (0.16, 0.24, 0.2),
        (0.14, -0.02, 0.24),
        (-0.78, -0.08, 0.14),
        (0.5, -0.1, 0.16),
        (1.1, -0.08, 0.13),
        (-0.28, -0.14, 0.13),
    ] {
        let tone = if r > 0.19 { Tone::Rock } else { Tone::Wall };
        let edge = p.blob(s.to(x, y), Vec2::new(r, r * 0.75), 0.3, 9);
        p.shape(&edge, tone, 0.04);
    }
    let m = s.inner(0.1, 0.4, 0.85);
    flag(p, m.inner(0.28, 0.5, 1.15).turned(-0.15), Tone::Roof);
    man(p, m, Look { hat: Hat::Kettle, coat: Tone::Roof, legs: Tone::Earth, trim: Tone::Roof });
    arm(p, m, &[(0.0, 0.66), (0.12, 0.56), (0.3, 0.68)], Tone::Roof);
    p.stone(pos2(-1.2, 0.05), 0.12, Tone::Rock);
}
