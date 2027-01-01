//! The other half of the forts.

use super::army_props::*;
use super::pen::{Pen, shade};
use crate::theme::Tone;
use eframe::egui::{Vec2, pos2, vec2};
use std::f32::consts::PI;

pub fn more(p: &mut Pen, n: usize) {
    let s = Spot::new(0.0, 0.0, 1.0, 0.045);
    match n {
        8 => {
            // A square tower seen at its edge, with a gallery of wood.
            p.part = 0.5;
            s.shape(
                p,
                &[(-0.55, 0.0), (-0.5, 0.3), (-0.5, 2.0), (0.22, 2.0), (0.22, 0.3), (0.25, 0.0)],
                Tone::Wall,
            );
            s.shape(
                p,
                &[(0.25, 0.0), (0.22, 0.3), (0.22, 2.0), (0.6, 2.0), (0.6, 0.38), (0.66, 0.12)],
                Tone::DarkRock,
            );
            p.shape(&arch(s.to(-0.16, 0.0), 0.32, 0.5), Tone::Wood, 0.04);
            for (x, y) in [(-0.2, 0.85), (-0.2, 1.45)] {
                s.area(p, &[(x, y), (x, y + 0.3), (x + 0.12, y + 0.3), (x + 0.12, y)], Tone::Ink);
            }
            s.area(p, &[(0.38, 1.1), (0.38, 1.4), (0.46, 1.42), (0.46, 1.12)], Tone::Ink);
            bricks(p, s.to(-0.14, 1.0), vec2(0.27, 0.7), 9, 0.06, 0.028);
            s.shape(p, &[(-0.64, 1.9), (-0.64, 2.3), (0.3, 2.3), (0.3, 1.9)], Tone::Earth);
            s.shape(p, &[(0.3, 1.9), (0.3, 2.3), (0.74, 2.34), (0.74, 1.96)], Tone::DarkEarth);
            for x in [-0.5, -0.25, 0.0] {
                s.area(p, &[(x, 2.05), (x, 2.17), (x + 0.12, 2.17), (x + 0.12, 2.05)], Tone::Ink);
            }
            s.shape(p, &[(-0.74, 2.26), (-0.2, 2.95), (0.3, 2.95), (0.36, 2.26)], Tone::Roof);
            s.shape(p, &[(0.36, 2.26), (0.3, 2.95), (0.84, 2.32)], Tone::DarkEarth);
        }
        9 => bunker(p, s),
        10 => {
            // A blockhouse of logs, its upper floor wider.
            p.part = 0.6;
            s.shape(p, &[(-0.72, 0.0), (-0.72, 0.9), (0.72, 0.9), (0.72, 0.0)], Tone::Earth);
            s.area(p, &[(0.42, 0.02), (0.42, 0.9), (0.7, 0.9), (0.7, 0.02)], Tone::DarkEarth);
            for y in [0.18, 0.36, 0.54, 0.72] {
                s.line(p, &[(-0.8, y), (0.8, y)], 0.8);
            }
            s.shape(p, &[(-0.17, 0.0), (-0.17, 0.62), (0.17, 0.62), (0.17, 0.0)], Tone::Wood);
            s.line(p, &[(-0.14, 0.06), (0.14, 0.56)], 0.9);
            s.shape(p, &[(-1.0, 0.86), (-1.0, 1.66), (1.0, 1.66), (1.0, 0.86)], Tone::Earth);
            s.area(p, &[(0.62, 0.88), (0.62, 1.64), (0.98, 1.64), (0.98, 0.88)], Tone::DarkEarth);
            for y in [1.02, 1.18, 1.34, 1.5] {
                s.line(p, &[(-1.08, y), (1.08, y)], 0.8);
            }
            for x in [-0.7, -0.25, 0.25, 0.7] {
                s.shape(p, &[(x - 0.1, 1.18), (x - 0.1, 1.34), (x + 0.1, 1.34), (x + 0.1, 1.18)], Tone::Ink);
            }
            for x in [-0.45, 0.45] {
                s.shape(
                    p,
                    &[(x - 0.06, 0.3), (x - 0.06, 0.54), (x + 0.06, 0.54), (x + 0.06, 0.3)],
                    Tone::Ink,
                );
            }
            s.shape(p, &[(-1.2, 1.6), (-0.5, 2.3), (0.5, 2.3), (1.2, 1.6)], Tone::DarkRock);
            s.area(p, &[(0.7, 1.63), (0.3, 2.27), (0.48, 2.27), (1.11, 1.63)], Tone::Soft);
            s.line(p, &[(-0.88, 1.94), (0.88, 1.94)], 0.8);
            flag(p, s.inner(0.0, 2.28, 0.75), Tone::Roof);
        }
        11 => border_wall(p),
        12 => {
            // The fire that calls for help, on its tower on a rock.
            p.part = 0.6;
            let rock = [
                (-1.0, -0.1),
                (-0.8, 0.3),
                (-0.55, 0.42),
                (-0.4, 0.7),
                (0.38, 0.72),
                (0.5, 0.45),
                (0.85, 0.25),
                (1.05, -0.1),
            ];
            s.shape(p, &rock, Tone::Rock);
            s.area(
                p,
                &[
                    (0.12, -0.08),
                    (0.28, 0.4),
                    (0.16, 0.7),
                    (0.36, 0.7),
                    (0.48, 0.43),
                    (0.83, 0.23),
                    (1.01, -0.08),
                ],
                Tone::DarkRock,
            );
            s.line(p, &[(-0.5, 0.1), (-0.3, 0.3), (-0.34, 0.5)], 0.9);
            s.shape(p, &[(-0.36, 0.68), (-0.25, 2.1), (0.25, 2.1), (0.36, 0.68)], Tone::Wall);
            s.area(p, &[(0.12, 0.7), (0.09, 2.08), (0.23, 2.08), (0.33, 0.7)], Tone::Rock);
            p.shape(&arch(s.to(-0.06, 0.7), 0.22, 0.38), Tone::Wood, 0.035);
            s.area(p, &[(-0.06, 1.5), (-0.06, 1.75), (0.04, 1.75), (0.04, 1.5)], Tone::Ink);
            s.shape(p, &[(-0.25, 2.04), (-0.42, 2.24), (0.42, 2.24), (0.25, 2.04)], Tone::Rock);
            flames(p, s.inner(0.0, 2.44, 1.1));
            s.shape(p, &[(-0.42, 2.24), (-0.48, 2.54), (0.48, 2.54), (0.42, 2.24)], Tone::Coal);
            for (x, y) in [(-0.8, 2.75), (-0.72, 3.15), (0.8, 2.75), (0.72, 3.15)] {
                p.line(&s.all(&[(x, y), (x * 1.3, y + (y - 2.6) * 0.3)]), 0.06, Tone::Gold);
            }
        }
        13 => citadel(p, s),
        14 => coast(p, s),
        _ => ruin(p, s),
    }
}

