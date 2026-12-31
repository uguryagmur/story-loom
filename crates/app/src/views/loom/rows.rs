//! The layers below each other: how high they are, their headings, which fold and move them,
//! and the scroll bar.

use super::{
    FrameData, LoomView, brief,
    brief::Mark,
    layer::{Layer, Stage},
    layers,
};
use crate::{cx::Cx, i18n::tr, icons, prefs::Prefs, widgets};
use eframe::egui::*;
use loom_core::story::Story;
use std::rc::Rc;

/// Height of a heading.
pub const STRIP: f32 = 28.0;
/// Space below a layer.
const SPACE: f32 = 10.0;
/// All of a folded layer.
const LINE: f32 = STRIP + 4.0;
/// Room below the last layer, for the signs that lie over it.
const FOOT: f32 = 40.0;
/// The least height of a body: a line of text.
const LEAST: f32 = 26.0;
/// Seconds a layer takes to fold, to move or to change its height.
const FOLD: f32 = 0.18;

pub struct Row {
    pub layer: Box<dyn Layer>,
    /// The revision of the book and the story it was prepared for.
    pub ready: Option<(u64, Rc<Story>)>,
    /// What it shows while it is folded, and the story that was made from.
    marks: Option<(u64, Rc<Story>, Vec<Mark>)>,
}
impl Row {
    pub fn is_ready(&self, revision: u64, story: &Rc<Story>) -> bool {
        self.ready.as_ref().is_some_and(|(r, s)| *r == revision && Rc::ptr_eq(s, story))
    }
    pub fn all() -> Vec<Self> {
        layers::all().into_iter().map(|layer| Self { layer, ready: None, marks: None }).collect()
    }
}

/// The place of a layer in this frame.
#[derive(Clone, Copy)]
pub struct Place {
    pub layer: usize,
    /// The top of its heading.
    pub top: f32,
    /// Its visible height, less than its own while it folds.
    pub tall: f32,
    /// How much of the folded form is seen, from 0 to 1.
    brief: f32,
}

/// The parts of the canvas in this frame.
pub struct Places {
    /// Column of names on the left.
    pub head: Rangef,
    /// Everything right of it.
    pub axis: Rangef,
    pub rows: Vec<Place>,
    /// Where the scrolled layers begin and end.
    pub low: Rangef,
    /// Height of all scrolled layers.
    long: f32,
}

/// A layer that is taken to another place by its heading. All are folded meanwhile, so that the
/// whole list is at hand.
pub struct Carry {
    layer: usize,
    /// Its place in the list, and where the mouse took it.
    slot: usize,
    from: f32,
    to: f32,
    /// Top of the folded list on the screen.
    top: f32,
    /// The mouse has let go; the layers unfold again.
    done: bool,
}
impl Carry {
    fn at(&self, count: usize) -> f32 {
        (self.slot as f32 + (self.to - self.from) / LINE).clamp(0.0, count.saturating_sub(1) as f32)
    }
}

/// Positions of the layers from top to bottom, as in the settings. A layer that they do not know
/// comes after the one it usually follows. The first stays where it is.
fn sorted(usual: &[&str], wanted: &[String]) -> Vec<usize> {
    let mut out = vec![0];
    for id in wanted {
        if let Some(i) = usual.iter().position(|u| u == id).filter(|i| !out.contains(i)) {
            out.push(i);
        }
    }
    for i in 1..usual.len() {
        if !out.contains(&i) {
            let before = out.iter().position(|o| *o == i - 1).map_or(1, |at| at + 1);
            out.insert(before, i);
        }
    }
    out
}

/// The list with one entry taken to another slot among those that are shown.
fn moved(list: &[usize], shown: &[usize], layer: usize, slot: usize) -> Vec<usize> {
    let mut out: Vec<usize> = list.iter().copied().filter(|l| *l != layer).collect();
    let others: Vec<usize> = shown.iter().copied().filter(|l| *l != layer).collect();
    let place = |other: usize| out.iter().position(|l| *l == other);
    let at = match (slot.checked_sub(1).and_then(|s| others.get(s)), others.first()) {
        (Some(above), _) => place(*above).map(|i| i + 1),
        (None, Some(first)) => place(*first),
        _ => None,
    };
    out.insert(at.unwrap_or(out.len()), layer);
    out
}

