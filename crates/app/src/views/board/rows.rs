//! The manuscript as a flat list of rows, and the rules for adding, moving and copying.

use crate::i18n::tr;
use loom_core::{Book, CommentId, Node, NodeId, NodeKind, Text};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub id: NodeId,
    pub kind: NodeKind,
    pub depth: usize,
    /// The row of the parent in the same list.
    pub up: Option<usize>,
    /// Position among all its siblings, also those that are not in the list.
    pub index: usize,
    /// Number of the part or chapter as the reader sees it.
    pub number: Option<usize>,
    /// Closed, with its inside left out.
    pub folded: bool,
}

/// All parts, chapters and scenes in reading order.
pub fn all(book: &Book) -> Vec<Row> {
    let mut out: Vec<Row> = vec![];
    let mut path: Vec<usize> = vec![];
    let mut next = vec![0];
    let (mut parts, mut chapters) = (0, 0);
    let mut excluded: Option<usize> = None;
    for (depth, id) in book.walk() {
        let n = book.node(id);
        path.truncate(depth);
        next.resize(depth + 1, 0);
        excluded = excluded.filter(|d| depth > *d).or(n.exclude.then_some(depth));
        let counter = match n.kind {
            NodeKind::Part => Some(&mut parts),
            NodeKind::Chapter if book.is_numbered(id) => Some(&mut chapters),
            _ => None,
        };
        let number = counter.filter(|_| excluded.is_none()).map(|c| {
            *c += 1;
            *c
        });
        let (up, index) = (path.last().copied(), next[depth]);
        next[depth] += 1;
        path.push(out.len());
        out.push(Row { id, kind: n.kind, depth, up, index, number, folded: false });
    }
    out
}

