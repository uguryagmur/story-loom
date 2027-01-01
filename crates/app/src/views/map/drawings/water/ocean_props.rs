//! What the seas, coasts, lakes, rivers and waterfalls have in common.

use super::pen::{Pen, shade};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};

/// The line of ink around large shapes, in drawings about 2 wide.
pub const INK: f32 = 0.042;

pub fn way(points: &[(f32, f32)]) -> Vec<Pos2> {
    points.iter().map(|(x, y)| pos2(*x, *y)).collect()
}
/// A soft open line.
pub fn soft(points: &[(f32, f32)]) -> Vec<Pos2> {
    Pen::smooth(&way(points))
}
/// Larger or smaller around a point.
pub fn scaled(edge: &[Pos2], at: Pos2, by: f32) -> Vec<Pos2> {
    edge.iter().map(|e| at + (*e - at) * by).collect()
}

/// Something solid with its side without sun.
pub fn solid(p: &mut Pen, edge: &[Pos2], dark: &[Pos2], color: Tone) {
    p.under(edge, color);
    p.area(dark, shade(color));
    p.ring(edge, INK, Tone::Ink);
}

/// Open water that fades into the paper; `deep` also has a dark middle.
pub fn open_sea(p: &mut Pen, r: Vec2, rough: f32, deep: bool) -> Vec<Pos2> {
    let edge = p.blob(Pos2::ZERO, r, rough, 100);
    p.area(&edge, Tone::Shallow);
    p.area(&scaled(&edge, Pos2::ZERO, 0.93), Tone::Sea);
    if deep {
        p.area(&scaled(&edge, Pos2::ZERO, 0.76), Tone::Deep);
    }
    edge
}

/// Three bows of a wave beside each other.
pub fn ripple(p: &mut Pen, x: f32, y: f32, wide: f32, color: Tone) {
    let line: Vec<_> = (0..=18)
        .map(|i| i as f32 / 18.0)
        .map(|t| pos2(x + (t - 0.5) * wide, y + (t * TAU * 1.5).sin() * wide * 0.06))
        .collect();
    p.line(&line, 0.028, color);
}

/// Foam where water meets something, along a level line.
pub fn froth(p: &mut Pen, x: f32, y: f32, wide: f32, size: f32) {
    let count = (wide / size / 1.1).ceil().max(2.0) as usize;
    for i in 0..count {
        let t = i as f32 / (count - 1) as f32 - 0.5;
        let r = size * p.between(0.8, 1.2);
        p.area(&Pen::oval(pos2(x + t * wide, y), vec2(r, r * 0.7)), Tone::Foam);
    }
}

/// Falling water between the two ends of its upper and of its lower edge.
pub fn fall(p: &mut Pen, top: [Pos2; 2], low: [Pos2; 2], colors: [Tone; 3]) {
    let on = |side: f32, t: f32| {
        let (a, b) = (top[0] + (top[1] - top[0]) * side, low[0] + (low[1] - low[0]) * side);
        a + (b - a) * t
    };
    p.area(&[top[0], top[1], low[1], low[0]], colors[0]);
    let lines = ((top[1] - top[0]).length() / 0.085).ceil().max(2.0) as usize;
    for i in 1..lines {
        let side = i as f32 / lines as f32;
        let (from, to) = (p.between(0.0, 0.25), p.between(0.7, 1.0));
        p.line(&[on(side, from), on(side, to)], 0.028, colors[1 + i % 2]);
    }
    for side in [0.0, 1.0] {
        p.line(&[on(side, 0.0), on(side, 1.0)], 0.03, Tone::Ink);
    }
}
/// The colours of falling water.
pub const WATER: [Tone; 3] = [Tone::Shallow, Tone::Sea, Tone::Foam];

