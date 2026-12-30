//! Find and replace in rich text.

use crate::{Book, Language, NodeId, Pos, Text};
use std::ops::Range;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    pub text: String,
    pub match_case: bool,
    pub whole_word: bool,
}

/// All matches in order, not overlapping. A match lies inside one paragraph.
pub fn find(text: &Text, query: &Query, lang: Language) -> Vec<Range<Pos>> {
    _ = (text, query, lang);
    vec![]
}

/// Replaces every match in the given scenes and returns how many there were.
/// The new text takes the format of the first replaced character.
pub fn replace_all(book: &mut Book, scenes: &[NodeId], query: &Query, with: &str) -> usize {
    _ = (book, scenes, query, with);
    0
}
