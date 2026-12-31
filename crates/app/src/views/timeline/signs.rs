//! What the canvas answers to the mouse: handles, plus signs, tooltips and what is dragged.

use super::{
    TimelineView,
    canvas::{Drag, Hit, beside, hit},
    links::Way,
    paint::{self, Picture},
    plan::{Key, Plan, scene_name},
};
use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::*;

impl TimelineView {
    /// What is being dragged, drawn above everything else on the canvas. `in_chapters` names
    /// the chapter it goes to.
    pub(super) fn dragged(&mut self, ui: &Ui, picture: &Picture, in_chapters: bool) {
        let (t, g) = (&picture.t, &picture.grid);
        let Some(at) = ui.input(|i| i.pointer.latest_pos()) else { return };
        let painter = ui.painter_at(g.area);
        match self.drag {
            Some(Drag::Card { id, knot, grip, .. }) => {
                let Some(c) = picture.plan.column(id) else { return };
                let side = beside(picture.plan, g, at.x).filter(|b| b.scene != id && !knot);
                let boundary = side
                    .and_then(|b| Some(picture.plan.column(b.scene)? as f32 + f32::from(u8::from(b.after))));
                paint::landing(&painter, t, g, boundary, g.lane_at(at.y));
                let chapters = &picture.plan.chapters;
                let target = side.filter(|_| in_chapters).and_then(|b| picture.plan.column(b.scene));
                let chapter = chapters.iter().find(|b| target.is_some_and(|c| b.columns.contains(&c)));
                if let (Some(b), Some(chapter)) = (boundary, chapter) {
                    paint::pill(ui, &painter, t, pos2(g.x(b), g.area.top() + 14.0), &chapter.label);
                }
                if knot {
                    let color = t.accent;
                    painter.circle(at + grip, g.knot_radius() + 2.0, color, Stroke::new(2.0, t.bg));
                } else {
                    let rect = Rect::from_center_size(at + grip, picture.card_rect(c).size());
                    painter.add(t.shadow(20).as_shape(rect, 9.0));
                    picture.card(ui, &painter, c, rect, false);
                }
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            }
            Some(Drag::Link(from)) => {
                let Some(c) = picture.plan.column(from) else { return };
                let start = picture.card_rect(c).right_center();
                Way::loose(start, at).paint(&painter, t.accent, 2.0, 8.0);
                if let Hit::Card(c) | Hit::Handle(c) = hit(picture, at) {
                    let rect = picture.card_rect(c).expand(3.0);
                    painter.rect_stroke(rect, 11.0, Stroke::new(2.0, t.accent), StrokeKind::Outside);
                }
                ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            }
            Some(Drag::Pan) => return ui.ctx().set_cursor_icon(CursorIcon::Grabbing),
            _ => return,
        }
        // Near an edge the canvas moves along.
        let inner = g.area.shrink(28.0);
        let push = (at - at.clamp(inner.min, inner.max)).clamp(Vec2::splat(-28.0), Vec2::splat(28.0));
        if push != Vec2::ZERO && inner.is_positive() {
            self.camera.stop();
            self.camera.offset += push * ui.input(|i| i.stable_dt).min(0.05) * 18.0;
            ui.ctx().request_repaint();
        }
    }

