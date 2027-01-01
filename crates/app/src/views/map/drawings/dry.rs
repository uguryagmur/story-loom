//! Sand, ice and stone: where little lives.

pub(super) mod canyon;
mod canyon_props;
pub(super) mod cave;
mod cave_dwellers;
pub(super) mod desert;
pub(super) mod ice;

use super::{
    edge::{self, closed},
    pen::{self, Art, Pen},
    signs,
};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};
use std::f32::consts::PI;

const O: Pos2 = Pos2::ZERO;

fn dune(p: &mut Pen, at: Pos2, w: f32, high: f32) {
    let top = at + vec2(w * 0.15, -high);
    let left = Pen::smooth(&[at - vec2(w, 0.0), at + vec2(-w * 0.4, -high * 0.45), top]);
    let right = Pen::smooth(&[top, at + vec2(w * 0.35, -high * 0.35), at + vec2(w, 0.0)]);
    let edge: Vec<_> = left.iter().chain(&right).copied().collect();
    p.area(&edge, Tone::Sand);
    let shade: Vec<_> = right.iter().copied().chain([at + vec2(w * 0.05, 0.0)]).collect();
    p.area(&shade, Tone::Dune);
    p.line(&edge, w * 0.03, Tone::Ink);
}

fn cactus(p: &mut Pen, at: Pos2, size: f32) {
    let q = |x: f32, y: f32| at + vec2(x, -y) * size;
    let ways = [
        vec![q(0.0, 0.0), q(0.0, 1.0)],
        vec![q(0.0, 0.35), q(0.28, 0.4), q(0.28, 0.75)],
        vec![q(0.0, 0.5), q(-0.26, 0.55), q(-0.26, 0.85)],
    ];
    for w in &ways {
        p.line(w, size * 0.2, Tone::Ink);
    }
    for w in &ways {
        p.line(w, size * 0.14, Tone::Leaf);
    }
}

