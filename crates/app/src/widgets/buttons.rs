//! Buttons, and switching between a few things.

use super::{line, text};
use crate::theme::Theme;
use eframe::egui::*;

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
/// A [`quiet`] button with a short label and a full name for tooltip, screen readers and tests.
pub fn quiet_named(
    ui: &mut Ui,
    t: &Theme,
    icon: &str,
    label: &str,
    name: &str,
    shortcut: Option<KeyboardShortcut>,
) -> Response {
    let b = Button::new(text(join(icon, label), 13.0, 500.0, t.muted)).frame_when_inactive(false);
    let r = named(ui.add(b), name);
    hint(r, name, shortcut)
}
pub fn danger(ui: &mut Ui, t: &Theme, icon: &str, label: &str) -> Response {
    let b = Button::new(text(join(icon, label), 13.5, 600.0, t.raised)).fill(t.danger).stroke(Stroke::NONE);
    named(ui.add(b.min_size(vec2(0.0, 34.0))), label)
}
/// A square icon button. `hint` is the tooltip and the name for screen readers.
pub fn icon_button(ui: &mut Ui, t: &Theme, icon: &str, hint: &str, on: bool) -> Response {
    tool(ui, t, icon, hint, None, on)
}
/// An [`icon_button`] whose tooltip also names its shortcut in the style of the system.
pub fn tool(
    ui: &mut Ui,
    t: &Theme,
    icon: &str,
    name: &str,
    shortcut: Option<KeyboardShortcut>,
    on: bool,
) -> Response {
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
    hint(named(resp, name), name, shortcut)
}
/// A tooltip with the name of an action and its shortcut in the style of the system.
fn hint(r: Response, name: &str, shortcut: Option<KeyboardShortcut>) -> Response {
    let hint = match shortcut {
        Some(s) => format!("{name}  {}", super::keys(&r.ctx, &s)),
        None => name.into(),
    };
    r.on_disabled_hover_text(&hint).on_hover_text(hint)
}
pub(super) fn join(icon: &str, label: &str) -> String {
    if icon.is_empty() { label.into() } else { format!("{icon}  {label}") }
}
/// Gives screen readers and tests the plain name instead of the icon character.
pub(super) fn named(r: Response, label: &str) -> Response {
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
    // In a low row, like the line above a layer of the loom, it is a little smaller.
    let low = ui.available_height() < 32.0;
    let (margin, height) = if low { (2, 22.0) } else { (3, 26.0) };
    Frame::new().fill(t.hover).corner_radius(9).inner_margin(margin).show(ui, |ui| {
        if low {
            // Set before the row is made, which takes its height from it.
            ui.spacing_mut().interact_size.y = height;
            ui.spacing_mut().button_padding.y = 1.0;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (option, icon, label) in options {
                let on = value == option;
                let color = if on { t.text } else { t.muted };
                let b = Button::new(text(join(icon, label), 12.5, if on { 600.0 } else { 500.0 }, color))
                    .fill(if on { t.raised } else { Color32::TRANSPARENT })
                    .stroke(Stroke::NONE)
                    .corner_radius(7)
                    .min_size(vec2(0.0, height));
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
/// Tabs with a line under the current one. Returns whether it changed.
pub fn tabs<T: PartialEq + Copy>(ui: &mut Ui, t: &Theme, value: &mut T, options: &[(T, &str)]) -> bool {
    let mut changed = false;
    let r = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 18.0;
        for (option, label) in options {
            let on = value == option;
            let l = line(ui, text(*label, 13.0, if on { 600.0 } else { 500.0 }, Color32::PLACEHOLDER), 200.0);
            let (rect, r) = ui.allocate_exact_size(vec2(l.size().x, 34.0), Sense::click());
            let color = if on || r.hovered() { t.text } else { t.muted };
            ui.painter().galley(pos2(rect.left(), rect.center().y - l.size().y / 2.0), l, color);
            if on || r.has_focus() {
                let y = rect.bottom() - 1.0;
                ui.painter().hline(rect.x_range(), y, Stroke::new(2.0, if on { t.accent } else { t.faint }));
            }
            r.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, *label));
            if r.clicked() && !on {
                (*value, changed) = (*option, true);
            }
        }
    });
    let edge = r.response.rect;
    ui.painter().hline(ui.max_rect().x_range(), edge.bottom(), Stroke::new(1.0, t.line));
    changed
}
