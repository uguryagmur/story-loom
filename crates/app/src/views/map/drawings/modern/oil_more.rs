//! Oil on its way: refinery, pipes, ships, trucks and where it ends.

use super::modernwar_props::{At, Brush, arc};
use super::oil::barrel;
use crate::theme::Tone;
use std::f32::consts::{PI, TAU};

/// A refinery with columns, pipes and a flare.
pub fn refinery(b: &mut Brush) {
    b.bar(&[(-1.5, 0.1), (-1.5, 1.7)], 0.08, Tone::Iron);
    b.fire(-1.5, 1.72, 0.45);
    b.chimney(1.15, 0.1, 0.3, 1.7, Tone::Snow, Some(Tone::Roof));
    b.smoke(1.15, 1.85, 0.75, Tone::Smoke);
    for (x, w, h) in [(-0.95, 0.3, 1.25), (-0.42, 0.24, 1.75), (0.05, 0.34, 1.45)] {
        b.cylinder(x, 0.1, w, h, Tone::Smoke);
        for t in [0.3, 0.55, 0.8] {
            b.line(&[(x - w * 0.72, t * h + 0.1), (x + w * 0.72, t * h + 0.1)], 1.2, Tone::Ink);
        }
    }
    b.bar(&[(-0.42, 1.95), (-0.42, 2.06), (-0.2, 2.06), (-0.2, 0.3)], 0.045, Tone::Gold);
    b.bar(&[(0.05, 1.63), (0.05, 1.78), (0.38, 1.78), (0.38, 0.3)], 0.045, Tone::Gold);
    for x in [0.5, 0.94] {
        b.line(&[(x, 0.0), (x, 0.4)], 1.4, Tone::Ink);
    }
    b.disc(0.72, 0.5, 0.33, Tone::Wall);
    b.flat(
        &[arc((0.72, 0.5), 0.305, 0.305, -1.3, 1.1, 12), arc((0.72, 0.5), 0.12, 0.3, 1.1, -1.3, 8)].concat(),
        Tone::Rock,
    );
    b.cylinder(1.45, 0.02, 0.62, 0.42, Tone::Wall);
    b.block(-1.35, 0.0, 0.5, 0.36, Tone::Roof);
    b.windows((-1.32, 0.06), (0.34, 0.26), 2, 1, Tone::Gold);
    b.bar(&[(-0.84, 0.2), (1.12, 0.2)], 0.06, Tone::DarkLeaf);
    b.bar(&[(-0.84, 0.06), (1.12, 0.06)], 0.06, Tone::Gold);
}

/// Large tanks with stairs around them.
pub fn tanks(b: &mut Brush) {
    b.ground(0.0, 0.1, 1.6, 0.3, Tone::Dune);
    for (x, y, w, h) in [(-0.05, 0.3, 1.0, 0.85), (-0.85, 0.02, 1.15, 0.8), (0.78, 0.0, 1.25, 0.95)] {
        b.cylinder(x, y, w, h, Tone::Snow);
        let on =
            |t: f32| (x - w * 0.5 * (1.0 - t * 1.3), y + 0.02 + t * h * 0.96 - (t * PI).sin() * w * 0.06);
        let stair: Vec<At> = (0..=8).map(|i| on(i as f32 / 8.0)).collect();
        b.line(&stair, 2.2, Tone::Ink);
        b.line(&stair, 0.9, Tone::Gold);
        let band = arc((x, y + h * 0.84), w / 2.0, w * 0.1, PI, TAU, 10);
        b.line(&band, 1.6, Tone::Roof);
    }
    b.bar(&[(-0.5, -0.12), (0.35, -0.12)], 0.08, Tone::Iron);
    b.disc(-0.08, 0.04, 0.1, Tone::Roof);
    b.line(&[(-0.08, 0.04), (-0.08, -0.08)], 1.2, Tone::Ink);
}

