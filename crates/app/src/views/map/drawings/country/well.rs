//! Where people and beasts get their water.

use super::pen::{Art, Pen};
use super::well_props::*;
use crate::theme::Tone;
use eframe::egui::{Vec2, pos2, vec2};

/// Water that falls from one place to another.
fn fall(p: &mut Pen, way: &[(f32, f32)], width: f32) {
    let way = soft(way);
    p.line(&way, width + W, Tone::Deep);
    p.line(&way, width, Tone::Shallow);
}
fn candle(p: &mut Pen, x: f32, y: f32) {
    solid(p, &Pen::block(x - 0.05, y - 0.22, 0.1, 0.22), Tone::Snow, x + 0.01, FINE);
    p.area(&pts(&[(x - 0.045, y - 0.28), (x, y - 0.44), (x + 0.045, y - 0.28), (x, y - 0.23)]), Tone::Lava);
}
/// A jug for the head or the shoulder.
fn jug(p: &mut Pen, x: f32, y: f32, s: f32) {
    let edge = [
        (-0.2, 0.0),
        (-0.42, -0.45),
        (-0.16, -0.78),
        (-0.22, -1.0),
        (0.22, -1.0),
        (0.16, -0.78),
        (0.42, -0.45),
        (0.2, 0.0),
    ];
    let edge: Vec<_> = edge.iter().map(|(a, b)| pos2(x + a * s, y + b * s)).collect();
    solid(p, &edge, Tone::Autumn, x + s * 0.12, FINE * 1.2);
}

