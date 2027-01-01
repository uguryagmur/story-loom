//! Harbours of today, and the trade on the quay.

use super::harbour_props::{barrel, boat, crate_box, quay, windows};
use super::monster_props::Hand;
use super::pen::Pen;
use crate::theme::Tone;
use std::f32::consts::TAU;

// A buoy in the waves.
pub fn buoy(p: &mut Pen) {
    p.part = 0.4;
    let h = &mut Hand::new(p, 0.057);
    h.pole(Tone::Iron, 0.05, &[(-0.44, -0.3), (-0.06, -1.5)]);
    h.pole(Tone::Iron, 0.05, &[(0.52, -0.3), (0.3, -1.5)]);
    h.pole(Tone::Iron, 0.04, &[(-0.3, -0.72), (0.44, -0.72)]);
    h.pole(Tone::Iron, 0.04, &[(-0.18, -1.1), (0.38, -1.1)]);
    h.ink(&[(-0.3, -0.72), (0.38, -1.1)]);
    h.ink(&[(0.44, -0.72), (-0.18, -1.1)]);
    h.block(Tone::Roof, -0.2, -1.6, 0.64, 0.14);
    h.block(Tone::Gold, -0.04, -1.9, 0.32, 0.3);
    let cap = h.soft(&[(-0.1, -1.88), (0.02, -2.08), (0.12, -2.12), (0.22, -2.08), (0.34, -1.88)]);
    h.whole(Tone::Roof, &[cap]);
    for (a, b) in [
        ((-0.26, -1.84), (-0.6, -1.98)),
        ((-0.26, -1.68), (-0.62, -1.62)),
        ((0.5, -1.84), (0.84, -1.98)),
        ((0.5, -1.68), (0.86, -1.62)),
    ] {
        h.stroke(Tone::Gold, 1.1, &[a, b]);
    }
    let body = h.soft(&[
        (-0.84, -0.42),
        (0.0, -0.48),
        (0.86, -0.42),
        (0.9, -0.2),
        (0.72, 0.3),
        (0.0, 0.44),
        (-0.7, 0.3),
        (-0.88, -0.2),
    ]);
    h.whole(Tone::Lava, &[body]);
    h.patch(Tone::Roof, &[(0.5, -0.4), (0.84, -0.4), (0.86, -0.2), (0.7, 0.3), (0.3, 0.36), (0.5, 0.0)]);
    h.cut(Tone::Snow, &[(-0.85, -0.22), (0.87, -0.22), (0.84, 0.0), (-0.82, 0.0)]);
    h.cut(Tone::Ice, &[(0.52, -0.22), (0.87, -0.22), (0.84, 0.0), (0.5, 0.0)]);
    h.pool(0.0, 0.16, 1.35, 0.4);
}

