//! The year as a woven cloth: every day is a small piece of it, every week a column. Days with
//! more words are darker, and a day that reached its goal shines in gold.

use super::{
    charts::{day_tip, tip},
    facts::{WEEKS, written},
};
use crate::{
    i18n::{msg, tr},
    theme::{Theme, mix},
    widgets::{line, paint_line, text},
};
use eframe::egui::*;
use loom_core::{Day, Language};

const LEFT: f32 = 40.0;
const TOP: f32 = 22.0;
const MONTHS: [&str; 12] = [
    msg!("Jan##January"),
    msg!("Feb##February"),
    msg!("Mar##March"),
    msg!("Apr##April"),
    msg!("May##short name of the month"),
    msg!("Jun##June"),
    msg!("Jul##July"),
    msg!("Aug##August"),
    msg!("Sep##September"),
    msg!("Oct##October"),
    msg!("Nov##November"),
    msg!("Dec##December"),
];
/// The loose ends of the threads.
const FRINGE: f32 = 7.0;

/// How strong a day is, 0 to 4. The daily goal, or the best day, is the strongest.
fn level(day: &Day, full: usize) -> usize {
    if day.added == 0 {
        return 0;
    }
    (written(day) * 4 / full.max(1)).clamp(1, 4)
}
fn shade(t: &Theme, level: usize, goal: bool) -> Color32 {
    match level {
        0 => mix(t.raised, t.line, if t.dark() { 0.75 } else { 0.55 }),
        4 if goal => mix(t.accent, Color32::from_rgb(255, 214, 120), if t.dark() { 0.1 } else { 0.35 }),
        _ => mix(t.raised, t.good, [0.32, 0.54, 0.78, 1.0][level - 1]),
    }
}

/// One day: three threads, across or upright in turns, as in a plain weave.
fn weave(mesh: &mut Mesh, cell: Rect, upright: bool, color: Color32, t: &Theme) {
    const THREADS: usize = 3;
    let wide = cell.width() / THREADS as f32;
    let light = mix(color, Color32::WHITE, if t.dark() { 0.07 } else { 0.13 });
    for i in 0..THREADS {
        let from = i as f32 * wide;
        let thread = if upright {
            Rect::from_min_size(cell.min + vec2(from, 0.0), vec2(wide - 0.8, cell.height()))
        } else {
            Rect::from_min_size(cell.min + vec2(0.0, from), vec2(cell.width(), wide - 0.8))
        };
        mesh.add_colored_rect(thread, if i == 1 { light } else { color });
    }
}

/// A year of days, one column per week; `days` start on a Monday.
pub fn year(ui: &mut Ui, t: &Theme, language: Language, days: &[(String, Day)], goal: Option<usize>) {
    let width = ui.available_width();
    let room = width - LEFT - FRINGE;
    let step = (room / WEEKS as f32).clamp(11.0, 20.0);
    // The latest weeks, if there is no room for all.
    let weeks = ((room / step) as usize).clamp(1, WEEKS);
    let all = days.len().div_ceil(7);
    let days = &days[7 * all.saturating_sub(weeks)..];
    let (rect, r) = ui.allocate_exact_size(vec2(width, TOP + step * 7.0 + 4.0), Sense::hover());
    r.widget_info(|| WidgetInfo::labeled(Role::Image, true, tr("Calendar of writing days")));
    if ui.is_rect_visible(rect) {
        let origin = rect.min + vec2(LEFT, TOP);
        let pointer = r.hover_pos().map(|p| (p - origin) / step).filter(|p| p.x >= 0.0 && p.y >= 0.0);
        let over = pointer.map(|p| p.x as usize * 7 + (p.y as usize).min(6)).filter(|i| *i < days.len());
        cloth(ui, t, days, goal, origin, step, over);
        for (i, name) in [(0, tr("Mon##Monday")), (2, tr("Wed##Wednesday")), (4, tr("Fri##Friday"))] {
            let l = line(ui, text(name, 11.0, 450.0, t.muted), LEFT - FRINGE);
            paint_line(ui, rect.left(), origin.y + step * (i as f32 + 0.5), l);
        }
        let mut free = 0.0;
        for (week, (date, _)) in days.iter().step_by(7).enumerate() {
            // The name of a month above its first full week.
            let x = origin.x + week as f32 * step;
            if date.get(8..).is_some_and(|d| d <= "07") && x >= free {
                let month = date.get(5..7).and_then(|m| m.parse::<usize>().ok()).unwrap_or(1);
                let month = tr(MONTHS[(month - 1) % 12]);
                let l = line(ui, text(month, 11.0, 450.0, t.muted), 40.0);
                if x + l.size().x <= rect.right() {
                    free = paint_line(ui, x, rect.top() + 8.0, l) + 8.0;
                }
            }
        }
        if let Some(i) = over {
            tip(&r, t, &day_tip(language, &days[i].0, &days[i].1));
        }
    }
    legend(ui, t, goal.is_some());
}

