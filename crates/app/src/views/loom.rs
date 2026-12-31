//! The whole series on one screen: all books from start to end on one line, and below it
//! layers with the plots, people, places and notes that run through them.
//!
//! `axis` says where a scene is, `layer` what a layer is, `focus` what stands out. This file
//! puts the layers below each other and handles the mouse for all of them.

mod axis;
mod card;
mod focus;
pub mod layer;
mod layers;
pub use layers::color_of;
mod menu;
mod overview;
mod panel;
mod toolbar;

use crate::{
    cx::{Command, Cx},
    filter_bar,
    i18n::tr,
    icons,
    theme::Theme,
    widgets,
};
use axis::{Axis, Camera, Edges};
use eframe::egui::{self, *};
use focus::Focus;
use layer::{Detail, Layer, Pull, Stage, Target};
use loom_core::{Filter, NodeId, NodeKind, moment::Order, story::Story};
use std::{collections::BTreeSet, rc::Rc};

/// Height of the strip with the name of a layer.
const STRIP: f32 = 30.0;
/// Space below a layer.
const SPACE: f32 = 14.0;

type StoryKey = (u64, Order, BTreeSet<NodeId>);
type FocusKey = (u64, Order, BTreeSet<NodeId>, Filter, Option<Target>);

struct Row {
    layer: Box<dyn Layer>,
    /// The story it was prepared for.
    ready: Option<Rc<Story>>,
}

pub struct LoomView {
    /// The open project, to start afresh with another one.
    book: String,
    rows: Vec<Row>,
    /// Books of the series that are switched off.
    hidden: BTreeSet<NodeId>,
    filter: Filter,
    selected: Option<Target>,

