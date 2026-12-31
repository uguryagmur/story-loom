//! The canvas: scrolling, zooming, and everything that is done with the mouse.

use super::{
    About, TimelineView,
    edit::{self, Beside},
    grid::{CELLS, Grid},
    header::Header,
    paint::Picture,
    plan::{self, Key, Plan, scene_name},
};
use crate::{
    cx::{Command, Cx},
    i18n::{msg, tr},
    playback::{self, Moment},
};
use eframe::egui::{self, *};
use loom_core::{LinkId, NodeId, moment::Order};

/// What is under the mouse.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Hit {
    #[default]
    Nothing,
    Card(usize),
    /// The round handle a link is pulled from.
    Handle(usize),
    Link(LinkId),
    /// A cell of a lane where the scene could be, or is with a knot.
    Cell(usize, usize),
    /// The rest of a column.
    Column(usize),
    /// Between two scenes: the column that a new one would get, and its lane.
    Gap(usize, usize),
}
impl Hit {
    pub fn column(self) -> Option<usize> {
        match self {
            Self::Card(c) | Self::Handle(c) | Self::Cell(c, _) | Self::Column(c) => Some(c),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drag {
    Pan,
    /// A card, or with `knot` only its place in one lane. `grip` is where the mouse holds it.
    Card {
        id: NodeId,
        from: Key,
        knot: bool,
        grip: Vec2,
    },
    Link(NodeId),
    Beat {
        index: usize,
        at: f32,
    },
}

pub fn hit(picture: &Picture, pos: Pos2) -> Hit {
    let (g, plan) = (&picture.grid, picture.plan);
    if !g.area.contains(pos) {
        return Hit::Nothing;
    }
    let at = g.column_at(pos.x);
    let column = Some(at as usize).filter(|c| *c < g.columns);
    if g.scale >= 40.0 {
        for c in [g.column_at(pos.x - 7.0) as usize, at as usize] {
            if c < g.columns && picture.card_rect(c).right_center().distance(pos) < 7.0 {
                return Hit::Handle(c);
            }
        }
    }
    if let Some(c) = column.filter(|c| picture.card_rect(*c).contains(pos)) {
        return Hit::Card(c);
    }
    let near = plan.links.iter().enumerate().map(|(i, l)| (picture.way(i).distance(pos), l.id));
    if let Some((_, id)) = near.filter(|(d, _)| *d < 6.0).min_by(|a, b| a.0.total_cmp(&b.0)) {
        return Hit::Link(id);
    }
    let lane = g.lane_at(pos.y);
    if let Some(l) = lane
        && (column.is_none() || (g.scale >= 60.0 && (at - at.round()).abs() * g.scale < 8.0))
    {
        return Hit::Gap(at.round().min(g.columns as f32) as usize, l);
    }
    match (column, lane) {
        (None, _) => Hit::Nothing,
        (Some(c), Some(l)) if g.scale >= CELLS && plan.lanes[l].key != Key::Without => {
            let free = !plan.holds(c, l);
            let knot = plan.columns[c].lanes[0] != l && g.knot(c as f32, l).distance(pos) < 14.0;
            if free || knot { Hit::Cell(c, l) } else { Hit::Column(c) }
        }
        (Some(c), _) => Hit::Column(c),
    }
}

/// Beside which scene something dropped at `x` lands.
pub fn beside(plan: &Plan, grid: &Grid, x: f32) -> Option<Beside> {
    let at = grid.column_at(x).clamp(0.0, (grid.columns as f32 - 0.01).max(0.0));
    let scene = plan.columns.get(at as usize)?.id;
    Some(Beside { scene, after: at.fract() > 0.5 })
}

impl TimelineView {
    pub(super) fn canvas(&mut self, ui: &mut Ui, cx: &mut Cx, moment: &Moment) {
        let (t, all) = (cx.theme, ui.available_rect_before_wrap());
        let plan = self.plan(&moment.line, cx, ui.input(|i| i.time));
        let id = ui.make_persistent_id("canvas");
        let canvas = ui.interact(all, id, Sense::click_and_drag());
        canvas.widget_info(|| WidgetInfo::labeled(Role::Canvas, true, tr("Timeline##name of a screen")));

        // Before anything reacts to the end of the drag.
        if self.drag.is_some() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, egui::Key::Escape)) {
            self.drag = None;
            ui.ctx().stop_dragging();
        }
        let moving = self.camera.step(ui.input(|i| i.stable_dt));
        let side = if all.width() < 640.0 { 124.0 } else { 172.0 };
        let header = Header::new(ui, cx.book, &plan, self.camera.scale, self.drag, all.height());
        let area = Rect::from_min_max(all.min + vec2(side, header.height()), all.max);
        self.look(ui, cx, &canvas, area, &plan, moment);
        let grid = Grid::new(area, self.camera, plan.columns.len(), plan.lanes.len());
        (self.camera.scale, self.camera.offset) = (grid.scale, grid.offset);

        let (spots, gliding) = self.spots(&plan, ui.input(|i| i.time));
        let dim = self.dim(cx, &plan, moment);
        let mut picture = Picture {
            t,
            book: cx.book,
            plan: &plan,
            grid,
            spots: &spots,
            dim: &dim,
            selected: cx.nav.node.and_then(|id| plan.column(id)),
            now: moment.now,
            light: moment.light(),
            follow: cx.nav.playhead.follow,
            lifted: None,
            hovered: None,
            hovered_link: None,
        };
        let pointer = canvas.hover_pos().filter(|_| self.drag.is_none());
        let over = pointer.map_or(Hit::Nothing, |p| hit(&picture, p));
        let pressed = ui.input(|i| i.pointer.press_origin()).map_or(Hit::Nothing, |p| hit(&picture, p));
        picture.hovered = over.column().filter(|_| !matches!(over, Hit::Cell(..)));
        if let Hit::Link(id) = over {
            picture.hovered_link = Some(id);
        }
        if let Some(Drag::Card { id, knot: false, .. }) = self.drag {
            picture.lifted = plan.column(id);
        }

        ui.painter().rect_filled(all, 0.0, t.bg);
        picture.paint(ui);
        for i in grid.shown() {
            let rect = picture.card_rect(i).intersect(area);
            if rect.is_positive() {
                let n = cx.book.node(plan.columns[i].id);
                let r = ui.interact(rect, id.with(plan.columns[i].id), Sense::hover());
                let on = picture.selected == Some(i);
                r.widget_info(|| WidgetInfo::selected(Role::Button, true, on, scene_name(n)));
            }
        }
        self.signs(ui, &picture, over, pointer);
        self.dragged(ui, &picture, cx.nav.playhead.order == Order::Reading);

        self.header(ui, cx, &plan, &grid, &header, over);
        self.names(ui, cx, &plan, &grid, over);
        self.scroll_bars(ui, &t, &grid, id);

        self.pointer(ui, cx, &canvas, &plan, &grid, over, pressed);
        self.keys(ui, cx, &canvas, &plan);
        self.context_menu(cx, &canvas, &plan, over);
        if over != Hit::Nothing && self.popover.is_none() && self.linking.is_none() {
            canvas.on_hover_ui_at_pointer(|ui| self.tooltip(ui, cx, &plan, over));
        }
        if moving || gliding {
            ui.ctx().request_repaint();
        }
    }

    // --- looking around --------------------------------------------------------------------

    fn look(&mut self, ui: &Ui, cx: &Cx, canvas: &Response, area: Rect, plan: &Plan, moment: &Moment) {
        let grid = |camera| Grid::new(area, camera, plan.columns.len(), plan.lanes.len());
        let selected = cx.nav.node.and_then(|id| plan.column(id));
        let lane = |c: usize| plan.columns[c].lanes[0];
        let (order, width) = (cx.nav.playhead.order, area.width());
        if !self.placed {
            self.placed = true;
            if let Some((_, camera)) = self.kept.remove(&self.book) {
                self.camera = camera;
            } else {
                let fit = grid(self.camera).fit();
                // A long book starts at the selected scene, with titles.
                self.camera.scale = if fit >= CELLS { fit } else { 140.0 };
                self.camera.offset =
                    selected.map_or(Vec2::ZERO, |c| grid(self.camera).reveal(c, lane(c), true));
            }
            if let Some(now) = moment.now.filter(|n| *n < plan.columns.len()) {
                self.camera.offset = grid(self.camera).reveal(now, lane(now), true);
            }
            self.seen = (cx.nav.node, moment.now, order, self.by, width);
        }
        let ahead = grid(self.camera.ahead());
        let (node, now, old_order, by, old_width) = self.seen;
        let resorted = (old_order, by) != (order, self.by);
        let target = match (moment.now, selected) {
            (Some(n), _) if (now != moment.now || resorted) && n < plan.columns.len() => Some((n, true)),
            (_, Some(c)) if node != cx.nav.node || resorted || width < old_width - 0.5 => Some((c, resorted)),
            _ => None,
        };
        self.seen = (cx.nav.node, moment.now, order, self.by, width);
        if let Some((c, centre)) = target {
            self.camera.glide_to(ahead.scale, ahead.reveal(c, lane(c), centre));
        }

        if !canvas.contains_pointer() {
            return;
        }
        let (scroll, zoom) = ui.input(|i| (i.smooth_scroll_delta(), i.zoom_delta()));
        if zoom != 1.0
            && let Some(p) = ui.input(|i| i.pointer.hover_pos())
        {
            let now = grid(self.camera);
            self.camera.stop();
            (self.camera.scale, self.camera.offset) = now.zoomed(zoom, p.max(area.min));
            self.popover = None;
        } else if scroll != Vec2::ZERO {
            self.camera.stop();
            self.camera.offset -= scroll;
            self.popover = None;
        }
    }

    /// Zooms around the current or the selected card if it is on screen, for the buttons.
    pub(super) fn zoom(&mut self, factor: f32, selected: Option<NodeId>) {
        let Some(grid) = &self.grid else { return };
        let ahead = Grid::new(grid.area, self.camera.ahead(), grid.columns, grid.lanes);
        let card = self.plan.as_ref().and_then(|(_, plan)| {
            let column = self.seen.1.or(plan.column(selected?)).filter(|c| *c < plan.columns.len())?;
            Some(ahead.card((column as f32, plan.columns[column].lanes[0] as f32)).center())
        });
        let around = card.filter(|p| grid.area.contains(*p)).unwrap_or(grid.area.center());
        let (scale, offset) = ahead.zoomed(factor, around);
        self.camera.glide_to(scale, offset);
    }
    pub(super) fn fit(&mut self) {
        if let Some(grid) = &self.grid {
            self.camera.glide_to(grid.fit(), Vec2::ZERO);
        }
    }

    fn scroll_bars(&mut self, ui: &Ui, t: &crate::theme::Theme, grid: &Grid, id: Id) {
        self.grid = Some(*grid);
        let (size, view) = (grid.size(), grid.area);
        for d in 0..2 {
            if size[d] <= view.size()[d] + 0.5 {
                continue;
            }
            let track = view.size()[d] - 16.0;
            let long = (track * view.size()[d] / size[d]).max(28.0);
            let travel = (track - long) / (size[d] - view.size()[d]);
            let mut rect = Rect::from_min_size(view.max - Vec2::splat(9.0), Vec2::splat(6.0));
            rect.min[d] = view.min[d] + 8.0 + grid.offset[d] * travel;
            rect.max[d] = rect.min[d] + long;
            let r = ui.interact(rect.expand(3.0), id.with(("bar", d)), Sense::drag());
            if r.dragged() && travel > 0.0 {
                self.camera.stop();
                self.camera.offset[d] += r.drag_delta()[d] / travel;
            }
            let color = if r.hovered() || r.dragged() { t.muted } else { t.faint.gamma_multiply(0.55) };
            ui.painter().rect_filled(rect, 3.0, color);
        }
    }

    // --- the mouse -------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn pointer(
        &mut self,
        ui: &Ui,
        cx: &mut Cx,
        canvas: &Response,
        plan: &Plan,
        grid: &Grid,
        over: Hit,
        pressed: Hit,
    ) {
        if canvas.drag_started_by(PointerButton::Primary) {
            let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or_default();
            let card = |c: usize, l: usize, knot| {
                let at = if knot { grid.knot(c as f32, l) } else { grid.card((c as f32, l as f32)).center() };
                Drag::Card { id: plan.columns[c].id, from: plan.lanes[l].key, knot, grip: at - origin }
            };
            self.drag = Some(match pressed {
                Hit::Card(c) => card(c, plan.columns[c].lanes[0], false),
                Hit::Cell(c, l) if plan.holds(c, l) => card(c, l, true),
                Hit::Handle(c) => Drag::Link(plan.columns[c].id),
                _ => Drag::Pan,
            });
            (self.popover, self.linking) = (None, None);
        } else if canvas.drag_started() {
            self.drag = Some(Drag::Pan);
        }
        if self.drag == Some(Drag::Pan) {
            self.camera.stop();
            self.camera.offset -= canvas.drag_delta();
        }
        if canvas.drag_stopped()
            && !matches!(self.drag, Some(Drag::Beat { .. }))
            && let Some(drag) = self.drag.take()
            && let Some(p) = canvas.interact_pointer_pos()
        {
            self.drop(cx, plan, grid, drag, p);
        }

        if canvas.clicked() {
            // The keys belong to the timeline again, not to the field one was writing in.
            if let Some(field) = ui.memory(|m| m.focused()) {
                ui.memory_mut(|m| m.surrender_focus(field));
            }
            self.click(cx, plan, grid, over, canvas.interact_pointer_pos().unwrap_or_default());
        }
        if canvas.double_clicked()
            && let Hit::Card(c) | Hit::Column(c) = over
        {
            cx.commands.push(Command::Write(plan.columns[c].id));
        }
    }

