//! The other half of the camps.

use super::army_props::*;
use super::pen::Pen;
use crate::theme::Tone;
use eframe::egui::{Vec2, pos2, vec2};
use std::f32::consts::PI;

pub fn more(p: &mut Pen, n: usize) {
    let s = Spot::new(0.0, 0.0, 1.0, 0.04);
    let guard = Look { hat: Hat::Kettle, coat: Tone::Roof, legs: Tone::Earth, trim: Tone::Roof };
    match n {
        8 => {
            // Two on watch at their fire basket.
            p.part = 0.6;
            flames(p, s.inner(0.0, 0.62, 0.8));
            for x in [-0.3, 0.0, 0.3] {
                s.line(p, &[(x, 0.0), (x * -0.5, 0.5)], 1.6);
            }
            s.shape(p, &[(-0.32, 0.78), (-0.22, 0.42), (0.22, 0.42), (0.32, 0.78)], Tone::Coal);
            for x in [-0.12, 0.0, 0.12] {
                s.area(
                    p,
                    &[(x - 0.03, 0.48), (x - 0.035, 0.72), (x + 0.035, 0.72), (x + 0.03, 0.48)],
                    Tone::Lava,
                );
            }
            let m = s.inner(-0.72, 0.0, 1.0);
            spear(p, m, (-0.28, 0.0), (-0.24, 1.45), 0.2);
            m.shape(p, &[(-0.12, 0.74), (-0.36, 0.2), (0.0, 0.16), (0.02, 0.74)], Tone::DarkLeaf);
            man(p, m, guard);
            arm(p, m, &[(-0.04, 0.66), (-0.14, 0.5), (-0.27, 0.62)], Tone::Roof);
            let m = s.inner(0.85, 0.0, 1.0).left();
            s.bar(p, &[(0.62, 0.1), (1.4, 0.1)], 0.19, Tone::Wood);
            kneeling(
                p,
                m.inner(0.0, 0.06, 1.0),
                Look { hat: Hat::Hood, trim: Tone::Blue, coat: Tone::Blue, ..guard },
            );
            arm(p, m, &[(0.0, 0.56), (0.12, 0.44), (0.32, 0.56)], Tone::Blue);
        }
        9 => {
            // Horses at a long rope.
            let mut back = |x: f32, y: f32, color: Tone, mane: Tone| {
                horse(p, s.inner(x, y, 1.0), Gait::Stand, color, mane)
            };
            back(0.15, 0.3, Tone::Rock, Tone::Coal);
            back(1.25, 0.3, Tone::DarkEarth, Tone::Coal);
            back(-0.3, 0.0, Tone::Autumn, Tone::DarkEarth);
            back(0.85, 0.0, Tone::Earth, Tone::Coal);
            for (x, y) in [(0.42, 1.06), (1.57, 1.06)] {
                s.line(p, &[(x, y), (x + 0.24, 0.64)], 0.8);
            }
            let rope: Vec<_> = (0..=12)
                .map(|i| -1.1 + i as f32 * 0.28)
                .map(|x| s.to(x, 0.66 - (x * 1.9).cos().abs() * 0.05))
                .collect();
            p.line(&rope, 0.05, Tone::Ink);
            for x in [-1.1, 0.5, 2.25] {
                s.bar(p, &[(x, -0.08), (x, 0.8)], 0.1, Tone::Wood);
            }
            let hay = [(1.5, -0.08), (1.56, 0.16), (1.78, 0.3), (2.02, 0.18), (2.1, -0.08)];
            p.shape(&s.soft(&hay), Tone::Gold, s.ink);
            s.line(p, &[(1.68, 0.02), (1.76, 0.2)], 0.7);
            s.line(p, &[(1.92, 0.02), (1.84, 0.18)], 0.7);
        }
        10 => redoubt(p, s),
        11 => horde_camp(p, s),
        12 => smithy(p, s),
        13 => {
            // Prisoners behind bars of wood, their guard in front.
            let held = Look { hat: Hat::Hair, coat: Tone::Sand, legs: Tone::Earth, trim: Tone::Coal };
            s.area(p, &[(-1.1, 0.06), (-0.9, 0.34), (0.95, 0.34), (1.15, 0.06)], Tone::Dune);
            s.bar(p, &[(-0.9, 1.2), (0.95, 1.2)], 0.06, Tone::DarkEarth);
            for (x, coat, trim) in [
                (-0.68, Tone::Sand, Tone::Coal),
                (-0.04, Tone::Smoke, Tone::Autumn),
                (0.6, Tone::Blue, Tone::Rock),
            ] {
                man(p, s.inner(x, 0.14, 0.95), Look { coat, trim, ..held });
            }
            for i in 0..7 {
                let x = -1.14 + i as f32 * 0.32;
                stakes(p, pos2(x - 0.055, 0.0), pos2(x + 0.055, 0.0), 1.34, 1, 0.032);
            }
            for y in [0.2, 1.08] {
                s.bar(p, &[(-1.16, y), (1.16, y)], 0.08, Tone::Wood);
            }
            s.shape(p, &[(-0.02, 0.5), (-0.02, 0.68), (0.2, 0.68), (0.2, 0.5)], Tone::Iron);
            p.line(&arch(s.to(0.09, 0.68), 0.13, 0.15)[..11], 0.04, Tone::Ink);
            let m = s.inner(1.5, -0.08, 1.05).left();
            spear(p, m, (0.26, 0.0), (0.26, 1.35), 0.2);
            man(p, m, guard);
            arm(p, m, &[(-0.02, 0.66), (0.08, 0.5), (0.26, 0.62)], Tone::Roof);
        }
        14 => base(p, s),
        _ => {
            // Huts of logs in the snow.
            ground(p, pos2(0.05, 0.02), vec2(1.95, 0.5), Tone::Snow);
            p.conifer(pos2(-1.35, -0.25), 1.35, Tone::DarkLeaf, true);
            p.conifer(pos2(0.3, -0.42), 1.25, Tone::DarkLeaf, true);
            p.conifer(pos2(1.55, -0.2), 1.45, Tone::DarkLeaf, true);
            for (x, y, size) in [(-0.9, 0.24, 0.95), (0.55, 0.18, 1.0), (-0.28, 0.02, 0.0)] {
                if size > 0.0 {
                    hut(p, Spot::new(x, -0.1 + y, size, 0.04));
                }
            }
            fire(p, Spot::new(0.06, 0.34, 0.42, 0.03));
            man(
                p,
                Spot::new(-0.28, 0.4, 0.6, 0.03),
                Look { hat: Hat::Hood, coat: Tone::Blue, legs: Tone::Earth, trim: Tone::Blue },
            );
            for (x, y) in [(1.3, 0.0), (1.48, 0.0), (1.66, 0.0), (1.39, 0.15), (1.57, 0.15)] {
                s.disc(p, x, y - 0.3, 0.09, Tone::Earth);
            }
        }
    }
}

