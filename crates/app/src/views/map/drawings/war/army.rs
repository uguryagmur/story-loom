//! Armies and those who fight in them, from the phalanx to the squad of today.

use super::army_more::more;
use super::army_props::*;
use super::pen::{Art, Pen};
use crate::theme::Tone;

pub fn army(n: usize) -> Art {
    let mut pen = Pen::new(141, n);
    let p = &mut pen;
    match n {
        0 => {
            // Three horsemen with lances and pennants.
            let s = Spot::new(0.0, 0.0, 1.0, 0.045);
            let look = Look { hat: Hat::Kettle, coat: Tone::Blue, legs: Tone::Earth, trim: Tone::Roof };
            for (x, y, color, mane) in [
                (1.6, 0.42, Tone::Rock, Tone::Coal),
                (0.8, 0.21, Tone::Autumn, Tone::DarkEarth),
                (0.0, 0.0, Tone::Earth, Tone::Coal),
            ] {
                let s = s.inner(x, y, 1.0);
                horse(p, s, Gait::Walk, color, mane);
                pennant(p, s.inner(0.26, 0.8, 1.5).turned(-0.08), Tone::Roof);
                rider(p, s, look);
                arm(p, s, &[(0.02, 1.34), (0.1, 1.12), (0.26, 1.16)], Tone::Blue);
            }
        }
        1 => {
            // A square of pikemen.
            let look = Look { hat: Hat::Kettle, coat: Tone::Roof, legs: Tone::Sand, trim: Tone::Roof };
            for row in 0..3 {
                for i in 0..5 {
                    let x = i as f32 * 0.5 + row as f32 * 0.2;
                    let s = Spot::new(x, row as f32 * 0.34, 1.0, 0.035);
                    spear(p, s, (0.22, 0.05), (0.42, 2.1), 0.17);
                    man(p, s, look);
                    arm(p, s, &[(-0.02, 0.66), (0.06, 0.48), (0.27, 0.56)], Tone::Roof);
                }
            }
        }
        2 => {
            // Three longbowmen who draw.
            let look = Look { hat: Hat::Hood, coat: Tone::DarkLeaf, legs: Tone::Earth, trim: Tone::Autumn };
            p.part = 0.8;
            for i in 0..3 {
                let s = Spot::new(i as f32 * 0.66, i as f32 * 0.24, 1.0, 0.035);
                man(p, s, look);
                s.bar(p, &[(-0.2, 0.4), (-0.3, 0.72)], 0.11, Tone::DarkEarth);
                let b = s.inner(0.0, 0.66, 1.0).turned(0.3);
                arm(p, b, &[(0.05, 0.0), (0.28, 0.0), (0.5, 0.0)], Tone::DarkLeaf);
                p.line(&b.all(&[(0.36, 0.56), (0.0, 0.02), (0.36, -0.56)]), 0.02, Tone::Ink);
                let bow = Pen::smooth(&b.all(&[
                    (0.34, 0.58),
                    (0.47, 0.34),
                    (0.52, 0.0),
                    (0.47, -0.34),
                    (0.34, -0.58),
                ]));
                p.line(&bow, 0.085, Tone::Ink);
                p.line(&bow, 0.035, Tone::Autumn);
                spear(p, b, (0.0, 0.02), (0.64, 0.02), 0.13);
                arm(p, b, &[(-0.05, -0.02), (-0.24, 0.05), (0.0, 0.02)], Tone::DarkLeaf);
            }
        }
        3 => {
            // A wall of round shields, spears above it.
            let look = Look { hat: Hat::Cone, coat: Tone::Earth, legs: Tone::DarkEarth, trim: Tone::Roof };
            for i in 0..5 {
                let s = Spot::new(i as f32 * 0.52, 0.0, 1.0, 0.04);
                spear(p, s, (0.24, 0.3), (0.34, 1.5), 0.2);
                man(p, s, look);
            }
            for i in 0..5 {
                let s = Spot::new(i as f32 * 0.52, 0.0, 1.0, 0.04);
                let color = [Tone::Roof, Tone::Gold, Tone::Blue, Tone::Gold, Tone::Roof][i];
                s.disc(p, 0.0, 0.42, 0.31, color);
                let q = s.inner(0.0, 0.42, 0.28);
                q.area(p, &[(0.0, 0.0), (-0.66, 0.66), (0.0, 0.95), (0.66, 0.66)], Tone::Wall);
                q.area(p, &[(0.0, 0.0), (-0.66, -0.66), (0.0, -0.95), (0.66, -0.66)], Tone::Wall);
                s.disc(p, 0.0, 0.42, 0.08, Tone::Iron);
            }
        }
        4 => {
            // A phalanx: spears forward, shield beside shield.
            let look = Look { hat: Hat::Greek, coat: Tone::Wall, legs: Tone::Skin, trim: Tone::Roof };
            for row in 0..2 {
                for i in 0..4 {
                    let s = Spot::new(i as f32 * 0.55 + row as f32 * -0.28, row as f32 * 0.3, 1.0, 0.038);
                    if row == 0 {
                        spear(p, s, (0.2, 0.3), (0.62, 1.75), 0.16);
                    }
                    man(p, s, look);
                }
            }
            for i in 0..4 {
                let s = Spot::new(i as f32 * 0.55 - 0.28, 0.3, 1.0, 0.038);
                let y = 0.84 - i as f32 * 0.15;
                spear(p, s, (0.0, y), (2.95 - i as f32 * 0.72, y + 0.04), 0.16);
                s.disc(p, 0.04, 0.45, 0.28, Tone::Gold);
                s.disc(p, 0.04, 0.45, 0.2, Tone::Roof);
                s.area(
                    p,
                    &[(-0.1, 0.34), (0.04, 0.6), (0.18, 0.34), (0.11, 0.34), (0.04, 0.47), (-0.03, 0.34)],
                    Tone::Wall,
                );
            }
        }
        5 => {
            // Legionaries behind their tall shields, among them the eagle and the cloth of the legion.
            let look = Look { hat: Hat::Roman, coat: Tone::Roof, legs: Tone::Skin, trim: Tone::Roof };
            let back = Spot::new(1.1, -0.18, 1.0, 0.04);
            back.bar(p, &[(0.0, 0.3), (0.0, 1.72)], 0.05, Tone::Wood);
            back.bar(p, &[(-0.3, 1.5), (0.3, 1.5)], 0.05, Tone::Gold);
            back.shape(p, &[(-0.25, 1.48), (0.25, 1.48), (0.25, 1.06), (-0.25, 1.06)], Tone::Roof);
            back.area(p, &[(-0.25, 1.14), (0.25, 1.14), (0.25, 1.08), (-0.25, 1.08)], Tone::Gold);
            let eagle = [
                (0.0, 1.68),
                (-0.12, 1.74),
                (-0.4, 2.1),
                (-0.14, 1.98),
                (-0.07, 1.96),
                (-0.05, 2.1),
                (0.05, 2.1),
                (0.14, 2.05),
                (0.07, 1.96),
                (0.14, 1.98),
                (0.4, 2.1),
                (0.12, 1.74),
            ];
            back.shape(p, &eagle, Tone::Gold);
            for i in [0, 1, 3, 4] {
                let s = Spot::new(i as f32 * 0.55, 0.0, 1.0, 0.04);
                spear(p, s, (0.27, 0.2), (0.33, 1.4), 0.17);
            }
            for i in 0..5 {
                let s = Spot::new(i as f32 * 0.55, 0.0, 1.0, 0.04);
                man(p, s, look);
                s.shape(p, &[(-0.23, 0.12), (-0.23, 0.68), (0.23, 0.68), (0.23, 0.12)], Tone::Roof);
                s.area(p, &[(-0.03, 0.15), (-0.03, 0.65), (0.03, 0.65), (0.03, 0.15)], Tone::Gold);
                for y in [0.18, 0.59] {
                    s.area(p, &[(-0.2, y), (-0.2, y + 0.04), (0.2, y + 0.04), (0.2, y)], Tone::Gold);
                }
                s.disc(p, 0.0, 0.4, 0.07, Tone::Iron);
            }
        }
        6 => {
            // A knight with his lance down, his horse in cloth.
            p.part = 0.7;
            let s = Spot::new(0.0, 0.0, 1.0, 0.045);
            horse(p, s, Gait::Gallop, Tone::Rock, Tone::Coal);
            let cloth = [
                (-0.52, 0.9),
                (-0.4, 1.0),
                (0.1, 1.0),
                (0.36, 1.2),
                (0.54, 1.44),
                (0.68, 1.42),
                (0.72, 1.16),
                (0.58, 1.02),
                (0.56, 0.5),
                (0.44, 0.38),
                (0.34, 0.5),
                (0.16, 0.38),
                (0.0, 0.5),
                (-0.18, 0.38),
                (-0.34, 0.5),
                (-0.52, 0.36),
                (-0.64, 0.5),
            ];
            s.shape(p, &cloth, Tone::Blue);
            for (x, y) in [(-0.38, 0.76), (-0.16, 0.6), (0.34, 0.68), (0.46, 1.06)] {
                s.area(p, &[(x, y + 0.08), (x + 0.06, y), (x, y - 0.08), (x - 0.06, y)], Tone::Gold);
            }
            p.area(&round(s.to(0.66, 1.3), eframe::egui::Vec2::splat(0.03)), Tone::Ink);
            let look = Look { hat: Hat::Great, coat: Tone::Iron, legs: Tone::Iron, trim: Tone::Roof };
            rider(p, s, look);
            s.bar(p, &[(-0.5, 1.2), (1.75, 1.3)], 0.06, Tone::Sand);
            s.shape(p, &[(1.72, 1.24), (1.72, 1.36), (1.98, 1.31)], Tone::Snow);
            s.shape(p, &[(0.34, 1.14), (0.34, 1.36), (0.46, 1.25)], Tone::Iron);
            s.bar(p, &[(0.02, 1.34), (0.04, 1.16), (0.3, 1.22)], 0.11, Tone::Iron);
            shield(p, s.inner(-0.05, 1.14, 0.21), Tone::Gold, Tone::Blue);
        }
        7 => elephant(p),
        _ => more(p, n),
    }
    pen.done()
}

