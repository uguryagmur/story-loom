//! The whole plot on one screen: scenes from left to right, in lanes for characters,
//! plotlines or places, like threads on a loom.

mod canvas;
mod edit;
mod grid;
mod header;
mod links;
mod names;
mod paint;
mod panel;
mod plan;
mod popover;
mod signs;
mod toolbar;

use crate::{
    cx::{Command, Cx},
    filter_bar,
    i18n::tr,
    icons,
    playback::{self, Line},
    widgets,
};
use canvas::{Drag, Hit};
use eframe::egui::{self, *};
use grid::{Camera, Grid};
use loom_core::{Filter, LinkId, NodeId, PlotlineId, moment::Order};
use plan::{By, Plan};
use std::{collections::HashMap, rc::Rc, sync::Arc};

/// Seconds in which cards glide to their new place.
const GLIDE: f64 = 0.24;

/// What the small window is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum About {
    Lane(plan::Key),
    Link(LinkId),
    Beat(usize),
}

/// Column and lane of a card, between two cells while it glides.
type Spot = (f32, f32);
type Glide = (HashMap<NodeId, Spot>, f64);

#[derive(Default)]
pub struct TimelineView {
    /// The open project, to start afresh with another one.
    book: String,
    /// Lanes and zoom of the projects that were open before, until they are shown again.
    kept: HashMap<String, (By, Camera)>,
    by: By,
    filter: Filter,
    /// The grid of the book, made again when the book or the view of it changes.
    plan: Option<(By, Rc<Plan>)>,
    /// Which columns of the plan pass the filter.
    matches: Option<(Filter, Vec<bool>)>,

    camera: Camera,
    /// The canvas as it was drawn last.
    grid: Option<Grid>,
    placed: bool,
    /// Where cards come from while they glide, and since when.
    glide: Option<Glide>,
    /// Selected scene, moment, order, lanes and width in the last frame, to follow changes.
    seen: (Option<NodeId>, Option<usize>, Order, By, f32),