impl LoomView {
    pub(super) fn shows(prefs: &Prefs, layer: &dyn Layer) -> bool {
        !prefs.loom.hidden.contains(layer.about().id)
    }
    fn folded(prefs: &Prefs, layer: &dyn Layer) -> bool {
        prefs.loom.folded.contains(layer.about().id)
    }
    /// All layers from top to bottom, first the books.
    pub(super) fn order(&self, prefs: &Prefs) -> Vec<usize> {
        let ids: Vec<_> = self.rows.iter().map(|r| r.layer.about().id).collect();
        sorted(&ids, &prefs.loom.order)
    }
    /// Those that can be moved: without the books and what is switched off.
    fn shown(&self, prefs: &Prefs) -> Vec<usize> {
        let mut order = self.order(prefs);
        order.retain(|l| *l > 0 && Self::shows(prefs, &*self.rows[*l].layer));
        order
    }
    pub(super) fn fold(&mut self, cx: &mut Cx, layer: usize, on: bool) {
        let id = self.rows[layer].layer.about().id;
        if on {
            cx.prefs.loom.folded.insert(id.into());
        } else {
            cx.prefs.loom.folded.remove(id);
            self.seek = Some(layer);
        }
    }
    fn put(&mut self, cx: &mut Cx, layer: usize, slot: usize) {
        let order = moved(&self.order(cx.prefs), &self.shown(cx.prefs), layer, slot);
        let id = |l: &usize| self.rows[*l].layer.about().id.to_owned();
        cx.prefs.loom.order = order.iter().skip(1).map(id).collect();
        self.seek = Some(layer);
    }

    /// Puts the layers below each other. One that is switched on or off, or changes its
    /// height, takes the others along smoothly.
    pub(super) fn layout(&mut self, ui: &Ui, cx: &Cx, all: Rect, axis: Rangef) -> Places {
        let ctx = ui.ctx();
        // The books need no heading: they are the ruler for everything below.
        let ruler = self.rows[0].layer.height();
        let ruler = ctx.animate_value_with_time(Id::unique("loom-ruler"), ruler, FOLD);
        let first = Place { layer: 0, top: all.top() + 8.0, tall: ruler, brief: 0.0 };
        let from = first.top + ruler + SPACE;
        let low = Rangef::new(from - SPACE / 2.0, all.bottom());

        let held = self.carry.as_ref().is_some_and(|c| !c.done);
        let short = ctx.animate_bool_with_time(Id::unique("loom-carry"), held, FOLD);
        if !held && short == 0.0 {
            self.carry = None;
        }
        let mut order = self.order(cx.prefs);
        let count = self.shown(cx.prefs).len();
        if let Some(carry) = self.carry.as_ref().filter(|c| !c.done) {
            let slot = carry.at(count).round() as usize;
            order = moved(&order, &self.shown(cx.prefs), carry.layer, slot);
        }

        let (mut y, mut goal_y) = (from, from);
        let mut sought = None;
        let mut rows = vec![first];
        for layer in order.into_iter().skip(1) {
            let row = &self.rows[layer];
            let whole = STRIP + row.layer.height().max(LEAST) + SPACE;
            let folded = Self::folded(cx.prefs, &*row.layer);
            let goal = match Self::shows(cx.prefs, &*row.layer) {
                false => 0.0,
                true if folded => LINE,
                true => whole,
            };
            let tall = ctx.animate_value_with_time(Id::unique(("loom-fold", layer)), goal, FOLD);
            if self.seek == Some(layer) {
                sought = Some((goal_y, goal_y + goal));
            }
            goal_y += goal;
            if tall <= 0.5 {
                continue;
            }
            // The order glides, too: seen from its slot in the folded list.
            let slot = (rows.len() - 1) as f32;
            let own = self.carry.as_ref().filter(|c| c.layer == layer && !c.done);
            let at = own.map_or(slot, |c| c.at(count));
            let time = if own.is_some() || short == 0.0 { 0.0 } else { FOLD };
            let at = ctx.animate_value_with_time(Id::unique(("loom-slot", layer)), at, time);
            let mut place = Place { layer, top: y, tall, brief: 0.0 };
            y += tall;
            if folded || short > 0.0 {
                let open = ((tall - LINE) / (whole - LINE)).clamp(0.0, 1.0) * (1.0 - short);
                place.brief = (1.0 - 2.0 * open).max(0.0);
            }
            if let Some(carry) = &self.carry {
                place.top = lerp(place.top..=carry.top + at * LINE + self.down, short);
                place.tall = lerp(tall..=LINE, short);
            }
            place.tall = (place.tall - SPACE).max(place.tall.min(STRIP));
            rows.push(place);
        }

        let long = y - from + FOOT;
        let most = |long: f32| (long - low.span()).max(0.0);
        if let Some((top, bottom)) = sought {
            let end = (self.down).max(bottom + 8.0 - low.max).min(top - low.min - 2.0);
            let end = end.clamp(0.0, most(goal_y - from + FOOT));
            let part = 1.0 - (-ui.input(|i| i.stable_dt).min(0.05) * 16.0).exp();
            self.down += (end - self.down) * part;
            if (end - self.down).abs() < 0.5 && short == 0.0 {
                (self.down, self.seek) = (end, None);
            }
            ctx.request_repaint();
        } else {
            self.seek = None;
        }
        self.down = self.down.clamp(0.0, most(long));
        rows.iter_mut().skip(1).for_each(|r| r.top -= self.down);
        // Drawn last, it lies over the others.
        let carried = self.carry.as_ref().map(|c| c.layer);
        rows.sort_by_key(|r| Some(r.layer) == carried);
        Places { head: Rangef::new(all.left(), axis.min), axis, rows, low, long }
    }

