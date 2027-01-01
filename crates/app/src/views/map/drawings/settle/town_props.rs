//! What towns, castles and inns have in common: walls, roofs, towers, people. Here up is plus.

use super::pen::{Pen, shade};
use crate::theme::Tone;
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};

/// A spot or a size: to the right, and up.
pub type Xy = (f32, f32);

/// The outline of large and of small things in a drawing that is about 2.4 wide.
pub const LINE: f32 = 0.045;
pub const FINE: f32 = 0.027;

pub fn on(x: f32, y: f32) -> Pos2 {
    pos2(x, -y)
}
pub fn way(points: &[Xy]) -> Vec<Pos2> {
    points.iter().map(|&(x, y)| on(x, y)).collect()
}
/// A soft line through these points.
pub fn soft(points: &[Xy]) -> Vec<Xy> {
    Pen::smooth(&way(points)).into_iter().map(|p| (p.x, -p.y)).collect()
}
/// The same colour away from the sun, also for stone walls and metal.
pub fn dark(color: Tone) -> Tone {
    match color {
        Tone::Wall => Tone::Rock,
        Tone::Dune | Tone::Skin => Tone::Earth,
        Tone::Deep => Tone::Blue,
        Tone::Sea => Tone::Deep,
        Tone::Ice => Tone::Sea,
        Tone::Iron | Tone::Blue | Tone::Purple => Tone::Coal,
        Tone::Wood => Tone::DarkEarth,
        Tone::Coal => Tone::Ink,
        other => shade(other),
    }
}

pub fn fill(p: &mut Pen, points: &[Xy], color: Tone) {
    p.area(&way(points), color);
}
pub fn line(p: &mut Pen, points: &[Xy], width: f32, color: Tone) {
    p.line(&way(points), width, color);
}
pub fn form(p: &mut Pen, points: &[Xy], color: Tone, width: f32) {
    p.shape(&way(points), color, width);
}
/// A form that is dark from the part `cut` of its width on to the right.
pub fn solid(p: &mut Pen, points: &[Xy], cut: f32, color: Tone, width: f32) {
    let low = points.iter().map(|q| q.0).fold(f32::INFINITY, f32::min);
    let top = points.iter().map(|q| q.0).fold(f32::NEG_INFINITY, f32::max);
    let x = low + (top - low) * cut;
    let mut right = vec![];
    for (i, a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        if a.0 >= x {
            right.push(*a);
        }
        if (a.0 < x) != (b.0 < x) {
            right.push((x, a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)));
        }
    }
    let edge = way(points);
    p.under(&edge, color);
    if right.len() > 2 {
        p.area(&way(&right), dark(color));
    }
    p.ring(&edge, width, Tone::Ink);
}

