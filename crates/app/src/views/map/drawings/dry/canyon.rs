//! Gorges, cliffs and mesas, and what people built into them.

use super::{canyon_props::*, pen::Art, pen::Pen};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};

pub fn canyon(n: usize) -> Art {
    let mut p = Pen::new(131, n);
    match n {
        0 => gorge(&mut p),
        1 => slot(&mut p),
        2 => stairs(&mut p),
        3 => dwellings(&mut p),
        4 => sea_cliff(&mut p),
        5 => mesas(&mut p),
        6 => chasm(&mut p),
        7 => landslide(&mut p),
        8 => monastery(&mut p),
        _ => temple(&mut p),
    }
    p.done()
}

// A gorge with a river, and a rope bridge high above it.
fn gorge(p: &mut Pen) {
    p.area(
        &up(&[(-0.5, 0.0), (-0.5, 0.62), (-0.2, 0.7), (0.1, 0.6), (0.5, 0.68), (0.5, 0.0)]),
        Tone::DarkEarth,
    );
    lines(p, &[&[(-0.5, 0.62), (-0.2, 0.7), (0.1, 0.6), (0.5, 0.68)]], FINE, Tone::Ink);
    p.shape(&curve_river(), Tone::Sea, FINE);
    lines(p, &[&[(-0.12, 0.12), (0.06, 0.15)], &[(0.0, 0.28), (0.12, 0.3)]], FINE, Tone::Foam);
    let left =
        [(-1.25, 0.0), (-1.2, 1.1), (-0.42, 1.1), (-0.5, 0.8), (-0.36, 0.56), (-0.44, 0.3), (-0.26, 0.0)];
    let dark = [
        (-0.6, 0.0),
        (-0.72, 0.5),
        (-0.62, 1.1),
        (-0.42, 1.1),
        (-0.5, 0.8),
        (-0.36, 0.56),
        (-0.44, 0.3),
        (-0.26, 0.0),
    ];
    rock(p, &left, &dark, Tone::Earth);
    let right = [(0.28, 0.0), (0.46, 0.34), (0.38, 0.62), (0.52, 0.86), (0.42, 1.1), (1.2, 1.1), (1.25, 0.0)];
    rock(p, &right, &[(0.86, 0.0), (0.8, 0.5), (0.92, 1.1), (1.2, 1.1), (1.25, 0.0)], Tone::Earth);
    let cracks: [&[(f32, f32)]; 5] = [
        &[(-1.0, 0.86), (-0.96, 0.5)],
        &[(-0.84, 0.5), (-0.86, 0.2)],
        &[(0.6, 0.74), (0.64, 0.42)],
        &[(0.58, 0.28), (0.66, 0.12)],
        &[(1.02, 0.8), (1.04, 0.5)],
    ];
    lines(p, &cracks, FINE, Tone::Ink);
    for s in [-1.0, 1.0] {
        let turf = [
            (s * 1.24, 1.04),
            (s * 1.22, 1.22),
            (s * 0.44, 1.22),
            (s * 0.38, 1.08),
            (s * 0.66, 1.04),
            (s * 0.92, 1.08),
        ];
        p.shape(&up(&turf), Tone::Meadow, LINE * 0.8);
    }
    let rope = |high: f32, sag: f32, x: f32| high - sag * (1.0 - (x / 0.5).powi(2));
    for i in 0..=10 {
        let x = -0.5 + i as f32 * 0.1;
        p.line(&[q(x, rope(1.18, 0.16, x)), q(x, rope(1.42, 0.18, x))], FINE * 0.7, Tone::Ink);
    }
    for (high, sag, width, color) in
        [(1.18, 0.16, 0.085, Tone::Ink), (1.18, 0.16, 0.045, Tone::Dune), (1.42, 0.18, 0.03, Tone::Ink)]
    {
        let way: Vec<_> = (0..=14).map(|i| i as f32 / 14.0 - 0.5).map(|x| q(x, rope(high, sag, x))).collect();
        p.line(&way, width, color);
    }
    for x in [-0.52, 0.52] {
        p.shape(&Pen::block(x - 0.035, -1.48, 0.07, 0.32), Tone::Wood, FINE);
    }
    p.conifer(q(-0.98, 1.16), 0.5, Tone::DarkLeaf, false);
    p.conifer(q(-0.74, 1.13), 0.38, Tone::DarkLeaf, false);
    p.conifer(q(0.96, 1.14), 0.46, Tone::DarkLeaf, false);
}
fn curve_river() -> Vec<Pos2> {
    up(&[
        (-0.34, 0.0),
        (-0.16, 0.2),
        (0.0, 0.3),
        (-0.02, 0.46),
        (0.1, 0.46),
        (0.2, 0.3),
        (0.14, 0.2),
        (0.36, 0.0),
    ])
}