    /// Shows what a click would do.
    pub(super) fn signs(&self, ui: &Ui, picture: &Picture, over: Hit, pointer: Option<Pos2>) {
        let (t, g, plan) = (&picture.t, &picture.grid, picture.plan);
        let painter = ui.painter_at(g.area);
        let handle = |c: usize| {
            let at = picture.card_rect(c).right_center();
            let on = over == Hit::Handle(c);
            painter.circle(at, if on { 6.5 } else { 5.0 }, t.raised, Stroke::new(2.0, t.accent));
        };
        let plus = |at: Pos2| {
            painter.circle_filled(at, 9.0, t.accent);
            painter.text(at, Align2::CENTER_CENTER, icons::PLUS, FontId::proportional(12.0), t.raised);
        };
        if let Some(from) = self.linking.and_then(|id| plan.column(id)) {
            if let Some(p) = pointer {
                let start = picture.card_rect(from).right_center();
                Way::loose(start, p).paint(&painter, t.accent, 2.0, 8.0);
            }
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            return;
        }
        if let Some(c) = picture.selected.filter(|_| g.scale >= 40.0 && self.drag.is_none()) {
            handle(c);
        }
        let mut cursor = CursorIcon::PointingHand;
        match over {
            Hit::Card(c) if g.scale >= 40.0 => handle(c),
            Hit::Handle(c) => {
                handle(c);
                cursor = CursorIcon::Crosshair;
            }
            Hit::Cell(c, l) if !plan.holds(c, l) => {
                let color = t.tint(plan.lanes[l].color);
                let r = (g.knot_radius() + 2.0).max(4.0);
                painter.circle(g.knot(c as f32, l), r, t.bg, Stroke::new(1.5, color));
                if r > 6.0 {
                    let font = FontId::proportional(r * 1.3);
                    painter.text(g.knot(c as f32, l), Align2::CENTER_CENTER, icons::PLUS, font, color);
                }
            }
            Hit::Cell(c, l) => {
                let stroke = Stroke::new(1.5, t.tint(plan.lanes[l].color));
                painter.circle_stroke(g.knot(c as f32, l), g.knot_radius() + 4.0, stroke);
            }
            Hit::Gap(c, l) => {
                let x = g.x(c as f32) + if c == g.columns { 22.0 } else { 0.0 };
                let lane = g.lane_rect(l).shrink(6.0);
                if c < g.columns {
                    painter.vline(x, lane.y_range(), Stroke::new(1.5, t.accent));
                }
                plus(pos2(x, lane.center().y));
            }
            Hit::Nothing => cursor = CursorIcon::Default,
            _ => {}
        }
        if pointer.is_some() {
            ui.ctx().set_cursor_icon(cursor);
        }
    }

    pub(super) fn tooltip(&self, ui: &mut Ui, cx: &Cx, plan: &Plan, over: Hit) {
        let t = cx.theme;
        let scene = |c: usize| cx.book.node(plan.columns[c].id);
        let quiet = |ui: &mut Ui, s: String| ui.label(widgets::text(s, 12.5, 400.0, t.muted));
        ui.set_max_width(280.0);
        match over {
            Hit::Card(c) | Hit::Column(c) => {
                let n = scene(c);
                ui.label(widgets::text(scene_name(n), 13.5, 600.0, t.text));
                let told = n.pov.and_then(|p| cx.book.sheets.get(&p)).map(|s| s.name.clone());
                let facts = [Some(n.when.clone()), told, Some(widgets::status_name(n.status).into())];
                let facts: Vec<_> = facts.into_iter().flatten().filter(|s| !s.trim().is_empty()).collect();
                quiet(ui, facts.join(" · "));
                if !n.synopsis.trim().is_empty() {
                    quiet(ui, n.synopsis.clone());
                }
            }
            Hit::Handle(_) => _ = quiet(ui, tr("Drag to the scene that this one leads to").into()),
            Hit::Cell(c, l) => {
                let (lane, title) = (&plan.lanes[l].name, scene_name(scene(c)));
                let text = if plan.holds(c, l) {
                    tr!(
                        "Take {lane} out of “{scene}”##a character, plotline or place",
                        lane = lane,
                        scene = title
                    )
                } else {
                    tr!("Add {lane} to “{scene}”##a character, plotline or place", lane = lane, scene = title)
                };
                quiet(ui, text);
            }
            Hit::Gap(_, l) if plan.lanes[l].key == Key::Without => _ = quiet(ui, tr("New scene here").into()),
            Hit::Gap(_, l) => {
                quiet(ui, tr!("New scene here for {lane}", lane = plan.lanes[l].name));
            }
            Hit::Link(id) => {
                let Some(l) = plan.links.iter().find(|l| l.id == id) else { return };
                let names = format!(
                    "{}  {}  {}",
                    scene_name(scene(l.from)),
                    icons::ARROW_RIGHT,
                    scene_name(scene(l.to))
                );
                ui.label(widgets::text(names, 13.0, 600.0, t.text));
                if !l.note.is_empty() {
                    quiet(ui, l.note.clone());
                }
                if l.wrong {
                    let text = tr("The effect happens before its cause. Click to see more.");
                    ui.label(widgets::text(text, 12.5, 500.0, t.danger));
                }
            }
            Hit::Nothing => {}
        }
    }
}
