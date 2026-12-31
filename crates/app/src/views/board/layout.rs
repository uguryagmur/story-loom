//! Where the cards and headings are on the board, and where something dragged goes.

use super::cards::Size;
use crate::tree::{self, Row};
use eframe::egui::*;
use loom_core::{NodeId, NodeKind};

pub const GAP: f32 = 14.0;
pub const BOOK: f32 = 96.0;
pub const PART: f32 = 56.0;
pub const CHAPTER: f32 = 42.0;
/// Between two chapters.
const BETWEEN: f32 = 22.0;
/// "Add scene" below a full row of cards.
pub const STRIP: f32 = 32.0;

/// How many cards fit beside each other, and their size.
#[derive(Clone, Copy)]
pub struct Grid {
    pub columns: usize,
    pub card: Vec2,
}
impl Grid {
    pub fn new(width: f32, size: Size) -> Self {
        let least = size.card();
        let columns = (((width + GAP) / (least.x + GAP)) as usize).max(1);
        Self { columns, card: vec2((width + GAP) / columns as f32 - GAP, least.y) }
    }
    pub fn step(&self) -> Vec2 {
        self.card + Vec2::splat(GAP)
    }
    pub fn at(&self, b: &Block, slot: usize) -> Rect {
        let place = vec2((slot % self.columns) as f32, (slot / self.columns) as f32) * self.step();
        Rect::from_min_size(pos2(0.0, b.cards_top) + place, self.card)
    }
}

/// A heading and the cards below it.
pub struct Block {
    /// The book, part or chapter; none for scenes outside of any chapter.
    pub head: Option<usize>,
    /// Comes after a part without belonging to it.
    pub outside: bool,
    /// Where new cards go.
    pub parent: NodeId,
    pub cards: Vec<usize>,
    pub top: f32,
    pub cards_top: f32,
    pub bottom: f32,
}

/// Places everything below each other, from 0 on. Returns the whole height, too.
pub fn layout(rows: &[Row], grid: &Grid) -> (Vec<Block>, f32) {
    let mut out: Vec<Block> = vec![];
    let mut in_part = false;
    for (i, r) in rows.iter().enumerate() {
        let parent = r.parent.unwrap_or(r.id);
        if r.kind == NodeKind::Scene
            && let Some(b) = out.last_mut().filter(|b| b.parent == parent && takes_cards(b, rows))
        {
            b.cards.push(i);
            continue;
        }
        match r.kind {
            NodeKind::Volume => in_part = false,
            NodeKind::Part => in_part = true,
            _ => {}
        }
        let top = r.up.is_none_or(|u| rows[u].kind == NodeKind::Volume);
        let outside = in_part && top && r.kind != NodeKind::Part;
        in_part &= !outside;
        let scene = r.kind == NodeKind::Scene;
        out.push(Block {
            head: (!scene).then_some(i),
            outside,
            parent: if scene { parent } else { r.id },
            cards: if scene { vec![i] } else { vec![] },
            top: 0.0,
            cards_top: 0.0,
            bottom: 0.0,
        });
    }
    let mut y = 8.0;
    for b in &mut out {
        b.top = y;
        if !takes_cards(b, rows) {
            let book = b.head.is_some_and(|h| rows[h].kind == NodeKind::Volume);
            b.cards_top = y + if book { BOOK } else { PART };
            b.bottom = b.cards_top;
            y = b.bottom;
            continue;
        }
        b.cards_top = y + CHAPTER + if b.outside { PART } else { 0.0 };
        let n = b.cards.len();
        b.bottom = b.cards_top + (n / grid.columns) as f32 * grid.step().y;
        b.bottom += if n.is_multiple_of(grid.columns) && n > 0 { STRIP } else { grid.card.y };
        y = b.bottom + BETWEEN;
    }
    (out, y + 48.0)
}
/// Books and parts have no cards of their own; scenes in them without a chapter are a block apart.
pub fn takes_cards(b: &Block, rows: &[Row]) -> bool {
    b.head.is_none_or(|h| rows[h].kind == NodeKind::Chapter)
}

/// Where a dragged card or chapter would go, and the line that shows it.
pub struct Target {
    pub parent: Option<NodeId>,
    pub index: usize,
    pub line: [Pos2; 2],
    /// The cards that make room for a card.
    pub gap: Option<Gap>,
    pub stays: bool,
}

