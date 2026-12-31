//! Tables of a Word document: merged cells, widths, and tables that only draw a frame.

use super::super::{
    pieces::{trimmed, without_notes},
    split::{Line, Role},
};
use loom_core::{Para, ParaKind, Style, Table, Text};

/// Word has no more columns than this.
const MAX_SPAN: usize = 63;
/// A cell with more paragraphs is a page of the book and no cell.
const MAX_LINES: usize = 40;

#[derive(Default)]
pub struct Grid {
    pub widths: Vec<u32>,
    pub rows: Vec<Row>,
}

#[derive(Default)]
pub struct Row {
    /// Repeated on every page.
    pub names: bool,
    pub deleted: bool,
    /// Columns left out before the first cell.
    pub before: usize,
    pub cells: Vec<Cell>,
}

#[derive(Default)]
pub struct Cell {
    /// Over how many columns it goes; 0 counts as 1.
    pub span: usize,
    pub lines: Vec<Line>,
}

fn has_words(l: &Line) -> bool {
    !l.para.text.trim().is_empty() || l.para.table.is_some()
}

impl Cell {
    fn is_filled(&self) -> bool {
        self.lines.iter().any(has_words)
    }
    fn is_bold(&self) -> bool {
        self.lines.iter().filter(|l| has_words(l)).all(|l| l.para.table.is_none() && l.is_all(Style::BOLD))
    }
}

impl Row {
    fn has_nothing(&self) -> bool {
        self.cells.iter().flat_map(|c| &c.lines).all(|l| !has_words(l) && !l.para.is_block())
    }
    /// The cells with the column where each begins.
    fn places(&self) -> impl Iterator<Item = (usize, &Cell)> {
        self.cells.iter().scan(self.before.min(MAX_SPAN), |at, c| {
            let start = *at;
            *at += c.span.clamp(1, MAX_SPAN);
            Some((start, c))
        })
    }
    fn is_bold(&self) -> bool {
        self.cells.iter().any(Cell::is_filled) && self.cells.iter().all(Cell::is_bold)
    }
}

/// What a table becomes.
pub struct Made {
    pub lines: Vec<Line>,
    /// It only draws a frame, so its cells are text now.
    pub text: bool,
    /// Footnotes in cells, which are in brackets now.
    pub notes: usize,
}

impl Grid {
    /// How many cells the table gets, for the memory they take.
    pub fn size(&self) -> usize {
        let columns = self.rows.iter().map(|r| r.places().last().map_or(0, |(at, _)| at + 1)).max();
        columns.unwrap_or(0) * self.rows.len()
    }

    pub fn lines(mut self) -> Made {
        self.rows.retain(|r| !(r.deleted && r.has_nothing()));
        if self.rows.iter().all(Row::has_nothing) {
            return Made { lines: vec![], text: false, notes: 0 };
        }
        if self.is_frame() {
            let cells = self.rows.into_iter().flat_map(|r| r.cells);
            let lines =
                cells.map(|c| c.lines).filter(|c| c.iter().any(|l| has_words(l) || l.para.is_block()));
            return Made { lines: lines.flatten().collect(), text: true, notes: 0 };
        }

        // Columns in which no cell begins only come from cells that are not quite below each other.
        let mut begins: Vec<usize> = self.rows.iter().flat_map(|r| r.places().map(|p| p.0)).collect();
        begins.sort_unstable();
        begins.dedup();
        let mut table = Table::new(self.rows.len(), begins.len());
        table.widths = widths(&self.widths, &begins);
        table.header = self.rows[0].names
            || self.rows[0].is_bold() && self.rows[1..].iter().any(|r| !r.has_nothing() && !r.is_bold());
        let new_page = self.rows[0].cells.iter().flat_map(|c| &c.lines).any(|l| l.new_page);
        let (mut pictures, mut notes) = (vec![], 0);
        for (row, to) in self.rows.into_iter().zip(&mut table.rows) {
            let places: Vec<usize> = row.places().map(|p| p.0).collect();
            for (cell, at) in row.cells.into_iter().zip(places) {
                let at = begins.binary_search(&at).expect("made from the same places");
                to[at] = text(cell.lines, &mut pictures, &mut notes);
            }
        }
        let table = Line { para: Para::table(table, ""), new_page, ..Line::default() };
        Made { lines: std::iter::once(table).chain(pictures).collect(), text: false, notes }
    }

    /// Whether the table is only there for the layout: all words in one column, or whole pages in
    /// its cells.
    fn is_frame(&self) -> bool {
        let cells = || self.rows.iter().flat_map(Row::places).filter(|(_, c)| c.is_filled());
        let first = cells().next().map(|(at, _)| at);
        let page = |c: &Cell| {
            c.lines.len() > MAX_LINES
                || c.lines.iter().any(|l| l.role != Role::Text)
                || c.lines.iter().skip(1).any(|l| l.new_page)
        };
        cells().all(|(at, _)| Some(at) == first) || cells().any(|(_, c)| page(c))
    }
}

/// The widths of the columns that are left, or none if all are as wide.
fn widths(all: &[u32], begins: &[usize]) -> Vec<u16> {
    let ends = begins.iter().skip(1).copied().chain([all.len()]);
    let sum = |(from, to): (&usize, usize)| {
        all.get(*from..to).map_or(0, |w| w.iter().map(|w| u64::from(*w)).sum::<u64>())
    };
    let sums: Vec<u64> = begins.iter().zip(ends).map(sum).collect();
    let (least, most) = (sums.iter().min().copied().unwrap_or(0), sums.iter().max().copied().unwrap_or(0));
    if least == 0 || (most - least) * 50 <= most {
        return vec![];
    }
    let scale = most.div_ceil(u64::from(u16::MAX));
    sums.iter().map(|w| (w / scale).max(1) as u16).collect()
}

/// The content of a cell as a text that may stand in one; pictures go to `pictures`.
fn text(lines: Vec<Line>, pictures: &mut Vec<Line>, notes: &mut usize) -> Text {
    let mut out: Vec<Para> = vec![];
    for l in lines {
        if matches!(l.para.kind, ParaKind::Image(_)) {
            pictures.push(Line { new_page: false, ..l });
        } else if l.para.table.is_some() {
            let inside = Text::from(vec![l.para]).simple();
            out.extend(inside.paras().iter().map(|p| (**p).clone()));
        } else if has_words(&l) {
            *notes += l.para.notes.len();
            let mut p = without_notes(trimmed(l.para));
            if matches!(p.kind, ParaKind::Screen(_)) {
                p.kind = ParaKind::Body;
            }
            out.push(p);
        }
    }
    out.into()
}