/// A bunker of concrete in the grass, wire in front of it.
fn bunker(p: &mut Pen, s: Spot) {
    p.part = 0.6;
    let hill = [
        (-1.9, 0.0),
        (-1.5, 0.42),
        (-0.9, 0.95),
        (0.0, 1.18),
        (0.9, 0.98),
        (1.5, 0.45),
        (1.9, 0.0),
        (0.0, -0.12),
    ];
    p.shape(&s.soft(&hill), Tone::Leaf, 0.045);
    p.area(&s.soft(&[(0.7, 1.0), (1.45, 0.46), (1.8, 0.02), (1.2, 0.0), (1.1, 0.5)]), Tone::DarkLeaf);
    s.shape(p, &[(-1.15, 0.0), (-1.0, 0.72), (0.7, 0.72), (0.8, 0.0)], Tone::Smoke);
    s.shape(p, &[(0.8, 0.0), (0.7, 0.72), (1.1, 0.62), (1.25, 0.02)], Tone::DarkRock);
    s.shape(p, &[(-1.15, 0.68), (-1.05, 0.9), (0.8, 0.9), (1.2, 0.76), (1.2, 0.58), (0.8, 0.68)], Tone::Rock);
    // The slit steps inwards, the gun looks out.
    s.shape(p, &[(-0.85, 0.24), (-0.85, 0.58), (0.45, 0.58), (0.45, 0.24)], Tone::DarkRock);
    s.area(p, &[(-0.72, 0.31), (-0.72, 0.51), (0.32, 0.51), (0.32, 0.31)], Tone::Ink);
    s.bar(p, &[(-0.2, 0.41), (-0.36, 0.3)], 0.13, Tone::Coal);
    s.disc(p, -0.37, 0.29, 0.08, Tone::Iron);
    for (x, y) in [(-1.35, 0.42), (-0.5, 1.04), (0.45, 1.06), (1.4, 0.42)] {
        p.tuft(s.to(x, y), 0.17, Tone::DarkLeaf);
    }
    // Wire in loops between posts.
    for i in 0..13 {
        let at = s.to(-1.68 + i as f32 * 0.28, -0.1);
        p.ring(&round(at, vec2(0.19, 0.16)), 0.028, Tone::Ink);
    }
    for x in [-1.7, -0.57, 0.57, 1.7] {
        s.bar(p, &[(x, -0.3), (x, 0.14)], 0.07, Tone::Wood);
    }
}

