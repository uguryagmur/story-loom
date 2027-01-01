//! What stands in a city of today.

use super::building_more as more;
use super::modernwar_props::{At, Brush, arc};
use super::pen::{Art, Pen};
use crate::theme::Tone;
use std::f32::consts::{PI, TAU};

pub fn building(n: usize) -> Art {
    let mut p = Pen::new(154, n);
    p.part = [0.6, 1.0, 0.8, 0.8, 0.7, 0.7, 0.9, 1.0, 1.0, 0.8, 0.7, 0.8, 0.9, 0.7, 0.8, 0.6][n.min(15)];
    // How wide the outlines are; wide scenes need more.
    let ink = [
        0.044, 0.064, 0.064, 0.064, 0.07, 0.054, 0.07, 0.07, 0.068, 0.062, 0.082, 0.066, 0.072, 0.064, 0.078,
        0.05,
    ][n.min(15)];
    let b = &mut Brush::new(&mut p, ink);
    match n {
        0 => skyscraper(b),
        1 => skyline(b),
        2 => apartments(b),
        3 => hospital(b),
        4 => school(b),
        5 => police(b),
        6 => railway_station(b),
        7 => more::airport(b),
        8 => more::stadium(b),
        9 => more::museum(b),
        10 => more::hotel(b),
        11 => more::supermarket(b),
        12 => more::prison(b),
        13 => more::observatory(b),
        14 => more::suburb(b),
        _ => more::radio_tower(b),
    }
    p.done()
}

/// A skyscraper of the twenties, in steps up to its needle.
fn skyscraper(b: &mut Brush) {
    b.bar(&[(0.0, 3.3), (0.0, 3.75)], 0.03, Tone::Iron);
    b.shape(&[(-0.14, 3.0), (0.14, 3.0), (0.0, 3.42)], Tone::DarkRock);
    for (y, w, h) in [(2.72, 0.44, 0.3), (1.15, 0.76, 1.58), (0.5, 1.1, 1.0), (0.0, 1.46, 0.62)] {
        b.block(-w / 2.0, y, w, h, Tone::Wall);
    }
    for (x, low, top) in [
        (-0.24, 1.25, 2.6),
        (-0.06, 1.25, 2.6),
        (0.12, 1.25, 2.6),
        (0.27, 1.25, 2.6),
        (-0.46, 0.72, 1.4),
        (0.44, 0.72, 1.4),
    ] {
        b.patch(x - 0.045, low, 0.09, top - low, Tone::Deep);
        for i in 1..8 {
            let y = low + (top - low) * i as f32 / 8.0;
            b.line(&[(x - 0.05, y), (x + 0.05, y)], 0.7, Tone::Wall);
        }
    }
    b.windows((-0.68, 0.1), (0.5, 0.42), 3, 1, Tone::Deep);
    b.windows((0.2, 0.1), (0.5, 0.42), 3, 1, Tone::Deep);
    b.patch(-0.07, 2.78, 0.14, 0.16, Tone::Gold);
    b.dome(0.0, 0.0, 0.17, 0.44, Tone::Ink);
    b.plate(-0.28, 0.44, 0.56, 0.07, Tone::Gold);
}

