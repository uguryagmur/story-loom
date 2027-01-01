//! Ten more large lands, each with an outline and a colour of its own.

use super::{
    continent_props::{breadth, lake, rim, shallows, shore},
    edge::{closed, rugged, within},
    pen::{Art, Pen},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};

/// How wide the line of a coast is.
const W: f32 = 0.011;

/// The coasts around these outlines, with the shallow water before them.
fn coasts(p: &mut Pen, lands: &[&[(f32, f32)]], rough: f32) -> Vec<Vec<Pos2>> {
    let mut edges = vec![];
    for land in lands {
        let soft = closed(land);
        edges.push(rugged(p, &soft, rough * breadth(&soft)));
    }
    edges
}
/// Small islands before a coast: middle and half width.
fn islets(p: &mut Pen, spots: &[(f32, f32, f32)]) -> Vec<Vec<Pos2>> {
    spots.iter().map(|(x, y, r)| p.blob(pos2(*x, *y), vec2(*r, r * 0.8), 0.5, 30)).collect()
}
/// Another colour on the part of a land that lies north of a line.
fn north(p: &mut Pen, edge: &[Pos2], y: f32, color: Tone) {
    let n = edge.len();
    let Some(first) = (0..n).find(|i| edge[*i].y < y && edge[(i + n - 1) % n].y >= y) else { return };
    let arc: Vec<Pos2> = (0..n).map(|i| edge[(first + i) % n]).take_while(|e| e.y < y).collect();
    let (from, to) = (arc[arc.len() - 1], arc[0]);
    let border = (1..24).map(|i| i as f32 / 24.0).map(|t| {
        let off = (t * 19.0).sin() * 0.045 + (t * 43.0).sin() * 0.02;
        from + (to - from) * t + vec2(0.0, off)
    });
    p.area(&arc.iter().copied().chain(border).collect::<Vec<_>>(), color);
    let inner = within(edge, 1.6 * W);
    let arc: Vec<Pos2> = (0..arc.len()).map(|i| inner[(first + i) % n]).collect();
    p.line(&arc, 2.4 * W, rim(color));
    p.ring(edge, W, Tone::Ink);
}
/// A river from the mountains to the sea.
fn river(p: &mut Pen, way: &[(f32, f32)]) {
    let way = Pen::smooth(&way.iter().map(|(x, y)| pos2(*x, *y)).collect::<Vec<_>>());
    p.line(&way, 0.034, Tone::Ink);
    p.line(&way, 0.019, Tone::Sea);
}