    story: Option<(StoryKey, Rc<Story>)>,
    edges: Option<(Rc<Story>, bool, Edges)>,
    focus: Option<(FocusKey, Focus)>,
    camera: Camera,
    /// The axis and the places of the layers as they were drawn last.
    axis: Option<Axis>,
    drawn: Option<(Theme, Rect, Places)>,
    /// How far the layers are scrolled down.
    down: f32,
    placed: bool,
    drag: Option<Drag>,
    /// Where the context menu was opened.
    menu: Option<(usize, Option<Target>, Pos2)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Drag {
    Pan,
    /// The layer with this index has taken it.
    Layer(usize),
}

impl Default for LoomView {
    fn default() -> Self {
        Self {
            book: String::new(),
            rows: layers::all().into_iter().map(|layer| Row { layer, ready: None }).collect(),
            hidden: BTreeSet::new(),
            filter: Filter::default(),
            selected: None,
            story: None,
            edges: None,
            focus: None,
            camera: Camera::default(),
            axis: None,
            drawn: None,
            down: 0.0,
            placed: false,
            drag: None,
            menu: None,
        }
    }
}

/// The parts of the canvas in this frame.
struct Places {
    /// Column of names on the left.
    head: Rangef,
    /// Everything right of it.
    axis: Rangef,
    /// Index of each visible layer with the top of its strip.
    tops: Vec<(usize, f32)>,
    /// Where the scrolled layers begin and end.
    low: Rangef,
    /// Height of all scrolled layers.
    long: f32,
}

impl LoomView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.book != cx.book.uid {
            *self = Self { book: cx.book.uid.clone(), ..Self::default() };
        }
        let t = cx.theme;
        if cx.book.story_order().is_empty() {
            let body = tr(
                "All your books from the first scene to the last, with everything that runs through them.",
            );
            let action = Some((icons::PLUS, tr("Add a scene")));
            if widgets::empty(ui, &t, icons::SPOOL, tr("Your whole story on one loom"), body, action) {
                cx.add(None, NodeKind::Scene);
            }
            return;
        }
        let before = *cx.revision;
        let bar = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(12, 7));
        Panel::top("loom-tools").resizable(false).frame(bar).show(ui, |ui| {
            self.toolbar(ui, cx);
            filter_bar::ui(ui, cx, &mut self.filter);
        });
        let story = self.story(cx);
        let bar = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(12, 8));
        Panel::bottom("loom-overview")
            .resizable(false)
            .frame(bar)
            .show(ui, |ui| self.overview(ui, cx, &story));
        let was = self.selected.is_some();
        let mut open = was;
        let side = widgets::side(&t, Panel::right("loom-panel"), 300.0);
        side.show_collapsible(ui, &mut open, |ui| self.panel(ui, cx, &story));
        if was && !open {
            self.selected = None; // closed by its edge
        }
        CentralPanel::no_frame().show(ui, |ui| self.canvas(ui, cx));
        if *cx.revision != before {
            ui.ctx().request_repaint();
        }
    }

    // --- what is shown ---------------------------------------------------------------------

    fn story(&mut self, cx: &mut Cx) -> Rc<Story> {
        self.hidden.retain(|v| cx.book.volumes().contains(v));
        let key = (*cx.revision, cx.nav.playhead.order, self.hidden.clone());
        if let Some((k, story)) = &self.story
            && *k == key
        {
            return story.clone();
        }
        let story = Rc::new(Story::new(cx.book, key.1, cx.counts, |v| !key.2.contains(&v)));
        self.story = Some((key, story.clone()));
        story
    }

    fn edges(&mut self, story: &Rc<Story>, by_length: bool) -> Edges {
        if let Some((s, by, edges)) = &self.edges
            && Rc::ptr_eq(s, story)
            && *by == by_length
        {
            return edges.clone();
        }
        let edges = axis::edges(story, by_length);
        self.edges = Some((story.clone(), by_length, edges.clone()));
        edges
    }

    fn focus(&mut self, ctx: &Context, cx: &Cx, story: &Story) -> Focus {
        let key =
            (*cx.revision, cx.nav.playhead.order, self.hidden.clone(), self.filter.clone(), self.selected);
        if self.focus.as_ref().is_none_or(|f| f.0 != key) {
            let passes = (!self.filter.is_empty()).then(|| filter_bar::matching(ctx, cx, &self.filter));
            self.focus = Some((key, Focus::new(cx.book, story, passes.as_deref(), self.selected)));
        }
        let mut focus = self.focus.as_ref().map(|f| f.1.clone()).unwrap_or_default();
        focus.strength = ctx.animate_bool_with_time(Id::unique("loom-dim"), !focus.is_everything(), 0.16);
        focus
    }

    /// Something deleted, or in a book that is switched off, cannot stay selected.
    fn forget_deleted(&mut self, cx: &Cx, story: &Story) {
        let there = |target: &Target| match *target {
            Target::Node(id) => {
                story.position(id).is_some()
                    || [&story.books, &story.parts, &story.chapters].into_iter().flatten().any(|s| s.id == id)
            }
            Target::Thread(id) => story.thread(id).is_some(),
            Target::Note(id) => cx.book.notes.contains_key(&id),
            Target::Link(id) => cx.book.links.iter().any(|l| l.id == id),
            Target::Crossing(..) => false,
        };
        self.selected = self.selected.filter(there);
    }

    /// Selects something here and, if it is part of the manuscript, in all other views.
    fn select(&mut self, cx: &mut Cx, target: Option<Target>) {
        self.selected = target;
        if let Some(Target::Node(id)) = target {
            cx.nav.node = Some(id);
        }
    }

    fn shows(cx: &Cx, layer: &dyn Layer) -> bool {
        !cx.prefs.loom.hidden.contains(layer.about().id)
    }

    // --- the canvas ------------------------------------------------------------------------

    fn canvas(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let (t, all) = (cx.theme, ui.available_rect_before_wrap());
        let story = self.story(cx);
        self.forget_deleted(cx, &story);
        for row in &mut self.rows {
            if row.ready.as_ref().is_none_or(|s| !Rc::ptr_eq(s, &story)) {
                row.layer.prepare(&story, cx);
                row.ready = Some(story.clone());
            }
        }
        let canvas = ui.interact(all, ui.make_persistent_id("canvas"), Sense::click_and_drag());
        canvas.widget_info(|| WidgetInfo::labeled(Role::Canvas, true, tr("Loom")));
        ui.painter().rect_filled(all, 0.0, t.bg);
        if story.scenes.is_empty() {
            let at = all.center();
            let font = FontId::proportional(14.0);
            ui.painter().text(at, Align2::CENTER_CENTER, tr("Switch on a book to see it."), font, t.muted);
            return;
        }

        let side = if all.width() < 640.0 { 124.0 } else { 184.0 };
        let area = Rangef::new(all.left() + side, all.right());
        let edges = self.edges(&story, cx.prefs.loom.by_length);
        let moving = self.camera.step(ui.input(|i| i.stable_dt));
        self.look(ui, cx, &canvas, &Axis::new(edges.clone(), area, (self.camera.scale, self.camera.offset)));
        let axis = Axis::new(edges, area, (self.camera.scale, self.camera.offset));
        (self.camera.scale, self.camera.offset) = (axis.scale, axis.offset);
        let layout = self.layout(cx, all, area);
        let focus = self.focus(ui.ctx(), cx, &story);

        let mut frame = FrameData {
            t,
            all,
            story: &story,
            axis: &axis,
            focus: &focus,
            layout: &layout,
            hovered: None,
            selected: self.selected,
        };
        let pointer = canvas.hover_pos().filter(|_| self.drag.is_none());
        let under = |p: Pos2, frame: &FrameData, rows: &[Row]| {
            let layer = frame.layer_at(p, rows)?;
            Some((layer, rows[layer].layer.hit(cx, &frame.stage(layer, rows)?, p)))
        };
        let over = pointer.and_then(|p| under(p, &frame, &self.rows));
        frame.hovered = over.and_then(|o| o.1);

        self.paint(ui, cx, &frame, pointer);
        for i in 0..self.rows.len() {
            if let Some(target) = self.rows[i].layer.picked() {
                self.select(cx, Some(target).filter(|t| Some(*t) != self.selected));
            }
        }
        self.pointer(ui, cx, &canvas, &frame, over);
        self.keys(ui, cx, &canvas, &axis, &story);
        self.context_menu(cx, &canvas, &frame, over);
        if let Some(target) = frame.hovered.filter(|_| !Popup::is_any_open(ui.ctx())) {
            canvas.clone().on_hover_cursor(CursorIcon::PointingHand);
            canvas.on_hover_ui_at_pointer(|ui| card::show(ui, cx, &story, target));
        }
        self.drawn = Some((t, all, layout));
        self.axis = Some(axis);
        if moving {
            ui.ctx().request_repaint();
        }
    }

    fn layout(&mut self, cx: &Cx, all: Rect, axis: Rangef) -> Places {
        let shown = |r: &(usize, &Row)| r.0 == 0 || Self::shows(cx, &*r.1.layer);
        let mut y = all.top() + 8.0;
        let mut tops = vec![];
        let mut low = all.y_range();
        let mut from = 0.0;
        for (i, row) in self.rows.iter().enumerate().filter(shown) {
            // The books need no strip: they are the ruler for everything below.
            let strip = if i == 0 { 0.0 } else { STRIP };
            tops.push((i, y));
            y += strip + row.layer.height().max(if i == 0 { 0.0 } else { 26.0 }) + SPACE;
            if i == 0 {
                low.min = y - SPACE / 2.0;
                from = y;
            }
        }
        let long = y - from;
        self.down = self.down.clamp(0.0, (long - low.span() + SPACE).max(0.0));
        tops.iter_mut().filter(|t| t.0 > 0).for_each(|t| t.1 -= self.down);
        Places { head: Rangef::new(all.left(), axis.min), axis, tops, low, long }
    }

    fn paint(&mut self, ui: &mut Ui, cx: &mut Cx, frame: &FrameData, pointer: Option<Pos2>) {
        let (t, layout, axis) = (&frame.t, frame.layout, frame.axis);
        let canvas = frame.all.with_min_x(layout.axis.min);
        let ruler = ui.painter().with_clip_rect(canvas);
        // Where one book ends and the next begins, through all layers.
        for book in frame.story.books.iter().skip(1) {
            let line = Stroke::new(1.0, t.line);
            ruler.vline(axis.x(book.scenes.start), layout.low, line);
        }
        let near = pointer.filter(|p| canvas.contains(*p)).and_then(|p| axis.at(p.x));
        if let Some(scene) = near {
            let mut cell = axis.cells(&(scene..scene + 1));
            if cell.span() < 2.0 {
                cell = Rangef::point(cell.center()).expand(1.0);
            }
            let band = Rect::from_x_y_ranges(cell, layout.low);
            ruler.rect_filled(band, 0.0, t.accent.gamma_multiply(0.12));
        }
        let now = cx.nav.playhead.at.and_then(|at| cx.nav.playhead.order.scenes(cx.book).get(at).copied());
        for (i, top) in layout.tops.clone() {
            let Some(stage) = frame.stage(i, &self.rows) else { continue };
            let about = self.rows[i].layer.about();
            if i > 0 {
                let strip = Rect::from_x_y_ranges(frame.all.x_range(), top..=top + STRIP);
                self.strip(ui, cx, i, &about, strip.shrink2(vec2(12.0, 0.0)), layout.low);
            }
            let row = &mut self.rows[i];
            if row.layer.height() > 0.0 {
                row.layer.paint(&ui.painter().with_clip_rect(stage.clip), cx, &stage);
                let head = UiBuilder::new().id_salt((about.id, "head")).max_rect(stage.head);
                ui.scope_builder(head, |ui| {
                    ui.set_clip_rect(stage.clip.with_min_x(stage.head.left()).with_max_x(stage.head.right()));
                    row.layer.head(ui, cx, &stage);
                });
            } else {
                let at = pos2(stage.body.left() + 14.0, stage.body.top() + 12.0);
                let font = FontId::proportional(13.0);
                let p = ui.painter().with_clip_rect(stage.clip);
                p.text(at, Align2::LEFT_CENTER, row.layer.empty(), font, t.muted);
            }
        }
        if let Some(at) = now.and_then(|id| frame.story.position(id)) {
            ruler.vline(axis.middle(at), canvas.y_range(), Stroke::new(1.5, t.accent));
        }
        ui.painter().vline(layout.axis.min, layout.low, Stroke::new(1.0, t.line));
        self.scroll_bar(ui, frame);
    }

    /// The line above a layer: its name, and its options on the right.
    fn strip(&mut self, ui: &mut Ui, cx: &mut Cx, i: usize, about: &layer::About, rect: Rect, clip: Rangef) {
        let t = cx.theme;
        let builder = UiBuilder::new().id_salt((about.id, "strip")).max_rect(rect);
        ui.scope_builder(builder.layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.set_clip_rect(ui.clip_rect().intersect(rect.with_min_y(clip.min).with_max_y(clip.max)));
            ui.label(widgets::text(about.icon, 14.0, 500.0, t.accent));
            ui.label(widgets::text(about.name, 13.0, 650.0, t.text));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| self.rows[i].layer.tools(ui, cx));
        });
    }

    fn scroll_bar(&mut self, ui: &Ui, frame: &FrameData) {
        let (view, long) = (frame.layout.low, frame.layout.long + SPACE);
        if long <= view.span() + 0.5 {
            return;
        }
        let track = view.span() - 8.0;
        let size = (track * view.span() / long).max(28.0);
        let travel = (track - size) / (long - view.span());
        let top = view.min + 4.0 + self.down * travel;
        let rect = Rect::from_x_y_ranges(frame.all.right() - 9.0..=frame.all.right() - 3.0, top..=top + size);
        let r = ui.interact(rect.expand(3.0), ui.scope_id().with("scroll"), Sense::drag());
        if r.dragged() && travel > 0.0 {
            self.down += r.drag_delta().y / travel;
        }
        let t = &frame.t;
        let color = if r.hovered() || r.dragged() { t.muted } else { t.faint.gamma_multiply(0.55) };
        ui.painter().rect_filled(rect, 3.0, color);
    }

    // --- mouse and keys --------------------------------------------------------------------

    /// Wheel and trackpad: two fingers move, pinching or Cmd with the wheel zooms.
    fn look(&mut self, ui: &Ui, cx: &Cx, canvas: &Response, axis: &Axis) {
        if !self.placed {
            self.placed = true;
            self.camera.jump_to(axis.all());
            return;
        }
        if !canvas.contains_pointer() || cx.nav.focus {
            return;
        }
        let (scroll, zoom) = ui.input(|i| (i.smooth_scroll_delta(), i.zoom_delta()));
        if zoom != 1.0
            && let Some(p) = ui.input(|i| i.pointer.hover_pos())
        {
            self.camera.jump_to(axis.zoomed(zoom, p.x.max(axis.area.min)));
        } else if scroll != Vec2::ZERO {
            if scroll.x != 0.0 {
                self.camera.jump_to((self.camera.scale, self.camera.offset - scroll.x));
            }
            self.down -= scroll.y;
        }
    }

    /// For the buttons and keys: zooms around the selected scene or the middle.
    fn zoom(&mut self, factor: f32) {
        let Some(axis) = &self.axis else { return };
        let story = self.story.as_ref().map(|s| &s.1);
        let scene = match self.selected {
            Some(Target::Node(id)) => story.and_then(|s| s.position(id)),
            _ => None,
        };
        let axis = axis.moved(self.camera.ahead());
        let on_screen = |x: &f32| axis.area.contains(*x);
        let around = scene.map(|s| axis.middle(s)).filter(on_screen).unwrap_or(axis.area.center());
        self.camera.glide_to(axis.zoomed(factor, around));
    }
    fn show_all(&mut self) {
        if let Some(axis) = &self.axis {
            self.camera.glide_to(axis.all());
        }
    }
    /// Fills the window with a book, part or chapter, or with the scenes of a note.
    fn close_up(&mut self, cx: &Cx, target: Target) {
        let (Some(axis), Some((_, story))) = (&self.axis, &self.story) else { return };
        let range = match target {
            Target::Node(id) => {
                let lists = [&story.books, &story.parts, &story.chapters];
                let mut mine = lists.into_iter().flatten().filter(|s| s.id == id).map(|s| s.scenes.clone());
                let first = mine.next().or(story.position(id).map(|i| i..i + 1));
                first.map(|f| f.start..mine.next_back().map_or(f.end, |l| l.end))
            }
            Target::Note(id) => cx.book.notes.get(&id).and_then(|n| story.covered(&n.span)),
            _ => None,
        };
        if let Some(range) = range {
            self.camera.glide_to(axis.close_up(&range));
        }
    }

    fn pointer(
        &mut self,
        ui: &Ui,
        cx: &mut Cx,
        canvas: &Response,
        frame: &FrameData,
        over: Option<(usize, Option<Target>)>,
    ) {
        let at = ui.input(|i| i.pointer.interact_pos()).unwrap_or_default();
        if canvas.drag_started() {
            let from = ui.input(|i| i.pointer.press_origin()).unwrap_or(at);
            let layer =
                frame.layer_at(from, &self.rows).filter(|_| canvas.drag_started_by(PointerButton::Primary));
            let taken = layer.filter(|i| {
                let stage = frame.stage(*i, &self.rows);
                stage.is_some_and(|stage| self.rows[*i].layer.grab(cx, &stage, from))
            });
            self.drag = Some(taken.map_or(Drag::Pan, Drag::Layer));
        }
        match self.drag {
            Some(Drag::Pan) if canvas.dragged() => {
                let delta = canvas.drag_delta();
                self.camera.jump_to((self.camera.scale, self.camera.offset - delta.x));
                self.down -= delta.y;
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            }
            Some(Drag::Layer(i)) => {
                let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, egui::Key::Escape));
                let pull = match (escape, canvas.dragged()) {
                    (true, _) => Pull::Cancelled,
                    (_, true) => Pull::Going,
                    _ => Pull::Dropped,
                };
                if let Some(stage) = frame.stage(i, &self.rows) {
                    self.rows[i].layer.pull(cx, &stage, at, pull);
                }
                if pull != Pull::Going {
                    self.drag = None;
                    ui.ctx().stop_dragging();
                }
            }
            _ => {}
        }
        if !canvas.dragged() {
            self.drag = None;
        }

        let target = over.and_then(|o| o.1);
        if canvas.double_clicked() {
            match target {
                Some(Target::Node(id)) if frame.story.position(id).is_some() => {
                    cx.commands.push(Command::Write(id));
                }
                Some(target) => self.close_up(cx, target),
                None => {}
            }
        } else if canvas.clicked() {
            canvas.request_focus();
            let done = over.is_some_and(|(i, target)| {
                let (Some(target), Some(stage)) = (target, frame.stage(i, &self.rows)) else { return false };
                self.rows[i].layer.click(cx, &stage, target)
            });
            if !done {
                // A second click on a thread lets go of it.
                let again = matches!(target, Some(Target::Thread(_))) && target == self.selected;
                self.select(cx, target.filter(|_| !again));
            }
        }
    }

    fn keys(&mut self, ui: &Ui, cx: &mut Cx, canvas: &Response, axis: &Axis, story: &Story) {
        let mine = canvas.has_focus() || ui.memory(|m| m.focused().is_none());
        if !mine || ui.memory(|m| m.top_modal_layer().is_some()) || Popup::is_any_open(ui.ctx()) {
            return;
        }
        if canvas.has_focus() {
            let arrows = EventFilter { horizontal_arrows: true, ..Default::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(canvas.id, arrows));
        }
        let pressed = |k| ui.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        if pressed(egui::Key::Escape) {
            self.selected = None;
        }
        if pressed(egui::Key::Plus) || pressed(egui::Key::Equals) {
            self.zoom(1.6);
        }
        if pressed(egui::Key::Minus) {
            self.zoom(1.0 / 1.6);
        }
        if pressed(egui::Key::Num0) {
            self.show_all();
        }
        let Some(Target::Node(id)) = self.selected else { return };
        let Some(at) = story.position(id) else { return };
        for (key, to) in [(egui::Key::ArrowLeft, at.saturating_sub(1)), (egui::Key::ArrowRight, at + 1)] {
            if pressed(key)
                && let Some(s) = story.scenes.get(to)
            {
                self.select(cx, Some(Target::Node(s.id)));
                self.camera.glide_to((self.camera.ahead().0, axis.reveal(to)));
            }
        }
        if pressed(egui::Key::Enter) {
            cx.commands.push(Command::Write(id));
        }
    }

    /// Where something was drawn in the last frame. For popups and tests.
    pub fn find(&self, target: Target) -> Option<Rect> {
        let (Some((t, all, layout)), Some(axis), Some((_, story))) = (&self.drawn, &self.axis, &self.story)
        else {
            return None;
        };
        let focus = Focus::default();
        let (hovered, selected) = (None, None);
        let frame = FrameData { t: *t, all: *all, story, axis, focus: &focus, layout, hovered, selected };
        let mut rows = self.rows.iter().enumerate();
        rows.find_map(|(i, r)| r.layer.place(&frame.stage(i, &self.rows)?, target))
    }
}

