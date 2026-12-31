//! The manuscript as a flat list of rows, and the rules for naming, adding, moving and copying.
//!
//! Every screen that lists books, parts, chapters and scenes builds on this module, so that
//! numbers, names and places are the same everywhere. A project with one book has no row for
//! it: its parts and chapters are at the top.

use crate::i18n::tr;
use loom_core::{Book, CommentId, MoveError, Node, NodeId, NodeKind, Rgb, Text};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    ops::Range,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub id: NodeId,
    pub kind: NodeKind,
    pub depth: usize,
    /// The row of the parent in the same list.
    pub up: Option<usize>,
    /// The parent in the project, also if it has no row. Only volumes have none.
    pub parent: Option<NodeId>,
    /// Position among all its siblings, also those that are not in the list.
    pub index: usize,
    /// Number of the book, part or chapter as the reader sees it; none if it is left out.
    pub number: Option<usize>,
    pub children: usize,
    /// Closed, with its inside left out.
    pub folded: bool,
}

/// Counts books, parts and chapters like the reader does: every book starts from one, and what is
/// left out of the export has no number.
#[derive(Default)]
struct Reader {
    books: usize,
    parts: usize,
    chapters: usize,
    /// The level of what is left out.
    excluded: Option<usize>,
}
impl Reader {
    fn number(&mut self, book: &Book, depth: usize, id: NodeId, n: &Node) -> Option<usize> {
        self.excluded = self.excluded.filter(|d| depth > *d).or(n.exclude.then_some(depth));
        let counter = match n.kind {
            NodeKind::Volume => {
                (self.parts, self.chapters) = (0, 0);
                &mut self.books
            }
            NodeKind::Part => &mut self.parts,
            NodeKind::Chapter if book.is_numbered(id) => &mut self.chapters,
            _ => return None,
        };
        if self.excluded.is_some() {
            return None;
        }
        *counter += 1;
        Some(*counter)
    }
}
/// The numbers of books, parts and chapters, given with their levels in [`Book::walk`]. Quicker
/// than [`rows`] if the scenes do not matter.
pub fn numbers<'a>(
    book: &Book,
    branches: impl Iterator<Item = (usize, NodeId, &'a Node)>,
) -> HashMap<NodeId, Option<usize>> {
    let mut reader = Reader::default();
    let listed = branches.filter(|(_, _, n)| book.is_series() || n.kind != NodeKind::Volume);
    listed.map(|(depth, id, n)| (id, reader.number(book, depth, id, n))).collect()
}

/// All books, parts, chapters and scenes in reading order. Every book counts from one.
pub fn rows(book: &Book) -> Vec<Row> {
    let only = (!book.is_series()).then(|| book.first());
    let mut out: Vec<Row> = vec![];
    let mut path: Vec<usize> = vec![];
    let mut next = vec![0];
    let mut reader = Reader::default();
    for (depth, id) in book.outline() {
        let n = book.node(id);
        path.truncate(depth);
        next.resize(depth + 1, 0);
        let number = reader.number(book, depth, id, n);
        let (up, index) = (path.last().copied(), next[depth]);
        let parent = up.map(|u| out[u].id).or(only);
        next[depth] += 1;
        path.push(out.len());
        let children = n.children.len();
        out.push(Row { id, kind: n.kind, depth, up, parent, index, number, children, folded: false });
    }
    out
}

pub fn find(rows: &[Row], id: NodeId) -> Option<usize> {
    rows.iter().position(|r| r.id == id)
}
/// The rows of a branch, itself included.
pub fn branch(rows: &[Row], at: usize) -> Range<usize> {
    let depth = rows[at].depth;
    at..at + 1 + rows[at + 1..].iter().take_while(|r| r.depth > depth).count()
}
/// The row of this kind that `at` is in, or `at` itself.
pub fn around(rows: &[Row], at: usize, kind: NodeKind) -> Option<usize> {
    std::iter::successors(Some(at), |i| rows[*i].up).find(|i| rows[*i].kind == kind)
}
pub fn scenes(rows: &[Row], range: Range<usize>) -> Vec<NodeId> {
    rows[range].iter().filter(|r| r.kind == NodeKind::Scene).map(|r| r.id).collect()
}