/// A pipeline across the hills.
pub fn pipeline(b: &mut Brush) {
    b.soft(
        &[
            (-1.7, 0.1),
            (-1.2, 0.85),
            (-0.6, 1.1),
            (0.1, 0.9),
            (0.8, 1.25),
            (1.45, 0.8),
            (1.75, 0.1),
            (0.8, -0.4),
            (-0.9, -0.4),
        ],
        Tone::Meadow,
    );
    b.soft_flat(&[(0.85, 1.18), (1.4, 0.76), (1.66, 0.12), (1.0, 0.2), (1.02, 0.7)], Tone::Leaf);
    for (x, y, s) in [(-1.1, 0.56, 0.5), (-0.75, 0.7, 0.45), (1.34, 0.26, 0.55), (0.0, 0.72, 0.4)] {
        b.fir(x, y, s);
    }
    // It gets wider on its way to us.
    let way =
        [(1.0, 1.08, 0.04), (0.45, 0.84, 0.055), (0.92, 0.52, 0.08), (-0.3, 0.42, 0.11), (-1.4, -0.16, 0.16)];
    for (x, y, h) in [(0.62, 0.48, 0.28), (0.12, 0.44, 0.33), (-0.42, 0.34, 0.38), (-0.98, 0.04, 0.42)] {
        b.line(&[(x - 0.09, y - h), (x - 0.09, y)], 1.5, Tone::Ink);
        b.line(&[(x + 0.09, y - h), (x + 0.09, y)], 1.5, Tone::Ink);
        b.line(&[(x - 0.14, y - h * 0.72), (x + 0.14, y - h * 0.72)], 1.2, Tone::Ink);
    }
    for (rim, color) in [(0.055, Tone::Ink), (0.0, Tone::Smoke)] {
        for pair in way.windows(2) {
            let [(x, y, r), (u, v, s)]: [(f32, f32, f32); 2] = [pair[0], pair[1]];
            let long = ((u - x).powi(2) + (v - y).powi(2)).sqrt();
            let (a, c) = ((y - v) / long, (u - x) / long);
            let (r, s) = (r + rim, s + rim);
            b.flat(
                &[
                    (x + a * r, y + c * r),
                    (u + a * s, v + c * s),
                    (u - a * s, v - c * s),
                    (x - a * r, y - c * r),
                ],
                color,
            );
            b.spot(x, y, r, r, color);
        }
    }
    b.turned(-1.4, -0.16, 1.0, 0.49).oval(0.0, 0.0, 0.09, 0.185, Tone::Coal);
    b.turned(-0.72, 0.2, 1.0, 0.49).plate(-0.045, -0.18, 0.09, 0.36, Tone::Iron);
    b.plate(0.33, 0.33, 0.08, 0.28, Tone::Iron);
}

/// An oil tanker at sea.
pub fn tanker(b: &mut Brush) {
    b.line(&[(1.2, 0.5), (1.2, 0.95)], 1.1, Tone::Ink);
    b.chimney(-1.32, 0.9, 0.26, 0.4, Tone::Roof, None);
    b.block(-1.28, 0.4, 0.55, 0.72, Tone::Snow);
    b.windows((-1.24, 0.46), (0.4, 0.42), 3, 2, Tone::Deep);
    b.plate(-1.34, 1.02, 0.72, 0.18, Tone::Snow);
    b.patch(-1.0, 1.06, 0.34, 0.09, Tone::Deep);
    b.bar(&[(-0.62, 0.56), (1.0, 0.56)], 0.06, Tone::Gold);
    for x in [-0.4, 0.0, 0.4, 0.8] {
        b.dome(x, 0.42, 0.15, 0.13, Tone::Smoke);
    }
    for (x, s) in [(0.2, 1.0), (0.2, -1.0)] {
        b.bar(&[(x, 0.5), (x, 0.95)], 0.04, Tone::Iron);
        b.line(&[(x, 0.95), (x + s * 0.3, 0.72)], 1.0, Tone::Ink);
    }
    b.shape(&[(-1.55, 0.44), (1.3, 0.42), (1.62, 0.56), (1.36, -0.24), (-1.42, -0.24)], Tone::Coal);
    b.shape(&[(-1.47, 0.02), (1.445, 0.02), (1.36, -0.24), (-1.42, -0.24)], Tone::Roof);
    b.line(&[(1.32, 0.28), (1.32, 0.14)], 1.6, Tone::Smoke);
    b.sea(-1.75, -0.12, 3.5, 0.42);
}