pub fn desert(n: usize) -> Art {
    let mut p = Pen::new(31, n);
    match n {
        0 => dune(&mut p, O, 1.0, 0.5),
        1 => {
            for (x, y, w) in [(-0.5, -0.2, 0.6), (0.6, -0.15, 0.6), (0.0, 0.1, 0.75)] {
                dune(&mut p, pos2(x, y), w, w * 0.45);
            }
        }
        _ => {
            let r = vec2(1.0, [0.0, 0.0, 0.55, 0.8, 0.4, 0.6, 0.6, 0.55][n]);
            let edge = p.blob(O, r, 0.35, 90);
            p.area(&edge, Tone::Sand);
            for at in p.scatter(O, r * 0.8, [0, 0, 26, 30, 16, 14, 22, 18][n]) {
                p.area(&Pen::oval(at, vec2(0.01, 0.007)), Tone::Dune);
            }
            let dunes: &[(f32, f32, f32)] = match n {
                2 => &[(-0.42, -0.12, 0.36), (0.4, -0.16, 0.34), (0.02, 0.2, 0.42)],
                3 => &[
                    (-0.42, -0.34, 0.3),
                    (0.3, -0.42, 0.32),
                    (-0.1, -0.02, 0.38),
                    (0.58, 0.02, 0.28),
                    (-0.5, 0.36, 0.3),
                    (0.2, 0.44, 0.36),
                ],
                4 => &[(-0.55, 0.08, 0.3), (0.0, -0.04, 0.34), (0.52, 0.12, 0.32)],
                7 => &[(-0.48, -0.16, 0.32)],
                _ => &[],
            };
            for (x, y, w) in dunes {
                dune(&mut p, pos2(*x, *y), *w, w * 0.45);
            }
            match n {
                5 => {
                    // Water, and everything that lives from it.
                    let water = p.blob(pos2(0.0, 0.08), vec2(0.36, 0.15), 0.25, 40);
                    let green: Vec<_> =
                        water.iter().map(|w| pos2(0.0, 0.08) + (*w - pos2(0.0, 0.08)) * 1.35).collect();
                    p.area(&green, Tone::Leaf);
                    p.shape(&water, Tone::Sea, 0.014);
                    for (x, y, s) in [(-0.4, 0.04, 0.5), (0.36, 0.0, 0.56), (0.5, 0.16, 0.42)] {
                        p.palm(pos2(x, y), s, x * 0.3);
                    }
                }
                6 => {
                    for (x, y, s) in [(-0.45, 0.1, 0.52), (0.1, -0.08, 0.4), (0.48, 0.28, 0.5)] {
                        cactus(&mut p, pos2(x, y), s);
                    }
                    p.stone(pos2(-0.1, 0.28), 0.08, Tone::Earth);
                }
                7 => {
                    // Bones of something large.
                    for (ink, more) in [(Tone::Ink, 0.022), (Tone::Snow, 0.0)] {
                        for i in 0..5 {
                            let (x, high) = (0.12 + i as f32 * 0.13, 0.36 - 0.05 * (i as f32 - 1.0).abs());
                            let way = Pen::smooth(&[
                                pos2(x + 0.1, 0.24),
                                pos2(x + 0.1, 0.24 - high * 0.7),
                                pos2(x, 0.24 - high),
                            ]);
                            p.line(&way, 0.03 + more, ink);
                        }
                        p.line(&[pos2(0.08, -0.09), pos2(0.3, -0.13), pos2(0.74, 0.03)], 0.04 + more, ink);
                    }
                    let at = |x: f32, y: f32| pos2(x - 0.24, y + 0.12);
                    for (ink, width) in [(Tone::Ink, 0.055), (Tone::Snow, 0.03)] {
                        for s in [-1.0, 1.0] {
                            let horn = [at(s * 0.08, -0.03), at(s * 0.2, -0.05), at(s * 0.24, -0.17)];
                            p.line(&Pen::smooth(&horn), width, ink);
                        }
                    }
                    let skull = [
                        (-0.35, 0.08),
                        (-0.24, 0.04),
                        (-0.13, 0.08),
                        (-0.16, 0.2),
                        (-0.185, 0.32),
                        (-0.295, 0.32),
                        (-0.32, 0.2),
                    ];
                    p.shape(&closed(&skull), Tone::Snow, 0.014);
                    for s in [-1.0, 1.0] {
                        p.area(&Pen::oval(at(s * 0.045, 0.01), vec2(0.022, 0.028)), Tone::Ink);
                    }
                }
                _ => {}
            }
        }
    }
    p.done()
}

