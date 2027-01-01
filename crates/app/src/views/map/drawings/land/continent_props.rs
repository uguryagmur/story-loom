//! What the drawings of land, hills, mountains and volcanoes share.

use super::{
    edge::within,
    pen::{Pen, shade},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};

/// Points of standing things: y goes up from the ground.
pub fn up(points: &[(f32, f32)]) -> Vec<Pos2> {
    points.iter().map(|(x, y)| pos2(*x, -*y)).collect()
}
/// The same as a soft line.
pub fn bow(points: &[(f32, f32)]) -> Vec<Pos2> {
    Pen::smooth(&up(points))
}
pub fn scaled(edge: &[Pos2], at: Pos2, far: f32) -> Vec<Pos2> {
    edge.iter().map(|e| at + (*e - at) * far).collect()
}
/// A circle with few points, for what is small.
pub fn dot(at: Pos2, r: Vec2) -> Vec<Pos2> {
    (0..10).map(|i| i as f32 / 10.0 * TAU).map(|a| at + vec2(a.cos() * r.x, a.sin() * r.y)).collect()
}

/// A road or river: points with their half width, y up.
pub fn ribbon(way: &[(f32, f32, f32)]) -> Vec<Pos2> {
    let middle = bow(&way.iter().map(|(x, y, _)| (*x, *y)).collect::<Vec<_>>());
    let wide = bow(&way.iter().enumerate().map(|(i, w)| (i as f32, w.2)).collect::<Vec<_>>());
    let last = middle.len() - 1;
    let side = |i: usize, s: f32| {
        let along = (middle[(i + 1).min(last)] - middle[i.saturating_sub(1)]).normalized();
        middle[i] + along.rot90() * s * wide[i].y
    };
    (0..=last).map(|i| side(i, 1.0)).chain((0..=last).rev().map(|i| side(i, -1.0))).collect()
}

/// Nothing of it goes below the ground line, which is at `low`.
pub fn grounded(mut edge: Vec<Pos2>, low: f32) -> Vec<Pos2> {
    edge.iter_mut().for_each(|e| e.y = e.y.min(-low));
    edge
}

/// A body with its dark side and an outline around both.
pub fn mass(p: &mut Pen, edge: &[Pos2], dark: &[Pos2], colors: [Tone; 2], width: f32) {
    p.under(edge, colors[0]);
    p.area(dark, colors[1]);
    p.ring(edge, width, Tone::Ink);
}
/// Short strokes in rock or grass: from where, and how far; y up.
pub fn ticks(p: &mut Pen, strokes: &[(f32, f32, f32, f32)], width: f32) {
    for (x, y, dx, dy) in strokes {
        p.line(&up(&[(*x, *y), (x + dx, y + dy)]), width, Tone::Ink);
    }
}

/// Clouds, smoke and bushes: ovals that grow into one shape.
pub fn puffs(p: &mut Pen, balls: &[(f32, f32, f32, f32)], color: Tone, width: f32) {
    let edges: Vec<_> = balls.iter().map(|(x, y, a, b)| Pen::oval(pos2(*x, -*y), vec2(*a, *b))).collect();
    edges.iter().for_each(|e| p.ring(e, width * 2.0, Tone::Ink));
    edges.iter().for_each(|e| p.area(e, color));
}

/// Shallow water around lands, with a line in it like on old charts.
pub fn shallows(p: &mut Pen, lands: &[Vec<Pos2>], width: f32) {
    for (wide, color) in [(15.0, Tone::Shallow), (9.0, Tone::Sea), (7.8, Tone::Shallow)] {
        lands.iter().for_each(|edge| p.ring(edge, width * wide, color));
    }
}
/// The darker rim of a land.
pub fn rim(color: Tone) -> Tone {
    match color {
        Tone::Land => Tone::Dune,
        Tone::Marsh => Tone::DarkLeaf,
        Tone::Dune => Tone::Earth,
        Tone::Coal => Tone::Ink,
        other => shade(other),
    }
}
/// Land to its coast: darker where it ends, and a line of ink.
pub fn shore(p: &mut Pen, edge: &[Pos2], color: Tone, width: f32) {
    p.under(edge, color);
    p.ring(&within(edge, 1.6 * width), 2.4 * width, rim(color));
    p.ring(edge, width, Tone::Ink);
}
/// A lake inside a land.
pub fn lake(p: &mut Pen, edge: &[Pos2], width: f32) {
    p.under(edge, Tone::Sea);
    p.ring(&within(edge, 1.6 * width), 2.4 * width, Tone::Shallow);
    p.ring(edge, width, Tone::Ink);
}
/// Water around the foot of something that stands in the sea.
pub fn surf(p: &mut Pen, at: Pos2, r: Vec2) {
    let edge = p.blob(at, r, 0.2, 60);
    p.area(&edge, Tone::Shallow);
    p.ring(&scaled(&edge, at, 0.9), r.x * 0.012, Tone::Sea);
    p.area(&scaled(&edge, at, 0.76), Tone::Foam);
}
/// A wave from left to right.
pub fn swell(p: &mut Pen, from: Pos2, long: f32, width: f32, color: Tone) {
    let way: Vec<_> = (0..=36)
        .map(|i| i as f32 / 36.0)
        .map(|t| from + vec2(t * long, (t * long * 16.0).sin() * 0.022))
        .collect();
    p.line(&way, width, color);
}

