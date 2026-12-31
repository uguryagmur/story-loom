//! The trash below the tree: what went there, and the way back.

use super::{Binder, ROW};
use crate::tree::{self, Row};
use crate::{cx::Cx, i18n::tr, icons, theme::Theme, widgets};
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
        self.origins.insert(id, (rows[at].parent, rows[at].index));
        cx.edit("move to trash", |b| b.trash_node(id));
        cx.say(tr("Moved to the trash"));
    }

    fn restore(&mut self, cx: &mut Cx, id: NodeId) {
        let kind = cx.book.node(id).kind;
        let old = self.origins.remove(&id);
        let old = old.filter(|(p, _)| p.is_none_or(|p| cx.book.get(p).is_some() && cx.book.is_live(p)));
        let (parent, index) = old.unwrap_or_else(|| {
            let volume = kind == NodeKind::Volume;
            let end = (!volume).then(|| tree::place_after(cx.book, &tree::rows(cx.book), None, kind));
            end.map_or((None, usize::MAX), |(parent, index)| (Some(parent), index))
        });
        match cx.edit("restore", |b| tree::move_to(b, id, parent, index)) {
            Ok(()) => cx.nav.node = Some(id),
            Err(e) => cx.say(e.to_string()),
        }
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
            let label = widgets::line(ui, widgets::text(tr("Trash"), 13.0, 500.0, t.muted), 150.0);
            widgets::paint_line(ui, rect.left() + 28.0, y, label);
            if !trashed.is_empty() {
                let n = widgets::text(trashed.len().to_string(), 11.5, 450.0, t.muted);
                let n = widgets::line(ui, n, 60.0);
                widgets::paint_line(ui, rect.right() - 8.0 - n.size().x, y, n);
            }
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, tr("Trash")));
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
                    let hint = format!("{} {name}", tr("Restore"));
                    if widgets::icon_button(ui, t, icons::ARCHIVE_RESTORE, &hint, false).clicked() {
                        self.restore(cx, *id);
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
        let body = format!(
            "{} {} {}",
            tr("Everything in the trash is deleted for good, together with its notes:"),
            widgets::number(words),
            tr("words.")
        );
        let head = tr("Empty the trash?");
        if let Some(yes) = widgets::confirm(ctx, &cx.theme, "empty-trash", head, &body, tr("Empty trash")) {
            self.asking = false;
            if yes {
                cx.edit("empty trash", |b| b.empty_trash());
                self.origins.clear();
            }
        }
    }
}
