//! Cities of all times and some that never were.

use super::pen::{Art, Pen};
use super::strange_cities::*;
use super::town_props::*;
use crate::theme::Tone;
use eframe::egui::{Vec2, vec2};
use std::f32::consts::TAU;

const BRICK: [Tone; 2] = [Tone::Wall, Tone::Roof];

pub fn city(n: usize) -> Art {
    let mut p = Pen::new(182, n);
    match n {
        0 => walled(&mut p),
        1 => harbour(&mut p),
        2 => acropolis(&mut p),
        3 => great_dome(&mut p),
        4 => minarets(&mut p),
        5 => canals(&mut p),
        6 => metropolis(&mut p),
        7 => ziggurat(&mut p),
        8 => floating(&mut p),
        9 => elven(&mut p),
        10 => dwarven(&mut p),
        11 => ruined(&mut p),
        12 => burning(&mut p),
        13 => tiers(&mut p),
        14 => star_fort(&mut p),
        _ => far_east(&mut p),
    }
    p.done()
}

/// Small houses, those behind first: left corner, width, colours.
pub(super) fn houses(p: &mut Pen, all: &[(f32, f32, f32)], colors: [[Tone; 2]; 2]) {
    for (i, &(x, y, w)) in all.iter().enumerate() {
        home(p, (x, y), (w, w * 0.95), colors[i % 2], FINE);
    }
}

// A town inside the ring of its wall.
fn walled(p: &mut Pen) {
    let spot = |i: usize| {
        let a = (i as f32 + 0.5) / 10.0 * TAU;
        (a.cos() * 1.2, a.sin() * 0.5)
    };
    let piece = |p: &mut Pen, from: usize, to: usize| {
        for i in from..to {
            let (a, b) = (spot(i), spot(i + 1));
            let color = if from == 0 || b.0 > 0.5 { Tone::Rock } else { Tone::Wall };
            form(p, &[a, b, (b.0, b.1 + 0.28), (a.0, a.1 + 0.28)], color, LINE);
        }
    };
    piece(p, 0, 5);
    for i in [1, 2, 3] {
        keep(p, spot(i), (0.2, 0.42), Tone::Wall, FINE);
    }
    let pair = [BRICK, [Tone::Wall, Tone::Earth]];
    houses(p, &[(-0.5, 0.34, 0.34), (0.15, 0.36, 0.34), (-0.85, 0.16, 0.36), (0.5, 0.18, 0.36)], pair);
    spire(p, (-0.16, 0.1), (0.24, 0.95), 0.55, [Tone::Wall, Tone::DarkRock], LINE);
    home(p, (-0.04, 0.1), (0.5, 0.56), [Tone::Wall, Tone::DarkRock], LINE);
    houses(p, &[(-0.72, -0.1, 0.36), (0.42, -0.1, 0.38), (-0.32, -0.16, 0.36), (0.06, -0.16, 0.36)], pair);
    piece(p, 5, 10);
    for i in [5, 9, 6, 8] {
        spire(p, spot(i), (0.24, 0.46), 0.3, BRICK, LINE);
    }
    for x in [-0.2, 0.2] {
        keep(p, (x, -0.52), (0.22, 0.52), Tone::Wall, LINE);
    }
    wall(p, (-0.14, -0.52), (0.28, 0.4), Tone::Wall, FINE);
    arch(p, (0.0, -0.52), (0.19, 0.28), Tone::Wood, FINE);
}

