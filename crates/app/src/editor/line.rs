//! A paragraph set in lines: where the cursor stands in it, what a click hits, and which parts of
//! the lines belong to a range of the text.

use super::{grid::Grid, shape::Run};
use eframe::egui::{Galley, Rect};
use loom_core::Para;
use std::{ops::Range, sync::Arc};

pub struct Line {
    pub y: f32,
    /// Where the cursor can stand: byte in the paragraph and x. The last one is the end of
    /// the line, which for a wrapped line is also the start of the next.
    pub stops: Vec<(usize, f32)>,
    /// The characters as they are seen from left to right. Empty if that is their order in the
    /// text as well. Spaces at the end of a line may be outside of the column.
    pub cells: Vec<Cell>,
}

/// A character in a line that is not simply written from left to right.
pub struct Cell {
    pub bytes: Range<usize>,
    pub left: f32,
    pub right: f32,
    pub rtl: bool,
}

/// A place between two characters. In front of a word of the other direction one place in the
/// text is at two places of the line, as it is at the end of a wrapped line: `before` chooses the
/// one behind the character before it.
pub type Spot = (usize, bool);

impl Cell {
    /// Where one comes to by leaving the character on this side.
    fn side(&self, left: bool) -> Spot {
        if left == self.rtl { (self.bytes.end, true) } else { (self.bytes.start, false) }
    }
}

impl Line {
    pub fn start(&self) -> usize {
        self.stops[0].0
    }
    fn end(&self) -> usize {
        self.stops[self.stops.len() - 1].0
    }
    fn x(&self, byte: usize) -> f32 {
        let i = self.stops.partition_point(|s| s.0 <= byte);
        self.stops[i.saturating_sub(1)].1
    }
    /// The x of a place in a line with cells: beside the character before or after it.
    fn beside(&self, byte: usize, before: bool) -> f32 {
        let own =
            self.cells.iter().find(|c| if before { c.bytes.end == byte } else { c.bytes.contains(&byte) });
        match own {
            Some(c) if before != c.rtl => c.right,
            Some(c) => c.left,
            None => self.x(byte),
        }
    }
    /// Left and right of the parts of a range, which may be several, in a column of this width.
    fn parts(&self, range: Range<usize>, width: f32) -> Vec<(f32, f32)> {
        let (a, b) = (range.start.max(self.start()), range.end.min(self.end()));
        if a >= b {
            return vec![];
        }
        if self.cells.is_empty() {
            return vec![(self.x(a), self.x(b))];
        }
        let mut out: Vec<(f32, f32)> = vec![];
        for c in self.cells.iter().filter(|c| c.bytes.start < b && a < c.bytes.end && c.left < c.right) {
            match out.last_mut() {
                Some(last) if c.left - last.1 < 0.1 => last.1 = c.right,
                _ => out.push((c.left, c.right)),
            }
        }
        out.iter_mut().for_each(|p| *p = (p.0.max(0.0), p.1.min(width)));
        out.retain(|p| p.0 < p.1);
        out
    }
}

/// A paragraph ready to paint. All positions are relative to its top left corner, or the right one
/// if it is `turned`.
pub struct Laid {
    /// The paragraph as shown: with the text of an input method that is not final yet.
    pub para: Arc<Para>,
    pub galley: Option<Arc<Galley>>,
    pub lines: Vec<Line>,
    /// Where the picture or the table is.
    pub image: Option<Rect>,
    pub grid: Option<Arc<Grid>>,
    /// The words of a long paragraph as they were shaped.
    pub runs: Vec<Arc<Run>>,
    /// The paragraph begins at the right side.
    pub rtl: bool,
    /// The window is mirrored. The letters stand as they are seen, but the screen counts from the
    /// right, so every place asked for or given here does, too.
    pub turned: bool,
    pub width: f32,
    pub line_height: f32,
    pub height: f32,
}

