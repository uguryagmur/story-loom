//! Mountains, volcanoes, hills and where the ground breaks off.

use super::{
    edge::closed,
    pen::{Art, Pen},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};
use std::f32::consts::PI;

const ROCK: [Tone; 2] = [Tone::Rock, Tone::DarkRock];
const EARTH: [Tone; 2] = [Tone::Earth, Tone::DarkEarth];

/// Left foot, width, height, and how much of it is white.
type Peak = (f32, f32, f32, f32, f32);

pub fn mountain(n: usize) -> Art {
    let mut p = Pen::new(11, n);
    // Left foot, width, height, snow; the farthest first.
    let (peaks, colors): (&[Peak], _) = [
        (&[(0.0, 0.0, 1.0, 0.95, 0.35)][..], ROCK),
        (&[(0.0, 0.0, 1.0, 0.62, 0.0)][..], EARTH),
        (&[(0.45, -0.04, 0.9, 0.7, 0.3), (0.0, 0.0, 1.0, 1.0, 0.35)][..], ROCK),
        (&[(0.0, -0.05, 0.9, 0.75, 0.3), (1.1, -0.05, 0.9, 0.7, 0.3), (0.5, 0.0, 1.0, 1.05, 0.35)][..], ROCK),
        (&[(0.0, 0.0, 0.62, 1.15, 0.4)][..], ROCK),
        (&[(0.0, -0.06, 0.8, 0.5, 0.0), (1.1, -0.06, 0.9, 0.6, 0.0), (0.5, 0.0, 0.9, 0.72, 0.0)][..], EARTH),
        (
            &[
                (0.3, -0.1, 0.8, 0.75, 0.3),
                (1.0, -0.1, 0.9, 0.95, 0.35),
                (1.8, -0.1, 0.8, 0.7, 0.3),
                (0.0, 0.0, 0.8, 0.55, 0.2),
                (0.75, 0.0, 0.8, 0.6, 0.2),
                (1.5, 0.0, 0.9, 0.65, 0.25),
            ][..],
            ROCK,
        ),
        (
            &[(0.35, -0.03, 0.42, 0.95, 0.3), (0.0, 0.0, 0.5, 0.75, 0.25), (0.62, 0.0, 0.5, 0.85, 0.3)][..],
            ROCK,
        ),
        (&[(0.0, 0.0, 1.0, 0.85, 0.62)][..], [Tone::Ice, Tone::DarkRock]),
        (&[][..], EARTH),
    ][n];
    for (x, y, w, h, snow) in peaks {
        p.peak(pos2(*x, *y), *w, *h, *snow, colors);
    }
    if peaks.is_empty() {
        // A table: steep sides and a flat top.
        let side = [(0.0, 0.0), (0.16, -0.4), (0.24, -0.62), (0.9, -0.64), (1.0, -0.4), (1.2, 0.0)];
        let side = side.map(|(x, y)| pos2(x, y));
        p.shape(&side, Tone::Earth, 0.018);
        p.area(&[pos2(0.9, -0.64), side[4], side[5], pos2(0.84, 0.0)], Tone::DarkEarth);
        for (x, y) in [(0.3, -0.5), (0.45, -0.54), (0.6, -0.5), (0.74, -0.55)] {
            p.line(&[pos2(x, y), pos2(x - 0.03, y + 0.3)], 0.012, Tone::Ink);
        }
        p.shape(&Pen::oval(pos2(0.57, -0.63), vec2(0.34, 0.05)), Tone::Meadow, 0.012);
    }
    p.done()
}