// A harbour: bright houses on the quay, a ship, a crane, a light.
fn harbour(p: &mut Pen) {
    sea(p, (-1.2, -0.42), (2.4, 0.46), 9);
    wall(p, (-1.2, 0.0), (2.4, 0.16), Tone::Rock, LINE);
    for (x, w, h, color, top) in [
        (-1.14, 0.38, 0.95, Tone::Wall, Tone::Roof),
        (-0.4, 0.36, 1.0, Tone::Ice, Tone::Roof),
        (0.28, 0.38, 0.9, Tone::Wall, Tone::DarkEarth),
        (-0.76, 0.38, 1.2, Tone::Gold, Tone::DarkEarth),
        (-0.06, 0.36, 1.22, Tone::Autumn, Tone::DarkRock),
    ] {
        gabled(p, (x + w / 2.0, 0.16), (w, h), [color, top], LINE);
        panes(p, (x + w * 0.28, 0.48), w * 0.4, 2, (0.08, 0.13), Tone::Ink);
        panes(p, (x + w * 0.5, 0.16), 0.0, 1, (0.11, 0.2), Tone::Wood);
        if h > 1.1 {
            panes(p, (x + w * 0.28, 0.76), w * 0.4, 2, (0.08, 0.13), Tone::Ink);
        }
    }
    spire(p, (1.02, 0.14), (0.26, 0.98), 0.24, [Tone::Snow, Tone::Roof], LINE);
    for y in [0.3, 0.6] {
        fill(p, &block((0.9, y), (0.24, 0.15)), Tone::Roof);
    }
    form(p, &block((0.91, 0.94), (0.22, 0.17)), Tone::Gold, FINE);
    // The ship lies before the quay.
    line(p, &[(-0.45, -0.15), (-0.45, 0.92)], 0.05, Tone::Ink);
    solid(p, &soft(&[(-0.4, 0.84), (-0.12, 0.5), (0.02, 0.1), (-0.4, 0.1)]), 0.7, Tone::Snow, LINE);
    solid(p, &[(-0.5, 0.74), (-0.5, 0.1), (-0.86, 0.1)], 0.7, Tone::Snow, LINE);
    boat(p, (-0.42, -0.26), 1.15, Tone::Wood);
    boat(p, (0.72, -0.28), 0.5, Tone::Roof);
}

// A temple on its rock, the city at the foot.
fn acropolis(p: &mut Pen) {
    let rock = [
        (-1.1, 0.1),
        (-0.95, 0.5),
        (-0.82, 0.56),
        (-0.76, 0.95),
        (0.78, 0.95),
        (0.86, 0.62),
        (1.0, 0.5),
        (1.12, 0.1),
    ];
    solid(p, &rock, 0.72, Tone::Rock, LINE);
    for way in [
        [(-0.6, 0.9), (-0.66, 0.68), (-0.58, 0.56)],
        [(0.25, 0.9), (0.2, 0.74), (0.28, 0.6)],
        [(-0.15, 0.85), (-0.1, 0.72), (-0.18, 0.6)],
    ] {
        line(p, &way, FINE, Tone::Ink);
    }
    wall(p, (-0.62, 0.95), (1.24, 0.09), Tone::Wall, LINE);
    fill(p, &block((-0.5, 1.04), (1.0, 0.42)), Tone::DarkRock);
    columns(p, (-0.55, 1.04), (1.1, 0.42), 6, Tone::Snow, FINE);
    wall(p, (-0.6, 1.46), (1.2, 0.11), Tone::Wall, LINE);
    cone(p, (0.0, 1.57), (1.32, 0.34), Tone::Autumn, LINE);
    fill(p, &[(-0.4, 1.61), (0.4, 1.61), (0.0, 1.82)], Tone::Wall);
    for (x, h) in [(-0.95, 0.75), (0.98, 0.8), (0.3, 0.6)] {
        cypress(p, (x, 0.3), h);
    }
    for (x, y, w) in [
        (-0.72, 0.32, 0.38),
        (-0.2, 0.34, 0.4),
        (0.46, 0.32, 0.4),
        (-1.12, 0.06, 0.44),
        (-0.5, 0.05, 0.42),
        (0.1, 0.06, 0.44),
        (0.7, 0.05, 0.44),
    ] {
        wall(p, (x, y), (w, 0.28), Tone::Snow, FINE);
        roof(p, (x + w / 2.0, y + 0.27), (w * 1.12, 0.13), 0.7, Tone::Autumn, FINE);
        panes(p, (x + w * 0.28, y), 0.0, 1, (0.09, 0.17), Tone::Wood);
        panes(p, (x + w * 0.66, y + 0.1), 0.0, 1, (0.07, 0.09), Tone::Ink);
    }
}

