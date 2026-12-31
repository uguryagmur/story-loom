//! The chart itself: moving around, dragging people, drawing ties.

use super::{
    Act, Look, Selection,
    geometry::{self, Camera, Curve, RADIUS},
    paint::{self, Line, Person},
    presence,
};
use crate::{
    cx::Cx,
    i18n::tr,
    icons,
    views::publish::books::{Shelved, spine},
    widgets,
};
use eframe::egui::*;
use loom_core::{Chart, NodeId, RelationId, SheetId};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

/// Seconds something new stays marked.
const MARKED: f64 = 1.6;

pub(super) enum Drag {
    People {
        grabbed: SheetId,
        from: Pos2,
        start: BTreeMap<SheetId, Pos2>,
        by: Vec2,
        guides: [Option<f32>; 2],
    },
    /// A new tie follows the pointer, held down or until the next click.
    Tie {
        from: SheetId,
        held: bool,
    },
    Frame {
        from: Pos2,
    },
}

pub struct Canvas {
    pub rect: Rect,
    pub(super) camera: Option<Camera>,
    /// Where the camera glides to.
    pub(super) goal: Option<Camera>,
    /// Moved by the author; until then the chart fits itself to the window.
    pub(super) touched: bool,
    pub(super) window: Vec2,
    /// Frames until the bars around the chart have found their size in a new window.
    pub(super) settling: u8,
    /// Where people are drawn: they glide to their place in the book.
    pub(super) shown: BTreeMap<SheetId, Pos2>,
    pub(super) drag: Option<Drag>,
    pub(super) bends: Option<(Arc<Chart>, HashMap<RelationId, f32>)>,
    /// Frames left to bring the selection out from under the side panel.
    pub(super) reveal: u8,
    pub(super) moment: (Option<NodeId>, f64),
    pub(super) menu_on: Option<RelationId>,
}

impl Default for Canvas {
    fn default() -> Self {
        Self {
            rect: Rect::ZERO,
            camera: None,
            goal: None,
            touched: false,
            window: Vec2::ZERO,
            settling: 0,
            shown: BTreeMap::new(),
            drag: None,
            bends: None,
            reveal: 0,
            moment: (None, 0.0),
            menu_on: None,
        }
    }
}

/// The book of the current scene, in the corner of the chart.
fn plate(ui: &Ui, cx: &Cx, canvas: Rect, book: &Shelved) {
    let t = cx.theme;
    let room = (canvas.width() * 0.4).min(300.0);
    let name = widgets::line(ui, widgets::title(&book.name, 14.0, t.text), room);
    let size = vec2(name.size().x + 42.0, 31.0);
    let rect = Rect::from_min_size(canvas.min + vec2(8.0, 8.0), size);
    ui.painter().add(t.shadow(8).as_shape(rect, 10));
    ui.painter().rect(rect, 10, t.raised, Stroke::new(1.0, t.line), StrokeKind::Inside);
    let x = spine(ui, ui.painter(), &t, rect.left() + 8.0, rect.center().y, book);
    widgets::paint_line(ui, x + 8.0, rect.center().y, name);
    let r = ui.interact(rect, ui.scope_id().with("current-book"), Sense::hover());
    r.widget_info(|| WidgetInfo::labeled(Role::Note, true, format!("{} {}", tr("Scene in"), book.name)));
}

fn places(chart: &Chart) -> impl Iterator<Item = Pos2> {
    chart.nodes.iter().map(|n| Pos2::from(n.pos))
}