// A slot canyon: waves of red stone so near that only a line of light comes in.
fn slot(p: &mut Pen) {
    let inner = curve(&[(-0.24, 0.0), (-0.3, 0.3), (-0.06, 0.62), (-0.18, 0.95), (0.06, 1.3), (-0.1, 1.7)]);
    let other = curve(&[(0.34, 0.0), (0.28, 0.28), (0.3, 0.62), (0.06, 0.98), (0.24, 1.3), (0.1, 1.7)]);
    let hole: Vec<_> = inner.iter().chain(other.iter().rev()).copied().collect();
    p.area(&hole, Tone::Wall);
    p.area(&up(&[(-0.25, 0.0), (-0.27, 0.16), (0.29, 0.12), (0.34, 0.0)]), Tone::Dune);
    walker(p, q(0.02, 0.07), 0.34, Tone::Blue);
    // How the outside of the block stands, from its foot to its top.
    let outside = [1.14, 1.08, 1.1, 1.0, 1.03, 0.94, 0.96, 0.9];
    let sides = [
        (&inner, -1.0, [Tone::Roof, Tone::Autumn, Tone::Gold, Tone::Autumn]),
        (&other, 1.0, [Tone::Gold, Tone::Autumn, Tone::Roof, Tone::Roof]),
    ];
    for (way, s, colors) in sides {
        let n = way.len() - 1;
        let out = |i: usize| {
            let t = i as f32 / n as f32 * 7.0;
            let k = (t as usize).min(6);
            s * (outside[k] + (outside[k + 1] - outside[k]) * (t - k as f32))
        };
        // Each layer begins farther from the gap.
        let edge = |far: f32| -> Vec<Pos2> { way.iter().map(|a| *a + vec2(s * far, 0.0)).collect() };
        let outer: Vec<_> = (0..=n).rev().map(|i| pos2(out(i), way[i].y)).collect();
        for (k, color) in colors.into_iter().enumerate() {
            let near = edge(0.13 * k as f32);
            p.area(&[&near[..], &outer].concat(), color);
            if k > 0 {
                p.line(&near, FINE * 0.8, Tone::DarkEarth);
            }
        }
        p.ring(&[&way[..], &outer].concat(), LINE, Tone::Ink);
        for (a, b, high) in [(0.84, 0.56, 0.5), (0.72, 0.6, 1.1), (0.94, 0.86, 0.3)] {
            p.line(
                &up(&[(s * a, high + 0.24), (s * (a + b) / 2.0, high + 0.1), (s * a, high)]),
                FINE,
                Tone::Ink,
            );
        }
        let turf = [
            (s * 0.98, 1.62),
            (s * 0.9, 1.82),
            (s * 0.3, 1.84),
            (way[n].x - s * 0.04, 1.72),
            (s * 0.36, 1.66),
            (s * 0.6, 1.58),
            (s * 0.8, 1.66),
        ];
        p.shape(&up(&turf), Tone::Meadow, LINE * 0.8);
    }
    p.conifer(q(-0.66, 1.76), 0.42, Tone::DarkLeaf, false);
    p.conifer(q(0.62, 1.76), 0.36, Tone::DarkLeaf, false);
    p.stone(q(-0.98, -0.02), 0.14, Tone::Autumn);
    p.stone(q(1.0, -0.02), 0.17, Tone::Autumn);
}

