//! Drawing the notes: soft bands and pins; important ones carry a golden star.

use super::{CROWD, Notes, ROW, pack::Item, pack::Part};
use crate::{
    cx::Cx,
    i18n::tr,
    icons,
    theme::{self, BRAND_GOLD, BRAND_GREEN},
    tree,
    views::loom::{
        layer::{Layer, Stage, Target},
        layers::places::line,
    },
    widgets,
};
use eframe::egui::*;
use loom_core::StoryNoteId;
use std::ops::Range;

const BAND: f32 = 20.0;
const PIN: f32 = 17.0;
/// The golden end of an important note.
const CAP: f32 = 19.0;
/// The least width of a mark when zoomed far out.
const MARK: f32 = 4.0;
const GRIP: f32 = 7.0;

/// Where a note is in this frame.
pub struct Spot {
    pub item: usize,
    /// The band or pin.
    pub rect: Rect,
    /// Free space right of it, up to the next note.
    room: f32,
    /// What reacts to the mouse: the mark and the title beside it.
    pub touch: Rect,
    pin: bool,
}
impl Spot {
    /// What the mouse takes hold of.
    pub fn part(&self, x: f32) -> Part {
        let (inside, outside) =
            if self.pin { (-5.0, 13.0) } else { (GRIP.min(self.rect.width() / 4.0), 4.0) };
        if x < self.rect.left() + inside && x > self.rect.left() - outside {
            Part::From
        } else if x > self.rect.right() - inside && x < self.rect.right() + outside {
            Part::Until
        } else {
            Part::Whole
        }
    }
}

/// A rough width, to leave room for a title before it is laid out.
fn guess(title: &str) -> f32 {
    title.chars().count() as f32 * 6.4 + 8.0
}

impl Notes {
    fn scenes<'a>(&'a self, item: &'a Item) -> &'a Range<usize> {
        self.drag.as_ref().filter(|d| Some(d.note) == item.id).map_or(&item.scenes, |d| &d.new)
    }

    fn mark(&self, stage: &Stage, item: &Item) -> (Rect, bool) {
        let scenes = self.scenes(item);
        let y = stage.body.top() + (item.row as f32 + 0.5) * ROW;
        let cells = stage.axis.cells(scenes);
        if item.is_pin() && scenes.len() == 1 {
            return (Rect::from_center_size(pos2(cells.center(), y), Vec2::splat(PIN)), true);
        }
        let mut x = cells.shrink((stage.axis.scale * 0.05).min(1.5));
        if x.span() < MARK {
            x = Rangef::point(x.center()).expand(MARK / 2.0);
        }
        // An open end reaches out into the margin.
        x.min -= if item.open[0] && scenes.start == 0 { 10.0 } else { 0.0 };
        x.max += if item.open[1] && scenes.end == stage.story.scenes.len() { 10.0 } else { 0.0 };
        (Rect::from_x_y_ranges(x, Rangef::point(y).expand(BAND / 2.0)), false)
    }

    /// The notes on screen.
    pub(super) fn spots(&self, stage: &Stage) -> Vec<Spot> {
        let items = &self.packed.items;
        let mut spots: Vec<Spot> = vec![];
        // From right to left, so that the free space beside each one is known.
        let mut next: Option<(usize, f32)> = None;
        for (at, item) in items.iter().enumerate().rev() {
            let (mut rect, pin) = self.mark(stage, item);
            let end = next.filter(|n| n.0 == item.row).map_or(stage.axis.x(stage.axis.len()) + 12.0, |n| n.1);
            next = Some((item.row, rect.left()));
            if pin && rect.right() > end {
                let size = (2.0 * (end - rect.center().x)).clamp(MARK + 1.0, PIN);
                rect = Rect::from_center_size(rect.center(), Vec2::splat(size));
            }
            let room = (end - rect.right() - 10.0).max(0.0);
            let beside =
                if pin || rect.width() < guess(&item.title) { guess(&item.title).min(room) } else { 0.0 };
            let beside = if beside < 34.0 { 2.0 } else { beside };
            let mut touch = rect.expand2(vec2(2.0, 1.0));
            touch.max.x = rect.right() + beside;
            touch.min.x -= if pin && rect.width() == PIN { 11.0 } else { 0.0 };
            if touch.x_range().intersects(stage.clip.x_range()) {
                spots.push(Spot { item: at, rect, room, touch, pin });
            }
        }
        spots.reverse();
        spots
    }

    /// The numbers below the rows, with the notes behind them.
    pub(super) fn chips(&self, stage: &Stage) -> Vec<(Rect, Vec<StoryNoteId>)> {
        let mut chips: Vec<(Rect, Vec<StoryNoteId>)> = vec![];
        let y = stage.body.top() + self.packed.rows as f32 * ROW + CROWD / 2.0 - 1.0;
        for crowd in &self.packed.crowds {
            let cells = stage.axis.cells(&crowd.scenes);
            let seen = cells.intersection(stage.clip.x_range());
            if seen.span() < 0.0 {
                continue;
            }
            let rect = Rect::from_center_size(pos2(seen.center(), y), vec2(32.0, 17.0));
            match chips.last_mut().filter(|c| c.0.right() + 2.0 > rect.left()) {
                Some(c) => c.1.extend(&crowd.notes),
                None => chips.push((rect, crowd.notes.clone())),
            }
        }
        chips
    }