pub fn find(rows: &[Row], id: NodeId) -> Option<usize> {
    rows.iter().position(|r| r.id == id)
}
/// The row after the last one inside `at`.
pub fn end(rows: &[Row], at: usize) -> usize {
    let depth = rows[at].depth;
    at + 1 + rows[at + 1..].iter().take_while(|r| r.depth > depth).count()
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
/// Only the scenes that pass, with the parts and chapters they are in.
pub fn matching(rows: &[Row], passes: impl Fn(NodeId) -> bool) -> Vec<Row> {
    let mut wanted: Vec<bool> = rows.iter().map(|r| r.kind == NodeKind::Scene && passes(r.id)).collect();
    for i in (0..rows.len()).rev() {
        if let Some(up) = rows[i].up.filter(|_| wanted[i]) {
            wanted[up] = true;
        }
    }
    keep(rows, &wanted)
}
/// Only parts and chapters.
pub fn without_scenes(rows: &[Row]) -> Vec<Row> {
    keep(rows, &rows.iter().map(|r| r.kind != NodeKind::Scene).collect::<Vec<_>>())
}
/// Without the inside of closed parts and chapters.
pub fn unfolded(rows: &[Row], closed: &BTreeSet<NodeId>) -> Vec<Row> {
    let mut wanted = vec![false; rows.len()];
    for (i, r) in rows.iter().enumerate() {
        wanted[i] = r.up.is_none_or(|u| wanted[u] && !closed.contains(&rows[u].id));
    }
    let mut out = keep(rows, &wanted);
    out.iter_mut().for_each(|r| r.folded = closed.contains(&r.id));
    out
}

/// The title, or what stands for it: "Chapter 3", "Untitled scene".
pub fn name(n: &Node, number: Option<usize>) -> String {
    if n.title.is_empty() { stand_in(n.kind, number) } else { n.title.clone() }
}
pub fn stand_in(kind: NodeKind, number: Option<usize>) -> String {
    match (kind, number) {
        (NodeKind::Scene, _) => tr("Untitled scene").into(),
        (NodeKind::Chapter, Some(n)) => format!("{} {n}", tr("Chapter")),
        (NodeKind::Chapter, None) => tr("Untitled chapter").into(),
        (NodeKind::Part, Some(n)) => format!("{} {n}", tr("Part")),
        (NodeKind::Part, None) => tr("Untitled part").into(),
    }
}

/// Where a new part, chapter or scene goes: at the end of the selected one if it fits
/// there, otherwise right after it.
pub fn place_after(rows: &[Row], selected: Option<NodeId>, kind: NodeKind) -> (Option<NodeId>, usize) {
    let last_chapter = |rows: &[Row]| rows.iter().rev().find(|r| r.kind == NodeKind::Chapter).map(|r| r.id);
    let Some(mut at) = selected.and_then(|id| find(rows, id)) else {
        let home = match kind {
            NodeKind::Part => None,
            NodeKind::Chapter => rows.iter().rfind(|r| r.up.is_none() && r.kind != NodeKind::Scene),
            NodeKind::Scene => rows.iter().rfind(|r| r.kind == NodeKind::Chapter),
        };
        return (home.filter(|r| r.kind < kind).map(|r| r.id), usize::MAX);
    };
    if rows[at].kind < kind {
        let inner = (kind == NodeKind::Scene).then(|| last_chapter(&rows[at..end(rows, at)])).flatten();
        return (Some(inner.unwrap_or(rows[at].id)), usize::MAX);
    }
    loop {
        match rows[at].up {
            Some(up) if rows[up].kind >= kind => at = up,
            up => return (up.map(|u| rows[u].id), rows[at].index + 1),
        }
    }
}

/// A place where something dragged can go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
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
    let end = end(rows, start);
    let own = rows[start];
    let own_parent = own.up.map(|u| rows[u].id);
    let fits =
        |parent: Option<usize>| parent.is_none_or(|p| rows[p].kind < own.kind && !(start..end).contains(&p));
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
                let parent = up.map(|u| rows[u].id);
                let stays = (start..=end).contains(&gap) && parent == own_parent;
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

/// Copies a scene right after the original. Its comments are copied, too, so that resolving
/// one leaves the other alone.
pub fn duplicate(book: &mut Book, id: NodeId) -> Option<NodeId> {
    let mut node = (**book.get(id)?).clone();
    let parent = book.parent(id);
    let index = book.children(parent).iter().position(|n| *n == id)?;
    let new = book.add_node(parent, index + 1, node.kind, "").ok()?;
    node.children.clear();
    own_comments(book, &mut node.text);
    own_comments(book, &mut node.notes);
    *book.node_mut(new) = node;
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
        let mut add = |parent, kind, title: &str| b.add_node(parent, usize::MAX, kind, title).unwrap();
        let part = add(None, NodeKind::Part, "P");
        let a = add(Some(part), NodeKind::Chapter, "A");
        let a0 = add(Some(a), NodeKind::Scene, "a0");
        let a1 = add(Some(a), NodeKind::Scene, "a1");
        let a2 = add(Some(a), NodeKind::Scene, "a2");
        let bb = add(Some(part), NodeKind::Chapter, "B");
        let b0 = add(Some(bb), NodeKind::Scene, "b0");
        let c = add(None, NodeKind::Chapter, "C");
        let c0 = add(Some(c), NodeKind::Scene, "c0");
        (b, vec![part, a, a0, a1, a2, bb, b0, c, c0])
    }
    fn ids(rows: &[Row]) -> Vec<NodeId> {
        rows.iter().map(|r| r.id).collect()
    }

    #[test]
    fn numbers_leave_out_what_the_reader_does_not_get() {
        let (mut b, ids) = sample();
        let chapters = |b: &Book| {
            all(b).iter().filter(|r| r.kind == NodeKind::Chapter).map(|r| r.number).collect::<Vec<_>>()
        };
        assert_eq!(chapters(&b), [Some(1), Some(2), Some(3)]);
        b.node_mut(ids[1]).exclude = true;
        assert_eq!(chapters(&b), [None, Some(1), Some(2)]);
        b.node_mut(ids[1]).exclude = false;
        b.node_mut(ids[1]).title = "Önsöz".into();
        assert_eq!(chapters(&b), [None, Some(1), Some(2)]);
        assert!(all(&Book::default()).is_empty());
    }

    #[test]
    fn filters_keep_the_chapters_around_and_folding_hides_the_inside() {
        let (b, id) = sample();
        let rows = all(&b);
        let some = matching(&rows, |s| s == id[3] || s == id[6]);
        assert_eq!(ids(&some), [id[0], id[1], id[3], id[5], id[6]]);
        assert_eq!((some[2].up, some[2].index), (Some(1), 1), "keeps its place in the book");
        assert_eq!(ids(&unfolded(&some, &[id[1]].into())), [id[0], id[1], id[5], id[6]]);
        assert_eq!(ids(&unfolded(&rows, &[id[0]].into())), [id[0], id[7], id[8]]);
        assert!(matching(&rows, |_| false).is_empty());
    }

    #[test]
    fn every_offered_place_is_accepted_by_the_book() {
        let (b, id) = sample();
        let rows = all(&b);
        let lists =
            [rows.clone(), unfolded(&rows, &[id[1]].into()), matching(&rows, |s| s == id[3] || s == id[8])];
        for list in &lists {
            for r in list {
                for step in 0..100 {
                    for depth in 0..4 {
                        let d = drop_at(list, r.id, step as f32 / 10.0, depth as f32).unwrap();
                        let mut b = b.clone();
                        b.move_node(r.id, d.parent, d.index).unwrap();
                        b.check();
                    }
                }
            }
        }
    }

    #[test]
    fn the_pointer_decides_place_and_level() {
        let (b, id) = sample();
        let rows = all(&b);
        let at = |i: usize, y, depth| {
            drop_at(&rows, id[i], y, depth).map(|d| (d.parent, d.index, d.stays)).unwrap()
        };
        assert_eq!(at(8, 3.0, 2.0), (Some(id[1]), 1, false), "between a0 and a1");
        assert_eq!(at(8, 5.0, 9.0), (Some(id[1]), 3, false), "end of A");
        assert_eq!(at(8, 5.0, 1.0), (Some(id[0]), 1, false), "in the part, after A");
        assert_eq!(at(8, 5.5, 0.0), (Some(id[5]), usize::MAX, false), "on B");
        assert_eq!(at(7, 2.4, 2.0), (Some(id[0]), 0, false), "a chapter goes beside a chapter");
        assert_eq!(at(0, 8.6, 0.0), (None, 2, false), "a part goes to the top level");
        assert!(at(3, 3.0, 2.0).2 && at(3, 4.0, 2.0).2, "its own place");
        assert!(at(1, 4.0, 1.0).2, "a chapter over its own scenes");
    }

    #[test]
    fn with_a_filter_things_land_beside_the_neighbours_on_screen() {
        let (b, id) = sample();
        // a1 is hidden.
        let rows = matching(&all(&b), |s| s != id[3]);
        let moved = |i: usize, y: f32| {
            let d = drop_at(&rows, id[i], y, 9.0).unwrap();
            let mut b = b.clone();
            if !d.stays {
                b.move_node(id[i], d.parent, d.index).unwrap();
            }
            b.children(Some(id[1])).to_vec()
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
        let rows = all(&b);
        let at = |i: usize, kind| place_after(&rows, Some(id[i]), kind);
        use NodeKind::*;
        assert_eq!(at(2, Scene), (Some(id[1]), 1));
        assert_eq!(at(2, Chapter), (Some(id[0]), 1));
        assert_eq!(at(2, Part), (None, 1));
        assert_eq!(at(1, Scene), (Some(id[1]), usize::MAX));
        assert_eq!(at(0, Scene), (Some(id[5]), usize::MAX));
        assert_eq!(at(0, Chapter), (Some(id[0]), usize::MAX));
        assert_eq!(place_after(&rows, None, Scene), (Some(id[7]), usize::MAX));
        assert_eq!(place_after(&rows, None, Chapter), (None, usize::MAX));
        assert_eq!(place_after(&rows[..7], None, Chapter), (Some(id[0]), usize::MAX), "the last part");
        assert_eq!(place_after(&[], None, Scene), (None, usize::MAX));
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
        assert_eq!(b.children(Some(ids[1]))[1], copy);
        let new = b.node(copy).text.para(0).marks[0].format.comment.unwrap();
        assert_ne!(new, note);
        assert_eq!(b.comments[&new], b.comments[&note]);
    }
}
