//! Houses and places where people meet, work and learn.

use super::arts::*;
use super::pen::{Art, Pen};
use super::town_props::*;
use crate::theme::Tone;
use eframe::egui::{Vec2, vec2};
use std::f32::consts::{PI, TAU};

pub fn inn(n: usize) -> Art {
    let mut p = Pen::new(184, n);
    match n {
        0 => inn_with_sign(&mut p),
        1 => tavern(&mut p),
        2 => caravanserai(&mut p),
        3 => stalls(&mut p),
        4 => bazaar(&mut p),
        5 => smithy(&mut p),
        6 => guild_house(&mut p),
        7 => bakery(&mut p),
        8 => theatre(&mut p),
        9 => amphitheatre(&mut p),
        10 => bath_house(&mut p),
        11 => library(&mut p),
        12 => school_of_magic(&mut p),
        13 => stable(&mut p),
        14 => square(&mut p),
        _ => gallows(&mut p),
    }
    p.done()
}

/// A mug with foam; `at` is the middle of its foot.
fn mug(p: &mut Pen, at: Xy, size: f32, width: f32) {
    let ((x, y), s) = (at, size);
    p.ring(&Pen::oval(on(x + 0.42 * s, y + 0.42 * s), Vec2::splat(0.22 * s)), width * 1.8, Tone::Ink);
    wall(p, (x - 0.36 * s, y), (0.72 * s, 0.8 * s), Tone::Gold, width);
    puffs(
        p,
        &[
            (x - 0.26 * s, y + 0.84 * s, 0.17 * s),
            (x, y + 0.9 * s, 0.2 * s),
            (x + 0.26 * s, y + 0.84 * s, 0.17 * s),
        ],
        Tone::Snow,
        width,
    );
}
/// A striped awning; `at` is the left end of its lower edge.
fn awning(p: &mut Pen, at: Xy, size: Xy, color: Tone) {
    let ((x, y), (w, h)) = (at, size);
    let step = w / 6.0;
    for i in 0..6 {
        let (a, b) = (x + i as f32 * step, x + (i + 1) as f32 * step);
        let up = |q: f32| x + w / 2.0 + (q - x - w / 2.0) * 0.84;
        let low = (0..=5)
            .map(|k| k as f32 / 5.0 * PI)
            .map(|t| ((a + b) / 2.0 + t.cos() * step / 2.0, y - t.sin() * step * 0.5));
        let edge: Vec<_> = [(up(a), y + h), (up(b), y + h)].into_iter().chain(low).collect();
        form(p, &edge, if i % 2 == 0 { color } else { Tone::Snow }, FINE);
    }
}
/// A heap of round wares.
fn wares(p: &mut Pen, at: Xy, wide: f32, color: Tone) {
    let r = wide / 6.0;
    for (i, y) in [(0, 0.0), (1, 0.0), (2, 0.0), (0, 1.0), (1, 1.0)] {
        let x = at.0 + r * (1.0 + 2.0 * i as f32 + y);
        p.shape(&Pen::oval(on(x, at.1 + r * (0.8 + y * 1.6)), Vec2::splat(r)), color, 0.02);
    }
}

// An inn: two floors, warm windows, and its sign over the street.
fn inn_with_sign(p: &mut Pen) {
    wall(p, (-0.55, 1.5), (0.2, 0.5), Tone::DarkRock, LINE);
    smoke(p, (-0.44, 2.0), 0.45);
    wall(p, (-0.82, 0.0), (1.5, 0.62), Tone::Rock, LINE);
    wall(p, (-0.9, 0.6), (1.66, 0.58), Tone::Wall, LINE);
    beams(p, (-0.9, 0.6), (1.66, 0.58), 6, 0.05);
    roof(p, (-0.07, 1.16), (1.9, 0.62), 0.74, Tone::Roof, LINE);
    for x in [-0.46, 0.3] {
        gabled(p, (x, 1.22), (0.32, 0.42), [Tone::Wall, Tone::Roof], FINE);
        panes(p, (x, 1.28), 0.0, 1, (0.12, 0.14), Tone::Gold);
    }
    for x in [-0.49, -0.07, 0.35] {
        form(p, &block((x - 0.09, 0.74), (0.18, 0.28)), Tone::Gold, FINE);
        line(p, &[(x, 0.74), (x, 1.02)], FINE, Tone::Ink);
    }
    arch(p, (-0.08, 0.0), (0.32, 0.5), Tone::Wood, LINE);
    for x in [-0.52, 0.38] {
        form(p, &block((x - 0.15, 0.2), (0.3, 0.26)), Tone::Gold, FINE);
        line(p, &[(x, 0.2), (x, 0.46)], FINE, Tone::Ink);
    }
    // The sign.
    line(p, &[(0.74, 1.06), (1.34, 1.06)], 0.065, Tone::Ink);
    line(p, &[(0.76, 0.88), (0.94, 1.04)], 0.045, Tone::Ink);
    for x in [0.96, 1.24] {
        line(p, &[(x, 1.06), (x, 0.92)], FINE, Tone::Ink);
    }
    form(p, &block((0.85, 0.44), (0.5, 0.5)), Tone::DarkLeaf, LINE);
    mug(p, (1.08, 0.53), 0.3, 0.022);
    barrel(p, (0.84, 0.0), (0.24, 0.32));
}

