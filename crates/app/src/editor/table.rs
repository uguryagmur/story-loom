//! Tables on the page: painting them, going from cell to cell, rows, columns and their widths.

use super::{
    Cursor, Editor, Reveal, edit,
    flow::{At, Shown},
    grid::Grid,
    inner::{Leave, inside},
    is_copy,
    paint::Set,
};
use crate::{
    cx::Cx,
    i18n::{msg, tr},
    icons, mirror,
    theme::mix,
    widgets,
};
use eframe::egui::{
    Context, CursorIcon, Id, Pos2, Rect, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo,
    pos2, vec2,
};
use loom_core::{Inner, Para, Part, Pos, Table, TextRef};
use std::sync::Arc;

/// What can be changed about a table, seen from the cell with the cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Row {
        below: bool,
    },
    Column {
        after: bool,
    },
    RemoveRow,
    RemoveColumn,
    Header,
    /// All columns as wide as each other.
    Even,
    Caption,
    Remove,
}

/// A line between two columns on its way to another place.
pub struct Border {
    scene: TextRef,
    para: usize,
    /// The line from the left, and where it is now.
    line: usize,
    x: f32,
}

/// Columns are not made narrower than this.
const LEAST: f32 = 24.0;

impl Change {
    fn label(self) -> &'static str {
        match self {
            Self::Row { .. } => msg!("insert row"),
            Self::Column { .. } => msg!("insert column"),
            Self::RemoveRow => msg!("delete row"),
            Self::RemoveColumn => msg!("delete column"),
            Self::Header => msg!("heading row"),
            Self::Even => msg!("column width"),
            Self::Caption | Self::Remove => msg!("delete table"),
        }
    }
    /// Changes the table and says which cell the cursor is in then.
    fn apply(self, t: &mut Table, (row, column): (usize, usize)) -> (usize, usize) {
        match self {
            Self::Row { below } => {
                t.insert_row(row + usize::from(below));
                return (row + usize::from(below), column);
            }
            Self::Column { after } => {
                t.insert_column(column + usize::from(after));
                return (row, column + usize::from(after));
            }
            Self::RemoveRow => t.remove_row(row),
            Self::RemoveColumn => t.remove_column(column),
            Self::Header => t.header = !t.header,
            Self::Even => t.widths.clear(),
            Self::Caption | Self::Remove => {}
        }
        (row.min(t.rows.len() - 1), column.min(t.columns() - 1))
    }
}

/// The entries for the table with the cursor in `cell`.
pub fn menu(ui: &mut Ui, cx: &Cx, table: &Table, (row, column): (usize, usize), rtl: bool) -> Option<Change> {
    let t = &cx.theme;
    let mut chosen = None;
    let mut item = |ui: &mut Ui, on: bool, icon, label, change| {
        let r = ui.add_enabled_ui(on, |ui| widgets::menu_item(ui, t, icon, label, None)).inner;
        if r.clicked() {
            chosen = Some(change);
        }
    };
    item(ui, true, icons::ARROW_UP, tr("Insert row above"), Change::Row { below: false });
    item(ui, true, icons::ARROW_DOWN, tr("Insert row below"), Change::Row { below: true });
    // These name real sides, but a mirrored window turns the arrows round.
    let (left, right) = match mirror::on() {
        true => (icons::ARROW_RIGHT, icons::ARROW_LEFT),
        false => (icons::ARROW_LEFT, icons::ARROW_RIGHT),
    };
    item(ui, true, left, tr("Insert column to the left"), Change::Column { after: rtl });
    item(ui, true, right, tr("Insert column to the right"), Change::Column { after: !rtl });
    widgets::menu_line(ui, t);
    item(ui, table.rows.len() > 1 && row < table.rows.len(), icons::X, tr("Delete row"), Change::RemoveRow);
    item(
        ui,
        table.columns() > 1 && column < table.columns(),
        icons::X,
        tr("Delete column"),
        Change::RemoveColumn,
    );
    widgets::menu_line(ui, t);
    item(ui, !table.widths.is_empty(), icons::COLUMNS_2, tr("Columns of the same width"), Change::Even);
    item(ui, true, icons::PENCIL, tr("Write a caption##below a table"), Change::Caption);
    if widgets::menu_choice(ui, t, icons::ROWS_3, tr("First row is a heading"), table.header).clicked() {
        chosen = Some(Change::Header);
    }
    widgets::menu_line(ui, t);
    if widgets::menu_danger(ui, t, icons::TRASH_2, tr("Delete table")).clicked() {
        chosen = Some(Change::Remove);
    }
    chosen
}

