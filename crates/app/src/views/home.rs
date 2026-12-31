//! The first screen: the author's books, and the ways to a new one.

mod cards;
pub mod new_book;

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
    let hello = match hour {
        5..12 => tr("Good morning"),
        12..18 => tr("Good afternoon"),
        18..23 => tr("Good evening"),
        _ => tr("A quiet night to write"),
    };
    match author.split_whitespace().next() {
        Some(name) => format!("{hello}, {name}"),
        None => hello.into(),
    }
}

// --- the green side --------------------------------------------------------------------------

/// The mark of StoryLoom: threads woven into an open book. A drawing until the real logo comes.
pub fn logo(ui: &mut Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, size * 0.24, mix(BRAND_GREEN, Color32::BLACK, 0.25));
    p.rect_stroke(rect, size * 0.24, Stroke::new(size * 0.018, BRAND_GOLD), StrokeKind::Inside);
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * size;
    let line = |points: Vec<Pos2>, width: f32, color: Color32| {
        p.add(Shape::line(points, Stroke::new(size * width, color)));
    };
    // Two pages that rise from the spine.
    for side in [-1.0, 1.0] {
        for (i, y) in [0.70, 0.57, 0.44, 0.31].into_iter().enumerate() {
            let page = (0..=16).map(|k| {
                let x = k as f32 / 16.0;
                at(0.5 + side * x * 0.31, y + 0.07 * (1.0 - (x * std::f32::consts::PI).sin()) - 0.02 * x)
            });
            let color = if i == 0 { BRAND_GOLD } else { mix(BRAND_GREEN, BRAND_GOLD, 0.8 - i as f32 * 0.12) };
            line(page.collect(), if i == 0 { 0.034 } else { 0.022 }, color);
        }
        line(vec![at(0.5 + side * 0.31, 0.36), at(0.5 + side * 0.31, 0.75)], 0.022, BRAND_GOLD);
    }
    line(vec![at(0.5, 0.36), at(0.5, 0.78)], 0.034, BRAND_GOLD);
}

fn brand(ui: &mut Ui, action: &mut Option<Action>) {
    let soft = mix(BRAND_GREEN, Color32::WHITE, 0.66);
    ui.spacing_mut().item_spacing.y = 4.0;
    ui.add_space(8.0);
    logo(ui, 64.0);
    ui.add_space(14.0);
    let name = RichText::new("StoryLoom").font(FontId::new(34.0, serif())).color(BRAND_GOLD);
    ui.label(name.variation(b"wght", 500.0));
    ui.label(widgets::text(tr("Every thread of your story"), 14.0, 400.0, soft));
    ui.add_space(28.0);
    if brand_button(ui, icons::FEATHER, tr("New book"), true).clicked() {
        *action = Some(Action::New { import: false });
    }
    ui.add_space(6.0);
    for (icon, label, what) in [
        (icons::FOLDER_OPEN, tr("Open…"), Action::Pick),
        (icons::FILE_TEXT, tr("Start from a Word file…"), Action::New { import: true }),
        (icons::SPARKLES, tr("Try the sample book"), Action::Sample),
    ] {
        if brand_button(ui, icon, label, false).clicked() {
            *action = Some(what);
        }
    }
    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        let promise = format!("{}  {}", icons::SHIELD, tr("Never connects to the internet"));
        ui.label(widgets::text(promise, 12.0, 450.0, mix(BRAND_GREEN, Color32::WHITE, 0.5)));
        ui.add_space(6.0);
        if brand_button(ui, icons::KEYBOARD, tr("Shortcuts"), false).clicked() {
            *action = Some(Action::Shortcuts);
        }
        if brand_button(ui, icons::SETTINGS, tr("Settings"), false).clicked() {
            *action = Some(Action::Settings);
        }
    });
}

fn brand_button(ui: &mut Ui, icon: &str, label: &str, main: bool) -> Response {
    let height = if main { 44.0 } else { 36.0 };
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let how = ui.ctx().animate_bool(r.id, r.hovered() || r.has_focus());
    let light = mix(BRAND_GREEN, Color32::WHITE, 0.86);
    let (fill, color) = if main {
        (mix(BRAND_GOLD, Color32::WHITE, how * 0.22), BRAND_GREEN)
    } else {
        (mix(BRAND_GREEN, Color32::WHITE, how * 0.1), light)
    };
    ui.painter().rect_filled(rect, 10.0, fill);
    if r.has_focus() {
        ui.painter().rect_stroke(rect.expand(2.0), 12.0, Stroke::new(1.5, light), StrokeKind::Inside);
    }
    let y = rect.center().y;
    let sign = if main { color } else { mix(BRAND_GREEN, BRAND_GOLD, 0.85) };
    let icon = widgets::line(ui, widgets::text(icon, 17.0, 400.0, sign), 30.0);
    widgets::paint_line(ui, rect.left() + 14.0, y, icon);
    let label_line = widgets::text(label, 14.0, if main { 600.0 } else { 500.0 }, color);
    widgets::paint_line(ui, rect.left() + 44.0, y, widgets::line(ui, label_line, rect.width() - 52.0));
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