// Stairs cut into a cliff, and the gate to which they lead.
fn stairs(p: &mut Pen) {
    let edge = [
        (-1.05, 0.0),
        (-0.98, 0.4),
        (-0.84, 0.62),
        (-0.86, 1.0),
        (-0.66, 1.24),
        (-0.6, 1.5),
        (0.52, 1.5),
        (0.66, 1.2),
        (0.84, 0.96),
        (0.82, 0.56),
        (1.0, 0.34),
        (1.06, 0.0),
    ];
    let dark = [
        (0.62, 0.0),
        (0.7, 0.5),
        (0.52, 0.9),
        (0.44, 1.5),
        (0.52, 1.5),
        (0.66, 1.2),
        (0.84, 0.96),
        (0.82, 0.56),
        (1.0, 0.34),
        (1.06, 0.0),
    ];
    rock(p, &edge, &dark, Tone::Rock);
    let cracks: [&[(f32, f32)]; 4] = [
        &[(-0.78, 0.5), (-0.72, 0.26)],
        &[(-0.66, 1.0), (-0.6, 0.78)],
        &[(0.66, 0.86), (0.7, 0.66)],
        &[(0.8, 0.3), (0.84, 0.12)],
    ];
    lines(p, &cracks, FINE, Tone::Ink);
    p.shape(
        &up(&[(-0.68, 1.44), (-0.58, 1.6), (0.5, 1.6), (0.6, 1.44), (0.2, 1.48), (-0.2, 1.44)]),
        Tone::Meadow,
        LINE * 0.8,
    );
    let turns = [(-0.62, 0.1), (0.44, 0.4), (-0.5, 0.74), (0.34, 1.1), (-0.06, 1.5)];
    let way = up(&turns);
    p.line(&way, 0.2, Tone::Ink);
    let inner = [&[way[0] + (way[1] - way[0]) * 0.03][..], &way[1..]].concat();
    p.line(&inner, 0.145, Tone::Wall);
    for w in way.windows(2) {
        let count = ((w[1] - w[0]).length() / 0.085) as usize;
        for i in 1..count {
            let at = w[0] + (w[1] - w[0]) * i as f32 / count as f32;
            p.line(&[at - vec2(0.0, 0.066), at + vec2(0.0, 0.066)], FINE * 0.8, Tone::Soft);
        }
    }
    for x in [-0.27, 0.13] {
        p.shape(&Pen::block(x - 0.06, -2.02, 0.12, 0.5), Tone::Wall, FINE * 1.3);
        p.area(&Pen::block(x + 0.01, -2.0, 0.04, 0.46), Tone::Rock);
    }
    p.shape(&up(&[(-0.46, 2.0), (-0.38, 2.18), (0.24, 2.18), (0.32, 2.0)]), Tone::Roof, LINE * 0.8);
    walker(p, q(-0.2, 0.2), 0.28, Tone::Autumn);
}

