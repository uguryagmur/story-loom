//! The bar that moves through the story, shared by timeline, relations and map.

use crate::{
    cx::{Cx, Playhead},
    filter_bar::{DROPDOWN_ICON, dropdown_width},
    i18n::tr,
    icons,
    theme::mix,
    views::publish::books::{self, Shelved, shelf, spine},
    widgets,
};
use eframe::egui::*;
use loom_core::{
    Book, NodeId, SheetKind, Span, lang,
    moment::{Ends, Order},
};
use std::{collections::HashMap, ops::Range, sync::Arc};

/// Seconds a scene stays on while playing.
pub const PACE: f64 = 1.4;

/// Seconds in which the screens move from one scene to the next; then they stand still.
pub const GLIDE: f64 = 0.35;
/// The keys of the bar, the same on every screen that plays the story.
const PLAY: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::Space);
const BACK: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::ArrowLeft);
const ON: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::ArrowRight);

/// Neighbouring steps in the same book of a series.
#[derive(Clone, Debug, PartialEq)]
pub struct Stretch {
    pub steps: Range<usize>,
    pub book: Shelved,
}

/// The scenes in the chosen order, and which of them are shown: all, or those of one book.
#[derive(Debug, Default, PartialEq)]
pub struct Line {
    /// The book to which the line is limited.
    pub only: Option<NodeId>,
    pub order: Vec<NodeId>,
    /// The shown scenes; the playhead goes from one to the next.
    pub shown: Vec<NodeId>,
    /// Where each of them is in `order`, the way the playhead counts.
    places: Vec<usize>,
    /// Where spans start and end in `order`.
    pub ends: Ends,
    /// The books of a series along the shown scenes; empty for a single book.
    pub books: Vec<Stretch>,
}

impl Line {
    pub fn new(book: &Book, order: Order, only: Option<NodeId>) -> Self {
        let ends = Ends::new(book, order, |_| true);
        let order = order.scenes(book);
        if !book.is_series() {
            let (shown, places) = (order.clone(), (0..order.len()).collect());
            return Self { only: None, order, shown, places, ends, books: vec![] };
        }
        let shelf = shelf(book);
        let of: HashMap<NodeId, usize> = (0..shelf.len())
            .filter(|i| only.is_none_or(|v| v == shelf[*i].id))
            .flat_map(|i| book.scenes_in(shelf[i].id).into_iter().map(move |s| (s, i)))
            .collect();
        let places: Vec<usize> = (0..order.len()).filter(|i| of.contains_key(&order[*i])).collect();
        let shown: Vec<NodeId> = places.iter().map(|i| order[*i]).collect();
        let mut books: Vec<Stretch> = vec![];
        for (step, scene) in shown.iter().enumerate() {
            let book = &shelf[of[scene]];
            match books.last_mut() {
                Some(last) if last.book.id == book.id => last.steps.end = step + 1,
                _ => books.push(Stretch { steps: step..step + 1, book: book.clone() }),
            }
        }
        Self { only, order, shown, places, ends, books }
    }

    /// The line of the open project; made anew only after a change.
    pub fn of(ctx: &Context, cx: &mut Cx) -> Arc<Self> {
        #[derive(Clone)]
        struct Kept(LineKey, u64, Arc<Line>);
        let key = (cx.book.uid.clone(), *cx.revision, cx.nav.playhead.order, only(ctx, cx));
        let (id, now) = (Id::unique("story-line"), ctx.cumulative_frame_nr());
        // After a pause it may be another version of the same project.
        let kept = ctx.data(|d| d.get_temp::<Kept>(id)).filter(|k| k.0 == key && now <= k.1 + 1);
        let line = kept.map_or_else(|| Arc::new(Self::new(cx.book, key.2, key.3)), |k| k.2);
        ctx.data_mut(|d| d.insert_temp(id, Kept(key, now, line.clone())));
        line
    }

