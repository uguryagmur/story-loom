//! The pictures of the progress screen, drawn in the colours of the theme.

use super::facts::{Share, Volume, duration, written};
use crate::{
    clock,
    i18n::{count, tr},
    theme::{Theme, mix},
    views::{
        publish::books::spine,
        world::picture::centred,
        write::volume::{Length, length},
    },
    widgets::{self, line, number, paint_line, text},
};
use eframe::egui::*;
use loom_core::{Day, Language, NodeId, Status};
use std::f32::consts::TAU;

/// A ring that closes when the goal is reached, with the goal of the day as a finer one inside.
pub fn ring(ui: &mut Ui, t: &Theme, part: Option<f32>, today: Option<f32>, size: f32) {
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let done = part.map(|p| (p * 100.0).floor() as usize);
    let name = done.map_or(tr("No goal yet").into(), |p| tr!("{n} % of the goal", n = p));
    r.widget_info(|| WidgetInfo::labeled(Role::Image, true, &name));
    let center = rect.center();
    let arc = |radius: f32, thick: f32, part: f32, id: Id, color: Color32| {
        ui.painter().circle_stroke(center, radius, Stroke::new(thick, mix(t.raised, t.line, 0.6)));
        let shown = ui.ctx().animate_value_with_time(id, part.min(1.0), 0.5);
        if shown <= 0.0 {
            return;
        }
        let at = |a: f32| center + radius * Vec2::angled(a * TAU - TAU / 4.0);
        let steps = (shown * 120.0).ceil().max(1.0);
        let points = (0..=steps as usize).map(|i| at(shown * i as f32 / steps)).collect();
        ui.painter().line(points, Stroke::new(thick, color));
        for end in [at(0.0), at(shown)] {
            ui.painter().circle_filled(end, thick / 2.0, color);
        }
    };
    let whole = part.unwrap_or(0.0);
    arc(size / 2.0 - 7.0, 11.0, whole, r.id, if whole >= 1.0 { t.good } else { t.accent });
    if let Some(today) = today {
        arc(size / 2.0 - 20.0, 5.0, today, r.id.with("today"), t.good);
    }
    let middle = |y: f32, s: RichText| {
        let inside = if today.is_some() { 60.0 } else { 32.0 };
        let l = centred(ui, s, size - inside);
        let top = center + vec2(0.0, y - l.size().y / 2.0);
        ui.painter().galley(top, l, t.text);
    };
    match done {
        Some(p) => {
            middle(-7.0, widgets::title(percent(p), 32.0, t.text));
            middle(20.0, text(tr("of the goal##below a large “45 %”"), 12.0, 450.0, t.muted));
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
    let aim = goal.map(|g| {
        line(ui, text(tr!("Goal: {n}##how many words a day", n = number(g)), 11.5, 600.0, t.accent), 140.0)
    });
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
    // Labels of single days may be wider than their column, up to the next one. Where they have
    // no room even so, every other one is left out.
    let after = |i: usize| items[i + 1..].iter().filter(|c| !c.label.is_empty()).count();
    let free = |i: usize| items[i + 1..].iter().take_while(|c| c.label.is_empty()).count() + 1;
    let room = |i: usize| if slot > 44.0 { slot - 8.0 } else { (slot * free(i) as f32 - 8.0).max(80.0) };
    let fits = |i: usize, c: &Column| {
        line(ui, text(&c.label, 11.5, 450.0, t.muted), f32::INFINITY).size().x <= room(i)
    };
    let all_labels = slot > 44.0 || items.iter().enumerate().all(|(i, c)| fits(i, c));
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
        if !c.label.is_empty() && (all_labels || after(i) % 2 == 0) {
            let color = if on { t.text } else { t.muted };
            let l = line(
                ui,
                text(&c.label, 11.5, 450.0, color),
                if all_labels { room(i) } else { 2.0 * room(i) },
            );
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
pub fn books(ui: &mut Ui, t: &Theme, language: Language, items: &[Volume]) -> Option<NodeId> {
    const LEFT: f32 = 30.0;
    ui.spacing_mut().item_spacing.y = 6.0;
    let most = items.iter().map(|v| v.words.max(v.goal.unwrap_or(0))).max().unwrap_or(0).max(1);
    let mut clicked = None;
    for v in items {
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
        let length = Length { words: v.words, goal: v.goal }.spoken(language);
        let part = v.goal.map(|g| percent(v.words * 100 / g));
        let due = v.deadline.as_ref().map(|d| tr!("until {date}##the deadline", date = clock::spoken(d)));
        let facts = [due, Some(length), part].into_iter().flatten().collect::<Vec<_>>().join("  ·  ");
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{}: {facts}", v.book.name)));
        if r.clicked() {
            clicked = Some(v.book.id);
        }
        let inside = rect.shrink2(vec2(0.0, 3.0));
        if r.hovered() || r.has_focus() {
            ui.painter().rect_filled(rect.expand2(vec2(10.0, 0.0)), 9.0, t.hover);
        }
        let y = inside.top() + 11.0;
        let name = |room| line(ui, text(&v.book.name, 13.5, 600.0, t.text), room);
        let beside = rect.width() - LEFT - 16.0 - name(f32::INFINITY).size().x;
        let facts = line(ui, text(facts, 12.5, 450.0, t.muted), beside.max(rect.width() * 0.65));
        let end = rect.right() - facts.size().x;
        paint_line(ui, end, y, facts);
        spine(ui, ui.painter(), t, rect.left(), inside.center().y, &v.book);
        let left = rect.left() + LEFT;
        paint_line(ui, left, y, name(end - left - 16.0));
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
pub fn tip(r: &Response, t: &Theme, lines: &[String]) {
    Tooltip::for_widget(r).at_pointer().show(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        let look = |i| if i == 0 { (600.0, t.text) } else { (450.0, t.muted) };
        let all = lines.iter().enumerate().map(|(i, l)| (l, look(i)));
        // As wide as these lines, not as those of the column where the mouse was before.
        let wide = |(l, (weight, color)): (&String, (f32, Color32))| {
            line(ui, text(l, 12.5, weight, color), 320.0).size().x.ceil()
        };
        let wide = all.clone().map(wide).fold(0.0, f32::max);
        ui.set_min_width(wide);
        for (l, (weight, color)) in all {
            ui.label(text(l, 12.5, weight, color));
        }
    });
}

/// What a day brought, for tooltips.
pub fn day_tip(language: Language, date: &str, day: &Day) -> Vec<String> {
    let mut out = vec![clock::spoken(date)];
    if day.added == 0 && day.minutes == 0 {
        out.push(tr("A day of rest").into());
        return out;
    }
    out.push(length(language, written(day)));
    let removed = i64::from(day.added) - day.net;
    if removed > 0 {
        let gone = usize::try_from(removed).unwrap_or(0);
        let (written, deleted) = match language.counts_characters() {
            true => (
                count!(
                    day.added as usize,
                    "{n} character written##length of a text",
                    "{n} characters written##length of a text"
                ),
                count!(
                    gone,
                    "{n} character deleted##length of a text",
                    "{n} characters deleted##length of a text"
                ),
            ),
            false => (
                count!(day.added as usize, "{n} word written", "{n} words written"),
                count!(gone, "{n} word deleted", "{n} words deleted"),
            ),
        };
        out.push(tr!(
            "{written}, {deleted}##such as “6 words written, 2 words deleted”",
            written = written,
            deleted = deleted
        ));
    }
    if day.minutes > 0 {
        out.push(duration(day.minutes.into()));
    }
    out
}

fn percent(n: usize) -> String {
    tr!("{n} %", n = number(n))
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
        let more = count!(items.len() - shown, "and {n} more", "and {n} more##in a list of names");
        let r = ui.label(text(more, 12.0, 450.0, t.muted));
        let names: Vec<_> =
            items[shown..].iter().map(|s| format!("{}  {}", s.name, number(s.scenes))).collect();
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
    let percent = percent((part * 100.0).round() as usize);
    r.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{name}: {}, {percent}", number(count))));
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
    fn tooltips_tell_about_the_day() {
        let day = Day { net: 340, added: 620, minutes: 75 };
        let expect = ["4 March 2027", "340 words", "620 words written, 280 words deleted", "1 h 15 min"];
        assert_eq!(day_tip(Language::Turkish, "2027-03-04", &day), expect);
        assert_eq!(day_tip(Language::Turkish, "2027-03-04", &Day::default())[1], "A day of rest");
        let small = Day { net: 1, added: 2, minutes: 0 };
        assert_eq!(
            day_tip(Language::Turkish, "2027-03-04", &small)[1..],
            ["1 word", "2 words written, 1 word deleted"]
        );
    }
}