// A grey ship of war at its pier.
pub fn naval_base(p: &mut Pen) {
    let h = &mut Hand::new(p, 0.083);
    // The tower on land, and a bunker for the boats.
    h.block(Tone::Wall, 1.42, -1.5, 0.3, 1.5);
    h.slab(Tone::Rock, 1.6, -1.48, 0.1, 1.48);
    h.plate(Tone::Deep, &[(1.28, -1.84), (1.86, -1.84), (1.78, -1.5), (1.36, -1.5)]);
    h.block(Tone::Coal, 1.24, -1.94, 0.66, 0.11);
    quay(h, 1.12, 0.0, 0.9, 0.26);
    // Masts and bridge of the ship.
    h.pole(Tone::Coal, 0.035, &[(-0.3, -0.9), (-0.3, -1.9)]);
    h.pole(Tone::Coal, 0.03, &[(-0.52, -1.6), (-0.08, -1.6)]);
    h.pole(Tone::Coal, 0.03, &[(-0.44, -1.36), (-0.16, -1.36)]);
    let dish = h.soft(&[(-0.04, -1.3), (0.02, -1.56), (0.16, -1.64), (0.14, -1.4)]);
    h.whole(Tone::Rock, &[dish]);
    h.pole(Tone::Coal, 0.03, &[(0.06, -1.0), (0.06, -1.42)]);
    h.plate(Tone::Rock, &[(-0.98, -0.5), (-0.9, -0.84), (0.66, -0.84), (0.72, -0.5)]);
    h.plate(Tone::Rock, &[(-0.74, -0.84), (-0.62, -1.18), (0.2, -1.18), (0.2, -0.84)]);
    h.cut(Tone::DarkRock, &[(0.0, -0.86), (0.0, -1.16), (0.17, -1.16), (0.17, -0.86)]);
    windows(h, -0.52, -1.04, (0.16, 0.0), (4, 1), (0.1, 0.09));
    h.plate(Tone::DarkRock, &[(0.32, -0.84), (0.36, -1.14), (0.58, -1.14), (0.62, -0.84)]);
    h.slab(Tone::Coal, 0.36, -1.14, 0.22, 0.09);
    for (x, s) in [(-1.3, 1.0), (0.94, -1.0)] {
        h.pole(Tone::Coal, 0.045, &[(x, -0.64), (x - s * 0.42, -0.74)]);
        h.plate(Tone::DarkRock, &[(x - 0.2, -0.48), (x - 0.14, -0.74), (x + 0.14, -0.74), (x + 0.2, -0.48)]);
    }
    h.plate(Tone::Iron, &[(-2.06, -0.62), (-1.5, -0.48), (1.2, -0.48), (1.1, 0.24), (-1.62, 0.24)]);
    h.cut(Tone::Roof, &[(-1.68, 0.1), (1.11, 0.1), (1.08, 0.22), (-1.62, 0.22)]);
    h.ink(&[(-1.9, -0.36), (1.16, -0.3)]);
    h.pool(0.05, 0.14, 2.25, 0.42);
    h.stroke(Tone::Ink, 1.0, &[(1.0, -0.4), (1.14, -0.2), (1.3, -0.08)]);
}

// A marina full of yachts.
pub fn marina(p: &mut Pen) {
    let h = &mut Hand::new(p, 0.074);
    h.pool(0.0, -0.1, 2.0, 0.9);
    for (x, high) in [(-1.3, 1.5), (-0.45, 1.75), (0.45, 1.6), (1.28, 1.8)] {
        yacht(h, x, -0.06, 0.66, high, Tone::Snow);
    }
    h.plate(Tone::Earth, &[(-1.8, 0.12), (1.8, 0.12), (1.92, 0.3), (-1.92, 0.3)]);
    h.slab(Tone::DarkEarth, -1.9, 0.24, 3.8, 0.05);
    for i in 0..13 {
        let x = -1.62 + i as f32 * 0.27;
        h.ink(&[(x, 0.13), (x * 1.04, 0.29)]);
    }
    for x in [-1.72, -0.86, 0.0, 0.86, 1.72] {
        h.block(Tone::Wood, x - 0.05, -0.1, 0.1, 0.32);
    }
    // A motor boat in front.
    h.plate(Tone::Deep, &[(-0.5, 0.36), (-0.3, 0.16), (0.16, 0.16), (0.26, 0.36)]);
    h.plate(Tone::Snow, &[(-1.06, 0.3), (-0.4, 0.36), (0.66, 0.34), (0.58, 0.62), (-0.66, 0.62)]);
    h.stroke(Tone::Lava, 1.4, &[(-0.84, 0.46), (0.58, 0.48)]);
}

