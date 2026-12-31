//! The manuscript as a flat list of rows, and the rules for adding, moving and copying.

use loom_core::{Book, CommentId, NodeId, NodeKind, Text};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub id: NodeId,
    pub kind: NodeKind,
    pub depth: usize,
    /// The row of the parent in the same list.
    pub up: Option<usize>,
    /// Position among its siblings.
    pub index: usize,
    /// Number of the part or chapter as the reader sees it; none if it is left out.
    pub number: Option<usize>,
    pub children: usize,
}

/// All parts, chapters and scenes in reading order.
pub fn rows(book: &Book) -> Vec<Row> {
    let mut out: Vec<Row> = vec![];
    let mut path: Vec<usize> = vec![];
    let mut next = vec![0];
    let (mut parts, mut chapters) = (0, 0);
    let mut hidden: Option<usize> = None;
    for (depth, id) in book.walk() {
        let n = book.node(id);
        path.truncate(depth);
        next.resize(depth + 1, 0);
        if hidden.is_some_and(|d| depth <= d) {
            hidden = None;
        }
        if hidden.is_none() && n.exclude {
            hidden = Some(depth);
        }
        let count = |n: &mut usize| {
            hidden.is_none().then(|| {
                *n += 1;
                *n
            })
        };
        let number = match n.kind {
            NodeKind::Part => count(&mut parts),
            NodeKind::Chapter if book.is_numbered(id) => count(&mut chapters),
            NodeKind::Chapter => None,
            NodeKind::Scene => None,
        };
        let (up, index) = (path.last().copied(), next[depth]);
        next[depth] += 1;
        path.push(out.len());
        out.push(Row { id, kind: n.kind, depth, up, index, number, children: n.children.len() });
    }
    out
}

pub fn find(rows: &[Row], id: NodeId) -> Option<usize> {
    rows.iter().position(|r| r.id == id)
}
/// The rows of a branch, itself included.
pub fn branch(rows: &[Row], at: usize) -> Range<usize> {
    let depth = rows[at].depth;
    let len = rows[at + 1..].iter().take_while(|r| r.depth > depth).count();
    at..at + 1 + len
}
/// The chapter around a scene.
pub fn chapter(rows: &[Row], at: usize) -> Option<usize> {
    let mut up = Some(at);
    while let Some(i) = up {
        if rows[i].kind == NodeKind::Chapter {
            return Some(i);
        }
        up = rows[i].up;
    }
    None
}
pub fn scenes(rows: &[Row], range: Range<usize>) -> Vec<NodeId> {
    rows[range].iter().filter(|r| r.kind == NodeKind::Scene).map(|r| r.id).collect()
}

/// The rows on screen: without the inside of closed branches or, while searching, only the
/// matches and what they are in.
pub fn visible(rows: &[Row], closed: &BTreeSet<NodeId>, matches: Option<&[bool]>) -> Vec<Row> {
    let mut place: Vec<Option<usize>> = vec![None; rows.len()];
    let mut out: Vec<Row> = vec![];
    for (i, r) in rows.iter().enumerate() {
        let shown = match matches {
            Some(m) => m[branch(rows, i)].contains(&true),
            None => r.up.is_none_or(|u| place[u].is_some() && !closed.contains(&rows[u].id)),
        };
        if shown {
            place[i] = Some(out.len());
            out.push(Row { up: r.up.and_then(|u| place[u]), ..*r });
        }
    }
    out
}

