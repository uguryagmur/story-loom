//! Where something grows.

pub(super) mod forest;
mod forest_props;
pub(super) mod grassland;
pub(super) mod jungle;
pub(super) mod swamp;
mod swamp_animals;

use super::{
    edge,
    pen::{self, Art, Pen, Tree},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};

const O: Pos2 = Pos2::ZERO;

pub fn forest(n: usize) -> Art {
    use Tone::{Autumn, DarkLeaf, Gold, Leaf, Meadow, Roof};
    let mut p = Pen::new(21, n);
    let conifers: fn(usize) -> Tree = |i| Tree::Conifer(if i % 4 == 1 { Leaf } else { DarkLeaf });
    let leafy: fn(usize) -> Tree = |i| Tree::Leafy([Leaf, DarkLeaf, Leaf][i % 3]);
    let mixed: fn(usize) -> Tree = |i| match i % 5 {
        0 | 3 => Tree::Conifer(DarkLeaf),
        1 => Tree::Leafy(DarkLeaf),
        _ => Tree::Leafy(Leaf),
    };
    let autumn: fn(usize) -> Tree = |i| Tree::Leafy([Autumn, Gold, Roof, Gold, Autumn][i % 5]);
    match n {
        0 | 1 => {
            p.part = 0.45;
            p.area(&Pen::oval(pos2(0.04, 0.0), vec2(0.3, 0.05)), Meadow);
            if n == 0 { p.conifer(O, 1.0, DarkLeaf, false) } else { p.leafy(O, 1.0, Leaf) }
        }
        2 => p.wood(O, vec2(0.55, 0.22), 7, 0.6, Meadow, conifers),
        3 => p.wood(O, vec2(0.6, 0.26), 7, 0.6, Meadow, leafy),
        4 => p.wood(O, vec2(1.0, 0.5), 38, 0.42, Leaf, conifers),
        5 => p.wood(O, vec2(1.0, 0.5), 38, 0.4, Leaf, leafy),
        6 => p.wood(O, vec2(0.85, 0.72), 50, 0.36, Leaf, mixed),
        7 => p.wood(O, vec2(1.0, 0.13), 24, 0.3, Leaf, mixed),
        8 => p.wood(O, vec2(1.0, 0.55), 42, 0.4, Gold, autumn),
        _ => {
            // So large that it has a clearing and bays.
            p.part = 1.8;
            for (x, y, r, count) in [
                (-0.1, -0.5, vec2(0.62, 0.22), 26),
                (-0.62, 0.05, vec2(0.34, 0.34), 22),
                (0.36, 0.02, vec2(0.56, 0.3), 30),
            ] {
                p.wood(pos2(x, y), r, count, 0.25, Leaf, mixed);
            }
            p.wood(pos2(-0.3, 0.5), vec2(0.42, 0.18), 18, 0.25, Leaf, mixed);
        }
    }
    p.done()
}

pub fn jungle(n: usize) -> Art {
    let mut p = Pen::new(22, n);
    let palms: fn(usize) -> Tree = |_| Tree::Palm;
    let thick: fn(usize) -> Tree =
        |i| if i % 5 < 2 { Tree::Palm } else { Tree::Leafy([Tone::DarkLeaf, Tone::Leaf][i % 2]) };
    match n {
        0 => {
            p.part = 0.5;
            p.palm(O, 1.0, 0.12);
        }
        1 => {
            p.part = 0.65;
            p.area(&Pen::oval(pos2(0.05, 0.03), vec2(0.5, 0.09)), Tone::Sand);
            p.palm(pos2(-0.06, 0.0), 1.0, -0.24);
            p.palm(pos2(0.14, 0.04), 0.8, 0.26);
        }
        2 => p.wood(O, vec2(0.85, 0.25), 7, 0.5, Tone::Meadow, palms),
        3 => p.wood(O, vec2(1.0, 0.42), 30, 0.4, Tone::DarkLeaf, thick),
        4 => {
            p.part = 1.4;
            p.wood(O, vec2(1.0, 0.68), 54, 0.33, Tone::DarkLeaf, thick);
        }
        _ => p.wood(O, vec2(1.0, 0.08), 9, 0.4, Tone::Sand, palms),
    }
    p.done()
}

