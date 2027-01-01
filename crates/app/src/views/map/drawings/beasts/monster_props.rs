//! A hand for everything that lives: soft bodies out of tubes, with one outline around all parts
//! and the shadow on their right.

use super::edge;
use super::pen::{Pen, shade};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};

/// A place on the middle line of a tube, and how thick it is there.
pub type Node = (f32, f32, f32);

/// The side without sun, also for the colours that the pen leaves as they are.
pub fn dark(color: Tone) -> Tone {
    match color {
        Tone::Deep => Tone::Blue,
        Tone::Sea => Tone::Deep,
        Tone::Shallow => Tone::Sea,
        Tone::Wood => Tone::DarkEarth,
        Tone::Wall => Tone::Rock,
        Tone::Skin => Tone::Earth,
        Tone::Iron | Tone::Purple => Tone::Coal,
        Tone::Coal | Tone::DarkEarth => Tone::Ink,
        other => shade(other),
    }
}

/// Draws figures at any place and size, also mirrored.
pub struct Hand<'a> {
    pub p: &'a mut Pen,
    at: Pos2,
    size: Vec2,
    /// How wide the outline is.
    pub w: f32,
    /// 1 for smooth tubes, 2 for small figures of which there are many.
    pub step: usize,
}

impl<'a> Hand<'a> {
    pub fn new(p: &'a mut Pen, w: f32) -> Self {
        Self { p, at: Pos2::ZERO, size: vec2(1.0, 1.0), w, step: 1 }
    }
    /// What follows is drawn around this place. A negative width mirrors it.
    pub fn go(&mut self, x: f32, y: f32, wide: f32, high: f32) {
        (self.at, self.size) = (pos2(x, y), vec2(wide, high));
    }
    fn to(&self, x: f32, y: f32) -> Pos2 {
        self.at + vec2(x, y) * self.size
    }

    // --- outlines ----------------------------------------------------------------------

    pub fn sharp(&self, points: &[(f32, f32)]) -> Vec<Pos2> {
        points.iter().map(|(x, y)| self.to(*x, *y)).collect()
    }
    pub fn soft(&self, points: &[(f32, f32)]) -> Vec<Pos2> {
        edge::closed(points).into_iter().map(|q| self.to(q.x, q.y)).collect()
    }
    pub fn oval(&self, x: f32, y: f32, wide: f32, high: f32) -> Vec<Pos2> {
        let n = if wide.max(high) * self.size.y < 0.12 { 12 } else { 24 };
        let on = |i: usize| i as f32 / n as f32 * TAU;
        (0..n).map(on).map(|a| self.to(x + a.cos() * wide, y + a.sin() * high)).collect()
    }
    /// Middle, side and thickness along a tube.
    fn along(&self, nodes: &[Node]) -> Vec<(Pos2, Vec2, f32)> {
        let way = Pen::smooth(&nodes.iter().map(|n| pos2(n.0, n.1)).collect::<Vec<_>>());
        let thick = Pen::smooth(&nodes.iter().map(|n| pos2(n.2, 0.0)).collect::<Vec<_>>());
        let last = way.len() - 1;
        (0..=last)
            .filter(|i| i % self.step == 0 || *i == last)
            .map(|i| {
                let d = (way[(i + 1).min(last)] - way[i.saturating_sub(1)]).normalized();
                (way[i], vec2(-d.y, d.x), thick[i].x.max(0.004))
            })
            .collect()
    }
    /// A tube with round ends: a leg, a neck, a tail, an arm of a squid.
    pub fn tube(&self, nodes: &[Node]) -> Vec<Pos2> {
        let along = self.along(nodes);
        let mut out: Vec<Pos2> = along.iter().map(|(q, side, r)| *q + *side * *r).collect();
        let cap = |(q, side, r): (Pos2, Vec2, f32), s: f32| {
            let ahead = vec2(side.y, -side.x) * s;
            (1..8)
                .map(move |k| k as f32 / 8.0 * PI)
                .map(move |a| q + (side * s * a.cos() + ahead * a.sin()) * r)
        };
        out.extend(along.last().into_iter().flat_map(|e| cap(*e, 1.0)));
        out.extend(along.iter().rev().map(|(q, side, r)| *q - *side * *r));
        out.extend(along.first().into_iter().flat_map(|e| cap(*e, -1.0)));
        out.into_iter().map(|q| self.to(q.x, q.y)).collect()
    }
    /// The side of a tube that has no sun.
    fn shadow(&self, nodes: &[Node]) -> Vec<Pos2> {
        let along = self.along(nodes);
        let light = vec2(self.size.x.signum() * 0.75, 0.65);
        let s = along.iter().map(|(_, side, r)| side.dot(light) * r).sum::<f32>().signum();
        let n = along.len() as f32 - 1.0;
        let inner = along.iter().enumerate().rev().map(|(i, (q, side, r))| {
            let deep = (i as f32 / n * PI).sin().max(0.0).sqrt() * 0.62;
            *q + *side * s * *r * (1.0 - deep)
        });
        let outer = along.iter().map(|(q, side, r)| *q + *side * s * *r);
        outer.chain(inner).map(|q| self.to(q.x, q.y)).collect()
    }