/// A wall that follows the hills as far as one sees.
fn border_wall(p: &mut Pen) {
    let hills = [
        (
            vec![
                (-2.0, 0.35),
                (-1.9, -0.5),
                (-1.2, -0.95),
                (-0.3, -0.75),
                (0.6, -1.2),
                (1.4, -1.35),
                (2.0, -1.0),
                (2.1, 0.35),
            ],
            Tone::Leaf,
        ),
        (
            vec![
                (-2.05, 0.45),
                (-2.0, 0.0),
                (-1.3, -0.25),
                (-0.4, -0.1),
                (0.5, -0.5),
                (1.3, -0.45),
                (2.1, 0.0),
                (2.1, 0.45),
            ],
            Tone::Meadow,
        ),
    ];
    for (k, (hill, color)) in hills.into_iter().enumerate() {
        let edge = super::edge::closed(&hill);
        p.shape(&edge, color, 0.04);
        // The far piece of the wall is smaller than the near one.
        let (high, foot): (f32, &[(f32, f32)]) = if k == 0 {
            (0.24, &[(-1.85, -0.42), (-1.2, -0.84), (-0.3, -0.64), (0.6, -1.06), (1.4, -1.2), (1.95, -0.85)])
        } else {
            (0.42, &[(-2.05, 0.18), (-1.3, -0.05), (-0.4, 0.12), (0.5, -0.24), (1.3, -0.18), (2.1, 0.22)])
        };
        let way = Pen::smooth(&foot.iter().map(|&(x, y)| pos2(x, y)).collect::<Vec<_>>());
        let up = vec2(0.0, -high);
        for i in (0..way.len() - 1).step_by(2) {
            let (a, b) = (way[i] + up, way[i] + (way[i + 1] - way[i]) * 1.1 + up);
            p.shape(&[a, a + up * 0.3, b + up * 0.3, b], Tone::Wall, 0.028);
        }
        let face: Vec<_> = way.iter().copied().chain(way.iter().rev().map(|q| *q + up)).collect();
        p.shape(&face, Tone::Wall, 0.04);
        let low: Vec<_> = way.iter().map(|q| *q + up * 0.18).collect();
        p.line(&low, high * 0.22, Tone::Rock);
        p.line(&way, 0.04, Tone::Ink);
        for i in [1, 3] {
            let (x, y) = foot[i];
            p.tower(pos2(x, y + 0.05), high * 1.35, high * 2.1, None);
        }
    }
}