impl Laid {
    /// The paragraph begins on the side that is the right one for the screen.
    pub fn stands_right(&self) -> bool {
        self.rtl != self.turned
    }
    /// From what is seen to what the screen knows, and back.
    fn side(&self, x: f32) -> f32 {
        if self.turned { self.width - x } else { x }
    }
    fn sides(&self, (a, b): (f32, f32)) -> (f32, f32) {
        if self.turned { (self.width - b, self.width - a) } else { (a, b) }
    }
    /// Line and x of the cursor. `before` chooses the end of a wrapped line instead of the
    /// start of the next one, and see [`Spot`].
    pub fn caret(&self, byte: usize, before: bool) -> (usize, f32) {
        let mut i = self.lines.partition_point(|l| l.start() <= byte).saturating_sub(1);
        if before && i > 0 && self.lines[i].start() == byte {
            i -= 1;
        }
        let line = &self.lines[i];
        if line.cells.is_empty() {
            return (i, self.side(line.x(byte)));
        }
        (i, self.side(line.beside(byte, before).clamp(0.0, self.width)))
    }
    /// The nearest place for the cursor in a line.
    pub fn hit(&self, line: usize, x: f32) -> Spot {
        let x = self.side(x);
        let line = line.min(self.lines.len() - 1);
        let l = &self.lines[line];
        if let Some(last) = l.cells.last() {
            let under = l.cells.iter().find(|c| c.left < c.right && x < c.right);
            let spot = under.map_or(last.side(false), |c| c.side(x < (c.left + c.right) * 0.5));
            let wraps = line + 1 < self.lines.len() && spot.0 == l.end();
            return if wraps { self.settle(line, spot.0) } else { spot };
        }
        let near = |a: &(usize, f32), b: &(usize, f32)| (a.1 - x).abs().total_cmp(&(b.1 - x).abs());
        let byte = l.stops.iter().min_by(|a, b| near(a, b)).map_or(0, |s| s.0);
        self.settle(line, byte)
    }
    pub fn line_end(&self, line: usize) -> Spot {
        self.settle(line, self.lines[line].end())
    }
    /// The end of a wrapped line is in front of the space that was swallowed there.
    fn settle(&self, line: usize, byte: usize) -> Spot {
        let l = &self.lines[line];
        if line + 1 == self.lines.len() || byte != l.end() {
            return (byte, false);
        }
        match self.para.text[l.start()..byte].chars().next_back() {
            Some(c) if c.is_whitespace() && l.stops.len() > 2 => (byte - c.len_utf8(), false),
            _ => (byte, true),
        }
    }
    /// Whether the cursor cannot simply go through the text with the arrow keys.
    pub fn is_mixed(&self) -> bool {
        self.lines.iter().any(|l| !l.cells.is_empty())
    }
    /// One step to the left or right on the screen; `None` at the edge of the paragraph.
    pub fn step(&self, (byte, before): Spot, left: bool) -> Option<Spot> {
        let (mut line, _) = self.caret(byte, before);
        let x = self.lines[line].beside(byte, before);
        let at = |cells: &[Cell]| match left {
            // Marks without width belong to the character beside them.
            true => cells.iter().rposition(|c| c.left < c.right && c.right <= x + 0.1),
            false => cells.iter().position(|c| c.left < c.right && c.left >= x - 0.1),
        };
        let cells = &self.lines[line].cells;
        let spot = match at(cells) {
            Some(i) => cells[i].side(left),
            None => {
                // Leaving the line at its end goes on with the next one, whichever side that is.
                let down = left == self.rtl;
                line = if down { line + 1 } else { line.checked_sub(1)? };
                let cells = &self.lines.get(line)?.cells;
                let mut seen = cells.iter().filter(|c| c.left < c.right);
                if left { seen.next_back() } else { seen.next() }?.side(left)
            }
        };
        // Behind the space at the end of a line is the start of the next one.
        let ends = line + 1 < self.lines.len() && spot.0 == self.lines[line].end();
        let space = self.para.text[..spot.0].ends_with(char::is_whitespace);
        Some(if ends && space { (spot.0, false) } else { spot })
    }
    pub fn line_at(&self, y: f32) -> usize {
        self.lines.partition_point(|l| l.y <= y).saturating_sub(1)
    }
    /// The parts of a byte range in each line: line, left and right.
    pub fn spans(&self, range: Range<usize>) -> impl Iterator<Item = (&Line, f32, f32)> {
        self.lines
            .iter()
            .flat_map(move |l| {
                l.parts(range.clone(), self.width).into_iter().map(move |p| (l, self.sides(p)))
            })
            .map(|(l, (a, b))| (l, a, b))
    }
    /// Like [`Laid::spans`] without the spaces swallowed at the end of a wrapped line.
    pub fn words(&self, range: Range<usize>) -> impl Iterator<Item = (&Line, f32, f32)> {
        let last = self.lines.len() - 1;
        self.lines
            .iter()
            .enumerate()
            .flat_map(move |(i, l)| {
                let line = &self.para.text[l.start()..l.end()];
                let end = if i == last { l.end() } else { l.start() + line.trim_end().len() };
                l.parts(range.start..range.end.min(end), self.width)
                    .into_iter()
                    .map(move |p| (l, self.sides(p)))
            })
            .map(|(l, (a, b))| (l, a, b))
    }
}
