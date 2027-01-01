//! Treasures, and the ways to find them.

use super::pen::{Art, Pen, shade};
use super::ship_props::{FINE, Hand, Spot};
use super::treasure_more;
use crate::theme::Tone;

pub fn treasure(n: usize) -> Art {
    let mut p = Pen::new(163, n);
    let parts = [0.7, 0.8, 0.4, 0.8, 0.8, 0.5, 0.5, 0.5, 0.45, 0.9, 0.55, 0.45, 0.9, 1.0, 0.75, 0.6];
    p.part = parts[n.min(15)];
    if n > 8 {
        return treasure_more::more(p, n);
    }
    let mut h = Hand::new(&mut p);
    match n {
        // A chest, open and full.
        0 => {
            h.chest(true);
            for (x, y) in [(0.28, -0.96), (0.38, -0.83), (0.45, -0.69), (0.47, -0.54), (0.44, -0.39)] {
                h.disc(x, y, 0.065, Tone::Snow);
            }
            gem(&mut h.to(-0.42, -1.12, 0.24, -0.2), Tone::Lava);
            gem(&mut h.to(0.4, -1.08, 0.22, 0.25), Tone::Blue);
            for (x, y) in [(-1.25, 0.02), (-1.08, 0.06), (1.12, 0.04), (1.32, 0.0), (1.22, -0.06)] {
                h.oval(x, y, (0.12, 0.07), Tone::Gold);
            }
            h.glint(0.02, -1.5, 0.2);
        }
        // A chest deep below a palm.
        1 => {
            let ground = [
                (-1.3, -0.1),
                (-0.6, -0.24),
                (0.3, -0.26),
                (1.3, -0.1),
                (1.2, 0.8),
                (0.9, 1.35),
                (0.2, 1.5),
                (-0.6, 1.42),
                (-1.1, 1.0),
            ];
            h.palm(0.72, -0.15, 1.5, 0.12);
            h.poly(&ground, Tone::Earth);
            h.plain(
                &[(1.27, -0.07), (1.17, 0.78), (0.88, 1.32), (0.5, 1.42), (0.85, 0.8), (0.95, -0.12)],
                Tone::DarkEarth,
            );
            h.poly(
                &[
                    (-1.36, -0.02),
                    (-0.6, -0.3),
                    (0.3, -0.32),
                    (1.36, -0.02),
                    (0.9, 0.06),
                    (0.5, -0.02),
                    (0.0, 0.08),
                    (-0.5, -0.02),
                    (-0.95, 0.08),
                ],
                Tone::Sand,
            );
            h.to(-0.12, 1.08, 0.56, -0.08).chest(false);
            for (x, y) in [(-0.9, 0.36), (0.78, 0.5), (0.6, 1.2), (-0.72, 1.14), (0.3, 0.2)] {
                h.oval(x, y, (0.09, 0.06), Tone::Rock);
            }
            cross(&mut h.to(-0.3, -0.24, 0.26, 0.0));
        }
        // The red cross.
        2 => {
            cross(&mut h);
            h.line(&[(-0.62, -0.58), (-0.1, -0.06)], 0.05, Tone::Autumn);
            h.line(&[(0.16, 0.24), (0.52, 0.6)], 0.05, Tone::Autumn);
            h.line(&[(0.56, -0.62), (0.2, -0.24)], 0.05, Tone::Autumn);
        }
        // The dotted way to the cross.
        3 => {
            let way = Pen::smooth(
                &[
                    (-1.3, 0.55),
                    (-0.95, 0.1),
                    (-0.4, 0.2),
                    (-0.1, 0.55),
                    (0.4, 0.45),
                    (0.45, -0.05),
                    (0.15, -0.4),
                    (0.55, -0.75),
                    (0.95, -0.72),
                ]
                .map(|(x, y)| [x, y].into()),
            );
            for dash in way.chunks(5).skip(1) {
                let dash: Vec<Spot> = dash.iter().take(4).map(|q| (q.x, q.y)).collect();
                h.line(&dash, 0.1, Tone::Ink);
            }
            h.disc(-1.3, 0.6, 0.15, Tone::Gold);
            h.dot(-1.3, 0.6, 0.06, Tone::Ink);
            cross(&mut h.to(1.25, -0.68, 0.36, 0.0));
            h.palm(-0.3, 0.02, 0.6, 0.1);
            h.stone(0.92, 0.18, 0.2);
        }
        // An old map.
        4 => map(&mut h),
        // Coins in piles.
        5 => {
            for (x, y, count) in [(-0.1, -0.2, 8), (-0.72, 0.0, 4), (0.55, 0.02, 6)] {
                for i in 0..count {
                    let (x, y) = (x + [0.0, 0.03, -0.02][i % 3], y - i as f32 * 0.17);
                    h.oval(x, y + 0.13, (0.38, 0.15), Tone::Autumn);
                    h.oval(x, y, (0.38, 0.15), Tone::Gold);
                }
                let top = y - (count - 1) as f32 * 0.17;
                h.oval(x + [0.0, 0.03, -0.02][(count - 1) % 3], top, (0.24, 0.08), Tone::Sand);
            }
            h.disc(-0.2, 0.22, 0.3, Tone::Gold);
            h.oval(-0.2, 0.22, (0.21, 0.21), Tone::Sand);
            h.skull(-0.2, 0.23, 0.28);
            h.oval(0.98, 0.4, (0.27, 0.12), Tone::Gold);
            h.oval(-0.95, 0.42, (0.25, 0.11), Tone::Gold);
            h.glint(-0.34, -1.52, 0.22);
        }
        // Cut stones of every colour.
        6 => {
            gem(&mut h.to(-0.62, 0.0, 0.62, -0.22), Tone::DarkLeaf);
            gem(&mut h.to(0.66, 0.02, 0.6, 0.24), Tone::Blue);
            gem(&mut h.to(0.0, -0.3, 0.95, 0.0), Tone::Lava);
            gem(&mut h.to(-0.34, 0.62, 0.34, 0.12), Tone::Gold);
            gem(&mut h.to(0.42, 0.62, 0.38, -0.1), Tone::Purple);
            h.glint(-0.6, -0.85, 0.24);
        }
        // A crown.
        7 => {
            h.soft(
                &[(-0.85, -0.25), (-0.75, -0.8), (0.0, -0.98), (0.75, -0.8), (0.85, -0.25), (0.0, -0.1)],
                Tone::Roof,
            );
            let band = [
                (-0.95, 0.2),
                (-1.15, -0.85),
                (-0.62, -0.38),
                (-0.58, -1.05),
                (-0.2, -0.42),
                (0.0, -1.25),
                (0.2, -0.42),
                (0.58, -1.05),
                (0.62, -0.38),
                (1.15, -0.85),
                (0.95, 0.2),
            ];
            h.poly(&band, Tone::Gold);
            h.plain(&[(0.62, -0.34), (1.1, -0.75), (0.92, 0.17), (0.55, 0.17)], Tone::Autumn);
            for (x, y) in [(-1.15, -0.9), (-0.58, -1.1), (0.0, -1.3), (0.58, -1.1), (1.15, -0.9)] {
                h.disc(x, y, 0.11, Tone::Snow);
            }
            h.poly(&[(-1.0, 0.1), (1.0, 0.1), (0.96, 0.4), (-0.96, 0.4)], Tone::Gold);
            for x in [-0.68, 0.68] {
                h.disc(x, 0.25, 0.09, Tone::Blue);
                h.disc(x * 0.5, 0.25, 0.07, Tone::Snow);
            }
            h.disc(0.0, 0.25, 0.11, Tone::Lava);
            h.disc(0.0, -0.36, 0.13, Tone::DarkLeaf);
        }
        // The key to all of it.
        _ => {
            let mut h = h.to(0.0, 0.0, 1.0, 0.62);
            h.poly(
                &[
                    (0.05, 0.62),
                    (0.5, 0.62),
                    (0.5, 0.82),
                    (0.36, 0.82),
                    (0.36, 0.94),
                    (0.5, 0.94),
                    (0.5, 1.18),
                    (0.05, 1.18),
                ],
                Tone::Gold,
            );
            h.poly(&[(-0.09, -0.3), (0.09, -0.3), (0.09, 1.32), (-0.09, 1.32)], Tone::Gold);
            h.plain(&[(0.01, -0.28), (0.065, -0.28), (0.065, 1.29), (0.01, 1.29)], Tone::Autumn);
            for y in [-0.25, 0.45] {
                h.poly(&[(-0.18, y), (0.18, y), (0.18, y + 0.13), (-0.18, y + 0.13)], Tone::Gold);
            }
            // The handle: three rings that melt into one.
            let rings = [(-0.3, -0.62), (0.3, -0.62), (0.0, -1.05)];
            for (r, color) in [(0.35, Tone::Ink), (0.3, Tone::Gold), (0.16, Tone::Ink)] {
                for (x, y) in rings {
                    h.dot(x, y, r, color);
                }
            }
            h.disc(0.0, -0.74, 0.14, Tone::Lava);
        }
    }
    p.done()
}