/// A yacht with its sail tied to the boom.
fn yacht(h: &mut Hand, x: f32, y: f32, s: f32, high: f32, color: Tone) {
    h.pole(Tone::Rock, 0.015, &[(x, y - 0.2), (x, y - high)]);
    h.stroke(Tone::Ink, 0.5, &[(x, y - high), (x - 0.5 * s, y - 0.3 * s)]);
    h.stroke(Tone::Ink, 0.5, &[(x, y - high), (x + 0.52 * s, y - 0.3 * s)]);
    h.beast(Tone::Blue, &[&[(x + 0.05, y - 0.62 * s, 0.07), (x + 0.5 * s, y - 0.6 * s, 0.045)]], &[]);
    h.plate(
        color,
        &[
            (x - 0.3 * s, y - 0.24 * s),
            (x - 0.18 * s, y - 0.44 * s),
            (x + 0.24 * s, y - 0.44 * s),
            (x + 0.34 * s, y - 0.24 * s),
        ],
    );
    h.plate(
        color,
        &[
            (x - 0.66 * s, y - 0.3 * s),
            (x + 0.58 * s, y - 0.26 * s),
            (x + 0.46 * s, y + 0.1 * s),
            (x - 0.4 * s, y + 0.1 * s),
        ],
    );
    h.stroke(Tone::Blue, 1.2, &[(x - 0.54 * s, y - 0.12 * s), (x + 0.5 * s, y - 0.1 * s)]);
}

// The fish market on the quay.
pub fn market_quay(p: &mut Pen) {
    let h = &mut Hand::new(p, 0.072);
    for (x, stripe) in [(-1.1, Tone::Roof), (0.02, Tone::Deep), (1.14, Tone::DarkLeaf)] {
        for k in [-0.42, 0.42] {
            h.pole(Tone::Wood, 0.04, &[(x + k, -0.04), (x + k, -1.0)]);
        }
        h.slab(Tone::Soft, x - 0.4, -0.96, 0.8, 0.6);
        // Someone stands behind the table.
        h.beast(Tone::Wall, &[&[(x, -0.4, 0.16), (x, -0.62, 0.13)]], &[]);
        h.disc(Tone::Skin, x, -0.8, 0.095, 0.1);
        h.block(Tone::Earth, x - 0.5, -0.44, 1.0, 0.4);
        h.slab(Tone::DarkEarth, x + 0.3, -0.42, 0.18, 0.36);
        h.plate(Tone::Snow, &[(x - 0.5, -1.36), (x + 0.5, -1.36), (x + 0.58, -0.98), (x - 0.58, -0.98)]);
        for k in [-2.0, 0.0, 2.0] {
            let on = |k: f32, s: f32| x + k * s / 5.0;
            h.cut(
                stripe,
                &[
                    (on(k - 0.5, 0.5), -1.34),
                    (on(k + 0.5, 0.5), -1.34),
                    (on(k + 0.5, 0.58) + k * 0.05, -0.99),
                    (on(k - 0.5, 0.58) + k * 0.05, -0.99),
                ],
            );
        }
        let fruit = match stripe {
            Tone::Deep => Tone::Ice,
            Tone::Roof => Tone::Autumn,
            _ => Tone::Leaf,
        };
        for k in [-0.34, -0.12, 0.1, 0.32] {
            h.disc(fruit, x + k, -0.48, 0.1, 0.065);
        }
    }
    quay(h, -1.8, 0.0, 3.64, 0.36);
    barrel(h, -0.54, -0.04, 0.3);
    crate_box(h, 0.6, -0.04, 0.26);
    h.pool(0.02, 0.36, 1.95, 0.4);
    boat(h, -0.9, 0.5, 0.84, Tone::Wood);
    for x in [-1.06, -0.84] {
        h.disc(Tone::Ice, x, 0.28, 0.14, 0.06);
    }
}