// A tavern under a low roof of straw, guests at their table outside.
fn tavern(p: &mut Pen) {
    wall(p, (0.42, 0.85), (0.2, 0.5), Tone::Rock, LINE);
    smoke(p, (0.52, 1.35), 0.45);
    wall(p, (-0.95, 0.1), (1.9, 0.55), Tone::Wall, LINE);
    let straw = soft(&[
        (1.1, 0.5),
        (0.98, 0.88),
        (0.72, 1.14),
        (0.0, 1.18),
        (-0.72, 1.14),
        (-0.98, 0.88),
        (-1.1, 0.5),
    ]);
    let low = [(-0.78, 0.56), (-0.42, 0.56), (-0.28, 0.74), (0.02, 0.74), (0.16, 0.56), (0.8, 0.56)];
    solid(p, &[&straw[..], &low].concat(), 0.78, Tone::Gold, LINE);
    for (x, y) in
        [(-0.8, 0.72), (-0.55, 0.9), (-0.3, 0.84), (0.1, 0.9), (0.35, 0.74), (0.6, 0.9), (0.84, 0.72)]
    {
        line(p, &[(x, y), (x * 0.94, y + 0.13)], FINE, Tone::DarkEarth);
    }
    arch(p, (-0.13, 0.1), (0.3, 0.52), Tone::Wood, LINE);
    for x in [-0.62, 0.46] {
        p.shape(&Pen::oval(on(x, 0.36), Vec2::splat(0.15)), Tone::Gold, LINE);
        line(p, &[(x - 0.15, 0.36), (x + 0.15, 0.36)], FINE, Tone::Ink);
        line(p, &[(x, 0.21), (x, 0.51)], FINE, Tone::Ink);
    }
    for (x, y) in [(-1.06, -0.06), (-0.78, -0.06), (-0.92, 0.22)] {
        p.shape(&Pen::oval(on(x, y + 0.14), Vec2::splat(0.145)), Tone::Earth, LINE);
        p.ring(&Pen::oval(on(x, y + 0.14), Vec2::splat(0.09)), 0.02, Tone::Ink);
    }
    for (x, color) in [(0.3, Tone::DarkLeaf), (1.06, Tone::Roof)] {
        person(p, (x, -0.18), 0.56, color);
    }
    line(p, &[(0.52, -0.2), (0.52, 0.08)], 0.07, Tone::Ink);
    line(p, &[(0.86, -0.2), (0.86, 0.08)], 0.07, Tone::Ink);
    form(p, &block((0.4, 0.06), (0.58, 0.07)), Tone::Wood, FINE);
    mug(p, (0.54, 0.14), 0.17, 0.02);
    mug(p, (0.8, 0.14), 0.17, 0.02);
}

