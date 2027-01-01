//! Oil: how it is found, pumped, refined and burnt.

use super::modernwar_props::{Brush, arc};
use super::oil_more as more;
use super::pen::{Art, Pen};
use crate::theme::Tone;
use std::f32::consts::{PI, TAU};

pub fn oil(n: usize) -> Art {
    let mut p = Pen::new(152, n);
    p.part = [0.6, 0.6, 1.0, 0.9, 1.0, 0.7, 0.9, 0.9, 0.6, 0.8, 0.7, 0.6, 0.4, 0.7, 0.8, 0.9][n.min(15)];
    // How wide the outlines are; wide scenes need more.
    let ink = [
        0.058, 0.05, 0.076, 0.07, 0.074, 0.066, 0.072, 0.072, 0.066, 0.06, 0.05, 0.05, 0.05, 0.064, 0.074,
        0.074,
    ][n.min(15)];
    let b = &mut Brush::new(&mut p, ink);
    match n {
        0 => pumpjack(b),
        1 => derrick(b),
        2 => field(b),
        3 => platform(b),
        4 => more::refinery(b),
        5 => more::tanks(b),
        6 => more::pipeline(b),
        7 => more::tanker(b),
        8 => more::tank_truck(b),
        9 => burning_well(b),
        10 => gusher(b),
        11 => more::gas_flare(b),
        12 => more::barrels(b),
        13 => more::petrol_station(b),
        14 => more::spill(b),
        _ => more::exploration(b),
    }
    p.done()
}

/// A pumpjack, the nodding donkey.
fn pumpjack(b: &mut Brush) {
    b.line(&[(1.0, 1.0), (1.0, 0.2)], 1.1, Tone::Ink);
    b.bar(&[(-0.86, 0.5), (-0.98, 1.08)], 0.07, Tone::Iron);
    b.bar(&[(0.34, 0.1), (0.02, 1.2)], 0.09, Tone::Coal);
    b.bar(&[(-0.34, 0.1), (-0.02, 1.2)], 0.09, Tone::Iron);
    b.line(&[(-0.2, 0.55), (0.2, 0.55)], 1.6, Tone::Ink);
    b.bar(&[(-1.08, 1.06), (0.84, 1.44)], 0.15, Tone::Roof);
    b.soft(
        &[
            (0.68, 1.62),
            (0.92, 1.66),
            (1.1, 1.42),
            (1.12, 1.12),
            (1.02, 0.94),
            (0.9, 1.0),
            (0.84, 1.2),
            (0.7, 1.28),
        ],
        Tone::Roof,
    );
    b.disc(0.0, 1.26, 0.11, Tone::Coal);
    b.block(-1.3, 0.1, 0.62, 0.34, Tone::Iron);
    b.soft(
        &[(-0.98, 0.62), (-0.74, 0.66), (-0.5, 0.44), (-0.5, 0.2), (-0.72, 0.14), (-0.92, 0.36)],
        Tone::Gold,
    );
    b.disc(-0.84, 0.5, 0.07, Tone::Coal);
    b.block(0.88, 0.1, 0.24, 0.28, Tone::Iron);
    b.bar(&[(0.78, 0.28), (1.22, 0.28)], 0.06, Tone::Roof);
    b.plate(-1.42, 0.0, 2.8, 0.12, Tone::Rock);
}

/// A tower of timber beside its engine shed.
fn derrick(b: &mut Brush) {
    b.lattice((0.0, 0.0), (1.0, 0.24), 2.3, 5, Tone::Wood);
    b.line(&[(0.0, 2.3), (0.0, 0.3)], 0.9, Tone::Ink);
    b.plate(-0.2, 2.28, 0.4, 0.1, Tone::Wood);
    b.disc(0.0, 2.46, 0.09, Tone::Iron);
    b.block(0.36, 0.0, 0.9, 0.5, Tone::Earth);
    b.shape(&[(0.26, 0.48), (1.36, 0.48), (1.24, 0.76), (0.26, 0.9)], Tone::Roof);
    b.patch(0.56, 0.0, 0.2, 0.34, Tone::Ink);
    b.patch(0.9, 0.2, 0.12, 0.14, Tone::Ink);
    b.chimney(1.1, 0.72, 0.13, 0.4, Tone::Coal, None);
    b.plate(-0.64, -0.06, 2.0, 0.1, Tone::Wood);
    barrel(b, -0.8, -0.06, 0.34, Tone::Coal);
}
/// A standing barrel; `x`, `y` is the middle of its foot, `h` its height.
pub fn barrel(b: &mut Brush, x: f32, y: f32, h: f32, color: Tone) {
    let mut b = b.put(x, y, h);
    b.cylinder(0.0, 0.07, 0.72, 0.9, color);
    for y in [0.33, 0.62] {
        b.line(&arc((0.0, y), 0.36, 0.072, PI, TAU, 10), 0.8, Tone::Ink);
    }
}

