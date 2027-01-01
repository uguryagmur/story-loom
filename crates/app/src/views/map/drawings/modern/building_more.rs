//! More of the city, and what stands at its edge.

use super::modernwar_props::{At, Brush, arc};
use crate::theme::Tone;
use std::f32::consts::{PI, TAU};

/// An airport: a tower, a terminal and an airliner.
pub fn airport(b: &mut Brush) {
    b.plate(-1.7, -0.3, 3.4, 0.3, Tone::DarkRock);
    for x in [-1.5, -0.9, -0.3, 0.3, 0.9] {
        b.patch(x, -0.2, 0.34, 0.06, Tone::Snow);
    }
    b.shape(&[(0.95, 0.0), (1.3, 0.0), (1.25, 1.4), (1.0, 1.4)], Tone::Wall);
    b.flat(&[(1.18, 0.03), (1.27, 0.03), (1.225, 1.37), (1.16, 1.37)], Tone::Rock);
    b.shape(&[(0.94, 1.38), (1.31, 1.38), (1.46, 1.72), (0.79, 1.72)], Tone::Ice);
    for x in [1.03, 1.22] {
        b.line(&[(x, 1.4), (x + (x - 1.125) * 0.5, 1.7)], 0.9, Tone::Ink);
    }
    b.plate(0.74, 1.72, 0.77, 0.11, Tone::Roof);
    b.line(&[(1.12, 1.83), (1.12, 2.15)], 1.1, Tone::Ink);
    // The roof of the terminal is a wave.
    b.block(-1.5, 0.0, 2.4, 0.6, Tone::Ice);
    for i in 1..8 {
        let x = -1.5 + i as f32 * 0.3;
        b.line(&[(x, 0.0), (x, 0.6)], 0.8, Tone::Ink);
    }
    b.soft(
        &[
            (-1.68, 0.6),
            (-1.1, 0.86),
            (-0.4, 0.78),
            (0.3, 0.92),
            (1.0, 0.66),
            (0.4, 0.68),
            (-0.4, 0.58),
            (-1.1, 0.68),
        ],
        Tone::Snow,
    );
    airliner(&mut b.turned(-0.5, 1.62, 0.82, 0.2));
}
/// An airliner from its side.
fn airliner(b: &mut Brush) {
    b.shape(&[(0.25, 0.14), (-0.1, 0.52), (-0.28, 0.52), (-0.12, 0.14)], Tone::Ice);
    b.shape(&[(-0.85, 0.12), (-1.22, 0.68), (-1.0, 0.68), (-0.52, 0.16)], Tone::Blue);
    b.soft(
        &[
            (1.2, -0.02),
            (1.02, 0.14),
            (0.5, 0.2),
            (-0.6, 0.2),
            (-1.25, 0.14),
            (-0.7, -0.15),
            (0.6, -0.18),
            (1.08, -0.14),
        ],
        Tone::Snow,
    );
    b.patch(-0.72, -0.07, 1.72, 0.07, Tone::Blue);
    b.flat(&[(0.92, 0.04), (1.08, 0.04), (1.0, 0.13), (0.9, 0.13)], Tone::Ink);
    for i in 0..8 {
        b.patch(-0.62 + i as f32 * 0.17, 0.05, 0.08, 0.07, Tone::Deep);
    }
    b.shape(&[(0.35, -0.08), (-0.35, -0.62), (-0.6, -0.62), (-0.15, -0.08)], Tone::Smoke);
    b.bar(&[(-0.15, -0.34), (0.16, -0.34)], 0.13, Tone::Blue);
    b.shape(&[(-0.85, 0.08), (-1.28, -0.12), (-1.42, -0.12), (-1.15, 0.08)], Tone::Smoke);
}

