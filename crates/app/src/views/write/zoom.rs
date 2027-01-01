//! How large the text is looked at: the slider below it, and the percentage in focus mode.

use crate::{
    app::keys::{ZOOM_IN, ZOOM_OUT},
    cx::Cx,
    i18n::{number, tr},
    icons,
    prefs::ZOOM,
    theme::Theme,
    widgets,
};
use eframe::egui::{accesskit::Action, *};

const GLASS: f32 = 18.0;
const BUTTON: f32 = 20.0;
/// For "300 %" in every language.
const PERCENT: f32 = 42.0;
/// What always stays: minus, plus and the percentage.
const BUTTONS: f32 = 2.0 * BUTTON + PERCENT;
const FIXED: f32 = GLASS + BUTTONS;
/// Of the slider. With less than the least it goes away, and then the magnifier.
const WIDEST: f32 = 96.0;
const LEAST: f32 = 48.0;
/// Between the slider and the buttons: half of its knob has to fit, too.
const SIDE: f32 = 7.0;
/// So near to the mark the slider jumps to it.
const SNAP: f32 = 4.0;

/// The width of everything. `free` is the room beside the words of the scene and of today.
pub fn width(free: f32) -> f32 {
    match free - FIXED {
        slider if slider >= LEAST => FIXED + slider.min(WIDEST),
        0.0.. => FIXED,
        _ => BUTTONS,
    }
}

/// Magnifier, minus, slider, plus and the percentage. Returns whether the mouse has done something.
pub fn ui(ui: &mut Ui, cx: &mut Cx, rect: Rect) -> bool {
    let t = cx.theme;
    let prefs = &mut cx.prefs.editor;
    let y = rect.center().y;
    let mut left = rect.left();
    if rect.width() >= FIXED {
        let glass = pos2(left + 7.0, y + 1.0);
        ui.painter().text(glass, Align2::CENTER_CENTER, icons::SEARCH, FontId::proportional(13.0), t.muted);
        left += GLASS;
    }
    let mut done = false;
    let end = rect.right() - PERCENT;
    for (x, larger) in [(left, false), (end - BUTTON, true)] {
        let place = Rect::from_min_size(pos2(x, rect.top()), vec2(BUTTON, rect.height()));
        let r = button(ui, &t, place, larger, prefs.can_step(larger));
        if r.clicked() {
            prefs.step_zoom(larger);
            done = true;
        }
    }
    let line = Rangef::new(left + BUTTON, end - BUTTON);
    if line.span() >= LEAST {
        let mut zoom = prefs.zoom;
        done |= slider(ui, &t, Rect::from_x_y_ranges(line, rect.y_range()), &mut zoom, prefs.percent());
        if zoom != prefs.zoom {
            prefs.set_zoom(zoom);
        }
    }

    let place = rect.with_min_x(end);
    let r = ui.interact(place, ui.scope_id().with("zoom-percent"), Sense::click());
    let words = percent(prefs.percent());
    let name = tr!("Zoom {percent}, back to 100 %##a button; the zoom of the text", percent = words);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
    ring(ui, &t, &r);
    let color = if r.hovered() { t.text } else { t.muted };
    let words = widgets::line(ui, widgets::text(words, 12.0, 450.0, color), PERCENT);
    widgets::paint_line(ui, rect.right() - words.size().x, y, words);
    let r = r.on_hover_text(tr("Back to 100 %"));
    if r.clicked() {
        prefs.set_zoom(1.0);
        done = true;
    }
    done && ui.input(|i| i.pointer.any_released())
}

fn percent(n: usize) -> String {
    tr!("{n} %", n = number(n))
}
/// Around what the keyboard is on.
fn ring(ui: &Ui, t: &Theme, r: &Response) {
    if r.has_focus() {
        ui.painter().rect_stroke(r.rect, 5.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
}

fn button(ui: &mut Ui, t: &Theme, place: Rect, larger: bool, possible: bool) -> Response {
    let (name, key) = match larger {
        true => (tr("Zoom in"), ZOOM_IN),
        false => (tr("Zoom out"), ZOOM_OUT),
    };
    let sense = if possible { Sense::click() } else { Sense::hover() };
    let r = ui.interact(place, ui.scope_id().with(("zoom", larger)), sense);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, possible, name));
    if possible && r.hovered() {
        ui.painter().rect_filled(place, 5.0, t.hover);
    }
    ring(ui, t, &r);
    let color = match possible {
        false => t.faint.gamma_multiply(0.5),
        true if r.hovered() => t.text,
        true => t.muted,
    };
    let (c, stroke) = (place.center(), Stroke::new(1.4, color));
    ui.painter().hline(c.x - 4.5..=c.x + 4.5, c.y, stroke);
    if larger {
        ui.painter().vline(c.x, c.y - 4.5..=c.y + 4.5, stroke);
    }
    r.on_hover_text(format!("{name}  {}", widgets::keys(ui.ctx(), &key)))
}

/// The usual size is in the middle, as writers know it from Word.
fn part_of(zoom: f32) -> f32 {
    let end = if zoom < 1.0 { 1.0 - ZOOM.start() } else { ZOOM.end() - 1.0 };
    0.5 + (zoom - 1.0) / end * 0.5
}
fn zoom_at(part: f32) -> f32 {
    let end = if part < 0.5 { 1.0 - ZOOM.start() } else { ZOOM.end() - 1.0 };
    1.0 + (part.clamp(0.0, 1.0) - 0.5) * 2.0 * end
}