/// The towers of a large city beside each other.
fn skyline(b: &mut Brush) {
    b.block(-0.95, 0.0, 0.42, 1.55, Tone::Smoke);
    b.block(0.78, 0.0, 0.44, 1.5, Tone::Iron);
    b.windows((-0.92, 0.75), (0.3, 0.76), 2, 4, Tone::Deep);
    b.windows((0.8, 0.7), (0.32, 0.74), 2, 4, Tone::Gold);
    // One with a sloping roof, one with a needle, one of glass.
    b.shape(&[(-0.52, 0.0), (-0.04, 0.0), (-0.04, 1.62), (-0.52, 1.95)], Tone::Blue);
    b.flat(&[(-0.17, 0.0), (-0.065, 0.0), (-0.065, 1.61), (-0.17, 1.68)], Tone::Coal);
    for i in 0..6 {
        let y = 0.55 + i as f32 * 0.19;
        b.line(&[(-0.47, y), (-0.19, y)], 1.1, Tone::Ice);
    }
    b.line(&[(0.34, 2.2), (0.34, 2.75)], 1.2, Tone::Ink);
    b.shape(&[(0.16, 2.0), (0.52, 2.0), (0.34, 2.45)], Tone::Roof);
    b.block(0.08, 0.0, 0.52, 2.02, Tone::Wall);
    b.windows((0.1, 0.5), (0.38, 1.45), 3, 7, Tone::Ink);
    b.block(-1.42, 0.0, 0.5, 0.95, Tone::Roof);
    b.windows((-1.4, 0.14), (0.38, 0.76), 3, 4, Tone::Gold);
    let mut egg = arc((-0.55, 0.72), 0.23, 0.4, 0.0, PI, 14);
    egg.extend([(-0.75, 0.0), (-0.35, 0.0)]);
    b.shape(&egg, Tone::Ice);
    for y in [0.24, 0.44, 0.64, 0.84] {
        b.line(&[(-0.77, y), (-0.33, y)], 0.8, Tone::Ink);
    }
    b.block(-0.24, 0.0, 0.44, 0.68, Tone::Sand);
    b.windows((-0.22, 0.1), (0.32, 0.52), 2, 3, Tone::Ink);
    b.block(1.06, 0.0, 0.42, 1.05, Tone::Wall);
    b.windows((1.08, 0.14), (0.3, 0.84), 2, 4, Tone::Deep);
    b.block(0.5, 0.0, 0.5, 0.74, Tone::Roof);
    b.windows((0.52, 0.12), (0.36, 0.56), 2, 3, Tone::Gold);
    b.plate(-1.5, -0.08, 3.06, 0.1, Tone::Rock);
}

/// Blocks of flats with balconies.
fn apartments(b: &mut Brush) {
    b.ground(0.0, 0.0, 1.5, 0.16, Tone::Meadow);
    b.block(0.1, 0.1, 1.1, 1.95, Tone::Smoke);
    b.windows((0.5, 0.75), (0.42, 1.24), 2, 5, Tone::Deep);
    b.line(&[(0.5, 2.05), (0.5, 2.32)], 1.0, Tone::Ink);
    for (y, w) in [(2.18, 0.16), (2.25, 0.12), (2.32, 0.08)] {
        b.line(&[(0.5 - w, y + 0.03), (0.5 + w, y - 0.03)], 0.8, Tone::Ink);
    }
    b.block(-1.2, 0.0, 1.5, 1.62, Tone::Sand);
    b.plate(-1.26, 1.6, 1.62, 0.1, Tone::Roof);
    for row in 0..4 {
        let y = 0.1 + row as f32 * 0.38;
        if row > 0 {
            b.patch(-0.5, y + 0.02, 0.13, 0.2, Tone::Deep);
        }
        for (i, x) in [-1.1, -0.26].into_iter().enumerate() {
            b.patch(x + 0.03, y, 0.36, 0.28, if (row + i) % 3 == 1 { Tone::Gold } else { Tone::Ink });
            b.plate(
                x - 0.01,
                y - 0.02,
                0.44,
                0.13,
                if (row + i) % 2 == 0 { Tone::Autumn } else { Tone::Wall },
            );
        }
    }
    b.patch(-0.54, 0.0, 0.2, 0.34, Tone::Wood);
    b.block(0.52, 0.0, 0.85, 0.6, Tone::Wall);
    b.plate(0.46, 0.58, 0.97, 0.09, Tone::Roof);
    b.windows((0.55, 0.24), (0.6, 0.28), 3, 1, Tone::Deep);
    b.tree(-1.35, -0.08, 0.72);
    b.tree(0.48, -0.1, 0.55);
    b.car(1.05, -0.12, 0.6, Tone::Blue);
}

/// A heart that fills about `size`.
fn heart(b: &mut Brush, x: f32, y: f32, size: f32, color: Tone) {
    let half = |s: f32| (0..=24).map(move |i| i as f32 / 24.0 * PI).map(move |a| (s * a.sin().powi(3), a));
    let high =
        |a: f32| (13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos()) / 16.0;
    let edge: Vec<At> = half(1.0)
        .chain(half(-1.0).rev())
        .map(|(u, a)| (x + u * size / 2.0, y + high(a) * size / 2.0))
        .collect();
    b.flat(&edge, color);
}

