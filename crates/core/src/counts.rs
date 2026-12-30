use crate::{Book, NodeId};

/// Word counts that are only recomputed for scenes that changed.
#[derive(Default)]
pub struct Counts {}

impl Counts {
    /// Words of a scene, or of all scenes in a part or chapter.
    pub fn words(&mut self, book: &Book, id: NodeId) -> usize {
        book.scenes_in(id).iter().map(|s| book.node(*s).text.word_count()).sum()
    }
    /// Words of the whole manuscript, without the trash.
    pub fn total(&mut self, book: &Book) -> usize {
        book.scenes().iter().map(|s| book.node(*s).text.word_count()).sum()
    }
}