    /// The step the playhead is on, or the next one if it stands in a book that is not shown.
    fn step(&self, at: usize) -> Option<usize> {
        let last = self.places.len().checked_sub(1)?;
        Some(self.places.partition_point(|p| *p < at).min(last))
    }
    /// Where the scene of this step is in `order`.
    pub fn place(&self, step: usize) -> Option<usize> {
        self.places.get(step).copied()
    }
    /// The places in `order` that a span covers.
    pub fn reach(&self, span: &Span) -> Range<usize> {
        self.ends.covered(span).unwrap_or_default()
    }
    /// Whether a span holds in at least one of the shown scenes; what ends before it starts
    /// is hidden only once a single book or moment is looked at.
    pub fn touches(&self, span: &Span) -> bool {
        if self.only.is_none() {
            return true;
        }
        let reach = self.reach(span);
        self.places.get(self.places.partition_point(|p| *p < reach.start)).is_some_and(|p| *p < reach.end)
    }
    pub fn book_at(&self, step: usize) -> Option<&Shelved> {
        let i = self.books.partition_point(|b| b.steps.end <= step);
        self.books.get(i).map(|b| &b.book)
    }
}
type LineKey = (String, u64, Order, Option<NodeId>);

/// What to say where a span is edited if a scene at one of its ends was deleted.
pub fn cut(ends: &Ends, span: &Span) -> Option<&'static str> {
    if !ends.is_cut(span) {
        return None;
    }
    Some(match ends.covered(span) {
        Some(_) => tr(
            "A scene at one end was deleted. The nearest one that is left counts, until you choose another.",
        ),
        None => tr("Its scenes were deleted, so it has no place in the story. Choose others to give it one."),
    })
}

/// Whether only the current book of the series is shown, for this project.
fn alone(cx: &Cx) -> Id {
    Id::unique(("only one book", &cx.book.uid))
}
/// The book to which timeline, relations and map are limited.
fn only(ctx: &Context, cx: &mut Cx) -> Option<NodeId> {
    let alone = cx.book.is_series() && ctx.data(|d| d.get_temp(alone(cx))).unwrap_or(false);
    alone.then(|| cx.volume())
}
/// Limits timeline, relations and map to one book, or shows all of them.
pub fn limit(ctx: &Context, cx: &mut Cx, volume: Option<NodeId>) {
    if let Some(volume) = volume {
        cx.open_volume(volume);
    }
    ctx.data_mut(|d| d.insert_temp(alone(cx), volume.is_some()));
}

/// The story line and the scene of it that is now.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub line: Arc<Line>,
    /// Index into the shown scenes. `None` shows the whole story at once.
    pub now: Option<usize>,
    /// What was shown until now, while the screen still moves away from it.
    pub before: Option<usize>,
    /// How much of the way from there is done, up to 1.
    pub part: f32,
}
impl Default for Moment {
    fn default() -> Self {
        Self { line: Arc::default(), now: None, before: None, part: 1.0 }
    }
}
impl Moment {
    pub fn of(ctx: &Context, cx: &mut Cx) -> Self {
        let line = Line::of(ctx, cx);
        let now = cx.nav.playhead.at.and_then(|at| line.step(at));
        Self { line, now, ..Self::default() }
    }
    /// The moment with the movement towards it, the same for every screen.
    fn moving(ui: &Ui, cx: &mut Cx) -> Self {
        #[derive(Clone)]
        struct Seen {
            line: Arc<Line>,
            now: Option<usize>,
            before: Option<usize>,
            since: f64,
            frame: u64,
        }
        let mut moment = Self::of(ui.ctx(), cx);
        let (id, frame) = (Id::unique("story-moving"), ui.ctx().cumulative_frame_nr());
        let time = ui.input(|i| i.time);
        // On a screen that was just opened, and after a change of the book, nothing moves.
        let seen = ui.data(|d| d.get_temp::<Seen>(id));
        let mut seen =
            seen.filter(|s| frame <= s.frame + 1 && Arc::ptr_eq(&s.line, &moment.line)).unwrap_or(Seen {
                line: moment.line.clone(),
                now: moment.now,
                before: None,
                since: f64::MIN,
                frame,
            });
        if seen.now != moment.now {
            (seen.before, seen.now, seen.since) = (seen.now, moment.now, time);
        }
        seen.frame = frame;
        let part = ((time - seen.since) / GLIDE).clamp(0.0, 1.0) as f32;
        if part < 1.0 {
            ui.ctx().request_repaint();
            (moment.before, moment.part) = (seen.before, emath::easing::cubic_in_out(part));
        }
        ui.data_mut(|d| d.insert_temp(id, seen));
        moment
    }
    pub fn scene(&self) -> Option<NodeId> {
        self.line.shown.get(self.now?).copied()
    }
    /// Where between the scenes the story is while it moves on.
    pub fn light(&self) -> f32 {
        let now = self.now.unwrap_or_default() as f32;
        lerp(self.before.map_or(now, |b| b as f32)..=now, self.part)
    }
    /// The book of a series that is now.
    pub fn book(&self) -> Option<&Shelved> {
        self.line.book_at(self.now?)
    }
    /// The place of the current scene in the order of the whole story.
    pub fn place(&self) -> Option<usize> {
        self.line.places.get(self.now?).copied()
    }
}

