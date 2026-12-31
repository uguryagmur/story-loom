//! The bar above the canvas.

use super::{
    TimelineView,
    edit::{self, Beside},
    plan::{By, Key, Plan},
};
use crate::{
    cx::Cx,
    filter_bar::dropdown_width,
    i18n::{count, number, tr, tr_in},
    icons, widgets,
};
use eframe::egui::{self, *};
use loom_core::templates;

pub const NEW_SCENE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, egui::Key::N);

impl TimelineView {
    pub(super) fn toolbar(&mut self, ui: &mut Ui, cx: &mut Cx, plan: &Plan) {
        let t = cx.theme;
        let wide = ui.available_width() > 900.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let icon = |i| if wide { i } else { "" };
            let options = [
                (By::Characters, icon(icons::USERS), tr("Characters##people in the story")),
                (By::Plotlines, icon(icons::ROUTE), tr("Plotlines")),
                (By::Places, icon(icons::MAP_PIN), tr("Places##in the story")),
            ];
            widgets::segmented(ui, &t, &mut self.by, &options);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let (icon, name) = (icons::PANEL_RIGHT, tr("Scene details"));
                if widgets::icon_button(ui, &t, icon, name, self.panel).clicked() {
                    self.panel = !self.panel;
                }
                ui.add_space(4.0);
                let new = widgets::primary(
                    ui,
                    &t,
                    icons::PLUS,
                    if wide { tr("New scene") } else { tr("Scene##button that adds one") },
                );
                let new = new.on_hover_text(format!(
                    "{}  {}",
                    tr("New scene after the selected one"),
                    ui.ctx().format_shortcut(&NEW_SCENE)
                ));
                if new.clicked() {
                    self.new_scene(cx);
                }
                ui.add_space(6.0);
                if widgets::icon_button(ui, &t, icons::MAXIMIZE, tr("Show everything"), false).clicked() {
                    self.fit();
                }
                if widgets::icon_button(ui, &t, icons::ZOOM_IN, tr("Zoom in"), false).clicked() {
                    self.zoom(1.4, cx.nav.node);
                }
                if widgets::icon_button(ui, &t, icons::ZOOM_OUT, tr("Zoom out"), false).clicked() {
                    self.zoom(1.0 / 1.4, cx.nav.node);
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    self.structure_and_warning(ui, cx, plan, wide);
                });
            });
        });
    }

    /// The structure, and how many links are in the wrong order, in the room that is left.
    fn structure_and_warning(&mut self, ui: &mut Ui, cx: &mut Cx, plan: &Plan, wide: bool) {
        let t = cx.theme;
        let most = if wide { 220.0_f32 } else { 150.0 };
        let wrong: Vec<_> = plan.links.iter().filter(|l| l.wrong).collect();
        if wrong.is_empty() {
            return self.structure_menu(ui, cx, most.min(ui.available_width()));
        }
        let n = wrong.len();
        let name = count!(n, "{n} link to check", "{n} links to check");
        let label = if wide { name.clone() } else { number(n) };
        let label = widgets::text(format!("{}  {label}", icons::TRIANGLE_ALERT), 12.5, 600.0, t.danger);
        let width = widgets::line(ui, label.clone(), f32::INFINITY).size().x;
        let taken = width + 2.0 * ui.spacing().button_padding.x + 8.0;
        self.structure_menu(ui, cx, most.min(ui.available_width() - taken));
        let r = ui.add(Button::new(label).frame_when_inactive(false));
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
        let hint = tr("An effect happens before its cause. Click to go there.");
        if r.on_hover_text(hint).clicked() {
            // One after the other, starting after the selected scene.
            let here = cx.nav.node.and_then(|id| plan.column(id));
            let next = wrong.iter().position(|l| Some(l.to) == here).map_or(0, |i| i + 1);
            let l = wrong[next % wrong.len()];
            self.select(cx, plan, l.to);
            self.seen.0 = None;
        }
    }

    /// Adds a scene after the selected one, in the same lane.
    pub(super) fn new_scene(&mut self, cx: &mut Cx) {
        let plan = self.plan.as_ref().map(|p| &p.1);
        let last = plan.and_then(|p| p.columns.last()).map(|c| c.id);
        let scene = cx.nav.node.filter(|id| plan.is_some_and(|p| p.column(*id).is_some())).or(last);
        let lane = plan.zip(scene).and_then(|(plan, id)| {
            let lane = *plan.columns[plan.column(id)?].lanes.first()?;
            Some(plan.lanes[lane].key)
        });
        let at = scene.map(|scene| Beside { scene, after: true });
        self.add_scene(cx, at, lane.unwrap_or(Key::Without));
    }

    fn structure_menu(&mut self, ui: &mut Ui, cx: &mut Cx, most: f32) {
        let t = cx.theme;
        let now = cx.book.structure.as_ref().map(|s| s.name.clone());
        let label = now.as_deref().unwrap_or(tr("Structure##of the plot, such as three acts"));
        let r = widgets::dropdown(
            ui,
            &t,
            icons::MILESTONE,
            tr("Structure##of the plot, such as three acts"),
            label,
            dropdown_width(ui, label, most),
        );
        widgets::menu(&r, 240.0, |ui| {
            for s in templates::structures(|text| tr_in(cx.book.language, text)) {
                let on = now.as_ref() == Some(&s.name);
                if widgets::menu_choice(ui, &t, "", &s.name, on).clicked() && !on {
                    let replaced = now.is_some();
                    cx.edit("structure##undo", |b| b.structure = Some(s));
                    if replaced {
                        cx.say(tr("New structure. Undo brings the old beats back."));
                    }
                }
            }
            widgets::menu_line(ui, &t);
            if widgets::menu_item(ui, &t, icons::PLUS, tr("Add a beat"), None).clicked() {
                self.add_beat(cx);
            }
            if now.is_some() && widgets::menu_danger(ui, &t, icons::TRASH_2, tr("Remove structure")).clicked()
            {
                cx.edit("remove structure", |b| b.structure = None);
                cx.say(tr("Structure removed. Undo brings its beats back."));
            }
        });
    }

    /// Puts a new beat over the selected scene, or in the middle of what is on screen.
    fn add_beat(&mut self, cx: &mut Cx) {
        let Some(grid) = self.grid else { return };
        let selected = self.plan.as_ref().and_then(|p| p.1.column(cx.nav.node?));
        let column = selected.map_or(grid.column_at(grid.area.center().x), |c| c as f32);
        let at = column / grid.columns.max(1) as f32;
        let i = cx.edit("add beat", |b| {
            let beat = tr_in(b.language, "New beat##turning point of a plot");
            let structure = tr_in(b.language, "My structure##of a plot");
            edit::add_beat(b, beat, structure, at)
        });
        let x = grid.x(at.min(1.0) * grid.columns as f32).clamp(grid.area.left(), grid.area.right());
        let anchor = Rect::from_center_size(pos2(x, grid.area.top()), vec2(20.0, 4.0));
        self.popover = Some((super::About::Beat(i), anchor));
    }
}
