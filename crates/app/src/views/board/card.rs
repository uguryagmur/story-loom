//! One index card.

use super::{cards::Size, desk, fields::Set};
use crate::{
    i18n::tr,
    icons,
    theme::{Theme, mix, serif},
    tree,
    views::write::volume::length,
    widgets,
};
use eframe::egui::*;
use loom_core::{Book, Node, NodeId, NodeKind};
use std::sync::Arc;

const PAD: f32 = 16.0;

pub struct Face<'a> {
    pub id: NodeId,
    pub node: &'a Node,
    pub words: usize,
    /// What the card is coloured by; several share the stripe.
    pub colors: Vec<Color32>,
    pub size: Size,
    pub selected: bool,
    pub hover: f32,
}
/// Where the parts of a painted card are.
pub struct Parts {
    /// Below it a click means the synopsis.
    pub title_end: f32,
    /// The small marks for labels and plotlines, if there are any.
    pub marks: Rect,
}

/// The box and its coloured stripe.
pub fn back(ui: &Ui, t: &Theme, rect: Rect, colors: &[Color32], selected: bool, hover: f32) {
    let p = ui.painter();
    let base = colors.first().map_or(t.raised, |c| mix(t.raised, *c, if t.dark() { 0.09 } else { 0.06 }));
    if hover > 0.0 {
        let shadow = Shadow { color: t.shadow(14).color.gamma_multiply(hover), ..t.shadow(14) };
        p.add(shadow.as_shape(rect, 10));
    }
    let line = if selected {
        Stroke::new(2.0, t.accent)
    } else {
        Stroke::new(1.0, mix(t.line, t.faint, hover * 0.5))
    };
    p.rect(rect, 10.0, base, line, StrokeKind::Inside);
    let stripe =
        Rect::from_min_max(rect.min + vec2(7.0, 12.0), pos2(rect.left() + 10.0, rect.bottom() - 12.0));
    let part = stripe.height() / colors.len().max(1) as f32;
    for (i, c) in colors.iter().enumerate() {
        let top = stripe.top() + i as f32 * part;
        let gap = if i + 1 < colors.len() { 2.0 } else { 0.0 };
        p.rect_filled(Rect::from_x_y_ranges(stripe.x_range(), top..=top + part - gap), 1.5, *c);
    }
}
pub fn inside(rect: Rect) -> Rect {
    Rect::from_min_max(rect.min + vec2(PAD + 2.0, 13.0), rect.max - vec2(14.0, 10.0))
}

pub fn paint(ui: &Ui, book: &Book, t: &Theme, rect: Rect, face: &Face) -> Parts {
    let n = face.node;
    back(ui, t, rect, &face.colors, face.selected, face.hover);
    let area = inside(rect);
    let small = face.size == Size::Small;

    let untitled = n.title.is_empty();
    let color = if untitled || n.exclude { t.muted } else { t.text };
    let name = tree::name(book, face.id, None);
    let size = if small { 14.0 } else { 15.5 };
    let title = RichText::new(name).font(FontId::new(size, serif())).color(color).variation(b"wght", 550.0);
    let title = lines(ui, title, area.width(), if small { 1 } else { 2 });
    let title_end = area.top() + title.size().y + 3.0;
    ui.painter().galley(area.min, title, color);

    // From the bottom up; the synopsis gets the room between.
    let y = area.bottom() - 7.0;
    let mut right = area.right();
    if face.words > 0 {
        let words = if small { widgets::number(face.words) } else { length(book.language, face.words) };
        let words = widgets::line(ui, widgets::text(words, 12.0, 450.0, t.muted), 120.0);
        right -= words.size().x;
        widgets::paint_line(ui, right, y, words);
        right -= 10.0;
    }
    let marks = marks(ui, book, t, n, pos2(right, y));
    let left = area.left();
    let room = marks.left() - left - 6.0;
    let mut end = y - 12.0;
    if small {
        widgets::status_dot(ui.painter(), t, pos2(left + 4.0, y), n.status);
        let who = who_and_where(book, n).into_iter().map(|w| w.1).collect::<Vec<_>>().join(" · ");
        widgets::paint_line(
            ui,
            left + 14.0,
            y,
            widgets::line(ui, widgets::text(who, 12.0, 450.0, t.muted), room - 14.0),
        );
    } else {
        desk::status_line(ui, t, pos2(left, y), n.status, room);
        let who = who_and_where(book, n);
        let half = if who.len() > 1 { area.width() / 2.0 - 4.0 } else { area.width() };
        let mut x = left;
        for (icon, name) in &who {
            let i = widgets::line(ui, widgets::text(*icon, 12.5, 400.0, t.faint), 20.0);
            let after = widgets::paint_line(ui, x, y - 21.0, i) + 5.0;
            let name = widgets::line(ui, widgets::text(*name, 12.0, 450.0, t.muted), half - (after - x));
            x = widgets::paint_line(ui, after, y - 21.0, name).max(x) + 12.0;
        }
        if !who.is_empty() {
            end -= 21.0;
        }
    }

    const LINE: f32 = 17.0;
    let count = ((end - title_end - 2.0) / LINE) as usize;
    if count > 0 && !n.synopsis.is_empty() {
        let size = if small { 12.0 } else { 13.0 };
        let text = widgets::text(&n.synopsis, size, 400.0, t.muted).line_height(Some(LINE));
        ui.painter().galley(pos2(left, title_end + 2.0), lines(ui, text, area.width(), count), t.muted);
    }
    Parts { title_end, marks }
}

