//! The names of the lanes on the left.

use super::{
    About, TimelineView,
    canvas::Hit,
    edit,
    grid::{FOOT, Grid},
    paint::initial,
    plan::{By, Key, Plan},
};
use crate::{
    cx::Cx,
    i18n::{msg, tr},
    icons,
    theme::mix,
    widgets,
};
use eframe::egui::*;

impl TimelineView {
    pub(super) fn names(&mut self, ui: &mut Ui, cx: &mut Cx, plan: &Plan, grid: &Grid, over: Hit) {
        let t = cx.theme;
        let full = ui.max_rect().with_max_x(grid.area.left());
        ui.painter().rect_filled(full, 0.0, t.panel);
        let foot = full.with_min_y(full.bottom() - FOOT);
        let list = full.with_min_y(grid.area.top()).with_max_y(foot.top());
        let painter = ui.painter_at(list);
        let hovered = match over {
            Hit::Cell(_, l) | Hit::Gap(_, l) => Some(l),
            Hit::Card(c) => Some(plan.columns[c].lanes[0]),
            _ => None,
        };
        for (l, lane) in plan.lanes.iter().enumerate() {
            let rect = Rect::from_x_y_ranges(full.x_range(), grid.lane_rect(l).y_range());
            let visible = rect.intersect(list);
            if !visible.is_positive() {
                continue;
            }
            let row = rect.shrink2(vec2(6.0, 1.0));
            let without = lane.key == Key::Without;
            let r = ui.interact(visible, ui.make_persistent_id(("lane", lane.key)), Sense::click());
            r.widget_info(|| WidgetInfo::labeled(Role::RowHeader, true, &lane.name));
            let color = t.tint(lane.color);
            let followed = cx.nav.playhead.follow.is_some_and(|f| lane.key == Key::Sheet(f));
            if followed {
                painter.rect_filled(row, 8.0, t.selection);
            } else if hovered == Some(l) || (r.hovered() && !without) {
                painter.rect_filled(row, 8.0, t.hover);
            }
            let radius = (grid.row * 0.2).clamp(5.0, 11.0);
            let mut x = row.left() + 8.0 + radius;
            let y = rect.center().y;
            if without {
                painter.circle_stroke(pos2(x, y), radius * 0.7, Stroke::new(1.2, t.faint));
            } else if self.by == By::Characters {
                initial(&painter, &t, pos2(x, y), radius, &lane.name, lane.color);
            } else {
                painter.circle_filled(pos2(x, y), radius * 0.6, color);
            }
            x += radius + 8.0;
            let count = widgets::line(
                ui,
                widgets::text(widgets::number(lane.columns.len()), 11.0, 500.0, t.faint),
                40.0,
            );
            let room = row.right() - 8.0 - count.size().x - 6.0 - x;
            painter.galley(
                pos2(row.right() - 8.0 - count.size().x, y - count.size().y / 2.0),
                count,
                t.faint,
            );
            let (weight, color) = if without { (450.0, t.muted) } else { (600.0, t.text) };
            let name = widgets::text(lane.name.as_str(), 13.0, weight, color);
            let two = grid.row >= 54.0 && !lane.note.trim().is_empty();
            let rows = if grid.row >= 54.0 && !two { 2 } else { 1 };
            let name = super::paint::lines(ui, name, room, rows);
            let up = if two { 8.0 } else { 0.0 };
            painter.galley(pos2(x, y - up - name.size().y / 2.0), name, color);
            if two {
                let note = widgets::line(ui, widgets::text(lane.note.as_str(), 11.0, 400.0, t.muted), room);
                painter.galley(pos2(x, y + up - note.size().y / 2.0 + 1.0), note, t.muted);
            }
            if without {
                continue;
            }
            if r.clicked() || r.secondary_clicked() {
                self.popover = Some((About::Lane(lane.key), visible));
            }
            let r = r.on_hover_cursor(CursorIcon::PointingHand);
            if self.popover.is_none() {
                r.on_hover_text(format!("{}\n{}", lane.name, tr("Click to rename or recolour")));
            }
        }

        for (name, y) in &self.row_names {
            let name = widgets::line(ui, widgets::text(*name, 11.0, 450.0, t.faint), full.width());
            let at = pos2(full.right() - 12.0 - name.size().x, y - name.size().y / 2.0);
            ui.painter().galley(at, name, t.faint);
        }

        let line = Stroke::new(1.0, t.line);
        ui.painter().rect_filled(foot, 0.0, t.panel);
        ui.painter().hline(foot.x_range(), foot.top(), Stroke::new(1.0, mix(t.panel, t.line, 0.8)));
        ui.painter().hline(full.x_range(), grid.area.top() - 0.5, line);
        ui.painter().vline(full.right() - 0.5, full.y_range(), line);
        let label = match self.by {
            By::Characters => tr("New character"),
            By::Plotlines => tr("New plotline"),
            By::Places => tr("New place"),
        };
        let inside = UiBuilder::new().max_rect(foot.shrink2(vec2(6.0, 6.0)));
        let r = ui.scope_builder(inside, |ui| {
            ui.spacing_mut().button_padding.x = 8.0;
            let words = widgets::text(label, 13.0, 500.0, t.muted);
            // Beside the words are the icon and the margins.
            let fits = widgets::line(ui, words, f32::INFINITY).size().x + 40.0 <= ui.available_width();
            let short = if fits { label } else { tr("Add##verb") };
            widgets::quiet_named(ui, &t, icons::PLUS, short, label, None)
        });
        if r.inner.clicked() {
            let by = self.by;
            let undo = match by {
                By::Characters => msg!("add character"),
                By::Plotlines => msg!("add plotline"),
                By::Places => msg!("add place"),
            };
            let key = cx.edit(undo, |b| edit::add_lane(b, by, ""));
            self.popover = Some((About::Lane(key), r.inner.rect));
            self.write_name = true;
        }
    }
}