    /// The names of the header rows and their height on the screen.
    row_names: Vec<(&'static str, f32)>,

    drag: Option<Drag>,
    /// The next click on a card links this scene to it.
    linking: Option<NodeId>,
    popover: Option<(About, Rect)>,
    menu: Hit,
    /// A menu or small window was open when the frame began.
    busy: bool,
    asking: Option<PlotlineId>,
    panel: bool,
    write_title: bool,
    write_name: bool,
}

impl TimelineView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.book != cx.book.uid {
            self.change_project(&cx.book.uid);
        }
        let (t, before) = (cx.theme, *cx.revision);
        // Asked now, because a menu is gone once it has seen Escape.
        self.busy = self.popover.is_some() || Popup::is_any_open(ui.ctx());
        let line = Line::of(ui.ctx(), cx);
        if line.order.is_empty() {
            let body = tr("Every scene becomes a card in the lane of its characters, plotlines or places.");
            let action = Some((icons::PLUS, tr("Add a scene")));
            if widgets::empty(ui, &t, icons::CHART_GANTT, tr("Your plot at a glance"), body, action) {
                self.new_scene(cx);
            }
            return;
        }
        if !line.shown.is_empty() {
            let plan = self.plan(&line, cx, ui.input(|i| i.time));
            let bar = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(12, 7));
            Panel::top("timeline-tools").resizable(false).frame(bar).show(ui, |ui| {
                self.toolbar(ui, cx, &plan);
                filter_bar::ui_among(ui, cx, &mut self.filter, &line.shown);
            });
        }
        let bar = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(12, 6));
        let moment = Panel::bottom("timeline-play")
            .resizable(false)
            .frame(bar)
            .show(ui, |ui| playback::bar(ui, cx))
            .inner;
        if moment.line.shown.is_empty() {
            return self.empty_book(ui, cx);
        }
        let was = self.panel;
        let mut open = was;
        let side = widgets::side(&t, Panel::right("timeline-scene"), 290.0);
        side.show_collapsible(ui, &mut open, |ui| {
            let plan = self.plan(&moment.line, cx, ui.input(|i| i.time));
            self.panel(ui, cx, &plan);
        });
        if open != was {
            self.panel = open; // by its edge
        }
        CentralPanel::no_frame().show(ui, |ui| self.canvas(ui, cx, &moment));
        self.popovers(ui, cx);
        if self.linking.is_some() {
            banner(ui, cx);
        }
        if *cx.revision != before {
            ui.ctx().request_repaint();
        }
    }

    fn change_project(&mut self, uid: &str) {
        let mut kept = std::mem::take(&mut self.kept);
        if self.placed {
            kept.insert(std::mem::take(&mut self.book), (self.by, self.camera.ahead()));
        }
        let by = kept.get(uid).map(|k| k.0).unwrap_or_default();
        *self = Self { book: uid.into(), kept, by, ..Self::default() };
    }

    /// A book of the series in which there is no scene yet.
    fn empty_book(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        CentralPanel::no_frame().frame(Frame::new().fill(t.bg)).show(ui, |ui| {
            let body = tr("Add a scene, or choose another book below.");
            let action = Some((icons::PLUS, tr("Add a scene")));
            let head = tr("This book has no scenes yet");
            if widgets::empty(ui, &t, icons::CHART_GANTT, head, body, action) {
                self.plan = None;
                self.new_scene(cx);
            }
        });
    }

    fn plan(&mut self, line: &Arc<Line>, cx: &Cx, time: f64) -> Rc<Plan> {
        if let Some((by, plan)) = &self.plan
            && (*by, true) == (self.by, Arc::ptr_eq(&plan.line, line))
        {
            return plan.clone();
        }
        let new = Rc::new(Plan::new(cx.book, line, self.by));
        self.matches = None;
        if self.plan.as_ref().is_some_and(|(_, old)| old.line.only != line.only) {
            // Other scenes, so nothing glides and the view starts anew.
            (self.plan, self.placed) = (None, false);
        }
        if let Some((_, old)) = self.plan.take() {
            let spots = self.spots(&old, time).0;
            let from: HashMap<_, _> = old.columns.iter().map(|c| c.id).zip(spots).collect();
            let moved = |(i, c): (usize, &plan::Column)| {
                from.get(&c.id).is_some_and(|s| *s != (i as f32, c.lanes[0] as f32))
            };
            if new.columns.iter().enumerate().any(moved) {
                self.glide = Some((from, time));
            }
        }
        self.plan = Some((self.by, new.clone()));
        new
    }

    /// Where the cards are now, and whether they still move.
    fn spots(&mut self, plan: &Plan, time: f64) -> (Vec<Spot>, bool) {
        let rest = plan.columns.iter().enumerate().map(|(i, c)| (c.id, (i as f32, c.lanes[0] as f32)));
        let part = self.glide.as_ref().map_or(1.0, |g| ((time - g.1) / GLIDE).clamp(0.0, 1.0)) as f32;
        let Some((from, _)) = self.glide.as_ref().filter(|_| part < 1.0) else {
            self.glide = None;
            return (rest.map(|r| r.1).collect(), false);
        };
        let part = emath::easing::cubic_out(part);
        let between = |(id, to): (NodeId, Spot)| {
            let from = from.get(&id).copied().unwrap_or(to);
            (lerp(from.0..=to.0, part), lerp(from.1..=to.1, part))
        };
        (rest.map(between).collect(), true)
    }

    fn keys(&mut self, ui: &Ui, cx: &mut Cx, canvas: &Response, plan: &Plan) {
        if ui.memory(|m| m.top_modal_layer().is_some()) {
            return;
        }
        if ui.input_mut(|i| i.consume_shortcut(&toolbar::NEW_SCENE)) {
            return self.new_scene(cx);
        }
        let mine = canvas.has_focus() || ui.memory(|m| m.focused().is_none());
        if !mine || self.busy {
            return;
        }
        if canvas.has_focus() {
            let arrows = EventFilter { horizontal_arrows: true, ..Default::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(canvas.id, arrows));
        }
        let pressed = |m, k| ui.input_mut(|i| i.consume_key(m, k));
        if pressed(Modifiers::NONE, egui::Key::Escape) && self.linking.take().is_none() {
            self.panel = false;
        }
        let Some(at) = cx.nav.node.and_then(|id| plan.column(id)) else { return };
        for (key, later) in [(egui::Key::ArrowLeft, false), (egui::Key::ArrowRight, true)] {
            if pressed(Modifiers::ALT, key) {
                self.shift(cx, plan, at, later);
            } else if pressed(Modifiers::NONE, key) {
                let to = if later { at + 1 } else { at.saturating_sub(1) };
                if let Some(c) = plan.columns.get(to) {
                    cx.nav.node = Some(c.id);
                }
            }
        }
        if pressed(Modifiers::NONE, egui::Key::Enter) {
            cx.commands.push(Command::Write(plan.columns[at].id));
        }
    }
}