// Houses of a people who lived below the overhang of a cliff.
fn dwellings(p: &mut Pen) {
    let edge = [
        (-1.25, 0.0),
        (-1.2, 0.5),
        (-1.1, 0.7),
        (-1.14, 1.16),
        (-0.5, 1.3),
        (0.1, 1.24),
        (0.7, 1.32),
        (1.14, 1.18),
        (1.1, 0.74),
        (1.2, 0.5),
        (1.25, 0.0),
    ];
    let dark = [(0.95, 0.0), (1.0, 0.6), (0.94, 1.25), (1.14, 1.18), (1.1, 0.74), (1.2, 0.5), (1.25, 0.0)];
    rock(p, &edge, &dark, Tone::Autumn);
    let hollow = soft(&[
        (-0.98, 0.32),
        (-0.94, 0.72),
        (-0.5, 0.98),
        (0.1, 1.04),
        (0.66, 0.98),
        (0.96, 0.7),
        (0.96, 0.34),
        (0.4, 0.26),
        (-0.4, 0.26),
    ]);
    p.shape(&hollow, Tone::Ink, FINE);
    // Left, floor, width and height.
    for (x, y, w, h) in [
        (-0.6, 0.55, 0.36, 0.32),
        (0.06, 0.56, 0.34, 0.34),
        (0.5, 0.48, 0.28, 0.32),
        (-0.84, 0.3, 0.38, 0.32),
        (-0.44, 0.28, 0.4, 0.34),
        (0.2, 0.28, 0.36, 0.34),
        (0.58, 0.32, 0.28, 0.24),
    ] {
        p.shape(&Pen::block(x, -y - h, w, h), Tone::Sand, FINE * 1.2);
        p.area(&Pen::block(x + w * 0.74, -y - h + 0.014, w * 0.24, h - 0.028), Tone::Dune);
        p.area(&Pen::block(x + w * 0.3, -y - h * 0.72, w * 0.26, h * 0.36), Tone::Ink);
    }
    p.shape(&up(&[(-0.08, 0.28), (-0.05, 0.9), (0.19, 0.9), (0.22, 0.28)]), Tone::Sand, FINE * 1.2);
    p.area(&up(&[(0.11, 0.3), (0.11, 0.89), (0.18, 0.89), (0.21, 0.3)]), Tone::Dune);
    for y in [0.46, 0.7] {
        p.area(&Pen::block(0.01, -y - 0.1, 0.07, 0.1), Tone::Ink);
    }
    ladder(p, q(-0.5, 0.0), q(-0.4, 0.42), 0.12);
    ladder(p, q(0.46, 0.0), q(0.4, 0.44), 0.12);
    lines(
        p,
        &[
            &[(-1.06, 0.3), (-0.84, 0.16)],
            &[(-0.2, 0.16), (0.16, 0.14)],
            &[(0.68, 0.18), (0.88, 0.2)],
            &[(-0.9, 1.06), (-0.6, 1.14)],
            &[(0.3, 1.14), (0.66, 1.16)],
        ],
        FINE,
        Tone::Roof,
    );
    p.tuft(q(-0.8, 1.22), 0.2, Tone::DarkLeaf);
    p.tuft(q(0.4, 1.28), 0.2, Tone::DarkLeaf);
}

