use serde::{Deserialize, Serialize};

// Files hold them as plain numbers. `pictures.rs` knows an `AssetId` by its name, which
// `#[serde(transparent)]` would hide.
macro_rules! ids {
    ($($(#[$doc:meta])* $name:ident),* $(,)?) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub struct $name(pub u64);
        impl From<u64> for $name { fn from(n: u64) -> Self { Self(n) } }
    )*};
}

ids!(
    /// A volume, part, chapter or scene.
    NodeId,
    /// A character, place or note sheet.
    SheetId,
    PlotlineId,
    LabelId,
    /// An image stored in the book.
    AssetId,
    CommentId,
    RelationId,
    MapId,
    PinId,
    PieceId,
    LinkId,
    StoryNoteId,
    FilterId,
    SnapshotId,
);