pub fn ice(n: usize) -> Art {
    let mut p = Pen::new(32, n);
    // A block of ice with its light and its dark side.
    let berg = |p: &mut Pen, at: Pos2, w: f32, high: f32| {
        let q = |x: f32, y: f32| at + vec2(x * w, -y * high);
        let edge =
            [q(0.0, 0.0), q(0.1, 0.45), q(0.3, 0.6), q(0.42, 1.0), q(0.62, 0.72), q(0.8, 0.66), q(1.0, 0.0)];
        p.area(&edge, Tone::Snow);
        p.area(&[q(0.42, 1.0), q(0.62, 0.72), q(0.6, 0.0), q(0.5, 0.4)], Tone::Ice);
        p.area(&[q(0.62, 0.72), q(0.8, 0.66), q(1.0, 0.0), q(0.6, 0.0)], Tone::Ice);
        p.ring(&edge, w * 0.02, Tone::Ink);
        p.line(&[q(0.3, 0.6), q(0.36, 0.25)], w * 0.012, Tone::Deep);
    };
    match n {
        0 => {
            p.area(&Pen::oval(pos2(0.5, 0.04), vec2(0.68, 0.12)), Tone::Shallow);
            berg(&mut p, O, 1.0, 0.85);
        }
        1 => {
            for (x, y, w, h) in [(0.1, -0.1, 0.5, 0.45), (0.95, -0.1, 0.6, 0.6), (0.4, 0.15, 0.7, 0.5)] {
                p.area(&Pen::oval(pos2(x + w / 2.0, y + 0.03), vec2(w * 0.66, 0.09)), Tone::Shallow);
                berg(&mut p, pos2(x, y), w, h);
            }
        }
        2 => {
            // Floes.
            for at in p.scatter(O, vec2(1.0, 0.5), 11) {
                let r = p.between(0.1, 0.2);
                let floe = p.blob(at, vec2(r, r * 0.55), 0.35, 8);
                let low: Vec<_> = floe.iter().map(|f| *f + vec2(0.0, 0.035)).collect();
                p.area(&low, Tone::Deep);
                p.shape(&floe, Tone::Snow, 0.01);
            }
        }
        3 | 4 => {
            // Snow on the ground, and on the trees.
            let r = vec2(1.0, [0.5, 0.75][n - 3]);
            let edge = p.blob(O, r, 0.35, 80);
            p.area(&edge, Tone::Snow);
            p.ring(&edge, 0.03, Tone::Ice);
            for at in p.scatter(O, r * 0.7, [9, 18][n - 3]) {
                if n == 3 {
                    let way: Vec<_> = (0..=8)
                        .map(|i| i as f32 / 8.0)
                        .map(|t| at + vec2(t * 0.24, -(t * PI).sin() * 0.05))
                        .collect();
                    p.line(&way, 0.012, Tone::Ice);
                } else {
                    p.conifer(at + vec2(0.0, 0.1), 0.42, Tone::DarkLeaf, true);
                }
            }
        }
        5 => {
            // A frozen lake with cracks.
            let edge = p.blob(O, vec2(1.0, 0.6), 0.25, 70);
            p.shape(&edge, Tone::Ice, 0.02);
            for (x, y) in [(-0.3, -0.1), (0.35, 0.12)] {
                for k in 0..5 {
                    let a = k as f32 * 1.26 + x;
                    let d = vec2(a.cos(), a.sin() * 0.6);
                    let from = pos2(x, y);
                    p.line(&[from, from + d * 0.14 + vec2(0.02, 0.02), from + d * 0.3], 0.012, Tone::Snow);
                }
            }
        }
        6 => {
            // A glacier comes down from its mountain between two others.
            p.peak(pos2(-0.62, -0.28), 1.2, 0.85, 0.75, [Tone::Rock, Tone::DarkRock]);
            let tongue = closed(&[
                (-0.34, -0.42),
                (-0.06, -0.52),
                (0.2, -0.46),
                (0.3, -0.24),
                (0.22, -0.04),
                (0.36, 0.14),
                (0.38, 0.32),
                (0.02, 0.42),
                (-0.36, 0.34),
                (-0.34, 0.12),
                (-0.24, -0.08),
                (-0.4, -0.24),
            ]);
            p.shape(&tongue, Tone::Ice, 0.018);
            p.peak(pos2(-1.14, 0.0), 0.95, 0.7, 0.5, [Tone::Rock, Tone::DarkRock]);
            p.peak(pos2(0.19, 0.0), 0.95, 0.62, 0.5, [Tone::Rock, Tone::DarkRock]);
            for (x, y, w) in [(0.0, -0.34, 0.2), (0.0, -0.12, 0.13), (0.01, 0.08, 0.2), (0.02, 0.24, 0.28)] {
                let way = [pos2(x - w, y), pos2(x, y + 0.05), pos2(x + w, y)];
                p.line(&Pen::smooth(&way), 0.014, Tone::Deep);
            }
        }
        _ => {
            for (x, high) in [(0.0, 0.6), (0.28, 1.0), (0.56, 0.78), (0.84, 0.5)] {
                let q = |a: f32, b: f32| pos2(x + a, -b * high);
                p.shape(
                    &[q(0.0, 0.0), q(0.02, 0.7), q(0.16, 1.0), q(0.28, 0.66), q(0.3, 0.0)],
                    Tone::Ice,
                    0.014,
                );
                p.area(&[q(0.02, 0.05), q(0.04, 0.68), q(0.15, 0.94), q(0.14, 0.05)], Tone::Snow);
            }
        }
    }
    p.done()
}

