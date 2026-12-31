//! The pictures of the progress screen, drawn in the colours of the theme.

use super::facts::{Share, Volume, WEEKS, duration, written};
use crate::{
    clock,
    i18n::tr,
    theme::{Theme, mix},
    views::publish::books::spine,
    widgets::{self, line, number, paint_line, text},
};
use eframe::egui::*;
use loom_core::{Day, NodeId, Status};
use std::f32::consts::TAU;

/// A ring that closes when the goal is reached.
pub fn ring(ui: &mut Ui, t: &Theme, part: Option<f32>, size: f32) {
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let percent = part.map(|p| (p * 100.0).floor() as usize);
    let name = percent.map_or(tr("No goal yet").into(), |p| format!("{p} % {}", tr("of the goal")));
    r.widget_info(|| WidgetInfo::labeled(Role::Image, true, &name));
    let (center, radius, thick) = (rect.center(), size / 2.0 - 7.0, 11.0);
    ui.painter().circle_stroke(center, radius, Stroke::new(thick, t.hover));
    let shown = ui.ctx().animate_value_with_time(r.id, part.unwrap_or(0.0).min(1.0), 0.5);
    if shown > 0.0 {
        let color = if shown >= 1.0 { t.good } else { t.accent };
        let at = |a: f32| center + radius * Vec2::angled(a * TAU - TAU / 4.0);
        let steps = (shown * 120.0).ceil().max(1.0);
        let points = (0..=steps as usize).map(|i| at(shown * i as f32 / steps)).collect();
        ui.painter().line(points, Stroke::new(thick, color));
        for end in [at(0.0), at(shown)] {
            ui.painter().circle_filled(end, thick / 2.0, color);
        }
    }
    let middle = |y: f32, s: RichText| {
        let l = line(ui, s, size - 40.0);
        paint_line(ui, center.x - l.size().x / 2.0, center.y + y, l);
    };
    match percent {
        Some(p) => {
            middle(-7.0, widgets::title(format!("{p} %"), 32.0, t.text));
            middle(20.0, text(tr("of the goal"), 12.0, 450.0, t.muted));
        }
        None => middle(0.0, text(tr("No goal yet"), 13.0, 500.0, t.muted)),
    }
}

pub struct Column {
    pub value: usize,
    /// Below the column.
    pub label: String,
    pub tip: Vec<String>,
}

