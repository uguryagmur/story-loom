//! Changes that are marked instead of made. In the copy of a book for an editor everything she
//! changes becomes such a mark, and nothing but words can be changed or leaves the page.

use super::{Cursor, Editor, paint::Set};
use crate::{
    cx::Cx,
    i18n::{msg, tr},
    icons,
    theme::{Theme, mix},
    widgets,
};
use eframe::egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, Response, Stroke, Ui, ViewportCommand, pos2, vec2,
};
use loom_core::{Book, Para, ParaKind, Pos, Text, TextRef, Tracked};
use std::ops::Range;

/// Whether this book is the copy for an editor.
pub fn is_copy(book: &Book) -> bool {
    book.editorial.is_some()
}

/// The words of a paragraph as they are read: without those that are struck out.
pub(super) struct Seen {
    pub text: String,
    /// Where each stretch begins in `text`, and where it is in the paragraph.
    parts: Vec<(usize, Range<usize>)>,
}

impl Seen {
    pub fn of(para: &Para) -> Self {
        let mut seen = Self { text: String::new(), parts: vec![] };
        for (range, format) in para.segments() {
            if format.change != Some(Tracked::Removed) {
                seen.parts.push((seen.text.len(), range.clone()));
                seen.text.push_str(&para.text[range]);
            }
        }
        seen
    }
    /// The same place in `text`.
    pub fn place(&self, byte: usize) -> usize {
        let before = self.parts.iter().take_while(|p| p.1.start < byte).last();
        before.map_or(0, |(at, r)| at + byte.min(r.end) - r.start)
    }
    /// A range of `text` in the paragraph, with what is struck out inside of it.
    pub fn range(&self, seen: Range<usize>) -> Range<usize> {
        let first = self.parts.iter().take_while(|p| p.0 <= seen.start).last();
        let last = self.parts.iter().take_while(|p| p.0 < seen.end).last();
        let start = first.map_or(0, |(at, r)| r.start + (seen.start - at).min(r.len()));
        start..last.map_or(start, |(at, r)| r.start + (seen.end - at).min(r.len())).max(start)
    }
}

impl Editor {
    /// Turns changed texts into the old ones with marks, and brings the cursor along.
    pub(super) fn track(
        &self,
        book: &Book,
        texts: &mut Vec<(TextRef, Text)>,
        mut cursor: Cursor,
        forward: Option<bool>,
    ) -> Cursor {
        for (at, new) in texts {
            let Some(old) = book.text(*at).filter(|old| *old != new) else { continue };
            let (text, mut pos) = old.track(new, cursor.head, forward == Some(true));
            if *at == cursor.text {
                // What is struck out already stays, and the cursor walks over it.
                let stuck = self.cursor.is_some_and(|c| c.is_empty() && c.head == pos) && text == *old;
                if let Some(forward) = forward.filter(|_| stuck) {
                    pos = if forward { text.next(pos) } else { text.prev(pos) };
                }
                cursor = Cursor::at(*at, pos);
            }
            *new = text;
        }
        cursor
    }

    /// Takes one marked change back: new words go, those that were struck out are as before.
    pub fn take_back(&mut self, cx: &mut Cx, at: TextRef, range: &Range<Pos>) {
        self.finish(cx);
        cx.history.end_run();
        let label = msg!("undo this change");
        cx.edit_run(label, self.place(), |b| b.settle_change(at, Some(range), false));
        cx.history.end_run();
        let start = cx.book.text(at).map_or(range.start, |t| t.clamp(range.start));
        self.select(at, start..start);
    }