/// A new table with a heading row, as authors know it from a list of characters or dates.
pub fn blank(rows: usize, columns: usize) -> Para {
    Para::table(Table { header: rows > 1, ..Table::new(rows, columns) }, "")
}

impl Editor {
    fn table_of(&self, cx: &Cx, scene: TextRef, para: usize) -> Option<Arc<Table>> {
        cx.book.text(scene)?.paras().get(para)?.table.clone()
    }
    /// The table with the cursor, and its cell.
    pub fn in_table(&self, cx: &Cx) -> Option<(Arc<Table>, (usize, usize))> {
        let child = self.inner.as_ref()?;
        let Part::Cell(row, column) = child.at.part else { return None };
        Some((self.table_of(cx, child.scene, child.at.para)?, (row, column)))
    }

    /// Puts a table at the cursor and goes into its first cell.
    pub(super) fn add_table(&mut self, cx: &mut Cx, rows: usize, columns: usize) {
        let Some((scene, _)) = self.edges().map(|e| e[0]) else { return };
        if !matches!(scene, TextRef::Scene(_)) {
            return;
        }
        self.edit(cx, "table", false, |t, r| edit::insert_para_block(t, r, blank(rows, columns)));
        if let Some(para) = self.cursor.and_then(|c| c.head.para.checked_sub(1)) {
            self.open(cx, scene, Inner { para, part: Part::Cell(0, 0) }, Pos::default());
        }
    }

    pub(super) fn change_table(
        &mut self,
        cx: &mut Cx,
        scene: TextRef,
        para: usize,
        cell: (usize, usize),
        change: Change,
    ) {
        if change == Change::Caption {
            self.close_child(cx);
            let end = cx.book.text(scene).map_or(0, |t| t.para(para).text.len());
            return self.stand(Cursor::at(scene, Pos::new(para, end)), Reveal::Near, true);
        }
        if is_copy(cx.book) {
            return;
        }
        let Some(mut text) = cx.book.text(scene).cloned() else { return };
        if text.paras().get(para).is_none_or(|p| p.table.is_none()) {
            return;
        }
        if change == Change::Remove {
            self.close_child(cx);
            let end = edit::remove_block(&mut text, para);
            self.commit(cx, change.label(), false, vec![(scene, text)], Cursor::at(scene, end));
            self.wants_focus = true;
            return;
        }
        let Some(table) = text.para_mut(para).table.as_mut() else { return };
        let (row, column) = change.apply(Arc::make_mut(table), cell);
        let cursor = Cursor::at(scene, Pos::new(para, 0));
        // The place to come back to is the cell, so it stays open for this.
        self.commit(cx, change.label(), false, vec![(scene, text)], cursor);
        self.open_end(cx, scene, Inner { para, part: Part::Cell(row, column) });
    }

    /// The change of a table from the toolbar, for the one with the cursor.
    pub(super) fn change_here(&mut self, cx: &mut Cx, change: Change) {
        if let Some(child) = &self.inner
            && let Part::Cell(row, column) = child.at.part
        {
            let (scene, para) = (child.scene, child.at.para);
            self.change_table(cx, scene, para, (row, column), change);
        }
    }

    // --- going through a table -------------------------------------------------------------

    /// The place in a cell nearest to an x of the page, in its first or last line.
    fn spot(grid: &Grid, (row, column): (usize, usize), x: f32, last: bool) -> Pos {
        let (Some(rect), Some(cell)) =
            (grid.inside(row, column), grid.cells.get(row).and_then(|r| r.get(column)))
        else {
            return Pos::default();
        };
        let para = if last { cell.paras.len() - 1 } else { 0 };
        let laid = &cell.paras[para].laid;
        let line = if last { laid.lines.len() - 1 } else { 0 };
        Pos::new(para, laid.hit(line, x - rect.left()).0)
    }

    /// Goes from the text into the table there, coming from above or below.
    pub(super) fn enter_table(
        &mut self,
        ctx: &Context,
        cx: &mut Cx,
        at: At,
        x: f32,
        from_above: bool,
    ) -> bool {
        let Some(grid) = self.flow.laid(ctx, cx, at).and_then(|l| l.grid.clone()) else { return false };
        let row = if from_above { 0 } else { grid.cells.len() - 1 };
        let cell = (row, grid.at(vec2(x, 0.0)).1);
        let pos = Self::spot(&grid, cell, x, !from_above);
        let scene = self.flow.pieces[at.text].at;
        self.open(cx, scene, Inner { para: at.para, part: Part::Cell(cell.0, cell.1) }, pos);
        if let Some(child) = &mut self.inner {
            child.editor.goal = grid.inside(cell.0, cell.1).map(|r| x - r.left());
        }
        true
    }
    /// The same with the left and right arrows: its first cell, or the end of its last one.
    pub(super) fn beside_table(&mut self, cx: &mut Cx, scene: TextRef, para: usize, first: bool) -> bool {
        let Some(table) = self.table_of(cx, scene, para) else { return false };
        if first {
            self.open(cx, scene, Inner { para, part: Part::Cell(0, 0) }, Pos::default());
        } else {
            let part = Part::Cell(table.rows.len() - 1, table.columns() - 1);
            self.open_end(cx, scene, Inner { para, part });
        }
        true
    }