/// A stadium under its lights.
pub fn stadium(b: &mut Brush) {
    for (x, y) in [(-1.25, 0.5), (1.25, 0.5)] {
        b.bar(&[(x, y), (x, 1.65)], 0.06, Tone::Iron);
        b.plate(x - 0.24, 1.6, 0.48, 0.3, Tone::Coal);
        for (u, v) in [(-0.13, 1.68), (0.0, 1.68), (0.13, 1.68), (-0.13, 1.81), (0.0, 1.81), (0.13, 1.81)] {
            b.spot(x + u, v, 0.045, 0.045, Tone::Gold);
        }
    }
    let mut wall = arc((0.0, 0.1), 1.45, 0.62, PI, TAU, 24);
    wall.extend([(1.6, 0.66), (-1.6, 0.66)]);
    b.shape(&wall, Tone::Wall);
    for i in 0..11 {
        let a = PI + (i as f32 + 0.5) * PI / 11.0;
        let (x, y) = (a.cos() * 1.45, 0.1 + a.sin() * 0.62);
        b.line(&[(x * 1.06, y + 0.5), (x, y + 0.03)], 1.2, if i > 7 { Tone::DarkRock } else { Tone::Rock });
    }
    b.oval(0.0, 0.7, 1.64, 0.68, Tone::Snow);
    b.oval(0.0, 0.67, 1.4, 0.54, Tone::Roof);
    for (i, color) in [Tone::Gold, Tone::Deep, Tone::Gold, Tone::Deep, Tone::Gold].into_iter().enumerate() {
        let a = 0.35 + i as f32 * 0.52;
        let mut part = arc((0.0, 0.67), 1.37, 0.515, a, a + 0.34, 5);
        part.extend(arc((0.0, 0.6), 1.05, 0.38, a + 0.34, a, 5));
        b.flat(&part, color);
    }
    b.oval(0.0, 0.58, 1.02, 0.37, Tone::Leaf);
    b.shape(&[(-0.72, 0.36), (0.72, 0.36), (0.58, 0.8), (-0.58, 0.8)], Tone::Meadow);
    for way in [
        vec![(-0.66, 0.4), (0.66, 0.4), (0.54, 0.77), (-0.54, 0.77), (-0.66, 0.4)],
        vec![(0.0, 0.4), (0.0, 0.77)],
        [arc((0.0, 0.58), 0.16, 0.08, 0.0, TAU, 14), vec![(0.16, 0.58)]].concat(),
    ] {
        b.line(&way, 0.8, Tone::Snow);
    }
    b.dome(0.0, -0.5, 0.2, 0.3, Tone::Ink);
}

/// A museum like a temple, with banners.
pub fn museum(b: &mut Brush) {
    for x in [-1.45, 0.85] {
        b.block(x, 0.2, 0.6, 0.95, Tone::Wall);
        b.plate(x - 0.05, 1.13, 0.7, 0.1, Tone::Rock);
    }
    b.shape(&[(-1.28, 1.02), (-1.02, 1.02), (-1.02, 0.42), (-1.15, 0.54), (-1.28, 0.42)], Tone::Roof);
    b.shape(&[(1.02, 1.02), (1.28, 1.02), (1.28, 0.42), (1.15, 0.54), (1.02, 0.42)], Tone::Blue);
    b.dome(0.0, 1.62, 0.5, 0.42, Tone::DarkLeaf);
    b.plate(-0.06, 2.02, 0.12, 0.14, Tone::Gold);
    b.patch(-0.85, 0.24, 1.7, 0.95, Tone::Coal);
    b.patch(-0.16, 0.24, 0.32, 0.6, Tone::Gold);
    for x in [-0.76, -0.38, 0.38, 0.76] {
        b.block(x - 0.1, 0.28, 0.2, 0.88, Tone::Snow);
        b.plate(x - 0.14, 1.06, 0.28, 0.1, Tone::Wall);
        b.plate(x - 0.14, 0.24, 0.28, 0.08, Tone::Wall);
    }
    b.plate(-0.98, 1.16, 1.96, 0.16, Tone::Wall);
    b.shape(&[(-1.06, 1.32), (1.06, 1.32), (0.0, 1.86)], Tone::Wall);
    b.flat(&[(-0.7, 1.38), (0.7, 1.38), (0.0, 1.73)], Tone::Rock);
    b.disc(0.0, 1.5, 0.1, Tone::Gold);
    for (y, w) in [(0.14, 1.06), (0.03, 1.18), (-0.08, 1.3)] {
        b.plate(-w, y, 2.0 * w, 0.11, Tone::Smoke);
    }
}