/// A hut of logs with snow on its roof and a smoking chimney; 1 wide.
fn hut(p: &mut Pen, s: Spot) {
    smoke(p, s, &[(0.34, 1.16, 0.08), (0.44, 1.28, 0.1), (0.38, 1.44, 0.07)], Tone::Smoke);
    s.shape(p, &[(0.2, 0.7), (0.2, 1.06), (0.38, 1.06), (0.38, 0.6)], Tone::DarkRock);
    s.shape(p, &[(-0.48, 0.0), (-0.48, 0.46), (0.48, 0.46), (0.48, 0.0)], Tone::Earth);
    for y in [0.12, 0.24, 0.36] {
        s.line(p, &[(-0.54, y), (0.54, y)], 0.8);
    }
    s.shape(p, &[(-0.14, 0.0), (-0.14, 0.34), (0.1, 0.34), (0.1, 0.0)], Tone::DarkEarth);
    s.shape(
        p,
        &[
            (-0.62, 0.42),
            (-0.4, 0.84),
            (0.4, 0.84),
            (0.62, 0.42),
            (0.4, 0.47),
            (0.2, 0.4),
            (-0.05, 0.47),
            (-0.35, 0.4),
        ],
        Tone::Snow,
    );
    s.area(p, &[(0.22, 0.46), (0.3, 0.8), (0.38, 0.8), (0.56, 0.45), (0.4, 0.5)], Tone::Ice);
}

