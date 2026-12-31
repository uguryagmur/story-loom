//! The manuscript as a flat list of rows, and the rules for naming, adding, moving and copying.
//!
//! Every screen that lists books, parts, chapters and scenes builds on this module, so that
//! numbers, names and places are the same everywhere. A project with one book has no row for
//! it: its parts and chapters are at the top.

use crate::i18n::tr;
use loom_core::{Book, CommentId, MoveError, NodeId, NodeKind, Text};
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

/// All books, parts, chapters and scenes in reading order. Every book counts from one.
pub fn rows(book: &Book) -> Vec<Row> {
    let only = (!book.is_series()).then(|| book.first());
    let mut out: Vec<Row> = vec![];
    let mut path: Vec<usize> = vec![];
    let mut next = vec![0];
    let (mut books, mut parts, mut chapters) = (0, 0, 0);
    let mut excluded: Option<usize> = None;
    for (depth, id) in book.outline() {
        let n = book.node(id);
        path.truncate(depth);
        next.resize(depth + 1, 0);
        excluded = excluded.filter(|d| depth > *d).or(n.exclude.then_some(depth));
        let counter = match n.kind {
            NodeKind::Volume => {
                (parts, chapters) = (0, 0);
                Some(&mut books)
            }
            NodeKind::Part => Some(&mut parts),
            NodeKind::Chapter if book.is_numbered(id) => Some(&mut chapters),
            _ => None,
        };
        let number = counter.filter(|_| excluded.is_none()).map(|c| {
            *c += 1;
            *c
        });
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

pub fn kind_name(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Volume => tr("Book"),
        NodeKind::Part => tr("Part"),
        NodeKind::Chapter => tr("Chapter"),
        NodeKind::Scene => tr("Scene"),
    }
}
/// What stands for a missing title: "Chapter 3", "Untitled scene".
pub fn stand_in(kind: NodeKind, number: Option<usize>) -> String {
    match (kind, number) {
        (NodeKind::Scene, _) => tr("Untitled scene").into(),
        (_, Some(n)) => format!("{} {n}", kind_name(kind)),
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
        NodeKind::Volume => "add book",
        NodeKind::Part => "add part",
        NodeKind::Chapter => "add chapter",
        NodeKind::Scene => "add scene",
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
mod tests {
    use super::*;
    use loom_core::Comment;

    /// Part [ Chapter A [a0 a1 a2], Chapter B [b0] ], Chapter C [c0]
    fn sample() -> (Book, Vec<NodeId>) {
        let mut b = Book::default();
        let first = b.first();
        let mut add = |parent, kind, title: &str| b.add_node(parent, usize::MAX, kind, title).unwrap();
        let part = add(first, NodeKind::Part, "P");
        let a = add(part, NodeKind::Chapter, "A");
        let a0 = add(a, NodeKind::Scene, "a0");
        let a1 = add(a, NodeKind::Scene, "a1");
        let a2 = add(a, NodeKind::Scene, "a2");
        let bb = add(part, NodeKind::Chapter, "B");
        let b0 = add(bb, NodeKind::Scene, "b0");
        let c = add(first, NodeKind::Chapter, "C");
        let c0 = add(c, NodeKind::Scene, "c0");
        (b, vec![part, a, a0, a1, a2, bb, b0, c, c0])
    }
    fn ids(rows: &[Row]) -> Vec<NodeId> {
        rows.iter().map(|r| r.id).collect()
    }

    #[test]
    fn numbers_leave_out_what_the_reader_does_not_get() {
        let (mut b, ids) = sample();
        let chapters = |b: &Book| {
            rows(b).iter().filter(|r| r.kind == NodeKind::Chapter).map(|r| r.number).collect::<Vec<_>>()
        };
        assert_eq!(chapters(&b), [Some(1), Some(2), Some(3)]);
        b.node_mut(ids[1]).exclude = true;
        assert_eq!(chapters(&b), [None, Some(1), Some(2)]);
        b.node_mut(ids[1]).exclude = false;
        b.node_mut(ids[1]).title = "Önsöz".into();
        assert_eq!(chapters(&b), [None, Some(1), Some(2)]);
        assert!(rows(&Book::default()).is_empty());
    }

    #[test]
    fn untitled_things_have_a_name() {
        let mut b = Book::new("", "", loom_core::Language::Turkish);
        let (chapter, scene) = (b.children(b.first())[0], b.scenes()[0]);
        let part = b.add_node(b.first(), 1, NodeKind::Part, "Kış").unwrap();
        let hidden = b.add_node(part, 0, NodeKind::Chapter, " ").unwrap();
        b.node_mut(hidden).exclude = true;
        let last = b.add_node(part, 1, NodeKind::Chapter, "").unwrap();
        let t = titles(&b);
        let of = |id| (t[&id].name.as_str(), t[&id].up.as_str());
        assert_eq!(of(chapter), ("Chapter 1", ""));
        assert_eq!(of(scene), ("Untitled scene", "Chapter 1"));
        assert_eq!(of(hidden), ("Untitled chapter", "Kış"));
        assert_eq!(of(last), ("Chapter 2", "Kış"));
    }

    #[test]
    fn filters_keep_the_chapters_around_and_folding_hides_the_inside() {
        let (b, id) = sample();
        let rows = rows(&b);
        let some = matching(&rows, |r| r.id == id[3] || r.id == id[6]);
        assert_eq!(ids(&some), [id[0], id[1], id[3], id[5], id[6]]);
        assert_eq!((some[2].up, some[2].index), (Some(1), 1), "keeps its place in the book");
        assert_eq!(ids(&unfolded(&some, &[id[1]].into())), [id[0], id[1], id[5], id[6]]);
        assert_eq!(ids(&unfolded(&rows, &[id[0]].into())), [id[0], id[7], id[8]]);
        assert!(matching(&rows, |_| false).is_empty());
    }

    #[test]
    fn every_offered_place_is_accepted_by_the_book() {
        let (b, id) = sample();
        let rows = rows(&b);
        let lists = [
            rows.clone(),
            unfolded(&rows, &[id[1]].into()),
            matching(&rows, |r| r.id == id[3] || r.id == id[8]),
        ];
        for list in &lists {
            for r in list {
                for step in 0..100 {
                    for depth in 0..4 {
                        let d = drop_at(list, r.id, step as f32 / 10.0, depth as f32).unwrap();
                        let mut b = b.clone();
                        move_to(&mut b, r.id, d.parent, d.index).unwrap();
                        b.check();
                    }
                }
            }
        }
    }

    #[test]
    fn the_pointer_decides_place_and_level() {
        let (b, id) = sample();
        let rows = rows(&b);
        let at = |i: usize, y, depth| {
            drop_at(&rows, id[i], y, depth).map(|d| (d.parent, d.index, d.stays)).unwrap()
        };
        assert_eq!(at(8, 3.0, 2.0), (Some(id[1]), 1, false), "between a0 and a1");
        assert_eq!(at(8, 5.0, 9.0), (Some(id[1]), 3, false), "end of A");
        assert_eq!(at(8, 5.0, 1.0), (Some(id[0]), 1, false), "in the part, after A");
        assert_eq!(at(8, 5.5, 0.0), (Some(id[5]), usize::MAX, false), "on B");
        assert_eq!(at(7, 2.4, 2.0), (Some(id[0]), 0, false), "a chapter goes beside a chapter");
        assert_eq!(at(0, 8.6, 0.0), (Some(b.first()), 2, false), "a part goes to the top level");
        assert!(at(3, 3.0, 2.0).2 && at(3, 4.0, 2.0).2, "its own place");
        assert!(at(1, 4.0, 1.0).2, "a chapter over its own scenes");
    }

    #[test]
    fn with_a_filter_things_land_beside_the_neighbours_on_screen() {
        let (b, id) = sample();
        // a1 is hidden.
        let rows = matching(&rows(&b), |r| r.kind == NodeKind::Scene && r.id != id[3]);
        let moved = |i: usize, y: f32| {
            let d = drop_at(&rows, id[i], y, 9.0).unwrap();
            let mut b = b.clone();
            if !d.stays {
                move_to(&mut b, id[i], d.parent, d.index).unwrap();
            }
            b.children(id[1]).to_vec()
        };
        assert_eq!(moved(8, 3.0), [id[2], id[8], id[3], id[4]], "right after a0");
        assert_eq!(moved(4, 3.0), [id[2], id[3], id[4]], "stays, although a1 is between");
        assert_eq!(moved(4, 2.0), [id[4], id[2], id[3]]);

        let cards = [2, 3];
        assert_eq!(slot_index(&rows, &cards, 1, id[8]), Some(1));
        assert_eq!(slot_index(&rows, &cards, 2, id[8]), Some(3));
        assert_eq!(slot_index(&rows, &cards, 1, id[4]), None);
        assert_eq!(slot_index(&rows, &cards, 0, id[4]), Some(0));
        assert_eq!(slot_index(&rows, &[], 0, id[4]), Some(0));
    }

    #[test]
    fn new_things_go_after_the_selected_one() {
        let (b, id) = sample();
        let (rows, top) = (rows(&b), b.first());
        let at = |i: usize, kind| place_after(&b, &rows, Some(id[i]), kind);
        use NodeKind::*;
        assert_eq!(at(2, Scene), (id[1], 1));
        assert_eq!(at(2, Chapter), (id[0], 1));
        assert_eq!(at(2, Part), (top, 1));
        assert_eq!(at(1, Scene), (id[1], usize::MAX));
        assert_eq!(at(0, Scene), (id[5], usize::MAX));
        assert_eq!(at(0, Chapter), (id[0], usize::MAX));
        assert_eq!(at(8, Chapter), (top, 2));
        assert_eq!(place_after(&b, &rows, None, Scene), (id[7], usize::MAX));
        assert_eq!(place_after(&b, &rows, None, Chapter), (top, usize::MAX));
        assert_eq!(place_after(&b, &rows[..7], None, Chapter), (id[0], usize::MAX), "the last part");
        assert_eq!(place_after(&b, &[], None, Scene), (top, usize::MAX));
    }

    /// The sample as the first book, then `Two` [ Chapter D [d0] ].
    fn series() -> (Book, Vec<NodeId>, [NodeId; 3]) {
        let (mut b, id) = sample();
        let two = b.add_volume(1, "Two");
        let d = b.add_node(two, 0, NodeKind::Chapter, "").unwrap();
        let d0 = b.add_node(d, 0, NodeKind::Scene, "d0").unwrap();
        (b, id, [two, d, d0])
    }

    #[test]
    fn every_book_of_a_series_has_a_row_and_counts_from_one() {
        let (b, id, [two, d, d0]) = series();
        let rows = rows(&b);
        let one = b.first();
        assert_eq!((rows[0].id, rows[0].depth, rows[0].parent, rows[0].number), (one, 0, None, Some(1)));
        assert_eq!((rows[1].id, rows[1].depth, rows[1].parent), (id[0], 1, Some(one)));
        let at = find(&rows, two).unwrap();
        assert_eq!((rows[at].index, rows[at].number), (1, Some(2)));
        assert_eq!(rows[at + 1].number, Some(1), "the first chapter of the second book");
        assert_eq!(around(&rows, at + 2, NodeKind::Volume), Some(at));
        assert_eq!(scenes(&rows, branch(&rows, at)), [d0]);
        let titles = titles(&b);
        assert_eq!(titles[&one].name, "Book 1");
        assert_eq!(titles[&d], Titled { name: "Chapter 1".into(), up: "Two".into() });
        assert_eq!(titles[&d0].up, "Chapter 1");
        assert_eq!((&places(&b)[&d0][..], &places(&sample().0)[&id[2]][..]), ("Two · Chapter 1", "A"));
    }

    #[test]
    fn in_a_series_new_things_stay_in_the_book_of_the_selection() {
        let (mut b, id, [two, d, d0]) = series();
        let r = rows(&b);
        use NodeKind::*;
        let at = |id, kind| place_after(&b, &r, id, kind);
        assert_eq!(at(Some(two), Scene), (d, usize::MAX));
        assert_eq!(at(Some(two), Chapter), (two, usize::MAX));
        assert_eq!(at(Some(id[7]), Part), (b.first(), 2));
        assert_eq!(at(Some(d0), Part), (two, 1));
        assert_eq!(at(None, Chapter), (two, usize::MAX));
        assert_eq!(at(None, Scene), (d, usize::MAX));

        let (between, scene) = add(&mut b, Some(id[2]), Volume).unwrap();
        b.check();
        assert_eq!(b.volumes(), [b.first(), between, two], "after the book of the selected scene");
        assert_eq!(b.scenes_in(between), [scene]);
        let (last, _) = add(&mut b, None, Volume).unwrap();
        assert_eq!(b.volumes()[3], last);
        let (chapter, scene) = add(&mut b, Some(between), Chapter).unwrap();
        assert_eq!((b.volume_of(chapter), b.children(chapter)), (between, &[scene][..]));
    }

    #[test]
    fn books_are_dragged_on_the_shelf_and_chapters_into_books() {
        let (b, id, [two, d, _]) = series();
        let rows = rows(&b);
        for r in &rows {
            for step in 0..140 {
                for depth in 0..5 {
                    let place = drop_at(&rows, r.id, step as f32 / 10.0, depth as f32).unwrap();
                    assert_eq!(place.parent.is_none(), r.kind == NodeKind::Volume);
                    let mut b = b.clone();
                    move_to(&mut b, r.id, place.parent, place.index).unwrap();
                    b.check();
                }
            }
        }
        let first = drop_at(&rows, two, 0.0, 0.0).unwrap();
        assert_eq!((first.parent, first.index, first.stays), (None, 0, false));
        let end = drop_at(&rows, id[7], 99.0, 0.0).unwrap();
        assert_eq!((end.parent, end.index), (Some(two), 1));
        let mut moved = b.clone();
        assert_eq!(move_to(&mut moved, d, None, 0), Err(MoveError::WrongLevel));
        assert!(moved == b);
    }

    #[test]
    fn a_book_is_not_copied_but_a_chapter_is_with_its_scenes() {
        let (mut b, id, [two, ..]) = series();
        assert_eq!(duplicate(&mut b, two), None);
        let copy = duplicate(&mut b, id[1]).unwrap();
        b.check();
        assert_eq!((b.children(id[0])[1], b.children(copy).len()), (copy, 3));
    }

    #[test]
    fn closed_branches_leave_rows_out_and_things_drop_beside_them() {
        let (b, id) = sample();
        let shown = unfolded(&rows(&b), &[id[1]].into());
        // Below the closed chapter A: after it in the part, not inside.
        let d = drop_at(&shown, id[8], 2.0, 9.0).unwrap();
        assert_eq!((d.parent, d.index), (Some(id[0]), 1));
    }

    #[test]
    fn a_copy_has_its_own_comments() {
        let (mut b, ids) = sample();
        let note: CommentId = b.new_id();
        b.comments.insert(note, Comment { text: "Işık?".into(), ..Comment::default() });
        let t = &mut b.node_mut(ids[2]).text;
        *t = "Gece çöktü".into();
        t.format(t.start()..t.end(), |f| f.comment = Some(note));
        let copy = duplicate(&mut b, ids[2]).unwrap();
        b.check();
        assert_eq!(b.children(ids[1])[1], copy);
        let new = b.node(copy).text.para(0).marks[0].format.comment.unwrap();
        assert_ne!(new, note);
        assert_eq!(b.comments[&new], b.comments[&note]);
    }
}