/// A grand hotel by the sea.
pub fn hotel(b: &mut Brush) {
    b.ground(0.0, -0.04, 1.65, 0.16, Tone::Sand);
    b.flag(0.0, 2.3, 0.62, Tone::Gold);
    b.shape(&[(-1.02, 1.64), (1.02, 1.64), (0.84, 2.0), (-0.84, 2.0)], Tone::DarkRock);
    b.shape(&[(-0.42, 1.64), (0.42, 1.64), (0.42, 1.96), (0.0, 2.36), (-0.42, 1.96)], Tone::Snow);
    b.disc(0.0, 1.95, 0.15, Tone::Deep);
    for x in [-0.72, 0.72] {
        b.dome(x, 1.7, 0.11, 0.19, Tone::Gold);
    }
    b.block(-0.95, 0.0, 1.9, 1.64, Tone::Snow);
    b.plate(-1.04, 1.6, 2.08, 0.09, Tone::Wall);
    for row in 0..3 {
        let y = 0.62 + row as f32 * 0.33;
        for x in [-0.72, -0.36, 0.0, 0.36, 0.72] {
            b.patch(x - 0.085, y, 0.17, 0.2, Tone::Deep);
            b.flat(
                &[(x - 0.14, y + 0.15), (x + 0.14, y + 0.15), (x + 0.09, y + 0.25), (x - 0.09, y + 0.25)],
                Tone::Roof,
            );
        }
        b.line(&[(-0.9, y - 0.03), (0.9, y - 0.03)], 0.7, Tone::Ink);
    }
    b.windows((-0.92, 0.08), (0.6, 0.38), 2, 1, Tone::Gold);
    b.windows((0.32, 0.08), (0.6, 0.38), 2, 1, Tone::Gold);
    b.patch(-0.17, 0.0, 0.34, 0.42, Tone::Wood);
    for x in [-0.32, 0.32] {
        b.bar(&[(x, 0.0), (x, 0.42)], 0.03, Tone::Gold);
    }
    b.shape(&[(-0.46, 0.38), (0.46, 0.38), (0.34, 0.58), (-0.34, 0.58)], Tone::Roof);
    b.flat(&[(-0.14, 0.13), (0.14, 0.13), (0.3, -0.14), (-0.3, -0.14)], Tone::Lava);
    for (x, lean) in [(-1.28, -0.12), (1.28, 0.12)] {
        b.palm(x, -0.06, 1.3, lean);
    }
}

/// A supermarket; its sign is a trolley.
pub fn supermarket(b: &mut Brush) {
    b.block(-1.5, 0.0, 3.0, 0.86, Tone::Wall);
    b.plate(-1.56, 0.84, 3.12, 0.16, Tone::DarkLeaf);
    b.patch(-1.36, 0.08, 1.02, 0.44, Tone::Ice);
    b.patch(0.56, 0.08, 0.8, 0.44, Tone::Ice);
    for x in [-1.1, -0.84, -0.58, 0.82, 1.08] {
        b.line(&[(x, 0.08), (x, 0.52)], 0.8, Tone::Ink);
    }
    for (from, count) in [(-1.42, 6), (0.5, 5)] {
        for i in 0..count {
            let x = from + i as f32 * 0.19;
            b.shape(
                &[(x, 0.5), (x + 0.19, 0.5), (x + 0.19, 0.7), (x, 0.7)],
                if i % 2 == 0 { Tone::Roof } else { Tone::Snow },
            );
        }
    }
    b.block(-0.3, 0.0, 0.84, 1.62, Tone::Gold);
    b.patch(-0.14, 0.0, 0.5, 0.5, Tone::Deep);
    b.line(&[(0.11, 0.0), (0.11, 0.5)], 1.0, Tone::Ink);
    {
        let b = &mut b.put(0.1, 1.08, 1.0);
        b.disc(0.0, 0.0, 0.42, Tone::Snow);
        b.line(&[(-0.32, 0.2), (-0.22, 0.2), (-0.12, -0.13), (0.2, -0.13)], 1.2, Tone::Ink);
        b.flat(&[(-0.2, 0.14), (0.28, 0.14), (0.2, -0.07), (-0.14, -0.07)], Tone::Roof);
        for x in [-0.08, 0.16] {
            b.spot(x, -0.22, 0.05, 0.05, Tone::Ink);
        }
    }
    b.plate(-1.6, -0.3, 3.2, 0.3, Tone::DarkRock);
    for x in [-1.38, -0.58, 0.72, 1.5] {
        b.line(&[(x, -0.27), (x - 0.06, -0.03)], 1.0, Tone::Snow);
    }
    b.car(-0.98, -0.24, 0.72, Tone::Lava);
    b.car(1.12, -0.24, 0.72, Tone::Blue);
}

