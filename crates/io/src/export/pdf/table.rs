//! Tables: thin lines between the rows, none between the columns.

use super::{
    flow::{HAIRLINE, Ink, PARTS, Row, TOGETHER},
    layout::{Look, Press},
    line::Line,
};
use loom_core::{Align, Para};
use std::{ops::Range, rc::Rc};

/// Height of a line in a cell, and of the room above and below its text, in [`PARTS`].
const LINE: usize = 7;
const ROOM: usize = 2;
/// The lines above, below and under the head of a table.
const STRONG: f32 = 0.9;
/// Room between the columns in em.
const BETWEEN: f32 = 1.2;

/// A row of cells, still in one piece.
struct Cells {
    /// Lines with their left edge.
    columns: Vec<(f32, Vec<Line>)>,
    /// Lines of the highest cell.
    lines: usize,
    /// Thickness of the lines above and below.
    rules: (f32, f32),
}

impl Press<'_> {
    pub fn table(&self, para: &Para, look: Look) -> Vec<Row> {
        let Some(table) = &para.table else { return vec![] };
        let kind = look.kind.scaled(0.9);
        let between = BETWEEN * kind.size;
        let mut x = 0.0;
        let mut columns = vec![];
        for share in table.shares() {
            let width = share * (self.page.measure + between);
            columns.push((x, (width - between).max(0.5 * kind.size)));
            x += width;
        }

        let count = table.rows.len();
        let headed = table.header && count > 1;
        let mut rows: Vec<Row> = vec![];
        let mut head: Option<Rc<Row>> = None;
        for (i, cells) in table.rows.iter().enumerate() {
            let is_head = headed && i == 0;
            let kind = if is_head { kind.bold() } else { kind };
            let set = |(cell, &(x, width)): (&loom_core::Text, &(f32, f32))| {
                (x, self.small(cell.paras(), kind, width, Align::Left, 0))
            };
            let columns: Vec<_> = cells.iter().zip(&columns).map(set).collect();
            let lines = columns.iter().map(|c| c.1.len()).max().unwrap_or(0).max(1);
            let strong = |on| if on { STRONG } else { HAIRLINE };
            let cells = Cells { columns, lines, rules: (strong(i == 0), strong(is_head || i + 1 == count)) };

            let torn = cells.height() * 2 > self.page.lines * PARTS;
            let mut pieces: Vec<Row> = if torn {
                (0..lines).map(|n| self.cells(&cells, n..n + 1, kind.size)).collect()
            } else {
                vec![self.cells(&cells, 0..lines, kind.size)]
            };
            let last = pieces.len() - 1;
            for (n, piece) in pieces.iter_mut().enumerate() {
                piece.head = head.clone();
                piece.after = match n {
                    _ if n == last && is_head => TOGETHER,
                    // One row alone looks lost.
                    _ if n == last && (i + 2 == count || i == usize::from(headed)) => 400,
                    _ if n == last => 0,
                    _ if n == 0 || n + 1 == last => TOGETHER,
                    _ => 200,
                };
            }
            if is_head && !torn && cells.height() * 3 <= self.page.lines * PARTS {
                head = pieces.first().cloned().map(Rc::new);
            }
            rows.append(&mut pieces);
        }

        let caption = self.caption(para, look);
        match rows.last_mut() {
            Some(last) if !caption.is_empty() => last.after = TOGETHER,
            _ => {}
        }
        let mut out = vec![Row::gap(1)];
        out.append(&mut rows);
        if caption.is_empty() {
            out.push(Row::gap(1));
        }
        out.extend(caption);
        out
    }

    /// Some lines of a row, with the rules at its edges.
    fn cells(&self, cells: &Cells, lines: Range<usize>, size: f32) -> Row {
        let leading = self.page.leading;
        let places = |parts: usize| parts as f32 / PARTS as f32 * leading;
        let top = if lines.start == 0 { 0 } else { ROOM + lines.start * LINE };
        let end = if lines.end == cells.lines { cells.height() } else { ROOM + lines.end * LINE };
        // The edge of a row lies below the base line of the grid, where descenders end.
        let edge = 0.28 * leading;
        let y = |from_top: f32| from_top - places(end) + edge;

        let mut row = Row { parts: end - top, ..Row::default() };
        if lines.start == 0 {
            row = row.with(0.0, y(0.0), Ink::Rule(self.page.measure, cells.rules.0));
        }
        if lines.end == cells.lines {
            row = row.with(0.0, y(places(end)), Ink::Rule(self.page.measure, cells.rules.1));
        }
        for (x, column) in &cells.columns {
            for (n, line) in column.iter().enumerate().take(lines.end).skip(lines.start) {
                // Small letters stand in the middle.
                let base = places(ROOM + n * LINE) + places(LINE) / 2.0 + 0.24 * size;
                row = row.with(*x, y(base), Ink::Line(line.clone()));
            }
        }
        row
    }
}

impl Cells {
    /// In [`PARTS`].
    fn height(&self) -> usize {
        self.lines * LINE + 2 * ROOM
    }
}