fn keep(rows: &[Row], wanted: &[bool]) -> Vec<Row> {
    let mut place = vec![None; rows.len()];
    let mut out = Vec::with_capacity(rows.len());
    for (i, r) in rows.iter().enumerate().filter(|(i, _)| wanted[*i]) {
        place[i] = Some(out.len());
        out.push(Row { up: r.up.and_then(|u| place[u]), ..*r });
    }
    out
}
/// Only the rows that pass, with the books, parts and chapters they are in.
pub fn matching(rows: &[Row], passes: impl Fn(&Row) -> bool) -> Vec<Row> {
    let mut wanted: Vec<bool> = rows.iter().map(passes).collect();
    for i in (0..rows.len()).rev() {
        if let Some(up) = rows[i].up.filter(|_| wanted[i]) {
            wanted[up] = true;
        }
    }
    keep(rows, &wanted)
}
pub fn without_scenes(rows: &[Row]) -> Vec<Row> {
    keep(rows, &rows.iter().map(|r| r.kind != NodeKind::Scene).collect::<Vec<_>>())
}
/// Without the inside of closed branches.
pub fn unfolded(rows: &[Row], closed: &BTreeSet<NodeId>) -> Vec<Row> {
    let mut wanted = vec![false; rows.len()];
    for (i, r) in rows.iter().enumerate() {
        wanted[i] = r.up.is_none_or(|u| wanted[u] && !closed.contains(&rows[u].id));
    }
    let mut out = keep(rows, &wanted);
    out.iter_mut().for_each(|r| r.folded = closed.contains(&r.id));
    out
}

// --- names ---------------------------------------------------------------------------------

/// The colour of a book, the same on every screen: its own, or the next of the palette.
pub fn color_of(book: &Book, volume: NodeId) -> Rgb {
    let nth = book.volumes().iter().position(|v| *v == volume).unwrap_or(0);
    book.get_volume(volume).and_then(|v| v.color).unwrap_or(Rgb::nth(nth + 1))
}

pub fn kind_name(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Volume => tr("Book"),
        NodeKind::Part => tr("Part##of a book"),
        NodeKind::Chapter => tr("Chapter"),
        NodeKind::Scene => tr("Scene##of a story"),
    }
}
/// What stands for a missing title: "Chapter 3", "Untitled scene".
pub fn stand_in(kind: NodeKind, number: Option<usize>) -> String {
    match (kind, number) {
        (NodeKind::Scene, _) => tr("Untitled scene").into(),
        (NodeKind::Volume, Some(n)) => tr!("Book {n}##of a series", n = n),
        (NodeKind::Part, Some(n)) => tr!("Part {n}##of a book", n = n),
        (NodeKind::Chapter, Some(n)) => tr!("Chapter {n}", n = n),
        (NodeKind::Volume, None) => tr("Untitled book").into(),
        (NodeKind::Part, None) => tr("Untitled part").into(),
        (NodeKind::Chapter, None) => tr("Untitled chapter").into(),
    }
}
/// The title, or what stands for it.
pub fn name(book: &Book, id: NodeId, number: Option<usize>) -> String {
    let title = book.title_of(id);
    if title.trim().is_empty() { stand_in(book.node(id).kind, number) } else { title.into() }
}