impl Canvas {
    pub fn camera(&self) -> Camera {
        self.camera.unwrap_or(Camera { pan: Vec2::ZERO, zoom: 1.0 })
    }
    /// Where the author moved the chart, and the window she did it in.
    pub fn place(&self) -> Option<(Camera, Rect)> {
        self.goal.or(self.camera).filter(|_| self.touched).map(|camera| (camera, self.rect))
    }
    pub fn at((camera, rect): (Camera, Rect)) -> Self {
        Self { camera: Some(camera), rect, touched: true, ..Self::default() }
    }
    pub fn middle(&self) -> Pos2 {
        self.camera().to_chart(self.rect, self.rect.center())
    }
    pub fn fit(&mut self, chart: &Chart) {
        self.goal = Some(Camera::fit(places(chart), self.rect.size()));
        self.touched = false;
    }
    pub fn zoom(&mut self, by: f32) {
        self.goal = Some(self.goal.unwrap_or(self.camera()).zoomed(by, self.rect.size() / 2.0));
        self.touched = true;
    }
    pub fn reveal(&mut self) {
        self.reveal = 3;
    }
    pub fn start_tie(&mut self, from: SheetId) {
        self.drag = Some(Drag::Tie { from, held: false });
    }
    /// Escape ends what is going on. Returns whether there was something.
    pub fn cancel(&mut self) -> bool {
        self.drag.take().is_some()
    }

    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, look: &Look, acts: &mut Vec<Act>) {
        let old = std::mem::replace(&mut self.rect, ui.max_rect());
        let steady = self.rect == old;
        if self.rect.left() != old.left() {
            self.list_moved(cx, self.rect.min - old.min);
        }
        ui.set_clip_rect(self.rect.intersect(ui.clip_rect()));
        let back = ui.interact(self.rect, ui.scope_id().with("chart"), Sense::click_and_drag());
        back.widget_info(|| WidgetInfo::labeled(Role::Canvas, true, tr("Chart of relations")));
        self.glide(ui, cx);
        self.move_camera(ui, cx, &back, look.selected, steady);

        let mut people = self.people(ui, cx, look);
        let lines = self.lines(ui, cx, look, &people);
        let line = self.touch_lines(ui, cx, &back, &lines, look, acts);
        let person = self.touch_people(ui, cx, &people, look, acts);
        let handle = self.touch_handle(ui, cx, &people, look, acts);
        self.touch_back(ui, cx, &back, line, acts);
        self.drop_waiting(ui, &back, acts);

        let pointer = ui.input(|i| i.pointer.latest_pos());
        let target = self.tie_target(&people, pointer);
        if let Some(Drag::Frame { from }) = self.drag {
            let frame = Rect::from_two_pos(from, pointer.unwrap_or(from));
            people.iter_mut().for_each(|p| p.selected |= p.shown && frame.contains(p.at));
        }
        self.paint(ui, cx, look, &people, &lines, line, target);
        if let Some(r) = handle {
            let radius = if r.hovered() || r.dragged() { 11.0 } else { 9.5 };
            ui.painter().circle(r.rect.center(), radius, cx.theme.fill, Stroke::new(2.0, cx.theme.bg));
            let (at, font) = (r.rect.center(), FontId::proportional(12.0));
            ui.painter().text(at, Align2::CENTER_CENTER, icons::PLUS, font, cx.theme.on_fill);
        }
        if let Some(book) = look.moment.book() {
            plate(ui, cx, self.rect, book);
        }
        if let Some(hint) = self.hint(cx) {
            banner(ui, cx, self.rect, &hint);
        } else if person.is_none() && line.is_some() && self.drag.is_none() {
            ui.set_cursor_icon(CursorIcon::PointingHand);
        }
    }

    /// The list on the left opens or closes: people stay where they are on the screen, or make
    /// use of the room if the author has not chosen a place herself.
    fn list_moved(&mut self, cx: &Cx, by: Vec2) {
        for camera in [&mut self.camera, &mut self.goal].into_iter().flatten() {
            camera.pan -= by;
        }
        if !self.touched {
            self.goal = Some(Camera::fit(places(&cx.book.chart), self.rect.size()));
        }
    }

    /// Everybody moves a part of the way to their place, and so does the camera.
    fn glide(&mut self, ui: &Ui, cx: &Cx) {
        let window = ui.ctx().content_rect().size();
        if !self.touched && self.window != window {
            self.settling = 3;
        }
        if self.settling > 0 {
            self.settling -= 1;
            self.camera = Some(Camera::fit(places(&cx.book.chart), self.rect.size()));
            self.goal = None;
            ui.ctx().request_repaint();
        }
        self.window = window;
        let part = 1.0 - (-ui.input(|i| i.stable_dt).min(0.05) * 13.0).exp();
        let mut moving = false;
        if let (Some(camera), Some(goal)) = (&mut self.camera, self.goal) {
            *camera = camera.toward(goal, part);
            if *camera == goal {
                self.goal = None;
            }
            moving = true;
        }
        let mut shown = BTreeMap::new();
        for n in cx.book.chart.nodes.iter().filter(|n| cx.book.sheets.contains_key(&n.sheet)) {
            let goal = Pos2::from(n.pos);
            let old = self.shown.get(&n.sheet).copied().unwrap_or(goal);
            let dragged = match &self.drag {
                Some(Drag::People { start, by, .. }) => start.get(&n.sheet).map(|p| *p + *by),
                _ => None,
            };
            let now = match dragged {
                Some(p) => p,
                None if old.distance(goal) < 0.5 => goal,
                None => old.lerp(goal, part),
            };
            moving |= now != old;
            shown.insert(n.sheet, now);
        }
        self.shown = shown;
        if moving {
            ui.ctx().request_repaint();
        }
    }

    fn move_camera(&mut self, ui: &Ui, cx: &Cx, back: &Response, selected: &Selection, steady: bool) {
        let mut camera = self.camera();
        if ui.rect_contains_pointer(self.rect) {
            let (scroll, zoom) = ui.input(|i| (i.smooth_scroll_delta(), i.zoom_delta()));
            camera.pan += scroll;
            if let Some(p) = ui.input(|i| i.pointer.hover_pos()).filter(|_| zoom != 1.0) {
                camera = camera.zoomed(zoom, p - self.rect.min);
            }
        }
        if self.panning(ui, back) {
            camera.pan += back.drag_delta();
            ui.set_cursor_icon(CursorIcon::Grabbing);
        }
        if camera != self.camera() {
            (self.camera, self.goal, self.touched) = (Some(camera), None, true);
        }
        if self.reveal > 0 && steady {
            self.reveal -= 1;
            ui.ctx().request_repaint();
            let at = match selected {
                Selection::People(p) if p.len() == 1 => p.first().and_then(|p| self.shown.get(p)).copied(),
                Selection::Relation(id) => cx
                    .book
                    .chart
                    .relations
                    .iter()
                    .find(|r| r.id == *id)
                    .and_then(|r| Some(self.shown.get(&r.from)?.lerp(*self.shown.get(&r.to)?, 0.5))),
                _ => None,
            };
            if let Some(at) = at.filter(|_| self.goal.is_none()) {
                let room = self.rect.shrink2((self.rect.size() / 4.0).min(vec2(90.0, 70.0)));
                let at = camera.to_screen(self.rect, at);
                let by = room.clamp(at) - at;
                if by.length() > 1.0 {
                    self.goal = Some(Camera { pan: camera.pan + by, ..camera });
                }
            }
        }
    }
    /// The middle button or the space bar moves the chart instead of selecting.
    fn panning(&self, ui: &Ui, back: &Response) -> bool {
        let space = ui.input(|i| i.key_down(Key::Space)) && !ui.ctx().text_edit_focused();
        back.dragged_by(PointerButton::Middle)
            || (space && self.drag.is_none() && back.dragged_by(PointerButton::Primary))
    }

    // --- what is there -----------------------------------------------------------------

    /// How new something is, from 1 to 0.
    fn glow(&self, ui: &Ui, new: bool) -> f32 {
        let past = ui.input(|i| i.time) - self.moment.1;
        if !new || past >= MARKED {
            return 0.0;
        }
        ui.ctx().request_repaint();
        (1.0 - past / MARKED).clamp(0.0, 1.0) as f32
    }

    fn people(&mut self, ui: &Ui, cx: &Cx, look: &Look) -> Vec<Person> {
        let scene = look.moment.scene();
        if self.moment.0 != scene {
            self.moment = (scene, ui.input(|i| i.time));
        }
        let camera = self.camera();
        let person = |n: &loom_core::ChartNode| {
            let (at, sheet) = (self.shown.get(&n.sheet)?, cx.book.sheets.get(&n.sheet)?);
            let state = presence::of(&n.span, look.moment);
            let in_scene = state.here && look.cast.contains(&n.sheet);
            Some(Person {
                id: n.sheet,
                at: camera.to_screen(self.rect, *at),
                radius: RADIUS * camera.zoom,
                alpha: alpha(ui, ui.scope_id().with(("alpha", n.sheet)), state.here, state.ending, look.fade),
                shown: state.here || look.fade,
                glow: self.glow(ui, state.new),
                in_scene,
                selected: matches!(look.selected, Selection::People(p) if p.contains(&n.sheet)),
                name: paint::name_line(ui, &cx.theme, sheet, camera.zoom, in_scene),
            })
        };
        cx.book.chart.nodes.iter().filter_map(person).collect()
    }

    fn lines(&mut self, ui: &Ui, cx: &Cx, look: &Look, people: &[Person]) -> Vec<Line> {
        let chart = &cx.book.chart;
        let moving = matches!(self.drag, Some(Drag::People { .. }));
        if moving || self.bends.as_ref().is_none_or(|b| !Arc::ptr_eq(&b.0, chart)) {
            let at: BTreeMap<_, _> = if moving {
                self.shown.clone()
            } else {
                let on = chart.nodes.iter().filter(|n| self.shown.contains_key(&n.sheet));
                on.map(|n| (n.sheet, Pos2::from(n.pos))).collect()
            };
            self.bends = Some((chart.clone(), geometry::bends(&chart.relations, &at)));
        }
        let Some((_, bends)) = &self.bends else { return vec![] };
        let zoom = self.camera().zoom;
        let on: HashMap<SheetId, &Person> = people.iter().map(|p| (p.id, p)).collect();
        let mut lines: Vec<Line> = vec![];
        for r in chart.relations.iter().filter(|r| !look.hidden.contains(&r.kind)) {
            let (Some(a), Some(b), Some(bend)) = (on.get(&r.from), on.get(&r.to), bends.get(&r.id)) else {
                continue;
            };
            // The bend is the same whichever way the relation goes.
            let (from, to) = if r.from < r.to { (a.at, b.at) } else { (b.at, a.at) };
            let curve = Curve::new(from, to, bend * zoom);
            let curve = if r.from < r.to { curve } else { curve.reversed() };
            let state = presence::of(&r.span, look.moment);
            let shown = state.here || look.fade;
            let own = alpha(ui, ui.scope_id().with(("alpha", r.id)), state.here, state.ending, look.fade);
            let points = curve.between((RADIUS + 7.0) * zoom);
            lines.push(Line {
                id: r.id,
                kind: r.kind,
                label: paint::label(ui, &cx.theme, r, &points, zoom),
                points,
                alpha: own.min(a.alpha).min(b.alpha),
                shown: shown && a.shown && b.shown,
                glow: self.glow(ui, state.new),
                selected: *look.selected == Selection::Relation(r.id),
                chip: Rect::NOTHING,
            });
        }
        if zoom > 0.42 {
            let rects: Vec<Rect> = people.iter().map(Person::rect).collect();
            let wanted: Vec<_> =
                lines.iter().map(|l| (&l.points[..], paint::chip_size(l.label.as_deref(), zoom))).collect();
            let places = geometry::place_labels(&wanted, &rects);
            for (l, at) in lines.iter_mut().zip(places).filter(|(l, _)| !l.points.is_empty()) {
                l.chip = Rect::from_center_size(at, paint::chip_size(l.label.as_deref(), zoom));
            }
        }
        lines
    }

    // --- painting ----------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn paint(
        &self,
        ui: &Ui,
        cx: &mut Cx,
        look: &Look,
        people: &[Person],
        lines: &[Line],
        line: Option<RelationId>,
        target: Option<SheetId>,
    ) {
        let (t, painter, zoom) = (cx.theme, ui.painter(), self.camera().zoom);
        let seen = |r: Rect| r.expand(30.0).intersects(self.rect);
        if let Some(Drag::People { guides, .. }) = &self.drag {
            let edge = Stroke::new(1.0, t.accent.gamma_multiply(0.6));
            let at = |v: f32| self.camera().to_screen(self.rect, pos2(v, v));
            guides[0].inspect(|x| _ = painter.vline(at(*x).x, self.rect.y_range(), edge));
            guides[1].inspect(|y| _ = painter.hline(self.rect.x_range(), at(*y).y, edge));
        }
        let visible = |l: &&Line| l.alpha > 0.01 && seen(Rect::from_points(&l.points));
        for l in lines.iter().filter(visible) {
            paint::line(painter, &t, l, zoom, line == Some(l.id));
        }
        if let Some((from, to, kind)) = look.draft {
            let at = |id| people.iter().find(|p| p.id == id).map(|p| p.at);
            if let (Some(a), Some(b)) = (at(from), at(to)) {
                let tied =
                    |r: &&loom_core::Relation| (r.from, r.to) == (from, to) || (r.to, r.from) == (from, to);
                let lane = cx.book.chart.relations.iter().filter(tied).count() as f32 * 30.0;
                let curve = Curve::new(a, b, lane * zoom).between((RADIUS + 7.0) * zoom);
                super::kinds::paint(
                    painter,
                    &curve,
                    kind,
                    super::kinds::color(&t, kind),
                    zoom.clamp(0.8, 1.4),
                );
            }
        }
        for l in lines.iter().filter(visible) {
            paint::chip(painter, &t, l, zoom, line == Some(l.id));
        }
        for p in people.iter().filter(|p| p.alpha > 0.01 && seen(p.rect())) {
            paint::person(painter, cx, p, target == Some(p.id));
        }
        let pointer = ui.input(|i| i.pointer.latest_pos());
        match (&self.drag, pointer) {
            (Some(Drag::Tie { from, .. }), Some(pointer)) => {
                let Some(from) = people.iter().find(|p| p.id == *from) else { return };
                let end = people.iter().find(|p| Some(p.id) == target).map_or(pointer, |p| p.at);
                let way = (end - from.at).normalized();
                let start = from.at + way * (from.radius + 6.0);
                let end = if target.is_some() { end - way * (from.radius + 10.0) } else { end };
                painter.line_segment([start, end], Stroke::new(2.0, t.accent));
                painter.circle_filled(end, 4.0, t.accent);
            }
            (Some(Drag::Frame { from }), Some(pointer)) => {
                let frame = Rect::from_two_pos(*from, pointer);
                let fill = t.accent.gamma_multiply(0.10);
                painter.rect(frame, 4.0, fill, Stroke::new(1.0, t.accent), StrokeKind::Inside);
            }
            _ => {}
        }
    }
}

/// Fades people and lines in and out as the story goes on.
fn alpha(ui: &Ui, id: Id, here: bool, ending: bool, fade: bool) -> f32 {
    let goal = match (here, ending) {
        (true, false) => 1.0,
        (true, true) => 0.5,
        (false, _) if fade => 0.14,
        (false, _) => 0.0,
    };
    ui.ctx().animate_value_with_time(id, goal, 0.45)
}

fn banner(ui: &Ui, cx: &Cx, canvas: Rect, text: &str) {
    let t = cx.theme;
    let line = widgets::line(ui, widgets::text(text, 13.0, 500.0, t.raised), canvas.width() - 60.0);
    let at = canvas.center_top() + vec2(0.0, 30.0);
    ui.painter().rect_filled(Rect::from_center_size(at, line.size() + vec2(28.0, 16.0)), 10.0, t.text);
    ui.painter().galley(at - line.size() / 2.0, line, t.raised);
}