/// Walls in three steps around a crag, the keep on its top.
fn citadel(p: &mut Pen, s: Spot) {
    let crag = [
        (-2.1, 0.0),
        (-1.9, 0.5),
        (-1.72, 0.64),
        (-1.6, 1.0),
        (-1.3, 1.22),
        (-1.1, 1.66),
        (-0.8, 1.9),
        (0.8, 1.9),
        (1.14, 1.62),
        (1.3, 1.2),
        (1.62, 1.04),
        (1.74, 0.62),
        (1.95, 0.45),
        (2.1, 0.0),
    ];
    s.shape(p, &crag, Tone::Rock);
    s.area(
        p,
        &[
            (0.7, 0.02),
            (0.95, 0.35),
            (0.8, 0.7),
            (0.5, 1.86),
            (0.78, 1.86),
            (1.11, 1.6),
            (1.27, 1.18),
            (1.59, 1.02),
            (1.71, 0.6),
            (1.92, 0.43),
            (2.05, 0.02),
        ],
        Tone::DarkRock,
    );
    // The road up to the gate.
    s.shape(p, &[(-0.9, 0.0), (-0.3, 0.2), (-0.2, 0.55), (0.2, 0.55), (0.12, 0.14), (-0.3, 0.0)], Tone::Sand);
    for way in [[(-1.6, 0.1), (-1.46, 0.3), (-1.5, 0.46)], [(1.3, 0.1), (1.42, 0.24), (1.36, 0.4)]] {
        s.line(p, &way, 0.9);
    }
    p.tower(s.to(-0.42, 1.95), 0.36, 1.05, Some(Tone::Blue));
    p.tower(s.to(0.44, 1.95), 0.36, 1.2, Some(Tone::Blue));
    p.tower(s.to(0.0, 1.95), 0.5, 1.7, Some(Tone::Blue));
    pennant(p, s.inner(0.0, 4.25, 0.42), Tone::Gold);
    for (y, half, high, count, towers) in
        [(1.72, 0.68, 0.42, 6, 0.3), (1.08, 1.0, 0.42, 8, 0.34), (0.48, 1.36, 0.46, 9, 0.4)]
    {
        teeth(p, -half, -(y + high), half * 2.0, count, Tone::Wall, 0.035);
        s.shape(p, &[(-half, y), (-half, y + high), (half, y + high), (half, y)], Tone::Wall);
        s.area(
            p,
            &[
                (half * 0.45, y + 0.02),
                (half * 0.45, y + high - 0.02),
                (half, y + high - 0.02),
                (half, y + 0.02),
            ],
            Tone::Rock,
        );
        for k in [-1.0, 1.0] {
            p.tower(s.to(k * half, y), towers, high * 1.55, None);
        }
    }
    for (x, y, size) in [(0.0, 0.48, 0.36), (-0.35, 1.08, 0.22), (0.1, 1.72, 0.2)] {
        p.shape(&arch(s.to(x, y), size, size * 0.95), Tone::Wood, 0.035);
    }
}

/// A battery of stone at the sea, its guns look over the water.
fn coast(p: &mut Pen, s: Spot) {
    flag(p, s.inner(-0.35, 1.2, 1.0), Tone::Roof);
    let bow = |half: f32, y: f32| {
        (0..=12).map(move |i| PI - i as f32 / 12.0 * PI).map(move |a| (a.cos() * half, y - a.sin() * 0.22))
    };
    let wall: Vec<_> = bow(1.5, 0.2).chain([(1.4, 1.2), (-1.4, 1.2)]).collect();
    // Guns on the platform.
    for x in [-0.95, 0.0, 0.9] {
        let g = s.inner(x, 1.2, 0.62);
        cannon(p, g, Tone::Coal);
    }
    s.shape(p, &wall, Tone::Wall);
    s.area(p, &[(0.75, 0.03), (0.72, 1.18), (1.37, 1.18), (1.46, 0.2), (1.2, 0.1)], Tone::Rock);
    s.shape(p, &[(-1.5, 1.14), (-1.5, 1.34), (1.5, 1.34), (1.5, 1.14)], Tone::Rock);
    s.line(p, &[(-1.44, 0.46), (-0.8, 0.34), (0.0, 0.3), (0.8, 0.34), (1.44, 0.46)], 0.9);
    // Openings with the mouths of more guns.
    for (x, y, wide) in
        [(-1.08, 0.6, 0.22), (-0.56, 0.55, 0.3), (0.0, 0.53, 0.32), (0.56, 0.55, 0.3), (1.08, 0.6, 0.22)]
    {
        p.shape(&arch(s.to(x, y), wide, 0.42), Tone::Ink, 0.04);
        s.disc(p, x, y + 0.16, 0.09, Tone::Iron);
        p.area(&round(s.to(x, y + 0.16), Vec2::splat(0.035)), Tone::Ink);
    }
    for (x, y, r) in [(-1.55, 0.05, 0.3), (1.6, 0.08, 0.32), (-1.1, -0.1, 0.2), (1.15, -0.1, 0.22)] {
        p.stone(s.to(x, y), r, Tone::Rock);
    }
    let crest: Vec<_> =
        (0..=40).map(|i| -2.0 + i as f32 * 0.1).map(|x| pos2(x, 0.14 + (x * 9.0).sin() * 0.05)).collect();
    p.shape(&[crest, vec![pos2(1.85, 0.62), pos2(-1.85, 0.62)]].concat(), Tone::Sea, 0.035);
    p.waves(pos2(0.0, 0.4), vec2(1.5, 0.1), 7, 0.14, Tone::Foam);
}

