//! Seas, and water on the land.

pub(super) mod coast;
pub(super) mod lake;
pub(super) mod ocean;
mod ocean_props;
pub(super) mod river;
pub(super) mod waterfall;

use super::{
    edge::{self, closed, within},
    land::isle,
    pen::{self, Art, Pen},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};

const O: Pos2 = Pos2::ZERO;

pub fn ocean(n: usize) -> Art {
    let mut p = Pen::new(1, n);
    let (r, rough, color) = [
        (vec2(1.0, 0.62), 0.14, Tone::Sea),
        (vec2(1.0, 0.95), 0.2, Tone::Sea),
        (vec2(1.0, 0.36), 0.25, Tone::Sea),
        (vec2(1.0, 0.7), 0.12, Tone::Deep),
        (vec2(0.6, 1.0), 0.3, Tone::Sea),
        (vec2(1.0, 0.5), 0.55, Tone::Deep),
    ][n];
    let edge = p.blob(O, r, rough, 110);
    let inner = |far: f32| -> Vec<Pos2> { edge.iter().map(|e| (e.to_vec2() * far).to_pos2()).collect() };
    // It fades into the paper, so that several can be put side by side.
    p.area(&edge, Tone::Shallow);
    p.area(&inner(0.93), Tone::Sea);
    if color == Tone::Deep {
        p.area(&inner(0.78), Tone::Deep);
    }
    let light = if color == Tone::Deep { Tone::Shallow } else { Tone::Foam };
    p.waves(O, r * 0.74, [22, 30, 14, 20, 20, 12][n], 0.05, light);
    p.done()
}

/// Small waves all over the sea around the land.
pub fn open() -> Art {
    let mut p = Pen::new(9, 0);
    for row in 0..9 {
        for column in 0..9 {
            let shift = if row % 2 == 0 { 0.0 } else { 0.5 };
            let off = vec2(p.between(-0.2, 0.2), p.between(-0.15, 0.15));
            let at = pos2((column as f32 + shift + off.x) / 9.5, (row as f32 + off.y) / 14.0);
            p.waves(at, vec2(0.0, 0.0), 1, 0.014, Tone::Foam);
        }
    }
    p.done()
}

pub fn lake(n: usize) -> Art {
    let mut p = Pen::new(5, n);
    let (r, rough) = [
        (vec2(1.0, 0.6), 0.25),
        (vec2(1.0, 0.95), 0.2),
        (vec2(1.0, 0.3), 0.4),
        (vec2(1.0, 0.7), 0.65),
        (vec2(0.5, 1.0), 0.35),
        (vec2(1.0, 0.62), 0.3),
        (vec2(1.0, 0.5), 0.85),
        (vec2(1.0, 0.66), 0.2),
    ][n];
    let edge = match n {
        // Bent around a hill.
        2 => closed(&[
            (-1.0, 0.25),
            (-0.8, -0.2),
            (-0.3, -0.42),
            (0.3, -0.4),
            (0.8, -0.15),
            (1.0, 0.3),
            (0.75, 0.42),
            (0.45, 0.1),
            (0.0, -0.05),
            (-0.45, 0.1),
            (-0.75, 0.45),
        ]),
        // With three arms.
        6 => closed(&[
            (-1.0, -0.35),
            (-0.7, -0.5),
            (-0.25, -0.2),
            (0.15, -0.25),
            (0.6, -0.6),
            (0.95, -0.55),
            (0.75, -0.2),
            (0.38, 0.1),
            (0.3, 0.5),
            (0.1, 0.8),
            (-0.12, 0.72),
            (-0.12, 0.3),
            (-0.45, 0.05),
            (-0.85, -0.12),
        ]),
        _ => p.blob(O, r, rough, 90),
    };
    p.ring(&edge, 0.13, Tone::Sand);
    p.shape(&edge, Tone::Sea, 0.022);
    p.ring(&within(&edge, 0.06), 0.014, Tone::Shallow);
    if n >= 3 && n != 6 {
        let deep: Vec<Pos2> = edge.iter().map(|e| (e.to_vec2() * 0.6).to_pos2()).collect();
        p.area(&deep, Tone::Deep);
    }
    match n {
        2 => p.waves(pos2(0.0, -0.22), vec2(0.6, 0.04), 4, 0.09, Tone::Foam),
        6 => p.waves(pos2(0.1, -0.02), vec2(0.3, 0.16), 4, 0.09, Tone::Foam),
        _ => p.waves(O, r * 0.55, 6, 0.08, Tone::Foam),
    }
    if n == 5 {
        isle(&mut p, pos2(0.1, 0.0), vec2(0.28, 0.18), 0.3, Tone::Meadow);
        p.conifer(pos2(0.1, 0.05), 0.3, Tone::DarkLeaf, false);
    }
    if n == 7 {
        for x in [-0.95, -0.82, 0.85] {
            p.conifer(pos2(x, 0.5), 0.45, Tone::DarkLeaf, false);
        }
        p.stone(pos2(0.55, 0.62), 0.13, Tone::Rock);
    }
    p.done()
}