/// Puts the playhead on a step of the line.
pub fn go_to(p: &mut Playhead, line: &Line, step: usize) {
    if let Some(place) = line.places.get(step.min(line.places.len().saturating_sub(1))) {
        (p.at, p.playing) = (Some(*place), false);
    }
}

/// Moves the playhead if it is playing. Returns the seconds until the next step.
fn advance(p: &mut Playhead, line: &Line, time: f64) -> Option<f64> {
    if !p.playing {
        return None;
    }
    let Some(step) = line.step(p.at.unwrap_or(0)) else {
        p.playing = false;
        return None;
    };
    if p.since == 0.0 || p.since > time {
        (p.at, p.since) = (Some(line.places[step]), time);
    } else if time - p.since >= PACE - 1e-6 {
        let Some(next) = line.places.get(step + 1) else {
            (p.playing, p.since) = (false, 0.0);
            return None;
        };
        (p.at, p.since) = (Some(*next), time);
    }
    Some(PACE - (time - p.since))
}

fn play_or_pause(p: &mut Playhead, line: &Line) {
    let (step, start) = (p.at.and_then(|at| line.step(at)), !p.playing);
    if start && step.is_none_or(|step| step + 1 >= line.shown.len()) {
        go_to(p, line, 0);
    }
    (p.playing, p.since) = (start && !line.shown.is_empty(), 0.0);
}
/// One scene on or back. A scene that is chosen because it was the moment goes along.
fn step_by(cx: &mut Cx, line: &Line, on: bool) {
    let p = &mut cx.nav.playhead;
    let step = p.at.and_then(|at| line.step(at));
    let to = if on { step.map_or(0, |s| s + 1) } else { step.unwrap_or(0).saturating_sub(1) };
    go_to(p, line, to);
    if step.is_some_and(|s| cx.nav.node == line.shown.get(s).copied()) {
        cx.nav.node = line.shown.get(to).copied().or(cx.nav.node);
    }
}

/// Space plays and pauses, the arrows go from scene to scene once a moment is shown.
fn keys(ui: &Ui, cx: &mut Cx, line: &Line) {
    let id = Id::unique("story-space");
    let elsewhere = ui.memory(|m| m.focused().is_some() || m.top_modal_layer().is_some());
    if elsewhere || line.shown.is_empty() || Popup::is_any_open(ui.ctx()) {
        return ui.data_mut(|d| _ = d.remove_temp::<bool>(id));
    }
    let (pressed, released, mouse) = ui.input(|i| {
        let plain = i.modifiers.is_none();
        (plain && i.key_pressed(Key::Space), i.key_released(Key::Space), i.pointer.any_down())
    });
    if pressed {
        ui.data_mut(|d| d.insert_temp(id, true));
    }
    if mouse {
        // Held down to move the picture with the mouse.
        ui.data_mut(|d| _ = d.remove_temp::<bool>(id));
    }
    if released && ui.data_mut(|d| d.remove_temp::<bool>(id)).is_some() {
        play_or_pause(&mut cx.nav.playhead, line);
    }
    if cx.nav.playhead.at.is_some() {
        for (key, on) in [(BACK, false), (ON, true)] {
            if ui.input_mut(|i| i.consume_shortcut(&key)) {
                step_by(cx, line, on);
            }
        }
    }
}

