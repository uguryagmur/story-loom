//! The whole series on one screen: all books from start to end on one line, and below it
//! layers with the plots, people, places and notes that run through them.
//!
//! `axis` says where a scene is, `layer` what a layer is, `focus` what stands out. This file
//! puts the layers below each other and draws them; `menu` has the mouse and the keys,
//! `overview` the ways to move along the line.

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
    cx::Cx,
    filter_bar,
    i18n::tr,
    icons,
    theme::Theme,
    tree::{self, Titled},
    widgets,
};
use axis::{Axis, Camera, Edges};
use eframe::egui::{accesskit::Action, *};
use focus::Focus;
use layer::{Detail, Layer, Stage, Target};
use loom_core::{Filter, NodeId, NodeKind, moment::Order, story::Story};
use panel::facts::Facts;
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    rc::Rc,
};

/// Height of the strip with the name of a layer.
const STRIP: f32 = 30.0;
/// Space below a layer.
const SPACE: f32 = 14.0;
/// Room below the last layer, for the signs that lie over it.
const FOOT: f32 = 40.0;
/// Seconds a layer takes to fold or to change its height.
const FOLD: f32 = 0.18;

type StoryKey = (u64, Order, BTreeSet<NodeId>);
type FocusKey = (u64, Order, BTreeSet<NodeId>, Filter, Option<Target>);
/// The names of everything in the manuscript.
type Names = Rc<HashMap<NodeId, Titled>>;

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
    /// What the side panel is about. It stays while the panel slides away.
    about: Option<Target>,
    /// The panel waits until then, so that the second half of a double-click finds its scene.
    opens: f64,
    /// The node that was selected for all views when this one last looked.
    seen: Option<NodeId>,
    /// The selection came from another view and has to be brought on screen.
    reveal: bool,

    story: Option<(StoryKey, Rc<Story>)>,
    names: Option<(u64, Names)>,
    facts: Option<(Rc<Story>, Target, Rc<Facts>)>,
    edges: Option<(Rc<Story>, f32, Edges)>,
    focus: Option<(FocusKey, Focus)>,
    camera: Camera,
    /// The axis and the places of the layers as they were drawn last.
    axis: Option<Axis>,
    drawn: Option<(Theme, Rect, Places)>,
    skyline: Option<overview::Skyline>,
    grip: Option<overview::Grip>,
    /// How far the layers are scrolled down.
    down: f32,
    /// A layer that was just switched on and should be seen.
    unfold: Option<usize>,
    placed: bool,
    drag: Option<Drag>,
    /// Where the context menu was opened.
    menu: Option<menu::Spot>,
    /// Something was typed in or a menu was open in the last frame: Escape is for that.
    busy: bool,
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
            about: None,
            opens: 0.0,
            seen: None,
            reveal: false,
            story: None,
            names: None,
            facts: None,
            edges: None,
            focus: None,
            camera: Camera::default(),
            axis: None,
            drawn: None,
            skyline: None,
            grip: None,
            down: 0.0,
            unfold: None,
            placed: false,
            drag: None,
            menu: None,
            busy: false,
        }
    }
}

/// The place of a layer in this frame.
#[derive(Clone, Copy)]
struct Place {
    layer: usize,
    /// The top of its strip.
    top: f32,
    /// Its visible height, less than its own while it folds.
    tall: f32,
}

