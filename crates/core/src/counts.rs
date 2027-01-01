use crate::{Book, Node, NodeId};
use std::{collections::HashMap, sync::Arc};

/// Word counts that are only recomputed for scenes that changed.
#[derive(Default)]
pub struct Counts {
    /// Holding the counted version keeps its address from being used for another one.
    scenes: HashMap<NodeId, (Arc<Node>, usize)>,
    /// What the last total was made from.
    seen: Vec<Arc<Node>>,
    shelf: Vec<NodeId>,
    total: usize,
}

impl Counts {
    /// Words of a scene, or of all scenes in a part or chapter.
    pub fn words(&mut self, book: &Book, id: NodeId) -> usize {
        if book.get(id).is_none() {
            return 0;
        }
        book.scenes_in(id).into_iter().map(|s| self.scene(book, s)).sum()
    }
    /// Words of the whole manuscript, without the trash.
    pub fn total(&mut self, book: &Book) -> usize {
        let nodes = book.nodes();
        let same = self.shelf == book.volumes()
            && self.seen.len() == nodes.len()
            && self.seen.iter().zip(nodes.values()).all(|(a, b)| Arc::ptr_eq(a, b));
        if same {
            return self.total;
        }
        let scenes = book.scenes();
        if self.scenes.len() > scenes.len() {
            self.scenes.retain(|id, _| book.get(*id).is_some());
        }
        self.total = scenes.into_iter().map(|s| self.scene(book, s)).sum();
        self.seen = nodes.values().cloned().collect();
        self.shelf = book.volumes().to_vec();
        self.total
    }

    fn scene(&mut self, book: &Book, id: NodeId) -> usize {
        let Some(node) = book.get(id) else { return 0 };
        match self.scenes.get(&id) {
            Some((counted, words)) if Arc::ptr_eq(counted, node) => *words,
            _ => {
                let words = node.text.settled(false).word_count();
                self.scenes.insert(id, (node.clone(), words));
                words
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Language, NodeKind};
    use std::time::{Duration, Instant};

    #[test]
    fn counts_follow_every_change() {
        let mut b = Book::new("", "", Language::Turkish);
        let (chapter, first) = (b.children(b.first())[0], b.scenes()[0]);
        let second = b.add_node(chapter, 1, NodeKind::Scene, "").unwrap();
        b.node_mut(first).text = "bir iki".into();
        b.node_mut(second).text = "İstanbul'da üç gün".into();
        let mut c = Counts::default();
        assert_eq!((c.total(&b), c.words(&b, chapter), c.words(&b, second)), (5, 5, 3));

        // What an editor suggests counts when the author has accepted it.
        let old = b.node(first).text.clone();
        let (suggested, _) = old.track(&"bir iki üç dört".into(), crate::Pos::new(0, 99), false);
        b.node_mut(first).text = suggested;
        assert_eq!(c.words(&b, first), 2);
        b.settle_changes(true);
        assert_eq!(c.words(&b, first), 4);
        b.node_mut(first).text = old;

        assert_eq!(c.total(&b), 5);

        let before = b.clone();
        b.node_mut(first).text = "bir".into();
        assert_eq!((c.total(&b), c.words(&b, first)), (4, 1));
        assert_eq!(c.total(&before), 5);

        // The same scenes in another book of the series, or in the trash with their book.
        let other = b.add_volume(1, "");
        b.move_node(second, other, 0).unwrap();
        assert_eq!((c.total(&b), c.words(&b, other)), (4, 3));
        b.trash_node(other);
        assert_eq!(c.total(&b), 1);
        b.move_volume(other, 0);
        assert_eq!(c.total(&b), 4);

        b.trash_node(second);
        assert_eq!((c.total(&b), c.words(&b, second)), (1, 3));
        b.empty_trash();
        assert_eq!((c.total(&b), c.words(&b, second)), (1, 0));
        assert_eq!(c.scenes.len(), 1);
        assert_eq!(c.total(&Book::default()), 0);
        assert!(c.scenes.is_empty());
    }

    #[test]
    #[ignore = "timing: tools/test.py --speed"]
    fn speed_of_counting() {
        let mut b = Book::new("", "", Language::Turkish);
        let first = b.scenes()[0];
        for _ in 0..3000 {
            let id = b.add_node(b.first(), usize::MAX, NodeKind::Scene, "").unwrap();
            b.node_mut(id).text = "Şule kıyıda uzun uzun bekledi. ".repeat(10).as_str().into();
        }
        let mut c = Counts::default();
        let time = |c: &mut Counts, b: &Book| {
            let start = Instant::now();
            assert!(c.total(b) >= 150_000);
            start.elapsed()
        };
        println!("first time: {:?}", time(&mut c, &b));
        let mut again: Vec<Duration> = (0..101).map(|_| time(&mut c, &b)).collect();
        again.sort();
        let again = again[50];
        println!("again: {again:?}");
        assert!(again < Duration::from_micros(30));

        b.node_mut(first).text = "Şule kıyıda uzun uzun bekledi. ".repeat(1000).as_str().into();
        println!("after a change in a scene of 5,000 words: {:?}", time(&mut c, &b));
    }
}
