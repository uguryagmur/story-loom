//! Chart of the characters and their ties, which change over the story.

mod canvas;
mod details;
mod edits;
mod geometry;
mod kinds;
mod news;
mod paint;
mod people;
mod popovers;
mod presence;
mod scene_picker;
mod tidy;
mod touch;

use crate::{
    cx::{Command, Cx},
    i18n::{count, number, tr},
    icons,
    playback::{self, Moment},
    widgets,
};
use canvas::Canvas;
use eframe::egui::*;
use loom_core::{Book, RelationId, RelationKind, SheetId, SheetKind};
use popovers::{Answer, Draft, Newcomer};
use std::collections::{BTreeSet, HashMap, HashSet};

/// Below this width there is only room for one panel beside the chart.
const NARROW: f32 = 880.0;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Selection {
    People(BTreeSet<SheetId>),
    Relation(RelationId),
}
impl Default for Selection {
    fn default() -> Self {
        Self::People(BTreeSet::new())
    }
}
impl Selection {
    fn one(id: SheetId) -> Self {
        Self::People([id].into())
    }
    fn is_empty(&self) -> bool {
        matches!(self, Self::People(p) if p.is_empty())
    }
}

/// What the author wants, from wherever on the screen.
enum Act {
    Select(Selection),
    Toggle(SheetId),
    /// Selects everybody inside a frame on the screen, in addition with `true`.
    Frame(Rect, bool),
    Open(SheetId),
    /// Starts a tie that ends at the next click.
    Tie(SheetId),
    Draft(SheetId, SheetId),
    Swap(RelationId),
    DeleteRelation(RelationId),
    /// Asks for the name of a new character.
    Name(Option<Pos2>),
    Add(SheetId, Option<Pos2>),
    AddEverybody,
    /// Looks at one person while the story goes on, or at everybody again.
    Follow(Option<SheetId>),
    Remove(BTreeSet<SheetId>),
    Tidy,
    Fit,
}

/// How the chart is shown in this frame.
struct Look<'a> {
    selected: &'a Selection,
    hidden: &'a HashSet<RelationKind>,
    /// Shows faintly what is not there at the moment, instead of hiding it.
    fade: bool,
    moment: &'a Moment,
    cast: BTreeSet<SheetId>,
    /// The person one looks at: followed through the story, or the only one chosen.
    focus: Option<SheetId>,
    draft: Option<(SheetId, SheetId, RelationKind)>,
}
impl Look<'_> {
    /// The person one looks at and everybody with a tie to her at the moment.
    fn near(&self, book: &Book) -> Option<BTreeSet<SheetId>> {
        let focus = self.focus?;
        let mut near = BTreeSet::from([focus]);
        for r in book.chart.relations.iter().filter(|r| r.from == focus || r.to == focus) {
            let state = presence::of(&r.span, self.moment);
            if (state.here || state.ended) && !self.hidden.contains(&r.kind) {
                near.extend([r.from, r.to]);
            }
        }
        Some(near)
    }
}

pub struct RelationsView {
    canvas: Canvas,
    /// Where the author moved the charts of the projects shown before.
    kept: HashMap<String, (geometry::Camera, Rect)>,
    selected: Selection,
    /// What the side panel shows, also while it closes.
    detailed: Selection,
    hidden: HashSet<RelationKind>,
    fade: bool,
    show_people: bool,
    search: String,
    draft: Option<Draft>,
    newcomer: Option<Newcomer>,
    /// The kind of the newest tie; the next one is often of the same kind.
    kind: RelationKind,
    /// The open book, to start afresh with another one.
    book: String,
}

impl Default for RelationsView {
    fn default() -> Self {
        Self {
            canvas: Canvas::default(),
            kept: HashMap::new(),
            selected: Selection::default(),
            detailed: Selection::default(),
            hidden: HashSet::new(),
            fade: true,
            show_people: true,
            search: String::new(),
            draft: None,
            newcomer: None,
            kind: RelationKind::default(),
            book: String::new(),
        }
    }
}