fn who_and_where<'a>(book: &'a Book, n: &Node) -> Vec<(&'static str, &'a str)> {
    let first = |set: Set| set.of(book, n).first().map(|s| s.0).filter(|s| !s.is_empty());
    let pov = first(Set::Pov).map(|s| (icons::EYE, s));
    pov.into_iter().chain(first(Set::Place).map(|s| (icons::MAP_PIN, s))).collect()
}

/// Bars for labels and dots for plotlines, ending at `end`.
fn marks(ui: &Ui, book: &Book, t: &Theme, n: &Node, end: Pos2) -> Rect {
    let mut x = end.x;
    for (_, c) in Set::Plotlines.of(book, n).iter().rev().take(5) {
        ui.painter().circle_filled(pos2(x - 4.0, end.y), 4.0, t.tint(*c));
        x -= 11.0;
    }
    for (_, c) in Set::Labels.of(book, n).iter().rev().take(4) {
        let bar = Rect::from_center_size(pos2(x - 2.0, end.y), vec2(4.0, 13.0));
        ui.painter().rect_filled(bar, 2.0, t.tint(*c));
        x -= 7.0;
    }
    Rect::from_min_max(pos2(x, end.y - 9.0), pos2(end.x, end.y + 9.0))
}

/// The names behind the marks, for the tooltip.
pub fn marks_text(book: &Book, n: &Node) -> String {
    let names = |set: Set| {
        let all: Vec<String> = set.of(book, n).iter().map(|s| s.0.to_owned()).collect();
        (!all.is_empty()).then(|| tr!("{label}: {value}", label = set.name(), value = widgets::list(all)))
    };
    [names(Set::Labels), names(Set::Plotlines)].into_iter().flatten().collect::<Vec<_>>().join("\n")
}

/// What screen readers say about a card.
pub fn spoken(book: &Book, n: &Node) -> String {
    debug_assert!(n.kind == NodeKind::Scene);
    let mut parts = vec![n.synopsis.clone(), widgets::status_name(n.status).into()];
    parts.extend(who_and_where(book, n).into_iter().map(|w| w.1.to_owned()));
    parts.push(marks_text(book, n).replace('\n', ". "));
    parts.retain(|p| !p.is_empty());
    parts.join(". ")
}

/// Wrapped text of at most `rows` lines, cut off with "…".
pub fn lines(ui: &Ui, text: RichText, width: f32, rows: usize) -> Arc<Galley> {
    let job = WidgetText::from(text).into_layout_job(ui.style(), TextStyle::Body.into(), Align::TOP);
    let mut job = Arc::unwrap_or_clone(job);
    job.wrap = epaint::text::TextWrapping { max_width: width.max(1.0), max_rows: rows, ..Default::default() };
    ui.painter().layout_job(job)
}
