//! Land in the sea, from continents down to rocks and reefs.

pub(super) mod continent;
mod continent_props;
pub(super) mod hill;
pub(super) mod island;
pub(super) mod mountain;
pub(super) mod volcano;

use super::{
    edge::{self, closed, rugged, within},
    pen::{self, Art, Pen, Tree, shade},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};

const O: Pos2 = Pos2::ZERO;

pub fn continent(n: usize) -> Art {
    let mut p = Pen::new(2, n);
    let (outline, color): (&[(f32, f32)], Tone) = [
        // A gulf from the south and a cape in the east.
        (
            &[
                (-1.0, -0.1),
                (-0.85, -0.45),
                (-0.5, -0.62),
                (-0.2, -0.48),
                (0.1, -0.68),
                (0.5, -0.6),
                (0.68, -0.34),
                (1.0, -0.25),
                (0.86, 0.0),
                (0.68, 0.14),
                (0.7, 0.4),
                (0.45, 0.62),
                (0.2, 0.5),
                (0.12, 0.2),
                (-0.08, 0.14),
                (-0.2, 0.45),
                (-0.5, 0.6),
                (-0.75, 0.35),
            ][..],
            Tone::Land,
        ),
        // Two lands and the narrow way between them.
        (
            &[
                (-0.6, -1.0),
                (-0.1, -0.9),
                (0.35, -1.02),
                (0.62, -0.72),
                (0.36, -0.52),
                (0.3, -0.27),
                (0.05, -0.14),
                (0.1, 0.05),
                (0.42, 0.15),
                (0.6, 0.4),
                (0.35, 0.72),
                (0.16, 1.1),
                (0.0, 0.95),
                (-0.1, 0.5),
                (-0.2, 0.2),
                (-0.13, 0.0),
                (-0.35, -0.2),
                (-0.5, -0.5),
                (-0.84, -0.7),
            ],
            Tone::Meadow,
        ),
        // Around an inner sea.
        (
            &[
                (-1.0, 0.3),
                (-0.95, -0.1),
                (-0.6, -0.45),
                (-0.1, -0.56),
                (0.45, -0.5),
                (0.9, -0.2),
                (1.0, 0.25),
                (0.8, 0.5),
                (0.65, 0.25),
                (0.5, -0.02),
                (0.15, -0.12),
                (-0.2, -0.1),
                (-0.5, 0.1),
                (-0.6, 0.45),
                (-0.85, 0.55),
            ],
            Tone::Land,
        ),
        // Large and nearly round.
        (
            &[
                (-0.95, 0.1),
                (-0.9, -0.4),
                (-0.6, -0.72),
                (-0.35, -0.6),
                (-0.12, -0.88),
                (0.35, -0.9),
                (0.72, -0.62),
                (0.7, -0.3),
                (1.0, -0.05),
                (0.9, 0.4),
                (0.6, 0.55),
                (0.55, 0.85),
                (0.1, 0.9),
                (-0.05, 0.65),
                (-0.3, 0.85),
                (-0.7, 0.7),
            ],
            Tone::Meadow,
        ),
        // A long arm into the warm south.
        (
            &[
                (-1.0, -0.5),
                (-0.6, -0.8),
                (0.0, -0.7),
                (0.5, -0.86),
                (0.95, -0.6),
                (0.7, -0.3),
                (0.35, -0.24),
                (0.42, 0.05),
                (0.66, 0.33),
                (0.92, 0.5),
                (0.75, 0.72),
                (0.48, 0.6),
                (0.22, 0.3),
                (0.0, 0.0),
                (-0.15, -0.12),
                (-0.35, 0.12),
                (-0.6, 0.27),
                (-0.76, 0.0),
            ],
            Tone::Land,
        ),
        // Dry and pointed.
        (
            &[
                (-0.6, -0.8),
                (-0.1, -1.0),
                (0.35, -0.85),
                (0.5, -0.5),
                (0.86, -0.3),
                (0.55, -0.05),
                (0.4, 0.3),
                (0.46, 0.6),
                (0.1, 1.0),
                (-0.1, 0.8),
                (-0.14, 0.4),
                (-0.25, 0.06),
                (-0.6, 0.02),
                (-0.82, -0.35),
            ],
            Tone::Sand,
        ),
        // With large islands before its coast.
        (
            &[
                (-1.0, 0.0),
                (-0.72, -0.4),
                (-0.3, -0.33),
                (-0.05, -0.56),
                (0.24, -0.38),
                (0.2, -0.05),
                (0.4, 0.2),
                (0.1, 0.46),
                (-0.2, 0.3),
                (-0.5, 0.46),
                (-0.82, 0.3),
            ],
            Tone::Meadow,
        ),
        // Under snow.
        (
            &[
                (-1.0, -0.05),
                (-0.7, -0.3),
                (-0.75, -0.6),
                (-0.3, -0.52),
                (0.05, -0.75),
                (0.5, -0.55),
                (0.9, -0.5),
                (0.85, -0.1),
                (1.0, 0.25),
                (0.6, 0.3),
                (0.4, 0.62),
                (0.05, 0.42),
                (-0.35, 0.66),
                (-0.5, 0.3),
                (-0.85, 0.35),
            ],
            Tone::Snow,
        ),
    ][n];
    let mut lands = vec![closed(outline)];
    if n == 6 {
        for (x, y, r) in [(0.66, -0.3, 0.2), (0.78, 0.18, 0.24), (0.5, 0.52, 0.12)] {
            lands.push(p.blob(pos2(x, y), vec2(r, r * 0.75), 0.5, 26));
        }
    }
    let mut edges = vec![];
    for soft in &lands {
        edges.push(rugged(&mut p, soft, if color == Tone::Snow { 0.05 } else { 0.07 } * soft_size(soft)));
    }
    shallows(&mut p, &edges, 0.01);
    edges.iter().for_each(|edge| shore(&mut p, edge, color, 0.008));
    for at in p.scatter(pos2(-0.1, -0.3), vec2(0.5, 0.18), 7) {
        p.tuft(at, 0.022, if color == Tone::Snow { Tone::Ice } else { Tone::Soft });
    }
    p.done()
}