// White cliffs above the sea, with a stack that the waves have cut off.
fn sea_cliff(p: &mut Pen) {
    p.shape(
        &soft(&[
            (-1.3, 0.1),
            (-0.6, 0.2),
            (0.6, 0.2),
            (1.3, 0.12),
            (1.36, -0.08),
            (0.7, -0.24),
            (-0.4, -0.22),
            (-1.3, -0.1),
        ]),
        Tone::Sea,
        LINE * 0.7,
    );
    let stack =
        [(0.72, 0.04), (0.78, 0.5), (0.74, 0.74), (0.86, 0.9), (1.02, 0.84), (1.02, 0.46), (1.12, 0.04)];
    rock(
        p,
        &stack,
        &[(0.96, 0.04), (0.92, 0.5), (0.96, 0.87), (1.02, 0.84), (1.02, 0.46), (1.12, 0.04)],
        Tone::Snow,
    );
    p.shape(
        &up(&[(0.72, 0.78), (0.84, 0.98), (1.04, 0.9), (1.05, 0.78), (0.9, 0.82)]),
        Tone::Meadow,
        FINE * 1.3,
    );
    let cliff = [
        (-1.2, 0.02),
        (-1.2, 0.86),
        (-0.7, 1.0),
        (-0.1, 0.94),
        (0.4, 1.12),
        (0.42, 0.8),
        (0.34, 0.5),
        (0.46, 0.26),
        (0.5, 0.02),
    ];
    rock(
        p,
        &cliff,
        &[
            (0.14, 0.02),
            (0.16, 0.5),
            (0.04, 0.98),
            (0.4, 1.12),
            (0.42, 0.8),
            (0.34, 0.5),
            (0.46, 0.26),
            (0.5, 0.02),
        ],
        Tone::Snow,
    );
    for (x, high, low) in
        [(-1.0, 0.74, 0.3), (-0.76, 0.8, 0.14), (-0.5, 0.74, 0.36), (-0.3, 0.8, 0.1), (-0.06, 0.7, 0.3)]
    {
        p.line(&up(&[(x, high), (x + 0.04, (high + low) / 2.0), (x, low)]), FINE, Tone::DarkRock);
    }
    let turf = [
        (-1.24, 0.8),
        (-1.22, 1.0),
        (-0.7, 1.16),
        (-0.1, 1.1),
        (0.44, 1.28),
        (0.5, 1.06),
        (0.26, 1.0),
        (0.06, 0.9),
        (-0.2, 0.94),
        (-0.46, 0.88),
        (-0.72, 0.94),
        (-0.98, 0.82),
    ];
    p.shape(&up(&turf), Tone::Meadow, LINE * 0.8);
    p.house(q(-0.72, 1.08), 0.34, Tone::Roof);
    for (x, w) in [(-1.0, 0.2), (-0.55, 0.24), (-0.1, 0.2), (0.38, 0.22), (0.92, 0.26)] {
        p.area(&Pen::oval(q(x, 0.02), vec2(w, 0.055)), Tone::Foam);
    }
    p.waves(q(0.0, -0.1), vec2(1.0, 0.06), 6, 0.12, Tone::Foam);
}

/// A table of rock on its skirt of rubble.
fn butte(p: &mut Pen, x: f32, size: f32, wide: f32) {
    let on = |points: &[(f32, f32)]| {
        set(up(&points.iter().map(|(a, b)| (a * wide, *b)).collect::<Vec<_>>()), q(x, 0.0), size)
    };
    let skirt = [(-0.95, 0.0), (-0.62, 0.3), (-0.46, 0.44), (0.46, 0.44), (0.66, 0.28), (1.0, 0.0)];
    p.under(&on(&skirt), Tone::Gold);
    p.area(&on(&[(0.16, 0.0), (0.2, 0.44), (0.46, 0.44), (0.66, 0.28), (1.0, 0.0)]), Tone::Autumn);
    p.ring(&on(&skirt), LINE, Tone::Ink);
    let table = [
        (-0.48, 0.42),
        (-0.44, 0.8),
        (-0.47, 1.14),
        (-0.2, 1.2),
        (0.1, 1.16),
        (0.42, 1.2),
        (0.44, 0.8),
        (0.48, 0.42),
    ];
    p.under(&on(&table), Tone::Autumn);
    p.area(
        &on(&[(0.16, 0.42), (0.2, 0.8), (0.14, 1.17), (0.42, 1.2), (0.44, 0.8), (0.48, 0.42)]),
        Tone::Roof,
    );
    for (a, high, low) in [(-0.3, 1.04, 0.56), (-0.12, 0.96, 0.66), (0.02, 1.06, 0.52)] {
        p.line(&on(&[(a, high), (a + 0.02, low)]), FINE, Tone::Roof);
    }
    p.line(&on(&[(-0.45, 0.94), (0.0, 0.9), (0.42, 0.94)]), FINE, Tone::Ink);
    p.ring(&on(&table), LINE, Tone::Ink);
}
// Two mesas of red rock in the plain.
fn mesas(p: &mut Pen) {
    ground(p, -0.02, vec2(1.5, 0.3), Tone::Sand);
    butte(p, 0.6, 0.78, 1.0);
    butte(p, -0.5, 1.05, 0.72);
    for (x, y, s) in [(-1.16, -0.1, 0.16), (-0.1, -0.16, 0.2), (1.2, -0.08, 0.16)] {
        p.tuft(q(x, y), s, Tone::DarkLeaf);
    }
    p.stone(q(0.3, -0.12), 0.1, Tone::Autumn);
}