/// A river from its spring to its mouth, growing on the way.
fn stream(all: &mut Vec<(Vec<Pos2>, f32)>, points: &[(f32, f32)], from: f32, to: f32) {
    let way = Pen::smooth(&points.iter().map(|(x, y)| pos2(*x, *y)).collect::<Vec<_>>());
    let pieces = way.len() / 4;
    for i in 0..pieces {
        let end = if i + 1 == pieces { way.len() } else { (i * 4 + 6).min(way.len()) };
        all.push((way[i * 4..end].to_vec(), from + (to - from) * i as f32 / pieces as f32));
    }
}

pub fn river(n: usize) -> Art {
    let mut p = Pen::new(6, n);
    let mut all = vec![];
    match n {
        0 => stream(
            &mut all,
            &[(-1.0, -0.2), (-0.6, 0.1), (-0.2, -0.15), (0.2, 0.12), (0.6, -0.1), (1.0, 0.1)],
            0.02,
            0.07,
        ),
        1 => stream(
            &mut all,
            &[
                (-1.0, 0.0),
                (-0.8, 0.4),
                (-0.55, -0.35),
                (-0.25, 0.4),
                (0.05, -0.35),
                (0.35, 0.35),
                (0.65, -0.2),
                (1.0, 0.1),
            ],
            0.03,
            0.08,
        ),
        2 => {
            stream(
                &mut all,
                &[(-1.0, -0.6), (-0.6, -0.4), (-0.3, -0.05), (0.1, 0.0), (0.5, 0.15), (1.0, 0.1)],
                0.02,
                0.08,
            );
            stream(&mut all, &[(-0.9, 0.55), (-0.5, 0.4), (-0.3, 0.1), (0.05, 0.0)], 0.02, 0.05);
        }
        3 => {
            stream(&mut all, &[(-1.0, 0.0), (-0.6, 0.12), (-0.2, -0.08), (0.2, 0.0)], 0.04, 0.08);
            for (y, w) in [(-0.5, 0.04), (-0.18, 0.05), (0.16, 0.05), (0.5, 0.04)] {
                stream(&mut all, &[(0.2, 0.0), (0.5, y * 0.35), (0.75, y * 0.8), (1.0, y)], 0.055, w);
            }
        }
        4 => stream(
            &mut all,
            &[(-0.5, -1.0), (-0.4, -0.5), (-0.5, 0.0), (-0.3, 0.45), (0.1, 0.55), (0.6, 0.5), (1.0, 0.6)],
            0.03,
            0.1,
        ),
        5 => stream(
            &mut all,
            &[(0.0, -1.0), (0.14, -0.7), (-0.12, -0.35), (0.14, 0.0), (-0.1, 0.35), (0.1, 0.7), (0.0, 1.0)],
            0.02,
            0.07,
        ),
        6 => {
            stream(&mut all, &[(-1.0, 0.3), (-0.5, 0.1), (0.0, 0.2), (0.5, 0.0), (1.0, 0.1)], 0.03, 0.09);
            stream(&mut all, &[(-0.75, -0.5), (-0.6, -0.2), (-0.5, 0.1)], 0.015, 0.035);
            stream(&mut all, &[(-0.1, -0.6), (-0.1, -0.2), (0.0, 0.2)], 0.015, 0.04);
            stream(&mut all, &[(0.3, 0.7), (0.35, 0.3), (0.5, 0.0)], 0.015, 0.04);
        }
        _ => stream(
            &mut all,
            &[(-1.0, 0.08), (-0.6, -0.1), (-0.1, 0.08), (0.4, -0.06), (1.0, 0.1)],
            0.15,
            0.24,
        ),
    }
    for (way, width) in &all {
        p.line(way, width + 0.03, Tone::Ink);
    }
    for (way, width) in &all {
        p.line(way, *width, Tone::Sea);
    }
    for (way, width) in all.iter().filter(|a| a.1 > 0.045).step_by(2) {
        let side: Vec<_> = way.iter().take(4).map(|a| *a + vec2(0.0, width * 0.16)).collect();
        p.line(&side, width * 0.13, Tone::Foam);
    }
    if n == 7 {
        // So broad that there are islands in it.
        for (x, y, r) in [(-0.13, 0.07, 0.1), (0.5, -0.05, 0.14)] {
            let edge = p.blob(pos2(x, y), vec2(r, r * 0.4), 0.2, 26);
            p.shape(&edge, Tone::Meadow, 0.012);
        }
        p.conifer(pos2(0.47, -0.04), 0.13, Tone::DarkLeaf, false);
        p.conifer(pos2(0.54, -0.03), 0.11, Tone::DarkLeaf, false);
    }
    p.done()
}

