//! The navigation rail and the bar at the top.

use super::keys;
use crate::{
    cx::{Command, Cx, View},
    i18n::tr,
    icons,
    session::Session,
    theme::{BRAND_GOLD, BRAND_GREEN, ThemeKind},
    widgets,
};
use eframe::egui::*;
use loom_core::store::StoreError;

pub const VIEWS: [(View, &str, &str); 9] = [
    (View::Write, icons::PEN_LINE, "Write"),
    (View::Loom, icons::SPOOL, "Loom"),
    (View::Board, icons::LAYOUT_GRID, "Board"),
    (View::Timeline, icons::CHART_GANTT, "Timeline"),
    (View::World, icons::USERS, "World"),
    (View::Relations, icons::WAYPOINTS, "Relations"),
    (View::Map, icons::MAP, "Map"),
    (View::Progress, icons::TARGET, "Progress"),
    (View::Publish, icons::BOOK_UP, "Publish"),
];

/// Whether the work is on disk, for the author.
pub enum SaveState {
    Saved { place: String },
    Saving,
    NotSaved { why: String },
}

impl SaveState {
    pub fn of(session: &Session) -> Self {
        match &session.problem {
            Some(problem) => Self::NotSaved { why: short(problem) },
            None if session.unsaved() => Self::Saving,
            None => {
                Self::Saved { place: session.path.as_deref().map(super::names::spoken).unwrap_or_default() }
            }
        }
    }
}

/// The reason in a few words, for the top bar.
fn short(problem: &StoreError) -> String {
    use std::io::ErrorKind::*;
    match problem {
        StoreError::ChangedOutside => tr("the file was changed elsewhere"),
        StoreError::Io(e) => match e.kind() {
            StorageFull | QuotaExceeded => tr("the disk is full"),
            PermissionDenied | ReadOnlyFilesystem => tr("the folder is read-only"),
            NotFound => tr("the folder is gone"),
            _ => tr("the file cannot be written"),
        },
        _ => tr("the file cannot be written"),
    }
    .into()
}

pub fn rail(ui: &mut Ui, cx: &mut Cx) {
    let frame = Frame::new().fill(BRAND_GREEN).inner_margin(Margin::symmetric(8, 12));
    let panel = Panel::left("rail").exact_size(76.0).resizable(false).show_separator_line(false);
    panel.frame(frame).show(ui, |ui| {
        // Nine views and two actions fit into the smallest window, too.
        let height = ((ui.available_height() - 24.0) / 11.0 - 4.0).clamp(36.0, 52.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        for (i, (view, icon, label)) in VIEWS.into_iter().enumerate() {
            let r = rail_button(ui, height, icon, tr(label), cx.nav.view == view);
            if hinted(r, tr(label), keys::VIEW_KEYS[i]).clicked() {
                cx.nav.view = view;
            }
        }
        ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
            let r = rail_button(ui, height, icons::SETTINGS, tr("Settings"), false);
            if hinted(r, tr("Settings"), keys::SETTINGS).clicked() {
                cx.commands.push(Command::Settings);
            }
            let r = rail_button(ui, height, icons::SEARCH, tr("Find"), false);
            if hinted(r, tr("Find"), keys::FIND).clicked() {
                cx.commands.push(Command::Find);
            }
        });
    });
}

fn hinted(r: Response, name: &str, shortcut: KeyboardShortcut) -> Response {
    let hint = format!("{name}  {}", r.ctx.format_shortcut(&shortcut));
    r.on_hover_text(hint)
}

fn rail_button(ui: &mut Ui, height: f32, icon: &str, label: &'static str, on: bool) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(60.0, height), Sense::click());
    let color = if on { BRAND_GOLD } else { Color32::from_rgb(0xB9, 0xC7, 0xBD) };
    if on || r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 10.0, Color32::from_white_alpha(if on { 26 } else { 12 }));
    }
    let center = rect.center();
    let icon_font = FontId::proportional(20.0);
    ui.painter().text(center - vec2(0.0, 8.0), Align2::CENTER_CENTER, icon, icon_font, color);
    let label_font = FontId::proportional(11.0);
    ui.painter().text(center + vec2(0.0, 15.0), Align2::CENTER_CENTER, label, label_font, color);
    r.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, label));
    r
}

/// Returns whether the author wants to know more about a failed save.
pub fn top(ui: &mut Ui, cx: &mut Cx, state: &SaveState) -> bool {
    let t = cx.theme;
    let mut more = false;
    let frame = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(16, 7));
    Panel::top("top").frame(frame).show(ui, |ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let kinds = [
                (ThemeKind::Light, icons::SUN),
                (ThemeKind::Parchment, icons::SCROLL),
                (ThemeKind::Dark, icons::MOON),
            ];
            let now = kinds.iter().position(|k| k.0 == t.kind).unwrap_or(0);
            if widgets::icon_button(ui, &t, kinds[now].1, tr("Change theme"), false).clicked() {
                cx.prefs.theme = kinds[(now + 1) % 3].0;
            }
            if widgets::tool(ui, &t, icons::MAXIMIZE_2, tr("Focus mode"), Some(keys::FOCUS), false).clicked()
            {
                (cx.nav.focus, cx.nav.view) = (true, View::Write);
            }
            ui.add_enabled_ui(cx.history.redo_label().is_some(), |ui| {
                if widgets::tool(ui, &t, icons::REDO_2, tr("Redo"), Some(keys::REDO), false).clicked() {
                    cx.commands.push(Command::Redo);
                }
            });
            ui.add_enabled_ui(cx.history.undo_label().is_some(), |ui| {
                if widgets::tool(ui, &t, icons::UNDO_2, tr("Undo"), Some(keys::UNDO), false).clicked() {
                    cx.commands.push(Command::Undo);
                }
            });
            ui.add_space(6.0);
            more = save_state(ui, cx, state);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                if widgets::icon_button(ui, &t, icons::LIBRARY, tr("All books"), false).clicked() {
                    cx.commands.push(Command::CloseBook);
                }
                let title = cx.book.name();
                let name = if title.is_empty() { tr("Untitled book") } else { title };
                ui.add(Label::new(widgets::title(name, 17.0, t.text)).truncate());
            });
        });
    });
    more
}

fn save_state(ui: &mut Ui, cx: &mut Cx, state: &SaveState) -> bool {
    let t = cx.theme;
    let quiet = |icon: &str, s: &str| widgets::text(format!("{icon} {s}"), 12.0, 500.0, t.muted);
    match state {
        SaveState::Saved { place } => {
            let r = ui.label(quiet(icons::CHECK, tr("Saved")));
            if !place.is_empty() {
                r.on_hover_text(place);
            }
            false
        }
        SaveState::Saving => {
            ui.label(quiet(icons::SAVE, tr("Saving…")));
            false
        }
        SaveState::NotSaved { why } => {
            let label = format!("{}: {why}", tr("Not saved"));
            let text = format!("{}  {label}", icons::TRIANGLE_ALERT);
            let b = Button::new(widgets::text(text, 12.5, 600.0, t.raised)).fill(t.danger);
            let r = ui.add(b.stroke(Stroke::NONE).truncate());
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
            r.on_hover_text(tr("What to do")).clicked()
        }
    }
}