/// A work of earth with baskets of soil, two guns look out.
fn redoubt(p: &mut Pen, s: Spot) {
    flag(p, s.inner(-0.05, 0.6, 1.15), Tone::Blue);
    for x in [-0.95, 0.75] {
        let m = s.inner(x + 0.45, 0.62, 0.8);
        man(p, m, Look { hat: Hat::Tricorne, coat: Tone::Blue, legs: Tone::Wall, trim: Tone::Blue });
    }
    let bank = [(-1.75, 0.0), (-1.3, 0.72), (1.3, 0.72), (1.75, 0.0)];
    s.shape(p, &bank, Tone::Leaf);
    s.area(p, &[(0.95, 0.03), (0.85, 0.69), (1.28, 0.69), (1.69, 0.03)], Tone::DarkLeaf);
    // Two openings, a gun in each.
    for x in [-0.62, 0.62] {
        s.shape(p, &[(x - 0.2, 0.72), (x - 0.12, 0.42), (x + 0.12, 0.42), (x + 0.2, 0.72)], Tone::DarkEarth);
        wheel(p, s.to(x, 0.66), 0.17, 6, 0.03);
        s.disc(p, x, 0.66, 0.13, Tone::Coal);
        s.disc(p, x, 0.66, 0.07, Tone::Ink);
    }
    for x in [-1.2, -0.96, -0.28, -0.04, 0.2, 0.96, 1.2] {
        let b = s.inner(x, 0.62, 0.36);
        b.shape(p, &[(-0.28, 0.0), (-0.32, 0.9), (0.32, 0.9), (0.28, 0.0)], Tone::Dune);
        b.line(p, &[(-0.3, 0.3), (0.3, 0.3)], 0.7);
        b.line(p, &[(-0.3, 0.6), (0.3, 0.6)], 0.7);
    }
    // Stakes that point at the enemy.
    for i in 0..9 {
        let x = -1.4 + i as f32 * 0.35;
        s.shape(p, &[(x - 0.06, -0.06), (x + 0.06, -0.06), (x * 1.12, 0.34)], Tone::Earth);
    }
}