// The great dome over the roofs of a rich city.
fn great_dome(p: &mut Pen) {
    wall(p, (-0.96, 0.1), (0.32, 1.45), Tone::Wall, LINE);
    for y in [0.55, 0.85, 1.15] {
        line(p, &[(-0.96, y), (-0.64, y)], FINE, Tone::Ink);
        arches(p, (-0.86, y + 0.07), 0.12, 2, (0.07, 0.17), Tone::Ink);
    }
    cone(p, (-0.8, 1.55), (0.42, 0.3), Tone::Roof, LINE);
    wall(p, (-0.5, 0.1), (1.3, 0.62), Tone::Wall, LINE);
    wall(p, (-0.4, 0.68), (1.1, 0.26), Tone::Wall, LINE);
    for i in 0..5 {
        p.shape(&Pen::oval(on(-0.25 + i as f32 * 0.2, 0.81), Vec2::splat(0.055)), Tone::Ink, 0.01);
    }
    dome(p, (0.15, 0.94), (0.6, 0.85), Tone::Roof, LINE);
    for a in [-0.62, -0.22, 0.22, 0.62] {
        let rib = soft(&[(0.15 + a * 0.9, 0.94), (0.15 + a * 0.78, 1.38), (0.15 + a * 0.12, 1.78)]);
        line(p, &rib, FINE, Tone::Snow);
    }
    wall(p, (0.06, 1.76), (0.18, 0.2), Tone::Wall, LINE);
    cone(p, (0.15, 1.95), (0.26, 0.2), Tone::Gold, LINE);
    houses(
        p,
        &[
            (-1.2, 0.12, 0.42),
            (0.75, 0.14, 0.44),
            (-0.6, 0.1, 0.44),
            (0.3, 0.1, 0.42),
            (-0.9, -0.1, 0.46),
            (0.0, -0.1, 0.46),
            (-0.44, -0.16, 0.44),
            (0.52, -0.12, 0.46),
        ],
        [BRICK, [Tone::Sand, Tone::Roof]],
    );
}

// A city of the east with blue domes and slim towers.
fn minarets(p: &mut Pen) {
    for (x, h) in [(-0.78, 1.45), (0.78, 1.45), (-1.1, 1.1), (1.1, 1.1)] {
        wall(p, (x - 0.07, 0.1), (0.14, h), Tone::Snow, LINE);
        for t in [0.6, 0.85] {
            form(p, &block((x - 0.12, h * t), (0.24, 0.07)), Tone::Snow, FINE);
        }
        cone(p, (x, h + 0.1), (0.2, 0.36), Tone::Deep, LINE);
    }
    wall(p, (-0.66, 0.1), (1.32, 0.62), Tone::Snow, LINE);
    for x in [-0.44, 0.44] {
        dome(p, (x, 0.72), (0.24, 0.24), Tone::Deep, LINE);
    }
    wall(p, (-0.38, 0.7), (0.76, 0.2), Tone::Snow, LINE);
    arches(p, (-0.24, 0.74), 0.16, 4, (0.08, 0.12), Tone::Ink);
    dome(p, (0.0, 0.9), (0.44, 0.48), Tone::Deep, LINE);
    line(p, &[(0.0, 1.38), (0.0, 1.58)], 0.04, Tone::Ink);
    p.shape(&Pen::oval(on(0.0, 1.5), Vec2::splat(0.05)), Tone::Gold, FINE);
    arch(p, (0.0, 0.1), (0.34, 0.5), Tone::Deep, LINE);
    arches(p, (-0.48, 0.3), 0.2, 2, (0.12, 0.26), Tone::Ink);
    arches(p, (0.28, 0.3), 0.2, 2, (0.12, 0.26), Tone::Ink);
    for (x, w, h, round) in
        [(-1.25, 0.5, 0.4, false), (0.78, 0.5, 0.4, true), (-0.82, 0.44, 0.3, true), (0.4, 0.46, 0.3, false)]
    {
        if round {
            dome(p, (x + w / 2.0, h - 0.06), (w * 0.34, 0.18), Tone::Wall, FINE);
        }
        wall(p, (x, -0.06), (w, h), Tone::Sand, LINE);
        arch(p, (x + w * 0.3, -0.06), (0.12, 0.2), Tone::Wood, 0.0);
        panes(p, (x + w * 0.65, h * 0.4), 0.0, 1, (0.08, 0.09), Tone::Ink);
    }
}

