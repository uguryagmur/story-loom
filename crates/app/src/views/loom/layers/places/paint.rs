//! Drawing the lanes: blocks in the colour of the place, tied together by a golden thread.

use super::{LANE, Places, cell, place_of};
use crate::{
    cx::Cx,
    i18n::count,
    icons, theme, tree,
    views::loom::layer::{Detail, Stage, Target},
    widgets,
};
use eframe::egui::{epaint::CubicBezierShape, *};
use loom_core::story::ThreadId;
use std::{ops::Range, sync::Arc};

const BLOCK: f32 = 18.0;
/// Blocks that are closer than this are joined.
const NEAR: f32 = 1.2;

/// One line of text ready to paint, cut off with "…".
pub(in crate::views::loom) fn line(p: &Painter, text: RichText, width: f32) -> Arc<Galley> {
    let mut job = text::LayoutJob::default();
    text.append_to(&mut job, &Style::default(), FontSelection::Default, Align::Center);
    job.wrap = text::TextWrapping::truncate_at_width(width.max(1.0));
    p.layout_job(job)
}

impl Places {
    /// A quiet light on the lane that the mouse is on or that is selected.
    pub(super) fn lights(&self, p: &Painter, stage: &Stage) {
        let t = &stage.t;
        let drop = self.drag.and_then(|d| d.to);
        for row in stage.rows(LANE, self.rows.len()) {
            let id = Some(self.lane(row).id);
            let light = if drop == Some(row) || place_of(stage.selected) == id {
                0.10
            } else if place_of(stage.hovered) == id {
                0.06
            } else {
                continue;
            };
            let lane = Rect::from_x_y_ranges(stage.clip.x_range(), cell(stage, &(0..0), row).y_range());
            p.rect_filled(lane, 0.0, t.tint(self.lane(row).color).gamma_multiply(light));
        }
    }

    /// The way of the story. It fades where the steps would be too close to follow.
    pub(super) fn thread(&self, p: &Painter, stage: &Stage) {
        let from = self.steps.partition_point(|s| s.to.1 < stage.shown.start);
        let until = self.steps.partition_point(|s| s.from.1 <= stage.shown.end);
        let steps = &self.steps[from.min(until)..until];
        let apart = stage.clip.width() / steps.len().max(1) as f32;
        let strength = ((apart - 4.0) / 10.0).clamp(0.0, 1.0);
        if strength == 0.0 {
            return;
        }
        let rows = stage.rows(LANE, self.rows.len());
        let y = |row: usize| stage.body.top() + (row as f32 + 0.5) * LANE;
        // The curve starts and ends below the blocks, so that it seems to run through them.
        let under = (stage.axis.scale * 0.35).clamp(1.5, 11.0);
        for s in steps {
            let (low, high) = (s.from.0.min(s.to.0), s.from.0.max(s.to.0));
            if high < rows.start || low >= rows.end {
                continue;
            }
            let light = stage.focus.scene(s.from.1 - 1).max(stage.focus.scene(s.to.1));
            let a = pos2(stage.axis.x(s.from.1) - under, y(s.from.0));
            let b = pos2(stage.axis.x(s.to.1) + under, y(s.to.0));
            // On a long way the story is somewhere else, in a place without a lane.
            let near = remap_clamp(b.x - a.x, 60.0..=300.0, 0.75..=0.25);
            let stroke =
                Stroke::new(1.4, stage.dimmed(stage.t.accent, light).gamma_multiply(near * strength));
            if s.from.0 == s.to.0 {
                p.line_segment([a, b], stroke);
                continue;
            }
            let half = (b.x - a.x) / 2.0;
            let points = [a, a + vec2(half, 0.0), b - vec2(half, 0.0), b];
            p.add(CubicBezierShape::from_points_stroke(points, false, Color32::TRANSPARENT, stroke));
        }
    }

