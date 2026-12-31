//! Portraits, lines and labels as they appear on the chart.

use super::{geometry, kinds};
use crate::{cx::Cx, i18n::tr, theme::Theme, widgets};
use eframe::egui::*;
use loom_core::{Book, Relation, RelationId, RelationKind, Sheet, SheetId, lang};
use std::sync::Arc;

/// Somebody on the chart in this frame, in screen coordinates.
pub struct Person {
    pub id: SheetId,
    pub at: Pos2,
    pub radius: f32,
    /// 1 for somebody who is there; less for others.
    pub alpha: f32,
    /// Can be clicked: is there, or is shown faintly.
    pub shown: bool,
    /// Comes into the story in this scene.
    pub new: bool,
    pub in_scene: bool,
    pub selected: bool,
    pub name: Option<Arc<Galley>>,
}
impl Person {
    pub fn name_rect(&self) -> Option<Rect> {
        let size = self.name.as_ref()?.size() + vec2(8.0, 2.0);
        Some(Rect::from_center_size(self.at + vec2(0.0, self.radius + 7.0 + size.y / 2.0), size))
    }
    pub fn portrait_rect(&self) -> Rect {
        Rect::from_center_size(self.at, Vec2::splat(self.radius * 2.0))
    }
    /// Portrait and name.
    pub fn rect(&self) -> Rect {
        self.name_rect().map_or(self.portrait_rect(), |n| n.union(self.portrait_rect()))
    }
}

pub struct Line {
    pub id: RelationId,
    pub kind: RelationKind,
    pub points: Vec<Pos2>,
    pub alpha: f32,
    pub shown: bool,
    /// Starts in this scene, or was over after the one before.
    pub new: bool,
    pub ended: bool,
    /// Not there, or aside of the person one looks at; its label comes last.
    pub weak: bool,
    pub selected: bool,
    pub label: Option<Arc<Galley>>,
    /// The box of the sign and the label; empty when the chart is too small for them.
    pub chip: Rect,
}

pub fn name(s: &Sheet) -> &str {
    if s.name.trim().is_empty() { tr("Without a name") } else { &s.name }
}
pub fn name_of(book: &Book, id: SheetId) -> &str {
    book.sheets.get(&id).map_or(tr("Without a name"), |s| name(s))
}
/// "Ela and Suna: sisters", "Holt leads İlyas: Command".
pub fn describe(book: &Book, r: &Relation) -> String {
    let what = if r.label.is_empty() { kinds::name(r.kind) } else { &r.label };
    tr!("{label}: {value}", label = pair(book, r.kind, r.from, r.to), value = what)
}
/// "Ela and Suna", "Holt leads Ela"
pub fn pair(book: &Book, kind: RelationKind, from: SheetId, to: SheetId) -> String {
    let (one, other) = (name_of(book, from), name_of(book, to));
    if kind == RelationKind::Command {
        tr!("{one} leads {other}##gives the orders", one = one, other = other)
    } else {
        tr!("{one} and {other}##two people", one = one, other = other)
    }
}

/// A round picture, or the first letter on the colour of the character.
pub fn portrait(painter: &Painter, cx: &mut Cx, id: SheetId, at: Pos2, radius: f32) {
    let (t, language) = (cx.theme, cx.book.language);
    let Some(sheet) = cx.book.sheets.get(&id).cloned() else { return };
    let tint = t.tint(sheet.color);
    let side = if radius * painter.pixels_per_point() > 128.0 { 512 } else { 256 };
    let picture = sheet.image.and_then(|i| cx.images.get(painter.ctx(), cx.book, i, side));
    let rect = Rect::from_center_size(at, Vec2::splat(radius * 2.0));
    if let Some(picture) = picture {
        // The largest square; of tall pictures the upper part, where faces are.
        let size = picture.resolution_vec2();
        let part = Vec2::splat(size.min_elem()) / size;
        let uv = Rect::from_min_size(((Vec2::splat(1.0) - part) * vec2(0.5, 0.2)).to_pos2(), part);
        let round = CornerRadius::same(radius.min(255.0) as u8);
        painter.add(epaint::RectShape::filled(rect, round, Color32::WHITE).with_texture(picture.id(), uv));
    } else {
        painter.circle_filled(at, radius, t.wash(sheet.color));
        let first: String = sheet.name.trim().chars().take(1).collect();
        let first = lang::upper(language, if first.is_empty() { "?" } else { &first });
        let font = FontId::new((radius * 1.9).round() / 2.0, crate::theme::serif());
        painter.text(at, Align2::CENTER_CENTER, first, font, tint);
    }
    painter.circle_stroke(at, radius, Stroke::new((radius * 0.055).clamp(1.2, 3.0), tint));
}

fn faded(painter: &Painter, alpha: f32) -> Painter {
    let mut p = painter.clone();
    p.multiply_opacity(alpha);
    p
}