/// Two strokes of a broad brush, 2 wide.
pub fn cross(h: &mut Hand) {
    let strokes: [[Spot; 6]; 2] = [
        [(-0.92, -0.66), (-0.66, -0.9), (0.1, -0.2), (0.94, 0.7), (0.7, 0.92), (-0.16, 0.14)],
        [(0.66, -0.94), (0.92, -0.7), (0.16, 0.16), (-0.64, 0.94), (-0.94, 0.68), (-0.14, -0.14)],
    ];
    for s in &strokes {
        h.poly(s, Tone::Lava);
    }
    for s in &strokes {
        h.plain(s, Tone::Lava);
    }
}

/// A cut stone, 1.2 wide around the origin.
pub fn gem(h: &mut Hand, color: Tone) {
    let (light, dark) = match color {
        Tone::Lava => (Tone::Autumn, Tone::Roof),
        Tone::Blue => (Tone::Sea, Tone::Coal),
        Tone::Purple => (Tone::Smoke, Tone::Coal),
        Tone::DarkLeaf => (Tone::Leaf, Tone::Pine),
        other => (Tone::Sand, shade(other)),
    };
    let edge = [(-0.62, -0.18), (-0.36, -0.46), (0.36, -0.46), (0.62, -0.18), (0.0, 0.6)];
    h.plain(&edge, color);
    h.plain(&[edge[0], edge[1], (-0.24, -0.18)], light);
    h.plain(&[(-0.24, -0.18), (0.24, -0.18), (0.0, -0.44)], light);
    h.plain(&[(0.24, -0.18), edge[3], edge[4]], dark);
    h.line(&[edge[0], edge[3]], FINE, Tone::Ink);
    h.line(&[edge[1], (-0.24, -0.18), edge[4], (0.24, -0.18), edge[2]], FINE, Tone::Ink);
    h.line(&[(-0.24, -0.18), (0.0, -0.44), (0.24, -0.18)], FINE, Tone::Ink);
    h.rim(&edge);
}