/// Small islands have small bays.
fn soft_size(edge: &[Pos2]) -> f32 {
    Rect::from_points(edge).width().min(1.0)
}

/// Shallow water around lands, with a line in it like on old charts.
fn shallows(p: &mut Pen, lands: &[Vec<Pos2>], width: f32) {
    for (wide, color) in [(15.0, Tone::Shallow), (9.0, Tone::Sea), (7.8, Tone::Shallow)] {
        lands.iter().for_each(|edge| p.ring(edge, width * wide, color));
    }
}
/// Land to its coast: darker where it ends, and a line of ink.
fn shore(p: &mut Pen, edge: &[Pos2], color: Tone, width: f32) {
    p.under(edge, color);
    let rim = if color == Tone::Land { Tone::Dune } else { shade(color) };
    p.ring(&within(edge, 1.6 * width), 2.4 * width, rim);
    p.ring(edge, width, Tone::Ink);
}
/// A whole land in the sea.
fn land(p: &mut Pen, edge: &[Pos2], color: Tone, width: f32) {
    shallows(p, &[edge.to_vec()], width);
    shore(p, edge, color, width);
}

/// An island with a beach, green inside.
pub fn isle(p: &mut Pen, at: Pos2, r: Vec2, rough: f32, inside: Tone) {
    let edge = p.blob(at, r, rough, 80);
    let size = r.max_elem();
    let scale = |far: f32| -> Vec<Pos2> { edge.iter().map(|e| at + (*e - at) * far).collect() };
    p.area(&scale(1.16), Tone::Shallow);
    p.ring(&scale(1.09), size * 0.008, Tone::Sea);
    p.area(&edge, Tone::Sand);
    p.ring(&edge, size * 0.022, Tone::Ink);
    p.area(&scale(0.8), inside);
}