// Cranes load a ship with containers.
pub fn container_port(p: &mut Pen) {
    let h = &mut Hand::new(p, 0.081);
    let colors = [Tone::Roof, Tone::Deep, Tone::Gold, Tone::DarkLeaf, Tone::Autumn, Tone::Blue];
    quay(h, 0.5, 0.0, 1.6, 0.28);
    for (k, row) in [(0, 0), (1, 0), (0, 1)] {
        container(
            h,
            1.48 + k as f32 * 0.34 - 0.02,
            -0.26 - row as f32 * 0.22,
            0.32,
            colors[(k + row * 2) % 6],
        );
    }
    // The crane reaches out over the ship.
    h.poles(
        Tone::Lava,
        0.06,
        &[
            vec![(0.66, -0.06), (0.66, -2.1)],
            vec![(1.3, -0.06), (1.3, -1.6)],
            vec![(0.66, -0.72), (1.3, -0.72)],
            vec![(0.66, -0.74), (1.3, -1.56)],
        ],
    );
    h.poles(Tone::Lava, 0.05, &[vec![(0.66, -2.1), (-1.14, -1.62)], vec![(0.66, -2.1), (1.62, -1.62)]]);
    h.block(Tone::Lava, -1.4, -1.66, 3.1, 0.14);
    h.block(Tone::Snow, 0.1, -1.52, 0.24, 0.2);
    for x in [-0.56, -0.28] {
        h.stroke(Tone::Ink, 0.7, &[(x, -1.52), (x, -1.16)]);
    }
    container(h, -0.62, -1.16, 0.4, Tone::Gold);
    // The ship.
    for row in 0..3 {
        for k in 0..4 {
            if row < 2 || k % 3 != 1 {
                container(
                    h,
                    -1.42 + k as f32 * 0.35,
                    -0.5 - row as f32 * 0.2,
                    0.34,
                    colors[(k * 5 + row * 2) % 6],
                );
            }
        }
    }
    h.block(Tone::Snow, 0.04, -0.98, 0.3, 0.7);
    windows(h, 0.12, -0.84, (0.14, 0.18), (2, 2), (0.08, 0.08));
    h.plate(Tone::Blue, &[(-1.9, -0.42), (-1.5, -0.3), (0.42, -0.3), (0.38, 0.26), (-1.66, 0.26)]);
    h.cut(Tone::Roof, &[(-1.71, 0.1), (0.38, 0.1), (0.36, 0.24), (-1.66, 0.24)]);
    h.pool(0.12, 0.16, 2.2, 0.44);
}

/// One container; `x` and `y` are its upper left corner.
fn container(h: &mut Hand, x: f32, y: f32, wide: f32, color: Tone) {
    h.block(color, x, y, wide, 0.2);
    for k in 1..4 {
        let x = x + wide * k as f32 / 4.0;
        h.stroke(Tone::Ink, 0.4, &[(x, y + 0.04), (x, y + 0.16)]);
    }
}

// The customs house.
pub fn customs_house(p: &mut Pen) {
    p.part = 0.85;
    let h = &mut Hand::new(p, 0.07);
    // The tower with its clock.
    h.pole(Tone::Wood, 0.03, &[(0.0, -2.2), (0.0, -2.84)]);
    h.cut(Tone::Lava, &[(0.03, -2.84), (0.44, -2.74), (0.03, -2.58)]);
    h.block(Tone::Wall, -0.28, -2.0, 0.56, 0.9);
    h.slab(Tone::Rock, 0.12, -1.98, 0.14, 0.86);
    let dome = h.soft(&[(-0.34, -2.0), (-0.3, -2.22), (0.0, -2.42), (0.3, -2.22), (0.34, -2.0)]);
    h.whole(Tone::Deep, &[dome]);
    h.disc(Tone::Snow, 0.0, -1.72, 0.19, 0.19);
    h.stroke(Tone::Ink, 0.9, &[(0.0, -1.84), (0.0, -1.72)]);
    h.stroke(Tone::Ink, 0.9, &[(0.0, -1.72), (0.08, -1.68)]);
    h.block(Tone::Sand, -1.36, -1.06, 2.72, 1.06);
    h.slab(Tone::Dune, 1.1, -1.04, 0.24, 1.02);
    h.plate(Tone::Roof, &[(-1.46, -1.04), (-1.3, -1.32), (1.3, -1.32), (1.46, -1.04)]);
    for s in [-1.0, 1.0] {
        windows(h, s * 0.96 - 0.17, -0.76, (0.34, 0.42), (2, 2), (0.15, 0.24));
    }
    // The porch.
    h.block(Tone::Wall, -0.56, -0.96, 1.12, 0.96);
    h.slab(Tone::Ink, -0.13, -0.5, 0.26, 0.48);
    for x in [-0.46, -0.24, 0.24, 0.46] {
        h.block(Tone::Snow, x - 0.055, -0.9, 0.11, 0.9);
    }
    h.plate(Tone::Snow, &[(-0.68, -0.9), (0.0, -1.34), (0.68, -0.9)]);
    h.block(Tone::Wall, -0.68, -0.1, 1.36, 0.1);
    quay(h, -1.75, 0.0, 3.5, 0.32);
    barrel(h, -1.52, -0.04, 0.34);
    barrel(h, -1.24, -0.04, 0.34);
    crate_box(h, 1.22, -0.04, 0.34);
    crate_box(h, 1.54, -0.04, 0.26);
    h.pool(0.0, 0.32, 1.9, 0.3);
}

