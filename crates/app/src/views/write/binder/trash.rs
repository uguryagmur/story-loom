//! The trash below the tree: what went there, and the way back.

use super::{Binder, ROW};
use crate::tree::{self, Row};
use crate::{
    cx::Cx,
    i18n::{count, tr},
    icons,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use loom_core::{NodeId, NodeKind};

impl Binder {
    /// A whole book goes only after a question.
    pub(super) fn trash(&mut self, cx: &mut Cx, rows: &[Row], id: NodeId) {
        if cx.book.node(id).kind == NodeKind::Volume {
            self.farewell.ask(id);
        } else {
            self.put_away(cx, rows, id);
        }
    }

    fn put_away(&mut self, cx: &mut Cx, rows: &[Row], id: NodeId) {
        let Some(at) = tree::find(rows, id) else { return };
        let gone = tree::branch(rows, at);
        if cx.nav.node.and_then(|n| tree::find(rows, n)).is_some_and(|n| gone.contains(&n)) {
            let beside = |r: &&Row| r.up == rows[at].up;
            let next = rows.get(gone.end).filter(beside);
            let next = next.or_else(|| rows[..at].iter().rev().find(beside));
            let next = next.or(rows[at].up.map(|u| &rows[u])).or(rows.get(gone.end));
            cx.nav.node = next.map(|r| r.id);
        }
        cx.edit("move to trash", |b| b.trash_node(id));
        cx.say(tr("Moved to the trash"));
    }

    fn restore(cx: &mut Cx, id: NodeId) {
        cx.edit("restore", |b| b.restore(id));
        cx.nav.node = Some(id);
    }

    /// Returns where the trash is on screen, as a place to drop things.
    pub(super) fn trash_panel(&mut self, ui: &mut Ui, cx: &mut Cx) -> Rect {
        let t = cx.theme;
        let trashed = cx.book.trash().to_vec();
        let frame = Frame::new().inner_margin(Margin { top: 6, ..Margin::ZERO });
        let r = Panel::bottom("trash").resizable(false).frame(frame).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
            let over = self.drag.is_some() && ui.rect_contains_pointer(rect);
            if over || r.hovered() || r.has_focus() {
                ui.painter().rect_filled(rect, 7.0, if over { t.selection } else { t.hover });
            }
            let y = rect.center().y;
            let icon = widgets::line(ui, widgets::text(icons::TRASH_2, 14.0, 400.0, t.muted), 20.0);
            widgets::paint_line(ui, rect.left() + 6.0, y, icon);
            let label = widgets::line(
                ui,
                widgets::text(tr("Trash##the place for deleted scenes"), 13.0, 500.0, t.muted),
                150.0,
            );
            widgets::paint_line(ui, rect.left() + 28.0, y, label);
            if !trashed.is_empty() {
                let n = widgets::text(widgets::number(trashed.len()), 11.5, 450.0, t.muted);
                let n = widgets::line(ui, n, 60.0);
                widgets::paint_line(ui, rect.right() - 8.0 - n.size().x, y, n);
            }
            r.widget_info(|| {
                WidgetInfo::labeled(Role::Button, true, tr("Trash##the place for deleted scenes"))
            });
            if r.clicked() {
                self.trash_open = !self.trash_open;
            }
            if self.trash_open {
                self.trash_list(ui, cx, &trashed, &t);
            }
        });
        r.response.rect
    }

    fn trash_list(&mut self, ui: &mut Ui, cx: &mut Cx, trashed: &[NodeId], t: &Theme) {
        if trashed.is_empty() {
            ui.label(widgets::text(tr("The trash is empty."), 12.5, 400.0, t.muted));
            return;
        }
        ScrollArea::vertical().id_salt("trash").max_height(150.0).show(ui, |ui| {
            for id in trashed.iter().rev() {
                let name = tree::name(cx.book, *id, None);
                ui.horizontal(|ui| {
                    let room = ui.available_width() - 40.0;
                    let g = widgets::line(ui, widgets::text(&name, 13.0, 450.0, t.text), room - 28.0);
                    let (rect, _) = ui.allocate_exact_size(vec2(room, ROW), Sense::hover());
                    widgets::paint_line(ui, rect.left() + 28.0, rect.center().y, g);
                    let hint = tr!("Restore {name}", name = name);
                    if widgets::icon_button(ui, t, icons::ARCHIVE_RESTORE, &hint, false).clicked() {
                        Self::restore(cx, *id);
                    }
                });
            }
        });
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            if widgets::quiet(ui, t, "", tr("Empty trash…")).clicked() {
                self.asking = true;
            }
        });
    }

    pub(super) fn ask(&mut self, ctx: &Context, cx: &mut Cx) {
        if let Some(book) = self.farewell.ui(ctx, cx) {
            self.put_away(cx, &tree::rows(cx.book), book);
        }
        if !self.asking {
            return;
        }
        let words: usize = cx.book.trash().to_vec().iter().map(|id| cx.counts.words(cx.book, *id)).sum();
        let body = match cx.book.language.counts_characters() {
            true => count!(
                words,
                "Everything in the trash is deleted for good, together with its notes: {n} character.",
                "Everything in the trash is deleted for good, together with its notes: {n} characters.",
            ),
            false => count!(
                words,
                "Everything in the trash is deleted for good, together with its notes: {n} word.",
                "Everything in the trash is deleted for good, together with its notes: {n} words.",
            ),
        };
        let head = tr("Empty the trash?");
        if let Some(yes) = widgets::confirm(ctx, &cx.theme, "empty-trash", head, &body, tr("Empty trash")) {
            self.asking = false;
            if yes {
                cx.edit("empty trash", |b| b.empty_trash());
            }
        }
    }
}
