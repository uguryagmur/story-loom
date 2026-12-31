//! The way to the goal: the words of the last months as a line, and where it leads.

use super::{charts::tip, facts::Facts};
use crate::{
    clock,
    i18n::{count, tr},
    theme::{Theme, mix},
    views::write::volume,
    widgets::{line, paint_line, text},
};
use eframe::egui::*;
use jiff::civil::Date;

const HEIGHT: f32 = 190.0;
/// The past gets at least this part of the width.
const PAST: f32 = 0.2;

/// How many words there were at the end of each day, from the first day of writing on.
fn totals(f: &Facts) -> Vec<usize> {
    let mut now = f.words as i64;
    let mut out = vec![];
    for (_, day) in f.days.iter().rev() {
        out.push(usize::try_from(now).unwrap_or(0));
        now -= day.net;
    }
    out.reverse();
    let first = f.days.iter().position(|d| d.1.added > 0).unwrap_or(f.days.len());
    // Text that came from a file has no day; the line then starts later.
    let empty = out.iter().rposition(|w| *w == 0).unwrap_or(0);
    out.split_off(first.saturating_sub(1).max(empty).min(out.len()))
}

fn days_until(f: &Facts, day: Date) -> Option<f32> {
    let today: Date = f.days.last()?.0.parse().ok()?;
    today.until(day).ok().map(|s| s.get_days() as f32)
}

/// Whether there is something to see: a goal ahead, and days that belong to these books.
pub fn shown(f: &Facts) -> bool {
    !f.shared && f.goal.is_some_and(|g| f.words < g) && f.days.iter().filter(|d| d.1.added > 0).count() > 2
}

pub fn chart(ui: &mut Ui, t: &Theme, f: &Facts) {
    let Some(goal) = f.goal else { return };
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    r.widget_info(|| WidgetInfo::labeled(Role::Image, true, tr("The way to the goal")));
    let past = totals(f);
    if !ui.is_rect_visible(rect) || past.len() < 2 {
        return;
    }
    let due = f.deadline.as_ref().and_then(|d| d.parse().ok()).and_then(|d| days_until(f, d));
    let due = due.filter(|d| *d > 0.0);
    let arrival = f.arrival.and_then(|d| days_until(f, d));
    let before = (past.len() - 1) as f32;
    let ahead = arrival.unwrap_or(0.0).max(due.unwrap_or(0.0)).max(7.0) * 1.04;
    let ahead = ahead.min(before.max(14.0) * (1.0 - PAST) / PAST);

    let plot = Rect::from_min_max(rect.min + vec2(0.0, 26.0), rect.max - vec2(0.0, 24.0));
    let x = |day: f32| plot.left() + plot.width() * (day + before) / (before + ahead);
    let y = |words: f32| plot.bottom() - plot.height() * (words / goal as f32).min(1.0);
    let now = pos2(x(0.0), y(f.words as f32));
    let p = ui.painter();

    // The cloth below the line gets lighter towards the ground.
    let points: Vec<Pos2> =
        past.iter().enumerate().map(|(i, w)| pos2(x(i as f32 - before), y(*w as f32))).collect();
    let mut mesh = Mesh::default();
    for (i, q) in points.iter().enumerate() {
        mesh.colored_vertex(*q, mix(t.raised, t.good, 0.34));
        mesh.colored_vertex(pos2(q.x, plot.bottom()), mix(t.raised, t.good, 0.08));
        if i > 0 {
            let n = 2 * i as u32;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n - 1, n, n + 1);
        }
    }
    p.add(mesh);
    p.hline(plot.x_range(), plot.bottom(), Stroke::new(1.0, t.line));
    let aim = Stroke::new(1.2, t.accent);
    p.extend(Shape::dashed_line(&[plot.left_top(), plot.right_top()], aim, 5.0, 4.0));
    p.line(points, Stroke::new(2.2, t.good));
    let small = |s: String, color| line(ui, text(s, 11.5, 550.0, color), 220.0);
    let goal_name = match f.language.counts_characters() {
        true => {
            count!(goal, "Goal: {n} character##length of a text", "Goal: {n} characters##length of a text")
        }
        false => count!(goal, "Goal: {n} word", "Goal: {n} words"),
    };
    let goal_name = small(goal_name, t.accent);
    paint_line(ui, plot.left(), plot.top() - 13.0, goal_name);

    if let Some(day) = arrival {
        let share = (ahead / day).min(1.0);
        let end = now.lerp(pos2(x(day), plot.top()), share);
        p.extend(Shape::dotted_line(&[now, end], t.good, 6.0, 1.5));
        if share >= 1.0 {
            p.circle(end, 5.0, t.good, Stroke::new(2.0, t.raised));
        }
    }
    let mut taken = vec![];
    // The names of the days below the line, without one over another.
    let mut name = |at: f32, s: String, color| {
        let l = small(s, color);
        let half = l.size().x / 2.0;
        let left = (at - half).clamp(plot.left(), plot.right() - 2.0 * half);
        let place = left - 8.0..=left + 2.0 * half + 8.0;
        if taken
            .iter()
            .any(|o: &std::ops::RangeInclusive<f32>| o.start() < place.end() && place.start() < o.end())
        {
            return;
        }
        taken.push(place);
        paint_line(ui, left, rect.bottom() - 9.0, l);
    };
    name(now.x, tr("Today").into(), t.text);
    if let (Some(day), Some(date)) = (due.filter(|d| *d <= ahead), &f.deadline) {
        p.vline(x(day), plot.y_range(), Stroke::new(1.2, mix(t.raised, t.danger, 0.7)));
        name(x(day), tr!("Deadline: {date}", date = clock::spoken(date)), t.danger);
    }
    if let (Some(day), Some(date)) = (arrival.filter(|d| *d <= ahead), f.arrival) {
        name(x(day), clock::spoken(&date.to_string()), t.good);
    }
    let first = f.days.len() - past.len();
    name(plot.left(), clock::spoken(&f.days[first].0), t.muted);
    p.circle(now, 5.0, t.good, Stroke::new(2.0, t.raised));

    let over = r.hover_pos().filter(|q| q.x <= now.x).map(|q| {
        (((q.x - plot.left()) / plot.width() * (before + ahead)).round().max(0.0) as usize)
            .min(past.len() - 1)
    });
    if let Some(i) = over {
        let at = pos2(x(i as f32 - before), y(past[i] as f32));
        p.vline(at.x, plot.y_range(), Stroke::new(1.0, t.line));
        p.circle(at, 4.0, t.raised, Stroke::new(2.0, t.good));
        tip(&r, t, &[clock::spoken(&f.days[first + i].0), volume::length(f.language, past[i])]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::Day;

    #[test]
    fn the_past_is_counted_back_from_today() {
        let day = |net: i64| (String::from("2027-03-04"), Day { net, added: net.max(0) as u32, minutes: 0 });
        let days = vec![day(0), day(0), day(100), day(-30), day(50)];
        let f = Facts { words: 1000, days, goal: Some(2000), ..Facts::default() };
        assert_eq!(totals(&f), [880, 980, 950, 1000]);
        assert!(!shown(&f), "two days are not a way yet");
        assert_eq!(totals(&Facts { words: 5, ..Facts::default() }), [0; 0]);
    }
}