pub fn volcano(n: usize) -> Art {
    let mut p = Pen::new(12, n);
    let smoke = |p: &mut Pen, x: f32, y: f32, size: f32, puffs: usize, color: Tone| {
        for i in (0..puffs).rev() {
            let t = i as f32 / puffs as f32;
            let at = pos2(x + (t * 5.0).sin() * 0.14 * size + t * 0.3 * size, y - t * 0.9 * size);
            let r = size * (0.09 + 0.15 * t);
            let edge = p.blob(at, vec2(r, r * 0.85), 0.2, 26);
            p.shape(&edge, color, 0.01);
        }
    };
    let cone = |p: &mut Pen, x: f32, y: f32, w: f32, h: f32, colors: [Tone; 2], crater: Tone| {
        let at = |a: f32, b: f32| pos2(x + a * w, y - b * h);
        let left: Vec<_> = (0..=8).map(|i| i as f32 / 8.0).map(|t| at(0.37 * t.powf(0.72), t)).collect();
        let right: Vec<_> =
            (0..=8).rev().map(|i| i as f32 / 8.0).map(|t| at(1.0 - 0.37 * t.powf(0.72), t)).collect();
        let edge: Vec<_> = left.iter().chain(&right).copied().collect();
        p.area(&edge, colors[0]);
        for i in 0..8 {
            let inner =
                |i: usize| at(0.58 + 0.04 * (i as f32 * 1.9).sin() + 0.012 * i as f32, 1.0 - i as f32 / 8.0);
            p.area(&[right[i], right[i + 1], inner(i + 1), inner(i)], colors[1]);
        }
        for (a, b) in [(0.27, 0.38), (0.36, 0.62), (0.45, 0.3), (0.24, 0.2)] {
            p.line(&[at(a, b), at(a - 0.04, b - 0.14)], w * 0.01, Tone::Ink);
        }
        p.ring(&edge, w * 0.015, Tone::Ink);
        p.shape(&Pen::oval(at(0.5, 1.0), vec2(0.13 * w, 0.05 * h)), crater, w * 0.014);
    };
    let flow = |p: &mut Pen, way: &[(f32, f32)], width: f32| {
        let way: Vec<_> = way.iter().map(|(x, y)| pos2(*x, -*y)).collect();
        let way = Pen::smooth(&way);
        p.line(&way, width, Tone::Lava);
        p.line(&way, width * 0.35, Tone::Gold);
    };
    match n {
        0 => cone(&mut p, 0.0, 0.0, 1.2, 0.75, EARTH, Tone::DarkEarth),
        1 => {
            smoke(&mut p, 0.6, -0.85, 0.8, 6, Tone::Smoke);
            cone(&mut p, 0.0, 0.0, 1.2, 0.8, ROCK, Tone::DarkEarth);
        }
        2 => {
            smoke(&mut p, 0.55, -1.0, 1.0, 7, Tone::DarkRock);
            for (x, y) in [(0.3, 1.25), (0.45, 1.4), (0.75, 1.35), (0.88, 1.15)] {
                p.line(&[pos2(0.6, -0.85), pos2((x + 0.6) / 2.0, -y), pos2(x, -y + 0.1)], 0.025, Tone::Lava);
                p.stone(pos2(x, -y + 0.1), 0.035, Tone::DarkEarth);
            }
            cone(&mut p, 0.0, 0.0, 1.2, 0.85, [Tone::DarkEarth, Tone::DarkRock], Tone::Lava);
            flow(&mut p, &[(0.55, 0.84), (0.48, 0.6), (0.5, 0.4), (0.38, 0.15), (0.34, 0.0)], 0.06);
            flow(&mut p, &[(0.66, 0.84), (0.74, 0.55), (0.72, 0.3), (0.84, 0.05)], 0.05);
        }
        3 => {
            // An island of its own.
            let sea = p.blob(pos2(0.6, 0.02), vec2(0.98, 0.3), 0.2, 60);
            p.area(&sea, Tone::Shallow);
            let beach = p.blob(pos2(0.6, 0.02), vec2(0.8, 0.2), 0.2, 60);
            p.shape(&beach, Tone::Sand, 0.014);
            smoke(&mut p, 0.6, -0.72, 0.6, 5, Tone::Smoke);
            cone(&mut p, 0.05, 0.05, 1.1, 0.75, EARTH, Tone::Lava);
            p.palm(pos2(0.05, 0.12), 0.3, -0.1);
            p.palm(pos2(1.18, 0.12), 0.34, 0.1);
        }
        4 => {
            // A wide crater with a lake in it.
            let side = [(0.0, 0.0), (0.2, -0.3), (0.3, -0.5), (1.1, -0.5), (1.2, -0.3), (1.4, 0.0)];
            p.shape(&side.map(|(x, y)| pos2(x, y)), Tone::Rock, 0.016);
            p.area(&[pos2(1.1, -0.5), pos2(1.2, -0.3), pos2(1.4, 0.0), pos2(1.0, 0.0)], Tone::DarkRock);
            p.shape(&Pen::oval(pos2(0.7, -0.5), vec2(0.41, 0.12)), Tone::DarkRock, 0.016);
            p.shape(&Pen::oval(pos2(0.7, -0.47), vec2(0.32, 0.075)), Tone::Sea, 0.01);
        }
        5 => {
            smoke(&mut p, 1.25, -0.6, 0.55, 5, Tone::Smoke);
            cone(&mut p, 0.75, -0.03, 1.0, 0.58, EARTH, Tone::DarkEarth);
            cone(&mut p, 0.0, 0.0, 1.15, 0.85, ROCK, Tone::Lava);
            flow(&mut p, &[(0.55, 0.84), (0.6, 0.55), (0.5, 0.3), (0.55, 0.0)], 0.05);
        }
        _ => {
            cone(&mut p, 0.0, 0.0, 1.5, 1.0, ROCK, Tone::DarkEarth);
            let cap = [
                (0.56, 1.0),
                (0.94, 1.0),
                (1.04, 0.78),
                (0.96, 0.66),
                (0.86, 0.75),
                (0.76, 0.6),
                (0.66, 0.74),
                (0.54, 0.66),
                (0.46, 0.8),
            ];
            let cap = cap.map(|(x, y)| pos2(x, -y));
            p.area(&cap, Tone::Snow);
            p.line(&cap[2..], 0.01, Tone::Soft);
            p.shape(&Pen::oval(pos2(0.75, -1.0), vec2(0.195, 0.05)), Tone::DarkEarth, 0.02);
        }
    }
    p.done()
}