// A city of canals: a bridge, a slim boat and palaces in the water.
fn canals(p: &mut Pen) {
    wall(p, (-0.14, 0.2), (0.24, 1.3), Tone::Autumn, LINE);
    wall(p, (-0.16, 1.3), (0.28, 0.22), Tone::Wall, LINE);
    arches(p, (-0.07, 1.34), 0.1, 2, (0.06, 0.13), Tone::Ink);
    cone(p, (-0.02, 1.52), (0.34, 0.34), Tone::Leaf, LINE);
    sea(p, (-1.12, -0.42), (2.24, 0.62), 9);
    for (x, w, h, color) in [
        (-0.82, 0.42, 1.0, Tone::Gold),
        (0.44, 0.42, 1.05, Tone::Wall),
        (-1.2, 0.44, 1.25, Tone::Autumn),
        (0.8, 0.44, 1.2, Tone::Skin),
    ] {
        wall(p, (x, 0.0), (w, h), color, LINE);
        roof(p, (x + w / 2.0, h), (w * 1.14, 0.13), 0.8, Tone::Roof, LINE);
        arch(p, (x + w * 0.5, 0.0), (0.15, 0.26), Tone::Ink, FINE);
        for y in [0.4, 0.72] {
            arches(p, (x + w * 0.24, y), w * 0.26, 3, (0.075, 0.19), Tone::Ink);
            line(p, &[(x + 0.03, y - 0.04), (x + w - 0.03, y - 0.04)], 0.035, Tone::Snow);
        }
    }
    // The bridge, as a bow with an open arch.
    let over = soft(&[(-0.44, 0.24), (-0.2, 0.44), (0.0, 0.52), (0.22, 0.44), (0.46, 0.24)]);
    let under = soft(&[(0.3, 0.02), (0.2, 0.22), (0.0, 0.31), (-0.2, 0.22), (-0.3, 0.02)]);
    let bow = [&[(-0.44, 0.02)][..], &over, &[(0.46, 0.02)], &under].concat();
    form(p, &bow, Tone::Snow, LINE);
    line(p, &over, 0.07, Tone::Ink);
    for (x, s) in [(-0.72, 0.0), (0.95, 0.0)] {
        for a in [0.0, 0.12] {
            line(p, &[(x + a, -0.22 + s), (x + a, 0.18)], 0.045, Tone::Roof);
        }
    }
    line(p, &[(0.52, -0.3), (0.26, 0.24)], FINE, Tone::Ink);
    person(p, (0.35, -0.18), 0.34, Tone::Coal);
    boat(p, (0.0, -0.3), 1.0, Tone::Coal);
    line(p, &soft(&[(-0.48, -0.06), (-0.55, 0.04), (-0.5, 0.12)]), 0.05, Tone::Ink);
}