/// Tents of hides, a skull with horns, sharp stakes.
fn horde_camp(p: &mut Pen, s: Spot) {
    s.area(
        p,
        &[(-1.75, -0.05), (-1.5, 0.3), (1.5, 0.3), (1.8, -0.05), (0.8, -0.22), (-0.8, -0.22)],
        Tone::Dune,
    );
    for (x, y, size, color) in [(-0.95, 0.22, 1.15, Tone::DarkEarth), (1.0, 0.22, 1.15, Tone::Earth)] {
        let t = s.inner(x, y, size);
        for (a, b) in [(-0.16, 0.14), (0.0, -0.05), (0.14, -0.16)] {
            t.bar(p, &[(a, 0.8), (b * 1.5, 1.3)], 0.045, Tone::Wood);
        }
        t.shape(
            p,
            &[
                (-0.6, 0.0),
                (-0.38, 0.36),
                (-0.1, 1.05),
                (0.1, 1.05),
                (0.36, 0.4),
                (0.6, 0.0),
                (0.3, 0.05),
                (0.0, 0.0),
                (-0.3, 0.05),
            ],
            color,
        );
        t.area(
            p,
            &[(0.2, 0.05), (0.04, 1.02), (0.08, 1.02), (0.33, 0.4), (0.54, 0.03), (0.3, 0.07)],
            Tone::Soft,
        );
        t.area(p, &[(-0.16, 0.02), (-0.02, 0.58), (0.14, 0.02)], Tone::Ink);
        t.line(p, &[(-0.36, 0.3), (-0.22, 0.36), (-0.26, 0.24)], 0.8);
    }
    // The skull of a bull on its pole.
    let t = s.inner(0.0, 0.1, 1.0);
    t.bar(p, &[(0.0, 0.0), (0.0, 1.5)], 0.08, Tone::Wood);
    t.shape(
        p,
        &[(-0.13, 1.56), (-0.4, 1.56), (-0.56, 1.84), (-0.52, 1.5), (-0.4, 1.38), (-0.13, 1.4)],
        Tone::Sand,
    );
    t.shape(p, &[(0.13, 1.56), (0.4, 1.56), (0.56, 1.84), (0.52, 1.5), (0.4, 1.38), (0.13, 1.4)], Tone::Sand);
    t.shape(
        p,
        &[
            (-0.2, 1.64),
            (0.2, 1.64),
            (0.2, 1.38),
            (0.1, 1.24),
            (0.09, 1.0),
            (-0.09, 1.0),
            (-0.1, 1.24),
            (-0.2, 1.38),
        ],
        Tone::Snow,
    );
    for x in [-0.1, 0.1] {
        p.area(&round(t.to(x, 1.43), Vec2::splat(0.05)), Tone::Ink);
    }
    for x in [-0.14, 0.14] {
        t.shape(p, &[(x - 0.06, 0.94), (x + 0.06, 0.94), (x * 1.3, 0.62)], Tone::Roof);
    }
    fire(p, s.inner(0.0, -0.2, 0.62));
    for (x, lean) in [(-1.62, -0.2), (-1.4, -0.16), (-1.18, -0.12), (1.18, 0.12), (1.4, 0.16), (1.62, 0.2)] {
        s.shape(p, &[(x - 0.07, -0.14), (x + lean, 0.52), (x + 0.07, -0.14)], Tone::Earth);
    }
}

/// An open smithy with hearth, anvil and a stand of weapons.
fn smithy(p: &mut Pen, s: Spot) {
    p.part = 0.8;
    smoke(p, s, &[(-0.85, 2.12, 0.12), (-0.72, 2.3, 0.15), (-0.82, 2.52, 0.11)], Tone::Smoke);
    s.shape(p, &[(-1.05, 1.3), (-1.0, 2.0), (-0.68, 2.0), (-0.64, 1.3)], Tone::DarkRock);
    s.area(p, &[(-1.3, 0.0), (-1.3, 1.3), (1.3, 1.3), (1.3, 0.0)], Tone::DarkEarth);
    s.shape(
        p,
        &[(-1.2, 0.0), (-1.16, 0.95), (-1.0, 1.3), (-0.7, 1.3), (-0.54, 0.95), (-0.5, 0.0)],
        Tone::Rock,
    );
    s.shape(p, &[(-1.08, 0.32), (-1.06, 0.72), (-0.64, 0.72), (-0.62, 0.32)], Tone::Ink);
    flames(p, s.inner(-0.85, 0.33, 0.44));
    for x in [-1.32, 1.32] {
        s.bar(p, &[(x, 0.0), (x, 1.4)], 0.1, Tone::Wood);
    }
    // Weapons at the wall.
    for x in [0.78, 1.14] {
        spear(p, s, (x, 0.05), (x, 1.02), 0.17);
    }
    sword(p, s, (0.96, 0.84), (0.96, 0.18), 0.04);
    s.bar(p, &[(0.68, 0.62), (1.24, 0.62)], 0.06, Tone::Wood);
    s.shape(p, &[(-1.55, 1.22), (-1.2, 1.78), (1.2, 1.78), (1.55, 1.22)], Tone::Roof);
    for x in [-0.8, 0.0, 0.8] {
        s.line(p, &[(x * 1.18, 1.24), (x, 1.76)], 0.8);
    }
    s.shape(p, &[(0.16, -0.08), (0.18, 0.22), (0.5, 0.22), (0.52, -0.08)], Tone::Wood);
    s.shape(
        p,
        &[
            (0.22, 0.22),
            (0.27, 0.34),
            (0.04, 0.4),
            (-0.04, 0.5),
            (0.58, 0.5),
            (0.56, 0.38),
            (0.44, 0.34),
            (0.48, 0.22),
        ],
        Tone::Iron,
    );
    let m = s.inner(-0.22, -0.08, 1.05);
    s.bar(p, &[(0.06, 0.53), (0.48, 0.53)], 0.05, Tone::Lava);
    man(p, m, Look { hat: Hat::Hair, coat: Tone::Earth, legs: Tone::Blue, trim: Tone::Coal });
    m.bar(p, &[(0.3, 0.88), (0.5, 1.1)], 0.045, Tone::Wood);
    m.shape(p, &[(0.38, 1.14), (0.48, 1.22), (0.64, 1.06), (0.54, 0.98)], Tone::Iron);
    arm(p, m, &[(0.0, 0.66), (0.2, 0.68), (0.32, 0.9)], Tone::Skin);
}

