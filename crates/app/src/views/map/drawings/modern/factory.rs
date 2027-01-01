//! Industry and power: where things are made, and where the light comes from.

use super::factory_more as more;
use super::modernwar_props::{At, Brush, arc, dark};
use super::pen::{Art, Pen};
use crate::theme::Tone;
use std::f32::consts::{PI, TAU};

pub fn factory(n: usize) -> Art {
    let mut p = Pen::new(153, n);
    p.part = [0.9, 1.0, 1.0, 1.0, 0.8, 0.8, 0.8, 1.0, 0.8, 0.8, 0.9, 0.7, 0.5, 0.8, 0.9, 0.9][n.min(15)];
    // How wide the outlines are; wide scenes need more.
    let ink = [
        0.064, 0.07, 0.066, 0.074, 0.062, 0.074, 0.066, 0.082, 0.066, 0.076, 0.074, 0.054, 0.05, 0.068,
        0.072, 0.07,
    ][n.min(15)];
    let b = &mut Brush::new(&mut p, ink);
    match n {
        0 => brick_factory(b),
        1 => power_station(b),
        2 => nuclear_plant(b),
        3 => dam(b),
        4 => wind_park(b),
        5 => solar_field(b),
        6 => pylons(b),
        7 => more::steelworks(b),
        8 => more::warehouse(b),
        9 => more::sawmill(b),
        10 => more::shipyard(b),
        11 => more::gasometer(b),
        12 => water_tower(b),
        13 => more::brewery(b),
        14 => more::chemical_plant(b),
        _ => more::ruin(b),
    }
    p.done()
}

/// A brick factory with a roof like a saw.
fn brick_factory(b: &mut Brush) {
    for (x, h) in [(-1.05, 1.9), (-0.5, 1.6)] {
        b.chimney(x, 0.3, 0.3, h, Tone::Roof, None);
        b.smoke(x, h + 0.36, 0.85, Tone::DarkRock);
    }
    b.block(-1.5, 0.0, 1.1, 1.15, Tone::Roof);
    b.plate(-1.56, 1.12, 1.22, 0.12, Tone::Wall);
    b.windows((-1.46, 0.5), (0.84, 0.56), 3, 1, Tone::Gold);
    b.patch(-1.22, 0.0, 0.34, 0.4, Tone::Ink);
    for i in 0..3 {
        let x = -0.4 + i as f32 * 0.64;
        b.shape(&[(x, 0.6), (x + 0.64, 0.6), (x + 0.64, 0.72), (x, 1.14)], Tone::DarkRock);
        b.flat(&[(x + 0.06, 0.66), (x + 0.2, 0.66), (x + 0.2, 0.9), (x + 0.06, 0.99)], Tone::Ice);
    }
    b.block(-0.4, 0.0, 1.92, 0.68, Tone::Roof);
    b.windows((-0.34, 0.18), (1.4, 0.38), 5, 1, Tone::Gold);
}

/// A cooling tower; `x`, `y` is the middle of its foot.
fn cooling_tower(b: &mut Brush, x: f32, y: f32, w: f32, h: f32) {
    let half = |t: f32| w * 0.5 * (0.6 + 0.865 * (t - 0.68) * (t - 0.68));
    let side = |s: f32| (0..=10).map(move |i| i as f32 / 10.0).map(move |t| (x + s * half(t), y + t * h));
    let edge: Vec<At> = side(-1.0).chain(side(1.0).rev()).collect();
    b.shape(&edge, Tone::Smoke);
    b.flat(&side(0.94).chain(side(0.4).rev()).collect::<Vec<_>>(), Tone::Rock);
    b.oval(x, y + h, half(1.0), w * 0.07, Tone::DarkRock);
    for i in 0..6 {
        let a = x - half(0.0) + (i as f32 + 0.5) * w * 0.163;
        b.line(&[(a, y + 0.02), (a + w * 0.03, y + h * 0.08)], 0.9, Tone::Ink);
    }
}