pub fn continent(n: usize) -> Art {
    let mut p = Pen::new(111, n);
    match n {
        // A long cape bends around a bay, with islands on both sides.
        0 => {
            let hook = [
                (-1.1, -0.35),
                (-0.9, -0.75),
                (-0.45, -0.7),
                (-0.1, -0.9),
                (0.35, -0.8),
                (0.75, -0.88),
                (1.1, -0.55),
                (1.0, -0.15),
                (0.72, 0.0),
                (0.66, 0.35),
                (0.42, 0.62),
                (0.05, 0.7),
                (-0.3, 0.92),
                (-0.66, 0.86),
                (-0.62, 0.66),
                (-0.3, 0.58),
                (-0.06, 0.38),
                (0.14, 0.2),
                (0.1, -0.12),
                (-0.2, -0.22),
                (-0.5, -0.1),
                (-0.75, -0.16),
                (-0.85, 0.05),
                (-1.05, -0.05),
            ];
            let inner = [(-0.6, 0.22), (-0.32, 0.12), (-0.2, 0.3), (-0.45, 0.42)];
            let outer = [(0.72, 0.68), (0.95, 0.5), (1.08, 0.72), (0.85, 0.94)];
            let edges = coasts(&mut p, &[&hook, &inner, &outer], 0.045);
            shallows(&mut p, &edges, W);
            edges.iter().for_each(|e| shore(&mut p, e, Tone::Leaf, W));
        }
        // One land that broke into plates.
        1 => {
            let plates: [&[(f32, f32)]; 4] = [
                &[
                    (-1.0, -0.2),
                    (-0.8, -0.7),
                    (-0.3, -0.85),
                    (-0.1, -0.6),
                    (-0.3, -0.25),
                    (-0.25, 0.0),
                    (-0.7, 0.1),
                ],
                &[
                    (0.1, -0.9),
                    (0.6, -0.8),
                    (0.95, -0.4),
                    (0.8, -0.08),
                    (0.4, -0.2),
                    (0.0, -0.25),
                    (0.15, -0.55),
                ],
                &[(-0.95, 0.5), (-0.4, 0.34), (-0.1, 0.42), (-0.18, 0.68), (-0.05, 1.0), (-0.55, 0.95)],
                &[
                    (0.05, 0.02),
                    (0.4, 0.05),
                    (0.9, 0.2),
                    (0.85, 0.55),
                    (0.45, 0.85),
                    (0.2, 0.65),
                    (0.22, 0.35),
                ],
            ];
            let edges = coasts(&mut p, &plates, 0.06);
            // Four coasts at once: two thirds of their points are enough.
            let edges: Vec<Vec<Pos2>> = edges
                .iter()
                .map(|e| e.iter().enumerate().filter(|(i, _)| i % 3 > 0).map(|(_, at)| *at).collect())
                .collect();
            shallows(&mut p, &edges, W);
            edges.iter().for_each(|e| shore(&mut p, e, Tone::Earth, W));
        }
        // A hand: five long capes with fjords between them.
        2 => {
            let hand = [
                (-0.5, 0.95),
                (-0.6, 0.6),
                (-0.95, 0.42),
                (-1.15, 0.1),
                (-0.95, -0.02),
                (-0.62, 0.12),
                (-0.68, -0.25),
                (-0.85, -0.6),
                (-0.7, -0.82),
                (-0.48, -0.6),
                (-0.4, -0.2),
                (-0.24, -0.1),
                (-0.28, -0.5),
                (-0.16, -0.98),
                (0.08, -1.0),
                (0.1, -0.6),
                (0.0, -0.3),
                (0.16, -0.15),
                (0.3, -0.45),
                (0.55, -0.9),
                (0.8, -0.8),
                (0.66, -0.45),
                (0.5, -0.12),
                (0.68, 0.0),
                (0.95, -0.2),
                (1.15, 0.0),
                (0.95, 0.25),
                (0.72, 0.42),
                (0.78, 0.75),
                (0.45, 0.8),
                (0.3, 1.05),
                (-0.1, 0.85),
            ];
            let edges = coasts(&mut p, &[&hand], 0.07);
            shallows(&mut p, &edges, W);
            shore(&mut p, &edges[0], Tone::Marsh, W);
        }
        // From the eternal ice down to green plains.
        3 => {
            let long = [
                (-0.85, -0.85),
                (-0.5, -1.15),
                (-0.2, -1.0),
                (0.15, -1.25),
                (0.6, -1.1),
                (0.95, -0.85),
                (0.7, -0.55),
                (0.82, -0.2),
                (0.6, 0.05),
                (0.85, 0.35),
                (0.72, 0.75),
                (0.4, 0.8),
                (0.35, 1.15),
                (0.05, 1.25),
                (-0.1, 0.95),
                (-0.45, 1.05),
                (-0.6, 0.7),
                (-0.9, 0.5),
                (-0.72, 0.1),
                (-0.98, -0.2),
                (-0.7, -0.5),
            ];
            let mut edges = coasts(&mut p, &[&long], 0.06);
            shallows(&mut p, &edges, W);
            let edge = edges.remove(0);
            shore(&mut p, &edge, Tone::Meadow, W);
            north(&mut p, &edge, 0.55, Tone::Leaf);
            north(&mut p, &edge, -0.05, Tone::Land);
            north(&mut p, &edge, -0.5, Tone::Snow);
        }
        // Burnt land with sharp capes, and fire in its cracks.
        4 => {
            let star = [
                (-1.15, -0.22),
                (-0.75, -0.3),
                (-0.84, -0.64),
                (-0.72, -0.72),
                (-0.35, -0.46),
                (-0.06, -0.88),
                (0.08, -0.86),
                (0.22, -0.5),
                (0.65, -0.52),
                (1.05, -0.8),
                (1.14, -0.7),
                (0.88, -0.3),
                (1.05, 0.02),
                (1.02, 0.14),
                (0.7, 0.28),
                (0.92, 0.56),
                (0.84, 0.68),
                (0.4, 0.5),
                (0.18, 0.62),
                (0.0, 1.0),
                (-0.12, 0.98),
                (-0.25, 0.5),
                (-0.68, 0.64),
                (-0.76, 0.54),
                (-0.65, 0.2),
                (-1.15, -0.08),
            ];
            let edges = coasts(&mut p, &[&star], 0.045);
            shallows(&mut p, &edges, W);
            shore(&mut p, &edges[0], Tone::Coal, W);
            let cracks: [&[(f32, f32)]; 4] = [
                &[(-0.45, -0.3), (-0.25, -0.12), (-0.05, -0.15), (0.1, 0.05), (0.35, 0.08), (0.55, 0.3)],
                &[(-0.05, -0.15), (0.05, -0.4), (0.0, -0.6)],
                &[(0.1, 0.05), (0.0, 0.3), (0.08, 0.55)],
                &[(-0.25, -0.12), (-0.4, 0.1), (-0.35, 0.35)],
            ];
            for (color, width) in [(Tone::Ink, 0.075), (Tone::Lava, 0.045), (Tone::Gold, 0.014)] {
                for crack in cracks {
                    p.line(&crack.iter().map(|(x, y)| pos2(*x, *y)).collect::<Vec<_>>(), width, color);
                }
            }
        }
        // Two rivers run from a great lake in the middle of a jungle.
        5 => {
            let wide = [
                (-1.1, 0.05),
                (-0.95, -0.4),
                (-0.5, -0.5),
                (-0.1, -0.7),
                (0.4, -0.55),
                (0.7, -0.62),
                (1.1, -0.3),
                (1.0, 0.05),
                (1.15, 0.35),
                (0.75, 0.55),
                (0.35, 0.45),
                (0.0, 0.68),
                (-0.4, 0.5),
                (-0.8, 0.55),
            ];
            let edges = coasts(&mut p, &[&wide], 0.06);
            shallows(&mut p, &edges, W);
            shore(&mut p, &edges[0], Tone::DarkLeaf, W);
            river(&mut p, &[(0.25, -0.05), (0.5, 0.05), (0.62, -0.12), (0.85, -0.05), (1.03, 0.06)]);
            river(&mut p, &[(-0.3, 0.0), (-0.5, 0.12), (-0.55, 0.3), (-0.62, 0.55)]);
            let water = closed(&[
                (-0.42, -0.1),
                (-0.2, -0.28),
                (0.08, -0.2),
                (0.3, -0.25),
                (0.42, -0.02),
                (0.15, 0.14),
                (-0.12, 0.08),
                (-0.3, 0.16),
            ]);
            let water = rugged(&mut p, &water, 0.02);
            lake(&mut p, &water, W);
        }
        // A land like a snail shell, wound around its gulf.
        6 => {
            let mut outline = vec![];
            let turn = |a: f32, r: f32| (a.cos() * r, a.sin() * r * 0.92);
            for i in 0..=17 {
                let t = i as f32 / 17.0;
                outline.push(turn(0.5 + t * 8.2, 1.05 - 0.68 * t));
            }
            for i in (0..=14).rev() {
                let t = i as f32 / 14.0;
                outline.push(turn(0.62 + t * 7.5, 0.72 - 0.58 * t));
            }
            let edges = coasts(&mut p, &[&outline], 0.055);
            shallows(&mut p, &edges, W * 0.8);
            shore(&mut p, &edges[0], Tone::Autumn, W);
        }
        // Low land that a great river cuts into a delta.
        7 => {
            let fan = [
                (-0.35, -0.95),
                (0.1, -0.85),
                (0.5, -0.95),
                (0.6, -0.5),
                (0.85, -0.1),
                (1.05, 0.35),
                (0.75, 0.5),
                (0.5, 0.72),
                (0.22, 0.65),
                (0.0, 0.85),
                (-0.25, 0.68),
                (-0.55, 0.75),
                (-0.75, 0.48),
                (-1.05, 0.35),
                (-0.8, -0.1),
                (-0.55, -0.5),
            ];
            let mut edges = coasts(&mut p, &[&fan], 0.05);
            let isles = islets(
                &mut p,
                &[(-0.75, 0.9, 0.11), (-0.28, 1.05, 0.14), (0.3, 1.02, 0.12), (0.8, 0.86, 0.13)],
            );
            edges.extend(isles);
            shallows(&mut p, &edges, W);
            edges.iter().for_each(|e| shore(&mut p, e, Tone::Gold, W));
            for mouth in [(-0.85, 0.42), (-0.4, 0.72), (0.06, 0.8), (0.5, 0.74), (0.9, 0.44)] {
                river(&mut p, &[(0.05, 0.0), (mouth.0 * 0.5, 0.28), mouth]);
            }
            river(&mut p, &[(0.05, -0.55), (-0.08, -0.35), (0.12, -0.18), (0.05, 0.0), (0.03, 0.1)]);
        }
        // Two lands eye to eye, one dry and one green, and the strait between them.
        8 => {
            let west = [
                (-0.9, -0.7),
                (-0.5, -0.9),
                (-0.15, -0.72),
                (-0.22, -0.4),
                (0.06, -0.15),
                (-0.12, 0.1),
                (-0.2, 0.42),
                (-0.5, 0.6),
                (-0.62, 0.9),
                (-0.85, 0.6),
                (-0.8, 0.2),
                (-1.1, -0.1),
                (-1.0, -0.45),
            ];
            let east = [
                (0.2, -0.85),
                (0.5, -0.7),
                (0.85, -0.85),
                (1.1, -0.4),
                (0.95, 0.0),
                (1.05, 0.4),
                (0.7, 0.6),
                (0.55, 0.95),
                (0.2, 0.85),
                (0.02, 0.6),
                (0.22, 0.25),
                (0.34, -0.15),
                (0.12, -0.45),
            ];
            let edges = coasts(&mut p, &[&west, &east], 0.06);
            shallows(&mut p, &edges, W);
            shore(&mut p, &edges[0], Tone::Dune, W);
            shore(&mut p, &edges[1], Tone::Leaf, W);
        }
        // A ring of land around a sea, and the holy island in its middle.
        _ => {
            let ring = [
                (1.0, 0.1),
                (0.85, 0.5),
                (0.45, 0.68),
                (0.1, 0.62),
                (-0.35, 0.78),
                (-0.8, 0.5),
                (-1.05, 0.1),
                (-0.9, -0.38),
                (-0.5, -0.62),
                (-0.1, -0.58),
                (0.3, -0.78),
                (0.75, -0.6),
                (0.92, -0.25),
            ];
            let mut edges = coasts(&mut p, &[&ring], 0.05);
            shallows(&mut p, &edges, W);
            let edge = edges.remove(0);
            shore(&mut p, &edge, Tone::Land, W);
            let bay = closed(&[
                (0.58, 0.05),
                (0.42, 0.3),
                (0.05, 0.27),
                (-0.3, 0.4),
                (-0.6, 0.15),
                (-0.55, -0.2),
                (-0.15, -0.3),
                (0.25, -0.38),
                (0.52, -0.22),
            ]);
            let bay = rugged(&mut p, &bay, 0.04);
            lake(&mut p, &bay, W);
            let holy = islets(&mut p, &[(-0.02, -0.02, 0.17)]);
            shallows(&mut p, &holy, W * 0.6);
            shore(&mut p, &holy[0], Tone::Leaf, W);
        }
    }
    p.done()
}
