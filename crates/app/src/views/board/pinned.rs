//! The chapter whose cards are on screen, while its own heading is above the window. It is
//! also the short way to every other chapter.

use super::{
    cards::{INSET, scene_count},
    desk::Desk,
    layout::{Block, takes_cards},
};
use crate::tree::{self, Row};
use crate::{cx::Cx, i18n::tr, icons, theme::Theme, widgets};
use eframe::egui::*;
use loom_core::NodeKind;

pub const HEIGHT: f32 = 38.0;

pub fn heading(
    ui: &mut Ui,
    cx: &mut Cx,
    desk: &mut Desk,
    rows: &[Row],
    blocks: &[Block],
    area: Rect,
    top: f32,
) {
    let covers = |b: &&Block| takes_cards(b, rows) && b.cards_top < top + 4.0 && b.bottom > top + HEIGHT;
    let Some(block) = blocks.iter().find(covers) else { return };
    let Some(head) = block.head.map(|h| &rows[h]) else { return };
    let t = cx.theme;
    let bar = Rect::from_min_size(area.min, vec2(area.width(), HEIGHT));
    let r = ui.interact(bar, Id::unique("board-pinned"), Sense::click());
    let name = tree::name(cx.book, head.id, head.number);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, tr!("Go to a chapter: {name}", name = name)));

    let on = r.hovered() || r.has_focus() || Popup::is_id_open(ui.ctx(), Popup::default_response_id(&r));
    ui.painter().rect_filled(bar, 0.0, if on { t.hover } else { t.bg });
    ui.painter().hline(bar.x_range(), bar.bottom(), Stroke::new(1.0, t.line));
    let y = bar.center().y;
    let number = head.number.filter(|_| !cx.book.node(head.id).title.is_empty());
    let mut x = area.left() + INSET;
    if let Some(n) = number {
        let n = widgets::line(ui, widgets::title(n.to_string(), 15.0, t.faint), 60.0);
        x = widgets::paint_line(ui, x, y, n) + 9.0;
    }
    let scenes =
        widgets::line(ui, widgets::text(scene_count(block.cards.len()), 12.0, 450.0, t.muted), 160.0);
    let right = area.right() - INSET - scenes.size().x;
    widgets::paint_line(ui, right, y, scenes);
    let name = widgets::line(ui, widgets::title(name, 15.0, t.text), right - x - 36.0);
    x = widgets::paint_line(ui, x, y, name) + 8.0;
    widgets::paint_line(
        ui,
        x,
        y,
        widgets::line(ui, widgets::text(icons::CHEVRON_DOWN, 13.0, 400.0, t.muted), 20.0),
    );

    let here = head.id;
    let r = r.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tr("Go to a chapter"));
    widgets::menu(&r, 280.0, |ui| {
        ui.set_max_width(360.0);
        ScrollArea::vertical().max_height((area.height() - 80.0).clamp(160.0, 420.0)).show(ui, |ui| {
            for row in rows.iter().filter(|r| r.kind != NodeKind::Scene) {
                let name = tree::name(cx.book, row.id, row.number);
                if row.kind != NodeKind::Chapter {
                    group(ui, &t, &name);
                    continue;
                }
                let name = match row.number.filter(|_| !cx.book.node(row.id).title.is_empty()) {
                    Some(n) => format!("{n}  {name}"),
                    None => name,
                };
                let r = widgets::menu_choice(ui, &t, "", &name, row.id == here);
                if r.clicked() {
                    desk.select(cx, row.id);
                    desk.reveal = true;
                }
            }
        });
    });
}

/// A book or part above its chapters.
fn group(ui: &mut Ui, t: &Theme, name: &str) {
    ui.add_space(6.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    let name = widgets::line(ui, widgets::text(name, 11.5, 600.0, t.muted), rect.width() - 16.0);
    widgets::paint_line(ui, rect.left() + 9.0, rect.center().y, name);
}