/// Shows the bar and returns the moment to show. Clicking a scene's name opens it.
pub fn bar(ui: &mut Ui, cx: &mut Cx) -> Moment {
    let line = Line::of(ui.ctx(), cx);
    keys(ui, cx, &line);
    if let Some(wait) = advance(&mut cx.nav.playhead, &line, ui.input(|i| i.time)) {
        ui.ctx().request_repaint_after_secs(wait as f32);
    }
    let (row, wide) = (vec2(ui.available_width(), 34.0), ui.available_width() > 860.0);
    ui.allocate_ui_with_layout(row, Layout::right_to_left(Align::Center), |ui| {
        ui.set_min_height(row.y);
        let before = Moment::of(ui.ctx(), cx);
        follow_menu(ui, cx, if wide { 170.0 } else { 140.0 });
        if let Some(order) = order_choice(ui, cx, wide) {
            // Stay on the same scene.
            let at = before.scene().and_then(|s| order.scenes(cx.book).iter().position(|o| *o == s));
            (cx.nav.playhead.order, cx.nav.playhead.at) = (order, at);
        }
        if cx.book.is_series() {
            let width = if row.x > 1060.0 { 210.0 } else { books::COMPACT };
            let shelf = shelf(cx.book);
            if let Some(new) =
                books::choose(ui, &cx.theme, tr("Books shown"), &shelf, before.line.only, true, width)
            {
                limit(ui.ctx(), cx, new);
            }
        }
        let line = Line::of(ui.ctx(), cx);
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.add_enabled_ui(!line.shown.is_empty(), |ui| controls(ui, cx, &line));
            name(ui, cx);
        });
    });
    Moment::moving(ui, cx)
}

fn controls(ui: &mut Ui, cx: &mut Cx, line: &Line) {
    let t = cx.theme;
    ui.spacing_mut().item_spacing.x = 4.0;
    if widgets::tool(ui, &t, icons::SKIP_BACK, tr("Previous scene"), Some(BACK), false).clicked() {
        step_by(cx, line, false);
    }
    let on = cx.nav.playhead.playing;
    let (icon, label) = if on {
        (icons::PAUSE, tr("Pause##button"))
    } else {
        (icons::PLAY, tr("Play##the story, scene by scene"))
    };
    if widgets::tool(ui, &t, icon, label, Some(PLAY), on).clicked() {
        play_or_pause(&mut cx.nav.playhead, line);
    }
    if widgets::tool(ui, &t, icons::SKIP_FORWARD, tr("Next scene"), Some(ON), false).clicked() {
        step_by(cx, line, true);
    }
    slider(ui, cx, line);
    let whole = cx.nav.playhead.at.is_none();
    if widgets::icon_button(ui, &t, icons::MAXIMIZE, tr("Show the whole story"), whole).clicked() {
        (cx.nav.playhead.at, cx.nav.playhead.playing) = (None, false);
    }
}

/// The scene of the moment, its book and which one it is, as far as there is room.
fn name(ui: &mut Ui, cx: &mut Cx) {
    let (t, moment) = (cx.theme, Moment::of(ui.ctx(), cx));
    let scene = moment.scene().and_then(|id| Some((id, cx.book.get(id)?)));
    let label = match scene {
        Some((_, n)) if n.title.trim().is_empty() => tr("Untitled scene"),
        Some((_, n)) => &n.title,
        None if moment.line.only.is_some() => tr("The whole book"),
        None => tr("The whole story"),
    };
    if let Some(book) = moment.book() {
        let (rect, r) = ui.allocate_exact_size(vec2(17.0, 26.0), Sense::hover());
        spine(ui, ui.painter(), &t, rect.left(), rect.center().y, book);
        r.widget_info(|| WidgetInfo::labeled(Role::Image, true, tr!("Now in {book}", book = book.name)));
        r.on_hover_text(&book.name);
    }
    if ui.available_width() < 60.0 {
        return;
    }
    if let Some(now) = moment.now {
        let place = tr!(
            "{n} of {all}##scene 3 of 12",
            n = widgets::number(now + 1),
            all = widgets::number(moment.line.shown.len())
        );
        ui.label(widgets::text(place, 12.0, 450.0, t.muted));
    }
    if ui.available_width() < 60.0 {
        return;
    }
    let sense = if scene.is_some() { Sense::click() } else { Sense::hover() };
    let r = ui.add(Label::new(widgets::text(label, 13.5, 600.0, t.text)).truncate().sense(sense));
    if let Some((id, _)) = scene {
        let r = r.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tr("Open in the editor"));
        if r.clicked() {
            cx.commands.push(crate::cx::Command::Write(id));
        }
    }
}