    /// The line above a layer. A click folds the layer, dragging it takes the layer to another
    /// place; its options are on the right.
    pub(super) fn heading(&mut self, ui: &mut Ui, cx: &mut Cx, frame: &FrameData, place: &Place) {
        let (t, low, all) = (cx.theme, frame.layout.low, frame.all);
        let rect = Rect::from_min_size(pos2(all.left() + 6.0, place.top), vec2(all.width() - 20.0, STRIP));
        let seen = rect.intersect(Rect::from_x_y_ranges(rect.x_range(), low));
        if seen.height() <= 0.0 {
            return;
        }
        let about = self.rows[place.layer].layer.about();
        let folded = Self::folded(cx.prefs, &*self.rows[place.layer].layer);
        let builder = UiBuilder::new().id_salt((about.id, "heading")).max_rect(rect);
        ui.scope_builder(builder.layout(Layout::right_to_left(Align::Center)), |ui| {
            ui.set_clip_rect(ui.clip_rect().intersect(seen));
            let r = ui.interact(seen, ui.make_persistent_id("handle"), Sense::click_and_drag());
            r.widget_info(|| WidgetInfo::selected(Role::Button, true, !folded, about.name));
            let held = self.carry.as_ref().is_some_and(|c| !c.done && c.layer == place.layer);
            let lit = r.hovered() || r.has_focus();
            let p = ui.painter();
            if held {
                p.add(t.shadow(14).as_shape(rect, 8.0));
                p.rect(rect, 8.0, t.raised, Stroke::new(1.0, t.accent), StrokeKind::Inside);
            } else if lit && self.carry.is_none() {
                p.rect_filled(rect.shrink2(vec2(0.0, 1.0)), 8.0, t.hover);
            }
            if place.brief > 0.0 {
                self.brief(&p.with_clip_rect(p.clip_rect()), cx, frame, place);
            }
            let y = rect.center().y;
            let sign = |x: f32, icon: &str, size: f32, color: Color32| {
                p.text(pos2(x, y), Align2::CENTER_CENTER, icon, FontId::proportional(size), color);
            };
            if lit || held {
                sign(rect.left() + 3.0, icons::GRIP_VERTICAL, 10.0, t.faint);
            }
            sign(all.left() + 19.0, about.icon, 14.0, t.accent);
            let left = all.left() + 34.0;
            let room = if place.brief > 0.0 { frame.layout.axis.min - left - 24.0 } else { 260.0 };
            let name = widgets::line(ui, widgets::text(about.name, 13.0, 650.0, t.text), room);
            let end = left + name.size().x;
            widgets::paint_line(ui, left, y, name);
            let arrow = if folded { icons::CHEVRON_RIGHT } else { icons::CHEVRON_DOWN };
            sign(end + 11.0, arrow, 12.0, if lit { t.accent } else { t.faint });

            self.carry_by(ui, cx, &r, place, low);
            if r.clicked() {
                self.fold(cx, place.layer, !folded);
            }
            r.context_menu(|ui| self.heading_menu(ui, cx, place.layer, folded));
            if self.carry.is_none() {
                r.on_hover_cursor(CursorIcon::PointingHand).on_hover_ui(|ui| {
                    ui.set_max_width(270.0);
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(widgets::text(about.hint, 12.5, 400.0, t.text));
                    let how = tr("Click to fold or unfold. Drag it up or down to move the layer.");
                    ui.label(widgets::text(how, 11.5, 400.0, t.muted));
                });
            }
            if !folded && self.carry.is_none() {
                self.rows[place.layer].layer.tools(ui, cx);
            }
        });
    }

