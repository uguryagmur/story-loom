//! One row for everybody, with bars where they are: for looking somebody up.

use super::{Characters, light};
use crate::{
    theme,
    views::loom::layer::{Detail, Stage, Target},
};
use eframe::egui::*;
use std::ops::Range;

pub const ROW: f32 = 24.0;
/// Bars closer than this become one.
const JOIN: f32 = 1.5;

impl Characters {
    pub(super) fn row(stage: &Stage, who: usize) -> Rangef {
        let top = stage.body.top() + who as f32 * ROW;
        Rangef::new(top, top + ROW)
    }

    pub(super) fn paint_rows(&self, p: &Painter, stage: &Stage) {
        let t = &stage.t;
        for who in stage.rows(ROW, self.shown.len()) {
            let person = self.person(who);
            let y = Self::row(stage, who);
            p.hline(stage.clip.x_range(), y.max, Stroke::new(1.0, t.line.gamma_multiply(0.6)));
            let (Some(first), Some(last)) = (person.scenes.first(), person.scenes.last()) else { continue };
            let color = t.tint(person.color);
            let way = Rangef::new(stage.axis.middle(*first as usize), stage.axis.middle(*last as usize));
            let quiet = stage.of_thread(color.gamma_multiply(0.32), person.id);
            p.hline(way.intersection(stage.clip.x_range()), y.center(), Stroke::new(1.2, quiet));

            let high = if self.lifted(stage, who) { 14.0 } else { 11.0 };
            let y = Rangef::point(y.center()).expand(high / 2.0);
            let from = person.scenes.partition_point(|s| (*s as usize) < stage.shown.start);
            let until = person.scenes.partition_point(|s| (*s as usize) < stage.shown.end);
            let mut bar: Option<(Range<usize>, f32)> = None;
            let draw = |(scenes, light): (Range<usize>, f32)| {
                let gap = if stage.detail == Detail::Far { 0.0 } else { 1.0 };
                let x = stage.axis.cells(&scenes).shrink(gap);
                let x = if x.span() < 2.0 { Rangef::point(x.center()).expand(1.0) } else { x };
                let rect = Rect::from_x_y_ranges(x, y);
                p.rect_filled(rect, (x.span() / 2.0).min(high / 2.0), color.gamma_multiply(light));
            };
            for scene in person.scenes[from..until].iter().map(|s| *s as usize) {
                let light = light(stage, person.id, scene..scene + 1);
                match &mut bar {
                    Some((scenes, l))
                        if *l == light && stage.axis.x(scene) - stage.axis.x(scenes.end) < JOIN =>
                    {
                        scenes.end = scene + 1;
                    }
                    _ => {
                        if let Some(bar) = bar.replace((scene..scene + 1, light)) {
                            draw(bar);
                        }
                    }
                }
            }
            if let Some(bar) = bar {
                draw(bar);
            }
            if stage.detail >= Detail::Scenes && stage.axis.scale > 9.0 {
                for scene in person.scenes[from..until].iter().map(|s| *s as usize) {
                    if self.tellers[scene] == Some(person.id) {
                        let at = pos2(stage.axis.middle(scene), y.center());
                        p.circle_filled(at, 2.4, stage.at_scene(t.raised, scene));
                    }
                }
            }
        }
        self.crossing(p, stage);
    }

    /// Shows what a click would add.
    fn crossing(&self, p: &Painter, stage: &Stage) {
        let Some(target @ Target::Crossing(id, _)) = stage.hovered else { return };
        let (Some(rect), Some(person)) = (self.place_in_rows(stage, target), stage.story.thread(id)) else {
            return;
        };
        let color = stage.t.tint(person.color);
        let x = rect.x_range().shrink(1.0);
        let bar = Rect::from_x_y_ranges(x, Rangef::point(rect.center().y).expand(5.5));
        let radius = (x.span() / 2.0).min(5.5);
        p.rect(bar, radius, stage.t.wash(person.color), Stroke::new(1.0, color), StrokeKind::Inside);
        if x.span() > 9.0 {
            let ink = Stroke::new(1.4, theme::mix(color, stage.t.text, 0.2));
            p.hline(Rangef::point(bar.center().x).expand(2.8), bar.center().y, ink);
            p.vline(bar.center().x, Rangef::point(bar.center().y).expand(2.8), ink);
        }
    }

    pub(super) fn hit_in_rows(&self, stage: &Stage, at: Pos2) -> Option<Target> {
        let person = self.person(stage.row_at(ROW, self.shown.len(), at.y)?);
        let thread = Some(Target::Thread(person.id));
        let Some(scene) = stage.axis.at(at.x).filter(|_| stage.detail >= Detail::Scenes) else {
            return thread;
        };
        if person.scenes.binary_search(&(scene as u32)).is_ok() {
            return thread;
        }
        Some(Target::Crossing(person.id, stage.story.scenes[scene].id))
    }

    pub(super) fn place_in_rows(&self, stage: &Stage, target: Target) -> Option<Rect> {
        let (id, scene) = match target {
            Target::Thread(id) => (id, None),
            Target::Crossing(id, scene) => (id, Some(stage.story.position(scene)?)),
            _ => return None,
        };
        let who = (0..self.shown.len()).find(|w| self.person(*w).id == id)?;
        let on_screen = |s: &usize| stage.clip.x_range().contains(stage.axis.middle(*s));
        let scene = scene.or_else(|| self.person(who).scenes.iter().map(|s| *s as usize).find(on_screen))?;
        Some(Rect::from_x_y_ranges(stage.axis.cells(&(scene..scene + 1)), Self::row(stage, who)))
    }
}
