//! Camps: where soldiers sleep, eat, wait and mend.

use super::army_props::*;
use super::camp_more::more;
use super::pen::{Art, Pen};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};
use std::f32::consts::TAU;

pub fn camp(n: usize) -> Art {
    let mut pen = Pen::new(142, n);
    let p = &mut pen;
    let red = Look { hat: Hat::Kettle, coat: Tone::Roof, legs: Tone::Earth, trim: Tone::Roof };
    match n {
        0 => {
            // A bivouac: a cloth over a rope, a fire, one who keeps awake.
            p.part = 0.7;
            ground(p, pos2(0.0, 0.05), vec2(1.55, 0.22), Tone::Meadow);
            p.conifer(pos2(-1.2, -0.05), 1.7, Tone::DarkLeaf, false);
            p.conifer(pos2(-0.72, -0.12), 1.3, Tone::Leaf, false);
            let s = Spot::new(0.75, 0.0, 1.0, 0.035);
            s.bar(p, &[(0.55, 0.0), (0.55, 0.85)], 0.05, Tone::Wood);
            s.shape(p, &[(-0.55, 0.85), (0.55, 0.85), (0.9, 0.0), (-0.2, 0.0)], Tone::Dune);
            s.area(p, &[(-0.5, 0.8), (-0.42, 0.0), (-0.2, 0.03)], Tone::Ink);
            s.bar(p, &[(-0.55, 0.0), (-0.55, 0.9)], 0.05, Tone::Wood);
            s.bar(p, &[(-0.75, 0.06), (-0.1, 0.06)], 0.14, Tone::Roof);
            fire(p, Spot::new(-0.28, 0.16, 0.55, 0.032));
            let m = Spot::new(-0.8, 0.14, 0.95, 0.035);
            kneeling(p, m, Look { hat: Hat::Hood, coat: Tone::Blue, legs: Tone::Earth, trim: Tone::Blue });
            arm(p, m, &[(0.0, 0.48), (0.12, 0.34), (0.3, 0.4)], Tone::Blue);
        }
        1 => {
            // Rows of tents around a fire and a flag.
            ground(p, pos2(0.15, 0.0), vec2(2.1, 0.75), Tone::Meadow);
            flag(p, Spot::new(0.15, -0.35, 1.6, 0.04), Tone::Blue);
            for (x, y) in [(-1.3, -0.35), (-0.35, -0.5), (0.85, -0.4)] {
                tent(p, Spot::new(x, y, 0.75, 0.04), Tone::Wall);
            }
            tent(p, Spot::new(-1.35, 0.4, 0.95, 0.04), Tone::Sand);
            tent(p, Spot::new(0.95, 0.42, 0.95, 0.04), Tone::Sand);
            fire(p, Spot::new(0.05, 0.42, 0.5, 0.035));
            man(p, Spot::new(-0.28, 0.25, 0.62, 0.032), red);
            man(p, Spot::new(0.42, 0.28, 0.62, 0.032).left(), red);
        }
        2 => {
            // A camp behind a palisade with an open gate.
            ground(p, pos2(0.0, 0.0), vec2(1.75, 0.8), Tone::Land);
            let at = |i: usize| {
                let a = (i as f32 + 0.5) / 12.0 * TAU;
                pos2(a.cos() * 1.65, a.sin() * 0.72)
            };
            for i in (6..12).chain([5, 11, 0]) {
                stakes(p, at(i), at((i + 1) % 12), 0.42, 4, 0.03);
            }
            flag(p, Spot::new(0.05, -0.1, 1.5, 0.04), Tone::Roof);
            for (x, y) in [(-0.75, -0.08), (0.45, -0.1), (-0.35, 0.28), (0.6, 0.26)] {
                tent(p, Spot::new(x, y, 0.62, 0.035), Tone::Wall);
            }
            for i in [4, 0, 3, 1] {
                stakes(p, at(i), at(i + 1), 0.42, 4, 0.03);
            }
            for x in [-0.44, 0.44] {
                stakes(p, pos2(x - 0.1, 0.73), pos2(x + 0.1, 0.73), 0.72, 1, 0.035);
            }
            man(p, Spot::new(0.05, 0.82, 0.5, 0.03), red);
        }
        3 => marching_camp(p),
        4 => {
            // The tent of the commander with two guards.
            p.part = 0.8;
            let s = Spot::new(0.0, 0.0, 1.75, 0.045);
            pavilion(p, s, Tone::Wall, Tone::Blue);
            pennant(p, s.inner(0.0, 1.2, 0.5), Tone::Gold);
            for m in [Spot::new(-1.36, 0.1, 1.0, 0.04), Spot::new(1.36, 0.1, 1.0, 0.04).left()] {
                m.bar(p, &[(0.27, 0.0), (0.27, 1.4)], 0.045, Tone::Wood);
                m.shape(
                    p,
                    &[
                        (0.27, 1.02),
                        (0.1, 1.1),
                        (0.08, 1.26),
                        (0.27, 1.2),
                        (0.27, 1.55),
                        (0.33, 1.2),
                        (0.46, 1.14),
                        (0.33, 1.08),
                    ],
                    Tone::Iron,
                );
                man(p, m, Look { coat: Tone::Blue, ..red });
                arm(p, m, &[(-0.02, 0.66), (0.08, 0.5), (0.27, 0.6)], Tone::Blue);
            }
        }
        5 => {
            // The kettle on its three legs, the cook, one who waits with his bowl.
            p.part = 0.7;
            let s = Spot::new(0.0, 0.0, 1.0, 0.035);
            smoke(p, s, &[(0.12, 1.5, 0.13), (0.26, 1.66, 0.16), (0.16, 1.86, 0.12)], Tone::Smoke);
            s.bar(p, &[(0.12, 0.0), (0.02, 1.32)], 0.05, Tone::Wood);
            flames(p, s.inner(0.0, 0.0, 0.52));
            s.line(p, &[(0.0, 1.24), (0.0, 0.8)], 1.2);
            let pot = [(-0.34, 0.76), (-0.4, 0.5), (-0.2, 0.28), (0.2, 0.28), (0.4, 0.5), (0.34, 0.76)];
            p.shape(&s.soft(&pot), Tone::Coal, s.ink);
            s.shape(p, &[(-0.4, 0.72), (-0.4, 0.8), (0.4, 0.8), (0.4, 0.72)], Tone::Iron);
            for x in [-0.62, 0.62] {
                s.bar(p, &[(x, 0.0), (0.0, 1.34)], 0.055, Tone::Wood);
            }
            let cook = s.inner(-0.95, 0.0, 1.05);
            man(p, cook, Look { hat: Hat::Hair, coat: Tone::Wall, legs: Tone::Earth, trim: Tone::Autumn });
            cook.bar(p, &[(0.36, 0.84), (0.78, 0.66)], 0.04, Tone::Wood);
            arm(p, cook, &[(0.0, 0.66), (0.16, 0.62), (0.4, 0.82)], Tone::Wall);
            let guest = s.inner(0.98, 0.0, 1.0).left();
            man(p, guest, red);
            guest.shape(p, &[(0.2, 0.62), (0.26, 0.5), (0.4, 0.5), (0.46, 0.62)], Tone::Gold);
            arm(p, guest, &[(-0.02, 0.66), (0.06, 0.48), (0.26, 0.52)], Tone::Roof);
            barrel(p, s.inner(1.5, 0.0, 0.62));
        }
        6 => hospital(p),
        7 => {
            // Stores under a cloth.
            p.part = 0.8;
            let s = Spot::new(0.0, 0.0, 1.0, 0.04);
            for x in [-1.2, 1.2] {
                s.bar(p, &[(x * 0.92, 0.1), (x * 0.92, 1.6)], 0.06, Tone::Wood);
            }
            for (x, y) in [(-0.72, 0.1), (-0.1, 0.1), (-0.4, 0.58)] {
                crate_box(p, s.inner(x, y, 0.6));
            }
            for (x, y) in [(0.45, 0.1), (0.9, 0.1), (0.67, 0.62)] {
                barrel(p, s.inner(x, y, 0.58));
            }
            s.shape(p, &[(-1.38, 1.46), (-1.0, 1.95), (1.0, 1.95), (1.38, 1.46)], Tone::Sand);
            s.area(p, &[(0.5, 1.5), (0.4, 1.92), (0.98, 1.92), (1.3, 1.5)], Tone::Dune);
            for i in 0..6 {
                let x = -1.38 + i as f32 * 0.46;
                s.shape(p, &[(x, 1.47), (x + 0.46, 1.47), (x + 0.23, 1.32)], Tone::Sand);
            }
            for (x, size) in [(-1.08, 0.62), (-0.68, 0.55), (0.24, 0.6), (1.2, 0.62)] {
                sack(p, s.inner(x, -0.08, size));
            }
        }
        _ => more(p, n),
    }
    pen.done()
}

