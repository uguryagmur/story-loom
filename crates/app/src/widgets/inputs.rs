//! Fields to type in, switches and colours.

use super::{buttons::named, line, paint_line, text, title};
use crate::{
    editor::text_field,
    i18n::tr,
    icons,
    theme::{self, Theme, serif},
};
use eframe::egui::*;
use loom_core::Rgb;

/// What every field is made with: one can write from right to left in it. `font` is that of the
/// interface if there is none, `more` sets the rest.
pub fn input(
    ui: &mut Ui,
    value: &mut String,
    font: Option<FontId>,
    multiline: bool,
    more: impl for<'t> FnOnce(TextEdit<'t>) -> TextEdit<'t>,
) -> Response {
    let font = font.unwrap_or_else(|| TextStyle::Body.resolve(ui.style()));
    text_field(ui, value, font, multiline, more)
}
/// One-line input over the whole width. `name` is for screen readers and tests.
pub fn field(ui: &mut Ui, name: &str, hint: &str, value: &mut String) -> Response {
    let r = input(ui, value, None, false, |edit| {
        edit.hint_text(hint.to_owned()).desired_width(f32::INFINITY).margin(Margin::symmetric(10, 7))
    });
    r.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, name));
    r
}
/// An input for longer text that grows with its content. `rows` is the least height.
pub fn area(ui: &mut Ui, name: &str, hint: &str, value: &mut String, rows: usize) -> Response {
    let r = input(ui, value, None, true, |edit| {
        edit.hint_text(hint.to_owned())
            .desired_width(f32::INFINITY)
            .desired_rows(rows)
            .margin(Margin::symmetric(10, 7))
    });
    r.widget_info(|| WidgetInfo::labeled(Role::MultilineTextInput, true, name));
    r
}
/// A large title in the book's typeface that is edited in place. Long titles wrap;
/// Enter ends the input like in a one-line field.
pub fn title_input(
    ui: &mut Ui,
    t: &Theme,
    name: &str,
    hint: &str,
    value: &mut String,
    size: f32,
) -> Response {
    let r = input(ui, value, Some(FontId::new(size, serif())), true, |edit| {
        edit.hint_text(title(hint, size, t.faint))
            .text_color(t.text)
            .desired_width(f32::INFINITY)
            .desired_rows(1)
            .return_key(None)
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
    });
    if r.changed() && value.contains(['\n', '\r']) {
        *value = value.split(['\n', '\r']).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
    }
    if r.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
        r.surrender_focus();
    }
    r.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, name));
    r
}
/// A field with a magnifying glass and a button to clear it.
pub fn search(ui: &mut Ui, t: &Theme, name: &str, hint: &str, value: &mut String) -> Response {
    let clear = !value.is_empty();
    let mut r = input(ui, value, None, false, |edit| {
        edit.hint_text(text(hint, 13.0, 400.0, t.faint)).desired_width(f32::INFINITY).margin(Margin {
            left: 30,
            right: if clear { 28 } else { 10 },
            top: 6,
            bottom: 6,
        })
    });
    let at = pos2(r.rect.left() + 16.0, r.rect.center().y);
    ui.painter().text(at, Align2::CENTER_CENTER, icons::SEARCH, FontId::proportional(13.5), t.faint);
    if clear {
        let at = Rect::from_center_size(pos2(r.rect.right() - 15.0, r.rect.center().y), vec2(22.0, 22.0));
        let x = ui.interact(at, r.id.with("clear"), Sense::click()).on_hover_cursor(CursorIcon::Default);
        let color = if x.hovered() { t.text } else { t.faint };
        ui.painter().text(at.center(), Align2::CENTER_CENTER, icons::X, FontId::proportional(13.0), color);
        if named(x, tr("Clear search")).clicked() {
            value.clear();
            r.mark_changed();
        }
    }
    r.widget_info(|| WidgetInfo::labeled(Role::SearchInput, true, name));
    r
}
/// An input for a number that may be missing, for goals.
pub fn number_field(ui: &mut Ui, name: &str, hint: &str, value: &mut Option<u32>) -> Response {
    let mut s = value.map(|n| n.to_string()).unwrap_or_default();
    let r = field(ui, name, hint, &mut s);
    if r.changed() {
        let digits: String = s.chars().filter(char::is_ascii_digit).take(8).collect();
        *value = digits.parse().ok().filter(|n| *n > 0);
    }
    r
}
/// A line with a label on the left and an on/off switch on the right.
pub fn switch(ui: &mut Ui, t: &Theme, label: &str, on: &mut bool) -> Response {
    let (rect, mut r) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
    if r.clicked() {
        *on = !*on;
        r.mark_changed();
    }
    paint_line(
        ui,
        rect.left(),
        rect.center().y,
        line(ui, text(label, 13.0, 450.0, t.text), rect.width() - 44.0),
    );
    let bar = Rect::from_center_size(pos2(rect.right() - 17.0, rect.center().y), vec2(32.0, 18.0));
    let how = ui.ctx().animate_bool(r.id, *on);
    ui.painter().rect_filled(bar, 9.0, theme::mix(t.faint, t.good, how));
    let knob = pos2(lerp(bar.left() + 9.0..=bar.right() - 9.0, how), bar.center().y);
    ui.painter().circle_filled(knob, 6.5, t.page);
    if r.has_focus() {
        ui.painter().rect_stroke(bar.expand(2.0), 11.0, Stroke::new(1.5, t.accent), StrokeKind::Outside);
    }
    let state = *on;
    r.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, state, label));
    r
}
/// The colours for labels, plotlines and characters to choose from. Returns whether it changed.
pub fn colors(ui: &mut Ui, t: &Theme, value: &mut Rgb) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for (i, c) in Rgb::PALETTE.into_iter().enumerate() {
            let (rect, r) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
            let on = *value == c;
            ui.painter().circle_filled(rect.center(), 9.0, t.tint(c));
            if on || r.hovered() || r.has_focus() {
                let ring = Stroke::new(1.5, if on { t.text } else { t.faint });
                ui.painter().circle_stroke(rect.center(), 12.0, ring);
            }
            let name = tr!("Colour {n}", n = i + 1);
            r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, &name));
            if r.clicked() && !on {
                (*value, changed) = (c, true);
            }
        }
    });
    changed
}
