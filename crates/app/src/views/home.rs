//! The first screen: the author's books, and the ways to a new one.

mod cards;
mod logo;
pub mod new_book;
mod threads;

use crate::{
    app::Action,
    clock,
    i18n::tr,
    icons,
    prefs::Prefs,
    theme::{BRAND_GOLD, BRAND_GREEN, Theme, mix, serif},
    widgets,
};
use eframe::egui::*;
pub use logo::logo;
use std::{collections::BTreeSet, path::PathBuf};

/// `missing` are the books of the list whose files are gone.
pub fn ui(ui: &mut Ui, t: &Theme, prefs: &Prefs, missing: &BTreeSet<PathBuf>) -> Option<Action> {
    let mut action = None;
    let wide = ui.available_width() > 1000.0;
    let frame =
        Frame::new().fill(BRAND_GREEN).inner_margin(Margin::symmetric(if wide { 24 } else { 16 }, 28));
    let side = Panel::left("brand").resizable(false).show_separator_line(false);
    side.exact_size(if wide { 300.0 } else { 248.0 }).frame(frame).show(ui, |ui| brand(ui, &mut action));
    let margin = if wide { 56 } else { 28 };
    let frame =
        Frame::new().fill(t.bg).inner_margin(Margin { left: margin, right: margin, top: 0, bottom: 0 });
    CentralPanel::no_frame().frame(frame).show(ui, |ui| {
        if prefs.recent.is_empty() {
            welcome(ui, t, &mut action);
            return;
        }
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.add_space(if wide { 52.0 } else { 32.0 });
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(widgets::title(greeting(&prefs.author), if wide { 34.0 } else { 28.0 }, t.text));
            ui.label(widgets::text(tr("Your story is waiting where you left it."), 15.0, 400.0, t.muted));
            ui.add_space(24.0);
            cards::list(ui, t, &prefs.recent, missing, &mut action);
            ui.add_space(40.0);
        });
    });
    action
}

/// "Good evening, Defne"
fn greeting(author: &str) -> String {
    let hour: u32 = clock::now().get(11..13).and_then(|h| h.parse().ok()).unwrap_or(12);
    let Some(name) = author.split_whitespace().next() else {
        return match hour {
            5..12 => tr("Good morning"),
            12..18 => tr("Good afternoon"),
            18..23 => tr("Good evening"),
            _ => tr("A quiet night to write"),
        }
        .into();
    };
    match hour {
        5..12 => tr!("Good morning, {name}", name = name),
        12..18 => tr!("Good afternoon, {name}", name = name),
        18..23 => tr!("Good evening, {name}", name = name),
        _ => tr!("A quiet night to write, {name}", name = name),
    }
}

// --- the green side --------------------------------------------------------------------------

fn brand(ui: &mut Ui, action: &mut Option<Action>) {
    let soft = mix(BRAND_GREEN, Color32::WHITE, 0.66);
    let side = ui.max_rect().expand2(vec2(24.0, 0.0));
    let room = side.with_min_y(side.top() + 400.0).with_max_y(side.bottom() - 116.0);
    if room.height() > 60.0 {
        threads::warp(&ui.painter().with_clip_rect(ui.clip_rect().intersect(side)), room);
    }
    // In a low window the buttons need the room, above all where their words take two lines.
    let low = side.height() < 640.0;
    let (mark, size, gap) = if low { (56.0, 28.0, 10.0) } else { (92.0, 34.0, 28.0) };
    ui.spacing_mut().item_spacing.y = if low { 2.0 } else { 4.0 };
    ui.add_space(if low { 0.0 } else { 8.0 });
    logo::mark(ui, mark, BRAND_GREEN);
    ui.add_space(if low { 4.0 } else { 12.0 });
    let name = RichText::new("StoryLoom").font(FontId::new(size, serif())).color(BRAND_GOLD);
    ui.label(name.variation(b"wght", 500.0));
    ui.label(widgets::text(tr("Every thread of your story"), 14.0, 400.0, soft));
    ui.add_space(gap);
    if brand_button(ui, icons::FEATHER, tr("New book"), true).clicked() {
        *action = Some(Action::New { import: false });
    }
    ui.add_space(6.0);
    for (icon, label, what) in [
        (icons::FOLDER_OPEN, tr("Open…##a book"), Action::Pick),
        (icons::FILE_TEXT, tr("Start from a Word file…"), Action::New { import: true }),
        (icons::SPARKLES, tr("Try the sample book"), Action::Sample),
    ] {
        if brand_button(ui, icon, label, false).clicked() {
            *action = Some(what);
        }
    }
    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        promise(ui);
        ui.add_space(6.0);
        if brand_button(ui, icons::KEYBOARD, tr("Shortcuts##keys"), false).clicked() {
            *action = Some(Action::Shortcuts);
        }
        if brand_button(ui, icons::SETTINGS, tr("Settings"), false).clicked() {
            *action = Some(Action::Settings);
        }
    });
}