    // --- drawing -----------------------------------------------------------------------

    /// Parts that have grown together: one outline around all of them.
    pub fn whole(&mut self, color: Tone, parts: &[Vec<Pos2>]) {
        for part in parts {
            self.p.ring(part, self.w * 2.0, Tone::Ink);
        }
        for part in parts {
            self.p.area(part, color);
        }
    }
    /// A body out of tubes and other parts, with its shadows.
    pub fn beast(&mut self, color: Tone, tubes: &[&[Node]], more: &[Vec<Pos2>]) {
        let mut parts: Vec<_> = tubes.iter().map(|t| self.tube(t)).collect();
        parts.extend_from_slice(more);
        self.whole(color, &parts);
        for t in tubes {
            let edge = self.shadow(t);
            self.p.area(&edge, dark(color));
        }
    }
    pub fn fill(&mut self, color: Tone, edge: &[Pos2]) {
        self.p.area(edge, color);
    }
    /// A soft area without an outline.
    pub fn patch(&mut self, color: Tone, points: &[(f32, f32)]) {
        let edge = self.soft(points);
        self.p.area(&edge, color);
    }
    /// An area with corners and an outline.
    pub fn plate(&mut self, color: Tone, points: &[(f32, f32)]) {
        let edge = self.sharp(points);
        self.p.shape(&edge, color, self.w);
    }
    /// An area with corners and no outline.
    pub fn cut(&mut self, color: Tone, points: &[(f32, f32)]) {
        let edge = self.sharp(points);
        self.p.area(&edge, color);
    }
    /// A block with an outline; `x` and `y` are its upper left corner.
    pub fn block(&mut self, color: Tone, x: f32, y: f32, wide: f32, high: f32) {
        self.plate(color, &[(x, y), (x + wide, y), (x + wide, y + high), (x, y + high)]);
    }
    /// A block without an outline.
    pub fn slab(&mut self, color: Tone, x: f32, y: f32, wide: f32, high: f32) {
        self.cut(color, &[(x, y), (x + wide, y), (x + wide, y + high), (x, y + high)]);
    }
    pub fn dot(&mut self, color: Tone, x: f32, y: f32, r: f32) {
        let edge = self.oval(x, y, r, r);
        self.p.area(&edge, color);
    }
    /// A round thing with an outline.
    pub fn disc(&mut self, color: Tone, x: f32, y: f32, wide: f32, high: f32) {
        let edge = self.oval(x, y, wide, high);
        self.p.shape(&edge, color, self.w);
    }
    /// A soft line; `w` is its width beside the outline.
    pub fn stroke(&mut self, color: Tone, w: f32, points: &[(f32, f32)]) {
        let way = self.sharp(points);
        let way = if way.len() > 2 { Pen::smooth(&way) } else { way };
        self.p.line(&way, self.w * w, color);
    }
    pub fn ink(&mut self, points: &[(f32, f32)]) {
        self.stroke(Tone::Ink, 0.7, points);
    }
    /// A pole, a rope or a spar with an outline.
    pub fn pole(&mut self, color: Tone, thick: f32, points: &[(f32, f32)]) {
        self.poles(color, thick, &[points.to_vec()]);
    }
    /// Poles that have grown together, like the branches of a tree.
    pub fn poles(&mut self, color: Tone, thick: f32, all: &[Vec<(f32, f32)>]) {
        let soft = |way: Vec<Pos2>| if way.len() > 2 { Pen::smooth(&way) } else { way };
        let ways: Vec<Vec<Pos2>> = all.iter().map(|way| soft(self.sharp(way))).collect();
        for way in &ways {
            // The outline goes around the ends, too.
            let mut long = way.clone();
            let n = way.len();
            if n > 1 {
                long[0] -= (way[1] - way[0]).normalized() * self.w;
                long[n - 1] += (way[n - 1] - way[n - 2]).normalized() * self.w;
            }
            self.p.line(&long, thick + self.w * 2.0, Tone::Ink);
        }
        for way in &ways {
            self.p.line(way, thick, color);
        }
    }
    /// The round marks on the arm of a squid.
    pub fn suckers(&mut self, nodes: &[Node], side: f32, color: Tone) {
        for (q, to, r) in self.along(nodes).into_iter().skip(1).step_by(4 / self.step).filter(|s| s.2 > 0.04)
        {
            let at = q + to * side * r * 0.45;
            self.dot(color, at.x, at.y, r * 0.3);
        }
    }
    /// A piece of sea with waves on it, in front of what comes out of it.
    pub fn pool(&mut self, x: f32, y: f32, wide: f32, deep: f32) {
        let top: Vec<_> = (0..=36)
            .map(|i| i as f32 / 18.0 - 1.0)
            .map(|t| (x + t * wide, y + (t * wide * 11.0).sin() * 0.035))
            .collect();
        let low = (1..14).map(|i| i as f32 / 14.0 * PI);
        let low = low.map(|a| (x + a.cos() * wide, y + a.sin().max(0.0).powf(0.7) * deep));
        let all: Vec<_> = top.iter().copied().chain(low).collect();
        self.cut(Tone::Sea, &all);
        let way = self.sharp(&top);
        self.p.line(&way, self.w, Tone::Deep);
        for (far, from, to) in [(0.42, -0.7, -0.1), (0.5, 0.15, 0.72), (0.78, -0.35, 0.3)] {
            let way: Vec<_> = (0..=14)
                .map(|i| from + (to - from) * i as f32 / 14.0)
                .map(|t| (x + t * wide, y + far * deep + (t * wide * 11.0).sin() * 0.025))
                .collect();
            let way = self.sharp(&way);
            self.p.line(&way, self.w * 0.7, Tone::Foam);
        }
    }
    /// A rock on a ground line, as wide as high or flatter; `x` is its middle.
    pub fn rock(&mut self, x: f32, y: f32, wide: f32, high: f32) {
        let on = |a: f32, b: f32| (x + a * wide, y - b * high);
        let top = [on(-0.78, 0.55), on(-0.45, 0.94), on(0.1, 1.0), on(0.6, 0.86), on(0.86, 0.45)];
        let edge = [&[on(-1.0, 0.0)][..], &top, &[on(1.0, 0.0)]].concat();
        self.plate(Tone::Rock, &edge);
        let side = [on(1.0, 0.0), on(0.86, 0.45), on(0.6, 0.86), on(0.34, 0.5), on(0.42, 0.0)];
        self.cut(Tone::DarkRock, &side);
        self.plate_ring(&edge);
        self.ink(&[on(-0.5, 0.62), on(-0.34, 0.42), on(-0.4, 0.22)]);
    }
    fn plate_ring(&mut self, points: &[(f32, f32)]) {
        let edge = self.sharp(points);
        self.p.ring(&edge, self.w, Tone::Ink);
    }
    /// An eye that looks angry when `brow` is not 0.
    pub fn eye(&mut self, x: f32, y: f32, r: f32, brow: f32) {
        self.disc(Tone::Gold, x, y, r, r);
        self.dot(Tone::Ink, x - r * 0.15, y, r * 0.5);
        if brow != 0.0 {
            self.stroke(
                Tone::Ink,
                1.5,
                &[(x - r * 1.4, y - r * (0.9 - brow)), (x + r * 1.4, y - r * (0.9 + brow))],
            );
        }
    }
}
