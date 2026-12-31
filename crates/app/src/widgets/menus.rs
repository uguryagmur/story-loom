//! Menus and the lines in them.

use super::{buttons::named, line, paint_line, text};
use crate::mirror;
use crate::{icons, theme::Theme};
use eframe::egui::*;

pub(super) enum Sign<'a> {
    Icon(&'a str),
    Dot(Color32),
}
/// How a shortcut is written on this system: from left to right also in Arabic, and with the arrow
/// that has to be pressed in a mirrored window.
pub fn keys(ctx: &Context, shortcut: &KeyboardShortcut) -> String {
    let key = mirror::on_the_key(shortcut.logical_key);
    let keys = ctx.format_shortcut(&KeyboardShortcut::new(shortcut.modifiers, key));
    // The name of an arrow would be English in every language.
    let arrow = match key {
        Key::ArrowLeft => "←",
        Key::ArrowRight => "→",
        Key::ArrowUp => "↑",
        Key::ArrowDown => "↓",
        _ => "",
    };
    let before = keys.strip_suffix(key.name()).or_else(|| keys.strip_suffix(key.symbol_or_name()));
    let keys = match before {
        Some(before) if !arrow.is_empty() => format!("{before}{arrow}"),
        _ => keys,
    };
    if mirror::on() { format!("\u{2066}{keys}\u{2069}") } else { keys }
}
pub(super) fn list_row(
    ui: &mut Ui,
    t: &Theme,
    sign: Sign,
    label: &str,
    color: Color32,
    shortcut: Option<KeyboardShortcut>,
    on: bool,
) -> Response {
    let color = if ui.is_enabled() { color } else { t.faint };
    let label_line = WidgetText::from(text(label, 13.0, if on { 600.0 } else { 450.0 }, color));
    let label_line = label_line.into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, TextStyle::Body);
    let keys = shortcut.map(|s| line(ui, text(keys(ui.ctx(), &s), 11.5, 450.0, t.faint), 200.0));
    let wanted = 34.0 + label_line.size().x + keys.as_ref().map_or(0.0, |k| k.size().x + 24.0) + 12.0;
    let width = if ui.is_sizing_pass() { wanted } else { ui.available_width() };
    let (rect, r) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
    if on || r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 7.0, if on { t.selection } else { t.hover });
    }
    let (x, y) = (rect.left(), rect.center().y);
    match sign {
        Sign::Icon(icon) => {
            let c = if color == t.text { t.muted } else { color };
            ui.painter().text(pos2(x + 17.0, y), Align2::CENTER_CENTER, icon, FontId::proportional(15.0), c);
        }
        Sign::Dot(c) => _ = ui.painter().circle_filled(pos2(x + 17.0, y), 4.5, c),
    }
    let room = rect.right() - x - 42.0 - keys.as_ref().map_or(0.0, |k| k.size().x + 12.0);
    let label_line = if label_line.size().x > room {
        line(ui, text(label, 13.0, if on { 600.0 } else { 450.0 }, color), room)
    } else {
        label_line
    };
    paint_line(ui, x + 32.0, y, label_line);
    if let Some(k) = keys {
        paint_line(ui, rect.right() - 10.0 - k.size().x, y, k);
    }
    r.widget_info(|| WidgetInfo::selected(Role::MenuItem, ui.is_enabled(), on, label));
    r
}
/// A line of a menu with an icon and, if there is one, its shortcut.
pub fn menu_item(
    ui: &mut Ui,
    t: &Theme,
    icon: &str,
    label: &str,
    shortcut: Option<KeyboardShortcut>,
) -> Response {
    list_row(ui, t, Sign::Icon(icon), label, t.text, shortcut, false)
}
/// A line of a menu that is one of several choices; `on` marks the current one.
pub fn menu_choice(ui: &mut Ui, t: &Theme, icon: &str, label: &str, on: bool) -> Response {
    list_row(ui, t, Sign::Icon(icon), label, t.text, None, on)
}
/// A line of a menu that removes something.
pub fn menu_danger(ui: &mut Ui, t: &Theme, icon: &str, label: &str) -> Response {
    list_row(ui, t, Sign::Icon(icon), label, t.danger, None, false)
}
/// A line of a menu or list with a colour instead of an icon.
pub fn menu_color(ui: &mut Ui, t: &Theme, color: Color32, label: &str, on: bool) -> Response {
    list_row(ui, t, Sign::Dot(color), label, t.text, None, on)
}
/// A thin line between groups of a menu.
pub fn menu_line(ui: &mut Ui, t: &Theme) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width().min(80.0), 9.0), Sense::hover());
    ui.painter().hline(ui.max_rect().x_range().shrink(8.0), rect.center().y, Stroke::new(1.0, t.line));
}
/// Opens a menu below a button when it is clicked; a click on an item closes it.
pub fn menu(button: &Response, width: f32, add: impl FnOnce(&mut Ui)) {
    Popup::menu(button).gap(4.0).show(|ui| {
        ui.set_min_width(width);
        ui.spacing_mut().item_spacing.y = 1.0;
        add(ui);
    });
}
/// A quiet button that shows the current choice and opens a [`menu`].
pub fn dropdown(ui: &mut Ui, t: &Theme, icon: &str, name: &str, label: &str, width: f32) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
    let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&r));
    if ui.is_enabled() && (r.hovered() || open) {
        ui.painter().rect_filled(rect, 8.0, t.hover);
    }
    if r.has_focus() {
        ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
    let color = if ui.is_enabled() { t.text } else { t.faint };
    let mut x = rect.left() + 9.0;
    if !icon.is_empty() {
        x = paint_line(ui, x, rect.center().y, line(ui, text(icon, 15.0, 400.0, t.muted), 20.0)) + 7.0;
    }
    paint_line(ui, x, rect.center().y, line(ui, text(label, 13.0, 500.0, color), rect.right() - 24.0 - x));
    let arrow = pos2(rect.right() - 13.0, rect.center().y);
    ui.painter().text(arrow, Align2::CENTER_CENTER, icons::CHEVRON_DOWN, FontId::proportional(12.0), t.faint);
    named(r, name).on_hover_text(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_are_written_as_signs() {
        let ctx = Context::default();
        let said = |modifiers, key| keys(&ctx, &KeyboardShortcut::new(modifiers, key));
        assert_eq!(said(Modifiers::NONE, Key::ArrowRight), "→");
        assert!(said(Modifiers::ALT, Key::ArrowUp).ends_with('↑'));
        assert!(!said(Modifiers::ALT, Key::ArrowUp).contains("Up"));
        assert_eq!(said(Modifiers::NONE, Key::F2), "F2");
    }
}
