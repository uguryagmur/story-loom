//! What canyons, deserts, ice and caves share: rock, people, animals, ladders, flames.
//! In all of these `y` counts upwards from the ground.

use super::{edge::closed, pen::Pen, pen::shade};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};

/// The outline of large things.
pub const LINE: f32 = 0.046;
/// Lines inside of them.
pub const FINE: f32 = 0.024;

pub fn q(x: f32, y: f32) -> Pos2 {
    pos2(x, -y)
}
pub fn up(points: &[(f32, f32)]) -> Vec<Pos2> {
    points.iter().map(|(x, y)| q(*x, *y)).collect()
}
/// A soft closed edge through these points.
pub fn soft(points: &[(f32, f32)]) -> Vec<Pos2> {
    let points: Vec<_> = points.iter().map(|(x, y)| (*x, -*y)).collect();
    closed(&points)
}
/// A soft open line through these points.
pub fn curve(points: &[(f32, f32)]) -> Vec<Pos2> {
    Pen::smooth(&up(points))
}
/// Moves and scales what was drawn around the origin.
pub fn set(points: Vec<Pos2>, at: Pos2, size: f32) -> Vec<Pos2> {
    points.into_iter().map(|a| at + a.to_vec2() * size).collect()
}

/// Something of stone or snow with its side without sun.
pub fn rock(p: &mut Pen, edge: &[(f32, f32)], dark: &[(f32, f32)], color: Tone) {
    let edge = up(edge);
    p.under(&edge, color);
    p.area(&up(dark), shade(color));
    p.ring(&edge, LINE, Tone::Ink);
}
pub fn lines(p: &mut Pen, ways: &[&[(f32, f32)]], width: f32, color: Tone) {
    for way in ways {
        p.line(&up(way), width, color);
    }
}
/// The flat ground on which a scene stands.
pub fn ground(p: &mut Pen, y: f32, r: Vec2, color: Tone) {
    let edge = p.blob(q(0.0, y), r, 0.16, 60);
    p.area(&edge, color);
}
/// An opening with a round top; `x` is its middle.
pub fn arch(x: f32, y: f32, w: f32, high: f32) -> Vec<Pos2> {
    let r = w / 2.0;
    let top = (0..=12).map(|i| i as f32 / 12.0 * PI).map(|a| q(x + a.cos() * r, y + high - r + a.sin() * r));
    [q(x + r, y)].into_iter().chain(top).chain([q(x - r, y)]).collect()
}
/// A long thing along a line, with a width at its beginning and its end.
pub fn tube(way: &[Pos2], from: f32, to: f32) -> Vec<Pos2> {
    let last = way.len() - 1;
    let side = |i: usize, s: f32| {
        let along = (way[(i + 1).min(last)] - way[i.saturating_sub(1)]).normalized().rot90();
        way[i] + along * s * (from + (to - from) * i as f32 / last as f32) / 2.0
    };
    (0..=last).map(|i| side(i, 1.0)).chain((0..=last).rev().map(|i| side(i, -1.0))).collect()
}

