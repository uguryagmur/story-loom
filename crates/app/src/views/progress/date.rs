//! Choosing a day in a small calendar.

use crate::{
    clock,
    i18n::{msg, number, tr},
    icons,
    theme::Theme,
    widgets::{self, line, paint_line, text},
};
use eframe::egui::*;
use jiff::{ToSpan, civil::Date};

const CELL: f32 = 38.0;

/// A button that shows the day and opens the calendar. Returns the new choice.
pub fn field(ui: &mut Ui, t: &Theme, name: &str, value: Option<&str>) -> Option<Option<String>> {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    let popup = Popup::from_toggle_button_response(&r)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .gap(4.0)
        .width(CELL * 7.0);
    let id = popup.get_id();
    let active = r.has_focus() || popup.is_open();
    let edge = if active {
        t.accent
    } else if r.hovered() {
        t.faint
    } else {
        t.line
    };
    ui.painter().rect(rect, 8.0, t.raised, Stroke::new(1.0, edge), StrokeKind::Inside);
    let (label, color) = value.map_or((tr("Choose a day").into(), t.faint), |d| (clock::spoken(d), t.text));
    let y = rect.center().y;
    paint_line(ui, rect.left() + 10.0, y, line(ui, text(label, 13.5, 400.0, color), rect.width() - 40.0));
    let at = pos2(rect.right() - 16.0, y);
    ui.painter().text(at, Align2::CENTER_CENTER, icons::CALENDAR, FontId::proportional(14.0), t.muted);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));

    let picked = popup.show(|ui| calendar(ui, t, id, value)).and_then(|p| p.inner);
    if picked.is_some() {
        Popup::close_id(ui.ctx(), id);
    }
    if !Popup::is_id_open(ui.ctx(), id) {
        ui.data_mut(|d| d.remove::<Date>(id));
    }
    picked
}

fn calendar(ui: &mut Ui, t: &Theme, id: Id, value: Option<&str>) -> Option<Option<String>> {
    let today: Date = clock::today().parse().ok()?;
    let chosen: Option<Date> = value.and_then(|v| v.parse().ok());
    let shown = ui.data(|d| d.get_temp(id)).unwrap_or(chosen.unwrap_or(today).max(today));
    let first = shown.first_of_month();
    let mut to = first;
    ui.set_width(CELL * 7.0);
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    ui.horizontal(|ui| {
        let steps = [
            (icons::CHEVRONS_LEFT, tr("Year before##button in a calendar"), -12),
            (icons::CHEVRON_LEFT, tr("Month before##button in a calendar"), -1),
            (icons::CHEVRON_RIGHT, tr("Next month"), 1),
            (icons::CHEVRONS_RIGHT, tr("Next year"), 12),
        ];
        for (i, (icon, name, months)) in steps.into_iter().enumerate() {
            if i == 2 {
                let (rect, _) = ui.allocate_exact_size(vec2(CELL * 7.0 - 120.0, 30.0), Sense::hover());
                let month = clock::month_year(&first.to_string());
                let l = line(ui, text(month, 13.5, 600.0, t.text), rect.width());
                paint_line(ui, rect.center().x - l.size().x / 2.0, rect.center().y, l);
            }
            let next = first.checked_add(months.months()).ok().filter(|d| d.last_of_month() >= today);
            ui.add_enabled_ui(next.is_some(), |ui| {
                if widgets::icon_button(ui, t, icon, name, false).clicked() {
                    to = next.unwrap_or(first);
                }
            });
        }
    });
    ui.add_space(4.0);
    let mut picked = None;
    let (all, _) = ui.allocate_exact_size(vec2(CELL * 7.0, 22.0 + 30.0 * 6.0), Sense::hover());
    let before = first.weekday().to_monday_zero_offset() as usize;
    for (i, name) in [
        msg!("Mo##Monday"),
        msg!("Tu##Tuesday"),
        msg!("We##Wednesday"),
        msg!("Th##Thursday"),
        msg!("Fr##Friday"),
        msg!("Sa##Saturday"),
        msg!("Su##Sunday"),
    ]
    .into_iter()
    .enumerate()
    {
        let at = all.min + vec2(CELL * (i as f32 + 0.5), 9.0);
        ui.painter().text(at, Align2::CENTER_CENTER, tr(name), FontId::proportional(11.0), t.faint);
    }
    for n in 0..first.days_in_month() as usize {
        let Ok(day) = first.checked_add((n as i64).days()) else { break };
        let (row, column) = ((before + n) / 7, (before + n) % 7);
        let min = all.min + vec2(CELL * column as f32, 22.0 + 30.0 * row as f32);
        let rect = Rect::from_min_size(min, vec2(CELL, 30.0)).shrink2(vec2(3.0, 1.0));
        let past = day < today;
        let r = ui.interact(rect, id.with(n), if past { Sense::hover() } else { Sense::click() });
        let on = chosen == Some(day);
        if on || (!past && (r.hovered() || r.has_focus())) {
            ui.painter().rect_filled(rect, 7.0, if on { t.fill } else { t.hover });
        } else if day == today {
            ui.painter().rect_stroke(rect, 7.0, Stroke::new(1.0, t.accent), StrokeKind::Inside);
        }
        let color = if on {
            t.on_fill
        } else if past {
            t.faint.gamma_multiply(0.6)
        } else {
            t.text
        };
        let label = number(n + 1);
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(13.0), color);
        let name = clock::spoken(&day.to_string());
        r.widget_info(|| WidgetInfo::selected(Role::Button, !past, on, &name));
        if r.clicked() {
            picked = Some(Some(day.to_string()));
        }
    }
    if value.is_some() && widgets::quiet(ui, t, icons::X, tr("No deadline")).clicked() {
        picked = Some(None);
    }
    ui.data_mut(|d| d.insert_temp(id, to));
    picked
}
