//! The widget kit. Views use these instead of styling widgets themselves, so that the whole
//! app looks and behaves the same.

use crate::{
    icons,
    theme::{Theme, serif},
};
use eframe::egui::*;

/// Text with a weight: 400 normal, 500 medium, 600 semibold.
pub fn text(s: impl Into<String>, size: f32, weight: f32, color: Color32) -> RichText {
    RichText::new(s).size(size).color(color).variation(b"wght", weight)
}
/// A title in the book's typeface.
pub fn title(s: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(s).font(FontId::new(size, serif())).color(color).variation(b"wght", 500.0)
}
/// A small heading above a group of fields.
pub fn section(ui: &mut Ui, t: &Theme, label: &str) {
    ui.add_space(6.0);
    ui.label(text(label, 11.5, 600.0, t.muted));
}

/// The one main action of a screen or dialog.
pub fn primary(ui: &mut Ui, t: &Theme, icon: &str, label: &str) -> Response {
    let b = Button::new(text(join(icon, label), 13.5, 600.0, t.on_fill)).fill(t.fill).stroke(Stroke::NONE);
    named(ui.add(b.min_size(vec2(0.0, 34.0))), label)
}
/// Any other action.
pub fn secondary(ui: &mut Ui, t: &Theme, icon: &str, label: &str) -> Response {
    let b = Button::new(text(join(icon, label), 13.5, 500.0, t.text)).fill(t.raised);
    named(ui.add(b.min_size(vec2(0.0, 34.0))), label)
}
/// An action without a frame, for toolbars and links.
pub fn quiet(ui: &mut Ui, t: &Theme, icon: &str, label: &str) -> Response {
    let b = Button::new(text(join(icon, label), 13.0, 500.0, t.muted)).frame_when_inactive(false);
    named(ui.add(b), label)
}
pub fn danger(ui: &mut Ui, t: &Theme, icon: &str, label: &str) -> Response {
    let b = Button::new(text(join(icon, label), 13.5, 600.0, t.raised)).fill(t.danger).stroke(Stroke::NONE);
    named(ui.add(b.min_size(vec2(0.0, 34.0))), label)
}
/// A square icon button. `hint` is the tooltip and the name for screen readers.
pub fn icon_button(ui: &mut Ui, t: &Theme, icon: &str, hint: &str, on: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    let enabled = ui.is_enabled();
    if on || (resp.hovered() && enabled) {
        ui.painter().rect_filled(rect, 8.0, if on { t.selection } else { t.hover });
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
    let color = if !enabled {
        t.faint.gamma_multiply(0.5)
    } else if on {
        t.accent
    } else {
        t.muted
    };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, FontId::proportional(16.5), color);
    named(resp, hint).on_hover_text(hint)
}

fn join(icon: &str, label: &str) -> String {
    if icon.is_empty() { label.into() } else { format!("{icon}  {label}") }
}
/// Gives screen readers and tests the plain name instead of the icon character.
fn named(r: Response, label: &str) -> Response {
    let (enabled, name) = (r.enabled(), label.to_owned());
    r.widget_info(move || WidgetInfo::labeled(Role::Button, enabled, &name));
    r
}

/// A choice between a few options in one row. Returns whether it changed.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut Ui,
    t: &Theme,
    value: &mut T,
    options: &[(T, &str, &str)],
) -> bool {
    let mut changed = false;
    Frame::new().fill(t.hover).corner_radius(9).inner_margin(3).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (option, icon, label) in options {
                let on = value == option;
                let color = if on { t.text } else { t.muted };
                let b = Button::new(text(join(icon, label), 12.5, if on { 600.0 } else { 500.0 }, color))
                    .fill(if on { t.raised } else { Color32::TRANSPARENT })
                    .stroke(Stroke::NONE)
                    .corner_radius(7)
                    .min_size(vec2(0.0, 26.0));
                let r = ui.add(b);
                r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, *label));
                if r.clicked() && !on {
                    *value = *option;
                    changed = true;
                }
            }
        });
    });
    changed
}

/// A small coloured tag. With `removable`, a click on it asks for removal.
pub fn chip(ui: &mut Ui, t: &Theme, label: &str, color: loom_core::Rgb, removable: bool) -> Response {
    let s = if removable { format!("{label}  {}", icons::X) } else { label.to_owned() };
    let b = Button::new(text(s, 12.0, 500.0, t.tint(color)))
        .fill(t.wash(color))
        .stroke(Stroke::NONE)
        .corner_radius(10)
        .sense(if removable { Sense::click() } else { Sense::hover() })
        .min_size(vec2(0.0, 22.0));
    let r = ui
        .scope(|ui| {
            ui.spacing_mut().button_padding = vec2(9.0, 2.0);
            ui.add(b)
        })
        .inner;
    named(r, label)
}

/// A raised box.
pub fn card(t: &Theme) -> Frame {
    Frame::new().fill(t.raised).stroke(Stroke::new(1.0, t.line)).corner_radius(12).inner_margin(16)
}

/// One-line input over the whole width. `name` is for screen readers and tests.
pub fn field(ui: &mut Ui, name: &str, hint: &str, value: &mut String) -> Response {
    let edit = TextEdit::singleline(value)
        .hint_text(hint)
        .desired_width(f32::INFINITY)
        .margin(Margin::symmetric(10, 7));
    let r = ui.add(edit);
    r.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, name));
    r
}

/// What a screen shows while there is nothing on it. Returns whether the button was clicked.
pub fn empty(
    ui: &mut Ui,
    t: &Theme,
    icon: &str,
    head: &str,
    body: &str,
    action: Option<(&str, &str)>,
) -> bool {
    let mut clicked = false;
    let top = ((ui.available_height() - 220.0) * 0.42).max(16.0);
    ui.vertical_centered(|ui| {
        ui.add_space(top);
        let (rect, _) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 36.0, t.hover);
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, FontId::proportional(30.0), t.accent);
        ui.add_space(6.0);
        ui.label(title(head, 21.0, t.text));
        ui.scope(|ui| {
            ui.set_max_width(420.0);
            ui.label(text(body, 14.0, 400.0, t.muted));
        });
        if let Some((icon, label)) = action {
            ui.add_space(8.0);
            clicked = primary(ui, t, icon, label).clicked();
        }
    });
    clicked
}

/// A dialog in the middle of the window. Returns `None` once it should close
/// (Escape or a click outside).
pub fn dialog<R>(ctx: &Context, id: &str, width: f32, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let r = Modal::new(Id::unique(id)).show(ctx, |ui| {
        ui.set_width(width.min(ui.ctx().content_rect().width() - 60.0));
        add(ui)
    });
    (!r.should_close()).then_some(r.inner)
}

/// A thin bar that fills up to a goal.
pub fn progress(ui: &mut Ui, t: &Theme, part: f32, width: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 6.0), Sense::hover());
    ui.painter().rect_filled(rect, 3.0, t.line);
    let done = Rect::from_min_size(rect.min, vec2(width * part.clamp(0.0, 1.0), 6.0));
    ui.painter().rect_filled(done, 3.0, if part >= 1.0 { t.good } else { t.accent });
}

/// 12345 as "12,345".
pub fn number(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}