pub fn hill(n: usize) -> Art {
    let mut p = Pen::new(13, n);
    let (hills, color): (&[(f32, f32, f32, f32)], Tone) = [
        (&[(0.0, 0.0, 0.5, 0.45)][..], Tone::Leaf),
        (&[(0.45, -0.05, 0.45, 0.4), (-0.1, 0.0, 0.55, 0.5)][..], Tone::Leaf),
        (&[(0.0, -0.1, 0.5, 0.42), (0.85, -0.1, 0.45, 0.36), (0.42, 0.0, 0.5, 0.36)][..], Tone::Meadow),
        (&[(0.0, 0.0, 0.9, 0.3)][..], Tone::Meadow),
        (
            &[
                (0.0, -0.14, 0.4, 0.3),
                (0.7, -0.14, 0.42, 0.34),
                (1.4, -0.14, 0.4, 0.28),
                (0.35, 0.0, 0.42, 0.28),
                (1.05, 0.0, 0.42, 0.3),
            ][..],
            Tone::Leaf,
        ),
        (&[(0.6, -0.05, 0.5, 0.35), (0.0, 0.0, 0.6, 0.42)][..], Tone::Dune),
        (&[(0.0, 0.0, 0.7, 0.45)][..], Tone::Meadow),
    ][n];
    for (x, y, w, h) in hills {
        let at = |t: f32| pos2(x - w * (t * PI).cos(), y - h * (t * PI).sin().max(0.0).powf(0.8));
        let edge: Vec<_> = (0..=22).map(|i| at(i as f32 / 22.0)).collect();
        p.area(&edge, color);
        p.line(&edge, 0.022, Tone::Ink);
        for i in 0..5 {
            let t = 0.6 + i as f32 * 0.07;
            let from = pos2(*x, *y) + (at(t) - pos2(*x, *y)) * 0.86;
            p.line(&[from, from + vec2(-0.05 * w, 0.28 * h)], 0.012, Tone::Ink);
        }
    }
    if n == 6 {
        for (x, y) in [(-0.3, -0.3), (0.05, -0.4), (0.3, -0.28)] {
            p.leafy(pos2(x, y), 0.34, Tone::DarkLeaf);
        }
    }
    p.done()
}