/// A truck with a tank for petrol.
pub fn tank_truck(b: &mut Brush) {
    b.shape(&[(0.7, 0.36), (1.56, 0.36), (1.56, 0.78), (1.4, 1.2), (0.7, 1.2)], Tone::Roof);
    b.flat(&[(1.32, 0.38), (1.535, 0.38), (1.535, 0.78), (1.385, 1.175), (1.32, 1.175)], Tone::DarkEarth);
    b.shape(&[(0.92, 0.76), (1.46, 0.76), (1.34, 1.08), (0.92, 1.08)], Tone::Ice);
    b.bar(&[(0.62, 0.5), (0.62, 1.42)], 0.06, Tone::Iron);
    b.soft(
        &[
            (-1.5, 0.85),
            (-1.42, 1.15),
            (-1.1, 1.28),
            (0.1, 1.28),
            (0.42, 1.15),
            (0.5, 0.85),
            (0.4, 0.56),
            (0.1, 0.45),
            (-1.1, 0.45),
            (-1.42, 0.56),
        ],
        Tone::Snow,
    );
    b.soft_flat(
        &[(-1.44, 0.72), (-0.5, 0.74), (0.44, 0.72), (0.36, 0.57), (0.1, 0.48), (-1.1, 0.48), (-1.38, 0.57)],
        Tone::Ice,
    );
    b.patch(-1.46, 0.82, 1.93, 0.13, Tone::Roof);
    for x in [-0.95, -0.15] {
        b.line(&[(x, 0.47), (x, 1.26)], 0.8, Tone::Ink);
        b.plate(x + 0.28, 1.27, 0.24, 0.09, Tone::Iron);
    }
    b.bar(&[(-1.5, 0.37), (1.6, 0.37)], 0.09, Tone::Coal);
    for x in [-1.2, -0.68, 0.36, 1.15] {
        b.wheel(x, 0.24, 0.24);
    }
    b.disc(1.55, 0.56, 0.06, Tone::Gold);
}

/// A tall flare that burns what nobody needs.
pub fn gas_flare(b: &mut Brush) {
    b.ground(0.0, 0.0, 0.95, 0.12, Tone::Dune);
    for x in [-0.72, 0.72] {
        b.line(&[(0.0, 1.45), (x, 0.0)], 0.8, Tone::Ink);
    }
    b.lattice((0.0, 0.0), (0.4, 0.26), 1.6, 4, Tone::Roof);
    b.bar(&[(0.0, 0.0), (0.0, 1.8)], 0.09, Tone::Smoke);
    b.plate(-0.26, 1.55, 0.52, 0.08, Tone::Roof);
    b.plate(-0.11, 1.76, 0.22, 0.12, Tone::Iron);
    let flame = [
        (-0.08, 0.0),
        (-0.24, 0.22),
        (-0.1, 0.52),
        (0.14, 0.72),
        (0.3, 1.12),
        (0.44, 0.84),
        (0.72, 0.92),
        (0.5, 0.42),
        (0.22, 0.08),
    ];
    for (s, color) in [(1.1, Tone::Lava), (0.66, Tone::Gold)] {
        let way = flame.map(|(x, y)| (x * s, 1.9 + y * s));
        if s > 1.0 { b.soft(&way, color) } else { b.soft_flat(&way, color) }
    }
    b.bar(&[(0.06, 0.1), (0.5, 0.1), (0.5, 0.18)], 0.06, Tone::Iron);
    b.cylinder(0.56, 0.0, 0.36, 0.36, Tone::Wall);
}