// A caravanserai: a walled court with a high gate, a camel before it.
fn caravanserai(p: &mut Pen) {
    p.palm(on(-0.62, 0.5), 1.1, -0.08);
    for x in [-0.5, -0.9, 0.5, 0.9] {
        dome(p, (x, 0.68), (0.17, 0.15), Tone::Sand, FINE);
    }
    wall(p, (-1.2, 0.0), (2.4, 0.7), Tone::Dune, LINE);
    for x in [-0.88, -0.58, 0.58, 0.88] {
        arch(p, (x, 0.18), (0.2, 0.36), Tone::DarkEarth, FINE);
    }
    for x in [-1.2, 1.2] {
        solid(
            p,
            &[(x - 0.17, 0.0), (x + 0.17, 0.0), (x + 0.13, 0.86), (x - 0.13, 0.86)],
            0.66,
            Tone::Dune,
            LINE,
        );
        teeth(p, (x - 0.15, 0.86), 0.3, 3, Tone::Dune, FINE);
    }
    wall(p, (-0.4, 0.0), (0.8, 1.14), Tone::Dune, LINE);
    teeth(p, (-0.4, 1.14), 0.8, 6, Tone::Dune, FINE);
    line(p, &[(-0.38, 1.05), (0.38, 1.05)], 0.05, Tone::Deep);
    let point = |r: f32, h: f32| {
        [
            (-r, 0.0),
            (r, 0.0),
            (r, h * 0.6),
            (r * 0.7, h * 0.82),
            (0.0, h),
            (-r * 0.7, h * 0.82),
            (-r, h * 0.6),
        ]
    };
    form(p, &point(0.28, 0.94), Tone::Deep, LINE);
    form(p, &point(0.19, 0.74), Tone::Ink, FINE);
    camel(p, (0.68, -0.28), 0.78);
    person(p, (0.08, -0.26), 0.44, Tone::Snow);
    line(p, &[(0.14, 0.0), (0.27, 0.2)], FINE, Tone::Ink);
}

/// A camel with its load, looking to the left; `at` is the middle between its feet.
fn camel(p: &mut Pen, at: Xy, size: f32) {
    let q = |x: f32, y: f32| (at.0 + x * size, at.1 + y * size);
    for x in [-0.26, -0.16, 0.2, 0.3] {
        line(p, &[q(x, 0.42), q(x + 0.01, 0.0)], 0.1 * size, Tone::Ink);
        line(p, &[q(x, 0.42), q(x + 0.01, 0.03)], 0.05 * size, Tone::Earth);
    }
    let body = soft(&[
        (0.36, 0.34),
        (0.42, 0.56),
        (0.3, 0.7),
        (0.14, 0.7),
        (0.02, 0.92),
        (-0.12, 0.7),
        (-0.28, 0.6),
        (-0.38, 0.62),
        (-0.42, 0.84),
        (-0.48, 0.94),
        (-0.62, 0.9),
        (-0.66, 0.81),
        (-0.52, 0.8),
        (-0.5, 0.56),
        (-0.36, 0.4),
        (-0.2, 0.34),
        (0.1, 0.32),
        (0.34, 0.34),
    ]);
    let body: Vec<_> = body.into_iter().map(|(x, y)| q(x, y)).collect();
    solid(p, &body, 0.76, Tone::Earth, FINE);
    form(p, &[q(-0.1, 0.72), q(0.14, 0.72), q(0.18, 0.42), q(-0.14, 0.42)], Tone::Roof, FINE);
    line(p, &[q(-0.12, 0.52), q(0.16, 0.52)], FINE, Tone::Gold);
    p.area(&Pen::oval(on(q(-0.52, 0.88).0, q(-0.52, 0.88).1), Vec2::splat(0.02)), Tone::Ink);
}

