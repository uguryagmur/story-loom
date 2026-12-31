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
use loom_core::{Language, Rgb, Script, Status, lang};
use std::sync::Arc;

pub use crate::i18n::number;

pub use buttons::{danger, icon_button, primary, quiet, quiet_named, secondary, segmented, tabs, tool};
pub use chips::{Choice, Pick, chip, chips};
pub use frames::{DIALOG, WIDE_DIALOG, card, confirm, dialog, empty, side, split};
pub use inputs::{area, colors, field, input, number_field, search, switch, title_input};
pub use menus::{dropdown, keys, menu, menu_choice, menu_color, menu_danger, menu_item, menu_line};

/// Text with a weight: 400 normal, 500 medium, 600 semibold.
pub fn text(s: impl Into<String>, size: f32, weight: f32, color: Color32) -> RichText {
    // Vowel signs above and below the letters need more room between two lines.
    let high = matches!(crate::i18n::language().script(), Script::Arabic | Script::Devanagari);
    let text = RichText::new(s).size(size).color(color).variation(b"wght", weight);
    if high { text.line_height(Some(size * 1.5)) } else { text }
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
/// Several things in one line: "24 characters, 61 scenes".
pub fn list(parts: Vec<String>) -> String {
    let join = |list, item| tr!("{list}, {item}##joins the parts of a list", list = list, item = item);
    parts.into_iter().reduce(join).unwrap_or_default()
}
/// The name of a status as the author reads it.
pub fn status_name(s: Status) -> &'static str {
    match s {
        Status::Idea => tr("Idea##status of a scene"),
        Status::Outlined => tr("Outlined##status of a scene"),
        Status::Draft => tr("Draft##status of a scene"),
        Status::Revised => tr("Revised##status of a scene"),
        Status::Done => tr("Done##status of a scene"),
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
/// A choice between a few options: side by side, or as a drop-down with this name where the words
/// of a language are too long for that. Returns whether it changed.
pub fn choice<T: PartialEq + Copy>(
    ui: &mut Ui,
    t: &Theme,
    name: &str,
    value: &mut T,
    options: &[(T, &str, &str)],
) -> bool {
    let room = ui.available_width();
    let usual = ui.spacing().button_padding.x;
    for padding in [usual, 7.0] {
        let width = |(_, icon, label): &(T, &str, &str)| {
            let icon = if icon.is_empty() { 0.0 } else { 22.0 };
            line(ui, text(*label, 12.5, 600.0, t.text), f32::INFINITY).size().x + icon + 2.0 * padding + 2.0
        };
        if options.iter().map(width).sum::<f32>() + 4.0 <= room {
            ui.spacing_mut().button_padding.x = padding;
            let changed = segmented(ui, t, value, options);
            ui.spacing_mut().button_padding.x = usual;
            return changed;
        }
    }
    let now = options.iter().find(|o| o.0 == *value);
    let (icon, label) = now.map_or(("", ""), |o| (o.1, o.2));
    let width = room.min(260.0);
    let r = dropdown(ui, t, icon, name, label, width);
    ui.painter().rect_stroke(r.rect, 8.0, Stroke::new(1.0, t.line), StrokeKind::Inside);
    let mut changed = false;
    menu(&r, width, |ui| {
        for (option, icon, label) in options {
            if menu_choice(ui, t, icon, label, option == value).clicked() && option != value {
                (*value, changed) = (*option, true);
            }
        }
    });
    changed
}
/// A drop-down with every language by its own name. Typing the first letters of a language, also of
/// its English name, goes to it. Returns whether it changed.
pub fn language_menu(ui: &mut Ui, t: &Theme, language: &mut Language) -> bool {
    let width = ui.available_width().min(240.0);
    let r = dropdown(ui, t, "", tr("Language"), language.native(), width);
    ui.painter().rect_stroke(r.rect, 8.0, Stroke::new(1.0, t.line), StrokeKind::Inside);
    let (now, typed) = (*language, r.id.with("typed"));
    if !Popup::is_id_open(ui.ctx(), Popup::default_response_id(&r)) {
        ui.data_mut(|d| d.remove::<(String, f64)>(typed));
    }
    menu(&r, width, |ui| {
        let opened = ui.data(|d| d.get_temp::<(String, f64)>(typed)).is_none();
        let wanted = if opened { Some(now) } else { None };
        let wanted = wanted.or(typed_language(ui, typed));
        ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for l in Language::ALL {
                let row = menu_choice(ui, t, "", l.native(), l == now);
                if wanted == Some(l) {
                    row.request_focus();
                    row.scroll_to_me(Some(Align::Center));
                }
                if row.clicked() {
                    *language = l;
                }
            }
        });
    });
    *language != now
}
/// The language that begins with the letters typed one right after the other.
fn typed_language(ui: &Ui, id: Id) -> Option<Language> {
    /// Seconds after which a letter begins a new word.
    const PAUSE: f64 = 1.0;
    let (now, new) = ui.input(|i| {
        let text =
            i.events.iter().filter_map(|e| if let Event::Text(s) = e { Some(s.as_str()) } else { None });
        (i.time, text.collect::<String>())
    });
    let (mut word, last) = ui.data(|d| d.get_temp::<(String, f64)>(id)).unwrap_or_default();
    if new.trim().is_empty() {
        ui.data_mut(|d| d.insert_temp(id, (word, last)));
        return None;
    }
    if now - last > PAUSE {
        word.clear();
    }
    word += &lang::lower(Language::EnglishUs, &new);
    let begins = |l: &Language| {
        lang::lower(*l, l.native()).starts_with(&word) || lang::lower(*l, l.name()).starts_with(&word)
    };
    let found = Language::ALL.into_iter().find(begins);
    ui.data_mut(|d| d.insert_temp(id, (word, now)));
    found
}