pub fn island(n: usize) -> Art {
    let mut p = Pen::new(3, n);
    match n {
        0 => {
            isle(&mut p, O, vec2(1.0, 0.72), 0.3, Tone::Meadow);
            p.leafy(pos2(-0.3, 0.1), 0.4, Tone::Leaf);
            p.leafy(pos2(0.2, 0.2), 0.48, Tone::DarkLeaf);
        }
        1 => {
            isle(&mut p, O, vec2(1.0, 0.45), 0.2, Tone::Sand);
            p.palm(pos2(-0.1, 0.1), 0.8, 0.18);
            p.palm(pos2(0.1, 0.16), 0.6, -0.15);
        }
        2 => {
            isle(&mut p, O, vec2(1.0, 0.8), 0.5, Tone::Meadow);
            p.peak(pos2(-0.55, 0.25), 1.0, 0.9, 0.3, [Tone::Rock, Tone::DarkRock]);
            p.conifer(pos2(0.45, 0.35), 0.35, Tone::DarkLeaf, false);
            p.conifer(pos2(-0.5, 0.4), 0.3, Tone::DarkLeaf, false);
        }
        3 => {
            // A ring of sand around still water.
            let edge = p.blob(O, vec2(1.0, 0.75), 0.25, 80);
            land(&mut p, &edge, Tone::Sand, 0.02);
            let inner: Vec<_> = edge.iter().map(|e| (e.to_vec2() * 0.68).to_pos2()).collect();
            p.shape(&inner, Tone::Shallow, 0.012);
            p.waves(O, vec2(0.4, 0.3), 4, 0.1, Tone::Foam);
            p.palm(pos2(-0.78, 0.1), 0.4, -0.1);
            p.palm(pos2(0.76, 0.2), 0.45, 0.14);
        }
        4 => {
            for (x, y, s) in
                [(-0.8, -0.3, 0.42), (0.1, -0.45, 0.3), (0.8, -0.1, 0.4), (-0.3, 0.3, 0.46), (0.5, 0.5, 0.26)]
            {
                isle(&mut p, pos2(x, y), vec2(s, s * 0.7), 0.4, Tone::Meadow);
            }
        }
        5 => {
            isle(&mut p, O, vec2(1.0, 0.3), 0.35, Tone::Meadow);
            for x in [-0.55, -0.2, 0.15, 0.5] {
                p.conifer(pos2(x, 0.06), 0.28, Tone::DarkLeaf, false);
            }
        }
        6 => {
            let edge = p.blob(O, vec2(1.0, 0.85), 0.7, 110);
            land(&mut p, &edge, Tone::Meadow, 0.016);
            p.wood(pos2(-0.02, -0.05), vec2(0.42, 0.32), 22, 0.27, Tone::Leaf, |i| {
                Tree::Leafy([Tone::Leaf, Tone::DarkLeaf][i % 2])
            });
        }
        7 => {
            isle(&mut p, O, vec2(0.6, 1.0), 0.45, Tone::Meadow);
            p.peak(pos2(-0.3, -0.05), 0.6, 0.5, 0.0, [Tone::Earth, Tone::DarkEarth]);
            p.leafy(pos2(0.05, 0.55), 0.3, Tone::Leaf);
        }
        8 => {
            // Bare rocks.
            let edge = p.blob(O, vec2(1.0, 0.6), 0.4, 60);
            land(&mut p, &edge, Tone::Rock, 0.02);
            p.peak(pos2(-0.6, 0.2), 0.7, 0.7, 0.0, [Tone::Rock, Tone::DarkRock]);
            p.peak(pos2(-0.05, 0.3), 0.6, 0.5, 0.0, [Tone::Rock, Tone::DarkRock]);
        }
        _ => {
            // Like a sickle around a bay.
            let sickle = [
                (0.3, -0.95),
                (-0.35, -0.85),
                (-0.88, -0.35),
                (-0.9, 0.3),
                (-0.45, 0.8),
                (0.2, 0.92),
                (0.72, 0.66),
                (0.5, 0.48),
                (0.08, 0.5),
                (-0.25, 0.2),
                (-0.26, -0.2),
                (0.05, -0.48),
                (0.46, -0.5),
                (0.68, -0.72),
            ];
            let edge = rugged(&mut p, &closed(&sickle), 0.05);
            land(&mut p, &edge, Tone::Meadow, 0.016);
            p.waves(pos2(0.35, 0.02), vec2(0.28, 0.22), 4, 0.09, Tone::Sea);
            for at in [pos2(-0.3, -0.45), pos2(-0.62, 0.05), pos2(-0.45, 0.5), pos2(0.1, 0.82)] {
                p.leafy(at, 0.34, Tone::DarkLeaf);
            }
        }
    }
    p.done()
}

