use super::*;
use crate::{Language, StoryNote, snapshots};
use proptest::prelude::*;

/// Two books: a part with two chapters and a loose chapter; two chapters. Two scenes in each, and
/// a story that is not told in order.
fn series() -> Book {
    let mut b = Book::new("Bir", "", Language::Turkish);
    let one = b.first();
    let first = b.children(one)[0];
    let two = b.add_volume(1, "İki");
    let part = b.add_node(one, 0, NodeKind::Part, "I").unwrap();
    b.move_node(first, part, 0).unwrap();
    b.add_node(first, 1, NodeKind::Scene, "").unwrap();
    for parent in [part, one, two, two] {
        let chapter = b.add_node(parent, 9, NodeKind::Chapter, "").unwrap();
        b.add_node(chapter, 9, NodeKind::Scene, "").unwrap();
        b.add_node(chapter, 9, NodeKind::Scene, "").unwrap();
    }
    let scenes = b.scenes();
    b.move_in_story(scenes[7], 1);
    b.move_in_story(scenes[2], 6);
    b.check();
    b
}
fn chapters(b: &Book) -> Vec<NodeId> {
    b.walk().into_iter().map(|(_, id)| id).filter(|id| b.node(*id).kind == NodeKind::Chapter).collect()
}

#[test]
fn neighbours_come_back_in_any_order() {
    let before = series();
    let (c, s) = (chapters(&before), before.scenes());
    let part = before.children(before.first())[0];
    for ids in [[s[0], s[1], s[2]], [c[2], s[1], c[1]], [c[3], c[4], s[5]], [part, c[2], before.volumes()[1]]]
    {
        for out in [[0, 1, 2], [2, 1, 0], [1, 0, 2], [1, 2, 0]] {
            for back in [[0, 1, 2], [2, 1, 0], [0, 2, 1]] {
                let mut b = before.clone();
                // The last book of a project stays, so the second one goes, and comes back.
                out.iter().for_each(|i| b.trash_node(ids[*i]));
                let mut b: Book = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap();
                b.check();
                back.iter().for_each(|i| b.restore(ids[*i]));
                b.check();
                assert!(b == before, "{ids:?} {out:?} {back:?}");
            }
        }
    }
}

#[test]
fn places_hold_while_the_book_changes() {
    let mut b = series();
    let (c, s) = (chapters(&b), b.scenes());
    b.trash_node(s[1]);
    b.trash_node(c[1]);
    // What stood right before them goes somewhere else, and the chapter to another book.
    b.move_node(s[0], c[4], 0).unwrap();
    let new = b.add_node(c[0], 0, NodeKind::Scene, "").unwrap();
    let two = b.volumes()[1];
    b.move_node(c[0], two, 1).unwrap();
    b.restore(s[1]);
    b.restore(c[1]);
    b.check();
    assert_eq!(b.children(c[0]), [new, s[1]]);
    assert_eq!(b.children(b.children(b.first())[0]), [c[1]]);
}

#[test]
fn one_scene_of_a_trashed_chapter_goes_to_the_chapter_beside_it() {
    let before = series();
    let (c, s) = (chapters(&before), before.scenes());
    let restored = |gone: &[NodeId], back: &[NodeId]| {
        let mut b = before.clone();
        gone.iter().for_each(|id| b.trash_node(*id));
        back.iter().for_each(|id| b.restore(*id));
        b.check();
        let live: Vec<_> = b.story_order().to_vec();
        let story: Vec<_> = before.story_order().iter().copied().filter(|s| live.contains(s)).collect();
        assert_eq!(live, story, "at its point of the story");
        b
    };
    let b = restored(&[c[1]], &[s[2], s[3]]);
    assert_eq!(b.children(c[0]), [s[0], s[1], s[2], s[3]]);
    // Without one before it, the next one takes them, in their order and in the same book.
    let b = restored(&[c[3]], &[s[6], s[7]]);
    assert_eq!(b.children(c[4])[2..], [s[8], s[9]]);
    assert_eq!(b.volume_of(s[6]), b.volumes()[1]);
    // Its part is gone, too.
    let part = before.children(before.first())[0];
    let b = restored(&[c[0], part], &[c[0]]);
    assert_eq!(b.children(b.first()), [c[0], c[2]]);
    // Only with its book gone it goes to the last one.
    let two = before.volumes()[1];
    let b = restored(&[c[3], two], &[c[3]]);
    assert_eq!(b.children(b.first()).last(), Some(&c[3]));
}

