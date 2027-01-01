//! Input methods, with which Chinese, Japanese and Korean are written: what is composed is shown in
//! its place in the text, but belongs to the book only when it is finished.

use super::{Editor, Reveal, edit, flow::At, is_copy};
use crate::cx::Cx;
use eframe::egui::ImeEvent;
use loom_core::{Format, Pos, Style, Tracked};
use std::sync::Arc;

impl Editor {
    pub(super) fn ime(&mut self, cx: &mut Cx, e: &ImeEvent) {
        match e {
            ImeEvent::Preedit { text, active_range_chars } => {
                if text.is_empty() {
                    self.preedit = None;
                    return;
                }
                if self.cursor.is_some_and(|c| !c.is_empty()) {
                    self.edit(cx, "typing", true, edit::delete);
                }
                let chars = active_range_chars.as_ref().map_or(usize::MAX, |r| r.end);
                let at = text.char_indices().nth(chars).map_or(text.len(), |(i, _)| i);
                self.preedit = Some((text.clone(), at));
                (self.reveal, self.blink) = (Some(Reveal::Near), None);
            }
            ImeEvent::Commit(s) => {
                self.preedit = None;
                self.dictate(cx, s);
            }
            ImeEvent::DeleteSurrounding { before_chars, after_chars } => {
                let (before, after) = (*before_chars, *after_chars);
                self.edit(cx, "typing", true, |t, range| {
                    let at = t.clamp(range.start);
                    let (left, right) = t.para(at.para).text.split_at(at.byte);
                    let from = left.char_indices().rev().take(before).last().map_or(at.byte, |(i, _)| i);
                    let to = right.char_indices().nth(after).map_or(right.len(), |(i, _)| i) + at.byte;
                    edit::delete(t, Pos::new(at.para, from)..Pos::new(at.para, to))
                });
            }
            _ => {}
        }
    }
    /// Keeps what the input method shows so far, before the cursor goes elsewhere.
    pub(super) fn finish_preedit(&mut self, cx: &mut Cx) {
        if let Some((text, _)) = self.preedit.take() {
            self.type_text(cx, &text);
            self.show_preedit(cx);
            self.interrupt_ime = true;
        }
    }
    /// Shows the text of the input method inside the paragraph.
    pub(super) fn show_preedit(&mut self, cx: &Cx) {
        let shown = self.preedit.as_ref().and_then(|(s, _)| {
            let (text, c) = self.here()?;
            let old = cx.book.text(c.text)?.paras().get(c.head.para)?;
            let mut para = old.like();
            let mut format: Format = old.typing_format(c.head.byte);
            format.style = format.style.with(Style::UNDERLINE, true);
            format.change = is_copy(cx.book).then_some(Tracked::Added);
            para.push_from(old, 0..c.head.byte);
            para.push(s, format);
            para.push_from(old, c.head.byte..old.text.len());
            Some((At { text, para: c.head.para }, Arc::new(para)))
        });
        self.flow.set_preedit(shown);
    }
}