/// Oil barrels, one of them on its side.
pub fn barrels(b: &mut Brush) {
    b.soft(
        &[
            (-0.75, -0.16),
            (-0.2, -0.05),
            (0.5, -0.12),
            (1.25, -0.06),
            (1.3, -0.22),
            (0.4, -0.3),
            (-0.5, -0.28),
        ],
        Tone::Coal,
    );
    barrel(b, 0.05, 0.16, 1.1, Tone::Gold);
    barrel(b, -0.62, 0.0, 1.1, Tone::Roof);
    barrel(b, -0.3, 1.06, 1.05, Tone::Blue);
    let b = &mut b.put(0.85, 0.22, 1.0);
    b.shape(&[(-0.5, 0.36), (0.46, 0.36), (0.46, -0.36), (-0.5, -0.36)], Tone::Iron);
    b.patch(-0.47, -0.335, 0.9, 0.25, Tone::Coal);
    for x in [-0.22, 0.1] {
        b.line(&[(x, 0.36), (x, -0.36)], 0.9, Tone::Ink);
    }
    b.oval(0.46, 0.0, 0.11, 0.36, Tone::Smoke);
    b.spot(0.48, -0.17, 0.045, 0.07, Tone::Ink);
    b.curve(&[(0.48, -0.17), (0.56, -0.28), (0.57, -0.42)], 2.0, Tone::Ink);
}

/// A petrol station with its pumps.
pub fn petrol_station(b: &mut Brush) {
    b.plate(-1.5, -0.08, 3.0, 0.12, Tone::Rock);
    b.block(0.45, 0.04, 0.95, 0.82, Tone::Wall);
    b.patch(0.56, 0.2, 0.34, 0.4, Tone::Deep);
    b.patch(0.98, 0.04, 0.2, 0.56, Tone::Wood);
    for x in [-1.0, 0.12] {
        b.bar(&[(x, 0.04), (x, 1.2)], 0.09, Tone::Smoke);
    }
    b.plate(-1.45, 1.14, 2.95, 0.3, Tone::Snow);
    b.patch(-1.42, 1.2, 2.89, 0.14, Tone::Roof);
    for x in [-0.72, -0.2] {
        b.block(x - 0.17, 0.04, 0.34, 0.68, Tone::Roof);
        b.patch(x - 0.11, 0.46, 0.18, 0.15, Tone::Snow);
        b.curve(&[(x + 0.17, 0.56), (x + 0.3, 0.44), (x + 0.24, 0.16), (x + 0.16, 0.24)], 1.0, Tone::Ink);
    }
    // The sign: a drop.
    b.bar(&[(-1.3, 1.44), (-1.3, 1.6)], 0.07, Tone::Iron);
    b.disc(-1.3, 1.86, 0.28, Tone::Gold);
    b.soft_flat(&[(-1.3, 2.05), (-1.19, 1.84), (-1.22, 1.72), (-1.38, 1.72), (-1.41, 1.84)], Tone::Ink);
}

