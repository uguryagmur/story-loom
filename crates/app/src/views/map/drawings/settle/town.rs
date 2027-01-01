//! More places to live: cabins, huts and villages of many lands.

use super::pen::{Art, Pen};
use super::town_props::*;
use crate::theme::Tone;
use eframe::egui::{Vec2, vec2};

pub fn town(n: usize) -> Art {
    let mut p = Pen::new(181, n);
    match n {
        0 => cabin(&mut p),
        1 => stilts(&mut p),
        2 => clay(&mut p),
        3 => street(&mut p),
        4 => farm(&mut p),
        5 => yurts(&mut p),
        6 => tree_houses(&mut p),
        7 => hill_house(&mut p),
        8 => pueblo(&mut p),
        _ => round_huts(&mut p),
    }
    p.done()
}

// A log cabin in the snow.
fn cabin(p: &mut Pen) {
    p.part = 0.7;
    for (x, size) in [(-1.05, 1.5), (1.1, 1.7), (0.78, 1.2)] {
        p.conifer(on(x, 0.02), size, Tone::DarkLeaf, true);
    }
    wall(p, (0.32, 0.9), (0.24, 0.6), Tone::DarkRock, LINE);
    smoke(p, (0.46, 1.5), 0.6);
    wall(p, (-0.72, 0.0), (1.44, 0.75), Tone::Earth, LINE);
    for i in 0..5 {
        let y = 0.075 + i as f32 * 0.15;
        line(p, &[(-0.72, y + 0.075), (0.72, y + 0.075)], FINE, Tone::Ink);
        for x in [-0.74, 0.74] {
            p.shape(&Pen::oval(on(x, y), Vec2::splat(0.075)), Tone::Sand, FINE);
        }
    }
    form(p, &block((-0.5, 0.0), (0.32, 0.55)), Tone::Wood, LINE);
    form(p, &block((0.12, 0.25), (0.36, 0.28)), Tone::Gold, LINE);
    line(p, &[(0.3, 0.25), (0.3, 0.53)], FINE, Tone::Ink);
    roof(p, (0.0, 0.72), (1.8, 0.58), 0.72, Tone::DarkEarth, LINE);
    let snow =
        soft(&[(0.78, 0.9), (0.55, 0.98), (0.3, 0.88), (0.0, 1.0), (-0.3, 0.9), (-0.55, 1.0), (-0.78, 0.92)]);
    form(p, &[&[(-0.65, 1.34), (0.65, 1.34)][..], &snow].concat(), Tone::Snow, LINE);
}

// Houses on stilts above the water, a footbridge between them.
fn stilts(p: &mut Pen) {
    sea(p, (-1.15, -0.3), (2.3, 0.42), 7);
    let huts = [(-0.66, 0.55, 0.78), (0.62, 0.75, 0.9)];
    line(p, &[(-0.3, 0.55), (0.25, 0.75)], 0.09, Tone::Ink);
    line(p, &[(-0.3, 0.55), (0.25, 0.75)], 0.045, Tone::Wood);
    for (x, y, w) in huts {
        for t in [-0.55, -0.2, 0.2, 0.55] {
            line(p, &[(x + t * w, -0.06), (x + t * w, y)], 0.085, Tone::Ink);
            line(p, &[(x + t * w, -0.05), (x + t * w, y)], 0.045, Tone::Wood);
        }
        line(p, &[(x - 0.55 * w, 0.08), (x - 0.2 * w, y - 0.05)], FINE, Tone::Ink);
        line(p, &[(x + 0.55 * w, 0.08), (x + 0.2 * w, y - 0.05)], FINE, Tone::Ink);
        form(p, &block((x - w * 0.68, y), (w * 1.36, 0.08)), Tone::Wood, LINE);
        wall(p, (x - w * 0.45, y + 0.08), (w * 0.9, 0.42), Tone::Earth, LINE);
        panes(p, (x - w * 0.15, y + 0.08), 0.0, 1, (0.2, 0.33), Tone::Ink);
        panes(p, (x + w * 0.2, y + 0.24), 0.0, 1, (0.15, 0.14), Tone::Ink);
        roof(p, (x, y + 0.44), (w * 1.36, 0.58), 0.5, Tone::Gold, LINE);
        for t in [-0.45, -0.2, 0.05, 0.3] {
            line(p, &[(x + t * w, y + 0.5), (x + t * w * 0.72, y + 0.72)], FINE, Tone::DarkEarth);
        }
    }
    ladder(p, (0.34, -0.02), (0.34, 0.8), 0.15);
    boat(p, (-0.2, -0.2), 0.75, Tone::Wood);
}