/// The camp of a legion seen from a hill: ditch, rampart, four gates and straight streets.
fn marching_camp(p: &mut Pen) {
    // From a square to the ground as one sees it.
    let to = |x: f32, y: f32| pos2(x * (1.55 + y * 0.28), y * 0.95);
    let square = |r: f32| -> Vec<Pos2> {
        [
            (-1.0, -0.82),
            (-0.82, -1.0),
            (0.82, -1.0),
            (1.0, -0.82),
            (1.0, 0.82),
            (0.82, 1.0),
            (-0.82, 1.0),
            (-1.0, 0.82),
        ]
        .map(|(x, y)| to(x * r, y * r))
        .to_vec()
    };
    p.shape(&square(1.12), Tone::DarkEarth, 0.04);
    p.shape(&square(1.0), Tone::Leaf, 0.04);
    p.shape(&square(0.84), Tone::Land, 0.03);
    p.area(&[to(-0.1, -1.1), to(0.1, -1.1), to(0.1, 1.1), to(-0.1, 1.1)], Tone::Sand);
    p.area(&[to(-1.1, -0.1), to(-1.1, 0.14), to(1.1, 0.14), to(1.1, -0.1)], Tone::Sand);
    // The palisade on the rampart, open at the gates.
    let wall = |p: &mut Pen, a: (f32, f32), b: (f32, f32), count: usize| {
        stakes(p, to(a.0, a.1), to(b.0, b.1), 0.17, count, 0.02)
    };
    for s in [-1.0, 1.0] {
        wall(p, (s * 0.84, -0.9), (s * 0.14, -0.9), 7);
    }
    for (row, y) in [-0.62, -0.28].into_iter().enumerate() {
        for x in [-0.66, -0.34, 0.2, 0.5] {
            tent(p, Spot::new(to(x, y).x, to(x, y).y, 0.27 + row as f32 * 0.02, 0.02), Tone::Wall);
        }
    }
    for x in [-0.66, -0.34, 0.2, 0.5] {
        tent(p, Spot::new(to(x, 0.64).x, to(x, 0.64).y, 0.32, 0.02), Tone::Wall);
    }
    pavilion(p, Spot::new(0.0, 0.2, 0.55, 0.028), Tone::Wall, Tone::Roof);
    for s in [-1.0, 1.0] {
        p.line(&[to(s * 0.92, -0.84), to(s * 0.92, -0.16)], 0.06, Tone::Ink);
        p.line(&[to(s * 0.92, 0.2), to(s * 0.92, 0.84)], 0.06, Tone::Ink);
        wall(p, (s * 0.86, 0.96), (s * 0.14, 0.96), 8);
    }
}

