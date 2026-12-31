//! The comments on the words of a text, with those in its footnotes and tables.

use crate::{CommentId, Text};
use std::collections::BTreeSet;

impl Text {
    pub fn comments(&self) -> BTreeSet<CommentId> {
        let all = self.inners().map(|(_, text)| text).chain([self]);
        let marks = all.flat_map(|t| t.paras()).flat_map(|p| &p.marks);
        marks.filter_map(|m| m.format.comment).collect()
    }
    /// Gives every comment another id, or takes it off its words.
    pub fn change_comments(&mut self, new: &dyn Fn(CommentId) -> Option<CommentId>) {
        if self.comments().is_empty() {
            return;
        }
        let inners: Vec<_> = self.inners().map(|(at, _)| at).collect();
        for at in inners {
            if let Some(text) = self.inner_mut(at) {
                text.change_comments(new);
            }
        }
        self.format(self.start()..self.end(), |f| f.comment = f.comment.and_then(new));
    }
}
