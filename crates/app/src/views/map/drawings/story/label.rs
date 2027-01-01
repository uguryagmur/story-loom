//! Quiet ornaments for a name that stands straight on the map. Their middle is empty.

use super::magic_props::*;
use super::pen::{Art, Pen};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2};
use std::f32::consts::PI;

/// A fine wave from the middle to both sides.
fn wave(y: f32, half: f32) -> Vec<Pos2> {
    (0..=48).map(|i| (i as f32 / 24.0 - 1.0) * half).map(|x| pos2(x, y + (x * 20.0).cos() * 0.028)).collect()
}

pub fn label(n: usize) -> Art {
    let mut pen = Pen::new(216, n);
    let p = &mut pen;
    match n {
        0 => {
            // A sea: waves below the name and gulls above it.
            p.line(&wave(0.27, 1.0), 0.032, Tone::Deep);
            p.line(&wave(0.38, 0.6), 0.032, Tone::Deep);
            for (x, y, s) in [(-0.62, -0.3, 0.13), (-0.34, -0.38, 0.09), (0.66, -0.34, 0.11)] {
                for side in [-1.0, 1.0] {
                    let wing = [
                        (x, y + s * 0.3),
                        (x + side * s * 0.3, y - s * 0.2),
                        (x + side * s * 0.65, y - s * 0.3),
                        (x + side * s, y),
                    ];
                    p.line(&soft(&wing), 0.026, Tone::Ink);
                }
            }
        }
        1 => {
            // A fine double line above and below.
            for s in [-1.0, 1.0] {
                p.line(&way(&[(-1.0, s * 0.3), (1.0, s * 0.3)]), 0.03, Tone::Ink);
                p.line(&way(&[(-0.9, s * 0.235), (0.9, s * 0.235)]), 0.016, Tone::Ink);
                p.shape(&star(pos2(0.0, s * 0.3), 0.07, 0.6, 4), Tone::Gold, 0.018);
            }
        }
        2 => {
            // A star and dots at both sides.
            for s in [-1.0, 1.0] {
                p.shape(&star(pos2(s * 0.82, 0.0), 0.18, 0.28, 4), Tone::Gold, 0.02);
                p.shape(&star(pos2(s * 0.82, 0.0), 0.07, 0.6, 4), Tone::Roof, 0.014);
                for y in [-0.13, 0.13] {
                    dot(p, pos2(s * 0.7, y), 0.02, Tone::Ink);
                    dot(p, pos2(s * 0.94, y), 0.02, Tone::Ink);
                }
            }
        }
        3 => {
            // A flourish of the pen below, and a small one above.
            for s in [-1.0, 1.0] {
                let sweep = soft(&[(s * 0.06, 0.34), (s * 0.3, 0.25), (s * 0.58, 0.33), (s * 0.84, 0.28)]);
                p.line(&[sweep, curl(pos2(s * 0.84, 0.28), 0.09, s * 0.35, -s)].concat(), 0.03, Tone::Ink);
                p.line(&curl(pos2(s * 0.3, 0.27), 0.065, PI, s), 0.022, Tone::Ink);
                p.line(&soft(&[(s * 0.07, -0.3), (s * 0.2, -0.34), (s * 0.4, -0.27)]), 0.024, Tone::Ink);
            }
            p.shape(
                &place(0.0, 0.34, 0.05, 0.0).way(&[(0.0, -1.0), (0.8, 0.0), (0.0, 1.0), (-0.8, 0.0)]),
                Tone::Roof,
                0.016,
            );
            dot(p, pos2(0.0, -0.31), 0.026, Tone::Roof);
        }
        4 => {
            // Small mountains at both sides.
            for s in [-1.0, 1.0] {
                for (x, y, wide, high) in
                    [(0.81, 0.12, 0.34, 0.34), (0.9, 0.15, 0.2, 0.2), (0.73, 0.16, 0.2, 0.15)]
                {
                    let (foot, top) = (pos2(s * x - wide / 2.0, y), pos2(s * x - 0.01, y - high));
                    let end = pos2(s * x + wide / 2.0, y);
                    p.area(&[foot, top, end], Tone::Wall);
                    p.area(&[top, end, pos2(top.x + wide * 0.14, y)], Tone::Rock);
                    p.line(&[foot, top, end], 0.02, Tone::Ink);
                }
            }
        }
        _ => {
            // A twig with leaves at both sides.
            for s in [-1.0, 1.0] {
                let twig = soft(&[(s * 0.68, 0.22), (s * 0.86, 0.08), (s * 0.9, -0.14)]);
                p.line(&twig, 0.024, Tone::DarkLeaf);
                for (i, lean) in [(3, -0.1), (4, 1.9), (8, -0.6), (9, 1.2), (12, -0.7), (14, 0.2)] {
                    leaf(p, place(twig[i].x, twig[i].y, 0.16, s * lean), Tone::Leaf, 0.014);
                }
            }
        }
    }
    pen.part = [0.8, 0.8, 0.7, 0.8, 0.8, 0.8][n.min(5)];
    pen.done()
}