/// A flat top with its steep side seen from the front. The edge goes round like [`Pen::oval`].
pub fn raised(p: &mut Pen, edge: &[Pos2], deep: f32, top: Tone, sides: [Tone; 2], width: f32) {
    let n = edge.len();
    let far = |sign: f32| (0..n).max_by(|a, b| (edge[*a].x * sign).total_cmp(&(edge[*b].x * sign)));
    let (right, left) = (far(1.0).unwrap_or(0), far(-1.0).unwrap_or(n / 2));
    let front: Vec<Pos2> = (0..=(left + n - right) % n).map(|i| edge[(right + i) % n]).collect();
    let wall = |front: &[Pos2]| -> Vec<Pos2> {
        front.iter().copied().chain(front.iter().rev().map(|e| *e + vec2(0.0, deep))).collect()
    };
    let all = wall(&front);
    p.under(&all, sides[0]);
    p.area(&wall(&front[..=front.len() * 2 / 5]), sides[1]);
    p.ring(&all, width, Tone::Ink);
    p.shape(edge, top, width);
}

/// A round hill: middle of its foot, half width, height.
pub struct Mound {
    pub at: Pos2,
    pub size: Vec2,
}
impl Mound {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { at: pos2(x, -y), size: vec2(w, h) }
    }
    /// A point of its ridge, from 0, the left foot, to 1, the right one.
    pub fn ridge(&self, t: f32) -> Pos2 {
        let high = (t * PI).sin().max(0.0).powf(0.8);
        self.at + vec2(-(t * PI).cos() * self.size.x, -high * self.size.y)
    }
    /// The same nearer to the middle of its foot.
    pub fn on(&self, t: f32, far: f32) -> Pos2 {
        self.at + (self.ridge(t) - self.at) * far
    }
    pub fn draw(&self, p: &mut Pen, color: Tone, width: f32) {
        let edge: Vec<_> = (0..=30).map(|i| self.ridge(i as f32 / 30.0)).collect();
        p.under(&edge, color);
        let inner = (0..=10).rev().map(|i| {
            let t = i as f32 / 10.0;
            self.on(0.6 + 0.4 * t, 1.0 - 0.24 * (t * PI * 0.5).sin())
        });
        p.area(&edge[18..].iter().copied().chain(inner).collect::<Vec<_>>(), shade(color));
        p.line(&edge, width, Tone::Ink);
    }
}

/// A volcano: left foot, width and height; `top` is the half width of its crater, a part of the width.
pub fn cone(p: &mut Pen, foot: (f32, f32), size: Vec2, top: f32, colors: [Tone; 2], crater: Tone) {
    let at = |a: f32, b: f32| pos2(foot.0 + a * size.x, -foot.1 - b * size.y);
    let slope = |t: f32| (0.5 - top) * t.powf(0.72);
    let steps = || (0..=8).map(|i| i as f32 / 8.0);
    let right: Vec<_> = steps().rev().map(|t| at(1.0 - slope(t), t)).collect();
    let edge: Vec<_> = steps().map(|t| at(slope(t), t)).chain(right.iter().copied()).collect();
    let inner = steps().map(|t| at(0.56 + top * 0.3 + 0.03 * (t * 15.0).sin() + 0.1 * (1.0 - t), t));
    let dark: Vec<_> = right.iter().copied().chain(inner).collect();
    mass(p, &edge, &dark, colors, size.x * 0.017);
    p.shape(&Pen::oval(at(0.5, 1.0), vec2(top * size.x, top * 0.3 * size.x)), crater, size.x * 0.015);
}
/// Glowing lava along a way: points with their half width. It ends at `low`.
pub fn lava(p: &mut Pen, way: &[(f32, f32, f32)], low: f32, width: f32) {
    p.shape(&grounded(ribbon(way), low), Tone::Lava, width);
    let inner: Vec<_> = way.iter().map(|(x, y, w)| (*x, *y, w * 0.35)).collect();
    p.area(&grounded(ribbon(&inner), low), Tone::Gold);
}

/// A gull far away.
pub fn gull(p: &mut Pen, x: f32, y: f32, size: f32) {
    let way = [(-1.0, 0.25), (-0.5, 0.45), (0.0, 0.0), (0.5, 0.45), (1.0, 0.25)];
    let way = way.map(|(a, b)| (x + a * size, y + b * size));
    p.line(&bow(&way), size * 0.16, Tone::Ink);
}
/// Small lands have small bays.
pub fn breadth(edge: &[Pos2]) -> f32 {
    Rect::from_points(edge).width().min(1.0)
}