/// `part` is how much of the way into the scene is done.
pub fn person(painter: &Painter, cx: &mut Cx, p: &Person, target: bool, part: f32) {
    let t = cx.theme;
    let painter = &faded(painter, p.alpha);
    let r = p.radius;
    if p.new {
        painter.circle_filled(p.at, r + 10.0 + 14.0 * (1.0 - part), t.accent.gamma_multiply(0.22 * part));
    }
    if p.selected || target {
        painter.circle(p.at, r + 8.0, t.selection, Stroke::new(1.5, t.accent));
    }
    // Lines end before the portrait; this keeps those that pass behind it away, too.
    painter.circle_filled(p.at, r + 3.0, if p.selected { t.selection } else { t.bg });
    portrait(painter, cx, p.id, p.at, r);
    if p.in_scene {
        painter.circle_stroke(p.at, r + 4.5, Stroke::new(2.2, t.accent));
    }
    if let (Some(name), Some(rect)) = (&p.name, p.name_rect()) {
        painter.rect_filled(rect, 5.0, t.bg.gamma_multiply(0.86));
        painter.galley(rect.min + vec2(4.0, 1.0), name.clone(), t.text);
    }
}

/// A new line grows from one to the other while the scene comes on.
pub fn line(painter: &Painter, t: &Theme, l: &Line, zoom: f32, hovered: bool, part: f32) {
    let painter = &faded(painter, l.alpha);
    let size = zoom.clamp(0.6, 1.4);
    let there = if l.new { (l.points.len() as f32 * part).ceil() as usize } else { l.points.len() };
    let points = &l.points[..there.min(l.points.len())];
    if l.selected || l.new {
        painter.line(points.to_vec(), Stroke::new(10.0 * size, t.selection));
    }
    let color = kinds::color(t, l.kind);
    kinds::paint(painter, points, l.kind, color, if hovered { size * 1.35 } else { size });
}

/// Room for the sign and the label. Without a label there is only the sign.
pub fn chip_size(label: Option<&Galley>, zoom: f32) -> Vec2 {
    let k = chip_scale(zoom);
    vec2(label.map_or(22.0 * k, |g| g.size().x + 32.0 * k), 22.0 * k)
}
/// Labels grow with the chart, but only a little, and never get too small to read.
pub fn chip_scale(zoom: f32) -> f32 {
    ((23.0 * zoom).round() / 23.0).clamp(1.0, 1.35)
}

pub fn chip(painter: &Painter, t: &Theme, l: &Line, zoom: f32, hovered: bool, part: f32) {
    let k = chip_scale(zoom);
    if !l.chip.is_positive() {
        return;
    }
    let painter = &faded(painter, if l.new { l.alpha * part } else { l.alpha });
    let color = kinds::color(t, l.kind);
    let label = l.label.as_ref().filter(|_| l.chip.width() > l.chip.height() + 1.0);
    let fill = if l.selected {
        t.selection
    } else if hovered {
        t.hover
    } else {
        t.raised
    };
    let edge = if l.selected || l.new { t.accent } else { crate::theme::mix(t.line, color, 0.35) };
    painter.rect(l.chip, 11.0 * k, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    let sign = l.chip.left_center() + vec2(if label.is_some() { 13.0 } else { 11.0 } * k, 0.0);
    painter.text(sign, Align2::CENTER_CENTER, kinds::icon(l.kind), FontId::proportional(11.5 * k), color);
    if let Some(label) = label {
        let at = pos2(l.chip.left() + 23.0 * k, l.chip.center().y - label.size().y / 2.0);
        painter.galley(at, label.clone(), t.text);
        if l.ended {
            painter.hline(at.x..=at.x + label.size().x, l.chip.center().y, Stroke::new(1.2, t.text));
        }
    }
}

/// The text beside the sign of a relation.
pub fn label(ui: &Ui, t: &Theme, r: &Relation, line: &[Pos2], zoom: f32) -> Option<Arc<Galley>> {
    let text = widgets::text(r.label.trim(), 11.5 * chip_scale(zoom), 500.0, t.text);
    // On a level line there is only room between the two people; elsewhere above and below, too.
    let way = *line.last()? - *line.first()?;
    let room = if way.y.abs() > way.x.abs() * 0.4 { f32::INFINITY } else { way.length() - 38.0 };
    let room = room.min((160.0 * zoom).max(96.0));
    let shown = zoom > 0.5 && room > 34.0 && !r.label.trim().is_empty();
    shown.then(|| widgets::line(ui, text, room))
}

pub fn name_line(ui: &Ui, t: &Theme, s: &Sheet, zoom: f32, strong: bool) -> Option<Arc<Galley>> {
    // Whole and half sizes only: every size needs its own letters in memory.
    let size = ((13.0 * zoom * 2.0).round() / 2.0).clamp(10.5, 18.0);
    let text = widgets::text(name(s), size, if strong { 700.0 } else { 550.0 }, t.text);
    geometry::names_fit(zoom).then(|| widgets::line(ui, text, (150.0 * zoom).max(76.0)))
}