// A desert village: beehive houses of clay, a flat one, a palm.
fn clay(p: &mut Pen) {
    p.palm(on(-0.55, 0.3), 1.5, -0.1);
    wall(p, (-0.02, 0.1), (0.82, 0.75), Tone::Dune, LINE);
    panes(p, (0.1, 0.66), 0.12, 6, (0.05, 0.06), Tone::Ink);
    for (x, y, r, h) in
        [(0.98, 0.05, 0.4, 1.05), (-0.95, 0.05, 0.4, 1.0), (-0.3, 0.0, 0.46, 1.2), (0.45, -0.1, 0.36, 0.85)]
    {
        let side = soft(&[(r, 0.0), (r * 0.95, h * 0.35), (r * 0.55, h * 0.8), (0.0, h)]);
        let left = side.iter().rev().skip(1).map(|q| (-q.0, q.1));
        let edge: Vec<_> = side.iter().copied().chain(left).map(|(a, b)| (x + a, y + b)).collect();
        solid(p, &edge, 0.66, Tone::Sand, LINE);
        arch(p, (x - 0.04, y), (r * 0.5, h * 0.36), Tone::Ink, 0.0);
        panes(p, (x - 0.04, y + h * 0.62), 0.0, 1, (0.07, 0.07), Tone::Ink);
    }
    for (x, size) in [(0.03, 0.2), (-0.72, 0.16)] {
        solid(
            p,
            &soft(&[
                (x - 0.4 * size, 1.3 * size - 0.15),
                (x - 0.25 * size, size - 0.15),
                (x - 0.6 * size, 0.5 * size - 0.15),
                (x - 0.25 * size, -0.15),
                (x + 0.25 * size, -0.15),
                (x + 0.6 * size, 0.5 * size - 0.15),
                (x + 0.25 * size, size - 0.15),
                (x + 0.4 * size, 1.3 * size - 0.15),
            ]),
            0.6,
            Tone::Autumn,
            FINE,
        );
    }
}

// Half-timbered houses, close together in their street.
fn street(p: &mut Pen) {
    for (x, w, low, mid, tone) in [
        (-0.84, 0.76, 0.45, 0.45, Tone::Roof),
        (0.86, 0.8, 0.5, 0.4, Tone::DarkRock),
        (0.0, 0.86, 0.55, 0.6, Tone::Autumn),
    ] {
        let r = w / 2.0;
        wall(p, (x - r + 0.05, 0.0), (w - 0.1, low), Tone::Wall, LINE);
        arch(p, (x - 0.13, 0.0), (0.22, low * 0.78), Tone::Wood, FINE);
        form(p, &block((x + 0.08, low * 0.34), (0.2, low * 0.38)), Tone::Gold, FINE);
        let top = low + mid;
        let tip = top + w * 0.85;
        solid(p, &[(x - r, low), (x + r, low), (x + r, top), (x, tip), (x - r, top)], 0.8, Tone::Wall, LINE);
        beams(p, (x - r, low), (w, mid), 4, 0.05);
        panes(p, (x - w * 0.125, low + mid * 0.3), w * 0.25, 2, (w * 0.14, mid * 0.45), Tone::Ink);
        line(p, &[(x, top), (x, tip)], 0.05, Tone::DarkEarth);
        line(p, &[(x - r * 0.5, top + w * 0.42), (x + r * 0.5, top + w * 0.42)], 0.05, Tone::DarkEarth);
        eave(p, (x, tip - 0.06), (r + 0.06, w * 0.98), 0.25, tone, LINE);
    }
}