/// What the years left of a fort.
fn ruin(p: &mut Pen, s: Spot) {
    p.part = 0.8;
    ground(p, pos2(0.0, 0.02), vec2(1.85, 0.3), Tone::Meadow);
    p.leafy(pos2(0.42, -0.05), 1.45, Tone::Leaf);
    // A broken drum, the sky shows through its window.
    s.shape(
        p,
        &[
            (0.95, 0.0),
            (0.98, 1.5),
            (1.1, 1.36),
            (1.2, 1.55),
            (1.34, 1.2),
            (1.5, 1.14),
            (1.52, 0.86),
            (1.64, 0.75),
            (1.66, 0.0),
        ],
        Tone::DarkRock,
    );
    s.shape(
        p,
        &[
            (-1.6, 0.0),
            (-1.55, 1.95),
            (-1.38, 1.95),
            (-1.38, 1.8),
            (-1.24, 1.8),
            (-1.2, 1.98),
            (-1.02, 1.74),
            (-0.92, 1.38),
            (-0.8, 1.3),
            (-0.78, 0.0),
        ],
        Tone::Wall,
    );
    s.area(
        p,
        &[(-1.06, 0.02), (-1.08, 1.76), (-1.03, 1.72), (-0.93, 1.36), (-0.82, 1.28), (-0.8, 0.02)],
        shade(Tone::Rock),
    );
    s.shape(p, &[(-1.36, 1.1), (-1.36, 1.42), (-1.2, 1.42), (-1.2, 1.1)], Tone::Ink);
    bricks(p, s.to(-1.32, 0.68), vec2(0.16, 0.35), 5, 0.07, 0.028);
    // The wall between with half of its gate.
    let wall = [
        (-0.8, 0.0),
        (-0.8, 0.95),
        (-0.55, 0.9),
        (-0.45, 1.05),
        (-0.2, 1.02),
        (-0.02, 0.88),
        (0.04, 0.72),
        (-0.08, 0.7),
        (-0.22, 0.58),
        (-0.28, 0.4),
        (-0.28, 0.0),
    ];
    s.shape(p, &wall, Tone::Wall);
    s.shape(
        p,
        &[(0.4, 0.0), (0.38, 0.42), (0.5, 0.56), (0.62, 0.52), (0.72, 0.7), (0.98, 0.78), (0.98, 0.0)],
        Tone::Wall,
    );
    bricks(p, s.to(-0.54, 0.5), vec2(0.15, 0.3), 4, 0.07, 0.028);
    bricks(p, s.to(0.7, 0.28), vec2(0.18, 0.16), 3, 0.07, 0.028);
    // Ivy.
    for (x, y, r) in
        [(-1.5, 0.3, 0.16), (-1.44, 0.55, 0.13), (-1.52, 0.78, 0.1), (1.5, 0.3, 0.16), (1.44, 0.56, 0.12)]
    {
        let edge = p.blob(s.to(x, y), Vec2::splat(r), 0.3, 14);
        p.shape(&edge, Tone::DarkLeaf, 0.03);
    }
    for (x, y, r) in [
        (0.1, -0.02, 0.15),
        (-0.12, -0.12, 0.11),
        (0.62, -0.1, 0.15),
        (-0.72, -0.12, 0.13),
        (1.3, -0.12, 0.12),
    ] {
        p.stone(s.to(x, y), r, Tone::Rock);
    }
    for x in [-1.1, 0.3, 1.0] {
        p.tuft(s.to(x, -0.14), 0.16, Tone::DarkLeaf);
    }
}