    /// The cursor leaves a cell.
    pub(super) fn leave(&mut self, ui: &Ui, cx: &mut Cx, at: At, (row, column): (usize, usize), how: Leave) {
        let scene = self.flow.pieces[at.text].at;
        let Some(table) = self.table_of(cx, scene, at.para) else { return };
        let (rows, columns) = (table.rows.len(), table.columns());
        let cell = |row, column| Inner { para: at.para, part: Part::Cell(row, column) };
        match how {
            Leave::Table(change) => self.change_table(cx, scene, at.para, (row, column), change),
            Leave::Out => self.change_table(cx, scene, at.para, (row, column), Change::Caption),
            Leave::Cell { next, adds } => {
                let adds = adds && !is_copy(cx.book);
                let n = row * columns + column;
                let to = if next { n + 1 } else { n.wrapping_sub(1) };
                if to < rows * columns {
                    let to = cell(to / columns, to % columns);
                    if next && !adds {
                        self.open(cx, scene, to, Pos::default())
                    } else {
                        self.open_end(cx, scene, to)
                    }
                } else if next && adds {
                    self.change_table(cx, scene, at.para, (row, 0), Change::Row { below: true });
                } else if next {
                    self.close_child(cx);
                    self.stand(Cursor::at(scene, Pos::new(at.para, 0)), Reveal::Near, true);
                } else if !adds {
                    self.above_table(cx, at, None);
                }
            }
            Leave::Line { down, x } => {
                let Some(laid) = self.flow.laid(ui.ctx(), cx, at) else { return };
                let Some(grid) = laid.grid.clone() else { return };
                let x = grid.inside(row, column).map_or(x, |r| r.left() + x);
                let to = if down { row + 1 } else { row.wrapping_sub(1) };
                if to < rows {
                    let pos = Self::spot(&grid, (to, column), x, !down);
                    self.open(cx, scene, cell(to, column), pos);
                    if let Some(child) = &mut self.inner {
                        child.editor.goal = grid.inside(to, column).map(|r| x - r.left());
                    }
                } else if down {
                    self.close_child(cx);
                    let byte = laid.hit(0, x).0;
                    self.stand(Cursor::at(scene, Pos::new(at.para, byte)), Reveal::Near, true);
                    self.goal = Some(x);
                } else {
                    self.above_table(cx, at, Some((ui.ctx(), x)));
                }
            }
        }
    }
    /// Leaves a table at its top: to the end of the paragraph above, or to this x in it.
    fn above_table(&mut self, cx: &mut Cx, at: At, x: Option<(&Context, f32)>) {
        let Some(to) = self.flow.before(at) else { return };
        let scene = self.flow.pieces[to.text].at;
        let Some(laid) = x.map(|x| x.0.clone()).and_then(|ctx| self.flow.laid(&ctx, cx, to)) else {
            self.close_child(cx);
            let end = cx.book.text(scene).map_or(0, |t| t.para(to.para).text.len());
            return self.stand(Cursor::at(scene, Pos::new(to.para, end)), Reveal::Near, true);
        };
        let x = x.map_or(0.0, |x| x.1);
        self.close_child(cx);
        let (byte, before) = laid.hit(laid.lines.len() - 1, x);
        self.stand(Cursor { before, ..Cursor::at(scene, Pos::new(to.para, byte)) }, Reveal::Near, true);
        self.goal = Some(x);
    }

    /// The cell under a point of the page.
    pub(super) fn cell_at(&self, p: Vec2) -> Option<(TextRef, Inner)> {
        let s = self.flow.shown.iter().find(|s| s.y <= p.y && p.y < s.y + s.laid.height)?;
        let grid = s.laid.grid.as_ref()?;
        let p = p - vec2(0.0, s.y);
        let inside = p.y < grid.size().y && p.x > -6.0 && p.x < grid.size().x + 6.0;
        let (row, column) = grid.at(p);
        inside.then_some((
            self.flow.pieces[s.at.text].at,
            Inner { para: s.at.para, part: Part::Cell(row, column) },
        ))
    }