// Market stalls with striped roofs.
fn stalls(p: &mut Pen) {
    for (x, y, color, goods) in [
        (-0.62, 0.3, Tone::Deep, [Tone::Autumn, Tone::Leaf]),
        (0.62, 0.3, Tone::Gold, [Tone::Roof, Tone::Purple]),
        (0.0, -0.1, Tone::Lava, [Tone::Leaf, Tone::Gold]),
    ] {
        fill(p, &block((x - 0.42, y + 0.3), (0.84, 0.5)), Tone::DarkEarth);
        person(p, (x, y + 0.1), 0.66, if y > 0.0 { Tone::Wall } else { Tone::Snow });
        for a in [-0.46, 0.46] {
            line(p, &[(x + a, y), (x + a, y + 0.9)], 0.075, Tone::Ink);
            line(p, &[(x + a, y), (x + a, y + 0.9)], 0.035, Tone::Wood);
        }
        wall(p, (x - 0.52, y), (1.04, 0.32), Tone::Earth, LINE);
        line(p, &[(x - 0.5, y + 0.16), (x + 0.5, y + 0.16)], FINE, Tone::Ink);
        wares(p, (x - 0.46, y + 0.34), 0.36, goods[0]);
        wares(p, (x + 0.12, y + 0.34), 0.36, goods[1]);
        awning(p, (x - 0.6, y + 0.82), (1.2, 0.34), color);
    }
    for (x, color) in [(-0.84, Tone::Autumn), (0.72, Tone::Leaf)] {
        solid(
            p,
            &[(x - 0.13, -0.16), (x + 0.13, -0.16), (x + 0.17, 0.04), (x - 0.17, 0.04)],
            0.7,
            Tone::Sand,
            FINE,
        );
        wares(p, (x - 0.16, 0.05), 0.32, color);
    }
}

// A bazaar: vaults side by side, lamps, carpets and spices.
fn bazaar(p: &mut Pen) {
    for (x, r) in [(-0.78, 0.3), (0.78, 0.3), (0.0, 0.38)] {
        dome(p, (x, 1.18), (r, r * 0.8), Tone::Deep, LINE);
        line(p, &[(x, 1.18 + r * 0.8), (x, 1.32 + r * 0.8)], 0.045, Tone::Gold);
    }
    wall(p, (-1.2, 0.0), (2.4, 1.2), Tone::Sand, LINE);
    line(p, &[(-1.18, 1.1), (1.18, 1.1)], 0.05, Tone::Roof);
    for x in [-0.78, 0.0, 0.78] {
        arch(p, (x, 0.0), (0.64, 1.0), Tone::DarkEarth, LINE);
        arch(p, (x, 0.3), (0.4, 0.58), Tone::Ink, 0.0);
        for (a, y) in [(-0.17, 0.66), (0.0, 0.74), (0.17, 0.66)] {
            line(p, &[(x + a, 0.95), (x + a, y)], 0.018, Tone::Gold);
            let lamp = [(x + a, y + 0.06), (x + a + 0.055, y), (x + a, y - 0.08), (x + a - 0.055, y)];
            fill(p, &lamp, Tone::Gold);
        }
    }
    // Carpets, jars, and bowls of spice.
    for (x, colors) in [(-0.95, [Tone::Roof, Tone::Gold]), (-0.64, [Tone::Blue, Tone::Snow])] {
        form(p, &block((x - 0.14, -0.06), (0.28, 0.54)), colors[0], FINE);
        p.ring(&way(&block((x - 0.09, 0.0), (0.18, 0.42))), 0.025, colors[1]);
        form(p, &[(x, 0.1), (x + 0.05, 0.21), (x, 0.32), (x - 0.05, 0.21)], colors[1], 0.015);
    }
    person(p, (-0.02, -0.04), 0.58, Tone::Purple);
    wall(p, (0.5, -0.06), (0.62, 0.22), Tone::Wood, LINE);
    for (x, color) in [(0.6, Tone::Lava), (0.81, Tone::Gold), (1.02, Tone::Leaf)] {
        cone(p, (x, 0.22), (0.2, 0.2), color, FINE);
        fill(p, &[(x - 0.11, 0.23), (x + 0.11, 0.23), (x + 0.06, 0.15), (x - 0.06, 0.15)], Tone::Ink);
    }
    for x in [-0.32, 0.3] {
        p.shape(&Pen::oval(on(x, 0.08), vec2(0.1, 0.14)), Tone::Autumn, FINE);
        form(p, &block((x - 0.055, 0.2), (0.11, 0.06)), Tone::Autumn, FINE);
    }
}

