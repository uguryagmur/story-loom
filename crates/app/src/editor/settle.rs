//! Accepting and rejecting what an editor has changed in a copy of the book.

use super::Editor;
use crate::{cx::Cx, i18n::msg};
use loom_core::{Pos, Text, TextRef, TrackedChange};
use std::ops::Range;

/// How many changes of a scene wait, with those in its footnotes and tables.
pub fn count(text: &Text) -> usize {
    if !text.has_changes() {
        return 0;
    }
    text.changes().len() + text.inners().map(|(_, t)| t.changes().len()).sum::<usize>()
}

/// Accepts (`take`) or rejects one change as a step of its own. Undo leads back to it.
pub fn decide(cx: &mut Cx, at: TextRef, range: &Range<Pos>, take: bool) {
    cx.history.end_run();
    let label = if take { msg!("accept change") } else { msg!("reject change") };
    cx.edit_run(label, Some((at, range.start)), |b| b.settle_change(at, Some(range), take));
    cx.history.end_run();
}

impl Editor {
    /// The change at the cursor.
    pub(super) fn tracked_at(&self, cx: &Cx) -> Option<(TextRef, TrackedChange)> {
        let c = self.cursor.filter(|_| cx.book.editorial.is_none())?;
        let changes = cx.book.text(c.text)?.changes();
        let here = |t: &TrackedChange| t.range.start <= c.head && c.head <= t.range.end;
        Some((c.text, changes.into_iter().find(here)?))
    }
    pub(super) fn settle_tracked(
        &mut self,
        cx: &mut Cx,
        (at, change): &(TextRef, TrackedChange),
        take: bool,
    ) {
        decide(cx, *at, &change.range, take);
        self.put(super::Cursor::at(*at, change.range.start), super::Reveal::Near);
        self.wants_focus = true;
    }
}
