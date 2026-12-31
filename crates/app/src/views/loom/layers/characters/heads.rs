//! The names in the column on the left: beside the threads that come in from there, or at
//! the rows.

use super::{
    Characters,
    drawing::NAME,
    heights::{Settle, Wish},
    light,
    ribbon::{Point, ease, ribbon},
    rows::ROW,
};
use crate::{
    cx::{Command, Cx},
    i18n::tr,
    icons,
    views::loom::layer::{Stage, Target},
    widgets,
};
use eframe::egui::*;

/// Between a name and its thread.
const LEAD: f32 = 26.0;

struct Name {
    who: usize,
    /// Where its thread comes in.
    y: f32,
    there: f32,
}

impl Characters {
    pub(super) fn head_of_weave(&mut self, ui: &mut Ui, cx: &mut Cx, stage: &Stage) {
        let Some(lines) = self.weave.at(stage) else { return };
        let left = stage.clip.left();
        let mut names: Vec<Name> = vec![];
        for who in 0..self.shown.len() {
            let ends = lines.ends(who);
            let begins = ends.min >= left;
            if ends.max < left
                || ends.min > stage.clip.right()
                || begins && self.name_at_start(ui.painter(), &lines, stage, who).is_some()
            {
                continue;
            }
            let spot = lines.along(who, ends.min.max(left));
            if stage.clip.y_range().contains(spot.y) {
                names.push(Name { who, y: spot.y, there: if begins { 0.3 } else { spot.there } });
            }
        }
        let room = stage.clip.y_range();
        let most = (room.span() / NAME) as usize;
        if names.len() > most {
            // Whoever is selected, there now, or in the most scenes.
            names.sort_by_key(|n| {
                let scenes = self.person(n.who).scenes.len();
                std::cmp::Reverse((self.lifted(stage, n.who), n.there >= 0.5, scenes))
            });
            names.truncate(most);
        }
        names.sort_by(|a, b| a.y.total_cmp(&b.y));
        let mut settle = Settle::default();
        let top = room.min + NAME / 2.0;
        let wish = |n: &Name| Wish { at: n.y - top, gap: NAME, weight: 1.0, tied: false };
        settle.settle(&names.iter().map(wish).collect::<Vec<_>>(), room.span() - NAME);

        let mut threads = Mesh::default();
        for (n, y) in names.iter().zip(settle.out.iter().map(|y| y + top)) {
            let person = self.person(n.who);
            let shine = light(stage, person.id, stage.shown.clone());
            let color = stage.t.tint(person.color).gamma_multiply(shine);
            let from = pos2(stage.head.right() - LEAD, y);
            let steps = if (n.y - y).abs() < 0.5 { 1 } else { 10 };
            let points = (0..=steps).map(|i| {
                let part = i as f32 / steps as f32;
                let at = pos2(lerp(from.x..=left, part), lerp(y..=n.y, ease(part)));
                let color = color.gamma_multiply(lerp(0.4..=1.0, n.there) * (0.3 + 0.7 * part));
                Point {
                    at,
                    width: lerp(1.0..=lerp(1.3..=3.8, n.there), part),
                    color,
                    halo: Color32::TRANSPARENT,
                }
            });
            ribbon(&mut threads, &points.collect::<Vec<_>>(), 1.0 / ui.ctx().pixels_per_point());
        }
        ui.painter().add(Shape::mesh(threads));
        let right = stage.head.right() - LEAD - 4.0;
        let places: Vec<_> = names
            .iter()
            .zip(settle.out.iter().map(|y| y + top))
            .map(|(n, y)| {
                let y = Rangef::point(y).expand(NAME / 2.0);
                (n.who, Rect::from_x_y_ranges(stage.head.left() + 10.0..=right, y), n.there)
            })
            .collect();
        for (who, rect, there) in places {
            let shine = light(stage, self.person(who).id, stage.shown.clone());
            let color = stage.t.tint(self.person(who).color).gamma_multiply(shine * lerp(0.72..=1.0, there));
            let mut job = self.name(&stage.t, who, self.lifted(stage, who), color);
            job.wrap = text::TextWrapping::truncate_at_width(rect.width());
            let line = ui.painter().layout_job(job);
            let rect = rect.with_min_x(rect.right() - line.size().x);
            ui.painter().galley(pos2(rect.left(), rect.center().y - line.size().y / 2.0), line, color);
            self.touch(ui, cx, who, rect.expand2(vec2(6.0, 0.0)));
        }
    }

    pub(super) fn head_of_rows(&mut self, ui: &mut Ui, cx: &mut Cx, stage: &Stage) {
        let t = &stage.t;
        for who in stage.rows(ROW, self.shown.len()) {
            let person = self.person(who);
            let y = Self::row(stage, who);
            let row = Rect::from_x_y_ranges(stage.head.x_range(), y);
            let shine = stage.focus.thread(person.id);
            let lifted = self.lifted(stage, who);
            if lifted {
                ui.painter().rect_filled(row.shrink2(vec2(8.0, 1.0)), 6.0, t.hover);
            }
            let dot = pos2(row.left() + 20.0, y.center());
            ui.painter().circle_filled(dot, 4.5, t.tint(person.color).gamma_multiply(shine));
            let count = widgets::text(widgets::number(person.scenes.len()), 11.5, 500.0, t.muted);
            let count = widgets::line(ui, count.color(t.muted.gamma_multiply(shine)), 60.0);
            let left = row.right() - 14.0 - count.size().x;
            widgets::paint_line(ui, left, y.center(), count);
            let weight = if lifted { 600.0 } else { 500.0 };
            let name = widgets::text(&person.name, 12.5, weight, t.text.gamma_multiply(shine));
            let name = widgets::line(ui, name, left - 8.0 - (row.left() + 32.0));
            widgets::paint_line(ui, row.left() + 32.0, y.center(), name);
            self.touch(ui, cx, who, row);
        }
    }

    /// Makes a name something to click.
    fn touch(&mut self, ui: &mut Ui, cx: &mut Cx, who: usize, rect: Rect) {
        let (id, name) = (self.person(who).id, self.person(who).name.clone());
        let r = ui.interact(rect.intersect(ui.clip_rect()), ui.scope_id().with(id), Sense::click());
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
        let target = Some(Target::Thread(id));
        if r.clicked() {
            self.picked = target;
        }
        if r.hovered() {
            self.pointed = target;
        }
        let r = r.on_hover_cursor(CursorIcon::PointingHand);
        Popup::context_menu(&r).show(|ui| {
            ui.set_min_width(200.0);
            let label = tr("Open the sheet");
            if widgets::menu_item(ui, &cx.theme, icons::NOTEBOOK_PEN, label, None).clicked()
                && let loom_core::story::ThreadId::Character(sheet) = id
            {
                cx.commands.push(Command::OpenSheet(sheet));
            }
        });
    }
}