    pub(super) fn draw(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        let t = &stage.t;
        if self.packed.items.is_empty() {
            let hint = if self.count == [0, 0] { self.empty() } else { tr("No important notes here.") };
            let at = pos2(stage.body.left() + 14.0, stage.body.top() + ROW / 2.0);
            p.text(at, Align2::LEFT_CENTER, hint, FontId::proportional(13.0), t.muted);
            return;
        }
        // How many scenes in focus come before each one: long notes ask for many of them.
        let lit: Option<Vec<u32>> = (!stage.focus.is_everything()).then(|| {
            let mut sum = 0;
            let count = |i| {
                sum += u32::from(i > 0 && stage.focus.has(i - 1));
                sum
            };
            (0..=stage.story.scenes.len()).map(count).collect()
        });
        let light = |s: &Range<usize>| match &lit {
            Some(sum) if sum[s.end] == sum[s.start] => stage.focus.scene(s.start),
            _ => 1.0,
        };
        let edited = self.window.as_ref().map(|w| w.note);
        let mut spots = self.spots(stage);
        let on_top = |item: &Item| {
            edited == Some(item.id) || self.drag.as_ref().is_some_and(|d| Some(d.note) == item.id)
        };
        spots.sort_by_key(|s| {
            let item = &self.packed.items[s.item];
            (on_top(item), item.important)
        });
        for spot in &spots {
            let item = &self.packed.items[spot.item];
            let target = item.id.map(Target::Note);
            let selected = target.is_some() && stage.selected == target || edited == Some(item.id);
            let active = on_top(item) || target.is_some() && stage.hovered == target;
            if selected || active {
                self.reach(p, stage, item);
            }
            let look = Look { light: light(self.scenes(item)), selected, active };
            if spot.pin {
                pin(p, stage, spot, item, &look);
            } else {
                band(p, stage, spot, item, &look);
            }
            if selected || active {
                grips(p, stage, spot, item);
            }
        }
        self.pulled(p, cx, stage);
    }

    /// The stretch of the story that a note is about, through the whole layer.
    fn reach(&self, p: &Painter, stage: &Stage, item: &Item) {
        let cells = stage.axis.cells(self.scenes(item));
        let color = stage.t.tint(item.color);
        let band = Rect::from_x_y_ranges(cells, stage.body.y_range());
        p.rect_filled(band, 0.0, color.gamma_multiply(0.09));
        for x in [cells.min, cells.max] {
            p.vline(x, stage.body.y_range(), Stroke::new(1.0, color.gamma_multiply(0.45)));
        }
    }

    /// While a note is pulled: from which scene until which one.
    fn pulled(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        let Some(drag) = &self.drag else { return };
        let whole = drag.part == Part::Whole;
        p.ctx().set_cursor_icon(if whole { CursorIcon::Grabbing } else { CursorIcon::ResizeHorizontal });
        // What the mouse did in this frame is drawn in the next one.
        p.ctx().request_repaint();
        let Some(item) = self.packed.items.iter().find(|i| i.id == Some(drag.note)) else { return };
        let name = |at: usize| tree::name(cx.book, stage.story.scenes[at].id, None);
        let (first, last) = (drag.new.start, drag.new.end - 1);
        let text = if first == last { name(first) } else { format!("{}  –  {}", name(first), name(last)) };
        let t = &stage.t;
        let text = line(p, widgets::text(text, 12.0, 500.0, t.text), 420.0);
        let rect = self.mark(stage, item).0;
        let x = if drag.part == Part::Until { rect.right() } else { rect.left() };
        let size = text.size() + vec2(18.0, 10.0);
        let most = (stage.clip.right() - size.x - 6.0).max(stage.clip.left());
        let at = pos2((x - size.x / 2.0).clamp(stage.clip.left(), most), rect.bottom() + 6.0);
        let above = p.ctx().layer_painter(LayerId::new(Order::Tooltip, Id::unique("note-pulled")));
        let tag = Rect::from_min_size(at, size);
        above.add(t.shadow(12).as_shape(tag, 7.0));
        above.rect(tag, 7.0, t.raised, Stroke::new(1.0, t.line), StrokeKind::Inside);
        above.galley(at + vec2(9.0, 5.0), text, t.text);
    }
}

struct Look {
    light: f32,
    selected: bool,
    active: bool,
}

fn star(p: &Painter, at: Pos2, size: f32, color: Color32) {
    p.text(at, Align2::CENTER_CENTER, icons::STAR, FontId::proportional(size), color);
}

