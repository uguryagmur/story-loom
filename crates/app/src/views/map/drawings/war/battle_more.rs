//! The other half of the battles.

use super::army_props::*;
use super::pen::Pen;
use crate::theme::Tone;
use eframe::egui::{Vec2, pos2, vec2};

pub fn more(p: &mut Pen, n: usize) {
    let s = Spot::new(0.0, 0.0, 1.0, 0.045);
    match n {
        8 => {
            // Houses on fire.
            smoke(
                p,
                s,
                &[(-0.5, 1.5, 0.25), (-0.25, 1.85, 0.32), (-0.5, 2.25, 0.25), (-0.2, 2.5, 0.18)],
                Tone::Coal,
            );
            smoke(p, s, &[(1.2, 1.3, 0.2), (1.4, 1.6, 0.26), (1.25, 1.95, 0.18)], Tone::DarkRock);
            p.house(pos2(-0.95, -0.35), 1.05, Tone::Earth);
            p.house(pos2(0.75, -0.3), 1.0, Tone::Roof);
            for (x, y, size) in [(-0.72, 1.0, 0.75), (-0.2, 1.1, 0.95), (1.2, 1.05, 0.85), (1.6, 0.8, 0.6)] {
                flames(p, s.inner(x, y, size));
            }
            p.house(pos2(-0.2, 0.4), 1.05, Tone::Roof);
            for (x, y, size) in
                [(0.12, 0.36, 0.95), (0.62, 0.5, 0.7), (-0.05, -0.42, 0.45), (0.95, -0.42, 0.5)]
            {
                flames(p, s.inner(x, y, size));
            }
        }
        9 => battlefield(p, s),
        10 => {
            // A cloud of arrows comes down, some are in the ground and in a shield.
            let arrow = |p: &mut Pen, x: f32, y: f32, turn: f32| {
                let a = s.inner(x, y, 1.0).turned(turn);
                a.line(p, &[(-0.8, 0.0), (0.0, 0.0)], 1.5);
                a.shape(p, &[(-0.02, 0.07), (0.2, 0.0), (-0.02, -0.07)], Tone::Iron);
                a.shape(
                    p,
                    &[(-0.84, 0.0), (-0.96, 0.11), (-0.7, 0.11), (-0.58, 0.0), (-0.7, -0.11), (-0.96, -0.11)],
                    Tone::Snow,
                );
            };
            for (x, y, turn) in [
                (-0.55, 2.3, -0.2),
                (0.25, 2.42, -0.38),
                (1.0, 2.1, -0.6),
                (-0.35, 1.85, -0.3),
                (0.45, 1.85, -0.5),
                (1.3, 1.45, -0.75),
                (0.0, 1.32, -0.52),
                (0.72, 1.12, -0.7),
            ] {
                arrow(p, x, y, turn);
            }
            ground(p, pos2(0.7, 0.08), vec2(1.3, 0.16), Tone::Meadow);
            for (x, turn) in [(0.1, -0.95), (1.75, -1.15)] {
                let a = s.inner(x, -0.05, 1.0).turned(turn);
                a.line(p, &[(-0.8, 0.0), (0.0, 0.0)], 1.5);
                a.shape(
                    p,
                    &[(-0.84, 0.0), (-0.96, 0.11), (-0.7, 0.11), (-0.58, 0.0), (-0.7, -0.11), (-0.96, -0.11)],
                    Tone::Snow,
                );
            }
            s.disc(p, 0.9, 0.3, 0.4, Tone::Roof);
            s.disc(p, 0.9, 0.3, 0.28, Tone::Gold);
            s.disc(p, 0.9, 0.3, 0.09, Tone::Iron);
            let a = s.inner(1.06, 0.42, 1.0).turned(-0.85);
            a.line(p, &[(-0.7, 0.0), (0.0, 0.0)], 1.5);
            a.shape(
                p,
                &[(-0.7, 0.0), (-0.82, 0.11), (-0.58, 0.11), (-0.46, 0.0), (-0.58, -0.11), (-0.82, -0.11)],
                Tone::Snow,
            );
        }
        11 => tank(p, s),
        12 => {
            // A charge with drawn sabres.
            let look = Look { hat: Hat::Shako, coat: Tone::Blue, legs: Tone::Wall, trim: Tone::Roof };
            for (x, y, color, mane) in [
                (0.15, 1.05, Tone::Rock, Tone::Coal),
                (1.5, 0.55, Tone::Autumn, Tone::DarkEarth),
                (-0.1, 0.0, Tone::Earth, Tone::Coal),
            ] {
                let s = s.inner(x, y, 1.0);
                horse(p, s, Gait::Gallop, color, mane);
                rider(p, s, look);
                sword(p, s, (0.5, 1.42), (1.12, 1.62), 0.03);
                arm(p, s, &[(0.02, 1.34), (0.24, 1.28), (0.48, 1.4)], Tone::Blue);
            }
            for (x, y, r) in [(-1.25, 0.06, 0.16), (-1.5, 0.1, 0.12), (-1.06, 0.0, 0.1)] {
                smoke(p, s, &[(x, y, r)], Tone::Sand);
            }
        }
        13 => {
            // Two knights with sword and shield.
            p.part = 0.6;
            let a = s.inner(-0.72, 0.0, 1.25);
            let b = s.inner(0.72, 0.0, 1.25).left();
            for (m, coat, trim, cross) in
                [(a, Tone::Roof, Tone::Roof, Tone::Wall), (b, Tone::Blue, Tone::Gold, Tone::Gold)]
            {
                let turn = if coat == Tone::Roof { (0.78, 1.36) } else { (0.86, 1.1) };
                sword(p, m, (0.38, 0.76), turn, 0.035);
                m.shape(p, &[(-0.12, 0.36), (-0.34, 0.0), (-0.16, 0.0), (0.04, 0.32)], Tone::Iron);
                m.shape(
                    p,
                    &[(-0.02, 0.36), (0.14, 0.18), (0.12, 0.0), (0.32, 0.0), (0.28, 0.24), (0.16, 0.38)],
                    Tone::Iron,
                );
                body(p, m, Look { hat: Hat::Great, coat, legs: Tone::Iron, trim });
                m.bar(p, &[(0.02, 0.66), (0.2, 0.62), (0.36, 0.74)], 0.1, Tone::Iron);
                shield(p, m.inner(-0.06, 0.46, 0.22), coat, cross);
            }
            s.line(p, &[(-1.3, 0.0), (1.3, 0.0)], 1.0);
        }
        14 => {
            // Two beams with crossed spikes that stop horses.
            p.part = 0.7;
            for (x, y) in [(0.5, 0.72), (-0.35, 0.0)] {
                let t = s.inner(x, y, 1.0);
                let tips = [-0.72, -0.24, 0.24, 0.72];
                for k in tips {
                    t.bar(p, &[(k + 0.27, 0.0), (k - 0.2, 0.74)], 0.08, Tone::DarkEarth);
                    t.shape(p, &[(k - 0.24, 0.72), (k - 0.3, 0.92), (k - 0.16, 0.77)], Tone::Sand);
                }
                t.bar(p, &[(-1.1, 0.37), (1.1, 0.37)], 0.17, Tone::Wood);
                for k in tips {
                    t.bar(p, &[(k - 0.27, 0.0), (k + 0.2, 0.74)], 0.08, Tone::Earth);
                    t.shape(p, &[(k + 0.16, 0.77), (k + 0.3, 0.92), (k + 0.24, 0.72)], Tone::Sand);
                }
            }
        }
        _ => {
            // They give up: a white flag, the weapons on the ground.
            p.part = 0.5;
            ground(p, pos2(0.15, 0.03), vec2(1.0, 0.16), Tone::Dune);
            let m = s.inner(-0.35, 0.0, 1.1);
            m.bar(p, &[(0.28, 0.34), (0.5, 1.9)], 0.05, Tone::Wood);
            let cloth = [
                (0.49, 1.86),
                (0.78, 1.96),
                (1.06, 1.78),
                (1.4, 1.86),
                (1.36, 1.26),
                (1.04, 1.16),
                (0.74, 1.34),
                (0.42, 1.24),
            ];
            m.shape(p, &cloth, Tone::Snow);
            m.area(p, &[(1.06, 1.74), (1.36, 1.82), (1.33, 1.3), (1.06, 1.2)], Tone::Ice);
            man(p, m, Look { hat: Hat::Hair, coat: Tone::Earth, legs: Tone::Blue, trim: Tone::DarkEarth });
            m.shape(p, &[(-0.14, 0.94), (0.15, 0.97), (0.15, 0.9), (-0.13, 0.86)], Tone::Snow);
            arm(p, m, &[(-0.02, 0.66), (0.12, 0.5), (0.31, 0.56)], Tone::Earth);
            arm(p, m, &[(0.06, 0.68), (0.22, 0.66), (0.35, 0.82)], Tone::Earth);
            sword(p, s, (0.42, 0.06), (1.16, -0.02), 0.04);
            shield(p, s.inner(0.55, 0.28, 0.27).turned(0.4), Tone::Roof, Tone::Gold);
            let h = s.inner(-0.82, 0.07, 0.17);
            h.shape(p, &[(-1.1, -0.3), (-0.8, 0.6), (0.0, 1.3), (0.8, 0.6), (1.1, -0.3)], Tone::Iron);
        }
    }
}