/// A field full of wells.
fn field(b: &mut Brush) {
    b.ground(0.0, 0.2, 1.85, 0.6, Tone::Sand);
    for (x, y, h) in [(-1.2, 0.5, 1.15), (-0.45, 0.6, 1.3), (0.4, 0.58, 1.2), (1.2, 0.48, 1.35)] {
        b.lattice((x, y), (0.48, 0.16), h, 2, Tone::Iron);
        b.plate(x - 0.1, y + h, 0.2, 0.08, Tone::Roof);
    }
    b.cylinder(0.02, 0.28, 0.42, 0.32, Tone::Wall);
    b.cylinder(0.46, 0.22, 0.42, 0.32, Tone::Wall);
    pumpjack(&mut b.put(-0.85, -0.12, 0.5));
    pumpjack(&mut b.put(0.95, -0.28, 0.58));
}

/// A platform at sea.
fn platform(b: &mut Brush) {
    for x in [-0.85, -0.3, 0.3, 0.85] {
        b.bar(&[(x, -0.25), (x, 0.7)], 0.13, if x > 0.5 { Tone::Autumn } else { Tone::Gold });
    }
    for x in [-0.85, -0.3, 0.3] {
        b.line(&[(x + 0.07, 0.05), (x + 0.5, 0.6)], 1.0, Tone::Ink);
        b.line(&[(x + 0.07, 0.6), (x + 0.5, 0.05)], 1.0, Tone::Ink);
    }
    b.bar(&[(1.05, 0.85), (1.6, 1.5)], 0.06, Tone::Iron);
    b.fire(1.63, 1.52, 0.42);
    b.lattice((0.1, 0.9), (0.56, 0.2), 1.35, 4, Tone::Roof);
    b.plate(-0.05, 2.24, 0.3, 0.1, Tone::Roof);
    b.bar(&[(-0.5, 0.95), (-0.5, 1.55)], 0.08, Tone::Gold);
    b.bar(&[(-0.5, 1.5), (-1.25, 1.95)], 0.07, Tone::Gold);
    b.line(&[(-1.25, 1.95), (-1.25, 1.3)], 0.8, Tone::Ink);
    b.block(-0.95, 0.88, 0.62, 0.42, Tone::Snow);
    b.windows((-0.9, 0.94), (0.4, 0.34), 3, 2, Tone::Deep);
    b.block(0.5, 0.88, 0.5, 0.34, Tone::Iron);
    b.plate(-1.15, 0.68, 2.3, 0.22, Tone::Roof);
    b.line(&[(-1.1, 0.79), (1.1, 0.79)], 0.7, Tone::Ink);
    b.plate(-1.5, 1.28, 0.62, 0.08, Tone::DarkLeaf);
    b.line(&[(-1.3, 1.28), (-1.0, 0.9)], 1.1, Tone::Ink);
    b.sea(-1.55, 0.02, 3.1, 0.5);
}

/// A well on fire under black smoke.
fn burning_well(b: &mut Brush) {
    b.ground(0.0, 0.0, 1.2, 0.16, Tone::Dune);
    b.puffs(
        &[
            (0.18, 1.5, 0.3),
            (0.5, 1.78, 0.34),
            (0.2, 2.05, 0.34),
            (0.95, 2.1, 0.4),
            (0.6, 2.42, 0.42),
            (1.3, 2.5, 0.32),
        ],
        Tone::Coal,
    );
    b.fire(0.0, 0.3, 1.5);
    b.lattice((0.0, 0.0), (0.84, 0.3), 1.2, 3, Tone::DarkRock);
    // Its broken top.
    b.bar(&[(0.16, 1.2), (0.52, 1.02)], 0.06, Tone::DarkRock);
    b.fire(-0.56, -0.02, 0.5);
    b.fire(0.6, -0.04, 0.6);
    b.spot(0.05, -0.06, 0.5, 0.06, Tone::Ink);
}

/// Oil that shoots out of a new well.
fn gusher(b: &mut Brush) {
    b.spot(0.0, 0.0, 1.15, 0.15, Tone::Ink);
    b.lattice((0.0, 0.0), (1.0, 0.28), 1.6, 4, Tone::Wood);
    let column = [
        (-0.07, 0.1),
        (-0.07, 0.4),
        (-0.08, 1.9),
        (-0.34, 2.2),
        (-0.72, 2.06),
        (-0.92, 1.5),
        (-0.98, 2.1),
        (-0.66, 2.48),
        (-0.3, 2.56),
        (0.0, 2.8),
        (0.3, 2.56),
        (0.66, 2.48),
        (0.98, 2.1),
        (0.92, 1.5),
        (0.72, 2.06),
        (0.34, 2.2),
        (0.08, 1.9),
        (0.07, 0.4),
        (0.07, 0.1),
    ];
    b.soft(&column, Tone::Coal);
    for (x, y) in [(-0.9, 1.2), (-0.62, 1.66), (0.94, 1.14), (0.66, 1.6), (-0.98, 0.8), (0.86, 0.72)] {
        b.soft_flat(&[(x, y + 0.13), (x + 0.06, y - 0.02), (x, y - 0.08), (x - 0.06, y - 0.02)], Tone::Ink);
    }
    b.plate(-0.62, 0.0, 1.24, 0.1, Tone::Wood);
    b.person(-0.86, -0.1, 0.6, Tone::Roof, Tone::Gold);
}