    pub(super) fn select(&mut self, cx: &mut Cx, plan: &Plan, column: usize) {
        cx.nav.node = Some(plan.columns[column].id);
        self.panel = true;
        let p = &mut cx.nav.playhead;
        let moment = p.at.is_some().then_some(column);
        if moment.is_some() {
            playback::go_to(p, &plan.line, column);
        }
        // It is under the mouse, so nothing has to move.
        (self.seen.0, self.seen.1) = (cx.nav.node, moment);
    }

    fn click(&mut self, cx: &mut Cx, plan: &Plan, grid: &Grid, over: Hit, at: Pos2) {
        if let Some(from) = self.linking.take() {
            if let Hit::Card(c) | Hit::Handle(c) = over {
                self.link(cx, from, plan.columns[c].id, at);
            }
            return;
        }
        match over {
            Hit::Nothing => {}
            Hit::Card(c) | Hit::Handle(c) | Hit::Column(c) => self.select(cx, plan, c),
            Hit::Link(id) => self.popover = Some((About::Link(id), Rect::from_pos(at).expand(6.0))),
            Hit::Cell(c, l) => toggle(cx, plan, c, l),
            Hit::Gap(c, l) => self.add_scene(cx, gap(plan, c), plan.lanes[l].key),
        }
        self.camera_keeps(grid);
    }
    /// A click never scrolls the canvas away under the mouse.
    fn camera_keeps(&mut self, grid: &Grid) {
        self.camera.stop();
        self.camera.offset = grid.offset;
    }