/// The name of the series, maybe empty. None for a single book, unless the series has a name
/// and waits for its second book.
pub fn series(book: &Book) -> Option<&str> {
    let title = book.title.trim();
    (book.is_series() || !title.is_empty()).then_some(title)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Titled {
    pub name: String,
    /// What it is in: the chapter around a scene, the part or book around a chapter.
    /// Empty at the top.
    pub up: String,
}
/// The names of everything in the manuscript.
pub fn titles(book: &Book) -> HashMap<NodeId, Titled> {
    let rows = rows(book);
    let names: Vec<String> = rows.iter().map(|r| name(book, r.id, r.number)).collect();
    let titled = |(i, r): (usize, &Row)| {
        let up = r.up.map(|u| names[u].clone()).unwrap_or_default();
        (r.id, Titled { name: names[i].clone(), up })
    };
    rows.iter().enumerate().map(titled).collect()
}

/// Where every scene is, for lists of scenes from everywhere: "Chapter 3", in a series
/// "The Salt Road · Chapter 3". Empty outside of chapters and parts.
pub fn places(book: &Book) -> HashMap<NodeId, String> {
    let rows = rows(book);
    let named = |at: usize| name(book, rows[at].id, rows[at].number);
    let place = |(i, r): (usize, &Row)| {
        let up = r.up.filter(|u| rows[*u].kind != NodeKind::Volume).map(named);
        let volume = around(&rows, i, NodeKind::Volume).map(named);
        let all: Vec<String> = volume.into_iter().chain(up).collect();
        (r.id, all.join(" · "))
    };
    rows.iter().enumerate().filter(|(_, r)| r.kind == NodeKind::Scene).map(place).collect()
}

// --- adding and moving ---------------------------------------------------------------------

/// Where a new part, chapter or scene goes: at the end of the selected one if it fits
/// there, otherwise right after it; without a selection at the end of the last book.
pub fn place_after(book: &Book, rows: &[Row], selected: Option<NodeId>, kind: NodeKind) -> (NodeId, usize) {
    let home = |rows: &[Row]| {
        let row = match kind {
            NodeKind::Scene => rows.iter().rfind(|r| r.kind == NodeKind::Chapter),
            // The last part, unless a chapter comes after it.
            NodeKind::Chapter => rows.iter().rfind(|r| {
                r.kind == NodeKind::Part
                    || r.kind == NodeKind::Chapter && r.parent.is_some_and(|p| book.get_volume(p).is_some())
            }),
            _ => None,
        };
        row.filter(|r| r.kind < kind).map(|r| r.id)
    };
    let last = *book.volumes().last().unwrap_or(&book.first());
    let Some(mut at) = selected.and_then(|id| find(rows, id)) else {
        let end = rows.iter().rposition(|r| r.kind == NodeKind::Volume).unwrap_or(0);
        return (home(&rows[end..]).unwrap_or(last), usize::MAX);
    };
    if rows[at].kind < kind {
        return (home(&rows[branch(rows, at)]).unwrap_or(rows[at].id), usize::MAX);
    }
    while let Some(up) = rows[at].up.filter(|up| rows[*up].kind >= kind) {
        at = up;
    }
    (rows[at].parent.unwrap_or(last), rows[at].index + 1)
}

/// The name of the undo step.
pub fn add_label(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Volume => crate::i18n::msg!("add book"),
        NodeKind::Part => crate::i18n::msg!("add part"),
        NodeKind::Chapter => crate::i18n::msg!("add chapter"),
        NodeKind::Scene => crate::i18n::msg!("add scene"),
    }
}
/// Adds something after the selected node. Returns it and the scene to write in, if it has
/// one: a new book starts with a chapter, a new chapter with a scene.
pub fn add(book: &mut Book, selected: Option<NodeId>, kind: NodeKind) -> Option<(NodeId, NodeId)> {
    if kind != NodeKind::Volume {
        let (parent, index) = place_after(book, &rows(book), selected, kind);
        return add_at(book, parent, index, kind);
    }
    let after = selected.filter(|id| book.is_live(*id)).map(|id| book.volume_of(id));
    let after = after.and_then(|v| book.volumes().iter().position(|b| *b == v));
    let id = book.add_volume(after.map_or(usize::MAX, |i| i + 1), "");
    let (_, scene) = add_at(book, id, 0, NodeKind::Chapter)?;
    Some((id, scene))
}
/// Adds a part, chapter or scene at a place.
pub fn add_at(book: &mut Book, parent: NodeId, index: usize, kind: NodeKind) -> Option<(NodeId, NodeId)> {
    let id = book.add_node(parent, index, kind, "").ok()?;
    let scene = match kind {
        NodeKind::Chapter => book.add_node(id, 0, NodeKind::Scene, "").ok()?,
        _ => id,
    };
    Some((id, scene))
}
/// Moves a node, or a whole book if there is no parent; `index` counted before the move.
pub fn move_to(book: &mut Book, id: NodeId, parent: Option<NodeId>, index: usize) -> Result<(), MoveError> {
    match (parent, book.get_volume(id).is_some()) {
        (Some(parent), _) => book.move_node(id, parent, index),
        (None, true) => {
            book.move_volume(id, index);
            Ok(())
        }
        (None, false) => Err(MoveError::WrongLevel),
    }
}

/// A place where something dragged can go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
    /// None on the shelf, where whole books go.
    pub parent: Option<NodeId>,
    pub index: usize,
    /// Row above which the line is drawn, or the row it goes into.
    pub row: usize,
    pub depth: usize,
    pub into: bool,
    /// It is there already.
    pub stays: bool,
}

