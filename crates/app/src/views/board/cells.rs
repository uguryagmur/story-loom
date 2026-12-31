//! The table behind one frame of the outline: where its cells are, its sums, and what the
//! cells look like.

use super::{
    columns::{Column, Place, TITLE},
    fields::Set,
};
use crate::tree::Row;
use crate::{cx::Cx, i18n::tr, theme::Theme, widgets};
use eframe::egui::*;
use loom_core::{Node, NodeId, NodeKind};
use std::collections::HashMap;

pub const PAD: f32 = 10.0;

/// Sums over the scenes in a branch that are not hidden by the filter.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Total {
    pub scenes: usize,
    pub words: usize,
    /// The goals of the scenes together.
    pub goal: usize,
}
impl Total {
    pub fn add(&mut self, o: Total) {
        self.scenes += o.scenes;
        self.words += o.words;
        self.goal += o.goal;
    }
}

/// What the cells of one frame need to know.
pub struct Table {
    pub places: Vec<Place>,
    /// The table on screen, without header and footer.
    pub view: Rect,
    /// Left edge of the first column, which moves when scrolling sideways.
    pub left: f32,
    pub totals: HashMap<NodeId, Total>,
    pub filtered: bool,
    /// The title stays at the left edge while the other columns scroll below it.
    pub pinned: bool,
}
impl Table {
    pub fn cell(&self, p: &Place, y: Rangef) -> Rect {
        let left = self.left + p.left;
        let left = if self.pinned && p.column == TITLE { left.max(self.view.left()) } else { left };
        Rect::from_x_y_ranges(left..=left + p.width, y)
    }
    /// The columns in the order to paint them: the title last, above the others.
    pub fn cells(&self, y: Rangef) -> impl Iterator<Item = (Column, Rect)> {
        let title = self.places.iter().filter(|p| p.column == TITLE);
        let others = self.places.iter().filter(|p| p.column != TITLE);
        others.chain(title).map(move |p| (p.column, self.cell(p, y)))
    }
}

pub fn totals(cx: &mut Cx, rows: &[Row]) -> (HashMap<NodeId, Total>, Total) {
    let mut sums = vec![Total::default(); rows.len()];
    let mut book = Total::default();
    for i in (0..rows.len()).rev() {
        let r = &rows[i];
        if r.kind == NodeKind::Scene {
            let goal = cx.book.get(r.id).and_then(|n| n.word_goal).unwrap_or(0) as usize;
            sums[i] = Total { scenes: 1, words: cx.counts.words(cx.book, r.id), goal };
        }
        let sum = sums[i];
        match r.up {
            Some(up) => sums[up].add(sum),
            None => book.add(sum),
        }
    }
    (rows.iter().map(|r| r.id).zip(sums).collect(), book)
}

pub fn names(set: Set, cx: &Cx, node: &Node) -> String {
    widgets::list(set.of(cx.book, node).iter().map(|s| s.0.to_owned()).collect())
}

/// As many small coloured names as fit, then how many more there are. Returns whether
/// something is cut off.
pub fn chips(ui: &Ui, t: &Theme, all: &[(&str, loom_core::Rgb)], left: f32, y: f32, room: f32) -> bool {
    let mut x = left;
    for (i, (name, color)) in all.iter().enumerate() {
        let rest = all.len() - i - 1;
        let end = left + room - if rest > 0 { 24.0 } else { 0.0 };
        let name = if name.is_empty() { tr("Without a name") } else { name };
        let text =
            widgets::line(ui, widgets::text(name, 12.0, 500.0, t.tint(*color)), (end - x - 14.0).max(20.0));
        if i > 0 && (text.elided || x + text.size().x + 14.0 > end) {
            let more = widgets::text(format!("+{}", rest + 1), 12.0, 500.0, t.muted);
            widgets::paint_line(ui, x + 2.0, y, widgets::line(ui, more, 40.0));
            return true;
        }
        let elided = text.elided;
        let tag =
            Rect::from_center_size(pos2(x + text.size().x / 2.0 + 7.0, y), vec2(text.size().x + 14.0, 21.0));
        ui.painter().rect_filled(tag, 10.0, t.wash(*color));
        widgets::paint_line(ui, x + 7.0, y, text);
        if elided && rest == 0 {
            return true;
        }
        x = tag.right() + 4.0;
    }
    false
}

/// Goal and a bar that fills up to it. Without a goal of its own, a part or chapter shows
/// the goals of its scenes together.
pub fn goal(ui: &Ui, t: &Theme, table: &Table, node: &Node, total: Total, cell: Rect) {
    let own = node.word_goal.filter(|_| node.kind == NodeKind::Scene || !table.filtered);
    let goal = own.map_or(total.goal, |g| g as usize);
    goal_bar(ui, t, total.words, goal, cell);
}
pub fn goal_bar(ui: &Ui, t: &Theme, words: usize, goal: usize, cell: Rect) {
    if goal == 0 {
        return;
    }
    let y = cell.center().y;
    let part = words as f32 / goal as f32;
    let number = widgets::line(
        ui,
        widgets::text(widgets::number(goal), 12.5, 450.0, t.text),
        cell.width() - 2.0 * PAD,
    );
    let right = cell.right() - PAD - number.size().x;
    widgets::paint_line(ui, right, y, number);
    let bar = Rect::from_x_y_ranges(cell.left() + PAD..=right - 8.0, y - 2.5..=y + 2.5);
    if bar.width() > 12.0 {
        ui.painter().rect_filled(bar, 2.5, t.line);
        let done = bar.with_max_x(bar.left() + bar.width() * part.clamp(0.0, 1.0));
        ui.painter().rect_filled(done, 2.5, if part >= 1.0 { t.good } else { t.accent });
    }
}