/// Says what the next click does.
fn banner(ui: &Ui, cx: &Cx) {
    let t = cx.theme;
    let at = ui.max_rect().center_top() + vec2(0.0, 58.0);
    Area::new(Id::unique("timeline-linking"))
        .pivot(Align2::CENTER_TOP)
        .fixed_pos(at)
        .interactable(false)
        .show(ui.ctx(), |ui| {
            let frame = Frame::new().fill(t.text).corner_radius(10).inner_margin(Margin::symmetric(14, 8));
            frame.shadow(t.shadow(16)).show(ui, |ui| {
                let text = tr("Click the scene this one leads to. Escape cancels.");
                ui.add(Label::new(widgets::text(text, 13.0, 500.0, t.raised)).extend());
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{prefs::Prefs, sample, session::Session, theme::Theme, theme::ThemeKind};
    use loom_core::Status;

    #[test]
    fn scenes_step_back_when_filtered_to_come_or_without_the_followed() {
        let (mut s, mut prefs) = (Session::new(sample::book(), None, None), Prefs::default());
        s.nav.playhead.order = Order::Reading;
        let mut cx = Cx {
            book: &mut s.book,
            history: &mut s.history,
            revision: &mut s.revision,
            counts: &mut s.counts,
            images: &mut s.images,
            speller: &s.speller,
            prefs: &mut prefs,
            theme: Theme::of(ThemeKind::Light),
            nav: &mut s.nav,
            commands: &mut vec![],
        };
        let mut view = TimelineView::default();
        let bright = |view: &mut TimelineView, cx: &mut Cx| -> Vec<usize> {
            let moment = playback::Moment::of(&Context::default(), cx);
            let plan = view.plan(&moment.line, cx, 0.0);
            let dim = view.dim(cx, &plan, &moment);
            (0..dim.len()).filter(|i| !dim[*i]).collect()
        };
        assert_eq!(bright(&mut view, &mut cx).len(), 8);
        view.filter.statuses = [Status::Draft].into();
        assert_eq!(bright(&mut view, &mut cx), [3, 4]);
        let first = cx.book.scenes()[0];
        cx.edit("status##undo", |b| b.node_mut(first).status = Status::Draft);
        assert_eq!(bright(&mut view, &mut cx), [0, 3, 4], "looks again after a change");
        view.filter = Filter::default();
        cx.nav.playhead.at = Some(3);
        assert_eq!(bright(&mut view, &mut cx), [0, 1, 2, 3]);
        cx.nav.playhead.follow = cx.book.sheets.keys().nth(1).copied();
        assert_eq!(bright(&mut view, &mut cx), [0, 1, 3]);
    }

    #[test]
    fn cards_glide_from_where_they_were() {
        let mut b = sample::book();
        let mut view = TimelineView::default();
        let plan = |b: &_| Plan::new(b, &Arc::new(Line::new(b, Order::Story, None)), By::Characters);
        let old = plan(&b);
        let last = b.story_order()[7];
        let from = old.columns.iter().enumerate().map(|(i, c)| (c.id, (i as f32, c.lanes[0] as f32)));
        view.glide = Some((from.collect(), 10.0));
        b.move_in_story(last, 0);
        let new = plan(&b);
        assert_eq!(view.spots(&new, 10.0).0[0].0, 7.0);
        let (half, moving) = view.spots(&new, 10.0 + GLIDE / 2.0);
        assert!(moving && half[0].0 > 0.0 && half[0].0 < 7.0);
        assert_eq!(view.spots(&new, 10.0 + GLIDE), (view.spots(&new, 99.0).0, false));
    }
}