    fn brief(&mut self, p: &Painter, cx: &Cx, frame: &FrameData, place: &Place) {
        let row = &mut self.rows[place.layer];
        let Some((revision, story)) = row.ready.clone().filter(|r| std::ptr::eq(&*r.1, frame.story)) else {
            return;
        };
        if row.marks.as_ref().is_none_or(|(r, s, _)| *r != revision || !Rc::ptr_eq(s, &story)) {
            row.marks = Some((revision, story.clone(), row.layer.brief(&story, cx)));
        }
        let y = Rangef::new(place.top, place.top + STRIP);
        let stage = frame.stage_at(y, y.intersection(frame.layout.low));
        if let Some((.., marks)) = &row.marks {
            brief::draw(&p.with_clip_rect(stage.clip), &stage, marks, place.brief);
        }
    }

    fn carry_by(&mut self, ui: &Ui, cx: &mut Cx, r: &Response, place: &Place, low: Rangef) {
        let y = r.interact_pointer_pos().map(|p| p.y);
        let shown = self.shown(cx.prefs);
        if let (true, Some(from)) = (r.drag_started(), ui.input(|i| i.pointer.press_origin())) {
            let slot = shown.iter().position(|l| *l == place.layer).unwrap_or(0);
            let most = low.max - shown.len() as f32 * LINE - 4.0;
            let top = (place.top - slot as f32 * LINE).min(most).max(low.min + 4.0);
            self.carry = Some(Carry { layer: place.layer, slot, from: from.y, to: from.y, top, done: false });
        }
        let Some(carry) = self.carry.as_mut().filter(|c| c.layer == place.layer && !c.done) else { return };
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            carry.done = true;
            ui.ctx().stop_dragging();
        } else if let (true, Some(y)) = (r.dragged(), y) {
            carry.to = y;
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else {
            carry.done = true;
            let (old, slot) = (carry.slot, carry.at(shown.len()).round() as usize);
            if slot != old {
                self.put(cx, place.layer, slot);
            }
        }
    }