// A smithy: the fire under its roof, the anvil in front.
fn smithy(p: &mut Pen) {
    wall(p, (0.5, 0.0), (0.4, 1.66), Tone::DarkRock, LINE);
    smoke(p, (0.7, 1.66), 0.55);
    wall(p, (-0.9, 0.0), (1.8, 0.85), Tone::Rock, LINE);
    form(p, &block((-0.74, 0.0), (1.48, 0.74)), Tone::Ink, LINE);
    solid(p, &[(0.08, 0.0), (0.72, 0.0), (0.72, 0.36), (0.08, 0.36)], 0.74, Tone::DarkRock, LINE);
    flame(p, (0.4, 0.34), 0.42);
    for x in [-0.82, 0.82] {
        wall(p, (x - 0.06, 0.0), (0.12, 0.82), Tone::Wood, FINE);
    }
    roof(p, (0.0, 0.8), (2.15, 0.5), 0.82, Tone::DarkEarth, LINE);
    for y in [0.96, 1.12] {
        line(p, &[(-1.07 + (y - 0.8) * 0.38, y), (1.07 - (y - 0.8) * 0.38, y)], FINE, Tone::Ink);
    }
    // The anvil on its block, the hammer on it.
    wall(p, (-0.56, -0.24), (0.34, 0.24), Tone::Wood, LINE);
    let anvil = [
        (-0.56, 0.0),
        (-0.2, 0.0),
        (-0.26, 0.1),
        (-0.26, 0.18),
        (-0.1, 0.26),
        (-0.1, 0.36),
        (-0.66, 0.36),
        (-0.9, 0.3),
        (-0.66, 0.2),
        (-0.5, 0.17),
        (-0.5, 0.1),
    ];
    solid(p, &anvil, 0.68, Tone::Iron, LINE);
    line(p, &[(-0.44, 0.43), (0.02, 0.56)], 0.07, Tone::Ink);
    line(p, &[(-0.44, 0.43), (0.01, 0.555)], 0.035, Tone::Sand);
    form(p, &[(-0.54, 0.36), (-0.4, 0.36), (-0.44, 0.54), (-0.58, 0.5)], Tone::Iron, FINE);
    barrel(p, (1.0, -0.14), (0.3, 0.38));
}

// The house of a rich guild with its stepped gable.
fn guild_house(p: &mut Pen) {
    p.part = 0.8;
    for (x, w, h, color) in [(-0.84, 0.66, 1.3, Tone::Gold), (0.84, 0.66, 1.3, Tone::DarkLeaf)] {
        gabled(p, (x, 0.0), (w, h + 0.2), [color, Tone::Roof], LINE);
        for y in [0.44, 0.8] {
            panes(p, (x - 0.16, y), 0.3, 2, (0.13, 0.22), Tone::Ink);
        }
        arch(p, (x, 0.0), (0.18, 0.32), Tone::Wood, FINE);
    }
    let steps = [
        (0.56, 1.3),
        (0.56, 1.5),
        (0.42, 1.5),
        (0.42, 1.7),
        (0.28, 1.7),
        (0.28, 1.9),
        (0.14, 1.9),
        (0.14, 2.08),
    ];
    let left = steps.iter().rev().map(|q| (-q.0, q.1));
    let edge: Vec<_> = [(0.56, 0.0)].into_iter().chain(steps).chain(left).chain([(-0.56, 0.0)]).collect();
    solid(p, &edge, 0.8, Tone::Roof, LINE);
    for (x, y) in
        [(0.49, 1.5), (0.35, 1.7), (0.21, 1.9), (-0.49, 1.5), (-0.35, 1.7), (-0.21, 1.9), (0.0, 2.08)]
    {
        p.shape(&Pen::oval(on(x, y + 0.06), Vec2::splat(0.055)), Tone::Gold, 0.02);
    }
    for y in [0.5, 0.94, 1.36] {
        form(p, &block((-0.6, y), (1.2, 0.07)), Tone::Wall, FINE);
    }
    for y in [0.63, 1.06] {
        for x in [-0.36, 0.0, 0.36] {
            form(p, &block((x - 0.11, y), (0.22, 0.24)), Tone::Wall, FINE);
            line(p, &[(x, y), (x, y + 0.24)], FINE, Tone::Ink);
        }
    }
    // The sign of the trade: scales.
    p.shape(&Pen::oval(on(0.0, 1.65), Vec2::splat(0.17)), Tone::Gold, LINE);
    line(p, &[(-0.1, 1.7), (0.1, 1.7)], FINE, Tone::Ink);
    line(p, &[(0.0, 1.75), (0.0, 1.56)], FINE, Tone::Ink);
    for x in [-0.1, 0.1] {
        fill(p, &[(x - 0.05, 1.63), (x + 0.05, 1.63), (x, 1.57)], Tone::Ink);
        line(p, &[(x, 1.7), (x, 1.62)], 0.015, Tone::Ink);
    }
    arch(p, (0.0, 0.0), (0.32, 0.46), Tone::Wood, LINE);
    line(p, &[(0.0, 0.0), (0.0, 0.44)], FINE, Tone::Ink);
    for x in [-0.37, 0.37] {
        arch(p, (x, 0.12), (0.2, 0.3), Tone::Wall, FINE);
    }
}

