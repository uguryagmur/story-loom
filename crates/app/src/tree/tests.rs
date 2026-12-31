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
    let lists =
        [rows.clone(), unfolded(&rows, &[id[1]].into()), matching(&rows, |r| r.id == id[3] || r.id == id[8])];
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
    let at =
        |i: usize, y, depth| drop_at(&rows, id[i], y, depth).map(|d| (d.parent, d.index, d.stays)).unwrap();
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