/// A second line of words starts below the first one, not below the sign.
fn promise(ui: &mut Ui) {
    const SIGN: f32 = 18.0;
    let words = tr("Never connects to the internet");
    let look = |s: &str| widgets::text(s, 12.0, 450.0, mix(BRAND_GREEN, Color32::WHITE, 0.5));
    let room = ui.available_width();
    let galley = WidgetText::from(look(words));
    let galley = galley.into_galley(ui, Some(TextWrapMode::Wrap), room - SIGN, TextStyle::Body);
    let (rect, r) = ui.allocate_exact_size(vec2(room, galley.size().y), Sense::hover());
    let sign = widgets::line(ui, look(icons::SHIELD), SIGN);
    ui.painter().galley(rect.min, sign, Color32::PLACEHOLDER);
    ui.painter().galley(rect.min + vec2(SIGN, 0.0), galley, Color32::PLACEHOLDER);
    r.widget_info(|| WidgetInfo::labeled(Role::Label, true, words));
}

/// `main` has a gold frame. The one filled button of the screen is beside the last book.
fn brand_button(ui: &mut Ui, icon: &str, label: &str, main: bool) -> Response {
    // Long words of some languages need a second line.
    let color =
        if main { mix(BRAND_GOLD, Color32::WHITE, 0.2) } else { mix(BRAND_GREEN, Color32::WHITE, 0.86) };
    let words = widgets::text(label, 14.0, if main { 600.0 } else { 500.0 }, color);
    let mode = Some(TextWrapMode::Wrap);
    let words = WidgetText::from(words).into_galley(ui, mode, ui.available_width() - 52.0, TextStyle::Body);
    let height = (if main { 44.0_f32 } else { 36.0 }).max(words.size().y + 14.0);
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let how = ui.ctx().animate_bool(r.id, r.hovered() || r.has_focus());
    let light = mix(BRAND_GREEN, Color32::WHITE, 0.86);
    ui.painter().rect_filled(rect, 10.0, mix(BRAND_GREEN, Color32::WHITE, how * 0.1));
    if main {
        let edge = Stroke::new(1.0, mix(BRAND_GREEN, BRAND_GOLD, 0.6 + how * 0.4));
        ui.painter().rect_stroke(rect, 10.0, edge, StrokeKind::Inside);
    }
    if r.has_focus() {
        ui.painter().rect_stroke(rect.expand(2.0), 12.0, Stroke::new(1.5, light), StrokeKind::Inside);
    }
    let y = rect.center().y;
    let sign = if main { color } else { mix(BRAND_GREEN, BRAND_GOLD, 0.85) };
    let icon = widgets::line(ui, widgets::text(icon, 17.0, 400.0, sign), 30.0);
    widgets::paint_line(ui, rect.left() + 14.0, y, icon);
    widgets::paint_line(ui, rect.left() + 44.0, y, words);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    r.on_hover_cursor(CursorIcon::PointingHand)
}