// A bakery with its pretzel, the oven and fresh loaves.
fn bakery(p: &mut Pen) {
    wall(p, (-0.66, 1.1), (0.22, 0.55), Tone::Roof, LINE);
    smoke(p, (-0.55, 1.65), 0.5);
    wall(p, (-0.85, 0.0), (1.5, 0.86), Tone::Wall, LINE);
    roof(p, (-0.1, 0.84), (1.74, 0.54), 0.72, Tone::Autumn, LINE);
    arch(p, (0.38, 0.0), (0.28, 0.54), Tone::Wood, LINE);
    form(p, &block((-0.7, 0.3), (0.78, 0.34)), Tone::Ink, LINE);
    for (x, y) in [(-0.54, 0.34), (-0.31, 0.34), (-0.08, 0.34)] {
        dome(p, (x, y), (0.1, 0.12), Tone::Gold, FINE);
        line(p, &[(x - 0.03, y + 0.05), (x + 0.02, y + 0.1)], 0.02, Tone::DarkEarth);
    }
    form(p, &block((-0.76, 0.24), (0.9, 0.08)), Tone::Wood, FINE);
    awning(p, (-0.82, 0.62), (1.02, 0.2), Tone::Roof);
    // The pretzel hangs from the wall.
    line(p, &[(0.62, 0.86), (1.3, 0.86)], 0.06, Tone::Ink);
    line(p, &[(1.04, 0.86), (1.04, 0.62)], FINE, Tone::Ink);
    let half = [
        (-0.5, -0.62),
        (-0.14, 0.0),
        (0.1, 0.5),
        (0.5, 0.85),
        (0.95, 0.5),
        (0.92, -0.1),
        (0.5, -0.62),
        (0.0, -0.8),
    ];
    let ends = half.iter().rev().skip(1).map(|q| (-q.0, q.1));
    let knot: Vec<_> =
        half.iter().copied().chain(ends).map(|(x, y)| (1.04 + x * 0.36, 0.45 + y * 0.36)).collect();
    line(p, &soft(&knot), 0.115, Tone::Ink);
    line(p, &soft(&knot), 0.06, Tone::Autumn);
    // Bread in a basket, sacks of flour.
    for (x, tip) in [(-0.34, -0.42), (-0.24, -0.22), (-0.14, -0.04)] {
        line(p, &[(x, 0.02), (tip, 0.3)], 0.12, Tone::Ink);
        line(p, &[(x, 0.02), (tip + (x - tip) * 0.06, 0.28)], 0.07, Tone::Gold);
    }
    solid(p, &[(-0.38, -0.18), (-0.1, -0.18), (-0.04, 0.08), (-0.44, 0.08)], 0.7, Tone::Earth, FINE);
    for x in [-0.98, -0.7] {
        let sack = soft(&[
            (x - 0.14, -0.14),
            (x - 0.15, 0.1),
            (x - 0.06, 0.2),
            (x - 0.09, 0.28),
            (x + 0.09, 0.28),
            (x + 0.06, 0.2),
            (x + 0.15, 0.1),
            (x + 0.14, -0.14),
        ]);
        solid(p, &sack, 0.66, Tone::Sand, FINE);
        line(p, &[(x - 0.06, 0.2), (x + 0.06, 0.2)], FINE, Tone::Ink);
    }
}