/// The best place for the dragged branch. `rows` are the ones on screen, `y` the pointer in
/// rows from the top, `depth` the level it points at. The place is always right beside a row
/// on screen, so that hidden rows never come between them.
pub fn drop_at(rows: &[Row], dragged: NodeId, y: f32, depth: f32) -> Option<Drop> {
    let start = find(rows, dragged)?;
    let end = branch(rows, start).end;
    let own = rows[start];
    let top = rows.iter().find(|r| r.up.is_none())?;
    // At the top there are either books or what is in the only one.
    let shelf = (own.kind == NodeKind::Volume) == (top.kind == NodeKind::Volume);
    let fits = |parent: Option<usize>| {
        parent.map_or(shelf, |p| rows[p].kind < own.kind && !(start..end).contains(&p))
    };
    let y = y.clamp(0.0, rows.len() as f32);
    let over = y as usize;
    if let Some(r) = rows.get(over).filter(|r| r.kind != NodeKind::Scene)
        && (0.3..0.7).contains(&y.fract())
        && fits(Some(over))
    {
        let depth = r.depth + 1;
        let parent = Some(r.id);
        return Some(Drop { parent, index: usize::MAX, row: over, depth, into: true, stays: false });
    }

    // The gap above row `gap`, with the dragged rows taken out.
    let options = |gap: usize| {
        let (above, below) = if (start..=end).contains(&gap) {
            (start.checked_sub(1), end)
        } else {
            (gap.checked_sub(1), gap)
        };
        let below = rows.get(below);
        let mut out = vec![];
        let mut add = |up: Option<usize>, index: usize, depth: usize| {
            if fits(up) {
                let parent = up.map_or(top.parent, |u| Some(rows[u].id));
                let stays = (start..=end).contains(&gap) && parent == own.parent;
                out.push(Drop { parent, index, row: gap, depth, into: false, stays });
            }
        };
        let Some(above) = above else {
            add(None, below.map_or(0, |r| r.index), 0);
            return out;
        };
        let a = rows[above];
        if let Some(first) = below.filter(|b| b.up == Some(above)) {
            add(Some(above), first.index, a.depth + 1);
            return out;
        }
        if a.kind != NodeKind::Scene && !a.folded {
            add(Some(above), 0, a.depth + 1);
        }
        let mut at = Some(above);
        while let Some(i) = at {
            add(rows[i].up, rows[i].index + 1, rows[i].depth);
            at = rows[i].up.filter(|_| below.is_none_or(|b| b.up != rows[i].up));
        }
        out
    };
    // The nearest gap that takes it: a chapter dragged over scenes goes beside their chapter.
    let near = y.round() as usize;
    let gaps = (0..=rows.len()).flat_map(|d| [near.checked_sub(d), Some(near + d)]).flatten();
    let gaps = gaps.filter(|g| *g <= rows.len() && !(start + 1..end).contains(g));
    let found = gaps.map(options).find(|o| !o.is_empty())?;
    let far = |d: &Drop| (d.depth as f32 - depth).abs();
    found.into_iter().min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// The index for a scene dropped before card `slot` of a chapter that shows `cards`.
/// `None` if it is there already.
pub fn slot_index(rows: &[Row], cards: &[usize], slot: usize, dragged: NodeId) -> Option<usize> {
    let own = cards.iter().position(|c| rows[*c].id == dragged);
    if own.is_some_and(|o| slot == o || slot == o + 1) {
        return None;
    }
    let before = slot.checked_sub(1).and_then(|s| cards.get(s));
    Some(before.map_or_else(|| cards.first().map_or(0, |c| rows[*c].index), |c| rows[*c].index + 1))
}

/// Copies a branch with its texts, right after the original. Comments are copied, too, so
/// that resolving one leaves the other alone. Whole books are not copied.
pub fn duplicate(book: &mut Book, id: NodeId) -> Option<NodeId> {
    let parent = book.parent(id)?;
    let index = book.children(parent).iter().position(|n| *n == id)?;
    copy(book, id, parent, index + 1)
}
fn copy(book: &mut Book, id: NodeId, parent: NodeId, index: usize) -> Option<NodeId> {
    let old = book.get(id)?.clone();
    let new = book.add_node(parent, index, old.kind, "").ok()?;
    let mut node = (*old).clone();
    node.children.clear();
    own_comments(book, &mut node.text);
    own_comments(book, &mut node.notes);
    *book.node_mut(new) = node;
    for c in &old.children {
        copy(book, *c, new, usize::MAX);
    }
    Some(new)
}
fn own_comments(book: &mut Book, text: &mut Text) {
    let ids = text.paras().iter().flat_map(|p| &p.marks).filter_map(|m| m.format.comment);
    let mut new: BTreeMap<CommentId, CommentId> = ids.map(|id| (id, id)).collect();
    for (old, new) in &mut new {
        if let Some(c) = book.comments.get(old).cloned() {
            *new = book.new_id();
            book.comments.insert(*new, c);
        }
    }
    if !new.is_empty() {
        text.format(text.start()..text.end(), |f| {
            f.comment = f.comment.map(|c| new.get(&c).copied().unwrap_or(c));
        });
    }
}

#[cfg(test)]
mod tests;