/// Columns side by side with an optional goal line. Returns the clicked one.
pub fn columns(
    ui: &mut Ui,
    t: &Theme,
    name: &str,
    items: &[Column],
    goal: Option<usize>,
    click: bool,
) -> Option<usize> {
    let sense = if click { Sense::click() } else { Sense::hover() };
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 190.0), sense);
    r.widget_info(|| WidgetInfo::labeled(Role::Image, true, name));
    if !ui.is_rect_visible(rect) || items.is_empty() {
        return None;
    }
    let most = items.iter().map(|c| c.value).max().unwrap_or(0).max(goal.unwrap_or(0)).max(1);
    let aim =
        goal.map(|g| line(ui, text(format!("{} {}", tr("Goal"), number(g)), 11.5, 600.0, t.accent), 140.0));
    let beside = aim.as_ref().map_or(0.0, |l| l.size().x + 10.0);
    let plot = Rect::from_min_max(rect.min + vec2(0.0, 22.0), rect.max - vec2(beside, 24.0));
    let slot = plot.width() / items.len() as f32;
    let wide = (slot * 0.68).min(64.0);
    let height = |v: usize| plot.height() * v as f32 / most as f32;
    let over = r
        .hover_pos()
        .filter(|p| p.x < plot.right())
        .map(|p| (((p.x - plot.left()) / slot) as usize).min(items.len() - 1));
    let soft = mix(t.raised, t.good, 0.55);
    for (i, c) in items.iter().enumerate() {
        let x = plot.left() + slot * (i as f32 + 0.5);
        let on = over == Some(i);
        if on {
            let back = Rect::from_x_y_ranges(x - slot / 2.0..=x + slot / 2.0, rect.y_range());
            ui.painter().rect_filled(back, 6.0, t.hover);
        }
        if c.value > 0 {
            let top = plot.bottom() - height(c.value).max(3.0);
            let bar = Rect::from_x_y_ranges(x - wide / 2.0..=x + wide / 2.0, top..=plot.bottom());
            let full = goal.is_none_or(|g| c.value >= g);
            let round = (wide / 4.0).min(5.0) as u8;
            let round = CornerRadius { nw: round, ne: round, sw: 0, se: 0 };
            ui.painter().rect_filled(bar, round, if full { t.good } else { soft });
            if slot > 44.0 {
                let l = line(ui, text(number(c.value), 11.5, 550.0, t.muted), slot);
                paint_line(ui, x - l.size().x / 2.0, top - 10.0, l);
            }
        }
        if !c.label.is_empty() {
            let color = if on { t.text } else { t.muted };
            // Labels of single days may be wider than their column.
            let l = line(ui, text(&c.label, 11.5, 450.0, color), if slot > 44.0 { slot - 8.0 } else { 80.0 });
            let half = l.size().x / 2.0;
            let x = x.clamp(rect.left() + half, (plot.right() + beside / 2.0 - half).max(rect.left() + half));
            paint_line(ui, x - half, rect.bottom() - 9.0, l);
        }
    }
    ui.painter().hline(plot.x_range(), plot.bottom(), Stroke::new(1.0, t.line));
    if items.iter().all(|c| c.value == 0) {
        let l = line(ui, text(tr("Every day you write gets a column here."), 13.0, 450.0, t.muted), 400.0);
        paint_line(ui, plot.center().x - l.size().x / 2.0, plot.center().y, l);
    }
    if let (Some(goal), Some(l)) = (goal, aim) {
        let y = plot.bottom() - height(goal);
        let ends = [pos2(plot.left(), y), pos2(plot.right(), y)];
        ui.painter().extend(Shape::dashed_line(&ends, Stroke::new(1.2, t.accent), 5.0, 4.0));
        paint_line(ui, plot.right() + 10.0, y, l);
    }
    let over = over?;
    let clicked = r.clicked();
    let r = if click { r.on_hover_cursor(CursorIcon::PointingHand) } else { r };
    tip(&r, t, &items[over].tip);
    clicked.then_some(over)
}

/// The books of a series below each other, all to the same scale: how long each is, on a
/// track that ends at its goal. Returns the clicked one.
pub fn books(ui: &mut Ui, t: &Theme, items: &[Volume]) -> Option<NodeId> {
    const LEFT: f32 = 30.0;
    ui.spacing_mut().item_spacing.y = 6.0;
    let most = items.iter().map(|v| v.words.max(v.goal.unwrap_or(0))).max().unwrap_or(0).max(1);
    let mut clicked = None;
    for v in items {
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
        let unit = if v.words == 1 && v.goal.is_none() { tr("word") } else { tr("words") };
        let words = match v.goal {
            Some(goal) => format!("{} {} {} {unit}", number(v.words), tr("of"), number(goal)),
            None => format!("{} {unit}", number(v.words)),
        };
        let percent = v.goal.map(|g| format!("{} %", v.words * 100 / g));
        let due = v.deadline.as_ref().map(|d| format!("{} {}", tr("until"), clock::spoken(d)));
        let facts = [due, Some(words), percent].into_iter().flatten().collect::<Vec<_>>().join("  ·  ");
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{}: {facts}", v.book.name)));
        if r.clicked() {
            clicked = Some(v.book.id);
        }
        let inside = rect.shrink2(vec2(0.0, 3.0));
        if r.hovered() || r.has_focus() {
            ui.painter().rect_filled(rect.expand2(vec2(10.0, 0.0)), 9.0, t.hover);
        }
        let y = inside.top() + 11.0;
        let facts = line(ui, text(facts, 12.5, 450.0, t.muted), rect.width() * 0.65);
        let end = rect.right() - facts.size().x;
        paint_line(ui, end, y, facts);
        spine(ui, ui.painter(), t, rect.left(), inside.center().y, &v.book);
        let left = rect.left() + LEFT;
        paint_line(ui, left, y, line(ui, text(&v.book.name, 13.5, 600.0, t.text), end - left - 16.0));
        let bar = |words: usize| {
            let width = ((rect.right() - left) * words as f32 / most as f32).max(6.0);
            Rect::from_min_size(pos2(left, inside.bottom() - 11.0), vec2(width, 8.0))
        };
        if let Some(goal) = v.goal {
            ui.painter().rect_filled(bar(goal), 4.0, mix(t.raised, t.line, 0.6));
        }
        if v.words > 0 {
            ui.painter().rect_filled(bar(v.words), 4.0, t.tint(v.book.color));
        }
        r.on_hover_cursor(CursorIcon::PointingHand);
    }
    clicked
}

