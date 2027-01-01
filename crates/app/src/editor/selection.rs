//! The cursor, what is selected, and changing it. In a chapter or a whole book a selection may
//! begin in one scene and end in another; every scene then keeps its own part of the change.

use super::{Editor, Reveal, edit, is_copy};
use crate::cx::Cx;
use loom_core::{Book, Pos, Text, TextRef};
use std::{ops::Range, sync::Arc};

#[derive(Clone, Copy, PartialEq)]
pub struct Cursor {
    pub text: TextRef,
    pub head: Pos,
    /// The fixed end of the selection, and the text it is in.
    pub from: TextRef,
    pub anchor: Pos,
    /// Shown at the end of a wrapped line instead of the start of the next.
    pub before: bool,
}

impl Cursor {
    pub fn at(text: TextRef, pos: Pos) -> Self {
        Self { text, head: pos, from: text, anchor: pos, before: false }
    }
    pub fn is_empty(&self) -> bool {
        self.from == self.text && self.anchor == self.head
    }
    /// The selection within one text; empty if it goes over several.
    pub fn range(&self) -> Range<Pos> {
        if self.from != self.text {
            return self.head..self.head;
        }
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }
}

/// A text and the selected range in it.
pub type Part = (TextRef, Range<Pos>);

/// Several pieces as one text.
pub fn join(book: &Book, parts: &[Part]) -> Text {
    let pieces = parts.iter().filter(|(_, r)| !r.is_empty());
    let texts = pieces.filter_map(|(at, r)| Some(edit::selected(book.text(*at)?, r.clone())));
    let paras: Vec<Arc<_>> = texts.flat_map(|t| t.paras().to_vec()).collect();
    if paras.is_empty() { Text::default() } else { paras.into() }
}

impl Editor {
    /// Start and end of the selection in reading order.
    pub(super) fn edges(&self) -> Option<[(TextRef, Pos); 2]> {
        let c = self.cursor?;
        let (a, b) = ((c.from, c.anchor), (c.text, c.head));
        let order = (self.flow.find(a.0), a.1) <= (self.flow.find(b.0), b.1);
        Some(if order { [a, b] } else { [b, a] })
    }

    /// What is selected in each text, in reading order; an empty range at a cursor.
    pub(super) fn parts(&self, book: &Book) -> Vec<Part> {
        let Some([(first, start), (last, end)]) = self.edges() else { return vec![] };
        let part = |at, from: Option<Pos>, to: Option<Pos>| {
            let text = book.text(at)?;
            let (from, to) = (from.unwrap_or(text.start()), to.unwrap_or(text.end()));
            Some((at, text.clamp(from)..text.clamp(to)))
        };
        if first == last {
            return part(first, Some(start), Some(end)).into_iter().collect();
        }
        let (Some(i), Some(j)) = (self.flow.find(first), self.flow.find(last)) else { return vec![] };
        let pieces = self.flow.pieces[i..=j].iter().enumerate();
        pieces
            .filter_map(|(n, p)| part(p.at, (n == 0).then_some(start), (n == j - i).then_some(end)))
            .collect()
    }

    /// Whether a place is inside the selection, not only at its end.
    pub(super) fn is_selected(&self, text: TextRef, pos: Pos) -> bool {
        self.edges().is_some_and(|[a, b]| {
            let place = |(text, pos)| (self.flow.find(text), pos);
            place(a) <= place((text, pos)) && place((text, pos)) < place(b)
        })
    }

    // --- changing the text -------------------------------------------------------------

    /// Puts changed texts into the book as one step, and the cursor where it belongs then.
    pub(super) fn commit(
        &mut self,
        cx: &mut Cx,
        label: &'static str,
        run: bool,
        texts: Vec<(TextRef, Text)>,
        cursor: Cursor,
    ) {
        self.commit_with(cx, label, run, texts, cursor, |_| ());
    }
    /// The same with something else that the texts need in the book, in one step with them.
    pub(super) fn commit_with(
        &mut self,
        cx: &mut Cx,
        label: &'static str,
        run: bool,
        mut texts: Vec<(TextRef, Text)>,
        mut cursor: Cursor,
        also: impl FnOnce(&mut Book),
    ) {
        let deletes = self.deletes.take();
        if is_copy(cx.book) {
            cursor = self.track(cx.book, &mut texts, cursor, deletes);
        }
        texts.retain(|(at, text)| cx.book.text(*at).is_some_and(|old| old != text));
        let changed: Vec<_> = texts.iter().map(|t| t.0).collect();
        if !texts.is_empty() {
            // Changes of one run become one undo step.
            if !run {
                cx.history.end_run();
            }
            cx.edit_run(label, self.place(), |b| {
                also(b);
                for (at, text) in texts {
                    if let Some(t) = b.text_mut(at) {
                        *t = text;
                    }
                }
            });
            if !run {
                cx.history.end_run();
            }
        }
        self.cursor = Some(cursor);
        for at in changed {
            if let Some(i) = self.flow.find(at) {
                self.flow.refresh(cx.book, i);
            }
        }
        self.clamp(cx.book);
        (self.goal, self.pending, self.blink) = (None, None, None);
        self.reveal = Some(Reveal::Near);
    }

    /// Changes every part on its own; the selection stays.
    pub(super) fn each(
        &mut self,
        cx: &mut Cx,
        label: &'static str,
        parts: &[Part],
        f: impl Fn(&mut Text, Range<Pos>),
    ) {
        let Some(c) = self.cursor else { return };
        let change = |(at, range): &Part| {
            let mut text = cx.book.text(*at)?.clone();
            f(&mut text, range.clone());
            Some((*at, text))
        };
        let texts = parts.iter().filter_map(change).collect();
        self.commit(cx, label, false, texts, c);
    }

    /// Replaces the selection. `f` gets the part in the first text and returns where the cursor
    /// stands then; what is selected in further texts is deleted, but the scenes stay.
    pub(super) fn edit(
        &mut self,
        cx: &mut Cx,
        label: &'static str,
        run: bool,
        f: impl FnOnce(&mut Text, Range<Pos>) -> Pos,
    ) {
        if let Some((texts, cursor)) = self.replaced(cx.book, f) {
            self.commit(cx, label, run, texts, cursor);
        }
    }
    /// What [`Editor::edit`] makes of the texts.
    pub(super) fn replaced(
        &self,
        book: &Book,
        f: impl FnOnce(&mut Text, Range<Pos>) -> Pos,
    ) -> Option<(Vec<(TextRef, Text)>, Cursor)> {
        let mut parts = self.parts(book).into_iter();
        let (first, range) = parts.next()?;
        let mut text = book.text(first)?.clone();
        let cursor = Cursor::at(first, f(&mut text, range));
        let mut texts = vec![(first, text)];
        for (at, range) in parts {
            if let Some(mut text) = book.text(at).cloned() {
                edit::delete(&mut text, range);
                texts.push((at, text));
            }
        }
        Some((texts, cursor))
    }
}
