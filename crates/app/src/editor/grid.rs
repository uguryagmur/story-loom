//! A table set in rows and columns.

use super::{
    flow::arrange,
    layout::{Look, lay},
    line::Laid,
};
use eframe::egui::{Context, Rect, Vec2, pos2, vec2};
use loom_core::{Table, Text};
use std::sync::Arc;

/// A paragraph in a cell; `y` is the top of its lines below the top of the cell's text.
pub struct Placed {
    pub y: f32,
    pub number: u32,
    pub laid: Arc<Laid>,
}

pub struct Cell {
    pub look: Look,
    pub paras: Vec<Placed>,
    height: f32,
}

pub struct Grid {
    /// The lines between the columns from left to right, and those between the rows.
    pub xs: Vec<f32>,
    pub ys: Vec<f32>,
    /// The first column is at the right, as the screen counts.
    pub rtl: bool,
    pub header: bool,
    pub cells: Vec<Vec<Cell>>,
    /// Between the lines and the words.
    pad: Vec2,
}

/// Cells are a little smaller than the text, and smaller still if a column is narrower than this
/// many letters are high.
const SMALLER: f32 = 0.9;
const SMALLEST: f32 = 0.7;
const NARROW: f32 = 8.0;

impl Grid {
    /// `before` is the same table before a change, whose cells are taken over.
    pub fn new(ctx: &Context, look: &Look, table: &Table, before: Option<&Self>) -> Self {
        let rtl = look.lang.rtl() != look.turned;
        let size = look.text_size();
        let mut wide: Vec<f32> = table.shares().iter().map(|s| (s * look.width).max(size * 1.6)).collect();
        // The least width of some columns must not push the others out of the page.
        let all: f32 = wide.iter().sum();
        wide.iter_mut().for_each(|w| *w *= look.width / all);
        let narrowest = wide.iter().copied().fold(f32::INFINITY, f32::min);
        let pad =
            vec2(look.px((narrowest * 0.08).clamp(3.0 * look.zoom, 10.0 * look.zoom)), look.px(size * 0.36));
        let factor = ((narrowest - 2.0 * pad.x) / (size * NARROW)).clamp(SMALLEST, SMALLER);

        let mut xs = vec![0.0];
        for i in 0..wide.len() {
            let next = xs[i] + if rtl { wide[wide.len() - 1 - i] } else { wide[i] };
            xs.push(next);
        }
        xs.iter_mut().for_each(|x| *x = look.px(*x));

        let mut ys = vec![0.0];
        let mut cells = vec![];
        for (r, row) in table.rows.iter().enumerate() {
            let strong = table.header && r == 0;
            let row: Vec<Cell> = (row.iter().zip(&wide).enumerate())
                .map(|(c, (text, width))| {
                    let look = look.cell(factor, width - 2.0 * pad.x, strong);
                    let old = before.and_then(|b| b.cells.get(r)?.get(c)).filter(|c| c.look == look);
                    Cell::new(ctx, look, text, old)
                })
                .collect();
            let height = row.iter().map(|c| c.height).fold(0.0, f32::max);
            ys.push(ys[r] + look.px(height + 2.0 * pad.y));
            cells.push(row);
        }
        Self { xs, ys, rtl, header: table.header, cells, pad }
    }

    pub fn size(&self) -> Vec2 {
        vec2(self.xs.last().copied().unwrap_or(0.0), self.ys.last().copied().unwrap_or(0.0))
    }
    pub fn columns(&self) -> usize {
        self.xs.len() - 1
    }
    /// The place of a column from the left; turned round it is the same.
    pub fn side(&self, column: usize) -> usize {
        if self.rtl { self.columns() - 1 - column } else { column }
    }
    /// A cell with the space around its words, from the top left corner of the table.
    pub fn rect(&self, row: usize, column: usize) -> Option<Rect> {
        self.cells.get(row)?.get(column)?;
        let i = self.side(column);
        Some(Rect::from_min_max(pos2(self.xs[i], self.ys[row]), pos2(self.xs[i + 1], self.ys[row + 1])))
    }
    /// The place of its words.
    pub fn inside(&self, row: usize, column: usize) -> Option<Rect> {
        Some(self.rect(row, column)?.shrink2(self.pad))
    }
    /// The cell nearest to a point.
    pub fn at(&self, p: Vec2) -> (usize, usize) {
        let find = |stops: &[f32], v| stops[1..stops.len() - 1].partition_point(|s| *s <= v);
        (find(&self.ys, p.y), self.side(find(&self.xs, p.x)))
    }
}

impl Cell {
    fn new(ctx: &Context, look: Look, text: &Text, before: Option<&Self>) -> Self {
        let kinds: Vec<_> = text.paras().iter().map(|p| p.kind).collect();
        let mut y = 0.0;
        let mut paras = vec![];
        for (i, (p, stand)) in text.paras().iter().zip(arrange(&kinds, &look, 0.0)).enumerate() {
            let old = before.and_then(|b| b.paras.get(i)).filter(|o| Arc::ptr_eq(&o.laid.para, p));
            let laid = match old {
                Some(old) => old.laid.clone(),
                None => Arc::new(lay(ctx, &look, p, stand.first, 1, None, None)),
            };
            y += stand.top;
            let below = y + laid.height;
            paras.push(Placed { y, number: stand.number, laid });
            y = below;
        }
        Self { look, paras, height: y }
    }
}
