//! More ships: from the canoe to the giant that carries containers.

use super::pen::{Art, Pen};
use super::ship_props::{FINE, Hand, Hat};
use crate::theme::Tone;

pub fn ship(n: usize) -> Art {
    let mut p = Pen::new(161, n);
    p.part = [0.9, 0.75, 0.95, 0.6, 0.55, 0.7, 0.95, 1.0, 1.0, 0.9][n.min(9)];
    let mut h = Hand::new(&mut p).bold(if matches!(n, 6..=8) { 1.5 } else { 1.15 });
    match n {
        // A junk with ribbed sails like fans.
        0 => {
            for (x, size) in [(-0.84, 0.85), (0.9, 0.95), (0.0, 1.35)] {
                h.mast(x, -0.3, -0.35 - size * 1.2);
                junk_sail(&mut h.to(x, -0.45, size, 0.0));
            }
            h.block(-1.08, -0.86, 0.5, 0.36, Tone::Sand);
            h.poly(&[(-1.24, -0.84), (-0.5, -0.8), (-0.62, -0.96), (-1.12, -1.0)], Tone::Roof);
            let hull = [
                (-1.25, -0.62),
                (-0.6, -0.5),
                (-0.5, -0.3),
                (0.6, -0.28),
                (0.8, -0.46),
                (1.3, -0.56),
                (1.0, 0.12),
                (-0.95, 0.12),
            ];
            h.poly(&hull, Tone::Wood);
            h.line(&[(-1.1, -0.3), (1.1, -0.18)], 0.06, Tone::Gold);
            h.disc(0.95, -0.34, 0.08, Tone::Snow);
            h.dot(0.96, -0.34, 0.035, Tone::Ink);
            h.sea(-1.45, 1.45, 0.02);
        }
        // A dhow under its one great sail.
        1 => {
            h.bar((0.05, -0.2), (0.22, -1.5), 0.06, Tone::Wood);
            h.lateen((1.15, -0.62), (-0.25, -2.15), (-0.85, -0.55), Tone::Wall);
            let hull = [
                (-1.15, -0.55),
                (-0.7, -0.42),
                (0.0, -0.28),
                (0.7, -0.36),
                (1.45, -0.72),
                (1.2, -0.3),
                (0.8, 0.12),
                (-0.9, 0.12),
            ];
            h.poly(&hull, Tone::Wood);
            h.curve(&[(-1.02, -0.3), (0.0, -0.1), (0.75, -0.16), (1.25, -0.42)], 0.06, Tone::Autumn);
            h.sea(-1.4, 1.5, 0.02);
        }
        // A caravel: a square sail in front, lateen sails behind.
        2 => {
            h.bar((0.9, -0.6), (1.5, -1.0), 0.05, Tone::Wood);
            h.mast(-0.95, -0.8, -1.85);
            h.mast(-0.3, -0.4, -2.2);
            h.mast(0.55, -0.4, -2.25);
            h.lateen((-0.62, -1.0), (-1.05, -1.95), (-1.4, -1.08), Tone::Wall);
            h.lateen((0.15, -0.72), (-0.4, -2.25), (-0.8, -0.8), Tone::Wall);
            h.sail(0.58, -1.95, -0.8, 0.5, Tone::Roof);
            h.pennant(0.55, -2.4, 0.4, Tone::Gold);
            let hull = [
                (-1.35, -1.02),
                (-0.68, -0.9),
                (-0.6, -0.52),
                (0.5, -0.42),
                (0.6, -0.66),
                (1.25, -0.78),
                (0.9, 0.12),
                (-0.95, 0.12),
            ];
            h.poly(&hull, Tone::Wood);
            h.line(&[(-1.24, -0.62), (-0.6, -0.52), (0.5, -0.4), (1.1, -0.48)], 0.05, Tone::Gold);
            h.line(&[(-1.1, -0.25), (1.0, -0.16)], FINE, Tone::Ink);
            h.row((-1.1, -0.8), (-0.82, -0.76), 2, 0.12, Tone::Ink);
            h.sea(-1.5, 1.45, 0.02);
        }
        // A raft of logs with a castaway.
        3 => {
            h.mast(-0.25, -0.2, -1.5);
            h.sail(-0.25, -1.4, -0.55, 0.52, Tone::Sand);
            h.block(-0.55, -0.98, 0.22, 0.2, Tone::Roof);
            h.poly(&[(-1.0, -0.32), (1.0, -0.32), (1.15, 0.05), (-1.15, 0.05)], Tone::Earth);
            for i in 0..8 {
                let x = -1.0 + i as f32 * 2.0 / 7.0;
                h.line(&[(x * 0.84, -0.3), (x * 0.96, 0.0)], FINE, Tone::Ink);
            }
            h.line(&[(-1.04, -0.2), (1.04, -0.2)], 0.07, Tone::Sand);
            for i in 0..8 {
                let x = -1.0 + i as f32 * 2.0 / 7.0;
                h.disc(x, 0.06, 0.14, Tone::Sand);
                h.dot(x, 0.06, 0.05, Tone::Earth);
            }
            h.person((0.65, -0.16), 0.85, Tone::Roof, Hat::Hair, [(-0.3, -1.05), (0.28, -0.45)]);
            h.sea(-1.35, 1.35, 0.2);
        }
        // A canoe of bark with two who paddle.
        4 => {
            for x in [-0.5, 0.45] {
                h.person((x, 0.28), 0.95, Tone::Autumn, Hat::Hair, [(0.12, -0.72), (0.3, -0.5)]);
                h.bar((x + 0.06, -0.72), (x + 0.42, 0.1), 0.045, Tone::Wood);
            }
            let hull = [
                (-1.35, -0.55),
                (-1.1, -0.22),
                (-0.5, -0.12),
                (0.5, -0.12),
                (1.1, -0.22),
                (1.35, -0.55),
                (1.36, -0.1),
                (1.05, 0.2),
                (-1.05, 0.2),
                (-1.36, -0.1),
            ];
            h.poly(&hull, Tone::Dune);
            let zigzag: Vec<_> =
                (0..13).map(|i| (-0.9 + i as f32 * 0.15, if i % 2 == 0 { 0.06 } else { -0.04 })).collect();
            h.line(&zigzag, 0.045, Tone::Roof);
            for x in [-0.25, 0.72] {
                h.bit(&[(x - 0.02, 0.02), (x + 0.12, -0.02), (x + 0.26, 0.28), (x + 0.1, 0.34)], Tone::Sand);
            }
            h.sea(-1.5, 1.5, 0.16);
        }
        // A fishing boat hauls its net.
        5 => {
            h.bar((-0.35, -0.35), (-0.35, -1.75), 0.07, Tone::Gold);
            h.bar((-0.35, -0.75), (-1.2, -1.5), 0.06, Tone::Gold);
            h.line(&[(-0.35, -1.7), (-1.2, -1.5), (-1.2, -1.2)], FINE, Tone::Ink);
            h.line(&[(-0.35, -1.7), (1.25, -0.8)], FINE, Tone::Ink);
            h.soft(&[(-1.2, -1.25), (-1.42, -0.85), (-1.2, -0.62), (-0.98, -0.85)], Tone::Sea);
            for s in [-1.0, 1.0] {
                h.line(&[(-1.2 - s * 0.14, -1.08), (-1.2 + s * 0.12, -0.7)], FINE, Tone::Ink);
                h.line(&[(-1.2 - s * 0.2, -0.9), (-1.2 + s * 0.02, -0.64)], FINE, Tone::Ink);
            }
            h.block(0.0, -1.1, 0.62, 0.75, Tone::Wall);
            h.patch(0.44, -1.08, 0.16, 0.7, Tone::Rock);
            h.block(0.08, -0.98, 0.18, 0.2, Tone::Blue);
            h.block(0.36, -0.98, 0.2, 0.2, Tone::Blue);
            h.poly(&[(-0.1, -1.1), (0.76, -1.1), (0.7, -1.24), (-0.04, -1.24)], Tone::Roof);
            let hull = [(-1.15, -0.5), (0.3, -0.4), (1.35, -0.82), (1.02, 0.12), (-1.0, 0.12)];
            h.poly(&hull, Tone::Blue);
            h.plain(&[(-1.06, -0.18), (1.1, -0.18), (1.02, 0.1), (-1.0, 0.1)], Tone::Roof);
            h.line(&[(-1.13, -0.4), (0.32, -0.3), (1.25, -0.66)], 0.07, Tone::Snow);
            h.rim(&hull);
            h.sea(-1.45, 1.45, 0.02);
        }
        // A river steamer with a wheel at its stern.
        6 => {
            for x in [0.35, 0.75] {
                h.cloud(
                    &[(x - 0.12, -2.0, 0.1), (x - 0.32, -2.12, 0.14), (x - 0.58, -2.16, 0.1)],
                    Tone::Smoke,
                );
                h.block(x - 0.07, -1.85, 0.14, 0.75, Tone::Coal);
                h.bit(
                    &[(x - 0.07, -1.75), (x - 0.14, -1.92), (x + 0.14, -1.92), (x + 0.07, -1.75)],
                    Tone::Gold,
                );
            }
            h.block(-0.2, -1.42, 0.42, 0.28, Tone::Wall);
            h.row((-0.08, -1.28), (0.1, -1.28), 2, 0.1, Tone::Blue);
            for (y, from, to) in [(-0.72, -0.75, 1.0), (-1.14, -0.65, 0.9)] {
                h.block(from, y, to - from, 0.42, Tone::Snow);
                h.row((from + 0.16, y + 0.22), (to - 0.16, y + 0.22), 7, 0.13, Tone::Blue);
                h.block(from - 0.08, y - 0.06, to - from + 0.16, 0.08, Tone::Roof);
            }
            h.poly(&[(-0.9, -0.3), (1.4, -0.34), (1.15, 0.12), (-0.9, 0.12)], Tone::Snow);
            h.line(&[(-0.86, -0.16), (1.3, -0.18)], 0.06, Tone::Roof);
            h.bar((1.2, -0.3), (1.2, -0.85), 0.04, Tone::Wood);
            h.pennant(1.2, -0.88, 0.25, Tone::Gold);
            let mut wheel = h.to(-1.1, -0.3, 1.0, 0.0);
            wheel.disc(0.0, 0.0, 0.48, Tone::Roof);
            wheel.disc(0.0, 0.0, 0.34, Tone::Wall);
            for i in 0..4 {
                wheel.to(0.0, 0.0, 1.0, i as f32 * 0.785).bar((-0.5, 0.0), (0.5, 0.0), 0.05, Tone::Roof);
            }
            wheel.disc(0.0, 0.0, 0.09, Tone::Gold);
            h.sea(-1.7, 1.55, 0.02);
        }
        // An ocean liner with four funnels.
        7 => {
            for i in 0..4 {
                let x = -0.85 + i as f32 * 0.52;
                h.cloud(&[(x - 0.16, -1.6, 0.09), (x - 0.34, -1.68, 0.12)], Tone::Smoke);
                h.poly(&[(x, -0.8), (x + 0.24, -0.8), (x + 0.16, -1.5), (x - 0.08, -1.5)], Tone::Autumn);
                h.plain(
                    &[(x - 0.05, -1.3), (x + 0.17, -1.3), (x + 0.15, -1.48), (x - 0.07, -1.48)],
                    Tone::Ink,
                );
            }
            h.mast(1.15, -0.5, -1.45);
            h.mast(-1.3, -0.5, -1.35);
            h.poly(&[(-1.1, -0.72), (0.95, -0.72), (0.95, -0.94), (-1.0, -0.94)], Tone::Snow);
            h.poly(&[(-1.35, -0.5), (1.15, -0.5), (1.1, -0.74), (-1.3, -0.74)], Tone::Snow);
            h.row((-0.9, -0.83), (0.82, -0.83), 12, 0.07, Tone::Blue);
            h.row((-1.15, -0.61), (1.0, -0.61), 15, 0.07, Tone::Blue);
            let hull = [(-1.72, -0.52), (1.78, -0.56), (1.6, 0.12), (-1.42, 0.12), (-1.6, -0.15)];
            h.poly(&hull, Tone::Coal);
            h.plain(&[(-1.52, -0.08), (1.63, -0.08), (1.6, 0.1), (-1.42, 0.1)], Tone::Roof);
            h.row((-1.45, -0.33), (1.5, -0.35), 18, 0.06, Tone::Gold);
            h.sea(-1.85, 1.85, 0.02);
        }
        // A freighter full of containers.
        8 => {
            h.block(-1.3, -1.4, 0.42, 0.95, Tone::Snow);
            h.block(-1.4, -1.5, 0.62, 0.22, Tone::Wall);
            h.row((-1.3, -1.39), (-0.88, -1.39), 4, 0.09, Tone::Blue);
            h.row((-1.2, -1.1), (-1.2, -0.7), 3, 0.09, Tone::Blue);
            h.block(-1.55, -1.2, 0.2, 0.7, Tone::Roof);
            let colors = [Tone::Roof, Tone::Blue, Tone::Gold, Tone::DarkLeaf, Tone::Autumn, Tone::Iron];
            for (i, stack) in [4, 3, 4, 3, 2].into_iter().enumerate() {
                for k in 0..stack {
                    let (x, y) = (-0.72 + i as f32 * 0.4, -0.72 - k as f32 * 0.22);
                    h.block(x, y, 0.38, 0.22, colors[(i * 2 + k * 5 + i * k) % 6]);
                    h.line(&[(x + 0.13, y + 0.05), (x + 0.13, y + 0.17)], FINE, Tone::Ink);
                    h.line(&[(x + 0.25, y + 0.05), (x + 0.25, y + 0.17)], FINE, Tone::Ink);
                }
            }
            h.mast(1.5, -0.55, -1.05);
            let hull = [(-1.72, -0.5), (1.3, -0.5), (1.4, -0.66), (1.85, -0.7), (1.55, 0.12), (-1.55, 0.12)];
            h.poly(&hull, Tone::DarkLeaf);
            h.plain(&[(-1.6, -0.1), (1.62, -0.1), (1.55, 0.1), (-1.55, 0.1)], Tone::Roof);
            h.rim(&hull);
            h.sea(-1.9, 1.9, 0.02);
        }
        // A ghostly wreck that hangs on a reef.
        _ => {
            h.stone(-0.95, -0.02, 0.42);
            let mut wreck = h.to(0.0, -0.2, 1.0, -0.24);
            wreck.bar((0.95, -0.55), (1.5, -0.9), 0.05, Tone::Coal);
            wreck.bar((-0.55, -0.4), (-0.6, -1.95), 0.07, Tone::Coal);
            wreck.bar((0.35, -0.4), (0.33, -1.3), 0.07, Tone::Coal);
            wreck.bar((0.33, -1.28), (0.95, -0.95), 0.06, Tone::Coal);
            let rag = [
                (-1.02, -1.7),
                (-0.14, -1.66),
                (-0.1, -1.1),
                (-0.22, -0.75),
                (-0.32, -1.05),
                (-0.5, -0.66),
                (-0.64, -1.0),
                (-0.84, -0.6),
                (-0.9, -0.95),
                (-1.12, -0.85),
            ];
            wreck.poly(&rag, Tone::Ice);
            wreck.bit(&[(-0.76, -1.45), (-0.5, -1.5), (-0.56, -1.2)], Tone::Coal);
            wreck.bar((-1.1, -1.7), (-0.05, -1.66), 0.05, Tone::Coal);
            wreck.poly(&[(0.35, -1.2), (0.85, -0.98), (0.7, -0.6), (0.58, -0.85), (0.42, -0.62)], Tone::Ice);
            let hull = [
                (-1.25, -0.95),
                (-0.72, -0.85),
                (-0.68, -0.5),
                (-0.3, -0.5),
                (-0.18, -0.34),
                (-0.02, -0.5),
                (0.55, -0.48),
                (1.25, -0.7),
                (0.85, 0.3),
                (-0.95, 0.3),
            ];
            wreck.poly(&hull, Tone::DarkRock);
            wreck.line(&[(-1.08, -0.35), (1.08, -0.28)], FINE, Tone::Ink);
            wreck.line(&[(-1.02, -0.1), (1.0, -0.05)], FINE, Tone::Ink);
            wreck.bit(&[(0.1, -0.3), (0.5, -0.36), (0.62, -0.1), (0.4, 0.1), (0.2, -0.02)], Tone::Ink);
            wreck.line(&[(0.3, -0.34), (0.32, 0.03)], 0.05, Tone::DarkRock);
            wreck.row((-1.02, -0.7), (-0.85, -0.68), 2, 0.1, Tone::Ice);
            h.stone(-0.35, 0.16, 0.34);
            h.stone(0.95, 0.06, 0.4);
            h.stone(0.4, 0.2, 0.26);
            h.sea(-1.5, 1.5, 0.2);
        }
    }
    p.done()
}

/// The sail of a junk: it stands on the origin and is 1 high.
fn junk_sail(h: &mut Hand) {
    let left = [(-0.3, 0.0), (-0.36, -0.22), (-0.38, -0.44), (-0.34, -0.66), (-0.2, -0.88)];
    let right = [(0.4, 0.0), (0.47, -0.25), (0.48, -0.5), (0.4, -0.74), (0.22, -1.0)];
    let edge: Vec<_> = left.iter().chain(right.iter().rev()).copied().collect();
    h.poly(&edge, Tone::Roof);
    let inner = right.map(|(x, y)| (x - 0.16, y));
    let side: Vec<_> = right.iter().chain(inner.iter().rev()).copied().collect();
    h.plain(&side, Tone::DarkEarth);
    for (a, b) in left.iter().zip(&right) {
        h.line(&[*a, *b], 0.04, Tone::Gold);
    }
    h.rim(&edge);
}
