//! The journeys one can switch on and off, below the list on the left.

use super::{MapView, sheet_name};
use crate::{
    cx::Cx,
    i18n::{count, tr},
    icons,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use loom_core::SheetId;
use std::collections::BTreeSet;

const ROW: f32 = 28.0;

/// The colour of a character, or that of the story itself.
pub fn journey_color(cx: &Cx, t: &Theme, who: Option<SheetId>) -> Color32 {
    who.and_then(|id| cx.book.sheets.get(&id)).map_or(t.muted, |s| t.tint(s.color))
}

/// The room the panel needs for the name of the journey that is always there.
pub fn width(ui: &Ui, t: &Theme) -> f32 {
    let name = widgets::text(tr("The whole story"), 13.0, 600.0, t.text);
    widgets::line(ui, name, 200.0).size().x + 110.0
}

impl MapView {
    /// The journeys the author wants to see while she follows nobody.
    pub(super) fn chosen(&self) -> BTreeSet<Option<SheetId>> {
        self.paths.clone().unwrap_or_else(|| self.stage.first_choice().into_iter().collect())
    }

    pub(super) fn legend(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.stage.journeys.iter().all(|j| j.stops.is_empty()) {
            return;
        }
        let t = cx.theme;
        let room = ui.available_height() * 0.45;
        let frame = Frame::new().inner_margin(Margin { top: 8, ..Margin::ZERO });
        Panel::bottom("map-legend").resizable(false).frame(frame).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(widgets::title(tr("Journeys"), 16.0, t.text));
            ui.add_space(4.0);
            if let Some(who) = cx.nav.playhead.follow.filter(|id| cx.book.sheets.contains_key(id)) {
                self.legend_row(ui, cx, Some(who), true, false);
                ui.add_space(4.0);
                if widgets::quiet(ui, &t, icons::USERS, tr("Show everybody")).clicked() {
                    cx.nav.playhead.follow = None;
                }
                return;
            }
            let all: Vec<_> = self.stage.journeys.iter().map(|j| j.who).collect();
            let height = room.min(all.len() as f32 * ROW);
            let list =
                ScrollArea::vertical().id_salt("legend").min_scrolled_height(height).max_height(height);
            list.auto_shrink([false, true]).show_rows(ui, ROW, all.len(), |ui, range| {
                for who in &all[range] {
                    let on = self.chosen().contains(who);
                    if self.legend_row(ui, cx, *who, on, true) {
                        let mut paths = self.chosen();
                        if !paths.remove(who) {
                            paths.insert(*who);
                        }
                        self.paths = Some(paths);
                    }
                }
            });
        });
    }

    /// Returns whether the author clicked it.
    fn legend_row(&self, ui: &mut Ui, cx: &Cx, who: Option<SheetId>, on: bool, can_click: bool) -> bool {
        let t = cx.theme;
        let sense = if can_click { Sense::click() } else { Sense::hover() };
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), sense);
        if can_click && (r.hovered() || r.has_focus()) {
            ui.painter().rect_filled(rect, 7.0, t.hover);
        }
        let name = who.map_or(tr("The whole story"), |id| sheet_name(cx.book, id));
        let color = journey_color(cx, &t, who);
        let (x, y) = (rect.left(), rect.center().y);
        let (from, to) = (pos2(x + 4.0, y), pos2(x + 22.0, y));
        if on {
            ui.painter().line_segment([from, to], Stroke::new(3.0, color));
            ui.painter().circle_filled(to, 4.5, color);
        } else {
            ui.painter().line_segment([from, to], Stroke::new(1.5, t.line));
            ui.painter().circle(to, 3.5, t.panel, Stroke::new(1.5, t.faint));
        }
        let stops = self.stage.journey(who).map_or(0, |j| j.stops.len());
        let count = widgets::line(ui, widgets::text(widgets::number(stops), 11.5, 450.0, t.muted), 50.0);
        let right = rect.right() - 8.0 - count.size().x;
        widgets::paint_line(ui, right, y, count);
        let (weight, color) = if on { (600.0, t.text) } else { (450.0, t.muted) };
        let text = widgets::text(name, 13.0, weight, color);
        widgets::paint_line(ui, x + 36.0, y, widgets::line(ui, text, right - x - 42.0));
        r.widget_info(|| WidgetInfo::selected(Role::CheckBox, can_click, on, name));
        let hint =
            count!(stops, "{name}: {n} scene on this map", "{name}: {n} scenes on this map", name = name);
        r.on_hover_text(hint).clicked()
    }
}