fn map(h: &mut Hand) {
    let sheet = [
        (-1.25, -0.8),
        (-0.6, -0.9),
        (0.1, -0.8),
        (0.8, -0.88),
        (1.25, -0.8),
        (1.18, -0.3),
        (1.27, 0.2),
        (1.2, 0.85),
        (0.5, 0.92),
        (-0.2, 0.83),
        (-0.8, 0.92),
        (-1.25, 0.82),
        (-1.17, 0.3),
        (-1.28, -0.3),
    ];
    h.poly(&sheet, Tone::Sand);
    h.plain(
        &[(0.92, -0.84), (1.22, -0.78), (1.15, -0.3), (1.24, 0.2), (1.17, 0.82), (0.95, 0.85), (1.02, 0.2)],
        Tone::Dune,
    );
    let island = [
        (-0.95, 0.1),
        (-0.8, -0.4),
        (-0.3, -0.55),
        (0.1, -0.38),
        (0.55, -0.55),
        (0.9, -0.2),
        (0.75, 0.3),
        (0.3, 0.42),
        (0.0, 0.25),
        (-0.4, 0.55),
        (-0.8, 0.45),
    ];
    h.smear(&island.map(|(x, y)| (x * 1.1, y * 1.13)), Tone::Shallow);
    h.soft(&island, Tone::Meadow);
    h.bit(&[(-0.62, 0.0), (-0.42, -0.38), (-0.2, 0.0)], Tone::Rock);
    h.bit(&[(-0.38, 0.04), (-0.2, -0.24), (0.0, 0.04)], Tone::Rock);
    for (a, b) in [
        ((-0.66, 0.34), (-0.52, 0.26)),
        ((-0.4, 0.22), (-0.24, 0.17)),
        ((-0.1, 0.13), (0.06, 0.1)),
        ((0.18, 0.06), (0.32, 0.0)),
    ] {
        h.line(&[a, b], 0.07, Tone::Ink);
    }
    cross(&mut h.to(0.55, -0.16, 0.2, 0.0));
    // A rose of winds in the corner.
    h.to(0.82, 0.58, 1.0, 0.0).glint(0.0, 0.0, 0.22);
    // The rolled ends.
    for (y, color) in [(-0.9, Tone::Dune), (0.9, Tone::Dune)] {
        h.poly(&[(-1.4, y - 0.12), (1.4, y - 0.12), (1.4, y + 0.12), (-1.4, y + 0.12)], color);
        h.line(&[(-1.3, y - 0.03), (1.1, y - 0.03)], 0.05, Tone::Sand);
        h.oval(1.4, y, (0.07, 0.12), Tone::Earth);
    }
}