/// Where a new part, chapter or scene goes: inside the selected one if it fits there,
/// otherwise right after it.
pub fn place_after(rows: &[Row], selected: Option<NodeId>, kind: NodeKind) -> (Option<NodeId>, usize) {
    let last_chapter = |range: Range<usize>| rows[range].iter().rev().find(|r| r.kind == NodeKind::Chapter);
    let Some(mut at) = selected.and_then(|id| find(rows, id)) else {
        let home = (kind == NodeKind::Scene).then(|| last_chapter(0..rows.len())).flatten();
        return (home.map(|r| r.id), usize::MAX);
    };
    if rows[at].kind < kind {
        let inner = (kind == NodeKind::Scene).then(|| last_chapter(branch(rows, at))).flatten();
        return (Some(inner.map_or(rows[at].id, |r| r.id)), usize::MAX);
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
}

/// The best place for the dragged branch. `rows` are the ones on screen (closed branches left
/// out), `y` the pointer in rows from the top, `depth` the level it points at.
pub fn drop_at(rows: &[Row], dragged: NodeId, y: f32, depth: f32) -> Option<Drop> {
    let own = branch(rows, find(rows, dragged)?);
    let kind = rows[own.start].kind;
    let fits = |parent: Option<usize>| match parent {
        Some(p) => rows[p].kind < kind && !own.contains(&p),
        None => true,
    };
    let over = y.max(0.0) as usize;
    if let Some(r) = rows.get(over)
        && (0.3..0.7).contains(&(y - over as f32))
        && r.kind != NodeKind::Scene
        && fits(Some(over))
    {
        return Some(Drop {
            parent: Some(r.id),
            index: usize::MAX,
            row: over,
            depth: r.depth + 1,
            into: true,
        });
    }

    let open = |i: usize| rows.get(i + 1).is_some_and(|r| r.up == Some(i));
    let options = |gap: usize| {
        let mut out: Vec<Drop> = vec![];
        let mut add = |parent: Option<usize>, index, depth| {
            if fits(parent) {
                out.push(Drop { parent: parent.map(|p| rows[p].id), index, row: gap, depth, into: false });
            }
        };
        let Some(above) = gap.checked_sub(1) else {
            add(None, 0, 0);
            return out;
        };
        let r = rows[above];
        if open(above) || r.children == 0 {
            add(Some(above), 0, r.depth + 1);
        }
        let mut at = (!open(above)).then_some(above);
        while let Some(i) = at {
            let r = rows[i];
            add(r.up, r.index + 1, r.depth);
            at = r.up.filter(|u| rows[*u].children == r.index + 1);
        }
        out
    };
    // The nearest line that takes it: a chapter dragged over scenes goes beside their chapter.
    let near = (y.round().max(0.0) as usize).min(rows.len());
    let gaps = (0..=rows.len()).flat_map(|d| [near.checked_sub(d), Some(near + d)]).flatten();
    let found = gaps.filter(|g| *g <= rows.len()).map(options).find(|o| !o.is_empty())?;
    found.into_iter().min_by(|a, b| {
        let far = |d: &Drop| (d.depth as f32 - depth).abs();
        far(a).total_cmp(&far(b))
    })
}

/// Copies a branch with its texts, right after the original. Comments are copied, too, so
/// that resolving one leaves the other alone.
pub fn duplicate(book: &mut Book, id: NodeId, parent: Option<NodeId>, index: usize) -> Option<NodeId> {
    let old = book.get(id)?.clone();
    let new = book.add_node(parent, index, old.kind, "").ok()?;
    let mut node = (*old).clone();
    node.children.clear();
    own_comments(book, &mut node.text);
    own_comments(book, &mut node.notes);
    *book.node_mut(new) = node;
    for c in &old.children {
        duplicate(book, *c, Some(new), usize::MAX);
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

    /// Part [ Chapter A [a0 a1], Chapter B [b0] ], Chapter C [c0]
    fn sample() -> (Book, Vec<NodeId>) {
        let mut b = Book::default();
        let mut add = |parent, kind, title: &str| b.add_node(parent, usize::MAX, kind, title).unwrap();
        let part = add(None, NodeKind::Part, "P");
        let a = add(Some(part), NodeKind::Chapter, "A");
        let a0 = add(Some(a), NodeKind::Scene, "a0");
        let a1 = add(Some(a), NodeKind::Scene, "a1");
        let bb = add(Some(part), NodeKind::Chapter, "B");
        let b0 = add(Some(bb), NodeKind::Scene, "b0");
        let c = add(None, NodeKind::Chapter, "C");
        let c0 = add(Some(c), NodeKind::Scene, "c0");
        (b, vec![part, a, a0, a1, bb, b0, c, c0])
    }

    #[test]
    fn numbers_leave_out_what_the_reader_does_not_get() {
        let (mut b, ids) = sample();
        let numbers = |b: &Book| rows(b).iter().map(|r| r.number).collect::<Vec<_>>();
        assert_eq!(numbers(&b), [Some(1), Some(1), None, None, Some(2), None, Some(3), None]);
        b.node_mut(ids[1]).exclude = true;
        assert_eq!(numbers(&b)[4], Some(1));
        b.node_mut(ids[0]).exclude = true;
        assert_eq!(numbers(&b), [None, None, None, None, None, None, Some(1), None]);
        assert!(rows(&Book::default()).is_empty());
    }

    #[test]
    fn new_things_go_after_the_selected_one() {
        let (b, ids) = sample();
        let r = rows(&b);
        let at = |id: usize, kind| place_after(&r, Some(ids[id]), kind);
        use NodeKind::*;
        assert_eq!(at(2, Scene), (Some(ids[1]), 1));
        assert_eq!(at(2, Chapter), (Some(ids[0]), 1));
        assert_eq!(at(2, Part), (None, 1));
        assert_eq!(at(1, Scene), (Some(ids[1]), usize::MAX));
        assert_eq!(at(0, Scene), (Some(ids[4]), usize::MAX));
        assert_eq!(at(0, Chapter), (Some(ids[0]), usize::MAX));
        assert_eq!(at(7, Chapter), (None, 2));
        assert_eq!(place_after(&r, None, Scene), (Some(ids[6]), usize::MAX));
        assert_eq!(place_after(&[], None, Scene), (None, usize::MAX));
    }

    #[test]
    fn every_offered_place_is_accepted_by_the_book() {
        let (b, ids) = sample();
        let r = rows(&b);
        for id in &ids {
            for step in 0..90 {
                for depth in 0..4 {
                    let d = drop_at(&r, *id, step as f32 / 10.0, depth as f32).unwrap();
                    let mut b = b.clone();
                    b.move_node(*id, d.parent, d.index).unwrap();
                    b.check();
                }
            }
        }
    }

    #[test]
    fn the_pointer_decides_place_and_level() {
        let (b, ids) = sample();
        let r = rows(&b);
        let at = |id: usize, y, depth| drop_at(&r, ids[id], y, depth).map(|d| (d.parent, d.index)).unwrap();
        assert_eq!(at(7, 3.0, 2.0), (Some(ids[1]), 1), "between a0 and a1");
        assert_eq!(at(7, 4.0, 2.0), (Some(ids[1]), 2), "end of A");
        assert_eq!(at(7, 4.0, 1.0), (Some(ids[0]), 1), "in the part, after A");
        assert_eq!(at(7, 4.5, 0.0), (Some(ids[4]), usize::MAX), "on B");
        assert_eq!(at(6, 2.4, 2.0), (Some(ids[0]), 0), "a chapter goes beside a chapter");
        assert_eq!(at(6, 2.9, 2.0), (Some(ids[0]), 1));
        assert_eq!(at(0, 7.6, 0.0), (None, 2), "a part goes to the top level");
        assert_eq!(at(7, 99.0, 0.0), (None, 2));
    }

    #[test]
    fn closed_branches_and_searches_leave_rows_out() {
        let (b, ids) = sample();
        let r = rows(&b);
        let shown = |v: Vec<Row>| v.iter().map(|r| r.id).collect::<Vec<_>>();
        let closed = [ids[1]].into();
        let v = visible(&r, &closed, None);
        assert_eq!(shown(v.clone()), [ids[0], ids[1], ids[4], ids[5], ids[6], ids[7]]);
        // Below the closed chapter A: after it in the part, not inside.
        let d = drop_at(&v, ids[7], 2.0, 9.0).unwrap();
        assert_eq!((d.parent, d.index), (Some(ids[0]), 1));
        let hits: Vec<bool> = r.iter().map(|r| r.id == ids[3]).collect();
        assert_eq!(shown(visible(&r, &closed, Some(&hits))), [ids[0], ids[1], ids[3]]);
    }

    #[test]
    fn a_copy_has_its_own_comments() {
        let (mut b, ids) = sample();
        let note: CommentId = b.new_id();
        b.comments.insert(note, Comment { text: "Işık?".into(), ..Comment::default() });
        let t = &mut b.node_mut(ids[2]).text;
        *t = "Gece çöktü".into();
        t.format(t.start()..t.end(), |f| f.comment = Some(note));
        let copy = duplicate(&mut b, ids[1], Some(ids[0]), 1).unwrap();
        b.check();
        assert_eq!(b.scenes().len(), 6);
        let text = &b.node(b.children(Some(copy))[0]).text;
        let new = text.para(0).marks[0].format.comment.unwrap();
        assert_ne!(new, note);
        assert_eq!(b.comments[&new], b.comments[&note]);
    }
}