pub fn canyon(n: usize) -> Art {
    let mut p = Pen::new(14, n);
    // A cliff along a line of its upper edge.
    let cliff = |p: &mut Pen, way: &[Pos2], high: f32, colors: [Tone; 2], top: Tone| {
        // It grows out of the ground and goes down into it again.
        let (from, all) = (way[0].x, way[way.len() - 1].x - way[0].x);
        let far = |a: Pos2| (1.0 - ((a.x - from) / all * 2.0 - 1.0).powi(4)).max(0.0);
        let down = |a: Pos2| vec2(0.0, high * far(a) + 0.02);
        let back: Vec<_> = way.iter().rev().map(|a| *a - vec2(0.0, 0.03 + 0.11 * far(*a))).collect();
        p.area(&[way, &back[..]].concat(), top);
        for (i, w) in way.windows(2).enumerate() {
            let lit = w[1].y >= w[0].y;
            p.area(&[w[0], w[1], w[1] + down(w[1]), w[0] + down(w[0])], colors[usize::from(!lit)]);
            p.line(&[w[0], w[0] + down(w[0]) * [0.9, 0.5, 0.7][i % 3]], 0.012, Tone::Ink);
        }
        p.line(way, 0.022, Tone::Ink);
        let foot: Vec<_> = way.iter().map(|a| *a + down(*a)).collect();
        p.line(&foot, 0.012, Tone::Ink);
    };
    match n {
        0..=2 => {
            let (count, high, bend) = [(11, 0.3, 0.06), (9, 0.55, 0.12), (15, 0.22, 0.2)][n];
            let way: Vec<_> = (0..=count)
                .map(|i| i as f32 / count as f32)
                .map(|t| pos2(t * 2.0, (t * PI).sin() * bend * 2.0 + p.between(-0.05, 0.05)))
                .collect();
            let (colors, top) = [(ROCK, Tone::Meadow), (EARTH, Tone::Sand), (EARTH, Tone::Meadow)][n];
            cliff(&mut p, &way, high, colors, top);
        }
        3 | 4 => {
            // A river deep between two walls.
            let bend = [0.1, 0.24][n - 3];
            let way: Vec<_> = (0..=14)
                .map(|i| i as f32 / 14.0)
                .map(|t| pos2(t * 2.0, (t * 7.0).sin() * bend + p.between(-0.03, 0.03)))
                .collect();
            cliff(&mut p, &way, 0.3, EARTH, Tone::Sand);
            let down = |by: f32| -> Vec<Pos2> { way.iter().map(|a| *a + vec2(0.0, by)).collect() };
            p.line(&down(0.37), 0.17, Tone::Ink);
            p.line(&down(0.37), 0.14, Tone::Sea);
            p.line(&down(0.36), 0.02, Tone::Foam);
            p.line(&down(0.47), 0.09, Tone::Sand);
            p.line(&down(0.44), 0.02, Tone::Ink);
            p.line(&down(0.52), 0.014, Tone::Ink);
        }
        _ => {
            // An arch of rock.
            let edge = closed(&[
                (-1.1, 0.0),
                (-0.98, -0.4),
                (-1.0, -0.75),
                (-0.66, -1.0),
                (-0.2, -0.96),
                (0.25, -1.08),
                (0.75, -0.9),
                (0.9, -0.5),
                (1.0, -0.2),
                (1.15, 0.0),
                (0.85, 0.03),
                (0.5, 0.0),
                (0.52, -0.3),
                (0.36, -0.56),
                (0.0, -0.66),
                (-0.36, -0.52),
                (-0.5, -0.25),
                (-0.46, 0.0),
                (-0.8, 0.03),
            ]);
            p.area(&edge, Tone::Earth);
            p.area(
                &closed(&[
                    (0.75, -0.88),
                    (0.9, -0.5),
                    (1.0, -0.2),
                    (1.12, -0.01),
                    (0.85, 0.02),
                    (0.52, -0.01),
                    (0.54, -0.3),
                    (0.38, -0.56),
                    (0.55, -0.7),
                ]),
                Tone::DarkEarth,
            );
            for (x, y, far) in
                [(-0.9, -0.62, 0.36), (-0.55, -0.82, 0.5), (0.1, -0.86, 0.42), (-0.86, -0.3, 0.26)]
            {
                let way = [pos2(x, y), pos2(x + far * 0.5, y - 0.04), pos2(x + far, y + 0.02)];
                p.line(&way, 0.016, Tone::DarkEarth);
            }
            p.ring(&edge, 0.028, Tone::Ink);
            p.tuft(pos2(-0.62, 0.02), 0.12, Tone::DarkLeaf);
            p.tuft(pos2(0.68, 0.04), 0.12, Tone::DarkLeaf);
            p.stone(pos2(1.22, 0.0), 0.12, Tone::Earth);
        }
    }
    p.done()
}