/// Somebody in a cloak, with a staff.
pub fn walker(p: &mut Pen, at: Pos2, size: f32, cloak: Tone) {
    let w = size * 0.07;
    p.line(&[at + vec2(0.34, 0.0) * size, at + vec2(0.3, -0.95) * size], w, Tone::Wood);
    let body = [(-0.27, 0.0), (0.24, 0.0), (0.16, 0.62), (0.0, 0.74), (-0.15, 0.62)];
    p.shape(&set(up(&body), at, size), cloak, w);
    p.area(&set(up(&[(0.05, 0.04), (0.2, 0.04), (0.13, 0.6), (0.03, 0.68)]), at, size), shade(cloak));
    p.shape(&round(at + vec2(0.0, -0.82) * size, size * 0.15, 12), Tone::Skin, w);
}
/// A circle with few points, for what is small.
pub fn round(at: Pos2, r: f32, points: usize) -> Vec<Pos2> {
    (0..points).map(|i| i as f32 / points as f32 * TAU).map(|a| at + vec2(a.cos(), a.sin()) * r).collect()
}
/// A camel that goes to the left, with its load.
pub fn camel(p: &mut Pen, at: Pos2, size: f32, load: Tone) {
    let w = size * 0.045;
    let on = |points: Vec<Pos2>| -> Vec<Pos2> {
        points.into_iter().map(|a| at + vec2(-a.x, a.y) * size).collect()
    };
    for (x, foot, color) in [
        (-0.26, -0.2, Tone::DarkEarth),
        (0.3, 0.2, Tone::DarkEarth),
        (-0.38, -0.44, Tone::Earth),
        (0.38, 0.44, Tone::Earth),
    ] {
        let leg = on(up(&[(x, 0.55), (x + 0.02, 0.28), (foot, 0.0)]));
        p.line(&leg, size * 0.15, Tone::Ink);
        p.line(&leg, size * 0.08, color);
    }
    let body = [
        (-0.52, 0.5),
        (-0.48, 0.7),
        (-0.24, 0.8),
        (-0.02, 1.06),
        (0.2, 0.8),
        (0.38, 0.68),
        (0.5, 0.76),
        (0.56, 1.0),
        (0.64, 1.16),
        (0.78, 1.16),
        (0.96, 1.02),
        (0.92, 0.93),
        (0.74, 0.96),
        (0.7, 0.74),
        (0.6, 0.54),
        (0.4, 0.44),
        (0.0, 0.42),
        (-0.36, 0.42),
    ];
    p.shape(&on(soft(&body)), Tone::Earth, w);
    let pack = on(up(&[(-0.3, 0.52), (0.24, 0.52), (0.2, 0.84), (0.02, 1.1), (-0.2, 0.9)]));
    p.shape(&pack, load, w);
    p.line(&on(up(&[(-0.28, 0.66), (0.23, 0.66)])), w, Tone::Ink);
    p.line(&on(up(&[(-0.5, 0.62), (-0.6, 0.38)])), w * 1.4, Tone::Ink);
}
pub fn ladder(p: &mut Pen, from: Pos2, to: Pos2, width: f32) {
    let side = (to - from).normalized().rot90() * width / 2.0;
    for s in [-1.0, 1.0] {
        p.line(&[from + side * s, to + side * s], width * 0.24, Tone::Wood);
    }
    let count = ((to - from).length() / width / 0.7) as usize;
    for i in 1..count {
        let at = from + (to - from) * i as f32 / count as f32;
        p.line(&[at - side, at + side], width * 0.2, Tone::Wood);
    }
}
pub fn flame(p: &mut Pen, at: Pos2, size: f32) {
    let tongue =
        [(0.0, 0.0), (-0.32, 0.18), (-0.28, 0.5), (-0.1, 0.62), (0.02, 1.0), (0.24, 0.56), (0.32, 0.2)];
    p.area(&set(soft(&tongue), at, size), Tone::Lava);
    p.area(&set(soft(&tongue), at, size * 0.55), Tone::Gold);
}
/// A pointed crystal that grows from `at`; `lean` is how far its tip is to the side.
pub fn crystal(p: &mut Pen, at: Pos2, high: f32, wide: f32, lean: f32, colors: [Tone; 2]) {
    let way = vec2(lean, -1.0).normalized();
    let on = |x: f32, y: f32| at + way * y * high - way.rot90() * x * wide;
    let edge = [on(0.5, 0.0), on(0.5, 0.74), on(-0.06, 1.0), on(-0.5, 0.7), on(-0.5, 0.0)];
    // `rot90` turns to the other side on a page whose y goes down.
    let (lit, dark) = (colors[0], colors[1]);
    p.under(&edge, lit);
    let right = if on(0.5, 0.0).x > on(-0.5, 0.0).x { 0.5 } else { -0.5 };
    let corner = if right > 0.0 { 0.74 } else { 0.7 };
    p.area(
        &[on(right, 0.0), on(right, corner), on(-0.06, 1.0), on(right * 0.1, 0.62), on(right * 0.1, 0.0)],
        dark,
    );
    p.ring(&edge, 0.032, Tone::Ink);
}
/// Balls that together are one cloud with one edge.
pub fn cloud(p: &mut Pen, balls: &[(f32, f32, f32)], color: Tone) {
    for (x, y, r) in balls {
        p.area(&round(q(*x, *y), r + LINE / 2.0, 24), Tone::Ink);
    }
    for (x, y, r) in balls {
        p.area(&round(q(*x, *y), r - LINE / 2.0, 24), color);
    }
}
/// A heap of sand or snow that lies before something, with its side without sun.
pub fn drift(p: &mut Pen, points: &[(f32, f32)], dark: &[(f32, f32)], color: Tone) {
    let way = curve(points);
    let low = way.iter().map(|a| a.y).fold(f32::MIN, f32::max);
    p.area(&way, color);
    p.area(&curve(dark).iter().map(|a| pos2(a.x, a.y.min(low))).collect::<Vec<_>>(), shade(color));
    p.line(&way, LINE, Tone::Ink);
}
/// The edge of ink around cells that touch each other.
pub fn around(p: &mut Pen, cells: &[Vec<Pos2>]) {
    for c in cells {
        p.ring(c, LINE * 2.0, Tone::Ink);
    }
}
/// Uneven cells with six corners that fill an oval.
pub fn cells(r: Vec2, size: f32) -> Vec<Vec<Pos2>> {
    let mut out = vec![];
    let flat = r.y / r.x;
    for row in -6_i32..=6 {
        for col in -6_i32..=6 {
            let x = (col as f32 + if row % 2 == 0 { 0.0 } else { 0.5 }) * size * 1.732;
            let y = row as f32 * size * 1.5;
            if x.hypot(y) > r.x {
                continue;
            }
            let corner = |i: usize| {
                let a = (i as f32 + 0.5) * TAU / 6.0;
                let (x, y) = (x + a.cos() * size, y + a.sin() * size);
                // The same corner moves the same way in each cell that has it.
                let off = vec2((x * 9.1 + y * 5.3).sin(), (x * 6.7 - y * 8.9).cos()) * size * 0.24;
                pos2(x + off.x, (y + off.y) * flat)
            };
            out.push((0..6).map(corner).collect());
        }
    }
    out
}
pub fn middle(edge: &[Pos2]) -> Pos2 {
    (edge.iter().fold(Vec2::ZERO, |sum, a| sum + a.to_vec2()) / edge.len() as f32).to_pos2()
}
/// An opening in the ground: for each `x` its far and its near rim. One sees the far wall.
pub fn crack(p: &mut Pen, rims: &[(f32, f32, f32)], deep: f32, wall: [Tone; 2], depth: Tone) {
    let far = rims.iter().map(|(x, y, _)| q(*x, *y));
    let near = rims.iter().rev().map(|(x, _, y)| q(*x, *y));
    let edge: Vec<_> = far.chain(near).collect();
    p.under(&edge, depth);
    for (i, w) in rims.windows(2).enumerate() {
        let low = |(x, far, near): (f32, f32, f32)| q(x, (far - deep).max(near));
        let color = wall[usize::from(w[1].1 > w[0].1)];
        p.area(&[q(w[0].0, w[0].1), q(w[1].0, w[1].1), low(w[1]), low(w[0])], color);
        if i > 0 {
            let to = low((w[0].0, w[0].1 + deep * 0.3, w[0].2));
            p.line(&[q(w[0].0, w[0].1), to], FINE * 0.7, Tone::Ink);
        }
    }
    p.ring(&edge, LINE * 0.8, Tone::Ink);
}