/// A coal power station with two cooling towers.
fn power_station(b: &mut Brush) {
    for (x, s) in [(-0.95, 1.0), (0.0, 0.9)] {
        b.puffs(
            &[
                (x, 1.6 * s, 0.2),
                (x + 0.16, 1.84 * s, 0.25),
                (x + 0.44, 2.02 * s, 0.27),
                (x + 0.1, 2.12 * s, 0.2),
            ],
            Tone::Snow,
        );
    }
    cooling_tower(b, -0.95, 0.0, 1.05, 1.5);
    cooling_tower(b, 0.0, 0.05, 0.95, 1.3);
    b.chimney(1.3, 0.0, 0.24, 2.2, Tone::Snow, Some(Tone::Roof));
    b.block(0.45, 0.0, 0.7, 0.95, Tone::Iron);
    b.windows((0.48, 0.5), (0.46, 0.34), 3, 1, Tone::Gold);
    b.block(-0.35, 0.0, 0.85, 0.5, Tone::Wall);
    b.windows((-0.33, 0.12), (0.6, 0.3), 4, 1, Tone::Ink);
    b.shape(&[(1.02, 0.0), (1.85, 0.0), (1.62, 0.24), (1.42, 0.36), (1.2, 0.22)], Tone::Coal);
}

/// A nuclear plant: the dome of its reactor wears the warning.
fn nuclear_plant(b: &mut Brush) {
    b.puffs(&[(-0.95, 1.95, 0.2), (-0.72, 2.18, 0.25), (-0.4, 2.3, 0.2)], Tone::Snow);
    cooling_tower(b, -0.95, 0.0, 1.2, 1.8);
    b.chimney(1.38, 0.0, 0.16, 1.9, Tone::Snow, Some(Tone::Roof));
    b.dome(0.45, 1.0, 0.62, 0.55, Tone::Snow);
    b.block(-0.17, 0.0, 1.24, 1.02, Tone::Wall);
    b.disc(0.36, 0.72, 0.31, Tone::Gold);
    for i in 0..3 {
        let a = PI / 2.0 + PI + i as f32 * TAU / 3.0;
        let mut leaf = arc((0.36, 0.72), 0.25, 0.25, a - 0.5, a + 0.5, 6);
        leaf.extend(arc((0.36, 0.72), 0.085, 0.085, a + 0.5, a - 0.5, 3));
        b.flat(&leaf, Tone::Ink);
    }
    b.spot(0.36, 0.72, 0.05, 0.05, Tone::Ink);
    b.block(1.0, 0.0, 0.66, 0.5, Tone::Iron);
    b.windows((1.03, 0.14), (0.44, 0.26), 3, 1, Tone::Gold);
    b.block(-0.42, 0.0, 0.95, 0.32, Tone::Blue);
    b.patch(0.2, 0.0, 0.18, 0.24, Tone::Ink);
}