/// A base of today: tower, round tents, aerial, sacks of sand.
fn base(p: &mut Pen, s: Spot) {
    for (x, y) in [(0.15, 0.32), (0.85, 0.12)] {
        let t = s.inner(x, y, 0.95);
        let bow: Vec<_> =
            (0..=10).map(|i| i as f32 / 10.0 * PI).map(|a| (-a.cos() * 0.48, a.sin() * 0.62)).collect();
        let back: Vec<_> = bow.iter().map(|(x, y)| (x + 0.6, y + 0.18)).collect();
        let long = [vec![bow[0]], bow[3..=5].to_vec(), back[5..].to_vec(), vec![bow[10]]].concat();
        t.shape(p, &long, Tone::DarkLeaf);
        t.shape(p, &bow, Tone::Marsh);
        t.area(p, &[(-0.15, 0.0), (-0.15, 0.4), (0.15, 0.4), (0.15, 0.0)], Tone::Ink);
    }
    // The aerial.
    s.line(p, &[(1.62, 0.3), (1.76, 2.0), (1.9, 0.3)], 1.1);
    s.line(p, &[(1.66, 0.7), (1.86, 1.0), (1.7, 1.2), (1.8, 1.5)], 0.8);
    s.disc(p, 1.76, 2.02, 0.05, Tone::Lava);
    // The tower with its guard.
    for (a, b) in [((-1.55, 0.0), (-1.3, 1.3)), ((-0.55, 0.0), (-0.8, 1.3))] {
        s.bar(p, &[a, b], 0.08, Tone::Wood);
    }
    s.line(p, &[(-1.48, 0.2), (-0.72, 0.68), (-1.36, 1.1)], 1.2);
    s.line(p, &[(-0.62, 0.2), (-1.38, 0.68), (-0.74, 1.1)], 1.2);
    for x in [-1.36, -0.74] {
        s.bar(p, &[(x, 1.3), (x, 2.2)], 0.06, Tone::Wood);
    }
    body(
        p,
        s.inner(-1.08, 1.2, 0.85),
        Look { hat: Hat::Steel, coat: Tone::Marsh, legs: Tone::Marsh, trim: Tone::Coal },
    );
    s.shape(p, &[(-1.5, 1.26), (-1.5, 1.62), (-0.6, 1.62), (-0.6, 1.26)], Tone::Earth);
    s.line(p, &[(-1.5, 1.44), (-0.6, 1.44)], 0.8);
    s.shape(p, &[(-1.62, 2.14), (-1.3, 2.42), (-0.8, 2.42), (-0.48, 2.14)], Tone::DarkLeaf);
    for (row, count) in [(0, 9), (1, 8)] {
        for i in 0..count {
            let at = s.to(-0.3 + i as f32 * 0.28 + row as f32 * 0.14, 0.02 + row as f32 * 0.14);
            p.shape(&round(at, vec2(0.16, 0.085)), Tone::Dune, 0.032);
        }
    }
}
