//! The motif of the logo: threads that are woven into one.

use crate::theme::{BRAND_GOLD, BRAND_GREEN, mix};
use eframe::egui::*;
use std::f32::consts::{PI, TAU};

/// Threads that cross over and under each other, from one end of `rect` to the other, where
/// they come together. `ground` is the colour behind them.
pub fn braid(p: &Painter, rect: Rect, colors: &[Color32], thick: f32, ground: Color32) {
    const STEPS: usize = 48;
    let turns = rect.width() / rect.height().max(1.0) / 2.6;
    let at = |thread: usize, step: usize| {
        let x = step as f32 / STEPS as f32;
        let angle = x * turns * TAU + thread as f32 / colors.len() as f32 * TAU;
        let wide = (x * PI).sin().max(0.0).sqrt() * rect.height() / 2.0;
        (pos2(rect.left() + x * rect.width(), rect.center().y + angle.sin() * wide), angle.cos() > 0.0)
    };
    for above in [false, true] {
        for (i, color) in colors.iter().enumerate() {
            let points: Vec<_> = (0..=STEPS).map(|s| at(i, s)).collect();
            for run in points.chunk_by(|a, b| a.1 == b.1).filter(|run| run[0].1 == above) {
                // One point more on both sides, so that the thread has no holes.
                let first = points.partition_point(|q| q.0.x < run[0].0.x).saturating_sub(1);
                let line: Vec<_> = points[first..].iter().take(run.len() + 2).map(|q| q.0).collect();
                if above {
                    p.add(Shape::line(line.clone(), Stroke::new(thick * 2.4, ground)));
                }
                p.add(Shape::line(line, Stroke::new(thick, *color)));
            }
        }
    }
}

/// Loose threads that run in from the left and leave together on the right, as quiet as a
/// watermark on the green.
pub fn warp(p: &Painter, rect: Rect) {
    const THREADS: usize = 9;
    for i in 0..THREADS {
        let part = i as f32 / (THREADS - 1) as f32;
        let from = pos2(rect.left() - 4.0, rect.top() + rect.height() * part);
        let to = pos2(rect.right() + 4.0, rect.top() + rect.height() * (0.62 - 0.3 * part));
        let bend = rect.width() * 0.5;
        let curve = [from, from + vec2(bend, 26.0), to - vec2(bend, -34.0), to];
        let color = mix(BRAND_GREEN, BRAND_GOLD, if i % 3 == 1 { 0.34 } else { 0.17 });
        p.add(epaint::CubicBezierShape::from_points_stroke(
            curve,
            false,
            Color32::TRANSPARENT,
            Stroke::new(1.3, color),
        ));
    }
}