/// The field after the fight: lances, a shield, a helmet, a torn banner and a crow.
fn battlefield(p: &mut Pen, s: Spot) {
    ground(p, pos2(0.0, 0.0), vec2(1.75, 0.4), Tone::Marsh);
    let rag = s.inner(-0.95, 0.05, 1.0).turned(0.16);
    rag.bar(p, &[(0.0, 0.0), (0.0, 1.65)], 0.06, Tone::Wood);
    rag.shape(
        p,
        &[
            (0.0, 1.58),
            (0.4, 1.6),
            (0.85, 1.5),
            (0.68, 1.34),
            (0.86, 1.2),
            (0.58, 1.14),
            (0.62, 0.94),
            (0.36, 1.06),
            (0.2, 0.9),
            (0.0, 1.0),
        ],
        Tone::Roof,
    );
    for (x, y, turn, high) in [(-0.25, 0.08, -0.35, 0.75), (0.42, 0.14, 0.2, 1.0), (1.3, 0.05, -0.28, 0.85)] {
        let l = s.inner(x, y, 1.0).turned(turn);
        l.shape(
            p,
            &[
                (-0.045, 0.0),
                (-0.045, high),
                (-0.01, high + 0.2),
                (0.0, high + 0.04),
                (0.05, high + 0.12),
                (0.045, 0.0),
            ],
            Tone::Sand,
        );
        l.area(p, &[(-0.03, 0.2), (-0.03, 0.34), (0.03, 0.4), (0.03, 0.26)], Tone::Roof);
    }
    let w = s.inner(0.88, 0.1, 1.0).turned(0.12);
    w.shape(p, &[(-0.055, 0.0), (-0.055, 0.8), (0.055, 0.8), (0.055, 0.0)], Tone::Snow);
    w.bar(p, &[(-0.22, 0.82), (0.22, 0.82)], 0.08, Tone::Gold);
    w.bar(p, &[(0.0, 0.84), (0.0, 1.06)], 0.07, Tone::DarkEarth);
    w.disc(p, 0.0, 1.1, 0.065, Tone::Gold);
    // The crow on the sword.
    let c = s.inner(0.66, 1.18, 1.0);
    c.shape(
        p,
        &[
            (0.44, 0.24),
            (0.3, 0.3),
            (0.2, 0.22),
            (0.0, 0.16),
            (-0.3, -0.02),
            (-0.04, 0.0),
            (0.18, 0.0),
            (0.3, 0.12),
            (0.32, 0.22),
        ],
        Tone::Coal,
    );
    shield(p, s.inner(0.15, 0.1, 0.34).turned(0.5), Tone::Blue, Tone::Wall);
    spear(p, s, (-1.55, -0.14), (-0.35, -0.2), 0.2);
    let h = s.inner(1.15, -0.1, 0.19);
    h.shape(
        p,
        &[(-1.1, -0.9), (-1.15, 0.4), (-0.7, 1.1), (0.7, 1.1), (1.15, 0.4), (1.25, -0.4), (0.6, -0.95)],
        Tone::Iron,
    );
    h.line(p, &[(1.15, 0.15), (-0.1, 0.2)], 1.8);
}