/// The parts of the canvas in this frame.
struct Places {
    /// Column of names on the left.
    head: Rangef,
    /// Everything right of it.
    axis: Rangef,
    rows: Vec<Place>,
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
        self.follow(cx);
        let bar = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(12, 7));
        Panel::top("loom-tools").resizable(false).frame(bar).show(ui, |ui| {
            self.toolbar(ui, cx);
            filter_bar::ui(ui, cx, &mut self.filter);
        });
        let story = self.story(cx);
        let bar = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(12, 8));
        let height = if ui.available_height() < 480.0 { 38.0 } else { 46.0 };
        let strip = Panel::bottom("loom-overview")
            .resizable(false)
            .frame(bar)
            .show(ui, |ui| ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover()).0);
        self.side(ui, cx, &story);
        CentralPanel::no_frame().show(ui, |ui| self.canvas(ui, cx));
        // Drawn last, because it shows what the canvas has just worked out.
        let story = self.story(cx);
        self.overview(ui, cx, &story, strip.inner);
        self.busy = Popup::is_any_open(ui.ctx()) || ui.ctx().text_edit_focused();
        if *cx.revision != before {
            ui.ctx().request_repaint();
        }
    }

    /// The panel on the right with everything about what is selected.
    fn side(&mut self, ui: &mut Ui, cx: &mut Cx, story: &Rc<Story>) {
        let wait = self.opens - ui.input(|i| i.time);
        let was = self.selected.is_some() && wait <= 0.0;
        if self.selected.is_some() && wait > 0.0 {
            ui.ctx().request_repaint_after_secs(wait as f32);
        }
        self.about = self.selected.or(self.about);
        let width = if ui.available_width() < 900.0 { 276.0 } else { 312.0 };
        let mut open = was;
        let side = widgets::side(&cx.theme, Panel::right("loom-panel"), width).drag_to_open(false);
        side.show_collapsible(ui, &mut open, |ui| self.panel(ui, cx, story));
        if was && !open {
            self.selected = None; // closed by its edge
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

    fn names(&mut self, cx: &Cx) -> Names {
        match &self.names {
            Some((revision, names)) if revision == cx.revision => names.clone(),
            _ => {
                let names = Rc::new(tree::titles(cx.book));
                self.names = Some((*cx.revision, names.clone()));
                names
            }
        }
    }

    /// `by_length` goes from 0 to 1 while the scenes glide to their new width.
    fn edges(&mut self, story: &Rc<Story>, by_length: f32) -> Edges {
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
            self.seen = cx.nav.node;
        }
    }

    /// Takes over what was selected in another view since the loom was last on screen.
    fn follow(&mut self, cx: &Cx) {
        let node = cx.nav.node;
        if std::mem::replace(&mut self.seen, node) == node || !self.placed {
            return;
        }
        if let Some(id) = node.filter(|id| cx.book.is_live(*id)) {
            self.hidden.remove(&cx.book.volume_of(id));
            self.selected = Some(Target::Node(id));
            self.reveal = true;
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
            self.all_books_off(ui, &t, all);
            return;
        }

        let side = if all.width() < 640.0 { 124.0 } else { 184.0 };
        let area = Rangef::new(all.left() + side, all.right());
        let by_length = cx.prefs.loom.by_length;
        let by_length = ui.ctx().animate_bool_with_time(Id::unique("loom-by-length"), by_length, 0.25);
        let edges = self.edges(&story, by_length);
        self.keep_in_sight(cx, &story, &Axis::new(edges.clone(), area, self.camera.ahead()));
        let moving = self.camera.step(ui.input(|i| i.stable_dt));
        self.look(ui, cx, &canvas, &Axis::new(edges.clone(), area, (self.camera.scale, self.camera.offset)));
        let axis = Axis::new(edges, area, (self.camera.scale, self.camera.offset));
        (self.camera.scale, self.camera.offset) = (axis.scale, axis.offset);
        let layout = self.layout(ui.ctx(), cx, all, area);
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
        self.name_things(ui, cx, &canvas, &frame);
        self.pointer(ui, cx, &canvas, &frame, over);
        self.keys(ui, cx, &canvas, &axis, &story);
        self.context_menu(cx, &canvas, &frame, over);
        if let Some(target) = frame.hovered.filter(|_| !Popup::is_any_open(ui.ctx())) {
            canvas.clone().on_hover_cursor(CursorIcon::PointingHand);
            let names = self.names(cx);
            let scene = pointer.and_then(|p| axis.at(p.x));
            canvas.on_hover_ui_at_pointer(|ui| card::show(ui, cx, &story, &names, target, scene));
        }
        self.signs(ui, cx, &story, Rect::from_x_y_ranges(area, layout.low));
        self.drawn = Some((t, all, layout));
        self.axis = Some(axis);
        if moving {
            ui.ctx().request_repaint();
        }
    }

    /// Puts the layers below each other. One that is switched on or off, or changes its
    /// height, takes the others along smoothly.
    fn layout(&mut self, ctx: &Context, cx: &Cx, all: Rect, axis: Rangef) -> Places {
        let mut y = all.top() + 8.0;
        let mut rows = vec![];
        let mut low = all.y_range();
        let mut from = 0.0;
        for (i, row) in self.rows.iter().enumerate() {
            let goal = match i {
                // The books need no strip: they are the ruler for everything below.
                0 => row.layer.height() + SPACE,
                _ if Self::shows(cx, &*row.layer) => STRIP + row.layer.height().max(26.0) + SPACE,
                _ => 0.0,
            };
            let tall = ctx.animate_value_with_time(Id::unique(("loom-fold", i)), goal, FOLD);
            if tall > 0.5 {
                rows.push(Place { layer: i, top: y, tall: (tall - SPACE).max(0.0) });
                y += tall;
            }
            if i == 0 {
                low.min = y - SPACE / 2.0;
                from = y;
            } else if self.unfold == Some(i) {
                self.down = self.down.max(y - low.max);
                self.unfold = self.unfold.filter(|_| tall != goal);
            }
        }
        let long = y - from + FOOT;
        self.down = self.down.clamp(0.0, (long - low.span()).max(0.0));
        rows.iter_mut().filter(|r| r.layer > 0).for_each(|r| r.top -= self.down);
        Places { head: Rangef::new(all.left(), axis.min), axis, rows, low, long }
    }

    fn paint(&mut self, ui: &mut Ui, cx: &mut Cx, frame: &FrameData, pointer: Option<Pos2>) {
        let (t, layout, axis) = (&frame.t, frame.layout, frame.axis);
        let canvas = frame.all.with_min_x(layout.axis.min);
        let ruler = ui.painter().with_clip_rect(canvas);
        // Where one book ends and the next begins, through all layers.
        for book in frame.story.books.iter().skip(1) {
            ruler.vline(axis.x(book.scenes.start), layout.low, Stroke::new(1.0, t.line));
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
        for place in &layout.rows {
            let about = self.rows[place.layer].layer.about();
            if place.layer > 0 {
                let clip = Rangef::new(layout.low.min, layout.low.max.min(place.top + place.tall));
                self.strip(ui, cx, place, &about, frame.all.x_range(), clip);
            }
            let Some(stage) = frame.stage(place.layer, &self.rows) else { continue };
            let row = &mut self.rows[place.layer];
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
        self.playhead(&ruler, cx, frame, canvas);
        ui.painter().vline(layout.axis.min, layout.low, Stroke::new(1.0, t.line));
        self.scroll_bar(ui, frame);
    }

    /// The scene that is on while the story plays: a line through everything with a head.
    fn playhead(&self, p: &Painter, cx: &Cx, frame: &FrameData, canvas: Rect) {
        let Some(at) = cx.nav.playhead.at else { return };
        let now = if self.hidden.is_empty() {
            Some(at).filter(|at| *at < frame.story.scenes.len())
        } else {
            let scene = cx.nav.playhead.order.scenes(cx.book).get(at).copied();
            scene.and_then(|id| frame.story.position(id))
        };
        let Some(now) = now else { return };
        let (x, top, t) = (frame.axis.middle(now), canvas.top(), &frame.t);
        p.vline(x, canvas.y_range(), Stroke::new(5.0, t.accent.gamma_multiply(0.18)));
        p.vline(x, canvas.y_range(), Stroke::new(1.5, t.accent));
        let head = [vec2(-6.0, 0.0), vec2(6.0, 0.0), vec2(6.0, 6.0), vec2(0.0, 13.0), vec2(-6.0, 6.0)];
        let head = head.map(|v| pos2(x, top) + v).to_vec();
        p.add(Shape::convex_polygon(head, t.accent, Stroke::new(1.5, t.bg)));
    }

    /// The line above a layer: its name, and its options on the right.
    fn strip(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        place: &Place,
        about: &layer::About,
        x: Rangef,
        clip: Rangef,
    ) {
        let t = cx.theme;
        let rect = Rect::from_x_y_ranges(x.shrink(12.0), place.top..=place.top + STRIP);
        let seen = rect.with_min_y(rect.top().max(clip.min)).with_max_y(rect.bottom().min(clip.max));
        if seen.height() <= 0.0 {
            return;
        }
        let builder = UiBuilder::new().id_salt((about.id, "strip")).max_rect(rect);
        ui.scope_builder(builder.layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.set_clip_rect(ui.clip_rect().intersect(seen));
            ui.label(widgets::text(about.icon, 14.0, 500.0, t.accent));
            ui.label(widgets::text(about.name, 13.0, 650.0, t.text));
            let layer = &mut self.rows[place.layer].layer;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| layer.tools(ui, cx));
        });
    }

    fn scroll_bar(&mut self, ui: &Ui, frame: &FrameData) {
        let (view, long) = (frame.layout.low, frame.layout.long);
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

    /// Gives what the layers have drawn a name for screen readers, which can also click it.
    fn name_things(&mut self, ui: &Ui, cx: &mut Cx, canvas: &Response, frame: &FrameData) {
        let mut known = HashSet::new();
        let mut clicked = None;
        for place in &frame.layout.rows {
            let Some(stage) = frame.stage(place.layer, &self.rows) else { continue };
            self.rows[place.layer].layer.named(cx, &stage, &mut |target, rect, name| {
                let rect = rect.intersect(stage.clip);
                // A book in several stretches is named once.
                if !rect.is_positive() || !known.insert(target) {
                    return;
                }
                let r = ui.interact(rect, canvas.id.with(target), Sense::hover());
                r.widget_info(|| {
                    let kind = match target {
                        Target::Node(id) => cx.book.get(id).map_or("", |n| tree::kind_name(n.kind)),
                        _ => "",
                    };
                    let label = if kind.is_empty() { name.into() } else { format!("{kind}: {name}") };
                    WidgetInfo::selected(Role::Button, true, frame.selected == Some(target), label)
                });
                if ui.input(|i| i.has_accesskit_action_request(r.id, Action::Click)) {
                    clicked = Some(target);
                }
            });
        }
        if clicked.is_some() {
            self.select(cx, clicked);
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
        let place = self.layout.rows.iter().find(|p| p.layer == layer)?;
        let (strip, least) = if layer == 0 { (0.0, 0.0) } else { (STRIP, 26.0) };
        let top = place.top + strip;
        let y = Rangef::new(top, top + rows[layer].layer.height().max(least));
        let view = if layer == 0 { self.all.y_range() } else { self.layout.low };
        let seen = y.min.max(view.min)..=y.max.min(view.max).min(place.top + place.tall);
        if seen.is_empty() {
            return None;
        }
        Some(Stage {
            t: self.t,
            story: self.story,
            axis: self.axis,
            focus: self.focus,
            body: Rect::from_x_y_ranges(self.layout.axis, y),
            head: Rect::from_x_y_ranges(self.layout.head, y),
            clip: Rect::from_x_y_ranges(self.layout.axis, seen),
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
        let mut layers = self.layout.rows.iter().map(|p| p.layer);
        layers.find(|i| self.stage(*i, rows).is_some_and(|s| s.clip.contains(at)))
    }
}