    pub(super) fn add_scene(&mut self, cx: &mut Cx, at: Option<Beside>, lane: Key) {
        let (order, volume) = (cx.nav.playhead.order, cx.volume());
        if let Some(id) = cx.edit("add scene", |b| edit::add_scene(b, volume, order, at, lane)) {
            cx.nav.node = Some(id);
            (self.panel, self.write_title) = (true, true);
        }
    }

    fn link(&mut self, cx: &mut Cx, from: NodeId, to: NodeId, at: Pos2) {
        if edit::can_link(cx.book, from, to) {
            let id = cx.edit("add link", |b| edit::add_link(b, from, to));
            self.popover = Some((About::Link(id), Rect::from_pos(at).expand(6.0)));
        } else if from != to {
            cx.say(tr("These scenes are linked already."));
        }
    }

    fn drop(&mut self, cx: &mut Cx, plan: &Plan, grid: &Grid, drag: Drag, at: Pos2) {
        match drag {
            Drag::Link(from) => {
                let column = grid.column_at(at.x);
                let c = Some(column as usize).filter(|c| column >= 0.0 && *c < grid.columns);
                let on = |c: &usize| {
                    let lane = plan.columns[*c].lanes[0] as f32;
                    grid.card((*c as f32, lane)).expand(6.0).contains(at)
                };
                if let Some(c) = c.filter(on) {
                    self.link(cx, from, plan.columns[c].id, at);
                }
            }
            Drag::Card { id, from, knot, .. } if grid.area.expand(12.0).contains(at) => {
                let to = grid.lane_at(at.y).map(|l| plan.lanes[l].key).filter(|k| *k != from);
                let order = cx.nav.playhead.order;
                let place = beside(plan, grid, at.x)
                    .filter(|b| b.scene != id && !knot)
                    .and_then(|b| edit::destination(cx.book, order, id, b));
                if to.is_none() && place.is_none() {
                    return;
                }
                let by = self.by;
                cx.edit("move scene", |b| {
                    match to {
                        Some(Key::Without) if !knot => edit::clear_lanes(b, id, by),
                        Some(to) => edit::change_lane(b, id, from, to),
                        None => {}
                    }
                    if let Some(place) = place {
                        edit::put(b, id, place);
                    }
                });
            }
            _ => {}
        }
    }

