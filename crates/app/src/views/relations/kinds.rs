//! How each kind of relation looks: a colour, a kind of line and a sign.

use crate::{i18n::tr, icons, theme::Theme, widgets};
use eframe::egui::*;
use loom_core::{RelationKind, Rgb};
use std::collections::HashSet;

pub const ALL: [RelationKind; 6] = [
    RelationKind::Family,
    RelationKind::Love,
    RelationKind::Friend,
    RelationKind::Rival,
    RelationKind::Command,
    RelationKind::Other,
];

pub fn name(kind: RelationKind) -> &'static str {
    match kind {
        RelationKind::Family => tr("Family##kind of relation"),
        RelationKind::Love => tr("Love##kind of relation"),
        RelationKind::Friend => tr("Friend##kind of relation"),
        RelationKind::Rival => tr("Rival##kind of relation"),
        RelationKind::Command => tr("Command##kind of relation: one gives the orders"),
        RelationKind::Other => tr("Other##kind of relation"),
    }
}
pub fn icon(kind: RelationKind) -> &'static str {
    match kind {
        RelationKind::Family => icons::HOUSE,
        RelationKind::Love => icons::HEART,
        RelationKind::Friend => icons::HANDSHAKE,
        RelationKind::Rival => icons::SWORDS,
        RelationKind::Command => icons::CROWN,
        RelationKind::Other => icons::LINK_2,
    }
}
pub fn color(t: &Theme, kind: RelationKind) -> Color32 {
    t.tint(
        Rgb::PALETTE[match kind {
            RelationKind::Family => 1,
            RelationKind::Love => 6,
            RelationKind::Friend => 3,
            RelationKind::Rival => 2,
            RelationKind::Command => 4,
            RelationKind::Other => 9,
        }],
    )
}

/// Points of one wave in the line between rivals.
const POINTS: usize = 8;

/// Paints a line in the style of its kind. `size` is 1 for the normal width.
pub fn paint(painter: &Painter, line: &[Pos2], kind: RelationKind, color: Color32, size: f32) {
    let (Some(&end), Some(&before)) = (line.last(), line.iter().rev().nth(2)) else { return };
    let stroke = |width: f32| Stroke::new(width * size, color);
    match kind {
        RelationKind::Family => {
            for side in [-1.7, 1.7] {
                painter.line(beside(line, |_| side * size), stroke(1.3));
            }
        }
        RelationKind::Love => _ = painter.line(line.to_vec(), stroke(2.6)),
        RelationKind::Friend => {
            painter.extend(Shape::dashed_line(line, stroke(1.8), 9.0 * size, 5.0 * size));
        }
        RelationKind::Rival => {
            // Even waves, whatever the length of the line; they end on the line itself.
            let length: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
            let waves = (length / (11.0 * size)).round().clamp(1.0, 200.0);
            let even = evenly(line, length, waves as usize * POINTS);
            let turn = std::f32::consts::TAU / POINTS as f32;
            painter.line(beside(&even, |i| (i as f32 * turn).sin() * 2.7 * size), stroke(1.7));
        }
        RelationKind::Command => {
            let d = (end - before).normalized();
            let (back, side) = (end - d * 11.0 * size, d.rot90() * 5.5 * size);
            let mut shaft = line.to_vec();
            while shaft.last().is_some_and(|p| p.distance(end) < 9.0 * size) {
                shaft.pop();
            }
            shaft.push(end - d * 9.0 * size);
            painter.line(shaft, stroke(1.8));
            painter.add(Shape::convex_polygon(vec![end, back + side, back - side], color, Stroke::NONE));
        }
        RelationKind::Other => {
            painter.extend(Shape::dotted_line(line, color, 5.5 * size, 1.3 * size));
        }
    }
}

/// The line moved aside, by a different distance at every point.
fn beside(line: &[Pos2], by: impl Fn(usize) -> f32) -> Vec<Pos2> {
    let last = line.len() - 1;
    let way = |i: usize| (line[(i + 1).min(last)] - line[i.saturating_sub(1)]).normalized().rot90();
    line.iter().enumerate().map(|(i, p)| *p + way(i) * by(i)).collect()
}
fn evenly(line: &[Pos2], length: f32, parts: usize) -> Vec<Pos2> {
    let (mut out, mut i, mut done) = (Vec::with_capacity(parts + 1), 0, 0.0);
    for n in 0..=parts {
        let wanted = length * n as f32 / parts as f32;
        while i + 2 < line.len() && done + line[i].distance(line[i + 1]) < wanted {
            done += line[i].distance(line[i + 1]);
            i += 1;
        }
        let part = (wanted - done) / line[i].distance(line[i + 1]).max(1e-6);
        out.push(line[i].lerp(line[i + 1], part.clamp(0.0, 1.0)));
    }
    out
}

/// A short piece of the line of a kind.
fn example(ui: &Ui, kind: RelationKind, from: Pos2, length: f32, color: Color32) {
    let line: Vec<Pos2> = (0..=12).map(|i| from + vec2(i as f32 * length / 12.0, 0.0)).collect();
    paint(ui.painter(), &line, kind, color, 1.0);
}

/// The name of a kind in the legend.
fn legend_label(ui: &Ui, kind: RelationKind, ink: Color32, room: f32) -> std::sync::Arc<Galley> {
    widgets::line(ui, widgets::text(name(kind), 12.5, 500.0, ink), room)
}
/// What a kind takes in the legend beside its name and the piece of its line.
const GAPS: f32 = 27.0;
/// The usual length of that piece, and the one where names need the room.
const LINE: f32 = 26.0;
const SHORT_LINE: f32 = 15.0;

