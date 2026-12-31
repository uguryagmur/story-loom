//! Rows of text divided into pages. Every row is a whole number of grid lines high, so lines on
//! facing pages and on both sides of a sheet stand at the same height.

use super::line::Line;
use krilla::image::Image;
use std::{ops::Range, rc::Rc};

/// Thickness of a thin line.
pub const HAIRLINE: f32 = 0.5;

/// Rows of a table are not on the grid; their height counts in these parts of a grid line.
pub const PARTS: usize = 8;

/// A page never ends here unless there is no other way.
pub const TOGETHER: u32 = 1_000_000;

#[derive(Clone, Debug)]
pub enum Ink {
    Line(Line),
    /// A line of this width and thickness.
    Rule(f32, f32),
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
    /// Height of a row of a table, in [`PARTS`], which has no `lines`.
    pub parts: usize,
    /// Disappears at the top and bottom of a page.
    pub gap: bool,
    /// How bad it is to end a page after this row.
    pub after: u32,
    pub marks: Vec<Mark>,
    /// The footnotes with their signs in this row, as lines.
    pub notes: Vec<Vec<Line>>,
    /// Stands again above this row if a page starts with it.
    pub head: Option<Rc<Row>>,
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
    /// Where the row ends if it starts at a height on the page. Both count in [`PARTS`].
    pub fn end(&self, start: usize) -> usize {
        if self.parts > 0 { start + self.parts } else { start.next_multiple_of(PARTS) + self.lines * PARTS }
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

/// Line height of footnotes compared to that of the text.
pub const NOTE_LEADING: f32 = 0.84;

/// The room that lines of footnotes and the rule above them take at the foot of a page, in
/// [`PARTS`].
fn note_room(lines: usize) -> usize {
    if lines == 0 { 0 } else { ((lines as f32 * NOTE_LEADING + 0.9) * PARTS as f32).ceil() as usize }
}
/// How many lines of footnotes have room there.
fn notes_in(room: usize) -> usize {
    let lines = (room as f32 / PARTS as f32 - 0.9) / NOTE_LEADING;
    let lines = lines.max(0.0) as usize;
    // Rounding may cost a line, or give one.
    if note_room(lines + 1) <= room { lines + 1 } else { lines - usize::from(note_room(lines) > room) }
}

/// One page of a chapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leaf {
    pub rows: Range<usize>,
    /// Lines of footnotes at its foot: what is left from the page before, then its own.
    pub notes: usize,
}

/// The cheapest way to the start of a page.
#[derive(Clone, Copy)]
struct Way {
    cost: u64,
    from: usize,
    /// Lines of footnotes on the page before, and those that had no room there.
    notes: usize,
    waiting: usize,
}

/// The rows on each page. The first page is a right-hand page.
///
/// All page ends of a chapter are chosen together: no lonely lines, facing pages equally long,
/// footnotes on the page of their sign. Only the end of a long footnote may go to the next page.
pub fn paginate(rows: &[Row], height: usize) -> Vec<Leaf> {
    let height = height.max(1) * PARTS;
    let end = rows.len();
    let nowhere = Way { cost: u64::MAX, from: usize::MAX, notes: 0, waiting: 0 };
    let mut best = vec![nowhere; (end + 1) * STATES];
    if end == 0 {
        return vec![];
    }
    best[FREE].cost = 0;
    let half = notes_in(height / 2).max(1);
    for start in 0..end {
        let first = rows[start..].iter().position(|r| !r.gap).map_or(end, |n| start + n);
        for state in 0..STATES {
            let from = start * STATES + state;
            let Way { cost: so_far, waiting, .. } = best[from];
            if so_far == u64::MAX {
                continue;
            }
            let left = state == LEFT;
            let head = rows.get(first).and_then(|r| r.head.as_ref());
            let mut used = head.map_or(0, |h| h.parts);
            let mut filled = used;
            // Lines of footnotes: all, and those that must be on this page. Of a very long note
            // from the page before, half a page is enough.
            let mut notes = waiting;
            let mut needed = if waiting == 0 { 0 } else { waiting.min(half) };
            for (i, row) in rows.iter().enumerate().skip(first.min(end - 1)) {
                used = row.end(used);
                if !row.gap {
                    filled = used;
                }
                for note in &row.notes {
                    needed = notes + note.len().min(2);
                    notes += note.len();
                }
                if filled + note_room(needed) > height && i > first {
                    break;
                }
                let done = i + 1 == end;
                if row.gap && !done {
                    continue;
                }
                let shown = if notes == 0 { 0 } else { notes.min(notes_in(height.saturating_sub(filled))) };
                let waiting = notes - shown;
                let short = height.saturating_sub(filled + note_room(shown)) / PARTS;
                let mut cost = if done {
                    // Two lines alone on the last page look forgotten.
                    if start > 0 && filled < 4 * PARTS { 700 } else { 0 }
                } else {
                    let empty = short as u64;
                    let uneven =
                        if left || state == FREE { 0 } else { state.abs_diff(short.min(FREE)) as u64 };
                    let turned = if !left && row.divided() { 150 } else { 0 };
                    u64::from(row.after) + 150 * empty * empty + 1500 * uneven + turned
                };
                if waiting > 0 {
                    cost += if done { 4000 } else { 1200 };
                }
                if shown < needed {
                    cost += u64::from(TOGETHER);
                }
                cost += so_far;
                let next = if left { short.min(FREE) } else { LEFT };
                let to = &mut best[(i + 1) * STATES + next];
                if cost < to.cost {
                    *to = Way { cost, from, notes: shown, waiting };
                }
            }
        }
    }

    let last = (0..STATES).map(|s| end * STATES + s).min_by_key(|&s| best[s].cost);
    let mut at = last.unwrap_or(end * STATES);
    let mut waiting = best[at].waiting;
    let mut out = vec![];
    while at >= STATES {
        let Way { from, notes, .. } = best[at];
        if from == usize::MAX {
            break;
        }
        let (start, stop) = (from / STATES, at / STATES);
        let skip = rows[start..stop].iter().take_while(|r| r.gap).count();
        out.push(Leaf { rows: start + skip..stop, notes });
        at = from;
    }
    out.reverse();
    while waiting > 0 {
        let notes = waiting.min(notes_in(height).max(1));
        out.push(Leaf { rows: end..end, notes });
        waiting -= notes;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Paragraphs of the given numbers of lines.
    fn paras(lengths: &[usize]) -> Vec<Row> {
        lengths.iter().flat_map(|&n| text_rows((0..n).map(|_| Line::default()).collect())).collect()
    }
    fn heights(rows: &[Row], pages: &[Leaf]) -> Vec<usize> {
        pages.iter().map(|p| rows[p.rows.clone()].iter().map(|r| r.lines).sum()).collect()
    }

    fn ranges(pages: &[Leaf]) -> Vec<Range<usize>> {
        pages.iter().map(|p| p.rows.clone()).collect()
    }
    fn note(lines: usize) -> Vec<Line> {
        vec![Line::default(); lines]
    }

    #[test]
    fn every_row_is_on_one_page() {
        let lengths: Vec<usize> = (0..400).map(|i| 1 + (i * 7 + i / 3) % 9).collect();
        let rows = paras(&lengths);
        for height in [1, 2, 3, 5, 8, 20, 32] {
            let pages = paginate(&rows, height);
            assert_eq!(pages[0].rows.start, 0);
            assert_eq!(pages.last().unwrap().rows.end, rows.len());
            assert!(pages.windows(2).all(|p| p[0].rows.end == p[1].rows.start));
            assert!(heights(&rows, &pages).iter().all(|h| *h <= height));
        }
    }

    #[test]
    fn no_lonely_lines_and_even_spreads() {
        let lengths: Vec<usize> = (0..400).map(|i| 1 + (i * 7 + i / 3) % 9).collect();
        let rows = paras(&lengths);
        let pages = paginate(&rows, 30);
        for p in &pages[..pages.len() - 1] {
            assert_ne!(rows[p.rows.end - 1].after, TOGETHER);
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
        assert_eq!(ranges(&pages), [0..4, 5..9]);
        assert!(paginate(&[], 4).is_empty());
        assert_eq!(paginate(&[Row::gap(2)], 4).len(), 1);
    }

    #[test]
    fn the_room_for_footnotes_is_counted_both_ways() {
        for room in 0..400 {
            let lines = notes_in(room);
            assert!(note_room(lines) <= room && note_room(lines + 1) > room, "{room}");
        }
    }

    /// Every page has room for its rows and its notes, every note starts where its sign is, and
    /// no line of a note is lost.
    #[test]
    fn footnotes_stand_on_the_page_of_their_sign() {
        for (every, long) in [(5, 1), (7, 3), (3, 9), (40, 90), (1, 2), (2, 40)] {
            let mut rows = paras(&(0..90).map(|i| 1 + (i * 7) % 9).collect::<Vec<_>>());
            for (i, r) in rows.iter_mut().enumerate().filter(|(i, _)| i % every == every - 1) {
                r.notes = vec![note(1 + (i * 5) % long)];
            }
            let pages = paginate(&rows, 30);
            let mut waiting = 0;
            for p in &pages {
                let new: Vec<usize> =
                    rows[p.rows.clone()].iter().flat_map(|r| &r.notes).map(Vec::len).collect();
                assert!(p.rows.len() * PARTS + note_room(p.notes) <= 30 * PARTS, "{every} {long} {p:?}");
                let last = new.last().map_or(0, |n| n - 1);
                assert!(new.is_empty() || p.notes + last > waiting + new.iter().sum::<usize>() - 1);
                waiting = waiting + new.iter().sum::<usize>() - p.notes;
            }
            assert_eq!(waiting, 0);
            assert_eq!(pages.iter().map(|p| p.rows.len()).sum::<usize>(), rows.len());
        }
    }

    #[test]
    fn a_long_footnote_at_the_very_end_gets_pages_of_its_own() {
        let mut rows = paras(&[3]);
        rows[2].notes = vec![note(100)];
        let pages = paginate(&rows, 20);
        assert_eq!(pages[0].rows, 0..3);
        assert!(pages.len() > 4 && pages[1..].iter().all(|p| p.rows.is_empty() && p.notes > 0));
        assert_eq!(pages.iter().map(|p| p.notes).sum::<usize>(), 100);
    }

    #[test]
    fn rows_of_a_table_repeat_its_head_and_the_text_returns_to_the_grid() {
        let head = Rc::new(Row { parts: 12, ..Row::default() });
        let row = |_| Row { parts: 11, head: Some(head.clone()), ..Row::default() };
        let rows: Vec<Row> = (0..20).map(row).chain(paras(&[3])).collect();
        let pages = paginate(&rows, 10);
        // 12 + 6 * 11 of 80 parts.
        assert_eq!(pages[0].rows, 0..6);
        assert_eq!(rows[19].end(5), 16);
        assert_eq!(rows[20].end(19), 32);
    }

    #[test]
    fn a_row_higher_than_the_page_gets_its_own() {
        let mut rows = paras(&[2, 2]);
        rows.insert(2, Row { lines: 50, ..Row::default() });
        assert_eq!(ranges(&paginate(&rows, 10)), [0..2, 2..3, 3..5]);
    }
}
