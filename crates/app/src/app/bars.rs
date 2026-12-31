//! The navigation rail and the bar at the top.

use super::keys;
use crate::{
    cx::{Command, Cx, View},
    i18n::{msg, tr},
    icons,
    session::Session,
    theme::{BRAND_GOLD, BRAND_GREEN, BRAND_SAGE, ThemeKind},
    tree,
    views::write::volume,
    widgets,
};
use eframe::egui::*;
use loom_core::{NodeId, NodeKind, store::StoreError};

pub const VIEWS: [(View, &str, &str); 9] = [
    (View::Write, icons::PEN_LINE, msg!("Write")),
    (View::Loom, icons::SPOOL, msg!("Loom")),
    (View::Board, icons::LAYOUT_GRID, msg!("Board")),
    (View::Timeline, icons::CHART_GANTT, msg!("Timeline")),
    (View::World, icons::USERS, msg!("World")),
    (View::Relations, icons::WAYPOINTS, msg!("Relations")),
    (View::Map, icons::MAP, msg!("Map")),
    (View::Progress, icons::TARGET, msg!("Progress")),
    (View::Publish, icons::BOOK_UP, msg!("Publish")),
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
            PermissionDenied => tr("the system does not allow it"),
            ReadOnlyFilesystem => tr("the disk is read-only"),
            NotFound => tr("the folder is gone"),
            TimedOut => tr("the disk does not answer"),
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
    let color = if on { BRAND_GOLD } else { BRAND_SAGE };
    if on || r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 10.0, Color32::from_white_alpha(if on { 26 } else { 12 }));
    }
    let center = rect.center();
    // In a low window icon and label move together, so that no label touches the next icon.
    let (size, up, down) = if height < 48.0 { (17.0, 7.0, 11.0) } else { (20.0, 8.0, 15.0) };
    let icon_font = FontId::proportional(size);
    ui.painter().text(center - vec2(0.0, up), Align2::CENTER_CENTER, icon, icon_font, color);
    let label_font = FontId::proportional(11.0);
    ui.painter().text(center + vec2(0.0, down), Align2::CENTER_CENTER, label, label_font, color);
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
                title(ui, cx);
            });
        });
    });
    more
}

/// The name of the project, in a series with the book the author is in. A click opens it for
/// renaming and shows the other books.
fn title(ui: &mut Ui, cx: &mut Cx) {
    let t = cx.theme;
    let volume = cx.volume();
    let book = tree::name(cx.book, volume, volume::number(cx.book, volume));
    let series = tree::series(cx.book).map(str::to_owned);
    let main = match &series {
        Some(s) if s.is_empty() => (tr("Untitled series"), t.muted),
        Some(s) => (s.as_str(), t.text),
        None => (book.as_str(), if cx.book.title_of(volume).is_empty() { t.muted } else { t.text }),
    };
    const END: f32 = 26.0;
    let room = ui.available_width() - END - 8.0;
    let share = if series.is_some() { room * 0.6 } else { room };
    let first = widgets::line(ui, widgets::title(main.0, 17.0, main.1), share);
    let second = series.is_some().then(|| {
        let rest = (room - first.size().x - 34.0).max(20.0);
        widgets::line(ui, widgets::text(&book, 13.5, 500.0, t.muted), rest)
    });
    let width = 8.0 + first.size().x + second.as_ref().map_or(0.0, |s| s.size().x + 34.0) + END;
    let (rect, r) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
    let popup = Popup::menu(&r).close_behavior(PopupCloseBehavior::CloseOnClickOutside).gap(4.0);
    let on = r.hovered() || r.has_focus() || popup.is_open();
    if on {
        ui.painter().rect_filled(rect, 8.0, t.hover);
    }
    let y = rect.center().y;
    let mut x = widgets::paint_line(ui, rect.left() + 8.0, y, first);
    if let Some(second) = second {
        let back = Rect::from_center_size(pos2(x + 18.0, y), vec2(6.0, 16.0));
        volume::spine(ui.painter(), &t, back, t.tint(tree::color_of(cx.book, volume)));
        x = widgets::paint_line(ui, x + 28.0, y, second);
    }
    let color = if on { t.text } else { t.faint };
    let font = FontId::proportional(13.0);
    ui.painter().text(pos2(x + 13.0, y), Align2::CENTER_CENTER, icons::CHEVRON_DOWN, font, color);
    let label = if series.is_some() { format!("{} · {book}", main.0) } else { main.0.to_owned() };
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));

    popup.show(|ui| {
        ui.set_width(300.0);
        ui.spacing_mut().item_spacing.y = 1.0;
        let name = if series.is_some() {
            widgets::section(ui, &t, tr("Name of the series"));
            cx.field(ui, "series title", tr("Untitled series"), |b| Some(&mut b.title))
        } else {
            widgets::section(ui, &t, tr("Title of the book"));
            cx.field(ui, "book title", tr("Untitled book"), |b| Some(&mut b.volume_mut(volume).info.title))
        };
        if let Some(name) = name {
            if r.clicked() {
                name.request_focus();
            }
            if name.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                ui.close();
            }
        }
        ui.add_space(6.0);
        if cx.book.is_series() {
            let books = cx.book.volumes().to_vec();
            ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for id in books {
                    let number = volume::number(cx.book, id);
                    let mut name = tree::name(cx.book, id, number);
                    if let Some(n) = number.filter(|_| !cx.book.title_of(id).is_empty()) {
                        name = format!("{n}  {name}");
                    }
                    let color = t.tint(tree::color_of(cx.book, id));
                    if widgets::menu_color(ui, &t, color, &name, id == volume).clicked() {
                        go_to(cx, id);
                        ui.close();
                    }
                }
            });
        }
        if widgets::menu_item(ui, &t, icons::BOOK_PLUS, tr("New book in this series"), None).clicked() {
            cx.add(None, NodeKind::Volume);
            cx.nav.view = View::Write;
            ui.close();
        }
    });
}

/// Goes on in another book of the series, at its first scene.
fn go_to(cx: &mut Cx, volume: NodeId) {
    if cx.volume() != volume {
        cx.nav.node = cx.book.scenes_in(volume).first().copied().or(Some(volume));
        cx.open_volume(volume);
    }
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