// The ground has split, and the road ends at the abyss.
fn chasm(p: &mut Pen) {
    let land = p.blob(q(0.0, 0.0), vec2(1.3, 0.74), 0.16, 60);
    let low: Vec<_> = land.iter().map(|a| *a + vec2(0.0, 0.13)).collect();
    p.shape(&low, Tone::DarkEarth, LINE);
    p.shape(&land, Tone::Meadow, LINE);
    for way in [[(-0.5, 0.66), (-0.3, 0.46), (-0.2, 0.2)], [(0.0, -0.2), (0.16, -0.42), (0.1, -0.68)]] {
        p.line(&curve(&way), 0.2, Tone::Soft);
        p.line(&curve(&way), 0.16, Tone::Sand);
    }
    let rims = [
        (-1.24, 0.06, 0.04),
        (-0.96, 0.24, -0.04),
        (-0.68, 0.12, -0.24),
        (-0.4, 0.34, -0.16),
        (-0.12, 0.22, -0.36),
        (0.16, 0.36, -0.2),
        (0.44, 0.2, -0.32),
        (0.72, 0.32, -0.08),
        (0.98, 0.12, -0.08),
        (1.24, 0.1, 0.07),
    ];
    crack(p, &rims, 0.26, [Tone::DarkEarth, Tone::Earth], Tone::Ink);
    for (x, y, s) in
        [(0.44, 0.46, 0.4), (0.74, 0.42, 0.34), (-0.84, 0.34, 0.34), (-0.56, -0.5, 0.36), (0.62, -0.42, 0.36)]
    {
        p.conifer(q(x, y), s, Tone::DarkLeaf, false);
    }
}

// A slope has come down with its trees and lies on the road.
fn landslide(p: &mut Pen) {
    let hill = soft(&[
        (-1.3, 0.0),
        (-0.96, 0.5),
        (-0.5, 1.04),
        (0.0, 1.24),
        (0.5, 1.02),
        (0.94, 0.5),
        (1.3, 0.0),
        (0.0, -0.04),
    ]);
    p.under(&hill, Tone::Meadow);
    p.area(&soft(&[(0.3, 1.1), (0.5, 1.0), (0.94, 0.48), (1.24, 0.03), (0.6, 0.0), (0.66, 0.5)]), Tone::Leaf);
    p.ring(&hill, LINE, Tone::Ink);
    for (x, y, s) in [(-0.62, 0.7, 0.44), (-0.84, 0.36, 0.44), (0.66, 0.6, 0.42), (0.92, 0.26, 0.44)] {
        p.conifer(q(x, y), s, Tone::DarkLeaf, false);
    }
    let road = curve(&[(-1.5, -0.1), (-0.8, -0.06), (0.0, -0.12), (0.8, -0.06), (1.5, -0.12)]);
    p.line(&road, 0.24, Tone::Ink);
    p.line(&road, 0.17, Tone::Sand);
    let scar = soft(&[
        (-0.26, 1.06),
        (-0.06, 1.14),
        (0.2, 1.06),
        (0.26, 0.76),
        (0.34, 0.4),
        (0.74, 0.08),
        (0.84, -0.24),
        (0.3, -0.36),
        (-0.4, -0.36),
        (-0.86, -0.22),
        (-0.66, 0.1),
        (-0.3, 0.4),
        (-0.3, 0.8),
    ]);
    p.under(&scar, Tone::Earth);
    p.area(
        &soft(&[
            (0.06, 1.06),
            (0.2, 1.06),
            (0.26, 0.76),
            (0.34, 0.4),
            (0.74, 0.08),
            (0.83, -0.23),
            (0.34, -0.34),
            (0.3, 0.0),
            (0.06, 0.4),
        ]),
        Tone::DarkEarth,
    );
    p.ring(&scar, LINE, Tone::Ink);
    lines(
        p,
        &[&[(-0.16, 0.96), (-0.14, 0.6)], &[(0.02, 0.86), (0.0, 0.5)], &[(-0.2, 0.44), (-0.34, 0.26)]],
        FINE,
        Tone::DarkEarth,
    );
    for (from, to) in [((-0.5, 0.06), (0.0, 0.3)), ((0.1, 0.12), (0.52, -0.14))] {
        p.line(&up(&[from, to]), 0.1, Tone::Ink);
        p.line(&up(&[from, to]), 0.05, Tone::Wood);
    }
    for (x, y, s) in [
        (-0.1, 0.02, 0.15),
        (-0.56, -0.16, 0.17),
        (-0.16, -0.24, 0.16),
        (0.26, -0.2, 0.18),
        (0.6, -0.16, 0.12),
        (0.06, 0.62, 0.09),
    ] {
        p.stone(q(x, y), s, Tone::Rock);
    }
}