    pub(super) fn blocks(&self, p: &Painter, cx: &Cx, stage: &Stage, row: usize) {
        let lane = self.lane(row);
        let from = lane.runs.partition_point(|r| r.end <= stage.shown.start);
        let runs = lane.runs[from..].iter().take_while(|r| r.start < stage.shown.end);
        let mut open: Option<(Rangef, f32)> = None;
        let draw = |(x, light): (Rangef, f32)| {
            let gap = (stage.axis.scale * 0.06).min(1.0);
            let x = Rangef::new(x.min + gap, (x.max - gap).max(x.min + gap + NEAR));
            let y = Rangef::point(cell(stage, &(0..0), row).center().y).expand(BLOCK / 2.0);
            // The narrower a block, the clearer its colour: there is no text on it to be read.
            let depth = remap_clamp(x.span(), 6.0..=60.0, 0.85..=0.42);
            let fill = theme::mix(stage.t.raised, stage.t.tint(lane.color), depth);
            p.rect_filled(Rect::from_x_y_ranges(x, y), (x.span() / 3.0).min(6.0), stage.dimmed(fill, light));
        };
        for run in runs {
            for (scenes, light) in parts(run, |i| stage.focus.scene(i)) {
                let x = stage.axis.cells(&scenes);
                match &mut open {
                    Some(o) if o.1 == light && x.min - o.0.max < NEAR => o.0.max = x.max,
                    _ => {
                        open.replace((x, light)).into_iter().for_each(&draw);
                    }
                }
            }
        }
        open.into_iter().for_each(&draw);
        if stage.detail > Detail::Far {
            let runs = lane.runs[from..].iter().take_while(|r| r.start < stage.shown.end);
            runs.for_each(|run| self.words(p, cx, stage, row, run));
        }
    }

    /// The titles of the scenes of a block, or how many they are.
    fn words(&self, p: &Painter, cx: &Cx, stage: &Stage, row: usize, run: &Range<usize>) {
        let t = &stage.t;
        let ink = if t.dark() { t.text } else { theme::mix(t.tint(self.lane(row).color), t.text, 0.8) };
        if stage.detail < Detail::Titles {
            let rect = cell(stage, run, row);
            let seen = rect.intersect(stage.clip);
            let whole = self.drag.is_none_or(|d| !run.contains(&d.scene));
            if run.len() > 1 && seen.width() > 22.0 && whole {
                let light = run.clone().map(|i| stage.focus.scene(i)).fold(0.0, f32::max);
                let count = if seen.width() > 74.0 {
                    count!(run.len(), "{n} scene", "{n} scenes")
                } else {
                    run.len().to_string()
                };
                let text = widgets::text(count, 11.0, 550.0, stage.dimmed(ink, light));
                let text = line(p, text, seen.width() - 8.0);
                p.galley(pos2(seen.center().x, rect.center().y) - text.size() / 2.0, text, ink);
            }
            return;
        }
        for i in run.start.max(stage.shown.start)..run.end.min(stage.shown.end) {
            let rect = cell(stage, &(i..i + 1), row);
            let id = stage.story.scenes[i].id;
            if i > run.start {
                let y = Rangef::point(rect.center().y).expand(BLOCK / 2.0 - 4.0);
                p.vline(rect.left(), y, Stroke::new(1.0, stage.at_scene(ink, i).gamma_multiply(0.35)));
            }
            let target = Some(Target::Node(id));
            if stage.selected == target || stage.hovered == target {
                let color = if stage.selected == target { t.accent } else { ink.gamma_multiply(0.5) };
                let part = rect.shrink2(vec2(1.0, (LANE - BLOCK) / 2.0));
                p.rect_stroke(part, 6.0, Stroke::new(1.5, color), StrokeKind::Inside);
            }
            let seen = rect.intersect(stage.clip).shrink2(vec2(8.0, 0.0));
            if seen.width() > 24.0 {
                let color = stage.at_scene(ink, i);
                let title = widgets::text(tree::name(cx.book, id, None), 11.5, 500.0, color);
                let title = line(p, title, seen.width());
                p.galley(pos2(seen.left(), rect.center().y - title.size().y / 2.0), title, color);
            }
        }
    }