#[test]
fn scenes_deleted_for_good_come_back_near_their_chapter() {
    let before = series();
    let (c, s) = (chapters(&before), before.scenes());
    let back = |gone: &[&[NodeId]]| {
        let mut b = before.clone();
        let id = snapshots::take(&mut b, "", "", &s[2..3]);
        for ids in gone {
            ids.iter().for_each(|id| b.trash_node(*id));
            b.empty_trash();
            b.check();
        }
        let scene = snapshots::restore(&mut b, id, None)[0];
        b.check();
        assert!(b.homes.is_empty());
        b.parent(scene).unwrap()
    };
    assert_eq!(back(&[&[s[2]]]), c[1]);
    assert_eq!(back(&[&[c[1]]]), c[0]);
    assert_eq!(back(&[&[s[2]], &[c[1]]]), c[0], "its chapter was deleted later");
    assert_eq!(back(&[&[s[2]], &[c[0], c[1]]]), c[2]);
    assert_eq!(back(&[&[before.first()]]), c[4], "its book is gone");
}

#[test]
fn a_trash_from_before_places_were_kept_still_works() {
    let mut b = series();
    let (c, s) = (chapters(&b), b.scenes());
    b.trash_node(s[9]);
    b.trash_node(c[0]);
    let mut json = serde_json::to_value(&b).unwrap();
    json.as_object_mut().unwrap().remove("origins");
    let mut b: Book = serde_json::from_value(json).unwrap();
    let nowhere = Span { from: Some(s[9]), until: Some(s[9]) };
    assert_eq!(Ends::new(&b, Order::Story, |_| true).covered(&nowhere), None);
    b.restore(s[9]);
    b.restore(c[0]);
    b.check();
    assert_eq!(b.children(b.volumes()[1]), [c[3], c[4], c[0]]);
    assert_eq!(b.children(c[4]), [s[8], s[9]]);
}

#[test]
fn a_damaged_record_does_no_harm() {
    let mut b = series();
    let (c, s) = (chapters(&b), b.scenes());
    b.trash_node(c[1]);
    b.trash_node(s[0]);
    // It was in itself, behind itself, and holds scenes that are somewhere else.
    let odd =
        |parent, after| Origin { parent, after: Some(after), story: vec![(s[9], None), (s[3], Some(s[3]))] };
    for origin in
        [odd(Some(c[1]), c[1]), odd(Some(s[2]), s[9]), odd(Some(NodeId(999)), NodeId(999)), odd(None, c[1])]
    {
        let mut b = b.clone();
        b.origins.insert(c[1], origin);
        assert!(b.whole_reading().len() <= 10);
        let mut other = b.clone();
        b.restore(c[1]);
        b.restore(s[0]);
        b.check();
        other.empty_trash();
        other.check();
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]
    /// Whatever happens, every scene is in the book or the trash once, and what is restored right
    /// away was never gone.
    #[test]
    fn nothing_is_lost_or_misplaced(
        steps in prop::collection::vec((0u8..12, 0usize..40, 0usize..40, 0usize..6), 1..25)
    ) {
        let mut b = series();
        let (note, all) = (b.new_id(), b.scenes());
        let span = Span { from: Some(all[3]), until: Some(all[6]) };
        b.notes.insert(note, StoryNote { span, ..StoryNote::default() });
        let version = snapshots::take(&mut b, "", "", &all);
        let mut history = crate::History::default();
        for (what, a, z, index) in steps {
            let nodes: Vec<NodeId> = b.nodes().keys().copied().collect();
            let (id, other) = (nodes[a % nodes.len()], nodes[z % nodes.len()]);
            let trashed: Vec<NodeId> = b.trash().to_vec();
            if what < 10 {
                history.record(&b, "edit", None);
            }
            match what {
                0..=2 => {
                    let before = b.clone();
                    b.trash_node(id);
                    if before.is_live(id) {
                        let mut back = b.clone();
                        back.restore(id);
                        prop_assert!(back == before, "restored {:?} differs", id);
                    }
                }
                3 | 4 if !trashed.is_empty() => b.restore(trashed[a % trashed.len()]),
                3 | 4 => b.restore(id),
                5 | 6 => _ = b.move_node(id, other, index),
                7 => b.move_in_story(id, index),
                8 => b.move_volume(id, index),
                9 if z % 4 == 0 => b.empty_trash(),
                9 => _ = snapshots::restore(&mut b, version, Some(id)),
                10 => _ = history.undo(&mut b, None),
                _ => _ = history.redo(&mut b, None),
            }
            b.check();
            let scenes = b.nodes().values().filter(|n| n.kind == NodeKind::Scene).count();
            for whole in [b.whole_story(), b.whole_reading()] {
                let once: HashSet<_> = whole.iter().collect();
                prop_assert!(whole.len() == scenes && once.len() == scenes, "a scene without a place");
            }
            let lost = |scenes: Vec<NodeId>| scenes.into_iter().filter(|s| b.is_live(*s)).collect::<Vec<_>>();
            prop_assert_eq!(lost(b.whole_story()), b.story_order());
            prop_assert_eq!(lost(b.whole_reading()), b.scenes());
        }
    }
}