/// Grass or snow that hangs over an edge from `x` to `to`.
pub fn turf(p: &mut Pen, x: f32, to: f32, y: f32, color: Tone) {
    let wide = to - x;
    let count = (wide / 0.05).ceil() as usize;
    let hem = (0..=count).rev().map(|i| {
        let t = i as f32 / count as f32 * wide;
        pos2(x + t, y + 0.02 + 0.07 * (t * 14.0).sin().abs())
    });
    let back = [pos2(x + 0.04, y - 0.12), pos2(x + wide / 2.0, y - 0.15), pos2(to - 0.04, y - 0.12)];
    p.shape(&back.into_iter().chain(hem).collect::<Vec<_>>(), color, 0.034);
}

/// Cracks in rock.
pub fn cracks(p: &mut Pen, at: &[(f32, f32)]) {
    for (x, y) in at {
        p.line(&way(&[(*x, *y), (x + 0.05, y + 0.1), (x + 0.02, y + 0.2)]), 0.024, Tone::Ink);
    }
}

/// Running water through points with x, y and width. All of them together, so that they join.
pub fn streams(p: &mut Pen, all: &[&[(f32, f32, f32)]], color: Tone) {
    let sides: Vec<[Vec<Pos2>; 2]> = all
        .iter()
        .map(|points| {
            let middle = soft(&points.iter().map(|a| (a.0, a.1)).collect::<Vec<_>>());
            let wide = soft(&points.iter().map(|a| (a.2, 0.0)).collect::<Vec<_>>());
            let last = middle.len() - 1;
            [-0.5, 0.5].map(|side| {
                (0..=last)
                    .map(|i| {
                        let along = middle[(i + 1).min(last)] - middle[i.saturating_sub(1)];
                        middle[i] + along.normalized().rot90() * wide[i].x * side
                    })
                    .collect()
            })
        })
        .collect();
    for side in sides.iter().flatten() {
        p.line(side, INK * 1.7, Tone::Ink);
    }
    for [a, b] in &sides {
        p.area(&a.iter().chain(b.iter().rev()).copied().collect::<Vec<_>>(), color);
    }
}

/// A short light line along the water.
pub fn glint(p: &mut Pen, points: &[(f32, f32)]) {
    p.line(&soft(points), 0.028, Tone::Foam);
}

/// A boat; with a sail or without one.
pub fn boat(p: &mut Pen, at: Pos2, size: f32, sail: Option<Tone>) {
    let q = |x: f32, y: f32| at + vec2(x, y) * size;
    if let Some(color) = sail {
        p.line(&[q(0.0, 0.0), q(0.0, -1.3)], size * 0.08, Tone::Wood);
        p.shape(&[q(0.06, -1.25), q(0.75, -0.35), q(0.06, -0.35)], color, size * 0.06);
        p.shape(&[q(-0.06, -1.05), q(-0.06, -0.35), q(-0.5, -0.35)], color, size * 0.06);
    }
    p.shape(&[q(-0.9, -0.24), q(0.95, -0.24), q(0.6, 0.14), q(-0.55, 0.14)], Tone::Wood, size * 0.08);
}

/// Reeds with brown heads.
pub fn reeds(p: &mut Pen, at: Pos2, size: f32) {
    for (x, high) in [(-0.3, 0.75), (-0.08, 1.0), (0.14, 0.85), (0.34, 0.62)] {
        let tip = at + vec2(x * 1.25, -high) * size;
        p.line(&[at + vec2(x * 0.6, 0.0) * size, tip], size * 0.07, Tone::DarkLeaf);
        p.line(&[tip, tip + vec2(-x * 0.1, 0.26) * size], size * 0.14, Tone::DarkEarth);
    }
}

/// A cloud with a flat foot; steam and mist, too.
pub fn cloud(p: &mut Pen, at: Pos2, size: f32, color: Tone) {
    let bow = |x: f32, r: f32, from: f32, to: f32| {
        (0..=8).map(move |i| {
            let a = (from + (to - from) * i as f32 / 8.0) * PI;
            at + vec2(x - a.cos() * r, -a.sin() * r) * size
        })
    };
    let edge: Vec<_> = bow(-0.62, 0.3, 0.0, 0.6)
        .chain(bow(-0.12, 0.52, 0.2, 0.75))
        .chain(bow(0.52, 0.38, 0.35, 1.0))
        .collect();
    p.shape(&edge, color, 0.036);
}