// A farm: red barn, silo, farmhouse and hay.
fn farm(p: &mut Pen) {
    wall(p, (0.86, 0.0), (0.36, 1.2), Tone::Rock, LINE);
    dome(p, (1.04, 1.2), (0.2, 0.2), Tone::Iron, LINE);
    for y in [0.4, 0.8] {
        line(p, &[(0.86, y), (1.22, y)], FINE, Tone::Ink);
    }
    wall(p, (-0.62, 0.7), (0.13, 0.42), Tone::Roof, LINE);
    home(p, (-1.25, 0.05), (0.88, 0.95), [Tone::Wall, Tone::DarkRock], LINE);
    let barn =
        [(-0.28, 0.0), (0.8, 0.0), (0.8, 0.66), (0.62, 1.04), (0.26, 1.28), (-0.1, 1.04), (-0.28, 0.66)];
    solid(p, &barn, 0.78, Tone::Roof, LINE);
    line(p, &[(-0.36, 0.6), (-0.13, 1.08), (0.26, 1.35), (0.65, 1.08), (0.88, 0.6)], 0.13, Tone::Ink);
    line(p, &[(-0.345, 0.63), (-0.13, 1.08), (0.26, 1.35), (0.65, 1.08), (0.865, 0.63)], 0.06, Tone::Snow);
    form(p, &block((0.0, 0.0), (0.52, 0.55)), Tone::Roof, LINE);
    for way in [[(0.02, 0.02), (0.5, 0.53)], [(0.02, 0.53), (0.5, 0.02)], [(0.0, 0.55), (0.52, 0.55)]] {
        line(p, &way, 0.05, Tone::Snow);
    }
    form(p, &block((0.15, 0.74), (0.22, 0.22)), Tone::Ink, FINE);
    for x in [-1.3, -1.02, -0.74] {
        line(p, &[(x, -0.18), (x, 0.12)], 0.06, Tone::Wood);
    }
    for y in [-0.08, 0.04] {
        line(p, &[(-1.38, y), (-0.66, y)], 0.045, Tone::Wood);
    }
    dome(p, (-0.38, -0.2), (0.27, 0.42), Tone::Gold, LINE);
    for (x, y) in [(-0.5, -0.1), (-0.4, 0.04), (-0.3, -0.12)] {
        line(p, &[(x, y), (x + 0.05, y + 0.1)], FINE, Tone::Autumn);
    }
}

// Yurts of the steppe and their sheep.
fn yurts(p: &mut Pen) {
    smoke(p, (-0.1, 1.05), 0.6);
    for (x, y, s) in [(-0.85, 0.22, 0.68), (0.9, 0.26, 0.7), (0.0, 0.0, 1.0)] {
        let q = |a: f32, b: f32| (x + a * s, y + b * s);
        wall(p, q(-0.6, 0.0), (1.2 * s, 0.5 * s), Tone::Wall, LINE);
        fill(p, &block(q(-0.58, 0.34), (1.16 * s, 0.09 * s)), Tone::Roof);
        let top =
            [q(-0.68, 0.47), q(0.68, 0.47), q(0.56, 0.66), q(0.16, 0.95), q(-0.16, 0.95), q(-0.56, 0.66)];
        solid(p, &top, 0.7, Tone::Snow, LINE);
        form(p, &block(q(-0.14, 0.93), (0.28 * s, 0.1 * s)), Tone::Wood, LINE);
        for a in [-0.3, 0.0, 0.3] {
            line(p, &[q(a * 0.5, 0.93), q(a * 1.5, 0.48)], FINE, Tone::Soft);
        }
        form(p, &block(q(-0.15, 0.0), (0.3 * s, 0.42 * s)), Tone::Deep, LINE);
        line(p, &[q(0.0, 0.0), q(0.0, 0.42)], FINE, Tone::Ink);
    }
    for (x, y) in [(-0.95, -0.12), (0.85, -0.14), (1.2, -0.02)] {
        for a in [-0.07, 0.07] {
            line(p, &[(x + a, y - 0.06), (x + a, y + 0.05)], FINE, Tone::Ink);
        }
        puffs(
            p,
            &[(x - 0.07, y + 0.08, 0.08), (x + 0.07, y + 0.08, 0.08), (x, y + 0.11, 0.09)],
            Tone::Snow,
            FINE,
        );
        p.area(&Pen::oval(on(x - 0.17, y + 0.1), vec2(0.06, 0.045)), Tone::Ink);
    }
}