pub fn block(at: Xy, size: Xy) -> [Xy; 4] {
    let ((x, y), (w, h)) = (at, size);
    [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}
/// A wall; `at` is its lower left corner.
pub fn wall(p: &mut Pen, at: Xy, size: Xy, color: Tone, width: f32) {
    solid(p, &block(at, size), 0.74, color, width);
}
/// Small areas in a row, as windows; `at` is the middle of the foot of the first.
pub fn panes(p: &mut Pen, at: Xy, step: f32, count: usize, size: Xy, color: Tone) {
    for i in 0..count {
        fill(p, &block((at.0 - size.0 / 2.0 + i as f32 * step, at.1), size), color);
    }
}
fn round_top(at: Xy, size: Xy) -> Vec<Xy> {
    let r = size.0 / 2.0;
    let arc = (0..=10).map(|i| i as f32 / 10.0 * PI);
    let arc = arc.map(|a| (at.0 - a.cos() * r, at.1 + size.1 - r + a.sin() * r));
    [(at.0 - r, at.1)].into_iter().chain(arc).chain([(at.0 + r, at.1)]).collect()
}
/// A door or window with a round top; `at` is the middle of its foot.
pub fn arch(p: &mut Pen, at: Xy, size: Xy, color: Tone, width: f32) {
    let edge = round_top(at, size);
    if width > 0.0 {
        form(p, &edge, color, width);
    } else {
        fill(p, &edge, color);
    }
}
pub fn arches(p: &mut Pen, at: Xy, step: f32, count: usize, size: Xy, color: Tone) {
    for i in 0..count {
        arch(p, (at.0 + i as f32 * step, at.1), size, color, 0.0);
    }
}
/// A pointed roof or gable; `at` is the middle of its foot.
pub fn cone(p: &mut Pen, at: Xy, size: Xy, color: Tone, width: f32) {
    let ((x, y), r) = (at, size.0 / 2.0);
    solid(p, &[(x - r, y), (x + r, y), (x, y + size.1)], 0.58, color, width);
}
/// A roof seen from its long side; `top` is how wide the ridge is beside the foot.
pub fn roof(p: &mut Pen, at: Xy, size: Xy, top: f32, color: Tone, width: f32) {
    let ((x, y), r, h) = (at, size.0 / 2.0, size.1);
    let edge = [(x - r, y), (x + r, y), (x + r * top, y + h), (x - r * top, y + h)];
    solid(p, &edge, 0.78, color, width);
}
/// A roof of the far east with its corners turned up.
pub fn eaves(p: &mut Pen, at: Xy, size: Xy, top: f32, color: Tone, width: f32) {
    let ((x, y), r, h) = (at, size.0 / 2.0, size.1);
    let side = soft(&[(r, h * 0.22), (r * (top + 1.0) * 0.5, h * 0.36), (r * top, h)]);
    let foot = soft(&[(-r, h * 0.22), (-r * 0.7, 0.0), (r * 0.7, 0.0), (r, h * 0.22)]);
    let left = side.iter().rev().map(|q| (-q.0, q.1));
    let edge = foot.iter().copied().chain(side.iter().copied()).chain(left);
    solid(p, &edge.map(|(a, b)| (x + a, y + b)).collect::<Vec<_>>(), 0.72, color, width);
}
/// Half an oval; `size` is its half width and its height.
pub fn dome(p: &mut Pen, at: Xy, size: Xy, color: Tone, width: f32) {
    let arc = (0..=16).map(|i| i as f32 / 16.0 * PI);
    let edge: Vec<_> = arc.map(|a| (at.0 - a.cos() * size.0, at.1 + a.sin() * size.1)).collect();
    solid(p, &edge, 0.66, color, width);
}
/// A dome with a belly and a tip; `size` as for [`dome`].
pub fn onion(p: &mut Pen, at: Xy, size: Xy, color: Tone, width: f32) {
    let side = [(0.78, 0.0), (1.0, 0.2), (0.94, 0.42), (0.62, 0.62), (0.2, 0.8), (0.0, 1.0)];
    let side = soft(&side);
    let to = |s: f32| move |q: &Xy| (at.0 + s * q.0 * size.0, at.1 + q.1 * size.1);
    let edge: Vec<_> = side.iter().map(to(1.0)).chain(side.iter().rev().skip(1).map(to(-1.0))).collect();
    solid(p, &edge, 0.64, color, width);
}
/// Battlements on a wall; `at` is the left end of its top.
pub fn teeth(p: &mut Pen, at: Xy, wide: f32, count: usize, color: Tone, width: f32) {
    let w = wide / (count * 2 - 1) as f32;
    for i in 0..count {
        form(p, &block((at.0 + w * 2.0 * i as f32, at.1), (w, w.min(0.13))), color, width);
    }
}
/// A tower with battlements; `at` is the middle of its foot.
pub fn keep(p: &mut Pen, at: Xy, size: Xy, color: Tone, width: f32) {
    let ((x, y), (w, h)) = (at, size);
    wall(p, (x - w / 2.0, y), size, color, width);
    teeth(p, (x - w * 0.6, y + h), w * 1.2, 3, color, width);
    panes(p, (x - w * 0.08, y + h * 0.62), 0.0, 1, (w * 0.18, w * 0.38), Tone::Ink);
}
/// A tower with a pointed roof; `tip` is how high the roof is.
pub fn spire(p: &mut Pen, at: Xy, size: Xy, tip: f32, colors: [Tone; 2], width: f32) {
    let ((x, y), (w, h)) = (at, size);
    wall(p, (x - w / 2.0, y), size, colors[0], width);
    cone(p, (x, y + h), (w * 1.35, tip), colors[1], width);
    panes(p, (x - w * 0.06, y + h * 0.66), 0.0, 1, (w * 0.2, w * 0.4), Tone::Ink);
}
/// A house with its long side to the front; `at` is its lower left corner.
pub fn home(p: &mut Pen, at: Xy, size: Xy, colors: [Tone; 2], width: f32) {
    let ((x, y), (w, h)) = (at, size);
    wall(p, at, (w, h * 0.54), colors[0], width);
    roof(p, (x + w / 2.0, y + h * 0.52), (w * 1.18, h * 0.48), 0.68, colors[1], width);
    panes(p, (x + w * 0.48, y), 0.0, 1, (w * 0.18, h * 0.34), Tone::Wood);
    panes(p, (x + w * 0.2, y + h * 0.2), w * 0.57, 2, (w * 0.14, h * 0.17), Tone::Ink);
}
/// A house with its gable to the front; `at` is the middle of its foot.
pub fn gabled(p: &mut Pen, at: Xy, size: Xy, colors: [Tone; 2], width: f32) {
    let ((x, y), (w, h)) = (at, size);
    let (r, low) = (w / 2.0, y + h - w * 0.55);
    solid(p, &[(x - r, y), (x + r, y), (x + r, low), (x, y + h), (x - r, low)], 0.74, colors[0], width);
    eave(p, (x, y + h), (r * 1.2, w * 0.66), w * 0.13, colors[1], width);
}
/// The two slopes of a roof seen from its gable; `at` is the tip, `size` half its width and its height.
pub fn eave(p: &mut Pen, at: Xy, size: Xy, thick: f32, color: Tone, width: f32) {
    let ((x, y), (r, h)) = (at, size);
    let edge = [(-r, -h), (0.0, 0.0), (r, -h), (r, thick - h), (0.0, thick), (-r, thick - h)];
    form(p, &edge.map(|(a, b)| (x + a, y + b)), color, width);
}
/// Beams on a wall from its lower left corner, with a slanting one in the first and last field.
pub fn beams(p: &mut Pen, at: Xy, size: Xy, fields: usize, width: f32) {
    let ((x, y), (w, h)) = (at, size);
    let step = w / fields as f32;
    for i in 1..fields {
        let x = x + step * i as f32;
        line(p, &[(x, y), (x, y + h)], width, Tone::DarkEarth);
    }
    line(p, &[(x, y), (x + step, y + h)], width, Tone::DarkEarth);
    line(p, &[(x + w, y), (x + w - step, y + h)], width, Tone::DarkEarth);
    for y in [y, y + h] {
        line(p, &[(x, y), (x + w, y)], width, Tone::DarkEarth);
    }
}
/// Columns between a base and a beam; `at` is the lower left corner.
pub fn columns(p: &mut Pen, at: Xy, size: Xy, count: usize, color: Tone, width: f32) {
    let ((x, y), (w, h)) = (at, size);
    let r = (w / count as f32 * 0.24).min(h * 0.12);
    for i in 0..count {
        let x = x + r * 1.5 + (w - r * 3.0) * i as f32 / (count - 1) as f32;
        solid(p, &block((x - r, y), (r * 2.0, h)), 0.6, color, width);
        form(p, &block((x - r * 1.45, y + h - r * 0.8), (r * 2.9, r * 0.8)), color, width);
    }
}
pub fn flag(p: &mut Pen, at: Xy, high: f32, color: Tone) {
    let ((x, y), h) = (at, high);
    line(p, &[(x, y), (x, y + h)], FINE, Tone::Ink);
    fill(p, &[(x, y + h), (x + h * 0.7, y + h * 0.78), (x, y + h * 0.54)], color);
}
/// Somebody in a long dress.
pub fn person(p: &mut Pen, at: Xy, high: f32, color: Tone) {
    let ((x, y), h) = (at, high);
    let body = [(-0.2, 0.0), (0.2, 0.0), (0.15, 0.68), (0.05, 0.76), (-0.05, 0.76), (-0.15, 0.68)];
    solid(p, &body.map(|(a, b)| (x + a * h, y + b * h)), 0.62, color, h * 0.06);
    p.shape(&Pen::oval(on(x, y + h * 0.85), Vec2::splat(h * 0.14)), Tone::Skin, h * 0.06);
}
/// Round things grown into one, as a bush, a cloud or smoke: middle and radius of each.
pub fn puffs(p: &mut Pen, all: &[(f32, f32, f32)], color: Tone, width: f32) {
    for (edge, color) in [(width / 2.0, Tone::Ink), (-width / 2.0, color)] {
        for &(x, y, r) in all {
            p.area(&Pen::oval(on(x, y), Vec2::splat(r + edge)), color);
        }
    }
}
pub fn smoke(p: &mut Pen, at: Xy, size: f32) {
    let all = [(0.0, 0.1, 0.1), (0.1, 0.34, 0.15), (0.0, 0.66, 0.2), (0.24, 0.74, 0.15)];
    puffs(p, &all.map(|(x, y, r)| (at.0 + x * size, at.1 + y * size, r * size)), Tone::Smoke, FINE);
}
pub fn flame(p: &mut Pen, at: Xy, size: f32) {
    let edge = [
        (-0.3, 0.0),
        (-0.46, 0.3),
        (-0.36, 0.72),
        (-0.2, 0.46),
        (-0.08, 0.72),
        (0.04, 1.1),
        (0.16, 0.56),
        (0.36, 0.84),
        (0.44, 0.32),
        (0.3, 0.0),
    ];
    let to = |s: f32| edge.map(|(x, y)| (at.0 + x * s * size, at.1 + y * s * size));
    form(p, &to(1.0), Tone::Lava, FINE);
    fill(p, &to(0.55), Tone::Gold);
}
/// A slim dark tree of the south.
pub fn cypress(p: &mut Pen, at: Xy, high: f32) {
    let ((x, y), h) = (at, high);
    line(p, &[(x, y), (x, y + h * 0.2)], h * 0.06, Tone::Wood);
    let side = soft(&[(0.0, 0.1), (0.13, 0.22), (0.11, 0.55), (0.0, 1.0)]);
    let left = side.iter().rev().map(|q| (-q.0, q.1));
    let edge: Vec<_> = side.iter().copied().chain(left).map(|(a, b)| (x + a * h, y + b * h)).collect();
    solid(p, &edge, 0.55, Tone::DarkLeaf, FINE);
}
pub fn star(p: &mut Pen, at: Xy, r: f32, color: Tone) {
    let point = |i: usize| {
        let (a, r) = (i as f32 * TAU / 10.0, if i.is_multiple_of(2) { r } else { r * 0.42 });
        (at.0 + a.sin() * r, at.1 + a.cos() * r)
    };
    form(p, &(0..10).map(point).collect::<Vec<_>>(), color, FINE);
}
/// Water with small waves; `at` is its lower left corner.
pub fn sea(p: &mut Pen, at: Xy, size: Xy, count: usize) {
    let ((x, y), (w, h)) = (at, size);
    let end = |x: f32, s: f32| {
        (1..8).map(move |i| i as f32 / 8.0 * PI).map(move |a| (x + s * a.sin() * h * 0.5, a))
    };
    let right = end(x + w, 1.0).map(|(x, a)| (x, y + h / 2.0 - a.cos() * h / 2.0));
    let left = end(x, -1.0).map(|(x, a)| (x, y + h / 2.0 + a.cos() * h / 2.0));
    let edge: Vec<_> = [(x, y), (x + w, y)]
        .into_iter()
        .chain(right)
        .chain([(x + w, y + h), (x, y + h)])
        .chain(left)
        .collect();
    fill(p, &edge, Tone::Sea);
    p.waves(on(x + w / 2.0, y + h / 2.0), vec2(w * 0.46, h * 0.34), count, 0.1, Tone::Foam);
}
/// An open boat; `at` is the middle of its keel, `size` its length.
pub fn boat(p: &mut Pen, at: Xy, size: f32, color: Tone) {
    let low = soft(&[(-0.5, 0.26), (-0.34, 0.03), (0.0, 0.0), (0.34, 0.03), (0.5, 0.26)]);
    let top = soft(&[(0.5, 0.26), (0.3, 0.15), (-0.3, 0.15), (-0.5, 0.26)]);
    let edge: Vec<_> =
        low.iter().chain(&top[1..top.len() - 1]).map(|q| (at.0 + q.0 * size, at.1 + q.1 * size)).collect();
    solid(p, &edge, 0.7, color, FINE);
}
pub fn ladder(p: &mut Pen, from: Xy, to: Xy, wide: f32) {
    for s in [-0.5, 0.5] {
        line(p, &[(from.0 + s * wide, from.1), (to.0 + s * wide, to.1)], FINE, Tone::Ink);
    }
    let count = ((to.1 - from.1) / 0.09) as usize;
    for i in 1..=count {
        let t = i as f32 / (count + 1) as f32;
        let (x, y) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
        line(p, &[(x - wide / 2.0, y), (x + wide / 2.0, y)], FINE, Tone::Ink);
    }
}
pub fn barrel(p: &mut Pen, at: Xy, size: Xy) {
    let ((x, y), (w, h)) = (at, size);
    let side = soft(&[(0.4, 0.0), (0.5, 0.5), (0.4, 1.0)]);
    let left = side.iter().rev().map(|q| (-q.0, q.1));
    let edge: Vec<_> = side.iter().copied().chain(left).map(|(a, b)| (x + a * w, y + b * h)).collect();
    solid(p, &edge, 0.65, Tone::Earth, FINE);
    for t in [0.22, 0.78] {
        line(p, &[(x - w * 0.46, y + h * t), (x + w * 0.46, y + h * t)], FINE, Tone::Ink);
    }
}