fn cloth(
    ui: &Ui,
    t: &Theme,
    days: &[(String, Day)],
    goal: Option<usize>,
    origin: Pos2,
    step: f32,
    over: Option<usize>,
) {
    let best = || days.iter().map(|d| written(&d.1)).max().unwrap_or(0);
    let full = goal.unwrap_or_else(best);
    let at = |i: usize| {
        let min = origin + step * vec2((i / 7) as f32, (i % 7) as f32);
        Rect::from_min_size(min, Vec2::splat(step - 0.8))
    };
    let mut mesh = Mesh::default();
    for (i, (_, day)) in days.iter().enumerate() {
        weave(&mut mesh, at(i), (i / 7 + i % 7) % 2 == 1, shade(t, level(day, full), goal.is_some()), t);
    }
    // The cloth ends in loose threads on both sides.
    let ends = shade(t, 0, false);
    let last = days.len().saturating_sub(1);
    for row in 0..7 {
        let right = at(if row <= last % 7 {
            last - last % 7 + row
        } else {
            (last - last % 7 + row).saturating_sub(7)
        });
        for thread in 0..3 {
            let y = origin.y + step * row as f32 + (thread as f32 + 0.5) * step / 3.0 - 0.4;
            let long = FRINGE * [1.0, 0.65, 0.85][(row + thread) % 3];
            let left =
                Rect::from_min_max(pos2(origin.x - 1.5 - long, y - 0.6), pos2(origin.x - 1.5, y + 0.6));
            mesh.add_colored_rect(left, ends);
            let from = right.right() + 1.5;
            mesh.add_colored_rect(Rect::from_min_max(pos2(from, y - 0.6), pos2(from + long, y + 0.6)), ends);
        }
    }
    ui.painter().add(mesh);
    if !days.is_empty() {
        ui.painter().rect_stroke(at(last), 2.0, Stroke::new(1.4, t.text), StrokeKind::Outside);
    }
    if let Some(i) = over {
        ui.painter().rect_stroke(at(i), 2.0, Stroke::new(1.6, t.accent), StrokeKind::Outside);
    }
}

fn legend(ui: &mut Ui, t: &Theme, goal: bool) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.add_space(LEFT - 4.0);
        ui.label(text(tr("Less##fewer words, below a calendar"), 11.5, 450.0, t.muted));
        for level in 0..=4 {
            let (cell, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
            let mut mesh = Mesh::default();
            weave(&mut mesh, cell, level % 2 == 1, shade(t, level, goal), t);
            ui.painter().add(mesh);
        }
        let more = if goal {
            tr("Goal reached##of a day, below a calendar")
        } else {
            tr("More##more words, below a calendar")
        };
        ui.label(text(more, 11.5, 450.0, t.muted));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_writing_day_has_a_colour() {
        let day = |net, added| Day { net, added, minutes: 0 };
        let levels = [day(0, 0), day(-50, 40), day(100, 100), day(250, 300), day(499, 499), day(900, 900)];
        assert_eq!(levels.map(|d| level(&d, 500)), [0, 1, 1, 2, 3, 4]);
        assert_eq!(level(&day(0, 5), 0), 1);
    }
}