    /// Scenes that step back: filtered out, still to come, or without the followed character.
    pub(super) fn dim(&mut self, cx: &Cx, plan: &Plan, moment: &Moment) -> Vec<bool> {
        if self.matches.as_ref().is_none_or(|m| m.0 != self.filter) {
            let all = self.filter.is_empty();
            let found = plan.columns.iter().map(|c| all || self.filter.matches(cx.book, c.id)).collect();
            self.matches = Some((self.filter.clone(), found));
        }
        let found = self.matches.as_ref().map_or(&[][..], |m| &m.1);
        let follow = cx.nav.playhead.follow.filter(|f| cx.book.sheets.contains_key(f)).map(Key::Sheet);
        let dim = |(i, c): (usize, &plan::Column)| {
            !found.get(i).copied().unwrap_or(true)
                || moment.now.is_some_and(|n| i > n)
                || follow.is_some_and(|f| !plan::holds(cx.book.node(c.id), f))
        };
        plan.columns.iter().enumerate().map(dim).collect()
    }
}

/// The scene beside which a new one in this gap goes.
fn gap(plan: &Plan, column: usize) -> Option<Beside> {
    match column.checked_sub(1) {
        Some(before) => Some(Beside { scene: plan.columns.get(before)?.id, after: true }),
        None => Some(Beside { scene: plan.columns.first()?.id, after: false }),
    }
}

/// Puts a scene in a lane or takes it out.
pub fn toggle(cx: &mut Cx, plan: &Plan, column: usize, lane: usize) {
    let (id, key, on) = (plan.columns[column].id, plan.lanes[lane].key, !plan.holds(column, lane));
    let told = matches!(key, Key::Sheet(s) if cx.book.node(id).pov == Some(s));
    let label = if on { msg!("add to lane") } else { msg!("remove from lane") };
    cx.edit(label, |b| edit::set_lane(b, id, key, on));
    if told && !on {
        cx.say(tr("This scene has no point of view now."));
    }
}