// A bollard with the rope of a ship.
pub fn bollard(p: &mut Pen) {
    p.part = 0.35;
    let h = &mut Hand::new(p, 0.05);
    h.plate(Tone::Rock, &[(-1.1, 0.3), (-0.84, -0.1), (0.84, -0.1), (1.1, 0.3)]);
    h.block(Tone::DarkRock, -1.1, 0.3, 2.2, 0.26);
    h.ink(&[(-0.3, 0.3), (-0.3, 0.56)]);
    h.ink(&[(0.5, 0.3), (0.5, 0.56)]);
    h.disc(Tone::Coal, 0.0, 0.08, 0.52, 0.13);
    let post = h.soft(&[
        (-0.34, 0.06),
        (-0.3, -0.4),
        (-0.34, -0.72),
        (0.34, -0.72),
        (0.3, -0.4),
        (0.34, 0.06),
        (0.0, 0.14),
    ]);
    h.whole(Tone::Iron, &[post]);
    h.patch(Tone::Coal, &[(0.12, -0.7), (0.32, -0.7), (0.28, -0.4), (0.32, 0.04), (0.1, 0.1), (0.14, -0.4)]);
    let cap = h.soft(&[
        (-0.5, -0.8),
        (-0.4, -1.04),
        (0.0, -1.12),
        (0.4, -1.04),
        (0.5, -0.8),
        (0.36, -0.68),
        (0.0, -0.64),
        (-0.36, -0.68),
    ]);
    h.whole(Tone::Iron, &[cap]);
    h.patch(Tone::Coal, &[(0.2, -1.06), (0.4, -1.0), (0.48, -0.8), (0.34, -0.7), (0.0, -0.66), (0.26, -0.8)]);
    h.stroke(Tone::Rock, 1.2, &[(-0.32, -0.96), (-0.12, -1.02), (0.0, -1.03)]);
    h.beast(
        Tone::Sand,
        &[&[
            (0.3, -0.16, 0.06),
            (0.66, -0.06, 0.06),
            (1.0, 0.16, 0.06),
            (1.18, 0.6, 0.06),
            (1.2, 0.86, 0.06),
        ]],
        &[],
    );
    for y in [-0.08, -0.24, -0.4] {
        h.beast(
            Tone::Sand,
            &[&[
                (-0.36, y - 0.05, 0.06),
                (-0.16, y + 0.04, 0.06),
                (0.16, y + 0.04, 0.06),
                (0.36, y - 0.05, 0.06),
            ]],
            &[],
        );
        for k in 0..5 {
            let x = -0.27 + k as f32 * 0.13;
            h.ink(&[
                (x - 0.02, y + 0.07 - (x * 1.6).powi(2) * 0.3),
                (x + 0.04, y - 0.04 - (x * 1.6).powi(2) * 0.3),
            ]);
        }
    }
    for (x, y) in
        [(0.52, -0.1), (0.72, -0.03), (0.9, 0.08), (1.04, 0.24), (1.12, 0.42), (1.17, 0.6), (1.19, 0.76)]
    {
        h.ink(&[(x - 0.05, y + 0.04), (x + 0.05, y - 0.02)]);
    }
}