    // --- painting --------------------------------------------------------------------------

    /// The lines of a table and all cells but the one that is being written.
    pub(super) fn table(&mut self, ui: &mut Ui, cx: &mut Cx, id: Id, s: &Shown, at: Pos2, whole: bool) {
        let Some(grid) = s.laid.grid.clone() else { return };
        let t = cx.theme;
        let scene = self.flow.pieces[s.at.text].at;
        let area = Rect::from_min_size(at, grid.size());
        let clip = ui.clip_rect();
        let line = Stroke::new(1.0, mix(t.page, t.line, 0.9));
        if grid.header {
            let head = Rect::from_min_max(at, pos2(area.right(), at.y + grid.ys[1]));
            ui.painter().rect_filled(head, 3.0, mix(t.page, t.accent, 0.1));
        }
        if whole {
            ui.painter().rect_filled(area, 3.0, t.selection);
        }
        for (r, row) in grid.cells.iter().enumerate() {
            let (top, bottom) = (at.y + grid.ys[r], at.y + grid.ys[r + 1]);
            if bottom < clip.top() || top > clip.bottom() {
                continue;
            }
            if r > 0 {
                let line =
                    if r == 1 && grid.header { Stroke::new(1.0, mix(t.page, t.accent, 0.6)) } else { line };
                ui.painter().hline(area.x_range(), top, line);
            }
            for (c, cell) in row.iter().enumerate() {
                let inner = Inner { para: s.at.para, part: Part::Cell(r, c) };
                let open = self.inner.as_ref().is_some_and(|i| (i.scene, i.at) == (scene, inner));
                let (Some(text), Some(words), false) = (inside(scene, inner), grid.inside(r, c), open) else {
                    continue;
                };
                for (n, p) in cell.paras.iter().enumerate() {
                    let misspelled = self.misspelled_in_cell(cx, s.at, (r, c, n), &p.laid.para);
                    let set = Set {
                        text,
                        para: n,
                        laid: &p.laid,
                        look: cell.look,
                        number: p.number,
                        misspelled,
                        here: None,
                    };
                    let at = at + words.min.to_vec2() + vec2(0.0, p.y);
                    self.behind(ui, cx, &set, at, &[]);
                    self.front(ui, cx, &set, at);
                }
            }
        }
        for x in &grid.xs[1..grid.xs.len() - 1] {
            ui.painter().vline(
                at.x + x,
                area.intersect(clip.expand2(vec2(f32::INFINITY, 4.0))).y_range(),
                line,
            );
        }
        ui.painter().rect_stroke(area, 3.0, line, StrokeKind::Middle);
        if let Some(open) = self.inner.as_ref().filter(|i| i.scene == scene && i.at.para == s.at.para)
            && let Part::Cell(r, c) = open.at.part
            && let Some(rect) = grid.rect(r, c)
        {
            let rect = rect.translate(at.to_vec2());
            ui.painter().rect_stroke(rect, 1.0, Stroke::new(1.5, t.accent), StrokeKind::Middle);
        }
        if !is_copy(cx.book) {
            self.borders(ui, cx, id, s.at.para, scene, &grid, area);
            self.table_button(ui, cx, id, s.at.para, scene, &grid, area);
        }
    }

