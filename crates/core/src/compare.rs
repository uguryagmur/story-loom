//! What changed between two versions of a scene.

use crate::Text;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Same,
    Added,
    Removed,
}

/// One paragraph of the comparison, as stretches of equal change.
pub type Line = Vec<(Change, String)>;

/// Word-by-word comparison, paragraph by paragraph.
pub fn compare(old: &Text, new: &Text) -> Vec<Line> {
    _ = (old, new);
    vec![]
}