/// A dam between two rocks.
fn dam(b: &mut Brush) {
    b.flat(&[(-1.3, 1.1), (-0.7, 1.5), (0.75, 1.5), (1.3, 1.1)], Tone::Sea);
    b.line(&[(-0.7, 1.5), (0.75, 1.5)], 1.0, Tone::Deep);
    b.curve(&[(-0.4, 1.36), (-0.25, 1.39), (-0.1, 1.36)], 0.9, Tone::Foam);
    b.curve(&[(0.25, 1.4), (0.4, 1.43), (0.55, 1.4)], 0.9, Tone::Foam);
    b.shape(&[(-1.2, 1.18), (1.2, 1.18), (0.72, 0.1), (-0.72, 0.1)], Tone::Smoke);
    b.flat(&[(0.66, 1.15), (1.16, 1.15), (0.71, 0.13), (0.4, 0.13)], Tone::Rock);
    for x in [-0.72, 0.72] {
        b.line(&[(x, 1.15), (x * 0.66, 0.15)], 0.8, Tone::DarkRock);
    }
    b.plate(-1.25, 1.14, 2.5, 0.14, Tone::Wall);
    for x in [-0.42, 0.0, 0.42] {
        b.flat(
            &[(x - 0.1, 0.98), (x + 0.1, 0.98), (x * 0.86 + 0.14, 0.02), (x * 0.86 - 0.14, 0.02)],
            Tone::Foam,
        );
        b.flat(
            &[(x + 0.03, 0.98), (x + 0.1, 0.98), (x * 0.86 + 0.14, 0.02), (x * 0.86 + 0.04, 0.02)],
            Tone::Ice,
        );
        b.dome(x, 0.96, 0.13, 0.1, Tone::Coal);
    }
    for (s, x) in [(1.0, -1.28), (-1.0, 1.28)] {
        let (light, side) = if s > 0.0 { (Tone::Rock, Tone::DarkRock) } else { (Tone::DarkRock, Tone::Rock) };
        b.shape(
            &[
                (x - s * 0.5, -0.1),
                (x - s * 0.52, 1.2),
                (x - s * 0.2, 1.75),
                (x + s * 0.12, 1.5),
                (x + s * 0.3, 0.8),
                (x + s * 0.72, -0.1),
            ],
            light,
        );
        b.flat(
            &[
                (x - s * 0.02, 1.2),
                (x + s * 0.1, 1.42),
                (x + s * 0.26, 0.8),
                (x + s * 0.64, -0.06),
                (x + s * 0.12, -0.06),
            ],
            side,
        );
        b.fir(x - s * 0.26, 1.58, 0.42);
    }
    b.ground(0.0, -0.1, 0.95, 0.2, Tone::Sea);
    for (x, r) in
        [(-0.52, 0.11), (-0.36, 0.15), (-0.16, 0.12), (0.02, 0.15), (0.2, 0.12), (0.38, 0.15), (0.54, 0.1)]
    {
        b.spot(x, -0.02, r, r * 0.72, Tone::Foam);
    }
}

/// Three wind turbines on hills.
fn wind_park(b: &mut Brush) {
    b.soft(
        &[(-1.5, -0.1), (-1.0, 0.3), (-0.3, 0.3), (0.3, 0.12), (1.0, 0.36), (1.6, -0.1), (0.0, -0.18)],
        Tone::Meadow,
    );
    b.soft_flat(&[(0.75, 0.24), (1.02, 0.3), (1.5, -0.08), (0.9, -0.08)], Tone::Leaf);
    for (x, y, s, turn) in [(-0.95, 0.24, 0.72, 0.5), (1.0, 0.26, 0.82, 1.3), (0.05, 0.05, 1.15, 0.15)] {
        let b = &mut b.put(x, y, s);
        b.shape(&[(-0.08, 0.0), (0.08, 0.0), (0.04, 1.5), (-0.04, 1.5)], Tone::Snow);
        for i in 0..3 {
            let b = &mut b.turned(0.0, 1.52, 1.0, turn + i as f32 * TAU / 3.0);
            b.shape(&[(-0.03, 0.05), (-0.12, 0.26), (-0.02, 0.95), (0.04, 0.05)], Tone::Snow);
        }
        b.disc(0.0, 1.52, 0.08, Tone::Roof);
    }
}

/// Solar panels in the sun.
fn solar_field(b: &mut Brush) {
    b.disc(0.95, 1.52, 0.25, Tone::Gold);
    for i in 0..10 {
        let a = i as f32 * TAU / 10.0;
        b.line(
            &[(0.95 + a.cos() * 0.35, 1.52 + a.sin() * 0.35), (0.95 + a.cos() * 0.5, 1.52 + a.sin() * 0.5)],
            1.3,
            Tone::Gold,
        );
    }
    b.ground(0.0, 0.35, 1.75, 0.5, Tone::Meadow);
    for (x, y, s) in [(-0.65, 0.66, 0.62), (0.45, 0.62, 0.62), (-0.85, 0.1, 0.84), (0.68, 0.06, 0.84)] {
        let b = &mut b.put(x, y, s);
        for x in [-0.55, 0.55] {
            b.line(&[(x, -0.14), (x, 0.2)], 1.8, Tone::Ink);
        }
        let on = |u: f32, v: f32| (-0.9 + u * 1.6 + v * 0.22, 0.02 + v * 0.62);
        b.shape(&[on(0.0, 0.0), on(1.0, 0.0), on(1.0, 1.0), on(0.0, 1.0)], Tone::Blue);
        b.flat(&[on(0.05, 0.56), on(0.45, 0.56), on(0.36, 0.95), on(0.05, 0.95)], Tone::Deep);
        for u in [0.25, 0.5, 0.75] {
            b.line(&[on(u, 0.0), on(u, 1.0)], 0.7, Tone::Ice);
        }
        b.line(&[on(0.0, 0.5), on(1.0, 0.5)], 0.7, Tone::Ice);
    }
}