/// A tooltip whose first line stands out.
fn tip(r: &Response, t: &Theme, lines: &[String]) {
    Tooltip::for_widget(r).at_pointer().show(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        for (i, l) in lines.iter().enumerate() {
            let (weight, color) = if i == 0 { (600.0, t.text) } else { (450.0, t.muted) };
            ui.label(text(l, 12.5, weight, color));
        }
    });
}

/// What a day brought, for tooltips.
pub fn day_tip(date: &str, day: &Day) -> Vec<String> {
    let mut out = vec![clock::spoken(date)];
    if day.added == 0 && day.minutes == 0 {
        out.push(tr("A day of rest").into());
        return out;
    }
    let words = written(day);
    out.push(format!("{} {}", number(words), if words == 1 { tr("word") } else { tr("words") }));
    let removed = i64::from(day.added) - day.net;
    if removed > 0 {
        let (new, gone) = (number(day.added as usize), number(usize::try_from(removed).unwrap_or(0)));
        out.push(format!("{new} {}, {gone} {}", tr("written"), tr("taken out")));
    }
    if day.minutes > 0 {
        out.push(duration(day.minutes.into()));
    }
    out
}

/// How dark a day is, 0 to 4. The daily goal, or the best day, is the darkest.
fn level(day: &Day, full: usize) -> usize {
    if day.added == 0 {
        return 0;
    }
    (written(day) * 4 / full.max(1)).clamp(1, 4)
}
fn shade(t: &Theme, level: usize) -> Color32 {
    if level == 0 {
        return mix(t.raised, t.line, if t.dark() { 0.75 } else { 0.55 });
    }
    mix(t.raised, t.good, [0.3, 0.52, 0.76, 1.0][level - 1])
}

/// A year of days, one column per week; `days` start on a Monday.
pub fn year(ui: &mut Ui, t: &Theme, days: &[(String, Day)], goal: Option<usize>) {
    const LEFT: f32 = 34.0;
    const TOP: f32 = 20.0;
    let width = ui.available_width();
    let step = ((width - LEFT) / WEEKS as f32).clamp(11.0, 20.0);
    // The latest weeks, if there is no room for all.
    let weeks = (((width - LEFT) / step) as usize).clamp(1, WEEKS);
    let all = days.len().div_ceil(7);
    let days = &days[7 * all.saturating_sub(weeks)..];
    let (rect, r) = ui.allocate_exact_size(vec2(width, TOP + step * 7.0), Sense::hover());
    r.widget_info(|| WidgetInfo::labeled(Role::Image, true, tr("Calendar of writing days")));
    if ui.is_rect_visible(rect) {
        let best = || days.iter().map(|d| written(&d.1)).max().unwrap_or(0);
        let full = goal.unwrap_or_else(best);
        let origin = rect.min + vec2(LEFT, TOP);
        for (i, name) in [(0, tr("Mon")), (2, tr("Wed")), (4, tr("Fri"))] {
            let l = line(ui, text(name, 11.0, 450.0, t.faint), LEFT);
            paint_line(ui, rect.left(), origin.y + step * (i as f32 + 0.5), l);
        }
        let pointer = r.hover_pos().map(|p| (p - origin) / step).filter(|p| p.x >= 0.0 && p.y >= 0.0);
        let over = pointer.map(|p| p.x as usize * 7 + (p.y as usize).min(6)).filter(|i| *i < days.len());
        let mut free = 0.0;
        let round = if step < 14.0 { 2.0 } else { 3.0 };
        for (i, (date, day)) in days.iter().enumerate() {
            let min = origin + step * vec2((i / 7) as f32, (i % 7) as f32);
            let cell = Rect::from_min_size(min, Vec2::splat(step - 3.0));
            ui.painter().rect_filled(cell, round, shade(t, level(day, full)));
            if over == Some(i) {
                ui.painter().rect_stroke(cell, round, Stroke::new(1.5, t.accent), StrokeKind::Outside);
            } else if i + 1 == days.len() {
                ui.painter().rect_stroke(cell, round, Stroke::new(1.2, t.text), StrokeKind::Inside);
            }
            // The name of a month above its first full week.
            if i % 7 == 0 && date.get(8..).is_some_and(|d| d <= "07") && min.x >= free {
                let month =
                    clock::spoken(date).split(' ').nth(1).unwrap_or("").chars().take(3).collect::<String>();
                let l = line(ui, text(month, 11.0, 450.0, t.muted), 40.0);
                if min.x + l.size().x <= rect.right() {
                    free = paint_line(ui, min.x, rect.top() + 8.0, l) + 8.0;
                }
            }
        }
        if let Some(i) = over {
            tip(&r, t, &day_tip(&days[i].0, &days[i].1));
        }
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.add_space(LEFT - 4.0);
        ui.label(text(tr("Less"), 11.5, 450.0, t.muted));
        for level in 0..=4 {
            let (cell, _) = ui.allocate_exact_size(Vec2::splat(11.0), Sense::hover());
            ui.painter().rect_filled(cell, 3.0, shade(t, level));
        }
        let more = if goal.is_some() { tr("Goal reached") } else { tr("More") };
        ui.label(text(more, 11.5, 450.0, t.muted));
    });
}