impl RelationsView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.book != cx.book.uid {
            let mut kept = std::mem::take(&mut self.kept);
            match self.canvas.place() {
                Some(place) => kept.insert(std::mem::take(&mut self.book), place),
                None => kept.remove(&self.book),
            };
            let canvas = kept.get(&cx.book.uid).copied().map(Canvas::at).unwrap_or_default();
            *self = Self { canvas, kept, book: cx.book.uid.clone(), ..Self::default() };
        }
        self.forget_the_gone(cx);
        let (t, mut acts) = (cx.theme, vec![]);
        self.keys(ui, cx, &mut acts);
        let waiting = edits::waiting(cx.book);

        let bar = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(8, 6));
        Panel::top("relations-tools")
            .resizable(false)
            .frame(bar)
            .show(ui, |ui| self.tools(ui, cx, !waiting.is_empty(), &mut acts));
        let bar = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(14, 8));
        let bottom = Panel::bottom("relations-story").resizable(false).frame(bar);
        let moment = bottom.show(ui, |ui| self.story(ui, cx)).inner;

        let mut open = !self.selected.is_empty();
        if open {
            self.detailed = self.selected.clone();
        }
        let mut list = self.show_people && !waiting.is_empty() && !(open && ui.available_width() < NARROW);
        let had_list = list;
        widgets::side(&t, Panel::left("relations-people"), 224.0)
            .show_collapsible(ui, &mut list, |ui| people::ui(ui, cx, &waiting, &mut self.search, &mut acts));
        if had_list != list {
            self.show_people = list;
        }
        let had_details = open;
        widgets::side(&t, Panel::right("relations-details"), 280.0)
            .show_collapsible(ui, &mut open, |ui| details::ui(ui, cx, &self.detailed, &moment, &mut acts));
        if had_details && !open {
            acts.push(Act::Select(Selection::default()));
        }

        CentralPanel::no_frame().frame(Frame::new().fill(t.bg)).show(ui, |ui| {
            let on = |id: &SheetId| cx.book.chart.nodes.iter().any(|n| n.sheet == *id);
            let one = match &self.selected {
                Selection::People(who) if who.len() == 1 => who.first().copied(),
                _ => None,
            };
            let look = Look {
                focus: one.or(cx.nav.playhead.follow.filter(on)).filter(|_| self.draft.is_none()),
                selected: &self.selected,
                hidden: &self.hidden,
                fade: self.fade,
                moment: &moment,
                cast: presence::cast(cx.book, &moment),
                draft: self.draft.as_ref().map(|d| (d.from, d.to, d.kind)),
            };
            self.canvas.ui(ui, cx, &look, &mut acts);
            if cx.book.chart.nodes.is_empty() {
                self.empty(ui, cx, &mut acts);
            }
            self.ask(ui, cx);
        });
        for act in acts {
            self.act(cx, act);
            ui.ctx().request_repaint();
        }
    }

    /// After an undo, or after changes on other screens, the selection may be gone.
    fn forget_the_gone(&mut self, cx: &Cx) {
        let chart = &cx.book.chart;
        let on = |id: SheetId| chart.nodes.iter().any(|n| n.sheet == id) && cx.book.sheets.contains_key(&id);
        let gone = match &mut self.selected {
            Selection::People(who) => {
                who.retain(|id| on(*id));
                false
            }
            Selection::Relation(id) => !chart.relations.iter().any(|r| r.id == *id),
        };
        if gone {
            self.selected = Selection::default();
        }
        self.draft = self.draft.take().filter(|d| on(d.from) && on(d.to));
    }

    fn keys(&mut self, ui: &Ui, cx: &Cx, acts: &mut Vec<Act>) {
        if ui.memory(|m| m.top_modal_layer().is_some()) || Popup::is_any_open(ui.ctx()) {
            return;
        }
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            let asked = self.draft.take().is_some() | self.newcomer.take().is_some();
            if !asked && !self.canvas.cancel() && !ui.ctx().text_edit_focused() {
                acts.push(Act::Select(Selection::default()));
            }
        }
        if ui.ctx().text_edit_focused() || self.draft.is_some() || self.newcomer.is_some() {
            return;
        }
        if ui.input(|i| i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace)) {
            match &self.selected {
                Selection::Relation(id) => acts.push(Act::DeleteRelation(*id)),
                Selection::People(who) if !who.is_empty() => acts.push(Act::Remove(who.clone())),
                _ => {}
            }
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::A)) {
            let all = cx.book.chart.nodes.iter().map(|n| n.sheet).collect();
            acts.push(Act::Select(Selection::People(all)));
        }
    }

    fn tools(&mut self, ui: &mut Ui, cx: &Cx, waiting: bool, acts: &mut Vec<Act>) {
        let t = cx.theme;
        ui.horizontal(|ui| {
            let (name, on) = match waiting {
                true => (tr("Characters who are not on the chart"), self.show_people),
                false => (tr("Everybody is on the chart"), false),
            };
            ui.add_enabled_ui(waiting, |ui| {
                if widgets::icon_button(ui, &t, icons::PANEL_LEFT, name, on).clicked() {
                    self.show_people = !self.show_people;
                }
            });
            if widgets::quiet(ui, &t, icons::USER_PLUS, tr("New character")).clicked() {
                acts.push(Act::Name(None));
            }
            ui.add_enabled_ui(cx.book.chart.nodes.len() > 1, |ui| {
                let r = widgets::quiet(ui, &t, icons::WAND_SPARKLES, tr("Tidy up"));
                let hint = tr("Finds a good place for everybody: parents and leaders above");
                if r.on_hover_text(hint).clicked() {
                    acts.push(Act::Tidy);
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, &t, icons::MAXIMIZE, tr("Show everybody"), false).clicked() {
                    acts.push(Act::Fit);
                }
                if widgets::icon_button(ui, &t, icons::ZOOM_IN, tr("Zoom in"), false).clicked() {
                    self.canvas.zoom(1.25);
                }
                let zoom = tr!("{n} %", n = number((self.canvas.camera().zoom * 100.0).round() as usize));
                let text = Label::new(widgets::text(zoom, 12.0, 500.0, t.muted)).halign(Align::Center);
                ui.add_sized([44.0, 20.0], text);
                if widgets::icon_button(ui, &t, icons::ZOOM_OUT, tr("Zoom out"), false).clicked() {
                    self.canvas.zoom(0.8);
                }
            });
        });
    }

    /// The legend and the way through the story.
    fn story(&mut self, ui: &mut Ui, cx: &mut Cx) -> Moment {
        let t = cx.theme;
        // The legend gets a second row where the switch beside it leaves too little room.
        let options = [(false, "", tr("Hide##verb")), (true, "", tr("Fade##verb"))];
        let switch: f32 = options
            .iter()
            .map(|o| {
                widgets::line(ui, widgets::text(o.2, 12.5, 600.0, t.text), f32::INFINITY).size().x + 28.0
            })
            .sum();
        let rows = if kinds::two_rows(ui, ui.available_width() - switch - 16.0) { 2.0 } else { 1.0 };
        let size = vec2(ui.available_width(), rows * kinds::LEGEND_ROW);
        ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
            widgets::segmented(ui, &t, &mut self.fade, &options);
            let label = tr("Who and what is not there##before the switch Hide or Fade");
            let label = widgets::text(label, 12.0, 450.0, t.muted);
            let wide = widgets::line(ui, label.clone(), f32::INFINITY).size().x + 24.0;
            if ui.available_width() > kinds::legend_width(ui) + wide {
                ui.label(label);
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                kinds::legend(ui, &t, &mut self.hidden)
            });
        });
        playback::bar(ui, cx)
    }

    fn empty(&self, ui: &mut Ui, cx: &Cx, acts: &mut Vec<Act>) {
        if self.newcomer.is_some() {
            return;
        }
        let known = cx.book.sheets.values().any(|s| s.kind == SheetKind::Character);
        let (body, action) = if known {
            let body = tr(
                "See who loves, leads or betrays whom, and how it changes from scene to scene. Drag characters from the list, or start with all of them.",
            );
            (body, (icons::USERS, tr("Put everybody on the chart")))
        } else {
            let body = tr("See who loves, leads or betrays whom, and how it changes from scene to scene.");
            (body, (icons::USER_PLUS, tr("Create the first character")))
        };
        if widgets::empty(ui, &cx.theme, icons::WAYPOINTS, tr("Who is tied to whom?"), body, Some(action)) {
            acts.push(if known { Act::AddEverybody } else { Act::Name(None) });
        }
    }

    /// The small windows for a new tie and a new character.
    fn ask(&mut self, ui: &Ui, cx: &mut Cx) {
        let (camera, canvas) = (self.canvas.camera(), self.canvas.rect);
        if let Some(mut d) = self.draft.take() {
            let place = |id| cx.book.chart.nodes.iter().find(|n| n.sheet == id).map(|n| Pos2::from(n.pos));
            let at = match (place(d.from), place(d.to)) {
                (Some(a), Some(b)) => {
                    let (a, b) = (camera.to_screen(canvas, a), camera.to_screen(canvas, b));
                    popovers::beside(canvas, Rect::from_two_pos(a, b).expand(camera.zoom * 40.0))
                }
                _ => canvas.center(),
            };
            match popovers::draft(ui, cx, canvas, at, &mut d) {
                Answer::Open => self.draft = Some(d),
                Answer::Cancel => {}
                Answer::Done => {
                    self.kind = d.kind;
                    self.hidden.remove(&d.kind);
                    cx.edit("add relation", |b| edits::connect(b, d.from, d.to, d.kind, &d.label));
                    ui.ctx().request_repaint();
                }
            }
        }
        if let Some(mut n) = self.newcomer.take() {
            let at = n.at.map_or(canvas.center() - vec2(134.0, 60.0), |p| camera.to_screen(canvas, p));
            match popovers::newcomer(ui, cx, canvas, at, &mut n) {
                Answer::Open => self.newcomer = Some(n),
                Answer::Cancel => {}
                Answer::Done => {
                    let pos = self.spot(cx, n.at);
                    let id = cx.edit("add character", |b| {
                        let id = b.add_sheet(SheetKind::Character, n.name.trim());
                        edits::add(b, id, pos);
                        id
                    });
                    self.act(cx, Act::Select(Selection::one(id)));
                    ui.ctx().request_repaint();
                }
            }
        }
    }

    /// The wanted place, or a free one in the middle of the window.
    fn spot(&self, cx: &Cx, at: Option<Pos2>) -> [f32; 2] {
        match at {
            Some(p) => p.round().into(),
            None => edits::free_spot(&cx.book.chart, self.canvas.middle().round().into()),
        }
    }

    fn act(&mut self, cx: &mut Cx, act: Act) {
        match act {
            Act::Select(new) => {
                if let Selection::People(p) = &new
                    && p.len() == 1
                {
                    cx.nav.sheet = p.first().copied();
                }
                if !new.is_empty() && new != self.selected {
                    self.canvas.reveal();
                }
                self.selected = new;
            }
            Act::Toggle(id) => {
                let mut who = match std::mem::take(&mut self.selected) {
                    Selection::People(who) => who,
                    Selection::Relation(_) => BTreeSet::new(),
                };
                if !who.remove(&id) {
                    who.insert(id);
                }
                self.selected = Selection::People(who);
            }
            Act::Frame(frame, add) => {
                let mut who = self.canvas.framed(frame);
                if let (true, Selection::People(old)) = (add, &self.selected) {
                    who.extend(old);
                }
                self.selected = Selection::People(who);
            }
            Act::Open(id) => cx.commands.push(Command::OpenSheet(id)),
            Act::Tie(from) => self.canvas.start_tie(from),
            Act::Draft(from, to) => {
                let (kind, label) = (self.kind, String::new());
                self.draft = Some(Draft { from, to, kind, label, asked: false });
            }
            Act::Swap(id) => cx.edit("swap direction", |b| edits::swap(b, id)),
            Act::DeleteRelation(id) => {
                cx.edit("delete relation", |b| edits::remove_relation(b, id));
                cx.say(tr("Relation deleted. Undo brings it back."));
            }
            Act::Name(at) => self.newcomer = Some(Newcomer { at, ..Newcomer::default() }),
            Act::Add(id, at) => {
                let pos = self.spot(cx, at);
                cx.edit("add to the chart", |b| edits::add(b, id, pos));
            }
            Act::AddEverybody => self.add_everybody(cx),
            Act::Follow(who) => cx.nav.playhead.follow = who,
            Act::Remove(who) => {
                let text = match (who.len(), who.first()) {
                    (1, Some(id)) => tr!(
                        "{name} is off the chart, but stays in the book with all relations.",
                        name = paint::name_of(cx.book, *id)
                    ),
                    (n, _) => count!(
                        n,
                        "{n} character is off the chart, but stays in the book with all relations.",
                        "{n} characters are off the chart, but stay in the book with all relations."
                    ),
                };
                cx.edit("remove from the chart", |b| edits::remove(b, &who));
                cx.say(text);
            }
            Act::Tidy => {
                let places = tidy::places(cx.book);
                if cx.book.chart.nodes.iter().any(|n| places.get(&n.sheet) != Some(&n.pos)) {
                    cx.edit("tidy up", |b| edits::place(b, &places));
                }
                self.canvas.fit(&cx.book.chart);
            }
            Act::Fit => self.canvas.fit(&cx.book.chart),
        }
    }

    fn add_everybody(&mut self, cx: &mut Cx) {
        let first = cx.book.chart.nodes.is_empty();
        let middle = self.canvas.middle().round().into();
        cx.edit("add to the chart", |b| {
            for id in edits::waiting(b) {
                let pos = edits::free_spot(&b.chart, middle);
                edits::add(b, id, pos);
            }
            // Nobody has a place of her choice yet.
            if first {
                let places = tidy::places(b);
                edits::place(b, &places);
            }
        });
        self.canvas.fit(&cx.book.chart);
    }
}