/// Pylons with their wires.
fn pylons(b: &mut Brush) {
    b.ground(0.0, 0.1, 1.6, 0.26, Tone::Meadow);
    let masts = [(-0.85, 0.0, 1.0), (0.45, 0.16, 0.7), (1.25, 0.26, 0.45)];
    for pair in masts.windows(2) {
        for (arm, high) in [(0.62, 1.42), (0.46, 1.86)] {
            for s in [-1.0, 1.0] {
                let end = |(x, y, size): (f32, f32, f32)| (x + s * arm * size, y + high * size);
                let (from, to) = (end(pair[0]), end(pair[1]));
                let deep = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0 - 0.16);
                b.curve(&[from, deep, to], 0.7, Tone::Ink);
            }
        }
    }
    for (x, y, s) in masts {
        let b = &mut b.put(x, y, s);
        b.lattice((0.0, 0.0), (0.66, 0.14), 2.1, 5, Tone::Iron);
        for (arm, high) in [(0.66, 1.5), (0.5, 1.94)] {
            b.shape(&[(-arm, high), (0.0, high - 0.06), (arm, high), (0.0, high + 0.12)], Tone::Iron);
            for s in [-1.0, 1.0] {
                b.bar(&[(s * (arm - 0.04), high - 0.02), (s * (arm - 0.04), high - 0.12)], 0.03, Tone::Roof);
            }
        }
        b.shape(&[(-0.1, 2.08), (0.1, 2.08), (0.0, 2.3)], Tone::Iron);
    }
}

/// A water tower on high legs.
fn water_tower(b: &mut Brush) {
    b.ground(0.0, 0.0, 0.95, 0.12, Tone::Meadow);
    b.bar(&[(0.0, 0.0), (0.0, 1.2)], 0.14, Tone::Iron);
    for (x, y) in [(0.66, 0.5), (0.56, 1.0)] {
        b.line(&[(-x, y), (x, y)], 1.3, Tone::Ink);
    }
    b.line(&[(-0.66, 0.5), (0.52, 1.0)], 0.8, Tone::Ink);
    b.line(&[(0.66, 0.5), (-0.52, 1.0)], 0.8, Tone::Ink);
    for s in [-1.0, 1.0] {
        let color = if s > 0.0 { dark(Tone::Iron) } else { Tone::Iron };
        b.bar(&[(s * 0.74, 0.0), (s * 0.5, 1.3)], 0.09, color);
    }
    b.soft(&[(-0.7, 1.35), (-0.45, 1.12), (0.0, 1.05), (0.45, 1.12), (0.7, 1.35), (0.0, 1.5)], Tone::Roof);
    b.block(-0.72, 1.32, 1.44, 0.7, Tone::Snow);
    b.patch(-0.695, 1.52, 1.39, 0.2, Tone::Deep);
    b.bar(&[(-0.84, 1.34), (0.84, 1.34)], 0.05, Tone::Iron);
    b.shape(&[(-0.84, 2.0), (0.84, 2.0), (0.0, 2.46)], Tone::Roof);
    b.flat(&[(0.38, 2.03), (0.74, 2.03), (0.06, 2.4)], Tone::DarkEarth);
    b.disc(0.0, 2.5, 0.07, Tone::Gold);
}