// A stable, horses look out of their boxes.
fn stable(p: &mut Pen) {
    wall(p, (-1.15, 0.0), (2.3, 0.84), Tone::Roof, LINE);
    for y in [0.2, 0.4, 0.6] {
        line(p, &[(-1.13, y), (1.13, y)], 0.02, Tone::DarkEarth);
    }
    for (x, color, mane) in [
        (-0.76, Tone::Wood, Tone::Ink),
        (0.0, Tone::Snow, Tone::DarkRock),
        (0.76, Tone::Autumn, Tone::DarkEarth),
    ] {
        form(p, &block((x - 0.27, 0.0), (0.54, 0.76)), Tone::Ink, LINE);
        // The neck comes up behind the half door, the head looks to the left.
        let head = [
            (0.2, 0.2),
            (0.2, 0.52),
            (0.1, 0.66),
            (0.06, 0.76),
            (0.01, 0.66),
            (-0.08, 0.6),
            (-0.24, 0.42),
            (-0.22, 0.33),
            (-0.13, 0.32),
            (-0.02, 0.42),
            (-0.06, 0.2),
        ];
        solid(p, &head.map(|(a, b)| (x + a, b)), 0.74, color, FINE);
        line(p, &soft(&[(x + 0.07, 0.68), (x + 0.17, 0.54), (x + 0.2, 0.32)]), 0.075, mane);
        p.area(
            &Pen::oval(on(x - 0.05, 0.55), Vec2::splat(0.022)),
            if mane == Tone::Ink { Tone::Snow } else { Tone::Ink },
        );
        wall(p, (x - 0.29, 0.0), (0.58, 0.34), Tone::Earth, LINE);
        line(p, &[(x - 0.27, 0.02), (x + 0.27, 0.32)], 0.045, Tone::Ink);
    }
    roof(p, (0.0, 0.82), (2.5, 0.48), 0.86, Tone::Gold, LINE);
    for i in 0..10 {
        let x = -1.05 + i as f32 * 0.23;
        line(p, &[(x, 0.87), (x * 0.95, 1.04)], FINE, Tone::DarkEarth);
    }
    gabled(p, (0.0, 0.94), (0.44, 0.56), [Tone::Roof, Tone::Gold], LINE);
    form(p, &block((-0.1, 0.98), (0.2, 0.2)), Tone::Ink, FINE);
    for (x, y) in [(-0.44, -0.16), (0.32, -0.16), (0.52, 0.02)] {
        wall(p, (x - 0.16, y), (0.32, 0.18), Tone::Gold, FINE);
        line(p, &[(x - 0.05, y), (x - 0.05, y + 0.18)], 0.02, Tone::DarkEarth);
        line(p, &[(x + 0.05, y), (x + 0.05, y + 0.18)], 0.02, Tone::DarkEarth);
    }
}

// The fountain on the square of a town.
fn square(p: &mut Pen) {
    for (x, w, h, colors) in [
        (-0.98, 0.5, 1.2, [Tone::Gold, Tone::Roof]),
        (-0.5, 0.48, 1.36, [Tone::Wall, Tone::DarkRock]),
        (0.5, 0.48, 1.3, [Tone::Skin, Tone::Roof]),
        (0.98, 0.5, 1.16, [Tone::Wall, Tone::DarkEarth]),
        (0.0, 0.54, 1.5, [Tone::Wall, Tone::Roof]),
    ] {
        gabled(p, (x, 0.3), (w, h), colors, LINE);
        panes(p, (x - w * 0.22, 0.3 + h * 0.44), w * 0.42, 2, (0.1, 0.17), Tone::Ink);
        panes(p, (x - w * 0.22, 0.52), w * 0.42, 2, (0.1, 0.17), Tone::Ink);
    }
    p.shape(&Pen::oval(on(0.0, 0.12), vec2(1.28, 0.44)), Tone::Sand, LINE);
    for (x, y) in [(-1.0, 0.1), (-0.8, -0.12), (0.86, -0.1), (1.02, 0.14), (0.3, -0.24), (-0.3, -0.24)] {
        line(p, &[(x - 0.06, y), (x + 0.06, y)], FINE, Tone::DarkEarth);
    }
    // The large basin, the bowl, and water from the top.
    form(p, &[(-0.66, 0.16), (0.66, 0.16), (0.56, -0.16), (-0.56, -0.16)], Tone::Rock, LINE);
    p.shape(&Pen::oval(on(0.0, 0.17), vec2(0.66, 0.12)), Tone::Sea, LINE);
    wall(p, (-0.08, 0.14), (0.16, 0.5), Tone::Rock, LINE);
    let bowl = soft(&[(-0.38, 0.66), (-0.24, 0.52), (0.0, 0.48), (0.24, 0.52), (0.38, 0.66)]);
    solid(p, &bowl, 0.68, Tone::Rock, LINE);
    wall(p, (-0.055, 0.66), (0.11, 0.26), Tone::Rock, FINE);
    for s in [-1.0, 1.0] {
        for (from, to) in [((0.03, 0.94), (0.24, 0.66)), ((0.36, 0.66), (0.5, 0.16))] {
            let jet =
                soft(&[(s * from.0, from.1), (s * (from.0 + to.0) * 0.52, from.1 + 0.04), (s * to.0, to.1)]);
            line(p, &jet, 0.095, Tone::Ink);
            line(p, &jet, 0.05, Tone::Shallow);
        }
    }
    p.shape(&Pen::oval(on(0.0, 0.97), Vec2::splat(0.07)), Tone::Gold, FINE);
    person(p, (-0.9, -0.1), 0.44, Tone::Roof);
    person(p, (0.9, -0.06), 0.44, Tone::Blue);
}