/// Everything about this frame that the layers share.
struct FrameData<'a> {
    t: Theme,
    all: Rect,
    story: &'a Story,
    axis: &'a Axis,
    focus: &'a Focus,
    layout: &'a Places,
    hovered: Option<Target>,
    selected: Option<Target>,
}

impl FrameData<'_> {
    /// The room of a layer, or `None` if it is switched off or out of sight.
    fn stage(&self, layer: usize, rows: &[Row]) -> Option<Stage<'_>> {
        let top = self.layout.tops.iter().find(|t| t.0 == layer)?.1;
        let strip = if layer == 0 { 0.0 } else { STRIP };
        let height = rows[layer].layer.height().max(if layer == 0 { 0.0 } else { 26.0 });
        let y = Rangef::new(top + strip, top + strip + height);
        let view = if layer == 0 { y } else { self.layout.low };
        let clip = Rect::from_x_y_ranges(self.layout.axis, y.min.max(view.min)..=y.max.min(view.max));
        if clip.height() <= 0.0 && top + STRIP < view.min || top > view.max {
            return None;
        }
        Some(Stage {
            t: self.t,
            story: self.story,
            axis: self.axis,
            focus: self.focus,
            body: Rect::from_x_y_ranges(self.layout.axis, y),
            head: Rect::from_x_y_ranges(self.layout.head, y),
            clip,
            shown: self.axis.shown(),
            detail: match self.axis.scale {
                s if s < 6.0 => Detail::Far,
                s if s < 88.0 => Detail::Scenes,
                _ => Detail::Titles,
            },
            hovered: self.hovered,
            selected: self.selected,
        })
    }
    /// The layer whose body is under a point.
    fn layer_at(&self, at: Pos2, rows: &[Row]) -> Option<usize> {
        let mut layers = self.layout.tops.iter().map(|t| t.0);
        layers.find(|i| self.stage(*i, rows).is_some_and(|s| s.clip.contains(at)))
    }
}
