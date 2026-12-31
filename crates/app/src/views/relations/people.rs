//! The characters who are not on the chart yet.

use super::{Act, paint};
use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::*;
use loom_core::{SheetId, lang};

/// Somebody who is dragged from the list to the chart.
pub struct Waiting(pub SheetId);

const ROW: f32 = 44.0;

/// A line with portrait, name and something about the person.
pub fn row(ui: &mut Ui, cx: &mut Cx, id: SheetId, about: &str, name: &str, sense: Sense) -> Response {
    let t = cx.theme;
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), sense);
    if r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 8.0, t.hover);
    }
    paint::portrait(ui.painter(), cx, id, pos2(rect.left() + 21.0, rect.center().y), 14.0);
    let (x, room) = (rect.left() + 44.0, rect.width() - 74.0);
    let person = widgets::text(paint::name_of(cx.book, id), 13.0, 550.0, t.text);
    let person = widgets::line(ui, person, room);
    if about.trim().is_empty() {
        widgets::paint_line(ui, x, rect.center().y, person);
    } else {
        widgets::paint_line(ui, x, rect.center().y - 8.0, person);
        let about = widgets::line(ui, widgets::text(about, 11.5, 400.0, t.muted), room);
        widgets::paint_line(ui, x, rect.center().y + 9.0, about);
    }
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    r
}

pub fn ui(ui: &mut Ui, cx: &mut Cx, all: &[SheetId], search: &mut String, acts: &mut Vec<Act>) {
    let t = cx.theme;
    ui.horizontal(|ui| {
        ui.label(widgets::text(tr("Not on the chart"), 13.0, 600.0, t.text));
        ui.label(widgets::text(widgets::number(all.len()), 12.0, 450.0, t.muted));
    });
    if all.len() > 7 {
        widgets::search(ui, &t, tr("Find a character"), tr("Find a character"), search);
    } else {
        search.clear();
        ui.label(widgets::text(tr("Click or drag to add."), 12.0, 400.0, t.muted));
    }
    let wanted = lang::lower(cx.book.language, search.trim());
    let has = |id: &SheetId| {
        let sheet = cx.book.sheets.get(id);
        sheet.is_some_and(|s| lang::lower(cx.book.language, &s.name).contains(&wanted))
    };
    let found: Vec<SheetId> = all.iter().copied().filter(has).collect();
    if found.is_empty() {
        ui.label(widgets::text(tr("Nobody has this name."), 12.5, 400.0, t.muted));
    }
    let foot = if all.len() > 1 { 44.0 } else { 0.0 };
    ui.spacing_mut().item_spacing.y = 2.0;
    let area = ScrollArea::vertical().max_height(ui.available_height() - foot).auto_shrink([false, true]);
    area.show_rows(ui, ROW, found.len(), |ui, rows| {
        for id in &found[rows] {
            let about = cx.book.sheets.get(id).map(|s| s.tagline.clone()).unwrap_or_default();
            let name = tr!("Add {name}##a character, to the chart", name = paint::name_of(cx.book, *id));
            let r = ui.push_id(id, |ui| row(ui, cx, *id, &about, &name, Sense::click_and_drag())).inner;
            if r.hovered() {
                let at = r.rect.right_center() - vec2(16.0, 0.0);
                let font = FontId::proportional(15.0);
                ui.painter().text(at, Align2::CENTER_CENTER, icons::PLUS, font, t.accent);
            }
            r.dnd_set_drag_payload(Waiting(*id));
            if r.dragged()
                && let Some(p) = ui.input(|i| i.pointer.latest_pos())
            {
                let layer = LayerId::new(Order::Tooltip, Id::unique("waiting"));
                paint::portrait(&ui.ctx().layer_painter(layer), cx, *id, p, 24.0);
                ui.set_cursor_icon(CursorIcon::Grabbing);
            }
            if r.clicked() {
                acts.push(Act::Add(*id, None));
            }
        }
    });
    if foot > 0.0 {
        ui.add_space(8.0);
        if widgets::quiet(ui, &t, icons::USERS, tr("Add everybody")).clicked() {
            acts.push(Act::AddEverybody);
        }
    }
}