fn band(p: &Painter, stage: &Stage, spot: &Spot, item: &Item, look: &Look) {
    let (t, rect) = (&stage.t, spot.rect);
    let tint = t.tint(item.color);
    let dim = |c: Color32| stage.dimmed(c, look.light);
    let strong = match (item.important, look.active) {
        (true, _) => 0.38,
        (false, true) => 0.32,
        (false, false) => 0.22,
    };
    let fill = theme::mix(t.raised, tint, strong + if t.dark() { 0.06 } else { 0.0 });
    let round = |on: bool| if on { (rect.width() / 3.0).min(6.0) as u8 } else { 0 };
    let [from, until] = item.open.map(|open| round(!open));
    let corners = CornerRadius { nw: from, sw: from, ne: until, se: until };
    if rect.width() < 9.0 {
        // Far away only a mark is left: gold for the important ones.
        let color = if item.important { BRAND_GOLD } else { theme::mix(t.bg, tint, 0.6) };
        p.rect_filled(rect.shrink2(vec2(0.0, 2.0)), corners, dim(color));
        return;
    }
    p.rect_filled(rect, corners, dim(fill));
    let mut inside = rect.shrink2(vec2(9.0, 0.0));
    if item.important {
        // The star stays in sight, too.
        let left = rect.left().max(stage.clip.left()).min(rect.right() - CAP).max(rect.left());
        let cap = Rect::from_x_y_ranges(left..=rect.right().min(left + CAP), rect.y_range());
        let right = if rect.width() <= CAP { corners.ne } else { 0 };
        p.rect_filled(cap, CornerRadius { ne: right, se: right, ..corners }, dim(BRAND_GOLD));
        if rect.width() > 14.0 {
            star(p, cap.center(), 11.5, dim(BRAND_GREEN));
        }
        inside.min.x = cap.right() + 7.0;
    } else {
        let edge = rect.with_max_x(rect.left() + 3.0);
        p.rect_filled(edge, CornerRadius { ne: 0, se: 0, ..corners }, dim(tint));
    }
    if look.selected {
        p.rect_stroke(rect, corners, Stroke::new(2.0, t.accent), StrokeKind::Inside);
    } else {
        let edge = tint.gamma_multiply(if item.important { 0.7 } else { 0.3 });
        p.rect_stroke(rect, corners, Stroke::new(1.0, dim(edge)), StrokeKind::Inside);
    }

    let ink = dim(t.text);
    let title = |width: f32| line(p, title(item, ink), width);
    let whole = title(f32::INFINITY);
    let y = rect.center().y - whole.size().y / 2.0;
    // The title stays in sight while the band reaches out of the window.
    let seen =
        Rangef::new(inside.left().max(stage.clip.left() + 8.0), inside.right().min(stage.clip.right() - 8.0));
    if whole.size().x <= seen.span() {
        p.galley(pos2(seen.min, y), whole, ink);
    } else if spot.room > whole.size().x || spot.room > seen.span().max(70.0) {
        p.galley(pos2(rect.right() + 7.0, y), title(spot.room), ink);
    } else if seen.span() > 26.0 {
        p.galley(pos2(seen.min, y), title(seen.span()), ink);
    }
}

fn pin(p: &Painter, stage: &Stage, spot: &Spot, item: &Item, look: &Look) {
    let (t, at) = (&stage.t, spot.rect.center());
    let dim = |c: Color32| stage.dimmed(c, look.light);
    let radius = spot.rect.width() / 2.0;
    let tint = dim(t.tint(item.color));
    p.circle_filled(at, radius, if item.important { dim(BRAND_GOLD) } else { tint });
    if radius > 6.0 {
        if item.important {
            p.circle_stroke(at, radius + 1.5, Stroke::new(1.5, tint));
            star(p, at, 11.0, dim(BRAND_GREEN));
        } else {
            p.text(at, Align2::CENTER_CENTER, icons::PIN, FontId::proportional(10.0), dim(t.raised));
        }
    }
    if look.selected {
        p.circle_stroke(at, radius + 3.5, Stroke::new(2.0, t.accent));
    }
    if spot.room > 34.0 {
        let ink = dim(t.text);
        let title = line(p, title(item, ink), spot.room.min(260.0));
        p.galley(pos2(spot.rect.right() + 7.0, at.y - title.size().y / 2.0), title, ink);
    }
}

fn title(item: &Item, ink: Color32) -> RichText {
    let title = if item.id.is_none() { tr("New note") } else { &item.title };
    widgets::text(title, 12.0, if item.important { 620.0 } else { 480.0 }, ink)
}

/// Small handles at both ends show that a note can be stretched.
fn grips(p: &Painter, stage: &Stage, spot: &Spot, item: &Item) {
    if spot.rect.width() < 14.0 || item.id.is_none() {
        return;
    }
    let out = if spot.pin { 7.0 } else { 0.0 };
    for x in [spot.rect.left() - out, spot.rect.right() + out] {
        let grip = Rect::from_center_size(pos2(x, spot.rect.center().y), vec2(4.0, 12.0));
        p.rect(grip, 2.0, stage.t.raised, Stroke::new(1.0, stage.t.accent), StrokeKind::Outside);
    }
}
