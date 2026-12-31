//! A folded layer: one line that still tells where something is and how much.

use super::layer::Stage;
use crate::{theme, widgets};
use eframe::egui::*;
use loom_core::{Rgb, Status};

/// Height of the largest mark.
const HIGH: f32 = 15.0;

/// What is left of a layer at one scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub ink: Ink,
    /// From 0, nothing, to 1.
    pub high: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ink {
    /// Only how much there is counts.
    Quiet,
    /// Important.
    Gold,
    Of(Rgb),
    Status(Status),
}

impl Mark {
    pub const NONE: Self = Self { ink: Ink::Quiet, high: 0.0 };

    /// How many threads meet in every scene.
    pub fn crowd<'a>(scenes: usize, threads: impl Iterator<Item = &'a [u32]>) -> Vec<Self> {
        let mut counts = vec![0u32; scenes];
        threads.flatten().for_each(|s| counts[*s as usize] += 1);
        let most = counts.iter().copied().max().unwrap_or(0).max(1) as f32;
        let high = |n: u32| if n == 0 { 0.0 } else { 0.2 + 0.8 * n as f32 / most };
        counts.into_iter().map(|n| Self { ink: Ink::Quiet, high: high(n) }).collect()
    }
}

/// Draws the marks of the scenes on screen into the body of `stage`. Of scenes closer together
/// than a point the highest in focus shows.
pub fn draw(p: &Painter, stage: &Stage, marks: &[Mark], strength: f32) {
    let t = &stage.t;
    let foot = stage.body.center().y + HIGH / 2.0;
    let across = stage.axis.cells(&stage.shown).intersection(stage.clip.x_range());
    p.hline(across, foot + 0.5, Stroke::new(1.0, t.line.gamma_multiply(strength)));
    let gap = (stage.axis.scale * 0.1).min(1.5);
    let mut shape = Mesh::default();
    let mut i = stage.shown.start;
    while i < stage.shown.end.min(marks.len()) {
        let from = stage.axis.x(i);
        let (mut best, mut end) = (i, i + 1);
        let weight = |i: usize| marks[i].high * stage.focus.scene(i);
        while end < stage.shown.end.min(marks.len()) && stage.axis.x(end) - from < 1.0 {
            if weight(end) > weight(best) {
                best = end;
            }
            end += 1;
        }
        let mark = marks[best];
        if mark.high > 0.0 {
            let color = match mark.ink {
                Ink::Quiet => theme::mix(t.bg, t.muted, 0.6),
                Ink::Gold => t.accent,
                Ink::Of(color) => t.tint(color),
                Ink::Status(status) => widgets::status_color(t, status),
            };
            let x = Rangef::new(from + gap, (stage.axis.x(end) - gap).max(from + gap + 0.75));
            let bar = Rect::from_x_y_ranges(x, foot - HIGH * mark.high..=foot);
            shape.add_colored_rect(bar, stage.at_scene(color, best).gamma_multiply(0.85 * strength));
        }
        i = end;
    }
    p.add(shape);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crowd_is_higher_than_a_few() {
        let threads: [&[u32]; 3] = [&[0, 2], &[2], &[2, 3]];
        let marks = Mark::crowd(5, threads.into_iter());
        assert_eq!((marks[1], marks[4]), (Mark::NONE, Mark::NONE));
        assert!(marks[2].high == 1.0 && marks[0].high > 0.3 && marks[0] == marks[3]);
        assert!(Mark::crowd(0, std::iter::empty()).is_empty());
    }
}