// A monastery on a pillar of rock; who wants to go there is pulled up in a basket.
fn monastery(p: &mut Pen) {
    let small = [(0.5, 0.0), (0.56, 0.4), (0.52, 0.66), (0.66, 0.84), (0.86, 0.8), (0.92, 0.4), (1.04, 0.0)];
    rock(
        p,
        &small,
        &[(0.8, 0.0), (0.76, 0.4), (0.78, 0.82), (0.86, 0.8), (0.92, 0.4), (1.04, 0.0)],
        Tone::Rock,
    );
    p.conifer(q(0.7, 0.8), 0.3, Tone::DarkLeaf, false);
    let pillar = [
        (-0.78, 0.0),
        (-0.62, 0.3),
        (-0.66, 0.7),
        (-0.56, 1.0),
        (-0.68, 1.3),
        (0.5, 1.3),
        (0.42, 1.04),
        (0.5, 0.74),
        (0.4, 0.4),
        (0.58, 0.0),
    ];
    rock(
        p,
        &pillar,
        &[
            (0.16, 0.0),
            (0.06, 0.4),
            (0.2, 0.8),
            (0.1, 1.3),
            (0.5, 1.3),
            (0.42, 1.04),
            (0.5, 0.74),
            (0.4, 0.4),
            (0.58, 0.0),
        ],
        Tone::Rock,
    );
    lines(
        p,
        &[
            &[(-0.42, 1.1), (-0.38, 0.7), (-0.44, 0.44)],
            &[(-0.16, 0.96), (-0.12, 0.5)],
            &[(-0.3, 0.3), (-0.26, 0.08)],
            &[(0.3, 0.96), (0.32, 0.72)],
        ],
        FINE,
        Tone::Ink,
    );
    let wall = |p: &mut Pen, x: f32, w: f32, high: f32| {
        p.shape(&Pen::block(x, -1.3 - high, w, high), Tone::Wall, LINE * 0.7);
        p.area(&Pen::block(x + w * 0.76, -1.29 - high, w * 0.22, high - 0.02), Tone::Rock);
    };
    wall(p, -0.12, 0.28, 0.72);
    p.shape(&arch(0.02, 2.0, 0.34, 0.24), Tone::Roof, LINE * 0.7);
    p.line(&[q(0.02, 2.22), q(0.02, 2.4)], FINE, Tone::Ink);
    wall(p, -0.64, 0.54, 0.4);
    p.shape(&up(&[(-0.72, 1.68), (-0.62, 1.88), (-0.14, 1.88), (-0.04, 1.68)]), Tone::Roof, LINE * 0.7);
    wall(p, 0.1, 0.4, 0.34);
    p.shape(&up(&[(0.04, 1.62), (0.12, 1.8), (0.48, 1.8), (0.6, 1.62)]), Tone::Roof, LINE * 0.7);
    for x in [-0.56, -0.4, -0.24, 0.18, 0.32] {
        p.area(&arch(x, 1.42, 0.08, 0.14), Tone::Ink);
    }
    // The winch on its beam.
    p.line(&up(&[(-0.6, 1.5), (-0.98, 1.5)]), 0.05, Tone::Wood);
    p.line(&up(&[(-0.94, 1.5), (-0.94, 0.72)]), FINE, Tone::Ink);
    p.shape(&up(&[(-1.06, 0.72), (-1.02, 0.52), (-0.86, 0.52), (-0.82, 0.72)]), Tone::Dune, LINE * 0.7);
    for (x, s) in [(-0.9, 0.2), (0.34, 0.18), (1.0, 0.16)] {
        p.tuft(q(x, 0.0), s, Tone::DarkLeaf);
    }
}