// A large city of today.
fn metropolis(p: &mut Pen) {
    let towers = [
        (-0.9, 0.34, 1.15, Tone::Rock),
        (0.56, 0.34, 1.35, Tone::Iron),
        (-0.56, 0.36, 1.6, Tone::Deep),
        (-0.16, 0.42, 1.55, Tone::Sand),
        (0.3, 0.32, 1.1, Tone::Ice),
        (0.84, 0.36, 0.95, Tone::Deep),
        (-1.18, 0.38, 0.78, Tone::Autumn),
        (-0.74, 0.36, 0.72, Tone::Ice),
        (0.1, 0.38, 0.62, Tone::Rock),
        (0.6, 0.36, 0.55, Tone::Wall),
    ];
    for (i, (x, w, h, color)) in towers.into_iter().enumerate() {
        if i == 3 {
            // The stepped tower in the middle.
            line(p, &[(x + w / 2.0, 2.0), (x + w / 2.0, 2.42)], 0.05, Tone::Ink);
            wall(p, (x + w * 0.32, 1.85), (w * 0.36, 0.24), color, LINE);
            wall(p, (x + w * 0.16, 1.5), (w * 0.68, 0.38), color, LINE);
            panes(p, (x + w * 0.35, 1.62), 0.12, 2, (0.05, 0.16), Tone::Ink);
        }
        if i == 1 {
            form(p, &[(x, h - 0.02), (x + w, h - 0.02), (x + w, h + 0.26)], Tone::Iron, LINE);
        }
        wall(p, (x, 0.0), (w, h), color, LINE);
        let lit = if matches!(color, Tone::Deep | Tone::Iron) { Tone::Foam } else { Tone::Ink };
        let rows = (h / 0.19) as usize;
        for r in 1..rows {
            panes(p, (x + w * 0.24, r as f32 * 0.19), w * 0.26, 3, (w * 0.14, 0.09), lit);
        }
    }
    line(p, &[(-1.3, 0.0), (1.3, 0.0)], LINE, Tone::Ink);
    for (x, color) in [(-0.9, Tone::Lava), (-0.1, Tone::Gold), (0.7, Tone::Blue)] {
        solid(
            p,
            &[
                (x - 0.16, 0.02),
                (x + 0.16, 0.02),
                (x + 0.16, 0.09),
                (x + 0.08, 0.1),
                (x + 0.04, 0.17),
                (x - 0.07, 0.17),
                (x - 0.11, 0.1),
                (x - 0.16, 0.09),
            ],
            0.8,
            color,
            FINE,
        );
        for a in [-0.09, 0.09] {
            p.area(&Pen::oval(on(x + a, 0.02), Vec2::splat(0.04)), Tone::Ink);
        }
    }
}

// A city of the first kings: stepped temple, blue gate, palms.
fn ziggurat(p: &mut Pen) {
    for (y, w, h) in [(0.1, 2.0, 0.42), (0.52, 1.5, 0.36), (0.88, 1.04, 0.32)] {
        let r = w / 2.0;
        solid(p, &[(-r, y), (r, y), (r - 0.07, y + h), (0.07 - r, y + h)], 0.76, Tone::Dune, LINE);
        let count = (w / 0.24) as usize;
        for i in 1..count {
            let x = w * (i as f32 / count as f32 - 0.5);
            if x.abs() > 0.2 {
                line(p, &[(x, y + 0.06), (x * 0.97, y + h - 0.07)], FINE, Tone::DarkEarth);
            }
        }
    }
    wall(p, (-0.29, 1.2), (0.58, 0.32), Tone::Deep, LINE);
    teeth(p, (-0.32, 1.52), 0.64, 4, Tone::Gold, FINE);
    arch(p, (0.0, 1.2), (0.16, 0.24), Tone::Ink, 0.0);
    form(p, &[(-0.2, 0.1), (0.2, 0.1), (0.1, 1.2), (-0.1, 1.2)], Tone::Sand, LINE);
    for i in 1..10 {
        let t = i as f32 / 10.0;
        line(p, &[(-0.2 + t * 0.1, 0.1 + t * 1.1), (0.2 - t * 0.1, 0.1 + t * 1.1)], FINE, Tone::DarkEarth);
    }
    p.palm(on(-0.98, 0.1), 0.95, -0.08);
    p.palm(on(1.05, 0.1), 0.85, 0.1);
    for (x, w, h) in [(-1.2, 0.42, 0.34), (-0.84, 0.44, 0.44), (0.42, 0.44, 0.42), (0.82, 0.42, 0.32)] {
        wall(p, (x, -0.1), (w, h), Tone::Sand, LINE);
        panes(p, (x + w * 0.35, -0.1), 0.0, 1, (0.1, 0.2), Tone::Wood);
        panes(p, (x + w * 0.7, h * 0.35), 0.0, 1, (0.07, 0.08), Tone::Ink);
    }
    for x in [-0.27, 0.27] {
        keep(p, (x, -0.14), (0.26, 0.56), Tone::Deep, LINE);
        fill(p, &block((x - 0.11, 0.03), (0.22, 0.05)), Tone::Gold);
    }
    wall(p, (-0.16, -0.14), (0.32, 0.42), Tone::Deep, LINE);
    arch(p, (0.0, -0.14), (0.21, 0.32), Tone::Ink, FINE);
}

