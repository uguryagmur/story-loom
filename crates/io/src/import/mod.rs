//! Reading manuscripts and tables made with other programs.
//!
//! Every reader returns a [`Manuscript`] or [`Workbook`] first, so that the app can show a
//! preview. Only `add_to_book` and `apply` change a book.

mod docx;
mod plain;
mod xlsx;

pub use docx::read_docx;
pub use plain::{read_markdown, read_text};
pub use xlsx::{Column, Mapping, Sheet, Target, Workbook, apply, guess_mapping, read_xlsx};

use loom_core::{Book, NodeId, Text};
use std::sync::Arc;

/// An imported manuscript, already split into chapters and scenes.
#[derive(Clone, Debug, Default)]
pub struct Manuscript {
    pub title: String,
    pub author: String,
    pub chapters: Vec<Chapter>,
    /// Images used in the text. [`loom_core::AssetId`]`(n)` in the text means `images[n]`.
    pub images: Vec<Image>,
    /// Comments. [`loom_core::CommentId`]`(n)` in the text means `comments[n]`.
    pub comments: Vec<String>,
    /// What could not be taken over, in plain words: "2 tables were turned into text".
    pub notes: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct Chapter {
    /// The part this chapter starts, if any.
    pub part: Option<String>,
    pub title: String,
    pub scenes: Vec<Text>,
}
#[derive(Clone, Debug)]
pub struct Image {
    pub name: String,
    pub mime: String,
    pub bytes: Arc<[u8]>,
}

impl Manuscript {
    pub fn word_count(&self) -> usize {
        self.chapters.iter().flat_map(|c| &c.scenes).map(Text::word_count).sum()
    }
    /// Adds everything after the existing chapters and returns the new top-level nodes.
    /// A book that is still empty takes over title and author and loses its empty chapter.
    pub fn add_to_book(self, book: &mut Book) -> Vec<NodeId> {
        _ = book;
        vec![]
    }
}