// The ferry puts its ramp on the landing.
pub fn ferry_landing(p: &mut Pen) {
    let h = &mut Hand::new(p, 0.085);
    let land = h.soft(&[
        (-2.2, 0.36),
        (-2.15, -0.1),
        (-1.7, -0.2),
        (-1.2, -0.16),
        (-0.86, 0.1),
        (-0.7, 0.36),
        (-1.4, 0.5),
    ]);
    h.whole(Tone::Meadow, &[land]);
    h.cut(Tone::Rock, &[(-2.16, 0.0), (-1.2, -0.08), (-0.78, 0.08), (-0.8, 0.24), (-2.18, 0.2)]);
    h.pool(0.5, 0.1, 1.85, 0.44);
    // The funnel and the bridge.
    h.plate(Tone::Lava, &[(1.0, -1.3), (1.06, -1.72), (1.4, -1.72), (1.42, -1.3)]);
    h.slab(Tone::Ink, 1.08, -1.72, 0.3, 0.11);
    h.block(Tone::Snow, 0.3, -1.52, 0.56, 0.3);
    windows(h, 0.42, -1.38, (0.16, 0.0), (3, 1), (0.11, 0.12));
    h.pole(Tone::Coal, 0.03, &[(0.58, -1.54), (0.58, -1.92)]);
    h.plate(Tone::Snow, &[(-0.16, -0.7), (0.0, -1.24), (1.72, -1.24), (1.84, -0.7)]);
    windows(h, 0.2, -1.04, (0.24, 0.0), (7, 1), (0.14, 0.14));
    h.stroke(Tone::Deep, 1.5, &[(-0.08, -0.82), (1.8, -0.82)]);
    h.plate(Tone::Deep, &[(-0.5, -0.72), (2.02, -0.72), (1.86, 0.24), (-0.3, 0.24)]);
    h.cut(Tone::Blue, &[(1.6, -0.7), (1.99, -0.7), (1.84, 0.22), (1.5, 0.22)]);
    // The open car deck.
    h.plate(Tone::Ink, &[(-0.44, -0.56), (0.5, -0.56), (0.5, -0.04), (-0.36, -0.04)]);
    for x in [0.76, 1.08, 1.4] {
        h.disc(Tone::Snow, x, -0.36, 0.085, 0.085);
        h.dot(Tone::Ink, x, -0.36, 0.05);
    }
    h.pool(0.9, 0.14, 1.4, 0.36);
    h.plate(Tone::Iron, &[(-0.34, -0.1), (-0.3, 0.02), (-1.16, 0.12), (-1.2, 0.02)]);
    h.stroke(Tone::Ink, 0.7, &[(-0.44, -0.54), (-1.0, 0.0)]);
    car(h, -1.66, 0.06, Tone::Roof);
    car(h, 0.06, -0.06, Tone::Gold);
}

/// A car that stands on this point.
fn car(h: &mut Hand, x: f32, y: f32, color: Tone) {
    let on = |a: f32, b: f32| (x + a, y + b);
    h.plate(
        color,
        &[
            on(-0.3, -0.08),
            on(-0.28, -0.22),
            on(-0.16, -0.24),
            on(-0.1, -0.38),
            on(0.14, -0.38),
            on(0.2, -0.24),
            on(0.3, -0.2),
            on(0.3, -0.08),
        ],
    );
    h.cut(Tone::Ice, &[on(-0.1, -0.24), on(-0.06, -0.34), on(0.1, -0.34), on(0.14, -0.24)]);
    for a in [-0.17, 0.17] {
        let wheel: Vec<_> = (0..12)
            .map(|i| i as f32 / 12.0 * TAU)
            .map(|t| on(a + t.cos() * 0.07, -0.05 + t.sin() * 0.07))
            .collect();
        h.cut(Tone::Ink, &wheel);
    }
}