pub fn coast(n: usize) -> Art {
    let mut p = Pen::new(4, n);
    match n {
        0 | 1 => {
            // Rocks with foam around them.
            let count = [5, 9][n];
            let shoal = p.blob(pos2(0.0, 0.05), vec2(1.25, 0.72), 0.3, 50);
            p.area(&shoal, Tone::Shallow);
            for at in p.scatter(O, vec2(1.0, 0.5), count) {
                let size = p.between(0.15, 0.27);
                let foam = p.blob(at + vec2(0.0, size * 0.3), vec2(size * 1.6, size * 0.8), 0.2, 24);
                p.area(&foam, Tone::Foam);
                p.stone(at, size, if n == 0 { Tone::Rock } else { Tone::DarkRock });
            }
        }
        2 => {
            // Corals below the water.
            let edge = p.blob(O, vec2(1.0, 0.55), 0.4, 70);
            p.area(&edge, Tone::Shallow);
            for (i, at) in p.scatter(O, vec2(0.72, 0.36), 14).into_iter().enumerate() {
                let color = [Tone::Roof, Tone::Gold, Tone::Autumn][i % 3];
                for (x, y) in [(-0.09, -0.14), (-0.03, -0.2), (0.04, -0.19), (0.1, -0.12)] {
                    p.line(&[at, at + vec2(x * 0.4, y * 0.6), at + vec2(x, y)], 0.034, color);
                    p.area(&Pen::oval(at + vec2(x, y), vec2(0.026, 0.026)), color);
                }
            }
        }
        3 => {
            // A beach.
            let edge = p.blob(O, vec2(1.0, 0.28), 0.25, 70);
            p.shape(&edge, Tone::Sand, 0.014);
            for k in [0.0, 0.1, 0.2] {
                let way: Vec<_> = (0..=30)
                    .map(|i| i as f32 / 30.0)
                    .map(|t| pos2(t * 1.9 - 0.95, 0.26 + k + (t * 22.0 + k * 9.0).sin() * 0.025))
                    .collect();
                p.line(&way, 0.02, if k == 0.0 { Tone::Foam } else { Tone::Sea });
            }
            p.palm(pos2(0.45, 0.06), 0.6, 0.2);
            p.palm(pos2(0.18, 0.02), 0.45, -0.12);
            p.stone(pos2(-0.55, 0.0), 0.11, Tone::Rock);
        }
        4 => {
            // A sandbank.
            for (x, y, r) in [(-0.5, 0.0, 0.5), (0.45, -0.12, 0.42), (0.2, 0.3, 0.35)] {
                let edge = p.blob(pos2(x, y), vec2(r, r * 0.3), 0.3, 40);
                let around: Vec<_> = edge.iter().map(|e| pos2(x, y) + (*e - pos2(x, y)) * 1.25).collect();
                p.area(&around, Tone::Shallow);
                p.area(&edge, Tone::Sand);
                p.ring(&edge, 0.01, Tone::Dune);
            }
        }
        _ => {
            // Steep rock above the sea.
            let top: Vec<_> = (0..=12).map(|i| i as f32 / 12.0).map(|t| (t * 2.0 - 1.0, t)).collect();
            let y = |t: f32| (t * 9.0).sin() * 0.08 + (t * 2.0 - 1.0).powi(4) * 0.22;
            // Lower at both ends, where it goes over into the beach.
            let low = |t: f32| 0.46 + (t * 9.0).sin() * 0.05 - (t * 2.0 - 1.0).powi(4) * 0.1;
            for w in top.windows(2) {
                let [(x, t), (x2, t2)] = [w[0], w[1]];
                let face = [pos2(x, y(t)), pos2(x2, y(t2)), pos2(x2, low(t2)), pos2(x, low(t))];
                p.area(&face, if y(t2) > y(t) { Tone::Rock } else { Tone::DarkRock });
                p.area(&[pos2(x, y(t) - 0.16), pos2(x2, y(t2) - 0.16), face[1], face[0]], Tone::Meadow);
                p.line(&[face[0], face[3]], 0.01, Tone::Ink);
            }
            let edge: Vec<_> = top.iter().map(|(x, t)| pos2(*x, y(*t))).collect();
            let foot: Vec<_> = top.iter().map(|(x, t)| pos2(*x, low(*t) + 0.03)).collect();
            p.line(&edge, 0.018, Tone::Ink);
            p.line(&foot, 0.04, Tone::Foam);
        }
    }
    p.done()
}