// --- without a book --------------------------------------------------------------------------

fn welcome(ui: &mut Ui, t: &Theme, action: &mut Option<Action>) {
    let top = ((ui.available_height() - 400.0) * 0.45).max(16.0);
    ui.add_space(top);
    ui.vertical_centered(|ui| {
        blank_page(ui, t);
        ui.add_space(18.0);
        let size = if ui.available_width() > 600.0 { 30.0 } else { 24.0 };
        ui.label(widgets::title(tr("Every book begins with an empty page."), size, t.text));
        let body = tr(
            "Give yours a name and write the first sentence. Characters, plot and places can come later: they all find their thread here.",
        );
        ui.add_space(2.0);
        let size = vec2(ui.available_width().min(500.0), 0.0);
        ui.allocate_ui_with_layout(size, Layout::top_down(Align::Center), |ui| {
            ui.label(widgets::text(body, 15.0, 400.0, t.muted));
        });
        ui.add_space(16.0);
        if widgets::primary(ui, t, icons::FEATHER, tr("Begin your book")).clicked() {
            *action = Some(Action::New { import: false });
        }
        ui.add_space(6.0);
        if widgets::quiet(ui, t, icons::FILE_TEXT, tr("I have a manuscript in Word")).clicked() {
            *action = Some(Action::New { import: true });
        }
    });
}

/// Sheets of paper, the top one with a first line and a cursor.
fn blank_page(ui: &mut Ui, t: &Theme) {
    let (rect, _) = ui.allocate_exact_size(vec2(170.0, 164.0), Sense::hover());
    let p = ui.painter();
    let paper = Rect::from_center_size(rect.center(), vec2(112.0, 148.0));
    for (dx, turn) in [(-9.0, -0.09f32), (8.0, 0.07)] {
        let mut sheet = epaint::RectShape::new(
            paper.translate(vec2(dx, 3.0)),
            4.0,
            mix(t.page, t.line, 0.35),
            Stroke::new(1.0, t.line),
            StrokeKind::Inside,
        );
        sheet = sheet.with_angle(turn);
        p.add(sheet);
    }
    p.add(t.shadow(16).as_shape(paper, 4.0));
    p.rect(paper, 4.0, t.page, Stroke::new(1.0, t.line), StrokeKind::Inside);
    let top = paper.top() + 40.0;
    p.hline(paper.left() + 18.0..=paper.left() + 62.0, top, Stroke::new(2.0, t.line));
    p.vline(paper.left() + 67.0, top - 8.0..=top + 7.0, Stroke::new(1.8, t.accent));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{prefs::Recent, theme::ThemeKind};
    use egui_kittest::{Harness, kittest::Queryable};

    #[test]
    fn a_full_shelf_opens_every_book() {
        clock::fix("2027-03-04T09:30");
        let recent = (0..20).map(|i| Recent {
            path: format!("/{i}.loom").into(),
            title: format!("Kitap {i}"),
            colors: (0..i % 8).map(loom_core::Rgb::nth).collect(),
            ..Recent::default()
        });
        let prefs = Prefs { recent: recent.collect(), ..Prefs::default() };
        let t = Theme::of(ThemeKind::Light);
        let mut ready = false;
        let mut h = Harness::builder().with_size(vec2(820.0, 560.0)).build_ui_state(
            move |ui, chosen: &mut Option<PathBuf>| {
                if !std::mem::replace(&mut ready, true) {
                    crate::theme::install_fonts(ui.ctx());
                } else if let Some(Action::Open(path)) = self::ui(ui, &t, &prefs, &BTreeSet::new()) {
                    *chosen = Some(path);
                }
            },
            None,
        );
        h.run_steps(4);
        h.get_by_label("Open Kitap 19").scroll_to_me();
        h.run_steps(20);
        h.get_by_label("Open Kitap 19").click();
        h.run_steps(4);
        assert_eq!(h.state().as_deref(), Some(std::path::Path::new("/19.loom")));
    }
}