// The front of a temple, cut out of the red rock.
fn temple(p: &mut Pen) {
    let edge = [
        (-1.12, 0.0),
        (-1.06, 0.6),
        (-1.14, 1.1),
        (-0.94, 1.6),
        (-0.6, 1.72),
        (-0.1, 1.84),
        (0.5, 1.74),
        (0.92, 1.64),
        (1.1, 1.1),
        (1.02, 0.6),
        (1.14, 0.0),
    ];
    let dark = [(0.74, 0.0), (0.82, 0.8), (0.7, 1.69), (0.92, 1.64), (1.1, 1.1), (1.02, 0.6), (1.14, 0.0)];
    rock(p, &edge, &dark, Tone::Autumn);
    p.shape(&up(&[(-0.78, 0.0), (-0.78, 1.46), (0.76, 1.46), (0.76, 0.0)]), Tone::Roof, FINE);
    p.area(&up(&[(-0.66, 0.1), (-0.66, 0.66), (0.66, 0.66), (0.66, 0.1)]), Tone::DarkEarth);
    p.area(&Pen::block(-0.14, -0.52, 0.28, 0.44), Tone::Ink);
    let column = |p: &mut Pen, x: f32, y: f32, high: f32| {
        p.shape(&Pen::block(x - 0.05, -y - high, 0.1, high), Tone::Skin, FINE);
        p.area(&Pen::block(x + 0.008, -y - high + 0.01, 0.032, high - 0.02), Tone::Earth);
    };
    for x in [-0.6, -0.4, -0.2, 0.2, 0.4, 0.6] {
        column(p, x, 0.08, 0.56);
    }
    p.shape(&Pen::block(-0.74, -0.1, 1.46, 0.1), Tone::Skin, FINE);
    p.shape(&Pen::block(-0.72, -0.72, 1.42, 0.1), Tone::Skin, FINE);
    p.shape(&up(&[(-0.5, 0.72), (0.0, 0.92), (0.48, 0.72)]), Tone::Skin, FINE);
    for (x, s) in [(-0.5, 1.0), (0.48, -1.0)] {
        column(p, x - 0.1, 0.9, 0.3);
        column(p, x + 0.1, 0.9, 0.3);
        p.shape(
            &up(&[(x - s * 0.2, 1.2), (x + s * 0.2, 1.2), (x + s * 0.2, 1.38), (x - s * 0.2, 1.24)]),
            Tone::Skin,
            FINE,
        );
    }
    p.shape(&Pen::block(-0.16, -1.2, 0.32, 0.3), Tone::Skin, FINE);
    p.area(&arch(0.0, 0.93, 0.12, 0.22), Tone::Ink);
    p.shape(&up(&[(-0.22, 1.2), (0.0, 1.42), (0.22, 1.2)]), Tone::Skin, FINE);
    walker(p, q(-0.3, -0.04), 0.24, Tone::Blue);
    lines(
        p,
        &[&[(-0.92, 1.3), (-0.88, 0.9)], &[(-0.9, 0.5), (-0.94, 0.2)], &[(-0.3, 1.66), (0.1, 1.68)]],
        FINE,
        Tone::Roof,
    );
}