/// Height of a row of the legend.
pub const LEGEND_ROW: f32 = 28.0;

/// The room the [`legend`] needs to show every name in full.
pub fn legend_width(ui: &Ui) -> f32 {
    ALL.iter().map(|k| legend_label(ui, *k, Color32::PLACEHOLDER, 120.0).size().x + GAPS + LINE).sum()
}
/// Whether the names need two rows even with short lines.
pub fn two_rows(ui: &Ui, room: f32) -> bool {
    legend_width(ui) - (LINE - SHORT_LINE) * ALL.len() as f32 > room
}

/// How long a name may be so that all fit into `room`: only the longest are shortened.
fn longest(mut widths: Vec<f32>, mut room: f32) -> f32 {
    widths.sort_by(f32::total_cmp);
    for (i, width) in widths.iter().enumerate() {
        let share = room / (widths.len() - i) as f32;
        if *width > share {
            return share.max(20.0);
        }
        room -= width;
    }
    120.0
}

/// The kinds as buttons that show and hide their lines, in one row or in two.
pub fn legend(ui: &mut Ui, t: &Theme, hidden: &mut HashSet<RelationKind>) {
    let in_row = if two_rows(ui, ui.available_width()) { ALL.len() / 2 } else { ALL.len() };
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        for row in ALL.chunks(in_row) {
            ui.horizontal(|ui| legend_row(ui, t, row, hidden));
        }
    });
}
fn legend_row(ui: &mut Ui, t: &Theme, kinds: &[RelationKind], hidden: &mut HashSet<RelationKind>) {
    let widths: Vec<_> = kinds.iter().map(|k| legend_label(ui, *k, t.text, 120.0).size().x).collect();
    let (room, names, count) = (ui.available_width(), widths.iter().sum::<f32>(), kinds.len() as f32);
    let sample = if names + (GAPS + LINE) * count > room { SHORT_LINE } else { LINE };
    let most = longest(widths, room - (GAPS + sample) * count);
    for kind in kinds.iter().copied() {
        let on = !hidden.contains(&kind);
        let ink = if on { t.text } else { t.faint };
        let label = legend_label(ui, kind, ink, most);
        let (width, label_cut) = (8.0 + sample + 7.0 + label.size().x + 10.0, label.elided);
        let (rect, r) = ui.allocate_exact_size(vec2(width, LEGEND_ROW), Sense::click());
        if r.hovered() {
            ui.painter().rect_filled(rect, 8.0, t.hover);
        }
        if r.has_focus() {
            ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
        }
        let color = if on { color(t, kind) } else { t.line };
        example(ui, kind, pos2(rect.left() + 8.0, rect.center().y), sample, color);
        let y = rect.center().y;
        let end = widgets::paint_line(ui, rect.left() + 15.0 + sample, y, label);
        if !on {
            ui.painter().hline(rect.left() + 15.0 + sample..=end, y, Stroke::new(1.0, t.faint));
        }
        r.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, on, name(kind)));
        let hint = if on { tr("Click to hide these lines") } else { tr("Click to show these lines") };
        let hint = if label_cut { format!("{}\n{hint}", name(kind)) } else { hint.into() };
        if r.on_hover_text(hint).clicked() && !hidden.remove(&kind) {
            hidden.insert(kind);
        }
    }
}

/// The kinds to choose from, two in a row if their names are short enough. Returns whether it changed.
pub fn picker(ui: &mut Ui, t: &Theme, value: &mut RelationKind) -> bool {
    let mut changed = false;
    let label = |ui: &Ui, kind, weight| {
        widgets::line(ui, widgets::text(name(kind), 12.5, weight, t.text), f32::INFINITY)
    };
    let half = ((ui.available_width() - 6.0) / 2.0).floor();
    let fits = ALL.iter().all(|k| label(ui, *k, 600.0).size().x + 50.0 <= half);
    let (width, in_row) = if fits { (half, 2) } else { (ui.available_width(), 1) };
    for pair in ALL.chunks(in_row) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for kind in pair.iter().copied() {
                let on = *value == kind;
                let (rect, r) = ui.allocate_exact_size(vec2(width, 32.0), Sense::click());
                let fill = if on {
                    t.selection
                } else if r.hovered() {
                    t.hover
                } else {
                    t.raised
                };
                let edge = if on || r.has_focus() { t.accent } else { t.line };
                ui.painter().rect(rect, 8.0, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
                let y = rect.center().y;
                example(ui, kind, pos2(rect.left() + 10.0, y), LINE, color(t, kind));
                let label = label(ui, kind, if on { 600.0 } else { 500.0 });
                widgets::paint_line(ui, rect.left() + 44.0, y, label);
                r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, name(kind)));
                if r.clicked() && !on {
                    (*value, changed) = (kind, true);
                }
            }
        });
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_longest_names_are_shortened() {
        assert_eq!(longest(vec![10.0, 30.0, 20.0, 90.0, 80.0, 40.0], 300.0), 120.0);
        assert_eq!(longest(vec![10.0, 30.0, 20.0, 90.0, 80.0, 40.0], 200.0), 50.0);
        assert_eq!(longest(vec![10.0; 6], -5.0), 20.0);
    }
}