    /// The menu of the right mouse button in a copy for an editor.
    pub(super) fn copy_menu(&mut self, ui: &mut Ui, cx: &mut Cx, r: &Response) {
        let place = self.cursor.filter(Cursor::is_empty).map(|c| (c.text, c.head));
        let change = place.and_then(|(at, pos)| {
            let found = cx.book.text(at)?.changes().into_iter();
            Some((at, found.map(|c| c.range).find(|r| r.start <= pos && pos <= r.end)?))
        });
        ui.add_enabled_ui(change.is_some(), |ui| {
            let label = tr("Undo this change");
            if widgets::menu_item(ui, &cx.theme, icons::X, label, None).clicked() {
                if let Some((at, range)) = &change {
                    self.take_back(cx, *at, range);
                }
                ui.close();
            }
        });
        if widgets::menu_item(ui, &cx.theme, icons::CLIPBOARD, tr("Paste"), None).clicked() {
            self.wants_focus = true;
            r.request_focus();
            ui.ctx().send_viewport_cmd(ViewportCommand::RequestPaste);
            ui.close();
        }
    }
}

/// The signs of a paragraph that is changed itself: its end, or all of it if it is a picture, a
/// table or a break.
pub(super) fn sign(p: &Painter, t: &Theme, set: &Set, at: Pos2) {
    let Some(change) = set.laid.para.change else { return };
    let (laid, look, kind) = (set.laid, set.look, set.laid.para.kind);
    let (size, base) = (look.size(kind), look.baseline(kind));
    let gone = change == Tracked::Removed;
    let thick = (size / 16.0).max(1.0);
    if !laid.para.is_block() {
        let (line, x) = laid.caret(laid.para.text.len(), false);
        let (side, aside) =
            if laid.stands_right() { (Align2::RIGHT_BOTTOM, -2.0) } else { (Align2::LEFT_BOTTOM, 2.0) };
        let y = at.y + laid.lines[line].y + base;
        let font = FontId::proportional(size * 0.78);
        let rect = p.text(pos2(at.x + x + aside, y + size * 0.2), side, "¶", font, t.danger);
        let y = look.px(if gone { y - size * 0.27 } else { y + size * 0.16 });
        p.hline(rect.x_range(), y, Stroke::new(thick, t.danger));
        return;
    }
    let area = Rect::from_min_size(at, vec2(look.width, laid.height));
    p.rect_filled(area.expand2(vec2(6.0, 2.0)), 4.0, t.danger.gamma_multiply(0.07));
    let bar = Rect::from_min_size(area.min - vec2(10.0, 2.0), vec2(3.0, area.height() + 4.0));
    p.rect_filled(bar, 1.5, t.danger);
    if gone {
        let y = if kind == ParaKind::SceneBreak { at.y + laid.line_height * 0.5 } else { area.center().y };
        p.hline(area.x_range(), look.px(y), Stroke::new(thick * 1.5, t.danger));
    }
    // A shape beside the colour: plus for what is new, minus for what goes.
    let middle = bar.center_top() + vec2(0.0, 9.0);
    p.circle_filled(middle, 7.0, t.danger);
    let (arm, line) = (3.5, Stroke::new(1.5, t.page));
    p.hline(middle.x - arm..=middle.x + arm, middle.y, line);
    if !gone {
        p.vline(middle.x, middle.y - arm..=middle.y + arm, line);
    }
}

/// Behind words that were added, so that a single letter is found, too.
pub(super) fn ground(t: &Theme, paper: Color32, change: Tracked) -> Color32 {
    mix(paper, t.danger, if change == Tracked::Added { 0.09 } else { 0.04 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::Format;

    #[test]
    fn struck_out_words_are_not_read() {
        let mut p = Para::default();
        let gone = Format { change: Some(Tracked::Removed), ..Format::default() };
        p.push("ağ", Format::default());
        p.push("şşş", gone);
        p.push("aç kedi", Format::default());
        let seen = Seen::of(&p);
        assert_eq!(seen.text, "ağaç kedi");
        let real = seen.range(0.."ağaç".len());
        assert_eq!(&p.text[real], "ağşşşaç");
        assert_eq!(&p.text[seen.range(3..6)], "aç");
        assert_eq!(seen.place(3), 3);
        assert_eq!(seen.place(9), 3);
        assert_eq!(seen.place(p.text.len()), seen.text.len());
        assert_eq!(Seen::of(&Para::default()).range(0..0), 0..0);
    }
}