pub fn rocks(n: usize) -> Art {
    let mut p = Pen::new(33, n);
    let cave = |p: &mut Pen, color: Tone, mouth: f32| {
        let edge: Vec<_> = (0..=14)
            .map(|i| i as f32 / 14.0 * PI)
            .map(|a| pos2(-a.cos(), -a.sin() * 0.95) * p.between(0.94, 1.06))
            .collect();
        p.shape(&edge, color, 0.035);
        for (x, y) in [(-0.7, -0.35), (-0.45, -0.68), (0.5, -0.62), (0.74, -0.3)] {
            p.line(&[pos2(x, y), pos2(x * 0.9, y + 0.18)], 0.022, Tone::Ink);
        }
        let hole: Vec<_> =
            (0..=14).map(|i| i as f32 / 14.0 * PI).map(|a| pos2(-a.cos() * mouth, -a.sin() * 0.62)).collect();
        p.area(&hole, Tone::Ink);
    };
    match n {
        0 => cave(&mut p, Tone::Rock, 0.45),
        1 => {
            cave(&mut p, Tone::Earth, 0.55);
            // Teeth of stone.
            for x in [-0.3, -0.05, 0.2] {
                p.area(&[pos2(x, -0.56), pos2(x + 0.12, -0.56), pos2(x + 0.06, -0.3)], Tone::Earth);
            }
        }
        2 => {
            for (x, y, s) in [(-0.5, 0.0, 0.4), (0.45, -0.05, 0.34), (0.0, 0.2, 0.3)] {
                p.stone(pos2(x, y), s, Tone::Rock);
            }
        }
        3 => {
            p.part = 0.6;
            p.stone(O, 1.0, Tone::Rock);
            p.tuft(pos2(-0.8, 0.74), 0.22, Tone::DarkLeaf);
            p.tuft(pos2(0.72, 0.76), 0.18, Tone::DarkLeaf);
        }
        4 => {
            // Standing stones in a ring.
            for (x, y, h) in [
                (-0.55, -0.25, 0.5),
                (0.0, -0.35, 0.55),
                (0.55, -0.25, 0.5),
                (-0.85, 0.05, 0.55),
                (0.85, 0.05, 0.55),
                (-0.4, 0.3, 0.6),
                (0.4, 0.3, 0.6),
            ] {
                p.shape(
                    &[
                        pos2(x - 0.11, y),
                        pos2(x - 0.08, y - h),
                        pos2(x + 0.08, y - h * 1.05),
                        pos2(x + 0.12, y),
                    ],
                    Tone::Rock,
                    0.02,
                );
                p.area(
                    &[pos2(x + 0.03, y), pos2(x + 0.03, y - h), pos2(x + 0.08, y - h), pos2(x + 0.12, y)],
                    Tone::DarkRock,
                );
            }
        }
        _ => {
            for (x, w, h) in [(0.0, 0.3, 1.0), (0.42, 0.36, 1.5), (0.9, 0.28, 0.8)] {
                let q = |a: f32, b: f32| pos2(x + a * w, -b * h);
                p.shape(
                    &[
                        q(0.0, 0.0),
                        q(0.12, 0.5),
                        q(0.0, 0.8),
                        q(0.3, 1.0),
                        q(0.8, 0.95),
                        q(1.0, 0.7),
                        q(0.86, 0.4),
                        q(1.1, 0.0),
                    ],
                    Tone::Earth,
                    0.025,
                );
                for b in [0.3, 0.55, 0.75] {
                    p.line(&[q(0.14, b), q(0.86, b - 0.03)], 0.016, Tone::DarkEarth);
                }
            }
        }
    }
    p.done()
}