pub fn waterfall(n: usize) -> Art {
    let mut p = Pen::new(7, n);
    // For each step: where the water falls, how wide and how high.
    let (steps, high): (&[(f32, f32)], f32) = [
        (&[(0.0, 0.5)][..], 1.5),
        (&[(0.0, 1.1)][..], 0.9),
        (&[(-0.2, 0.5), (0.15, 0.6)][..], 0.8),
        (&[(-0.35, 0.26), (0.0, 0.34), (0.38, 0.22)][..], 0.0),
        (&[(0.1, 0.3), (-0.15, 0.4), (0.1, 0.55)][..], 0.55),
    ][n];
    let wall = |p: &mut Pen, y: f32, high: f32| {
        // Rough rock, a little wider at its foot.
        let side = |p: &mut Pen, s: f32| -> Vec<Pos2> {
            (0..=5)
                .map(|i| i as f32 / 5.0)
                .map(|t| pos2(s * (0.86 + 0.16 * t + p.between(-0.05, 0.05)), y + t * high))
                .collect()
        };
        let (left, mut right) = (side(p, -1.0), side(p, 1.0));
        right.reverse();
        p.area(&[&left[..], &right].concat(), Tone::Rock);
        let inner = (0..=5).map(|i| pos2(0.62 + 0.07 * (i as f32 * 2.3).sin(), y + i as f32 / 5.0 * high));
        p.area(&right.iter().copied().chain(inner).collect::<Vec<_>>(), Tone::DarkRock);
        p.ring(&[&left[..], &right].concat(), 0.028, Tone::Ink);
        for i in 0..8 {
            let x = -0.8 + i as f32 * 0.22;
            let from = pos2(x, y + p.between(0.15, 0.5) * high);
            p.line(&[from, from + vec2(0.05, 0.1), from + vec2(0.02, 0.2)], 0.018, Tone::Ink);
        }
        // Grass hangs over the edge.
        let hem = (0..=24).rev().map(|i| {
            let t = i as f32 / 24.0;
            pos2(t * 1.96 - 0.98, y + 0.03 + 0.06 * (t * 29.0).sin().abs())
        });
        let back = (0..=12).map(|i| {
            let t = i as f32 / 12.0;
            pos2(t * 1.84 - 0.92, y - 0.17 - 0.03 * (t * 8.0).sin())
        });
        p.shape(&back.chain(hem).collect::<Vec<_>>(), Tone::Meadow, 0.024);
    };
    let fall = |p: &mut Pen, x: f32, w: f32, y: f32, high: f32| {
        // The water bends over the edge and spreads on its way down.
        let on = |side: f32, t: f32| pos2(x + side * w * (0.43 + 0.1 * t), y - 0.18 + t * (high + 0.2));
        let edge = [on(-1.0, 0.0), on(1.0, 0.0), on(1.0, 1.0), on(-1.0, 1.0)];
        p.area(&edge, Tone::Shallow);
        let lines = (w / 0.085) as usize;
        for i in 1..lines {
            let side = i as f32 / lines as f32 * 2.0 - 1.0;
            let (from, to) = (p.between(0.0, 0.25), p.between(0.7, 1.0));
            let color = if i % 2 == 0 { Tone::Foam } else { Tone::Sea };
            p.line(&[on(side, from), on(side, to)], 0.026, color);
        }
        for side in [-1.0, 1.0] {
            p.line(&[on(side, 0.0), on(side, 1.0)], 0.02, Tone::Ink);
        }
    };
    let mut y = 0.0;
    if high == 0.0 {
        wall(&mut p, 0.0, 1.1);
        for (x, w) in steps {
            fall(&mut p, *x, *w, 0.0, 1.1);
        }
        y = 1.1;
    } else {
        for (x, w) in steps {
            wall(&mut p, y, high);
            fall(&mut p, *x, *w, y, high);
            y += high;
        }
    }
    let pool = p.blob(pos2(0.0, y + 0.12), vec2(1.1, 0.26), 0.15, 40);
    p.shape(&pool, Tone::Sea, 0.028);
    p.stone(pos2(-0.86, y + 0.02), 0.17, Tone::Rock);
    p.stone(pos2(0.9, y + 0.05), 0.2, Tone::Rock);
    if n != 1 {
        p.conifer(pos2(-0.72, -0.08), 0.42, Tone::DarkLeaf, false);
    }
    if n.is_multiple_of(2) {
        p.conifer(pos2(0.74, -0.08), 0.36, Tone::DarkLeaf, false);
    }
    let falls: Vec<_> =
        if high == 0.0 { steps.to_vec() } else { steps.last().copied().into_iter().collect() };
    for (x, w) in falls {
        for i in 0..5 {
            let at = pos2(x - w / 2.0 + w * i as f32 / 4.0, y + 0.02);
            p.area(&Pen::oval(at, vec2(0.11, 0.08)), Tone::Foam);
        }
    }
    p.waves(pos2(0.0, y + 0.2), vec2(0.7, 0.08), 3, 0.12, Tone::Foam);
    p.done()
}