/// Returns whether the mouse let go of it.
fn slider(ui: &mut Ui, t: &Theme, place: Rect, zoom: &mut f32, now: usize) -> bool {
    let r = ui.interact(place, ui.scope_id().with("zoom-slider"), Sense::click_and_drag());
    let line = place.x_range().shrink(SIDE);
    let held = r.is_pointer_button_down_on();
    if let Some(p) = r.interact_pointer_pos().filter(|_| held) {
        let near = (p.x - line.center()).abs() <= SNAP;
        *zoom = if near { 1.0 } else { zoom_at((p.x - line.min) / line.span()) };
    }
    let mut steps = 0;
    if r.has_focus() {
        let filter = EventFilter { horizontal_arrows: true, ..EventFilter::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(r.id, filter));
        let count = |i: &mut InputState, key| i.count_and_consume_key(Modifiers::NONE, key) as i32;
        steps = ui.input_mut(|i| count(i, Key::ArrowRight) - count(i, Key::ArrowLeft));
    }
    let asked = |action| ui.input(|i| i.num_accesskit_action_requests(r.id, action)) as i32;
    steps += asked(Action::Increment) - asked(Action::Decrement);
    if steps != 0 {
        *zoom = (now as f32 + steps as f32 * 10.0) / 100.0;
    }
    r.widget_info(|| WidgetInfo::slider(true, now as f64, tr("Zoom of the text")));
    ui.ctx().accesskit_node_builder(r.id, |node| {
        node.set_min_numeric_value(f64::from(*ZOOM.start()) * 100.0);
        node.set_max_numeric_value(f64::from(*ZOOM.end()) * 100.0);
        node.set_numeric_value_step(10.0);
        node.add_action(Action::Increment);
        node.add_action(Action::Decrement);
    });

    let (p, y) = (ui.painter(), place.center().y);
    let x = lerp(line.min..=line.max, part_of(zoom.clamp(*ZOOM.start(), *ZOOM.end())));
    p.hline(line, y, Stroke::new(2.0, t.line));
    p.vline(line.center(), y - 4.0..=y + 4.0, Stroke::new(1.0, t.faint));
    let lively = held || r.hovered();
    let size = if lively { 5.5 } else { 4.5 };
    p.circle(pos2(x, y), size, if lively { t.accent } else { t.muted }, Stroke::new(1.5, t.panel));
    ring(ui, t, &r);
    let hint = format!("{}  {}", tr("Zoom of the text"), percent(now));
    let over = r.drag_stopped() || r.clicked();
    r.on_hover_text(hint);
    over
}

/// In focus mode there is no line below the text: the percentage comes up while she zooms.
#[derive(Default)]
pub struct Glimpse {
    /// The percentage of the last frame, and when it changed.
    seen: Option<usize>,
    since: Option<f64>,
}

/// Seconds it stays, and the part of them in which it fades.
const STAY: f64 = 1.3;
const FADE: f64 = 0.25;

impl Glimpse {
    pub fn look(&mut self, ui: &Ui, cx: &Cx) {
        let now = cx.prefs.editor.percent();
        if self.seen.replace(now).is_some_and(|seen| seen != now) {
            self.since = Some(ui.input(|i| i.time));
        }
    }
    pub fn ui(&mut self, ui: &mut Ui, t: &Theme, middle: Pos2) {
        let (Some(since), Some(seen)) = (self.since, self.seen) else { return };
        let left = STAY - (ui.input(|i| i.time) - since);
        if left <= 0.0 {
            self.since = None;
            return;
        }
        let words = percent(seen);
        let line = widgets::line(ui, widgets::text(&words, 13.0, 600.0, t.text), 100.0);
        let card = Rect::from_center_size(middle, line.size() + vec2(24.0, 12.0));
        let r = ui.interact(card, ui.scope_id().with("zoom-glimpse"), Sense::hover());
        r.widget_info(|| WidgetInfo::labeled(Role::Label, true, &words));
        ui.scope(|ui| {
            ui.set_opacity((left / FADE).min(1.0) as f32);
            let edge = Stroke::new(1.0, t.line);
            ui.painter().rect(card, 9.0, t.raised, edge, StrokeKind::Inside);
            widgets::paint_line(ui, card.left() + 12.0, middle.y, line);
        });
        ui.ctx().request_repaint_after_secs((left - FADE).max(0.0) as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slider_goes_from_end_to_end_with_the_usual_size_in_the_middle() {
        for (zoom, part) in [(0.5, 0.0), (0.75, 0.25), (1.0, 0.5), (2.0, 0.75), (3.0, 1.0)] {
            assert_eq!((part_of(zoom), zoom_at(part)), (part, zoom));
        }
        assert_eq!((zoom_at(-1.0), zoom_at(9.0)), (0.5, 3.0));
    }

    #[test]
    fn the_buttons_and_the_percentage_always_stay() {
        assert_eq!(width(500.0), FIXED + WIDEST);
        assert_eq!(width(FIXED + 60.0), FIXED + 60.0);
        assert_eq!(width(FIXED + 20.0), FIXED);
        assert_eq!(width(0.0), BUTTONS);
    }
}