// A hill with gallows, a bare tree and crows.
fn gallows(p: &mut Pen) {
    p.part = 0.7;
    let hill = soft(&[(-1.1, 0.0), (-0.7, 0.22), (-0.1, 0.42), (0.5, 0.36), (0.9, 0.16), (1.15, 0.0)]);
    for (way, w) in [
        (vec![(0.72, 0.2), (0.7, 0.55), (0.78, 0.85), (0.7, 1.2)], 0.12),
        (vec![(0.72, 0.62), (0.95, 0.85), (1.0, 1.1)], 0.07),
        (vec![(0.77, 0.85), (0.58, 1.02), (0.54, 1.2)], 0.06),
        (vec![(0.95, 0.85), (1.12, 0.94)], 0.05),
    ] {
        line(p, &way, w, Tone::Ink);
    }
    solid(p, &hill, 0.7, Tone::Marsh, LINE);
    let wood = [
        vec![(-0.44, 0.4), (-0.44, 1.5)],
        vec![(-0.56, 1.44), (0.36, 1.44)],
        vec![(-0.42, 1.08), (-0.08, 1.42)],
    ];
    for (w, color) in [(0.15, Tone::Ink), (0.08, Tone::Wood)] {
        for beam in &wood {
            line(p, beam, w, color);
        }
    }
    wall(p, (-0.66, 0.34), (1.1, 0.13), Tone::Wood, LINE);
    for x in [-0.56, 0.34] {
        wall(p, (x - 0.05, 0.14), (0.1, 0.22), Tone::Wood, FINE);
    }
    ladder(p, (-0.84, 0.14), (-0.62, 0.48), 0.16);
    // The empty rope.
    let rope: Vec<_> = (0..20)
        .map(|i| i as f32 / 20.0 * TAU)
        .map(|a| (0.2 + a.sin() * 0.11, 0.9 + a.cos() * 0.14))
        .collect();
    for (w, color) in [(0.08, Tone::Ink), (0.04, Tone::Sand)] {
        line(p, &[(0.2, 1.4), (0.2, 1.02)], w, color);
        p.ring(&way(&rope), w, color);
    }
    // A crow on the beam, others in the air.
    let crow = [
        (-0.34, 1.5),
        (-0.22, 1.5),
        (-0.06, 1.46),
        (-0.16, 1.6),
        (-0.22, 1.72),
        (-0.3, 1.75),
        (-0.42, 1.68),
        (-0.33, 1.66),
    ];
    form(p, &crow, Tone::Coal, FINE);
    for (x, y, s) in [(0.42, 1.85, 1.1), (-0.85, 1.35, 0.9), (0.1, 1.72, 0.8)] {
        line(
            p,
            &soft(&[
                (x - 0.14 * s, y + 0.05 * s),
                (x - 0.06 * s, y + 0.07 * s),
                (x, y),
                (x + 0.06 * s, y + 0.07 * s),
                (x + 0.14 * s, y + 0.05 * s),
            ]),
            0.04,
            Tone::Ink,
        );
    }
    for (x, y) in [(-0.8, 0.0), (0.0, 0.12), (0.62, 0.06)] {
        p.tuft(on(x, y), 0.13, Tone::DarkLeaf);
    }
}