    /// Where a scene without a place could go: a dot on every lane, and a plus below the mouse.
    pub(super) fn free(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        if stage.axis.scale < 14.0 || self.drag.is_some() {
            return;
        }
        for i in stage.shown.clone() {
            let id = stage.story.scenes[i].id;
            if cx.book.get(id).is_none_or(|n| n.place.is_some()) {
                continue;
            }
            for row in stage.rows(LANE, self.rows.len()) {
                let lane = self.lane(row);
                let rect = cell(stage, &(i..i + 1), row).shrink2(vec2(1.0, (LANE - BLOCK) / 2.0));
                if stage.hovered != Some(Target::Crossing(ThreadId::Place(lane.id), id)) {
                    p.circle_filled(rect.center(), 1.6, stage.at_scene(stage.t.faint.gamma_multiply(0.6), i));
                    continue;
                }
                let color = stage.t.tint(lane.color);
                p.rect(rect, 6.0, stage.t.wash(lane.color), Stroke::new(1.2, color), StrokeKind::Inside);
                let font = FontId::proportional(12.0);
                p.text(rect.center(), Align2::CENTER_CENTER, icons::PLUS, font, color);
            }
        }
    }

    /// The scene that is being moved, on the lane where it would go.
    pub(super) fn moving(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        let Some(drag) = self.drag else { return };
        p.ctx().set_cursor_icon(CursorIcon::Grabbing);
        // What the mouse did in this frame is drawn in the next one.
        p.ctx().request_repaint();
        let t = &stage.t;
        let scenes = drag.scene..drag.scene + 1;
        let inset = vec2(1.0, (LANE - BLOCK) / 2.0);
        let old = cell(stage, &scenes, drag.row).shrink2(inset);
        let color = t.tint(self.lane(drag.row).color);
        let Some(row) = drag.to else {
            p.rect_stroke(old, 6.0, Stroke::new(1.5, color), StrokeKind::Inside);
            return;
        };
        p.rect(old, 6.0, t.bg, Stroke::new(1.0, color.gamma_multiply(0.6)), StrokeKind::Inside);
        let color = t.tint(self.lane(row).color);
        let mut rect = cell(stage, &scenes, row).shrink2(inset);
        if rect.width() < 12.0 {
            rect = Rect::from_center_size(rect.center(), vec2(12.0, BLOCK));
        }
        p.add(t.shadow(10).as_shape(rect, 6.0));
        p.rect_filled(rect, 6.0, color);
        let title = tree::name(cx.book, stage.story.scenes[drag.scene].id, None);
        let inside = rect.width() > 88.0;
        let ink = if inside { t.raised } else { t.text };
        let title =
            line(p, widgets::text(title, 11.5, 600.0, ink), if inside { rect.width() - 16.0 } else { 220.0 });
        let size = title.size();
        let at = if inside {
            pos2(rect.left() + 8.0, rect.center().y - size.y / 2.0)
        } else {
            // Beside the block, on the side with room.
            let right = rect.right() + 8.0;
            let fits = right + size.x + 8.0 < stage.clip.right();
            let x = if fits { right } else { rect.left() - 8.0 - size.x };
            let at = pos2(x, rect.center().y - size.y / 2.0);
            p.rect_filled(Rect::from_min_size(at, size).expand2(vec2(5.0, 1.0)), 5.0, t.raised);
            at
        };
        p.galley(at, title, ink);
    }
}

/// Splits a block where some of its scenes are in focus and others are not.
fn parts(run: &Range<usize>, light: impl Fn(usize) -> f32) -> Vec<(Range<usize>, f32)> {
    let mut out: Vec<(Range<usize>, f32)> = vec![];
    for i in run.clone() {
        let light = light(i);
        match out.last_mut().filter(|o| o.1 == light) {
            Some(o) => o.0.end = i + 1,
            None => out.push((i..i + 1, light)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_is_split_where_the_focus_ends() {
        let parts = |lit: &[usize]| parts(&(3..8), |i| if lit.contains(&i) { 1.0 } else { 0.2 });
        assert_eq!(parts(&[3, 4, 5, 6, 7]), [(3..8, 1.0)]);
        assert_eq!(parts(&[4, 5]), [(3..4, 0.2), (4..6, 1.0), (6..8, 0.2)]);
    }
}
