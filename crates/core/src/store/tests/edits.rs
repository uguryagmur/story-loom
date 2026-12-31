//! Whatever the author does, the book stays whole, its file can be opened again, and undo goes
//! back through every step.

use super::*;
use crate::History;

/// One change of a book; the numbers choose what it is about.
type Edit = (u8, usize, usize, usize);

fn change(b: &mut Book, (what, a, z, index): Edit) {
    let nodes: Vec<NodeId> = b.nodes().keys().copied().collect();
    let (id, other) = (nodes[a % nodes.len()], nodes[z % nodes.len()]);
    let kinds = [NodeKind::Part, NodeKind::Chapter, NodeKind::Scene];
    let live = b.is_live(id);
    match what {
        0 => _ = b.add_node(id, index, kinds[z % 3], "Yeni"),
        1 => _ = b.add_volume(index, "Kitap"),
        2 | 3 => _ = b.move_node(id, other, index),
        4 => b.move_volume(id, index),
        5 => b.move_in_story(id, index),
        6 | 7 => b.trash_node(id),
        8 => b.empty_trash(),
        9 => _ = snapshots::take(b, "v", "2027-01-31T18:20", &[id, other]),
        10 => {
            if let Some(s) = b.snapshots.get(a % 3).map(|s| s.id) {
                snapshots::restore(b, s, (z % 2 == 0).then_some(other));
            }
        }
        11 => {
            if let Some(s) = b.snapshots.first().map(|s| s.id) {
                snapshots::remove(b, s);
            }
        }
        12 => {
            let person = b.add_sheet(SheetKind::Character, "Ada");
            let n = b.node_mut(id);
            (n.pov, n.place) = (Some(person), Some(person));
            n.characters.insert(person);
        }
        13 => {
            if let Some(person) = b.sheets.keys().nth(a % 4).copied() {
                b.remove_sheet(person);
            }
        }
        14 => {
            let (line, label) = (b.new_id(), b.new_id());
            b.plotlines.insert(line, Named::default());
            b.labels.insert(label, Named::default());
            b.node_mut(id).plotlines.insert(line);
            b.node_mut(id).labels.insert(label);
        }
        15 => {
            if let (Some(line), Some(label)) = (b.plotlines.keys().next(), b.labels.keys().next()) {
                let (line, label) = (*line, *label);
                b.remove_plotline(line);
                b.remove_label(label);
            }
        }
        16 if live => {
            let (link, note) = (b.new_id(), b.new_id());
            b.links.push(Link { id: link, from: id, to: other, note: String::new() });
            let span = Span { from: Some(id), until: Some(other) };
            b.notes.insert(note, StoryNote { span, ..StoryNote::default() });
        }
        _ => {
            let text = &mut b.node_mut(id).text;
            let at = text.clamp(Pos::new(z, index));
            text.insert(at..text.end(), "ığdır\nşöyle", Format::default());
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]
    #[test]
    fn every_edit_can_be_saved_opened_and_undone(
        edits in prop::collection::vec((0u8..19, 0usize..40, 0usize..40, 0usize..6), 1..40)
    ) {
        let mut b = sample();
        let mut history = History::default();
        let mut versions = vec![b.clone()];
        for edit in edits {
            history.record(&b, "edit", None);
            change(&mut b, edit);
            b.check();
            let live: BTreeSet<_> = b.walk().into_iter().map(|(_, id)| id).collect();
            prop_assert!(b.nodes().keys().all(|id| live.contains(id) == b.is_live(*id)));
            versions.push(b.clone());
        }
        let back = format::decode(&format::encode(&b).unwrap()).unwrap();
        let mut saved = b.clone();
        saved.drop_unused_pictures();
        prop_assert!(back == saved, "the file holds another book");

        for version in versions.iter().rev().skip(1) {
            history.undo(&mut b, None).unwrap();
            prop_assert!(b == *version, "undo gives another book");
        }
        prop_assert!(history.undo(&mut b, None).is_none());
        for version in &versions[1..] {
            history.redo(&mut b, None).unwrap();
            prop_assert!(b == *version, "redo gives another book");
        }
    }
}