/// A hospital with a heart above its door, and an ambulance.
fn hospital(b: &mut Brush) {
    for (x, w) in [(-1.5, 1.0), (0.5, 1.0)] {
        b.block(x, 0.0, w, 1.1, Tone::Wall);
        b.plate(x - 0.05, 1.08, w + 0.1, 0.1, Tone::Deep);
        b.windows((x + 0.05, 0.16), (w * 0.74, 0.88), 3, 3, Tone::Deep);
    }
    b.block(-0.55, 0.0, 1.1, 1.62, Tone::Snow);
    b.plate(-0.62, 1.6, 1.24, 0.1, Tone::Deep);
    heart(b, 0.0, 1.14, 0.72, Tone::Lava);
    b.patch(-0.28, 0.0, 0.56, 0.44, Tone::Deep);
    b.line(&[(0.0, 0.0), (0.0, 0.44)], 1.0, Tone::Ink);
    b.plate(-0.46, 0.44, 0.92, 0.1, Tone::Roof);
    let b = &mut b.put(1.02, -0.16, 0.95);
    b.shape(&[(-0.56, 0.1), (0.56, 0.1), (0.56, 0.32), (0.4, 0.4), (0.26, 0.66), (-0.56, 0.66)], Tone::Snow);
    b.patch(-0.535, 0.2, 1.07, 0.08, Tone::Lava);
    b.flat(&[(0.06, 0.38), (0.34, 0.38), (0.22, 0.6), (0.06, 0.6)], Tone::Deep);
    heart(b, -0.26, 0.47, 0.24, Tone::Lava);
    b.plate(0.0, 0.66, 0.18, 0.09, Tone::Blue);
    b.wheel(-0.3, 0.1, 0.12);
    b.wheel(0.32, 0.1, 0.12);
}

/// A clock without numbers.
fn clock(b: &mut Brush, x: f32, y: f32, r: f32) {
    b.disc(x, y, r, Tone::Snow);
    b.line(&[(x, y + r * 0.68), (x, y), (x + r * 0.5, y - r * 0.2)], 1.0, Tone::Ink);
}

/// A school with its bell, and children before it.
fn school(b: &mut Brush) {
    b.ground(0.0, -0.06, 1.65, 0.2, Tone::Meadow);
    b.block(-1.4, 0.0, 2.8, 0.82, Tone::Roof);
    b.shape(&[(-1.52, 0.8), (1.52, 0.8), (1.3, 1.16), (-1.3, 1.16)], Tone::DarkRock);
    b.windows((-1.34, 0.26), (0.92, 0.42), 3, 1, Tone::Snow);
    b.windows((0.42, 0.26), (0.92, 0.42), 3, 1, Tone::Snow);
    // The bell in its little tower.
    for x in [-0.2, 0.2] {
        b.bar(&[(x, 1.4), (x, 1.9)], 0.05, Tone::Wall);
    }
    b.shape(
        &[(-0.14, 1.52), (0.14, 1.52), (0.08, 1.64), (0.05, 1.78), (-0.05, 1.78), (-0.08, 1.64)],
        Tone::Gold,
    );
    b.shape(&[(-0.34, 1.86), (0.34, 1.86), (0.0, 2.2)], Tone::DarkRock);
    b.block(-0.42, 0.0, 0.84, 1.2, Tone::Roof);
    b.shape(&[(-0.54, 1.18), (0.54, 1.18), (0.0, 1.56)], Tone::Wall);
    clock(b, 0.0, 0.92, 0.19);
    b.dome(0.0, 0.0, 0.2, 0.56, Tone::Wood);
    b.flag(1.38, 0.0, 1.75, Tone::Blue);
    b.person(-1.05, -0.2, 0.68, Tone::Gold, Tone::Wood);
    b.person(-0.66, -0.18, 0.62, Tone::Blue, Tone::Ink);
    b.person(0.78, -0.2, 0.68, Tone::Leaf, Tone::Autumn);
}