// A city in flames behind its wall.
fn burning(p: &mut Pen) {
    let cloud = [
        (-0.5, 1.3, 0.2),
        (-0.3, 1.52, 0.27),
        (0.02, 1.72, 0.32),
        (0.4, 1.66, 0.28),
        (0.3, 1.35, 0.26),
        (0.68, 1.82, 0.22),
    ];
    puffs(p, &cloud, Tone::Soft, LINE);
    for (x, y, s) in [(-0.72, 0.5, 0.75), (0.62, 0.52, 0.8), (0.0, 0.62, 1.0)] {
        flame(p, (x, y), s);
    }
    spire(p, (0.36, 0.2), (0.22, 0.95), 0.4, [Tone::Coal, Tone::Ink], LINE);
    for (x, w, h) in [(-1.02, 0.46, 0.72), (-0.46, 0.5, 0.82), (0.56, 0.48, 0.74)] {
        gabled(p, (x + w / 2.0, 0.14), (w, h), [Tone::Coal, Tone::DarkEarth], LINE);
        panes(p, (x + w * 0.32, 0.5), w * 0.36, 2, (0.09, 0.13), Tone::Gold);
    }
    for (x, s) in [(-0.52, 0.4), (0.12, 0.42), (0.9, 0.4)] {
        flame(p, (x, 0.34), s);
    }
    wall(p, (-1.12, 0.0), (2.24, 0.4), Tone::Rock, LINE);
    teeth(p, (-1.0, 0.4), 2.0, 9, Tone::Rock, FINE);
    for x in [-1.12, 1.12] {
        keep(p, (x, -0.04), (0.28, 0.62), Tone::Rock, LINE);
    }
    arch(p, (0.0, 0.0), (0.36, 0.32), Tone::Ink, LINE);
    flame(p, (0.0, 0.02), 0.2);
}

// A white city in rings, one above the other, against its mountain.
fn tiers(p: &mut Pen) {
    p.peak(on(-1.45, 0.0), 2.9, 2.4, 0.0, [Tone::DarkRock, Tone::Soft]);
    let rings = [(1.0, 0.0, 0.42), (0.82, 0.36, 0.38), (0.64, 0.7, 0.34), (0.46, 1.0, 0.3)];
    spire(p, (0.02, 1.2), (0.2, 0.85), 0.36, [Tone::Snow, Tone::Iron], LINE);
    for x in [-0.22, 0.26] {
        spire(p, (x, 1.2), (0.14, 0.4), 0.24, [Tone::Snow, Tone::Iron], FINE);
    }
    for (r, y, h) in rings.into_iter().rev() {
        let bend = r * 0.14;
        if r < 0.9 {
            for i in 0..(r * 7.0) as usize {
                let x = -r * 0.84 + i as f32 * 0.27;
                cone(p, (x + 0.06, y + h), (0.24, 0.17), Tone::DarkRock, FINE);
            }
        }
        let low =
            soft(&[(-r, y), (-r * 0.5, y - bend * 0.8), (0.0, y - bend), (r * 0.5, y - bend * 0.8), (r, y)]);
        let top = low.iter().rev().map(|q| (q.0, q.1 + h));
        let edge: Vec<_> = low.iter().copied().chain(top).collect();
        solid(p, &edge, 0.72, Tone::Snow, LINE);
        for i in 0..7 {
            let t = (i as f32 - 3.0) / 3.5;
            let foot = y - bend * (1.0 - t * t) + h;
            form(p, &block((t * r - 0.035, foot), (0.07, 0.07)), Tone::Snow, FINE);
            if i % 2 == 1 {
                arch(p, (t * r, foot - h * 0.68), (0.07, 0.15), Tone::Ink, 0.0);
            }
        }
    }
    arch(p, (0.0, -0.14), (0.26, 0.34), Tone::Wood, LINE);
}