/// A tent for the wounded, two men bring one on a stretcher.
fn hospital(p: &mut Pen) {
    p.part = 0.8;
    let s = Spot::new(0.0, 0.0, 1.0, 0.04);
    s.shape(p, &[(-1.45, 0.3), (-1.45, 0.95), (1.0, 0.95), (1.0, 0.3)], Tone::Snow);
    s.shape(p, &[(-1.6, 0.9), (-1.2, 1.65), (0.75, 1.65), (1.15, 0.9)], Tone::Snow);
    s.area(p, &[(0.5, 0.94), (0.45, 1.61), (0.73, 1.61), (1.09, 0.94)], Tone::Ice);
    s.shape(p, &[(0.2, 0.3), (0.2, 0.84), (0.72, 0.84), (0.72, 0.3)], Tone::Ink);
    s.shape(p, &[(0.2, 0.84), (0.2, 0.3), (0.3, 0.42), (0.4, 0.84)], Tone::Ice);
    // A green cross.
    s.area(p, &[(-0.64, 1.02), (-0.64, 1.54), (-0.44, 1.54), (-0.44, 1.02)], Tone::DarkLeaf);
    s.area(p, &[(-0.8, 1.18), (-0.8, 1.38), (-0.28, 1.38), (-0.28, 1.18)], Tone::DarkLeaf);
    let look = Look { hat: Hat::Hair, coat: Tone::Wall, legs: Tone::Earth, trim: Tone::DarkEarth };
    let (a, b) = (s.inner(-1.35, -0.2, 0.95), s.inner(0.15, -0.2, 0.95));
    man(p, a, look);
    man(p, b, Look { trim: Tone::Coal, ..look });
    s.bar(p, &[(-1.2, 0.2), (0.2, 0.2)], 0.05, Tone::Wood);
    // The wounded under his blanket.
    let w = s.inner(-0.84, 0.34, 0.12);
    s.shape(p, &[(-0.98, 0.22), (-0.95, 0.32), (-0.72, 0.32), (-0.68, 0.22)], Tone::Snow);
    head(p, w.turned(1.3), Hat::Hair, Tone::Autumn);
    s.shape(
        p,
        &[(-0.7, 0.22), (-0.66, 0.42), (-0.4, 0.45), (-0.1, 0.36), (-0.02, 0.42), (0.02, 0.22)],
        Tone::Blue,
    );
    arm(p, a, &[(-0.02, 0.66), (0.0, 0.48), (0.16, 0.42)], Tone::Wall);
    arm(p, b, &[(-0.02, 0.66), (-0.1, 0.5), (0.0, 0.42)], Tone::Wall);
}
