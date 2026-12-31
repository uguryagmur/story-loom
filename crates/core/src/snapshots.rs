//! Snapshots: named earlier versions of scenes inside the book.

use crate::{Book, NodeId, NodeKind, Snapshot, SnapshotId};
use std::sync::Arc;

pub fn take(book: &mut Book, name: &str, now: &str, scenes: &[NodeId]) -> SnapshotId {
    let id = book.new_id();
    let copy = |s: &NodeId| {
        let n = book.get(*s).filter(|n| n.kind == NodeKind::Scene)?;
        Some((*s, n.title.clone(), n.text.clone()))
    };
    let scenes = scenes.iter().filter_map(copy).collect();
    book.snapshots.push(Arc::new(Snapshot { id, name: name.into(), created: now.into(), scenes }));
    id
}
/// Puts one scene, or all scenes of the snapshot, back. Returns the restored scenes.
///
/// A scene from the trash comes back to its place with all its details. One that was deleted for
/// good is added again to its chapter, or near it, and gets a new id, in the snapshots too.
pub fn restore(book: &mut Book, id: SnapshotId, only: Option<NodeId>) -> Vec<NodeId> {
    let Some(snapshot) = book.snapshots.iter().find(|s| s.id == id).cloned() else { return vec![] };
    let mut out = vec![];
    for (old, title, text) in snapshot.scenes.iter().filter(|s| only.is_none_or(|o| o == s.0)) {
        let mut scene = *old;
        // In a damaged file it can be the number of a chapter or book; the text is good all the same.
        if book.get(scene).is_none_or(|n| n.kind != NodeKind::Scene) {
            scene = book.add_again(*old, title);
            rename(book, *old, scene);
        }
        book.restore(scene);
        let now = book.node(scene);
        if now.title != *title || now.text != *text {
            let node = book.node_mut(scene);
            (node.title, node.text) = (title.clone(), text.clone());
        }
        out.push(scene);
    }
    out
}
pub fn remove(book: &mut Book, id: SnapshotId) {
    book.snapshots.retain(|s| s.id != id);
}

fn rename(book: &mut Book, old: NodeId, new: NodeId) {
    for s in book.snapshots.iter_mut().filter(|s| s.scenes.iter().any(|s| s.0 == old)) {
        Arc::make_mut(s).scenes.iter_mut().filter(|s| s.0 == old).for_each(|s| s.0 = new);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Language, Status};

    fn book() -> (Book, NodeId, NodeId) {
        let mut b = Book::new("", "", Language::Turkish);
        let (chapter, first) = (b.children(b.first())[0], b.scenes()[0]);
        let second = b.add_node(chapter, 1, NodeKind::Scene, "İki").unwrap();
        b.node_mut(first).text = "ilk\nmetin".into();
        b.node_mut(second).text = "ikinci".into();
        (b, first, second)
    }

    #[test]
    fn taking_shares_the_paragraphs() {
        let (mut b, first, second) = book();
        let chapter = b.children(b.first())[0];
        let id = take(&mut b, "Taslak", "2027-01-31T18:20", &[first, second, chapter, NodeId(999)]);
        let s = &b.snapshots[0];
        assert_eq!((s.id, s.name.as_str(), s.created.as_str()), (id, "Taslak", "2027-01-31T18:20"));
        assert_eq!(s.scenes.iter().map(|s| s.0).collect::<Vec<_>>(), [first, second]);
        assert!(Arc::ptr_eq(&s.scenes[0].2.paras()[1], &b.node(first).text.paras()[1]));
    }

    #[test]
    fn restoring_keeps_everything_else() {
        let (mut b, first, second) = book();
        let id = take(&mut b, "", "", &[first, second]);
        let n = b.node_mut(first);
        (n.title, n.text, n.status) = ("Yeni".into(), "yeni".into(), Status::Done);
        b.node_mut(second).text = "başka".into();

        assert_eq!(restore(&mut b, id, Some(first)), [first]);
        let n = b.node(first);
        assert_eq!((n.title.as_str(), n.text.plain().as_str(), n.status), ("", "ilk\nmetin", Status::Done));
        assert_eq!(b.node(second).text.plain(), "başka");
        assert_eq!(restore(&mut b, id, None), [first, second]);
        assert_eq!(b.node(second).text.plain(), "ikinci");
        assert!(restore(&mut b, id, Some(NodeId(999))).is_empty());
        b.check();
    }

    #[test]
    fn deleted_scenes_come_back_into_their_chapter() {
        let (mut b, first, second) = book();
        let id = take(&mut b, "", "", &[first, second]);
        b.node_mut(first).status = Status::Revised;
        b.trash_node(first);
        assert_eq!(restore(&mut b, id, Some(first)), [first]);
        assert_eq!((b.scenes(), b.node(first).status), (vec![first, second], Status::Revised));
        b.check();

        b.trash_node(second);
        b.empty_trash();
        let back = restore(&mut b, id, Some(second))[0];
        assert_eq!((b.node(back).title.as_str(), b.node(back).text.plain().as_str()), ("İki", "ikinci"));
        assert_eq!(b.scenes(), [first, back]);
        assert_eq!(restore(&mut b, id, None), [first, back], "a second time adds nothing");
        assert_eq!(b.scenes().len(), 2);
        b.check();
    }

    #[test]
    fn scenes_come_back_into_their_own_book() {
        for emptied in [false, true] {
            let (mut b, first, second) = book();
            let chapter = b.children(b.first())[0];
            let two = b.add_volume(1, "İki");
            b.add_node(two, 0, NodeKind::Chapter, "").unwrap();
            let id = take(&mut b, "", "", &[first, second]);
            b.trash_node(second);
            if emptied {
                b.empty_trash();
            }
            let back = restore(&mut b, id, None);
            b.check();
            assert_eq!(b.children(chapter), back);
        }
    }

    #[test]
    fn an_entry_that_is_no_scene_is_a_deleted_scene() {
        let (b, first, _) = book();
        let (volume, chapter) = (b.first(), b.children(b.first())[0]);
        for odd in [volume, chapter] {
            let mut b = b.clone();
            let id = take(&mut b, "", "", &[first]);
            // Only a broken or changed file has this.
            Arc::make_mut(&mut b.snapshots[0]).scenes[0].0 = odd;
            let mut b: Book = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap();
            let back = restore(&mut b, id, Some(odd));
            b.check();
            assert_eq!((back.len(), b.scenes().len()), (1, 3));
            assert_eq!(b.node(back[0]).text.plain(), "ilk\nmetin");
            assert!(b.node(odd).text.is_empty() && b.children(volume)[0] == chapter);
        }
    }

    #[test]
    fn removing() {
        let (mut b, first, _) = book();
        let (one, two) = (take(&mut b, "1", "", &[first]), take(&mut b, "2", "", &[first]));
        remove(&mut b, one);
        assert_eq!(b.snapshots.iter().map(|s| s.id).collect::<Vec<_>>(), [two]);
        assert!(restore(&mut b, one, None).is_empty());
    }
}