// Houses high in two trees, a rope bridge from one to the other.
fn tree_houses(p: &mut Pen) {
    for (x, floor, s) in [(-0.72, 0.85, 1.0), (0.76, 1.0, 1.0)] {
        let crown = p.blob(on(x, floor + 1.05), vec2(0.62, 0.52), 0.22, 40);
        let crown: Vec<_> = crown.iter().map(|q| (q.x, -q.y)).collect();
        solid(p, &crown, 0.64, Tone::Leaf, LINE);
        let trunk = [
            (-0.24, 0.0),
            (-0.12, 0.2),
            (-0.1, 1.2),
            (-0.1, floor + 0.8),
            (0.1, floor + 0.8),
            (0.1, 1.2),
            (0.13, 0.2),
            (0.27, 0.0),
        ];
        solid(p, &trunk.map(|(a, b)| (x + a, b)), 0.55, Tone::Wood, LINE);
        for a in [-1.0, 1.0] {
            line(p, &[(x + a * 0.08, floor - 0.3), (x + a * 0.36, floor)], 0.05, Tone::Ink);
        }
        form(p, &block((x - 0.5, floor), (1.0, 0.08)), Tone::Earth, LINE);
        wall(p, (x - 0.32, floor + 0.08), (0.64 * s, 0.4), Tone::Sand, LINE);
        arch(p, (x - 0.1, floor + 0.08), (0.18, 0.3), Tone::Wood, FINE);
        panes(p, (x + 0.15, floor + 0.22), 0.0, 1, (0.14, 0.14), Tone::Gold);
        cone(p, (x, floor + 0.46), (0.9, 0.44), Tone::Roof, LINE);
    }
    let sag = |lift: f32| soft(&[(-0.22, 0.9 + lift), (0.02, 0.78 + lift), (0.26, 1.04 + lift)]);
    line(p, &sag(0.0), 0.07, Tone::Ink);
    line(p, &sag(0.2), FINE, Tone::Ink);
    for (a, b) in sag(0.0).iter().zip(sag(0.2)).skip(1).step_by(3) {
        line(p, &[*a, b], FINE, Tone::Ink);
    }
    ladder(p, (-1.0, 0.0), (-1.0, 0.86), 0.16);
    puffs(p, &[(0.2, 0.06, 0.1), (0.34, 0.09, 0.13), (0.47, 0.05, 0.09)], Tone::DarkLeaf, FINE);
}

// A snug house inside a green hill, with a round door.
fn hill_house(p: &mut Pen) {
    p.part = 0.7;
    p.leafy(on(0.78, 0.72), 0.95, Tone::DarkLeaf);
    wall(p, (-0.62, 0.9), (0.2, 0.42), Tone::Rock, LINE);
    smoke(p, (-0.5, 1.33), 0.5);
    let hill =
        soft(&[(-1.3, 0.0), (-1.05, 0.55), (-0.5, 1.02), (0.1, 1.12), (0.7, 0.88), (1.1, 0.45), (1.3, 0.0)]);
    solid(p, &hill, 0.76, Tone::Meadow, LINE);
    dome(p, (0.0, 0.0), (0.88, 0.86), Tone::Wall, LINE);
    p.shape(&Pen::oval(on(-0.05, 0.36), Vec2::splat(0.35)), Tone::Wood, LINE);
    p.shape(&Pen::oval(on(-0.05, 0.36), Vec2::splat(0.27)), Tone::DarkLeaf, FINE);
    p.area(&Pen::oval(on(0.08, 0.36), Vec2::splat(0.045)), Tone::Gold);
    for x in [-0.6, 0.52] {
        p.shape(&Pen::oval(on(x, 0.34), Vec2::splat(0.14)), Tone::Gold, LINE);
        line(p, &[(x - 0.14, 0.34), (x + 0.14, 0.34)], FINE, Tone::Ink);
        line(p, &[(x, 0.2), (x, 0.48)], FINE, Tone::Ink);
    }
    fill(p, &[(-0.25, 0.0), (0.15, 0.0), (0.32, -0.24), (-0.3, -0.24)], Tone::Dune);
    for (x, color) in [
        (-1.0, Tone::Lava),
        (-0.78, Tone::Gold),
        (-0.56, Tone::Lava),
        (0.58, Tone::Gold),
        (0.8, Tone::Lava),
        (1.02, Tone::Gold),
    ] {
        line(p, &[(x, -0.14), (x, 0.02)], FINE, Tone::DarkLeaf);
        p.area(&Pen::oval(on(x, 0.05), Vec2::splat(0.055)), color);
    }
}