    /// The lines between the columns can be dragged.
    #[expect(clippy::too_many_arguments)]
    fn borders(
        &mut self,
        ui: &Ui,
        cx: &mut Cx,
        id: Id,
        para: usize,
        scene: TextRef,
        grid: &Grid,
        area: Rect,
    ) {
        for i in 1..grid.xs.len() - 1 {
            let x = area.left() + grid.xs[i];
            let rect = Rect::from_x_y_ranges(x - 4.0..=x + 4.0, area.intersect(ui.clip_rect()).y_range());
            self.covered.push(rect);
            let r = ui.interact(rect, id.with(("border", scene, para, i)), Sense::drag());
            r.widget_info(|| WidgetInfo::labeled(Role::Splitter, true, tr("Column width")));
            if r.hovered() || r.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
                ui.painter().vline(x, area.y_range(), Stroke::new(1.5, cx.theme.accent));
            }
            let own = |b: &Border| (b.scene, b.para, b.line) == (scene, para, i);
            if r.dragged()
                && let Some(p) = r.interact_pointer_pos()
            {
                let (least, most) = (grid.xs[i - 1] + LEAST, grid.xs[i + 1] - LEAST);
                let to = (p.x - area.left()).min(most).max(least);
                self.border = Some(Border { scene, para, line: i, x: to });
                ui.painter().vline(area.left() + to, area.y_range(), Stroke::new(2.0, cx.theme.accent));
            } else if let Some(b) = self.border.take_if(|b| own(b)) {
                self.set_border(cx, grid, &b);
                ui.ctx().request_repaint();
            }
        }
    }
    fn set_border(&mut self, cx: &mut Cx, grid: &Grid, b: &Border) {
        let mut xs = grid.xs.clone();
        xs[b.line] = b.x;
        let all = grid.size().x.max(1.0);
        let mut widths: Vec<u16> =
            xs.windows(2).map(|w| ((w[1] - w[0]) / all * 1000.0).round().max(1.0) as u16).collect();
        if grid.rtl {
            widths.reverse();
        }
        let Some(mut text) = cx.book.text(b.scene).cloned() else { return };
        if text.paras().get(b.para).is_none_or(|p| p.table.is_none()) {
            return;
        }
        if let Some(table) = text.para_mut(b.para).table.as_mut() {
            Arc::make_mut(table).widths = widths;
        }
        if let Some(cursor) = self.cursor {
            self.commit(cx, "column width", false, vec![(b.scene, text)], cursor);
            self.reveal = None;
        }
    }

    /// The button above the corner, while the mouse or the cursor is at the table.
    #[expect(clippy::too_many_arguments)]
    fn table_button(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        id: Id,
        para: usize,
        scene: TextRef,
        grid: &Grid,
        area: Rect,
    ) {
        let clip = ui.clip_rect();
        let open = self.inner.as_ref().filter(|i| i.scene == scene && i.at.para == para);
        let cell = open.and_then(|i| match i.at.part {
            Part::Cell(r, c) => Some((r, c)),
            Part::Note(_) => None,
        });
        let caption = self.cursor.is_some_and(|c| c.text == scene && c.head.para == para && c.is_empty());
        let near = ui.rect_contains_pointer(area.expand2(vec2(10.0, 30.0)));
        let salt = id.with(("table-menu", scene, para));
        let used = ui.data(|d| d.get_temp::<bool>(salt)).unwrap_or(false);
        if !(near || cell.is_some() || caption || used) {
            return;
        }
        // It stays in sight when the top of a long table is not.
        let y = (area.top() - 31.0).max(clip.top() + 4.0).min(area.bottom() - 30.0);
        // At the end of the lines, where the one above seldom reaches.
        let x = if grid.rtl { area.left() } else { area.right() - 30.0 };
        let place = Rect::from_min_size(pos2(x, y), Vec2::splat(30.0));
        self.covered.push(place);
        let t = cx.theme;
        ui.painter().rect_filled(place, 6.0, t.raised);
        ui.painter().rect_stroke(place, 6.0, Stroke::new(1.0, t.line), StrokeKind::Inside);
        let table = self.table_of(cx, scene, para);
        let mut chosen = None;
        let mut shown = false;
        ui.scope_builder(UiBuilder::new().id_salt(salt).max_rect(place), |ui| {
            let r = widgets::icon_button(ui, &t, icons::ELLIPSIS, tr("Change the table"), used);
            widgets::menu(&r, 250.0, |ui| {
                shown = true;
                if let Some(table) = &table {
                    chosen = menu(
                        ui,
                        cx,
                        table,
                        cell.unwrap_or((table.rows.len() - 1, table.columns() - 1)),
                        cx.book.language.rtl(),
                    );
                }
            });
        });
        ui.data_mut(|d| d.insert_temp(salt, shown));
        if let (Some(change), Some(table)) = (chosen, table) {
            let cell = cell.unwrap_or((table.rows.len() - 1, table.columns() - 1));
            self.change_table(cx, scene, para, cell, change);
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::Text;

    #[test]
    fn changes_say_where_the_cursor_goes() {
        let mut t = Table::new(2, 2);
        t.rows[1][1] = Text::from("ş");
        assert_eq!(Change::Row { below: true }.apply(&mut t, (0, 1)), (1, 1));
        assert_eq!(t.rows[2][1].plain(), "ş");
        assert_eq!(Change::Column { after: false }.apply(&mut t, (0, 0)), (0, 0));
        assert_eq!((t.columns(), t.rows[2][2].plain().as_str()), (3, "ş"));
        assert_eq!(Change::RemoveColumn.apply(&mut t, (2, 2)), (2, 1));
        assert_eq!(Change::RemoveRow.apply(&mut t, (2, 0)), (1, 0));
        assert_eq!(Change::Header.apply(&mut t, (1, 0)), (1, 0));
        assert!(t.header);
    }
}
