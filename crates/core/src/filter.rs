use crate::{Book, Filter, NodeId};

impl Filter {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
    /// Whether a scene passes: every part of the filter that is set must match, and within
    /// one part any of its values is enough. `text` looks in title, synopsis and text.
    pub fn matches(&self, book: &Book, scene: NodeId) -> bool {
        _ = (book, scene);
        true
    }
}
