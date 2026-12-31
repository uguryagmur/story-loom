//! Rows of text divided into pages. Every row is a whole number of grid lines high, so lines on
//! facing pages and on both sides of a sheet stand at the same height.

use super::para::Line;
use krilla::image::Image;
use std::ops::Range;

/// A page never ends here unless there is no other way.
pub const TOGETHER: u32 = 1_000_000;

#[derive(Clone, Debug)]
pub enum Ink {
    Line(Line),
    /// A thin line of this width.
    Rule(f32),
    Image(Image, f32, f32),
}

/// Something printed, relative to the left edge of the text and the base line of its row.
#[derive(Clone, Debug)]
pub struct Mark {
    pub x: f32,
    pub y: f32,
    pub ink: Ink,
}

#[derive(Clone, Debug, Default)]
pub struct Row {
    /// Height in grid lines.
    pub lines: usize,
    /// Disappears at the top and bottom of a page.
    pub gap: bool,
    /// How bad it is to end a page after this row.
    pub after: u32,
    pub marks: Vec<Mark>,
}

impl Row {
    pub fn gap(lines: usize) -> Self {
        Self { lines, gap: true, ..Self::default() }
    }
    /// Empty room that stays, also at the top of a page.
    pub fn sink(lines: usize) -> Self {
        Self { lines, after: TOGETHER, ..Self::default() }
    }
    pub fn line(line: Line) -> Self {
        Self { lines: 1, ..Self::default() }.with(0.0, 0.0, Ink::Line(line))
    }
    pub fn together(mut self) -> Self {
        self.after = TOGETHER;
        self
    }
    #[must_use]
    pub fn with(mut self, x: f32, y: f32, ink: Ink) -> Self {
        self.marks.push(Mark { x, y, ink });
        self
    }
    fn divided(&self) -> bool {
        self.marks.iter().any(|m| matches!(&m.ink, Ink::Line(l) if l.divided))
    }
}

/// The lines of a paragraph: its first and last line never stand alone.
pub fn text_rows(lines: Vec<Line>) -> Vec<Row> {
    let count = lines.len();
    let rows = lines.into_iter().enumerate().map(|(i, line)| {
        let row = Row::line(line);
        if count > 1 && (i == 0 || i + 2 == count) { row.together() } else { row }
    });
    rows.collect()
}

/// Lines a page is shorter than it could be, as far as the facing page cares.
/// The last class stands for "much shorter, or no facing page".
const CLASSES: usize = 6;
const FREE: usize = CLASSES - 1;
/// Per row: a right-hand page that starts there, for every class of its left neighbour, and a
/// left-hand page.
const STATES: usize = CLASSES + 1;
const LEFT: usize = CLASSES;

/// The rows on each page. The first page is a right-hand page.
///
/// All page ends of a chapter are chosen together: no lonely lines, facing pages equally long.
pub fn paginate(rows: &[Row], height: usize) -> Vec<Range<usize>> {
    let height = height.max(1);
    let end = rows.len();
    let mut best = vec![(u64::MAX, usize::MAX); (end + 1) * STATES];
    if end == 0 {
        return vec![];
    }
    best[FREE].0 = 0;
    for start in 0..end {
        let first = rows[start..].iter().position(|r| !r.gap).map_or(end, |n| start + n);
        for state in 0..STATES {
            let from = start * STATES + state;
            let so_far = best[from].0;
            if so_far == u64::MAX {
                continue;
            }
            let left = state == LEFT;
            let (mut used, mut filled) = (0, 0);
            for (i, row) in rows.iter().enumerate().skip(first.min(end - 1)) {
                used += row.lines;
                if !row.gap {
                    filled = used;
                }
                if filled > height && i > first {
                    break;
                }
                let done = i + 1 == end;
                if row.gap && !done {
                    continue;
                }
                let short = height.saturating_sub(filled);
                let mut cost = if done {
                    // Two lines alone on the last page look forgotten.
                    if start > 0 && filled < 4 { 700 } else { 0 }
                } else {
                    let empty = short as u64;
                    let uneven =
                        if left || state == FREE { 0 } else { state.abs_diff(short.min(FREE)) as u64 };
                    let turned = if !left && row.divided() { 150 } else { 0 };
                    u64::from(row.after) + 150 * empty * empty + 1500 * uneven + turned
                };
                cost += so_far;
                let next = if left { short.min(FREE) } else { LEFT };
                let to = &mut best[(i + 1) * STATES + next];
                if cost < to.0 {
                    *to = (cost, from);
                }
            }
        }
    }

    let last = (0..STATES).map(|s| end * STATES + s).min_by_key(|&s| best[s].0);
    let mut at = last.unwrap_or(end * STATES);
    let mut out = vec![];
    while at >= STATES {
        let from = best[at].1;
        if from == usize::MAX {
            break;
        }
        let (start, stop) = (from / STATES, at / STATES);
        let skip = rows[start..stop].iter().take_while(|r| r.gap).count();
        out.push(start + skip..stop);
        at = from;
    }
    out.reverse();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Paragraphs of the given numbers of lines.
    fn paras(lengths: &[usize]) -> Vec<Row> {
        lengths.iter().flat_map(|&n| text_rows((0..n).map(|_| Line::default()).collect())).collect()
    }
    fn heights(rows: &[Row], pages: &[Range<usize>]) -> Vec<usize> {
        pages.iter().map(|p| rows[p.clone()].iter().map(|r| r.lines).sum()).collect()
    }

    #[test]
    fn every_row_is_on_one_page() {
        let lengths: Vec<usize> = (0..400).map(|i| 1 + (i * 7 + i / 3) % 9).collect();
        let rows = paras(&lengths);
        for height in [1, 2, 3, 5, 8, 20, 32] {
            let pages = paginate(&rows, height);
            assert_eq!(pages[0].start, 0);
            assert_eq!(pages.last().unwrap().end, rows.len());
            assert!(pages.windows(2).all(|p| p[0].end == p[1].start));
            assert!(heights(&rows, &pages).iter().all(|h| *h <= height));
        }
    }

    #[test]
    fn no_lonely_lines_and_even_spreads() {
        let lengths: Vec<usize> = (0..400).map(|i| 1 + (i * 7 + i / 3) % 9).collect();
        let rows = paras(&lengths);
        let pages = paginate(&rows, 30);
        for p in &pages[..pages.len() - 1] {
            assert_ne!(rows[p.end - 1].after, TOGETHER);
        }
        let h = heights(&rows, &pages);
        for spread in h[1..h.len() - 1].as_chunks::<2>().0 {
            assert!(spread[0].abs_diff(spread[1]) <= 1, "{h:?}");
        }
        let even = h[1..h.len() - 1].as_chunks::<2>().0.iter().filter(|s| s[0] == s[1]).count();
        assert!(even * 10 >= h.len() / 2 * 9, "{even} of {}", h.len() / 2);
    }

    #[test]
    fn gaps_vanish_at_page_edges() {
        let mut rows = paras(&[4, 4]);
        rows.insert(4, Row::gap(1));
        let pages = paginate(&rows, 4);
        assert_eq!(pages, [0..4, 5..9]);
        assert!(paginate(&[], 4).is_empty());
        assert_eq!(paginate(&[Row::gap(2)], 4).len(), 1);
    }

    #[test]
    fn a_row_higher_than_the_page_gets_its_own() {
        let mut rows = paras(&[2, 2]);
        rows.insert(2, Row { lines: 50, ..Row::default() });
        assert_eq!(paginate(&rows, 10), [0..2, 2..3, 3..5]);
    }
}