/// Story or reading order: both side by side, or a menu when there is little room.
fn order_choice(ui: &mut Ui, cx: &Cx, wide: bool) -> Option<Order> {
    let (t, mut order) = (cx.theme, cx.nav.playhead.order);
    let orders = [(Order::Story, "", tr("Story order")), (Order::Reading, "", tr("Reading order"))];
    let text = |s: &str| widgets::line(ui, widgets::text(s, 12.5, 600.0, t.text), f32::INFINITY).size().x;
    let both = orders.iter().map(|o| text(o.2) + 2.0 * ui.spacing().button_padding.x).sum::<f32>() + 8.0;
    if wide && both < 250.0 {
        // The surrounding row runs from right to left.
        let row = Layout::left_to_right(Align::Center);
        let changed = ui.allocate_ui_with_layout(vec2(both, 32.0), row, |ui| {
            widgets::segmented(ui, &t, &mut order, &orders)
        });
        return changed.inner.then_some(order);
    }
    let label = orders.iter().find(|o| o.0 == order).map_or("", |o| o.2);
    let width = dropdown_width(ui, label, 190.0) - DROPDOWN_ICON;
    let button = widgets::dropdown(ui, &t, "", tr("Order of the scenes"), label, width);
    let mut picked = None;
    widgets::menu(&button, 160.0, |ui| {
        for (o, _, label) in orders {
            if widgets::menu_choice(ui, &t, "", label, o == order).clicked() && o != order {
                picked = Some(o);
            }
        }
    });
    picked
}

fn slider(ui: &mut Ui, cx: &mut Cx, line: &Line) {
    let (t, count) = (cx.theme, line.shown.len());
    // Leaves room for the button beside it and the name of the scene, or of the whole.
    let name = [tr("The whole story"), tr("The whole book")]
        .map(|s| widgets::line(ui, widgets::text(s, 13.5, 600.0, t.text), f32::INFINITY).size().x);
    let room = ui.available_width() - 40.0;
    let width = (room * 0.55).min(room - name[0].max(name[1]) - 12.0).clamp(80.0, 380.0);
    let (rect, r) = ui.allocate_exact_size(vec2(width, 28.0), Sense::click_and_drag());
    let last = count.saturating_sub(1);
    let track = Rect::from_center_size(rect.center(), vec2(width - 16.0, 4.0));
    let x = |step: f32| track.left() + track.width() * (step / last.max(1) as f32).clamp(0.0, 1.0);
    let p = &mut cx.nav.playhead;
    if let Some(pos) = r.interact_pointer_pos().filter(|_| count > 0) {
        let part = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0);
        go_to(p, line, (part * last as f32).round() as usize);
    }
    if r.has_focus() {
        let by = ui.input(|i| i.num_presses(Key::ArrowRight) as i64 - i.num_presses(Key::ArrowLeft) as i64);
        if by != 0 {
            let step = p.at.and_then(|at| line.step(at)).unwrap_or(0) as i64 + by;
            go_to(p, line, step.clamp(0, last as i64) as usize);
        }
        let keys = EventFilter { horizontal_arrows: true, ..Default::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(r.id, keys));
    }
    let painter = ui.painter();
    let now = p.at.and_then(|at| line.step(at));
    let glide = if r.dragged() { 0.0 } else { GLIDE as f32 };
    let until = ui.ctx().animate_value_with_time(r.id, now.unwrap_or(0) as f32, glide);
    let until = if now.is_some() { x(until) } else { track.left() };
    painter.rect_filled(track, 2.0, t.line);
    if line.books.len() > 1 {
        // Every book in its colour, fuller where the story has been.
        for b in &line.books {
            let color = t.tint(b.book.color);
            let part =
                track.with_min_x(x(b.steps.start as f32 - 0.5)).with_max_x(x(b.steps.end as f32 - 0.5));
            painter.rect_filled(part, 0.0, mix(t.line, color, 0.45));
            painter.rect_filled(part.with_max_x(part.right().min(until).max(part.left())), 0.0, color);
        }
    } else {
        painter.rect_filled(track.with_max_x(until), 2.0, t.accent);
    }
    if count > 1 && track.width() / last as f32 > 5.0 {
        for i in 0..count {
            painter.circle_filled(pos2(x(i as f32), track.center().y), 2.0, t.faint);
        }
    }
    if now.is_some() {
        let ring = if r.has_focus() || r.hovered() { 8.0 } else { 7.0 };
        painter.circle(pos2(until, track.center().y), ring, t.accent, Stroke::new(2.0, t.raised));
    }
    r.widget_info(|| {
        WidgetInfo::slider(count > 0, now.map_or(0.0, |a| a as f64 + 1.0), tr("Moment of the story"))
    });
}

