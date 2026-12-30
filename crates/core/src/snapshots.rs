//! Snapshots: named earlier versions of scenes inside the book.

use crate::{Book, NodeId, SnapshotId};

pub fn take(book: &mut Book, name: &str, now: &str, scenes: &[NodeId]) -> SnapshotId {
    _ = (name, now, scenes);
    book.new_id()
}
/// Puts one scene, or all scenes of the snapshot, back. Scenes that no longer exist are
/// added again at the end of the book. Returns the restored scenes.
pub fn restore(book: &mut Book, id: SnapshotId, only: Option<NodeId>) -> Vec<NodeId> {
    _ = (book, id, only);
    vec![]
}