// A pueblo: clay houses on top of each other, with ladders.
fn pueblo(p: &mut Pen) {
    for (x, y, w, h) in [
        (-0.3, 0.8, 0.62, 0.57),
        (-0.72, 0.5, 0.62, 0.5),
        (0.18, 0.5, 0.72, 0.46),
        (-0.15, 0.45, 0.42, 0.44),
        (-1.2, 0.05, 0.72, 0.5),
        (0.58, 0.05, 0.66, 0.52),
        (-0.52, 0.0, 0.66, 0.56),
        (0.1, -0.05, 0.56, 0.46),
    ] {
        wall(p, (x, y), (w, h), Tone::Skin, LINE);
        panes(p, (x + 0.09, y + h - 0.13), 0.11, (w / 0.13) as usize, (0.045, 0.045), Tone::DarkEarth);
    }
    for (x, y) in [(-0.05, 0.95), (-0.55, 0.56), (0.72, 0.57), (-1.0, 0.05), (0.98, 0.05), (-0.3, 0.0)] {
        fill(p, &block((x, y), (0.15, 0.25)), Tone::Ink);
    }
    ladder(p, (0.34, -0.05), (0.42, 0.68), 0.14);
    ladder(p, (-0.7, 0.05), (-0.62, 0.72), 0.14);
    ladder(p, (0.28, 0.5), (0.2, 1.08), 0.13);
}

// Round huts with pointed roofs of straw inside a palisade.
fn round_huts(p: &mut Pen) {
    for (x, y, s) in [(-0.75, 0.35, 0.8), (0.75, 0.38, 0.8), (0.0, 0.2, 1.05)] {
        wall(p, (x - 0.34 * s, y), (0.68 * s, 0.42 * s), Tone::Earth, LINE);
        arch(p, (x - 0.02, y), (0.22 * s, 0.34 * s), Tone::Ink, 0.0);
        cone(p, (x, y + 0.36 * s), (1.06 * s, 0.72 * s), Tone::Gold, LINE);
        for a in [-0.3, -0.1, 0.1, 0.3] {
            line(p, &[(x + a * s, y + 0.42 * s), (x + a * 0.5 * s, y + 0.72 * s)], FINE, Tone::DarkEarth);
        }
    }
    for side in [-1.0, 1.0] {
        for i in 0..8 {
            let x = side * (0.42 + i as f32 * 0.115);
            let y = -0.14 + (i as f32 * 0.115).powi(2) * 0.24;
            let h = 0.42 + (i % 2) as f32 * 0.05;
            let stake =
                [(x - 0.055, y), (x + 0.055, y), (x + 0.055, y + h), (x, y + h + 0.1), (x - 0.055, y + h)];
            form(p, &stake, if i % 2 == 0 { Tone::Wood } else { Tone::Earth }, FINE);
        }
    }
    flame(p, (0.0, -0.12), 0.24);
    line(p, &[(-0.14, -0.14), (0.14, -0.1)], 0.05, Tone::Ink);
    person(p, (-0.24, -0.1), 0.3, Tone::Roof);
}