/// A war elephant with a tower of spearmen.
fn elephant(p: &mut Pen) {
    let s = Spot::new(0.0, 0.0, 1.0, 0.045);
    let look = Look { hat: Hat::Cone, coat: Tone::Gold, legs: Tone::Earth, trim: Tone::Roof };
    for x in [-0.4, 0.14] {
        s.shape(p, &[(x - 0.15, 0.85), (x - 0.12, 0.0), (x + 0.14, 0.0), (x + 0.15, 0.85)], Tone::Soft);
    }
    s.bar(p, &[(-0.84, 1.3), (-0.98, 1.05), (-0.96, 0.7)], 0.06, Tone::DarkRock);
    let trunk = [
        (0.84, 1.3),
        (1.1, 1.2),
        (1.22, 0.8),
        (1.22, 0.42),
        (1.34, 0.28),
        (1.44, 0.4),
        (1.5, 0.32),
        (1.4, 0.14),
        (1.2, 0.16),
        (1.07, 0.38),
        (1.02, 0.75),
        (0.86, 0.9),
    ];
    let parts = [
        s.soft(&[
            (-0.85, 0.75),
            (-0.92, 1.2),
            (-0.6, 1.5),
            (0.0, 1.58),
            (0.45, 1.5),
            (0.6, 1.1),
            (0.45, 0.65),
            (-0.3, 0.58),
        ]),
        s.all(&[(-0.84, 0.9), (-0.76, 0.0), (-0.48, 0.0), (-0.44, 0.9)]),
        s.all(&[(0.26, 0.9), (0.32, 0.0), (0.6, 0.0), (0.6, 0.9)]),
        s.soft(&trunk),
        s.soft(&[(0.4, 1.4), (0.66, 1.68), (0.95, 1.6), (1.1, 1.25), (0.98, 0.95), (0.7, 0.86), (0.5, 1.0)]),
    ];
    for edge in &parts {
        p.ring(edge, 0.075, Tone::Ink);
    }
    for edge in &parts {
        p.area(edge, Tone::DarkRock);
    }
    for x in [-0.72, -0.62, -0.52, 0.38, 0.47, 0.56] {
        s.line(p, &[(x, 0.0), (x, 0.06)], 0.8);
    }
    p.shape(&s.soft(&[(0.88, 1.0), (1.2, 0.84), (1.46, 1.04), (1.3, 0.72), (0.88, 0.82)]), Tone::Snow, s.ink);
    s.disc(p, 0.9, 1.34, 0.022, Tone::Ink);
    // The cloth and the tower.
    s.shape(p, &[(-0.66, 1.52), (0.34, 1.58), (0.34, 0.86), (-0.66, 0.86)], Tone::Roof);
    s.area(p, &[(-0.64, 0.98), (0.32, 0.98), (0.32, 0.9), (-0.64, 0.9)], Tone::Gold);
    for (x, lean) in [(-0.42, -0.1), (0.1, 0.15)] {
        let m = s.inner(x, 1.72, 0.8);
        spear(p, m, (0.24, 0.3), (0.3 + lean, 1.5), 0.2);
        body(p, m, look);
        arm(p, m, &[(0.0, 0.66), (0.08, 0.5), (0.26, 0.6)], Tone::Gold);
    }
    s.shape(p, &[(-0.66, 1.52), (-0.7, 2.14), (0.38, 2.14), (0.34, 1.56)], Tone::Earth);
    for y in [1.74, 1.94] {
        s.line(p, &[(-0.67, y), (0.36, y)], 0.8);
    }
    for i in 0..4 {
        let x = -0.72 + i as f32 * 0.3;
        s.shape(p, &[(x, 2.1), (x, 2.26), (x + 0.2, 2.26), (x + 0.2, 2.1)], Tone::Earth);
    }
    p.shape(
        &s.soft(&[(0.46, 1.52), (0.7, 1.4), (0.76, 1.1), (0.6, 0.76), (0.42, 0.94), (0.34, 1.3)]),
        Tone::Rock,
        s.ink,
    );
}