/// A broken tanker, and its oil on the sea.
pub fn spill(b: &mut Brush) {
    b.ground(0.0, -0.1, 1.75, 0.66, Tone::Sea);
    b.soft_flat(
        &[
            (-0.85, 0.14),
            (0.3, 0.12),
            (1.25, 0.1),
            (1.3, -0.16),
            (0.72, -0.24),
            (0.95, -0.46),
            (0.3, -0.56),
            (-0.1, -0.4),
            (-0.7, -0.5),
            (-1.25, -0.3),
            (-0.8, -0.14),
            (-1.25, 0.02),
        ],
        Tone::Ink,
    );
    for (x, y, w) in [(-0.6, -0.3, 0.35), (0.3, -0.36, 0.4), (0.75, -0.06, 0.3)] {
        b.curve(&[(x - w, y), (x, y + 0.05), (x + w, y - 0.02)], 1.0, Tone::Purple);
        b.curve(
            &[(x - w * 0.6, y - 0.06), (x + w * 0.1, y - 0.02), (x + w * 0.7, y - 0.07)],
            1.0,
            Tone::Deep,
        );
    }
    {
        let b = &mut b.turned(-0.72, 0.08, 1.0, 0.22);
        b.chimney(-0.52, 0.75, 0.2, 0.34, Tone::Roof, None);
        b.block(-0.55, 0.36, 0.42, 0.56, Tone::Snow);
        b.windows((-0.53, 0.44), (0.32, 0.4), 2, 2, Tone::Deep);
        b.shape(
            &[(-0.8, 0.38), (0.52, 0.38), (0.36, 0.2), (0.5, 0.08), (0.34, -0.1), (-0.66, 0.1)],
            Tone::Coal,
        );
        b.shape(&[(-0.74, 0.19), (0.37, 0.16), (0.5, 0.08), (0.34, -0.1), (-0.66, 0.1)], Tone::Roof);
    }
    {
        let b = &mut b.turned(0.62, 0.1, 1.0, -0.2);
        b.line(&[(0.45, 0.4), (0.45, 0.8)], 1.1, Tone::Ink);
        b.dome(0.1, 0.38, 0.14, 0.12, Tone::Smoke);
        b.shape(
            &[
                (-0.42, 0.38),
                (0.6, 0.38),
                (0.88, 0.5),
                (0.7, 0.12),
                (-0.5, -0.08),
                (-0.34, 0.1),
                (-0.52, 0.2),
            ],
            Tone::Coal,
        );
        b.shape(&[(-0.42, 0.16), (0.76, 0.24), (0.7, 0.12), (-0.5, -0.08), (-0.34, 0.1)], Tone::Roof);
    }
    b.curve(&[(-1.5, -0.1), (-1.38, -0.06), (-1.26, -0.12)], 1.0, Tone::Foam);
    b.curve(&[(1.2, -0.3), (1.32, -0.26), (1.46, -0.32)], 1.0, Tone::Foam);
}

/// A camp that looks for oil: a drill on a truck, and huts.
pub fn exploration(b: &mut Brush) {
    b.ground(0.0, 0.0, 1.8, 0.24, Tone::Sand);
    b.block(-1.5, 0.14, 1.0, 0.52, Tone::Snow);
    b.plate(-1.56, 0.64, 1.12, 0.1, Tone::Blue);
    b.patch(-1.36, 0.14, 0.2, 0.38, Tone::Wood);
    b.patch(-1.02, 0.3, 0.2, 0.18, Tone::Deep);
    b.flag(-0.62, 0.72, 0.6, Tone::Lava);
    // The drill.
    b.lattice((0.0, 0.3), (0.46, 0.28), 1.75, 4, Tone::Gold);
    b.line(&[(0.0, 0.34), (0.0, -0.1)], 1.5, Tone::Ink);
    b.plate(-0.16, 2.03, 0.32, 0.1, Tone::Roof);
    b.bar(&[(0.16, 1.25), (0.62, 0.5)], 0.06, Tone::Iron);
    b.shape(&[(0.95, 0.24), (1.56, 0.24), (1.56, 0.6), (1.42, 0.92), (0.95, 0.92)], Tone::Roof);
    b.shape(&[(1.1, 0.58), (1.47, 0.58), (1.36, 0.82), (1.1, 0.82)], Tone::Ice);
    b.block(0.3, 0.32, 0.6, 0.28, Tone::Iron);
    b.bar(&[(-0.2, 0.27), (1.58, 0.27)], 0.09, Tone::Coal);
    for x in [0.34, 0.76, 1.28] {
        b.wheel(x, 0.14, 0.18);
    }
    b.soft_flat(&[(-0.3, -0.1), (0.0, 0.04), (0.3, -0.1), (0.0, -0.13)], Tone::DarkEarth);
    barrel(b, -0.66, -0.14, 0.34, Tone::Roof);
    barrel(b, -0.92, -0.14, 0.34, Tone::Coal);
    b.person(-0.38, -0.14, 0.62, Tone::Blue, Tone::Gold);
}