pub fn grassland(n: usize) -> Art {
    let mut p = Pen::new(23, n);
    let r = vec2(1.0, [0.5, 0.75, 0.5, 0.6, 0.5, 0.55, 0.3][n]);
    if n == 3 || n == 5 {
        // Fields in rows, seen from a little above.
        let (across, down) = if n == 3 { (3, 2) } else { (2, 3) };
        let colors = [Tone::Gold, Tone::Meadow, Tone::Leaf, Tone::Sand, Tone::Earth, Tone::Gold];
        for i in 0..across * down {
            let (x, y) = ((i % across) as f32, (i / across) as f32);
            let (w, h) = (2.0 / across as f32, 1.1 / down as f32);
            let at = |a: f32, b: f32| pos2((x + a) * w + (y + b) * 0.16, (y + b) * h);
            p.shape(
                &[at(0.02, 0.03), at(0.98, 0.03), at(0.98, 0.97), at(0.02, 0.97)],
                colors[(i * 5 + n) % 6],
                0.014,
            );
            for k in 1..6 {
                let t = k as f32 / 6.0;
                let way = if i % 2 == 0 { [at(t, 0.1), at(t, 0.9)] } else { [at(0.06, t), at(0.94, t)] };
                p.line(&way, 0.01, Tone::Soft);
            }
        }
        return p.done();
    }
    let edge = p.blob(O, r, 0.3, 80);
    let (ground, grass) = match n {
        2 | 6 => (Tone::Gold, Tone::Soft),
        4 => (Tone::Leaf, Tone::DarkLeaf),
        _ => (Tone::Meadow, Tone::DarkLeaf),
    };
    p.area(&edge, ground);
    for (i, at) in p.scatter(O, r * 0.85, [16, 30, 18, 0, 22, 0, 10][n]).into_iter().enumerate() {
        p.tuft(at, 0.08, grass);
        if n == 4 {
            let color = [Tone::Snow, Tone::Roof, Tone::Gold][i % 3];
            p.area(&Pen::oval(at + vec2(0.07, -0.05), vec2(0.03, 0.03)), color);
        }
    }
    if n == 2 {
        // Flat crowns above dry grass.
        for (x, y, s) in [(-0.5, 0.0, 0.5), (0.3, 0.16, 0.62)] {
            let (at, top) = (pos2(x, y), pos2(x, y - 0.6 * s));
            for far in [-0.3, 0.3] {
                p.line(&[at, pos2(x, y - 0.3 * s), top + vec2(far * s, 0.0)], 0.05 * s, Tone::Wood);
            }
            let crown = p.blob(top, vec2(0.62 * s, 0.16 * s), 0.2, 30);
            p.shape(&crown, Tone::DarkLeaf, 0.014);
        }
    }
    p.done()
}

pub fn swamp(n: usize) -> Art {
    let mut p = Pen::new(24, n);
    let r = vec2(1.0, [0.5, 0.7, 0.35, 0.6, 0.55][n]);
    let edge = p.blob(O, r, 0.4, 80);
    p.area(&edge, Tone::Marsh);
    for at in p.scatter(O, r * 0.6, [5, 8, 4, 3, 7][n]) {
        let size = p.between(0.12, 0.24) * if n == 3 { 1.6 } else { 1.0 };
        let pool = p.blob(at, vec2(size, size * 0.38), 0.2, 26);
        p.shape(&pool, Tone::Deep, 0.01);
    }
    for (i, at) in p.scatter(O, r * 0.85, [12, 18, 9, 12, 12][n]).into_iter().enumerate() {
        if i % 2 == 0 {
            p.tuft(at, 0.07, Tone::DarkLeaf);
            continue;
        }
        // Reeds with their brown heads.
        for (x, high) in [(-0.03, 0.18), (0.01, 0.23), (0.05, 0.16)] {
            let top = at + vec2(x, -high);
            p.line(&[at, top], 0.012, Tone::DarkLeaf);
            p.line(&[top, top + vec2(0.0, 0.06)], 0.026, Tone::Wood);
        }
    }
    if n == 1 || n == 4 {
        // Dead trees.
        for (x, y) in [(-0.45, 0.1), (0.4, 0.05)] {
            let at = |a: f32, b: f32| pos2(x + a, y - b);
            p.line(&[at(0.0, 0.0), at(0.02, 0.3), at(-0.02, 0.55)], 0.045, Tone::Wood);
            p.line(&[at(0.01, 0.25), at(0.15, 0.45)], 0.025, Tone::Wood);
            p.line(&[at(0.01, 0.34), at(-0.14, 0.5)], 0.025, Tone::Wood);
            p.line(&[at(0.1, 0.38), at(0.2, 0.36)], 0.016, Tone::Wood);
        }
    }
    p.done()
}