/// A prison behind its wall.
pub fn prison(b: &mut Brush) {
    b.block(-0.85, 0.3, 1.7, 1.35, Tone::DarkRock);
    b.plate(-0.93, 1.63, 1.86, 0.12, Tone::Coal);
    for row in 0..2 {
        for col in 0..4 {
            let (x, y) = (-0.72 + col as f32 * 0.38, 0.84 + row as f32 * 0.4);
            b.patch(x, y, 0.24, 0.26, Tone::Gold);
            for k in 0..3 {
                let x = x + 0.03 + k as f32 * 0.09;
                b.line(&[(x, y), (x, y + 0.26)], 0.8, Tone::Ink);
            }
        }
    }
    // Wire on the wall.
    let coil: Vec<At> = (0..=190)
        .map(|i| i as f32 / 190.0)
        .map(|t| (-1.25 + t * 2.5 + (t * 19.0 * TAU).cos() * 0.09, 0.82 + (t * 19.0 * TAU).sin() * 0.09))
        .collect();
    b.line(&coil, 0.65, Tone::Ink);
    b.plate(-1.3, 0.0, 2.6, 0.74, Tone::Rock);
    for (x, y) in [(-0.9, 0.5), (-0.6, 0.22), (0.5, 0.52), (0.86, 0.26)] {
        b.line(&[(x, y), (x + 0.2, y)], 0.8, Tone::DarkRock);
    }
    b.plate(-0.3, 0.0, 0.6, 0.58, Tone::Iron);
    for x in [-0.18, -0.06, 0.06, 0.18] {
        b.line(&[(x, 0.0), (x, 0.58)], 0.9, Tone::Ink);
    }
    for s in [-1.0, 1.0] {
        let x = s * 1.38;
        b.block(x - 0.18, 0.0, 0.36, 1.3, Tone::Rock);
        b.plate(x - 0.25, 1.3, 0.5, 0.34, Tone::Ice);
        b.line(&[(x, 1.3), (x, 1.64)], 0.8, Tone::Ink);
        b.plate(x - 0.3, 1.24, 0.6, 0.1, Tone::Coal);
        b.shape(&[(x - 0.35, 1.62), (x + 0.35, 1.62), (x, 1.9)], Tone::Roof);
    }
    b.flat(&[(1.1, 1.5), (0.82, 2.4), (0.36, 2.12)], Tone::Gold);
    b.disc(1.1, 1.5, 0.08, Tone::Snow);
}

/// An observatory on its hill, and the stars.
pub fn observatory(b: &mut Brush) {
    b.soft(
        &[(-1.5, 0.0), (-1.0, 0.42), (-0.5, 0.66), (0.5, 0.68), (1.05, 0.4), (1.5, 0.0), (0.0, -0.06)],
        Tone::DarkLeaf,
    );
    b.soft_flat(&[(0.5, 0.62), (1.0, 0.38), (1.4, 0.03), (0.7, 0.02)], Tone::Pine);
    b.block(-1.0, 0.56, 0.6, 0.4, Tone::Wall);
    b.plate(-1.06, 0.94, 0.7, 0.09, Tone::Roof);
    b.patch(-0.84, 0.66, 0.16, 0.16, Tone::Gold);
    b.dome(0.05, 1.12, 0.66, 0.68, Tone::Smoke);
    b.shape(&[(0.17, 1.16), (0.45, 1.16), (0.43, 1.5), (0.28, 1.77), (0.06, 1.8), (0.15, 1.5)], Tone::Ink);
    b.bar(&[(0.22, 1.36), (0.62, 1.94)], 0.15, Tone::Iron);
    b.bar(&[(0.58, 1.88), (0.68, 2.03)], 0.22, Tone::Gold);
    b.block(-0.64, 0.56, 1.38, 0.56, Tone::Wall);
    b.plate(-0.72, 1.06, 1.54, 0.12, Tone::Blue);
    b.dome(-0.3, 0.56, 0.13, 0.34, Tone::Wood);
    for x in [0.06, 0.32] {
        b.patch(x - 0.06, 0.7, 0.12, 0.2, Tone::Gold);
    }
    for (x, y, r) in
        [(-0.95, 1.8, 0.17), (1.15, 1.72, 0.13), (-0.55, 2.16, 0.12), (1.1, 2.3, 0.18), (0.15, 2.3, 0.1)]
    {
        let star: Vec<At> = (0..8)
            .map(|i| (i as f32 * TAU / 8.0, if i % 2 == 0 { r } else { r * 0.34 }))
            .map(|(a, r)| (x + a.cos() * r, y + a.sin() * r))
            .collect();
        b.flat(&star, Tone::Gold);
    }
}