// A fortress town from above, as a star, like on old plans.
fn star_fort(p: &mut Pen) {
    let ring = |far: f32, near: f32| -> Vec<Xy> {
        (0..10)
            .map(|i| (i as f32 * TAU / 10.0, if i % 2 == 0 { far } else { near }))
            .map(|(a, r)| (a.sin() * r, a.cos() * r))
            .collect()
    };
    form(p, &ring(1.25, 0.86), Tone::Sea, LINE);
    form(p, &ring(1.06, 0.72), Tone::Rock, LINE);
    form(p, &ring(0.92, 0.64), Tone::Meadow, FINE);
    let round = |r: f32, a: f32| (a.sin() * r, a.cos() * r);
    form(p, &(0..5).map(|i| round(0.66, (i as f32 + 0.5) * TAU / 5.0)).collect::<Vec<_>>(), Tone::Sand, LINE);
    // Blocks of houses between the streets that meet at the square.
    for i in 0..5 {
        let a = (i as f32 + 0.5) * TAU / 5.0;
        let (from, to) = (a + 0.11, a + TAU / 5.0 - 0.11);
        for (near, far, color) in [(0.24, 0.36, Tone::Roof), (0.43, 0.56, Tone::Autumn)] {
            let slim = 0.24 / far * 0.18;
            let edge = [
                round(near, from + 0.04),
                round(far, from - slim * 0.3),
                round(far, to + slim * 0.3),
                round(near, to - 0.04),
            ];
            form(p, &edge, if i == 0 || i == 1 { dark(color) } else { color }, FINE);
        }
    }
    p.shape(&Pen::oval(on(0.0, 0.0), Vec2::splat(0.12)), Tone::Snow, FINE);
    p.area(&Pen::oval(on(0.0, 0.0), Vec2::splat(0.045)), Tone::Ink);
    for i in [0, 2, 4] {
        // The gates, with a bridge over the ditch.
        let a = i as f32 * TAU / 5.0 + TAU / 10.0;
        let (near, far) = (round(0.6, a), round(0.98, a));
        line(p, &[near, far], 0.13, Tone::Ink);
        line(p, &[near, far], 0.075, Tone::Sand);
    }
}

// A city of the far east: the gate in its wall, a pagoda behind.
fn far_east(p: &mut Pen) {
    for i in 0..5 {
        let (y, w) = (0.3 + i as f32 * 0.34, 0.5 - i as f32 * 0.06);
        wall(p, (0.72 - w / 2.0, y), (w, 0.26), Tone::Wall, LINE);
        arch(p, (0.72, y + 0.02), (0.1, 0.17), Tone::Ink, 0.0);
        eaves(p, (0.72, y + 0.2), (w * 1.75, 0.2), 0.5, Tone::DarkLeaf, LINE);
    }
    line(p, &[(0.72, 2.0), (0.72, 2.28)], 0.05, Tone::Ink);
    for (x, w) in [(-0.92, 0.5), (0.3, 0.4)] {
        wall(p, (x - w / 2.0, 0.3), (w, 0.44), Tone::Roof, LINE);
        eaves(p, (x, 0.68), (w * 1.5, 0.26), 0.45, Tone::Iron, LINE);
    }
    wall(p, (-1.25, 0.0), (2.5, 0.46), Tone::Rock, LINE);
    for y in [0.15, 0.3] {
        line(p, &[(-1.2, y), (1.2, y)], FINE, Tone::DarkRock);
    }
    teeth(p, (-1.25, 0.46), 2.5, 11, Tone::Rock, FINE);
    solid(p, &[(-0.72, -0.04), (0.42, -0.04), (0.36, 0.62), (-0.66, 0.62)], 0.78, Tone::Rock, LINE);
    arch(p, (-0.15, -0.04), (0.36, 0.5), Tone::Roof, LINE);
    line(p, &[(-0.15, -0.02), (-0.15, 0.44)], FINE, Tone::Ink);
    for (y, w, h) in [(0.62, 0.84, 0.3), (1.06, 0.6, 0.26)] {
        wall(p, (-0.15 - w / 2.0, y), (w, h), Tone::Roof, LINE);
        panes(p, (-0.15 - w * 0.34, y + 0.05), w * 0.225, 4, (w * 0.12, h * 0.55), Tone::Gold);
        eaves(p, (-0.15, y + h - 0.06), (w * 1.6, 0.26), 0.56, Tone::Gold, LINE);
    }
    for x in [-0.42, 0.12] {
        line(p, &[(x, 0.52), (x, 0.42)], FINE, Tone::Ink);
        p.shape(&Pen::oval(on(x, 0.35), vec2(0.07, 0.08)), Tone::Lava, FINE);
    }
}