    fn heading_menu(&mut self, ui: &mut Ui, cx: &mut Cx, layer: usize, folded: bool) {
        let t = cx.theme;
        ui.set_min_width(200.0);
        ui.spacing_mut().item_spacing.y = 1.0;
        let shown = self.shown(cx.prefs);
        let slot = shown.iter().position(|l| *l == layer).unwrap_or(0);
        let mut item = |icon, label| widgets::menu_item(ui, &t, icon, label, None).clicked();
        if folded && item(icons::CHEVRON_DOWN, tr("Unfold this layer")) {
            self.fold(cx, layer, false);
        }
        if !folded && item(icons::CHEVRON_RIGHT, tr("Fold to one line")) {
            self.fold(cx, layer, true);
        }
        if slot > 0 && item(icons::ARROW_UP, tr("Move up")) {
            self.put(cx, layer, slot - 1);
        }
        if slot + 1 < shown.len() && item(icons::ARROW_DOWN, tr("Move down")) {
            self.put(cx, layer, slot + 1);
        }
        if item(icons::EYE_OFF, tr("Hide this layer")) {
            self.switch_layer(cx, layer, false);
        }
        if shown.len() > 1 && item(icons::EYE, tr("Show only this layer")) {
            self.only_layer(cx, layer);
        }
        if !cx.prefs.loom.hidden.is_empty() && item(icons::LAYERS, tr("Show all layers")) {
            cx.prefs.loom.hidden.clear();
        }
    }

    pub(super) fn scroll_bar(&mut self, ui: &Ui, frame: &FrameData) {
        let (view, long) = (frame.layout.low, frame.layout.long);
        if long <= view.span() + 0.5 || self.carry.is_some() {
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
            self.seek = None;
        }
        let t = &frame.t;
        let color = if r.hovered() || r.dragged() { t.muted } else { t.faint.gamma_multiply(0.55) };
        ui.painter().rect_filled(rect, 3.0, color);
    }
}

impl FrameData<'_> {
    /// The room of a layer, or `None` if it is switched off, folded or out of sight.
    pub fn stage(&self, layer: usize, rows: &[Row]) -> Option<Stage<'_>> {
        let place = self.layout.rows.iter().find(|p| p.layer == layer)?;
        // One that has not followed a change of the book yet waits off screen.
        rows[layer].ready.as_ref().filter(|r| std::ptr::eq(&*r.1, self.story))?;
        let (strip, least) = if layer == 0 { (0.0, 0.0) } else { (STRIP, LEAST) };
        let top = place.top + strip;
        let y = Rangef::new(top, top + rows[layer].layer.height().max(least));
        let view = if layer == 0 { self.all.y_range() } else { self.layout.low };
        let seen = Rangef::new(y.min.max(view.min), y.max.min(view.max).min(place.top + place.tall));
        (seen.span() > 0.5).then(|| self.stage_at(y, seen))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const USUAL: [&str; 5] = ["books", "notes", "plots", "people", "places"];

    #[test]
    fn unknown_and_missing_layers_do_not_matter() {
        let sorted =
            |wanted: &[&str]| sorted(&USUAL, &wanted.iter().map(|w| w.to_string()).collect::<Vec<_>>());
        assert_eq!(sorted(&[]), [0, 1, 2, 3, 4]);
        assert_eq!(sorted(&["places", "people", "plots", "notes"]), [0, 4, 3, 2, 1]);
        assert_eq!(
            sorted(&["people", "weather", "notes", "people"]),
            [0, 3, 4, 1, 2],
            "new ones find a place"
        );
        assert_eq!(sorted(&["books", "places"]), [0, 1, 2, 3, 4]);
    }

    #[test]
    fn a_layer_moves_among_those_that_are_shown() {
        let list = [0, 1, 2, 3, 4];
        assert_eq!(moved(&list, &[1, 2, 3, 4], 4, 0), [0, 4, 1, 2, 3]);
        assert_eq!(moved(&list, &[1, 2, 3, 4], 1, 3), [0, 2, 3, 4, 1]);
        assert_eq!(moved(&list, &[1, 2, 3, 4], 2, 1), list);
        assert_eq!(moved(&list, &[1, 4], 4, 0), [0, 4, 1, 2, 3], "past those that are hidden");
        assert_eq!(moved(&list, &[1, 4], 1, 1), [0, 2, 3, 4, 1]);
        assert_eq!(moved(&list, &[3], 3, 0), [0, 1, 2, 4, 3], "alone");
    }
}