/// Houses at the edge of the city, with gardens and a car.
pub fn suburb(b: &mut Brush) {
    b.ground(0.0, 0.05, 1.85, 0.3, Tone::Meadow);
    b.tree(0.12, 0.2, 1.25);
    home(&mut b.put(-1.0, 0.12, 1.0), Tone::Wall, Tone::Roof);
    home(&mut b.put(0.85, 0.08, 1.0), Tone::Ice, Tone::DarkRock);
    b.flat(&[(-0.62, 0.1), (-0.26, 0.1), (-0.06, -0.22), (-0.62, -0.22)], Tone::Rock);
    for i in 0..9 {
        let x = 0.3 + i as f32 * 0.15;
        b.shape(&[(x, -0.2), (x + 0.08, -0.2), (x + 0.08, 0.06), (x + 0.04, 0.12), (x, 0.06)], Tone::Snow);
    }
    b.line(&[(0.26, -0.03), (1.62, -0.03)], 1.5, Tone::Snow);
    b.car(-0.34, -0.2, 0.74, Tone::Deep);
    // The letter box.
    b.line(&[(-1.3, -0.2), (-1.3, 0.1)], 1.6, Tone::Wood);
    b.dome(-1.3, 0.08, 0.1, 0.14, Tone::Lava);
}
/// A house with a garage at its right.
fn home(b: &mut Brush, wall: Tone, roof: Tone) {
    b.chimney(-0.36, 0.9, 0.16, 0.48, Tone::Earth, None);
    b.block(0.14, 0.0, 0.62, 0.48, wall);
    b.plate(0.22, 0.0, 0.44, 0.36, Tone::Snow);
    for y in [0.12, 0.24] {
        b.line(&[(0.22, y), (0.66, y)], 0.7, Tone::Ink);
    }
    b.shape(&[(0.1, 0.46), (0.84, 0.46), (0.74, 0.7), (0.1, 0.7)], roof);
    b.shape(&[(-0.66, 0.0), (0.18, 0.0), (0.18, 0.72), (-0.24, 1.14), (-0.66, 0.72)], wall);
    b.line(&[(-0.78, 0.62), (-0.24, 1.17), (0.3, 0.62)], 4.2, Tone::Ink);
    b.line(&[(-0.75, 0.65), (-0.24, 1.17), (0.27, 0.65)], 2.4, roof);
    b.patch(-0.14, 0.0, 0.2, 0.38, Tone::Wood);
    b.patch(-0.54, 0.14, 0.26, 0.24, Tone::Deep);
    b.patch(-0.34, 0.6, 0.2, 0.22, Tone::Deep);
}

/// A radio tower that sends.
pub fn radio_tower(b: &mut Brush) {
    b.ground(0.0, 0.0, 1.05, 0.13, Tone::Meadow);
    for (r, side) in [(0.3, 0.75), (0.52, 0.7), (0.74, 0.65)] {
        b.line(&arc((0.0, 2.62), r, r, -side, side, 9), 1.5, Tone::Lava);
        b.line(&arc((0.0, 2.62), r, r, PI - side, PI + side, 9), 1.5, Tone::Lava);
    }
    b.lattice((0.0, 0.0), (0.86, 0.14), 2.2, 6, Tone::Roof);
    for (y, w) in [(0.68, 0.38), (1.42, 0.26)] {
        b.plate(-w, y, 2.0 * w, 0.09, Tone::Snow);
    }
    b.bar(&[(0.0, 2.2), (0.0, 2.6)], 0.05, Tone::Snow);
    b.disc(0.0, 2.62, 0.09, Tone::Lava);
    b.disc(-0.22, 1.66, 0.14, Tone::Snow);
    b.disc(0.24, 1.14, 0.16, Tone::Snow);
    b.block(0.42, -0.04, 0.56, 0.36, Tone::Wall);
    b.plate(0.36, 0.3, 0.68, 0.1, Tone::Blue);
    b.patch(0.52, -0.04, 0.14, 0.26, Tone::Wood);
}
