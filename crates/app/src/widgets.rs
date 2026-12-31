//! The widget kit. Views use these instead of styling widgets themselves, so that the whole
//! app looks and behaves the same.

mod buttons;
mod chips;
mod frames;
mod inputs;
mod menus;

use crate::{
    i18n::tr,
    theme::{Theme, serif},
};
use eframe::egui::*;
use loom_core::{Rgb, Status};
use std::sync::Arc;

pub use buttons::{danger, icon_button, primary, quiet, quiet_named, secondary, segmented, tabs, tool};
pub use chips::{Choice, Pick, chip, chips};
pub use frames::{DIALOG, WIDE_DIALOG, card, confirm, dialog, empty, side, split};
pub use inputs::{area, colors, field, number_field, search, switch, title_input};
pub use menus::{dropdown, menu, menu_choice, menu_color, menu_danger, menu_item, menu_line};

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
/// One line of text ready to paint, cut off with "…" at `width`.
pub fn line(ui: &Ui, text: RichText, width: f32) -> Arc<Galley> {
    WidgetText::from(text).into_galley(ui, Some(TextWrapMode::Truncate), width.max(0.0), TextStyle::Body)
}
/// Paints a [`line`] from `x` on, centred on `y`. Returns where it ends.
pub fn paint_line(ui: &Ui, x: f32, y: f32, galley: Arc<Galley>) -> f32 {
    let size = galley.size();
    ui.painter().galley(pos2(x, y - size.y / 2.0), galley, Color32::PLACEHOLDER);
    x + size.x
}
/// A thin bar that fills up to a goal.
pub fn progress(ui: &mut Ui, t: &Theme, part: f32, width: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 6.0), Sense::hover());
    ui.painter().rect_filled(rect, 3.0, t.line);
    let done = Rect::from_min_size(rect.min, vec2(width * part.clamp(0.0, 1.0), 6.0));
    ui.painter().rect_filled(done, 3.0, if part >= 1.0 { t.good } else { t.accent });
}
/// The name of a status as the author reads it.
pub fn status_name(s: Status) -> &'static str {
    match s {
        Status::Idea => tr("Idea"),
        Status::Outlined => tr("Outlined"),
        Status::Draft => tr("Draft"),
        Status::Revised => tr("Revised"),
        Status::Done => tr("Done"),
    }
}
/// The colour of a status.
pub fn status_color(t: &Theme, s: Status) -> Color32 {
    match s {
        Status::Idea => t.faint,
        Status::Outlined => t.tint(Rgb::nth(3)),
        Status::Draft => t.tint(Rgb::nth(0)),
        Status::Revised => t.tint(Rgb::nth(4)),
        Status::Done => t.good,
    }
}
/// A small dot for a status: a ring until there is text, then filled.
pub fn status_dot(painter: &Painter, t: &Theme, at: Pos2, s: Status) {
    let color = status_color(t, s);
    if matches!(s, Status::Idea | Status::Outlined) {
        painter.circle_stroke(at, 3.4, Stroke::new(1.4, color));
    } else {
        painter.circle_filled(at, 4.0, color);
    }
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