/// A police station with its badge, and a car.
fn police(b: &mut Brush) {
    b.block(-1.25, 0.0, 2.5, 1.2, Tone::Smoke);
    b.plate(-1.34, 1.18, 2.68, 0.14, Tone::Blue);
    b.windows((-1.2, 0.3), (0.72, 0.66), 2, 1, Tone::Deep);
    b.windows((0.5, 0.3), (0.72, 0.66), 2, 1, Tone::Deep);
    b.block(-0.46, 0.0, 0.92, 1.55, Tone::Wall);
    b.plate(-0.54, 1.5, 1.08, 0.12, Tone::Blue);
    // The badge: a shield with a star.
    b.shape(&[(0.0, 1.44), (0.3, 1.36), (0.28, 0.98), (0.0, 0.76), (-0.28, 0.98), (-0.3, 1.36)], Tone::Blue);
    let star: Vec<At> = (0..10)
        .map(|i| (PI / 2.0 + i as f32 * TAU / 10.0, if i % 2 == 0 { 0.21 } else { 0.09 }))
        .map(|(a, r)| (a.cos() * r, 1.13 + a.sin() * r))
        .collect();
    b.flat(&star, Tone::Gold);
    b.patch(-0.2, 0.0, 0.4, 0.58, Tone::Wood);
    b.line(&[(0.0, 0.0), (0.0, 0.58)], 0.9, Tone::Ink);
    for x in [-0.34, 0.34] {
        b.line(&[(x, 0.4), (x, 0.52)], 1.0, Tone::Ink);
        b.disc(x, 0.62, 0.09, Tone::Deep);
    }
    b.plate(-0.16, 1.62, 0.32, 0.16, Tone::Lava);
    b.patch(0.0, 1.645, 0.135, 0.11, Tone::Blue);
    let b = &mut b.put(0.85, -0.2, 1.15);
    b.car(0.0, 0.0, 1.0, Tone::Snow);
    b.patch(-0.14, 0.12, 0.32, 0.18, Tone::Blue);
    b.plate(-0.12, 0.5, 0.2, 0.08, Tone::Blue);
}

/// A railway station: a hall of glass and a train that leaves it.
fn railway_station(b: &mut Brush) {
    b.shape(&arc((0.0, 0.5), 1.05, 1.1, 0.0, PI, 24), Tone::Ice);
    for x in [-0.63, -0.21, 0.21, 0.63] {
        let top = 0.5 + 1.1 * (1.0 - (x / 1.05_f32).powi(2)).sqrt();
        b.line(&[(x, 0.4), (x, top)], 0.9, Tone::Ink);
    }
    b.line(&arc((0.0, 0.5), 0.7, 0.72, 0.0, PI, 18), 0.9, Tone::Ink);
    b.line(&arc((0.0, 0.5), 1.05, 1.1, 0.0, PI, 24), 2.4, Tone::DarkLeaf);
    b.patch(-1.0, 0.0, 2.0, 0.5, Tone::Coal);
    for s in [-1.0, 1.0] {
        b.block(s * 1.3 - 0.3, 0.0, 0.6, 1.3, Tone::Sand);
        b.shape(&[(s * 1.3 - 0.38, 1.28), (s * 1.3 + 0.38, 1.28), (s * 1.3, 1.72)], Tone::Roof);
        b.dome(s * 1.3, 0.16, 0.13, 0.34, Tone::Deep);
        b.patch(s * 1.3 - 0.13, 0.84, 0.26, 0.22, Tone::Deep);
    }
    clock(b, 0.0, 1.16, 0.27);
    // The train comes towards us.
    b.flat(&[(-0.24, 0.0), (0.24, 0.0), (0.5, -0.5), (-0.5, -0.5)], Tone::Rock);
    for s in [-1.0, 1.0] {
        b.line(&[(s * 0.17, 0.0), (s * 0.36, -0.5)], 1.1, Tone::Ink);
    }
    for (y, w) in [(-0.44, 0.48), (-0.32, 0.42)] {
        b.line(&[(-w, y), (w, y)], 1.3, Tone::Wood);
    }
    b.soft(
        &[
            (-0.4, -0.16),
            (-0.42, 0.36),
            (-0.28, 0.66),
            (0.0, 0.74),
            (0.28, 0.66),
            (0.42, 0.36),
            (0.4, -0.16),
            (0.0, -0.22),
        ],
        Tone::Roof,
    );
    b.shape(&[(-0.3, 0.3), (0.3, 0.3), (0.22, 0.56), (-0.22, 0.56)], Tone::Ice);
    b.patch(-0.37, 0.12, 0.74, 0.08, Tone::Gold);
    for x in [-0.25, 0.25] {
        b.disc(x, -0.02, 0.07, Tone::Gold);
    }
}