fn follow_menu(ui: &mut Ui, cx: &mut Cx, most: f32) {
    let t = cx.theme;
    let mut people: Vec<_> = cx
        .book
        .sheets
        .iter()
        .filter(|(_, s)| s.kind == SheetKind::Character)
        .map(|(id, s)| (*id, s.name.clone()))
        .collect();
    people.sort_by(|a, b| lang::compare(cx.book.language, &a.1, &b.1));
    let now = cx.nav.playhead.follow.and_then(|f| people.iter().find(|p| p.0 == f)).map(|p| p.1.clone());
    let label = now.as_deref().unwrap_or(tr("Everyone##instead of following one character"));
    // A long name is shortened, the word for all is not.
    let width = dropdown_width(ui, label, if now.is_none() { 220.0 } else { most });
    let button = widgets::dropdown(ui, &t, icons::ROUTE, tr("Follow a character"), label, width);
    widgets::menu(&button, 200.0, |ui| {
        if widgets::menu_choice(ui, &t, "", tr("Everyone##instead of following one character"), now.is_none())
            .clicked()
        {
            cx.nav.playhead.follow = None;
        }
        for (id, name) in &people {
            if widgets::menu_choice(ui, &t, "", name, cx.nav.playhead.follow == Some(*id)).clicked() {
                cx.nav.playhead.follow = Some(*id);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::sample;

    #[test]
    fn playing_goes_scene_by_scene_and_stops_at_the_end() {
        let line = Line { places: vec![0, 1, 2], ..Line::default() };
        let mut p = Playhead { playing: true, ..Default::default() };
        assert!(advance(&mut p, &line, 10.0).is_some());
        assert_eq!(p.at, Some(0));
        advance(&mut p, &line, 10.0 + PACE / 2.0);
        assert_eq!(p.at, Some(0));
        advance(&mut p, &line, 10.0 + PACE);
        advance(&mut p, &line, 10.0 + PACE * 2.0);
        assert_eq!((p.at, p.playing), (Some(2), true));
        assert_eq!(advance(&mut p, &line, 10.0 + PACE * 3.0), None);
        assert_eq!((p.at, p.playing), (Some(2), false));
        p.playing = true;
        assert_eq!(advance(&mut p, &Line::default(), 20.0), None, "a book without scenes");
        assert!(!p.playing);
    }

    #[test]
    fn one_book_or_all_of_a_series() {
        let mut b = sample::series();
        let scenes: Vec<_> = b.volumes().iter().map(|v| b.scenes_in(*v)).collect();
        let (two, reading) = (b.volumes()[1], Order::Reading);
        let all = Line::new(&b, reading, None);
        assert_eq!(all.shown, all.order);
        let steps: Vec<_> = all.books.iter().map(|b| b.steps.len()).collect();
        assert_eq!(steps, scenes.iter().map(Vec::len).collect::<Vec<_>>());
        assert_eq!(all.book_at(scenes[0].len()).unwrap().number, 2);

        let one = Line::new(&b, reading, Some(two));
        assert_eq!((&one.shown, one.books.len()), (&scenes[1], 1));
        // The playhead counts in the whole story, and stays inside of the book.
        let first = scenes[0].len();
        let mut p = Playhead { playing: true, order: reading, at: Some(first + 1), ..Default::default() };
        advance(&mut p, &one, 1.0);
        advance(&mut p, &one, 1.0 + PACE);
        assert_eq!(p.at, Some(first + 2));
        assert_eq!(one.step(0), Some(0), "from a book before it to its start");
        assert_eq!(one.step(all.order.len()), Some(one.shown.len() - 1));

        // A scene of the third book told before everything else.
        b.move_in_story(scenes[2][0], 0);
        let story = Line::new(&b, Order::Story, None);
        assert_eq!(story.books[0].book.number, 3);
        assert!(story.books.len() > 3);
        assert!(Line::new(&sample::book(), reading, None).books.is_empty());
    }
}