/// A tank of the last century that fires.
fn tank(p: &mut Pen, s: Spot) {
    p.part = 0.7;
    smoke(p, s, &[(1.95, 1.1, 0.14), (2.16, 1.18, 0.19), (2.38, 1.1, 0.13)], Tone::Snow);
    s.line(p, &[(-0.55, 1.3), (-0.75, 2.0)], 1.0);
    s.bar(p, &[(0.5, 1.08), (1.66, 1.08)], 0.1, Tone::DarkLeaf);
    s.bar(p, &[(1.62, 1.08), (1.84, 1.08)], 0.16, Tone::DarkLeaf);
    s.shape(p, &[(-0.46, 1.34), (-0.42, 1.48), (0.0, 1.48), (0.04, 1.34)], Tone::DarkLeaf);
    s.shape(p, &[(-0.78, 0.84), (-0.68, 1.34), (0.3, 1.36), (0.62, 1.16), (0.6, 0.84)], Tone::Leaf);
    s.area(p, &[(0.2, 0.86), (0.2, 1.33), (0.3, 1.33), (0.59, 1.15), (0.57, 0.86)], Tone::DarkLeaf);
    s.shape(
        p,
        &[(-1.35, 0.5), (-1.28, 0.86), (0.98, 0.86), (1.42, 0.6), (1.3, 0.4), (-1.3, 0.4)],
        Tone::Leaf,
    );
    s.line(p, &[(-0.5, 0.84), (-0.5, 0.64)], 0.8);
    let track = [
        (-1.1, 0.0),
        (-1.46, 0.28),
        (-1.36, 0.56),
        (-1.1, 0.62),
        (1.1, 0.62),
        (1.44, 0.5),
        (1.44, 0.26),
        (1.06, 0.0),
    ];
    s.shape(p, &track, Tone::Coal);
    s.shape(
        p,
        &[(-1.02, 0.1), (-1.3, 0.3), (-1.2, 0.5), (1.14, 0.5), (1.3, 0.36), (1.0, 0.1)],
        Tone::DarkRock,
    );
    for i in 0..5 {
        let at = s.to(-0.82 + i as f32 * 0.4, 0.24);
        p.shape(&round(at, Vec2::splat(0.18)), Tone::Marsh, 0.045);
        p.area(&round(at, Vec2::splat(0.06)), Tone::Ink);
    }
    for x in [-1.18, 1.18] {
        s.disc(p, x, 0.38, 0.1, Tone::Marsh);
    }
    // A plain white ring as its sign.
    p.ring(&round(s.to(-0.28, 1.08), Vec2::splat(0.1)), 0.04, Tone::Snow);
}
