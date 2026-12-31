//! The outline: a table in the order of the manuscript whose cells are edited in place.

use super::{
    card::lines,
    cards::{scene_count, sums},
    cells::{PAD, Table, Total, chips, goal, goal_bar, names, totals},
    columns::{Column, Columns, TITLE},
    desk::{self, Desk},
    fields::{self, Field, Look},
};
use crate::tree::{self, Row};
use crate::views::write::volume::{self, Length};
use crate::{
    cx::{Command, Cx},
    i18n::tr,
    icons,
    theme::mix,
    widgets,
};
use eframe::egui::*;
use loom_core::{Node, NodeId, NodeKind, Status};
use std::{collections::BTreeSet, ops::RangeInclusive};

const HEAD: f32 = 32.0;
const FOOT: f32 = 36.0;
const INDENT: f32 = 18.0;
/// The back of a book beside its title.
const SPINE: f32 = 20.0;

#[derive(Default)]
pub struct Outline {
    pub columns: Columns,
    closed: BTreeSet<NodeId>,
}

fn height(kind: NodeKind) -> f32 {
    match kind {
        NodeKind::Volume => 64.0,
        NodeKind::Part => 46.0,
        NodeKind::Chapter => 40.0,
        NodeKind::Scene => 48.0,
    }
}