/// Height of [`shares`] with so many rows.
pub const ROW: f32 = 34.0;

/// One bar per line: name, how many scenes and which part of all.
pub fn shares(ui: &mut Ui, t: &Theme, items: &[Share], scenes: usize, most: usize) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let shown = if items.len() > most { most - 1 } else { items.len() };
    for s in &items[..shown] {
        let color = s.color.map_or(t.faint, |c| t.tint(c));
        bar(ui, t, &s.name, color, s.scenes, scenes);
    }
    if items.len() > shown {
        let more = format!("{} {}", tr("and more:"), items.len() - shown);
        let r = ui.label(text(more, 12.0, 450.0, t.muted));
        let names: Vec<_> = items[shown..].iter().map(|s| format!("{} {}", s.name, s.scenes)).collect();
        r.on_hover_text(names.join("\n"));
    }
}

/// The scenes by status, from the first idea to done.
pub fn statuses(ui: &mut Ui, t: &Theme, counts: &[usize; 5]) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let all = counts.iter().sum();
    for (s, n) in Status::ALL.into_iter().zip(counts) {
        bar(ui, t, widgets::status_name(s), widgets::status_color(t, s), *n, all);
    }
}

fn bar(ui: &mut Ui, t: &Theme, name: &str, color: Color32, count: usize, all: usize) {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let part = count as f32 / all.max(1) as f32;
    let percent = format!("{:.0} %", part * 100.0);
    r.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{name}: {count}, {percent}")));
    if !ui.is_rect_visible(rect) {
        return;
    }
    let y = rect.top() + 11.0;
    let n = line(ui, text(format!("{} · {percent}", number(count)), 12.0, 450.0, t.muted), 120.0);
    let left = rect.right() - n.size().x;
    paint_line(ui, left, y, n);
    paint_line(ui, rect.left(), y, line(ui, text(name, 12.5, 500.0, t.text), left - rect.left() - 10.0));
    let track = Rect::from_min_size(pos2(rect.left(), rect.top() + 22.0), vec2(rect.width(), 5.0));
    ui.painter().rect_filled(track, 2.5, t.hover);
    if count > 0 {
        let width = (track.width() * part).max(5.0);
        ui.painter().rect_filled(Rect::from_min_size(track.min, vec2(width, 5.0)), 2.5, color);
    }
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

    #[test]
    fn tooltips_tell_about_the_day() {
        let day = Day { net: 340, added: 620, minutes: 75 };
        let expect = ["4 March 2027", "340 words", "620 written, 280 taken out", "1 h 15 min"];
        assert_eq!(day_tip("2027-03-04", &day), expect);
        assert_eq!(day_tip("2027-03-04", &Day::default())[1], "A day of rest");
    }
}