pub fn well(n: usize) -> Art {
    let mut pen = Pen::new(201, n);
    let p = &mut pen;
    p.part = 0.55;
    match n {
        // A stone well under its roof.
        0 => {
            ground(p, 0.0, 0.08, 1.25, Tone::Meadow);
            drum(p, (0.0, 0.0), 0.78, 0.6, Tone::Rock, Tone::Ink);
            bricks(p, -0.72, 0.08, 1.3, 0.5, 3);
            bar(p, &[(-0.9, -1.2), (0.92, -1.2)], 0.08, Tone::Wood);
            line(p, &[(0.92, -1.2), (1.06, -1.2), (1.06, -0.98)], W, Tone::Ink);
            for x in [-0.66, 0.66] {
                bar(p, &[(x, -0.55), (x, -1.45)], 0.1, Tone::Wood);
            }
            line(p, &[(0.0, -1.2), (0.0, -0.9)], W, Tone::Ink);
            bucket(p, 0.0, -0.62, 0.26);
            form(p, &[(-1.05, -1.4), (1.05, -1.4), (0.68, -2.0), (-0.68, -2.0)], Tone::Roof, 0.5);
            line(p, &[(-0.9, -1.6), (-0.2, -1.6)], FINE, Tone::Ink);
            line(p, &[(-0.45, -1.8), (0.45, -1.8)], FINE, Tone::Ink);
        }
        // A draw well: a long pole with a stone at its end lifts the bucket.
        1 => {
            p.part = 0.7;
            ground(p, 0.0, 0.06, 1.3, Tone::Meadow);
            drum(p, (0.75, 0.0), 0.4, 0.34, Tone::Rock, Tone::Ink);
            bar(p, &[(-1.15, -0.55), (0.75, -1.95)], 0.09, Tone::Earth);
            bar(p, &[(-0.2, 0.05), (-0.2, -1.1), (-0.34, -1.42)], 0.13, Tone::Wood);
            bar(p, &[(-0.2, -1.1), (-0.06, -1.42)], 0.11, Tone::Wood);
            p.stone(pos2(-1.1, -0.5), 0.24, Tone::DarkRock);
            line(p, &[(0.74, -1.95), (0.74, -0.95)], FINE * 1.3, Tone::Ink);
            bucket(p, 0.74, -0.6, 0.28);
        }
        // The fountain of a town.
        2 => {
            p.part = 0.7;
            form(p, &[(-1.1, 0.0), (1.1, 0.0), (1.1, 0.14), (-1.1, 0.14)], Tone::Wall, 0.7);
            form(p, &[(-1.15, -0.4), (1.15, -0.4), (0.98, 0.0), (-0.98, 0.0)], Tone::Rock, 0.5);
            p.shape(&Pen::oval(pos2(0.0, -0.4), vec2(1.18, 0.17)), Tone::Wall, W);
            p.area(&Pen::oval(pos2(0.0, -0.4), vec2(1.02, 0.11)), Tone::Sea);
            form(p, &[(-0.13, -0.95), (0.13, -0.95), (0.2, -0.36), (-0.2, -0.36)], Tone::Wall, 0.04);
            for s in [-1.0, 1.0] {
                fall(p, &[(s * 0.5, -1.08), (s * 0.66, -0.95), (s * 0.72, -0.42)], 0.05);
            }
            let bowl = rounded(&[(-0.6, -1.14), (0.6, -1.14), (0.34, -0.88), (-0.34, -0.88)], 0.12);
            solid(p, &bowl, Tone::Rock, 0.25, W);
            form(p, &[(-0.09, -1.14), (0.09, -1.14), (0.07, -1.5), (-0.07, -1.5)], Tone::Wall, 0.03);
            for s in [-1.0, 1.0] {
                fall(p, &[(s * 0.04, -1.6), (s * 0.24, -1.82), (s * 0.4, -1.6), (s * 0.43, -1.18)], 0.05);
            }
            ball(p, 0.0, -1.58, (0.13, 0.13), Tone::Gold);
        }
        // A holy spring in its grotto.
        3 => {
            p.part = 0.7;
            let rock = [
                (-1.2, 0.1),
                (-1.12, -0.6),
                (-0.86, -1.1),
                (-0.5, -1.5),
                (0.05, -1.72),
                (0.55, -1.5),
                (0.92, -1.05),
                (1.14, -0.5),
                (1.2, 0.1),
            ];
            form(p, &rock, Tone::Rock, 0.72);
            p.area(
                &pts(&[
                    (-0.86, -1.1),
                    (-0.5, -1.5),
                    (0.05, -1.72),
                    (0.55, -1.5),
                    (0.2, -1.5),
                    (-0.1, -1.36),
                    (-0.4, -1.3),
                ]),
                Tone::Leaf,
            );
            line(p, &rock[2..6], W, Tone::Ink);
            p.shape(&arch(0.0, 0.05, 0.56, 0.62), Tone::Ink, W);
            p.ring(&arch(0.0, 0.05, 0.62, 0.6), 0.08, Tone::Wall);
            form(p, &[(-0.3, -0.4), (0.3, -0.4), (0.36, 0.05), (-0.36, 0.05)], Tone::DarkRock, 0.1);
            fall(p, &[(0.0, -0.44), (0.0, -0.2), (0.0, 0.2)], 0.13);
            sparkle(p, 0.0, -0.78, 0.25, Tone::Gold);
            pool(p, 0.0, 0.24, (0.95, 0.2));
            for x in [-0.95, -0.78, 0.82, 0.98] {
                candle(p, x, 0.14);
            }
        }
        // A hot spring: rings of colour, and steam.
        4 => {
            p.part = 0.65;
            let edge = p.blob(pos2(0.0, 0.0), vec2(1.25, 0.56), 0.14, 60);
            p.shape(&edge, Tone::Dune, W);
            for (k, color) in
                [(0.84, Tone::Autumn), (0.7, Tone::Gold), (0.55, Tone::Meadow), (0.42, Tone::Deep)]
            {
                let ring: Vec<_> = edge.iter().map(|q| pos2(q.x * k, q.y * k)).collect();
                p.area(&ring, color);
            }
            for (x, y, h) in [(-0.45, -0.05, 0.95), (0.02, -0.12, 1.2), (0.45, -0.02, 0.9)] {
                let way =
                    soft(&[(x, y), (x - 0.13, y - h * 0.33), (x + 0.12, y - h * 0.66), (x - 0.02, y - h)]);
                p.line(&way, 0.13, Tone::Soft);
                p.line(&way, 0.08, Tone::Foam);
            }
            p.stone(pos2(-1.1, 0.3), 0.2, Tone::Rock);
            p.stone(pos2(1.0, 0.38), 0.24, Tone::Rock);
        }
        // The pump of the village with its trough.
        5 => {
            block(p, -0.75, 0.08, 1.9, 0.1, Tone::Rock);
            line(p, &[(-0.3, -1.3), (-0.75, -1.45), (-1.0, -0.75)], 0.13, Tone::Ink);
            line(p, &[(-0.3, -1.3), (-0.73, -1.44), (-0.97, -0.8)], 0.05, Tone::Iron);
            block(p, -0.42, -0.02, 0.4, 0.14, Tone::DarkLeaf);
            block(p, -0.35, -0.16, 0.26, 1.16, Tone::DarkLeaf);
            block(p, -0.41, -0.72, 0.38, 0.1, Tone::DarkLeaf);
            block(p, -0.43, -1.3, 0.42, 0.13, Tone::DarkLeaf);
            ball(p, -0.22, -1.55, (0.12, 0.14), Tone::Gold);
            let spout = soft(&[(-0.08, -0.95), (0.22, -1.0), (0.38, -0.9), (0.4, -0.76)]);
            beam(p, &spout, 0.12, W * 0.8, Tone::DarkLeaf);
            fall(p, &[(0.4, -0.72), (0.41, -0.55), (0.41, -0.34)], 0.07);
            form(p, &[(0.02, -0.42), (1.12, -0.42), (1.02, -0.02), (0.12, -0.02)], Tone::Earth, 0.8);
            line(p, &[(0.08, -0.22), (1.06, -0.22)], FINE, Tone::Ink);
            p.area(&Pen::block(0.1, -0.46, 0.94, 0.07), Tone::Sea);
        }
        // A cistern: vaults with water below the ground, the well head above.
        6 => {
            p.part = 0.8;
            block(p, -1.25, 0.1, 2.5, 1.45, Tone::Rock);
            p.area(&Pen::block(-1.25, -1.47, 2.5, 0.14), Tone::Leaf);
            p.ring(&Pen::block(-1.25, -1.47, 2.5, 0.14), W, Tone::Ink);
            for x in [-0.8, 0.0, 0.8] {
                p.shape(&arch(x, 0.0, 0.33, 0.78), Tone::Ink, W);
                p.area(&Pen::block(x - 0.31, -0.42, 0.62, 0.42), Tone::Deep);
                line(p, &[(x - 0.2, -0.28), (x + 0.1, -0.28)], FINE, Tone::Foam);
                line(p, &[(x - 0.05, -0.14), (x + 0.22, -0.14)], FINE, Tone::Foam);
            }
            for x in [-0.4, 0.4] {
                block(p, x - 0.12, -0.72, 0.24, 0.09, Tone::Wall);
                block(p, x - 0.1, 0.1, 0.2, 0.12, Tone::Wall);
            }
            p.area(&Pen::block(-0.1, -1.4, 0.2, 0.34), Tone::Ink);
            line(p, &[(0.0, -1.9), (0.0, -0.75)], FINE, Tone::Sand);
            bucket(p, 0.0, -0.55, 0.2);
            drum(p, (0.0, -1.45), 0.36, 0.24, Tone::Wall, Tone::Ink);
            bar(p, &[(-0.3, -1.68), (-0.3, -2.05), (0.3, -2.05), (0.3, -1.68)], 0.06, Tone::Wood);
        }
        // A geyser.
        7 => {
            p.part = 0.7;
            ground(p, 0.0, 0.1, 1.2, Tone::Dune);
            let column = [
                (-0.14, -0.35),
                (-0.16, -1.2),
                (-0.5, -1.45),
                (-0.56, -1.75),
                (-0.3, -1.95),
                (-0.18, -2.3),
                (0.1, -2.42),
                (0.3, -2.2),
                (0.34, -1.95),
                (0.58, -1.75),
                (0.5, -1.42),
                (0.18, -1.2),
                (0.15, -0.35),
            ];
            solid(p, &super::edge::closed(&column), Tone::Shallow, 0.16, W);
            for (x, top) in [(-0.06, -2.0), (0.06, -1.7)] {
                line(p, &[(x, -0.45), (x, top)], 0.045, Tone::Snow);
            }
            for (x, y) in
                [(-0.72, -1.3), (-0.6, -1.0), (0.75, -1.35), (0.62, -1.0), (-0.45, -0.8), (0.44, -0.78)]
            {
                p.area(&Pen::oval(pos2(x, y), vec2(0.045, 0.07)), Tone::Deep);
            }
            let mound = [(-0.95, 0.1), (-0.6, -0.08), (-0.3, -0.42), (0.3, -0.42), (0.6, -0.1), (0.95, 0.1)];
            form(p, &mound, Tone::Autumn, 0.22);
            p.shape(&Pen::oval(pos2(0.0, -0.42), vec2(0.32, 0.07)), Tone::Deep, W * 0.8);
            pool(p, -0.75, 0.16, (0.36, 0.08));
        }
        // A wishing well that glows, a coin above it.
        8 => {
            ground(p, 0.0, 0.08, 1.15, Tone::Leaf);
            p.area(&pts(&[(-0.5, -0.5), (0.5, -0.5), (0.74, -1.4), (-0.74, -1.4)]), Tone::Sand);
            drum(p, (0.0, 0.0), 0.68, 0.5, Tone::Purple, Tone::Gold);
            bricks(p, -0.6, 0.08, 1.2, 0.45, 2);
            for s in [-1.0, 1.0] {
                beam(
                    p,
                    &soft(&[(s * 0.6, -0.48), (s * 0.78, -0.95), (s * 0.66, -1.4)]),
                    0.08,
                    W * 0.75,
                    Tone::Wood,
                );
            }
            let roof = soft(&[
                (-1.0, -1.32),
                (-0.5, -1.55),
                (-0.15, -1.95),
                (0.1, -2.4),
                (0.2, -1.95),
                (0.5, -1.55),
                (1.0, -1.32),
            ]);
            solid(p, &roof, Tone::Blue, 2.0, W);
            for (x, y) in [(-0.35, -1.5), (0.06, -1.85), (0.36, -1.48)] {
                sparkle(p, x, y, 0.1, Tone::Gold);
            }
            ball(p, 0.0, -0.95, (0.16, 0.16), Tone::Gold);
            for (x, y, r) in [(-0.34, -0.8, 0.1), (0.33, -1.12, 0.12), (-0.28, -1.2, 0.08)] {
                sparkle(p, x, y, r, Tone::Snow);
            }
            for (x, color) in
                [(-0.95, Tone::Lava), (-0.78, Tone::Gold), (0.82, Tone::Snow), (0.98, Tone::Lava)]
            {
                line(p, &[(x, 0.12), (x, -0.1)], FINE, Tone::Pine);
                dot(p, x, -0.14, 0.07, color);
            }
        }
        // A well in an oasis.
        9 => {
            p.part = 0.9;
            ground(p, 0.0, 0.12, 1.4, Tone::Sand);
            p.palm(pos2(-0.8, 0.05), 1.75, -0.08);
            p.palm(pos2(0.95, 0.0), 1.45, 0.1);
            pool(p, 0.3, 0.2, (0.85, 0.15));
            drum(p, (-0.2, 0.0), 0.42, 0.36, Tone::Dune, Tone::Ink);
            bar(p, &[(-0.5, -0.3), (-0.2, -1.05), (0.1, -0.3)], 0.06, Tone::Wood);
            line(p, &[(-0.2, -1.0), (-0.2, -0.7)], FINE, Tone::Ink);
            bucket(p, -0.2, -0.46, 0.2);
            for x in [0.95, 1.15] {
                p.tuft(pos2(x, 0.24), 0.28, Tone::DarkLeaf);
            }
        }
        // A dried well below a dead tree.
        10 => {
            p.part = 0.65;
            ground(p, 0.0, 0.1, 1.3, Tone::Dune);
            let trunk = soft(&[(0.85, 0.08), (0.78, -0.6), (0.9, -1.1), (0.7, -1.75)]);
            for way in [
                &[(0.82, -0.75), (0.5, -1.1), (0.2, -1.2)][..],
                &[(0.9, -1.05), (1.15, -1.35), (1.2, -1.7)],
                &[(0.5, -1.1), (0.42, -1.4)],
                &[(0.8, -1.4), (0.52, -1.6)],
            ] {
                line(p, way, 0.1, Tone::Ink);
                line(p, way, 0.04, Tone::DarkEarth);
            }
            beam(p, &trunk, 0.11, W * 0.7, Tone::DarkEarth);
            let ring = [
                (-1.0, 0.05),
                (-1.0, -0.5),
                (-0.78, -0.62),
                (-0.6, -0.4),
                (-0.4, -0.5),
                (-0.24, -0.22),
                (0.0, -0.3),
                (0.1, -0.14),
                (0.24, -0.16),
                (0.24, 0.05),
                (-0.38, 0.16),
            ];
            p.shape(&Pen::oval(pos2(-0.38, -0.34), vec2(0.6, 0.18)), Tone::Ink, W);
            form(p, &ring, Tone::Rock, -0.08);
            bricks(p, -0.95, 0.1, 0.9, 0.4, 2);
            p.stone(pos2(0.42, 0.08), 0.15, Tone::Rock);
            p.stone(pos2(-1.15, 0.14), 0.12, Tone::Rock);
            for way in [
                &[(0.05, 0.24), (0.3, 0.18), (0.5, 0.25), (0.75, 0.17)][..],
                &[(-0.6, 0.24), (-0.4, 0.2), (-0.2, 0.25)],
            ] {
                line(p, way, FINE, Tone::Ink);
            }
        }
        // A great wheel that lifts water into a channel.
        11 => {
            p.part = 0.85;
            river(p, -0.1, 0.0, 1.35, 0.32);
            for (a, b) in [(-0.62, -0.1), (0.42, -0.1)] {
                bar(p, &[(a, 0.12), (b, -0.95)], 0.1, Tone::Wood);
            }
            let middle = pos2(-0.1, -0.95);
            for i in 0..6 {
                let d = Vec2::angled(i as f32 / 6.0 * std::f32::consts::PI) * 0.9;
                p.line(&[middle - d, middle + d], W, Tone::Ink);
            }
            for (r, width) in [(0.92, 0.1), (0.5, 0.05)] {
                let ring = Pen::oval(middle, Vec2::splat(r));
                p.ring(&ring, width + W * 1.4, Tone::Ink);
                p.ring(&ring, width, Tone::Earth);
            }
            for i in 0..12 {
                let d = Vec2::angled(i as f32 / 12.0 * std::f32::consts::TAU);
                let q = middle + d * 1.02;
                solid(p, &Pen::block(q.x - 0.09, q.y - 0.09, 0.18, 0.18), Tone::Autumn, q.x + 0.02, FINE);
            }
            ball(p, -0.1, -0.95, (0.12, 0.12), Tone::Wood);
            for x in [0.95, 1.3] {
                bar(p, &[(x, 0.1), (x, -1.45)], 0.08, Tone::Wood);
            }
            block(p, 0.62, -1.42, 0.85, 0.16, Tone::Earth);
            plain(p, 0.65, -1.53, 0.8, 0.07, Tone::Sea);
        }
        // The end of an aqueduct: its water falls into a basin.
        12 => {
            p.part = 0.9;
            let top = pts(&[(-1.3, -1.72), (0.52, -1.72)]);
            arcade(p, &top, 0.05, &[(-0.88, 0.28, -1.0), (-0.1, 0.28, -1.0)], Tone::Wall);
            for (x, y) in [(-0.56, -1.42), (0.24, -1.4), (0.22, -0.9), (0.28, -0.5), (-1.2, -1.45)] {
                line(p, &[(x, y), (x + 0.14, y)], FINE, Tone::Soft);
            }
            block(p, -1.36, -1.66, 1.98, 0.14, Tone::Rock);
            plain(p, -1.3, -1.8, 1.85, 0.07, Tone::Sea);
            fall(p, &[(0.5, -1.8), (0.78, -1.72), (0.86, -1.4), (0.88, -0.35)], 0.14);
            form(p, &[(0.42, -0.4), (1.42, -0.4), (1.34, 0.05), (0.5, 0.05)], Tone::Rock, 1.15);
            plain(p, 0.48, -0.36, 0.88, 0.09, Tone::Sea);
            for x in [0.72, 1.05] {
                dot(p, x, -0.5, 0.05, Tone::Sea);
            }
        }
        // A bucket full of water.
        13 => {
            p.part = 0.4;
            let handle = soft(&[(-0.78, -1.3), (-0.55, -1.95), (0.0, -2.2), (0.55, -1.95), (0.78, -1.3)]);
            beam(p, &handle, 0.06, W * 0.8, Tone::Iron);
            form(p, &[(-0.85, -1.3), (0.85, -1.3), (0.62, 0.0), (-0.62, 0.0)], Tone::Earth, 0.38);
            for x in [-0.45, -0.1, 0.26, 0.56] {
                line(p, &[(x * 1.25, -1.2), (x * 0.95, -0.05)], FINE, Tone::Ink);
            }
            for (y, w) in [(-0.98, 0.82), (-0.28, 0.69)] {
                let hoop = [(-w, y), (w, y), (w - 0.03, y + 0.16), (0.03 - w, y + 0.16)];
                form(p, &hoop, Tone::Iron, 0.38);
            }
            p.shape(&Pen::oval(pos2(0.0, -1.3), vec2(0.86, 0.2)), Tone::Earth, W);
            p.shape(&Pen::oval(pos2(0.0, -1.27), vec2(0.72, 0.13)), Tone::Sea, FINE);
            line(p, &[(-0.4, -1.28), (0.05, -1.28)], FINE, Tone::Foam);
            dot(p, -0.78, -1.34, 0.07, Tone::Ink);
            dot(p, 0.78, -1.34, 0.07, Tone::Ink);
        }
        // A forgotten well deep in the wood.
        14 => {
            p.part = 0.9;
            ground(p, 0.0, 0.08, 1.35, Tone::Leaf);
            for (x, y, s) in [(-0.5, -0.2, 1.4), (0.5, -0.22, 1.5), (-1.05, 0.0, 1.55), (1.08, 0.0, 1.6)] {
                p.conifer(pos2(x, y), s, if y < -0.1 { Tone::Pine } else { Tone::DarkLeaf }, false);
            }
            drum(p, (0.0, 0.1), 0.56, 0.46, Tone::Rock, Tone::Ink);
            bricks(p, -0.5, 0.18, 1.0, 0.42, 2);
            form(p, &[(-0.66, -0.52), (-0.1, -0.66), (0.14, -0.4), (-0.44, -0.24)], Tone::Earth, 1.0);
            line(p, &[(-0.38, -0.58), (-0.16, -0.32)], FINE, Tone::Ink);
            let vine = soft(&[(0.5, -0.36), (0.36, -0.2), (0.4, 0.0), (0.24, 0.2)]);
            p.line(&vine, W, Tone::Pine);
            for (x, y) in [(0.46, -0.32), (0.32, -0.2), (0.44, -0.1), (0.32, 0.02), (0.38, 0.14), (0.22, 0.2)]
            {
                dot(p, x, y, 0.075, Tone::Leaf);
            }
            for x in [-0.72, 0.74] {
                p.tuft(pos2(x, 0.22), 0.3, Tone::Pine);
            }
        }
        // Women who carry water home.
        _ => {
            p.part = 0.7;
            ground(p, 0.0, 0.03, 1.35, Tone::Sand);
            let hair = Hat::Hair(Tone::Ink);
            person(p, (-0.72, 0.0), 1.35, Tone::Roof, &hair, [(-0.16, -0.72), (0.24, -0.08)]);
            jug(p, -0.72, -1.34, 0.5);
            person(p, (0.55, 0.0), 1.35, Tone::Blue, &hair, [(-0.3, -0.44), (0.3, -0.44)]);
            beam(p, &soft(&[(-0.02, -0.8), (0.55, -0.92), (1.12, -0.8)]), 0.06, W * 0.7, Tone::Earth);
            for x in [0.0, 1.1] {
                line(p, &[(x, -0.8), (x, -0.6)], FINE, Tone::Ink);
                bucket(p, x, -0.24, 0.32);
            }
        }
    }
    pen.done()
}