/// A place between two cards: the block, the line of cards in it and the column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gap {
    pub block: usize,
    pub line: usize,
    pub column: usize,
}
impl Gap {
    /// How far the card in `slot` steps aside; the next ones follow a little.
    pub fn push(&self, block: usize, slot: usize, grid: &Grid) -> f32 {
        const ROOM: f32 = 11.0;
        if block != self.block || slot / grid.columns != self.line {
            return 0.0;
        }
        let column = slot % grid.columns;
        if column < self.column {
            -ROOM * 0.5_f32.powi((self.column - 1 - column) as i32)
        } else {
            ROOM * 0.5_f32.powi((column - self.column) as i32)
        }
    }
}

pub fn place_of(rows: &[Row], blocks: &[Block], grid: &Grid, id: NodeId) -> Option<Rect> {
    blocks.iter().find_map(|b| {
        if b.head.is_some_and(|h| rows[h].id == id) {
            let head = pos2(0.0, b.top)..pos2(grid.card.x, b.cards_top);
            return Some(Rect::from_min_max(head.start, head.end));
        }
        let slot = b.cards.iter().position(|c| rows[*c].id == id)?;
        Some(grid.at(b, slot))
    })
}

pub fn card_target(rows: &[Row], blocks: &[Block], grid: &Grid, id: NodeId, p: Pos2) -> Option<Target> {
    let far = |b: &Block| (b.top - p.y).max(p.y - b.bottom).max(0.0);
    let taking = blocks.iter().enumerate().filter(|(_, b)| takes_cards(b, rows));
    let (block, b) = taking.min_by(|(_, a), (_, b)| far(a).total_cmp(&far(b)))?;
    let n = b.cards.len();
    let step = grid.step();
    let line = ((p.y - b.cards_top) / step.y).max(0.0) as usize;
    let line = line.min(n.saturating_sub(1) / grid.columns);
    let column = (p.x / step.x).round().clamp(0.0, grid.columns as f32) as usize;
    let column = if p.y < b.cards_top { 0 } else { column };
    let slot = (line * grid.columns + column).min(n);
    let column = slot - line * grid.columns;
    let x = column as f32 * step.x - GAP / 2.0;
    let y = b.cards_top + line as f32 * step.y;
    let index = tree::slot_index(rows, &b.cards, slot, id);
    Some(Target {
        parent: Some(b.parent),
        index: index.unwrap_or(0),
        line: [pos2(x, y + 4.0), pos2(x, y + grid.card.y - 4.0)],
        gap: Some(Gap { block, line, column }),
        stays: index.is_none(),
    })
}

/// Books, parts and chapters go between their kind. Below the end is outside of the last part.
pub fn chapter_target(
    rows: &[Row],
    blocks: &[Block],
    id: NodeId,
    y: f32,
    end: f32,
    width: f32,
) -> Option<Target> {
    let heads: Vec<&Block> = blocks.iter().filter(|b| b.head.is_some()).collect();
    let list = tree::without_scenes(rows);
    let tops: Vec<f32> = heads.iter().map(|b| b.top).chain([end]).collect();
    let over = tops.iter().rposition(|top| *top <= y).unwrap_or(0).min(heads.len().saturating_sub(1));
    let middle = (tops[over] + tops[over + 1]) / 2.0;
    let gap = if y > middle { over + 1 } else { over };
    let level = if y > end { 0.0 } else { 9.0 };
    let d = tree::drop_at(&list, id, gap as f32, level)?;
    let outside = d.row == heads.len() && d.parent.is_none() && blocks.iter().any(|b| !takes_cards(b, rows));
    let y = if outside { end + 34.0 } else { tops[d.row] - BETWEEN / 2.0 + 2.0 };
    let line = [pos2(0.0, y), pos2(width, y)];
    Some(Target { parent: d.parent, index: d.index, line, gap: None, stays: d.stays })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_step_aside_around_the_gap_only() {
        let grid = Grid { columns: 3, card: vec2(100.0, 50.0) };
        let gap = Gap { block: 1, line: 1, column: 1 };
        let push = |block, slot| gap.push(block, slot, &grid);
        assert_eq!([3, 4, 5].map(|slot| push(1, slot)), [-11.0, 11.0, 5.5]);
        assert_eq!([push(1, 0), push(1, 6), push(0, 4)], [0.0; 3]);
    }
}