impl Outline {
    /// `rows` are the ones that pass the filter.
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, desk: &mut Desk, rows: &[Row], filtered: bool) {
        if desk.reveal {
            self.open_around(rows, cx.nav.node);
        }
        let shown = tree::unfolded(rows, &self.closed);
        let area = ui.available_rect_before_wrap();
        if desk.listen(ui, area, tr("Outline##view of the board")) {
            self.arrows(ui, cx, desk, &shown);
        }
        self.tab(ui, cx, desk, &shown);

        self.columns.fit(ui, cx.book.language);
        let places = self.columns.places();
        let width = places.last().map_or(0.0, |p| p.left + p.width);
        let view = Rect::from_min_max(area.min + vec2(0.0, HEAD), area.max - vec2(0.0, FOOT));
        let pinned = places[0].width < view.width() / 2.0;
        let (totals, book) = totals(cx, rows);
        let mut table = Table { places, view, left: 0.0, totals, filtered, pinned };
        let mut tops = vec![0.0];
        for r in &shown {
            tops.push(tops[tops.len() - 1] + height(r.kind));
        }
        let end = tops[shown.len()];

        let mut body = ui.new_child(UiBuilder::new().id_salt("rows").max_rect(view));
        let scroll = ScrollArea::both().id_salt("outline").auto_shrink([false, false]);
        scroll.show_viewport(&mut body, |ui, seen| {
            ui.set_min_size(vec2(width.max(view.width()), end + 72.0));
            let origin = ui.min_rect().min;
            table.left = origin.x;
            if std::mem::take(&mut desk.reveal)
                && let Some(i) = cx.nav.node.and_then(|id| tree::find(&shown, id))
            {
                let x = view.x_range();
                let y = origin.y + tops[i]..=origin.y + tops[i + 1];
                ui.scroll_to_rect(Rect::from_x_y_ranges(x, y), None);
            }
            let first = tops.partition_point(|y| *y <= seen.top()).saturating_sub(1);
            for (i, r) in shown.iter().enumerate().skip(first) {
                if tops[i] > seen.bottom() {
                    break;
                }
                let y = Rangef::new(origin.y + tops[i], origin.y + tops[i + 1]);
                self.row(ui, cx, desk, &table, r, y);
            }
            self.edited(ui, cx, desk, &table, &shown, &tops, origin.y);
            self.drag(ui, cx, desk, &table, &shown, &tops, origin.y);
        });
        self.header(ui, cx, &table, area.with_max_y(view.top()));
        footer(ui, cx, &table, area.with_min_y(view.bottom()), book);
    }

    fn open_around(&mut self, rows: &[Row], id: Option<NodeId>) {
        let mut at = id.and_then(|id| tree::find(rows, id)).and_then(|i| rows[i].up);
        while let Some(i) = at {
            self.closed.remove(&rows[i].id);
            at = rows[i].up;
        }
    }

    // --- keyboard --------------------------------------------------------------------------

    fn arrows(&mut self, ui: &Ui, cx: &mut Cx, desk: &mut Desk, shown: &[Row]) {
        let press = |k| ui.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        let at = cx.nav.node.and_then(|id| tree::find(shown, id));
        let mut go = None;
        if press(Key::ArrowDown) {
            go = Some(at.map_or(0, |i| i + 1));
        }
        if press(Key::ArrowUp) {
            go = Some(at.map_or(0, |i| i.saturating_sub(1)));
        }
        if let Some(r) = at.map(|i| shown[i]) {
            if press(Key::ArrowRight) {
                self.closed.remove(&r.id);
            }
            if press(Key::ArrowLeft) {
                if r.kind != NodeKind::Scene && !r.folded {
                    self.closed.insert(r.id);
                } else {
                    go = r.up;
                }
            }
        }
        if let Some(r) = go.and_then(|i| shown.get(i)) {
            cx.nav.node = Some(r.id);
            desk.reveal = true;
        }
    }

    /// Tab goes on to the next text of the row, then to the next row.
    fn tab(&self, ui: &Ui, cx: &mut Cx, desk: &mut Desk, shown: &[Row]) {
        let Some(edit) = desk.edit else { return };
        let back = ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Tab));
        if !back && !ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab)) {
            return;
        }
        let places = self.columns.places();
        let texts = |r: &Row| {
            let scene = r.kind == NodeKind::Scene;
            let fields = places.iter().filter(|p| scene || !p.column.only_scenes());
            let fields = fields.filter_map(|p| if let Column::Text(f) = p.column { Some(f) } else { None });
            fields.map(|f| (r.id, f)).collect::<Vec<_>>()
        };
        let all: Vec<_> = shown.iter().flat_map(texts).collect();
        let Some(at) = all.iter().position(|a| *a == (edit.id, edit.field)) else { return };
        let to = if back { at.checked_sub(1) } else { Some(at + 1) };
        if let Some((id, field)) = to.and_then(|i| all.get(i)) {
            cx.history.end_run();
            desk.select(cx, *id);
            desk.edit(*id, *field);
        }
    }

    // --- rows ------------------------------------------------------------------------------

    fn row(&mut self, ui: &mut Ui, cx: &mut Cx, desk: &mut Desk, table: &Table, r: &Row, y: Rangef) {
        let Some(node) = cx.book.get(r.id).cloned() else { return };
        let t = cx.theme;
        let rect = Rect::from_x_y_ranges(table.view.x_range(), y);
        let id = Id::unique(("outline", r.id));
        let resp = ui.interact(rect, id, Sense::CLICK | Sense::DRAG);
        let selected = cx.nav.node == Some(r.id);
        let name = tree::name(cx.book, r.id, r.number);
        resp.widget_info(|| WidgetInfo::selected(Role::Row, true, selected, &name));
        let hovered = ui.rect_contains_pointer(rect) && desk.drag.is_none();

        let mut fill = match r.kind {
            NodeKind::Volume => t.wash(tree::color_of(cx.book, r.id)),
            NodeKind::Part => t.hover,
            NodeKind::Chapter => mix(t.raised, t.hover, 0.6),
            NodeKind::Scene => t.raised,
        };
        if selected {
            fill = mix(fill, t.selection, 0.4);
        } else if hovered {
            fill = mix(fill, t.hover, 0.5);
        }
        if desk.drag == Some(r.id) {
            fill = mix(fill, t.bg, 0.7);
        }
        ui.painter().rect_filled(rect, 0.0, fill);

        let mut clicks = vec![resp.clone()];
        for (column, cell) in table.cells(y) {
            if !cell.intersects(table.view) {
                continue;
            }
            if column == TITLE && cell.left() > table.left {
                ui.painter().rect_filled(cell, 0.0, fill);
                ui.painter().vline(cell.right(), y, Stroke::new(1.0, t.line));
            }
            if r.kind != NodeKind::Scene && column.only_scenes() {
                continue;
            }
            clicks.extend(self.cell(ui, cx, desk, table, r, &node, column, cell, hovered));
        }
        ui.painter().hline(rect.x_range(), y.max - 0.5, Stroke::new(1.0, mix(fill, t.line, 0.7)));

        if resp.clicked() {
            desk.select(cx, r.id);
        }
        if resp.drag_started_by(PointerButton::Primary) {
            desk.drag = Some(r.id);
        }
        for c in &clicks {
            if c.secondary_clicked() {
                desk.select(cx, r.id);
            }
            if c.secondary_clicked() || c.context_menu_opened() {
                Popup::context_menu(c).show(|ui| desk.menu(ui, cx, r));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn cell(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        desk: &mut Desk,
        table: &Table,
        r: &Row,
        node: &Node,
        column: Column,
        cell: Rect,
        row_hovered: bool,
    ) -> Option<Response> {
        let t = cx.theme;
        let mid = cell.center().y;
        let total = table.totals.get(&r.id).copied().unwrap_or_default();
        let scene = r.kind == NodeKind::Scene;
        let numbers = if scene { 450.0 } else { 600.0 };
        if column == Column::Words {
            if total.words > 0 {
                let n = widgets::number(total.words);
                let n = widgets::line(ui, widgets::text(n, 13.0, numbers, t.text), cell.width() - PAD);
                widgets::paint_line(ui, cell.right() - PAD - n.size().x, mid, n);
            }
            return None;
        }

        let id = Id::unique(("outline", r.id)).with(column);
        let resp = ui.interact(cell, id, Sense::CLICK);
        let name = tree::name(cx.book, r.id, r.number);
        resp.widget_info(|| {
            let mut info = WidgetInfo::labeled(
                Role::Cell,
                true,
                tr!("{label}: {value}", label = column.name(cx.book.language), value = name),
            );
            info.current_text_value = Some(match column {
                Column::Text(Field::Title) => name.clone(),
                Column::Text(Field::Synopsis) => node.synopsis.clone(),
                Column::Text(Field::When) => node.when.clone(),
                Column::Text(Field::Goal) => {
                    node.word_goal.map(|g| widgets::number(g as usize)).unwrap_or_default()
                }
                Column::Status => widgets::status_name(node.status).into(),
                Column::Set(set) => names(set, cx, node),
                Column::Words => String::new(),
            });
            info
        });
        let box_ = cell.shrink2(vec2(2.0, 3.0));
        let menu = matches!(column, Column::Status | Column::Set(_));
        let menu_id = id.with("menu"); // the right-click menu has the usual one
        let open = menu && Popup::is_id_open(ui.ctx(), menu_id);
        if (resp.hovered() || open) && column != TITLE && desk.drag.is_none() {
            ui.painter().rect_stroke(box_, 6.0, Stroke::new(1.0, t.faint), StrokeKind::Inside);
            if menu {
                let at = pos2(box_.right() - 9.0, mid);
                let icon = icons::CHEVRON_DOWN;
                ui.painter().text(at, Align2::CENTER_CENTER, icon, FontId::proportional(11.0), t.faint);
            }
        }
        let left = cell.left() + PAD;
        let room = cell.width() - 2.0 * PAD;
        match column {
            Column::Text(Field::Title) => self.title(ui, cx, table, r, node, cell, row_hovered),
            Column::Text(Field::Synopsis) => {
                let text = widgets::text(&node.synopsis, 13.0, 400.0, t.muted).line_height(Some(17.0));
                let text = lines(ui, text, room, if scene { 2 } else { 1 });
                let full = text.elided.then(|| node.synopsis.clone());
                ui.painter().galley(pos2(left, mid - text.size().y / 2.0), text, t.muted);
                if let Some(full) = full {
                    resp.clone().on_hover_text(full);
                }
            }
            Column::Text(Field::Goal) => goal(ui, &t, table, node, total, cell),
            Column::Text(Field::When) => {
                let text = widgets::line(ui, widgets::text(&node.when, 13.0, 450.0, t.text), room);
                widgets::paint_line(ui, left, mid, text);
            }
            // Every chapter starts as an idea; saying so on each of them helps nobody.
            Column::Status if !scene && node.status == Status::Idea => {}
            Column::Status => _ = desk::status_line(ui, &t, pos2(left, mid), node.status, room - 8.0),
            Column::Set(set) => {
                if chips(ui, &t, &set.of(cx.book, node), left, mid, room - 6.0) {
                    resp.clone().on_hover_text(names(set, cx, node));
                }
            }
            Column::Words => {}
        }
        if resp.clicked() {
            desk.select(cx, r.id);
            if let Column::Text(field) = column {
                desk.edit(r.id, field);
            }
        }
        if menu {
            let outside = PopupCloseBehavior::CloseOnClickOutside;
            Popup::menu(&resp).id(menu_id).close_behavior(outside).gap(2.0).show(|ui| match column {
                Column::Set(set) => fields::pick(ui, cx, r.id, set),
                _ => fields::status(ui, cx, r.id),
            });
        }
        Some(resp)
    }

    /// Words and progress of a book below its title: their columns are often out of sight.
    fn length(&self, ui: &Ui, cx: &mut Cx, table: &Table, r: &Row, x: RangeInclusive<f32>, y: f32) {
        let t = cx.theme;
        let mut length = Length::of(cx, r.id);
        if table.filtered {
            let words = table.totals.get(&r.id).map_or(0, |t| t.words);
            length = Length { words, goal: None };
        }
        let width = x.end() - x.start();
        let words =
            widgets::line(ui, widgets::text(length.spoken(cx.book.language), 11.5, 450.0, t.muted), width);
        let bar = Rect::from_min_size(pos2(*x.start(), y + 9.0), vec2(words.size().x, 3.0));
        widgets::paint_line(ui, *x.start(), y, words);
        if let Some(part) = length.part() {
            let color = t.tint(tree::color_of(cx.book, r.id));
            let done = bar.with_max_x(bar.left() + bar.width() * part.clamp(0.0, 1.0));
            ui.painter().rect_filled(bar, 1.5, mix(t.wash(tree::color_of(cx.book, r.id)), color, 0.25));
            ui.painter().rect_filled(done, 1.5, if part >= 1.0 { t.good } else { color });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn title(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        table: &Table,
        r: &Row,
        node: &Node,
        cell: Rect,
        hovered: bool,
    ) {
        let t = cx.theme;
        let book = r.kind == NodeKind::Volume;
        let y = cell.center().y - if book { 11.0 } else { 0.0 };
        let mut x = title_left(r, cell);
        let name = tree::name(cx.book, r.id, r.number);
        if book {
            let back = Rect::from_center_size(pos2(x - SPINE + 5.0, cell.center().y), vec2(10.0, 40.0));
            volume::spine(ui.painter(), &t, back, t.tint(tree::color_of(cx.book, r.id)));
        }
        if r.kind != NodeKind::Scene {
            let spine = if book { SPINE } else { 0.0 };
            let at = Rect::from_center_size(pos2(x - spine - 11.0, y), vec2(22.0, 26.0));
            let c = ui.interact(at, Id::unique(("outline-fold", r.id)), Sense::CLICK);
            let (icon, what) = if r.folded {
                (icons::CHEVRON_RIGHT, tr!("Open {name}##show what is in this chapter", name = name))
            } else {
                (icons::CHEVRON_DOWN, tr!("Close {name}##hide what is in this chapter", name = name))
            };
            let color = if c.hovered() { t.text } else { t.muted };
            ui.painter().text(at.center(), Align2::CENTER_CENTER, icon, FontId::proportional(14.0), color);
            c.widget_info(|| WidgetInfo::labeled(Role::Button, true, &what));
            if c.clicked() && !self.closed.remove(&r.id) {
                self.closed.insert(r.id);
            }
        }
        let mut right = cell.right() - PAD;
        if hovered {
            let at = Rect::from_center_size(pos2(right - 8.0, y), vec2(26.0, 26.0));
            let o = ui.interact(at, Id::unique(("outline-open", r.id)), Sense::CLICK);
            if o.hovered() {
                ui.painter().rect_filled(at, 7.0, t.selection);
            }
            let icon = icons::PEN_LINE;
            ui.painter().text(at.center(), Align2::CENTER_CENTER, icon, FontId::proportional(14.0), t.muted);
            o.widget_info(|| {
                WidgetInfo::labeled(Role::Button, true, tr!("Open {name} in the editor", name = name))
            });
            if o.on_hover_text(tr("Open in the editor")).clicked() {
                cx.commands.push(Command::Write(r.id));
            }
            right -= 28.0;
        } else if r.kind != NodeKind::Scene {
            let scenes = widgets::number(table.totals.get(&r.id).map_or(0, |t| t.scenes));
            let scenes = widgets::line(ui, widgets::text(scenes, 12.0, 450.0, t.faint), 60.0);
            right -= scenes.size().x;
            widgets::paint_line(ui, right, y, scenes);
            right -= 8.0;
        }
        let untitled = cx.book.title_of(r.id).is_empty();
        if let Some(n) = r.number.filter(|_| !untitled) {
            let n = widgets::line(ui, widgets::text(n.to_string(), 13.0, 500.0, t.faint), 40.0);
            x = widgets::paint_line(ui, x, y, n) + 8.0;
        }
        let color = if node.exclude || untitled && r.number.is_none() { t.muted } else { t.text };
        let text = match r.kind {
            NodeKind::Volume => widgets::title(&name, 18.0, color),
            NodeKind::Part => widgets::title(&name, 17.0, color),
            NodeKind::Chapter => widgets::text(&name, 13.5, 650.0, color),
            NodeKind::Scene => widgets::text(&name, 13.5, 500.0, color),
        };
        if r.kind == NodeKind::Scene {
            let text = lines(ui, text.line_height(Some(17.0)), right - x, 2);
            ui.painter().galley(pos2(x, y - text.size().y / 2.0), text, color);
        } else {
            widgets::paint_line(ui, x, y, widgets::line(ui, text, right - x));
        }
        if book {
            self.length(ui, cx, table, r, title_left(r, cell)..=cell.right() - PAD, y + 20.0);
        }
    }

    /// The input over the cell that is being edited.
    #[allow(clippy::too_many_arguments)]
    fn edited(
        &self,
        ui: &mut Ui,
        cx: &mut Cx,
        desk: &mut Desk,
        table: &Table,
        shown: &[Row],
        tops: &[f32],
        top: f32,
    ) {
        let Some(edit) = desk.edit else { return };
        let place = table.places.iter().find(|p| p.column == Column::Text(edit.field));
        let row = tree::find(shown, edit.id);
        let (Some(place), Some(i)) = (place, row) else {
            if !edit.focus || place.is_none() {
                desk.finish_edit(cx);
            }
            return;
        };
        let y = Rangef::new(top + tops[i], top + tops[i + 1]);
        let mut cell = table.cell(place, y).shrink2(vec2(2.0, 0.0));
        match edit.field {
            Field::Title => cell.min.x = title_left(&shown[i], cell) - PAD - 2.0,
            Field::Synopsis => cell.max.x = cell.max.x.max(cell.min.x + 320.0),
            _ => cell.max.x = cell.max.x.max(cell.min.x + 110.0),
        }
        cell.min.y = if edit.field == Field::Synopsis { y.min + 2.0 } else { y.center() - 15.5 };
        cell.max.y = f32::INFINITY;
        let mut over = ui.new_child(
            UiBuilder::new().scope_id(Id::unique(("board-cell", edit.id, place.column))).max_rect(cell),
        );
        let r = fields::input(&mut over, cx, desk, edit.id, edit.field, Look::Cell);
        if edit.focus {
            r.scroll_to_me(None);
        }
        if r.has_focus() {
            // Tab is for the next cell, see `tab`.
            let keys =
                EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: false };
            ui.memory_mut(|m| m.set_focus_lock_filter(r.id, keys));
        } else {
            desk.finish_edit(cx);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn drag(
        &mut self,
        ui: &Ui,
        cx: &mut Cx,
        desk: &mut Desk,
        table: &Table,
        shown: &[Row],
        tops: &[f32],
        top: f32,
    ) {
        let Some((id, p, released)) = desk.dragged(ui, table.view) else { return };
        let t = cx.theme;
        let y = (p.y - top).max(0.0);
        let over = tops.partition_point(|top| *top <= y).saturating_sub(1);
        let part = shown.get(over).map_or(0.0, |r| (y - tops[over]) / height(r.kind));
        let title = table.cell(&table.places[0], table.view.y_range());
        let level = (p.x - title.left()) / INDENT - 1.0;
        let inside = table.view.expand(16.0).contains(p);
        let drop = inside.then(|| tree::drop_at(shown, id, over as f32 + part, level)).flatten();
        let drop = drop.filter(|d| !d.stays);
        if released {
            if let Some(d) = drop {
                if let Some(p) = d.parent {
                    self.closed.remove(&p);
                }
                desk.move_to(cx, id, d.parent, d.index);
            }
            return;
        }
        if let Some(d) = drop {
            let stroke = Stroke::new(2.0, t.accent);
            let y = top + tops[d.row];
            if d.into {
                let row = Rect::from_x_y_ranges(table.view.x_range(), y..=top + tops[d.row + 1]);
                ui.painter().rect_stroke(row.shrink(1.0), 6.0, stroke, StrokeKind::Inside);
            } else {
                let x = title.left() + PAD + d.depth as f32 * INDENT;
                let y = y.max(table.view.top() + 4.0);
                ui.painter().circle_stroke(pos2(x + 3.0, y), 3.5, stroke);
                ui.painter().hline(x + 7.0..=table.view.right() - 4.0, y, stroke);
            }
        }
        if let Some(r) = tree::find(shown, id).map(|i| shown[i]) {
            desk::ghost(ui.ctx(), &t, p, tree::name(cx.book, id, r.number));
        }
    }

    // --- header ----------------------------------------------------------------------------

    fn header(&mut self, ui: &mut Ui, cx: &Cx, table: &Table, area: Rect) {
        let t = cx.theme;
        let mut over = ui.new_child(UiBuilder::new().id_salt("header").max_rect(area));
        over.shrink_clip_rect(area);
        let ui = &mut over;
        ui.painter().rect_filled(area, 0.0, t.panel);
        let back = ui.interact(area, Id::unique("outline-header"), Sense::CLICK);
        let menu = Popup::context_menu(&back).close_behavior(PopupCloseBehavior::CloseOnClickOutside);
        menu.show(|ui| self.columns.list(ui, &t, cx.book.language));
        for (column, cell) in table.cells(area.y_range()) {
            if column == TITLE {
                ui.painter().rect_filled(cell, 0.0, t.panel);
            }
            let name = widgets::text(column.name(cx.book.language), 12.0, 600.0, t.muted);
            let name = widgets::line(ui, name, cell.width() - PAD - 4.0);
            let right = cell.right() - PAD - name.size().x;
            let x = if column.numeric() { right } else { cell.left() + PAD };
            widgets::paint_line(ui, x, cell.center().y, name);

            let edge = Rect::from_center_size(pos2(cell.right(), cell.center().y), vec2(9.0, HEAD));
            let id = Id::unique(("outline-column", column));
            let r = ui.interact(edge, id, Sense::CLICK | Sense::DRAG);
            r.widget_info(|| {
                WidgetInfo::labeled(
                    Role::Splitter,
                    true,
                    tr!("Width: {column}", column = column.name(cx.book.language)),
                )
            });
            if r.dragged() {
                self.columns.resize(column, r.drag_delta().x);
            }
            if r.double_clicked() {
                self.columns.usual_width(column);
            }
            let active = r.hovered() || r.dragged();
            let line = if active { Stroke::new(2.0, t.accent) } else { Stroke::new(1.0, t.line) };
            ui.painter().vline(cell.right(), area.y_range().shrink(if active { 0.0 } else { 8.0 }), line);
            r.on_hover_and_drag_cursor(CursorIcon::ResizeHorizontal);
        }
        ui.painter().hline(area.x_range(), area.bottom() - 0.5, Stroke::new(1.0, t.line));
    }
}

/// Where the text of a title starts, after the arrow and the spine of a book.
fn title_left(r: &Row, cell: Rect) -> f32 {
    let spine = if r.kind == NodeKind::Volume { SPINE } else { 0.0 };
    cell.left() + PAD + 20.0 + spine + r.depth as f32 * INDENT
}

/// The sums for the project, or for the scenes that pass the filter.
fn footer(ui: &mut Ui, cx: &Cx, table: &Table, area: Rect, total: Total) {
    let t = cx.theme;
    let mut over = ui.new_child(UiBuilder::new().id_salt("footer").max_rect(area));
    over.shrink_clip_rect(area);
    let ui = &mut over;
    ui.painter().rect_filled(area, 0.0, t.panel);
    let name = if table.filtered {
        tr("Scenes shown")
    } else if cx.book.is_series() {
        tr("Whole series")
    } else {
        tr("Whole book")
    };
    let words = widgets::number(total.words);
    let r = ui.interact(area, Id::unique("outline-total"), Sense::hover());
    let all = tr!(
        "{name}: {scenes}, {words}##such as: Whole book: 8 scenes, 900 words",
        name = name,
        scenes = scene_count(total.scenes),
        words = volume::length(cx.book.language, total.words)
    );
    r.widget_info(|| WidgetInfo::labeled(Role::Label, true, &all));
    let words_seen =
        table.cells(area.y_range()).any(|(c, cell)| c == Column::Words && area.contains_rect(cell));
    for (column, cell) in table.cells(area.y_range()) {
        let y = cell.center().y;
        match column {
            Column::Words => {
                let n = widgets::line(ui, widgets::text(&words, 13.0, 650.0, t.text), cell.width() - PAD);
                widgets::paint_line(ui, cell.right() - PAD - n.size().x, y, n);
            }
            Column::Text(Field::Goal) => {
                let goals = cx.book.volumes().iter().filter_map(|v| cx.book.node(*v).word_goal);
                let own = goals.map(|g| g as usize).sum::<usize>();
                let own = if table.filtered || own == 0 { total.goal } else { own };
                goal_bar(ui, &t, total.words, own, cell);
            }
            TITLE => {
                let name = widgets::text(name, 13.0, 650.0, t.text);
                let name = widgets::line(ui, name, cell.width() - 2.0 * PAD);
                let sums = if words_seen {
                    scene_count(total.scenes)
                } else {
                    sums(cx.book.language, total.scenes, total.words)
                };
                let sums = widgets::line(ui, widgets::text(sums, 12.5, 450.0, t.muted), 280.0);
                let x = cell.left() + PAD + name.size().x + 12.0;
                let end = (x + sums.size().x + PAD).max(cell.right());
                ui.painter().rect_filled(cell.with_max_x(end), 0.0, t.panel);
                widgets::paint_line(ui, cell.left() + PAD, y, name);
                widgets::paint_line(ui, x, y, sums);
            }
            _ => {}
        }
    }
    ui.painter().hline(area.x_range(), area.top() + 0.5, Stroke::new(1.0, t.line));
}
