use crate::{Book, Node, NodeId};
use std::{collections::HashMap, sync::Arc};

/// Word counts that are only recomputed for scenes that changed.
#[derive(Default)]
pub struct Counts {
    /// Holding the counted version keeps its address from being used for another one.
    scenes: HashMap<NodeId, (Arc<Node>, usize)>,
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
        let scenes = book.scenes();
        if self.scenes.len() > scenes.len() {
            self.scenes.retain(|id, _| book.get(*id).is_some());
        }
        scenes.into_iter().map(|s| self.scene(book, s)).sum()
    }

    fn scene(&mut self, book: &Book, id: NodeId) -> usize {
        let Some(node) = book.get(id) else { return 0 };
        match self.scenes.get(&id) {
            Some((counted, words)) if Arc::ptr_eq(counted, node) => *words,
            _ => {
                let words = node.text.word_count();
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

        let before = b.clone();
        b.node_mut(first).text = "bir".into();
        assert_eq!((c.total(&b), c.words(&b, first)), (4, 1));
        assert_eq!(c.total(&before), 5);

        b.trash_node(second);
        assert_eq!((c.total(&b), c.words(&b, second)), (1, 3));
        b.empty_trash();
        assert_eq!((c.total(&b), c.words(&b, second)), (1, 0));
        assert_eq!(c.scenes.len(), 1);
        assert_eq!(c.total(&Book::default()), 0);
        assert!(c.scenes.is_empty());
    }

    #[test]
    #[ignore = "timing, run with --release"]
    fn asking_again_is_nearly_free() {
        let mut b = Book::new("", "", Language::Turkish);
        let first = b.scenes()[0];
        for _ in 0..500 {
            let id = b.add_node(b.first(), usize::MAX, NodeKind::Scene, "").unwrap();
            b.node_mut(id).text = "Şule kıyıda uzun uzun bekledi. ".repeat(60).as_str().into();
        }
        let mut c = Counts::default();
        let time = |c: &mut Counts, b: &Book| {
            let start = Instant::now();
            assert!(c.total(b) >= 150_000);
            start.elapsed()
        };
        println!("first time: {:?}", time(&mut c, &b));
        let again = (0..100).map(|_| time(&mut c, &b)).sum::<Duration>() / 100;
        println!("again: {again:?}");
        assert!(again < Duration::from_micros(300));

        b.node_mut(first).text = "Şule kıyıda uzun uzun bekledi. ".repeat(1000).as_str().into();
        println!("after a change in a scene of 5,000 words: {:?}", time(&mut c, &b));
    }
}
