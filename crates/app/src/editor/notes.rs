//! The signs of footnotes: their numbers, and what the mouse finds there.

use super::{
    Action, Editor, edit,
    flow::{At, Shown},
    is_copy,
};
use crate::{
    cx::Cx,
    i18n::{number, tr},
    widgets,
};
use eframe::egui::{
    CursorIcon, Id, Key, KeyboardShortcut, Modifiers, Pos2, Rect, Role, Sense, Ui, WidgetInfo, pos2,
};
use loom_core::{Book, Inner, NOTE, NodeId, NodeKind, Part, Pos, Text, TextRef};
use std::{collections::HashMap, sync::Arc};

/// Stands for a footnote on buttons and in lists.
pub const SIGN: &str = "x¹";
pub const KEY: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::ALT), Key::F);

/// The number of the first footnote in each text. They are counted from one in every chapter, and
/// what is left out of the book does not count, as in the exports.
pub fn first_numbers(book: &Book, texts: &[TextRef]) -> Vec<usize> {
    let mut first: HashMap<NodeId, usize> = HashMap::new();
    let mut count = 0;
    let mut hidden: Option<usize> = None;
    // Scenes outside of any chapter are one of their own until the next heading.
    let mut loose = false;
    // What the node is in, from the volume down. Asking the book for a parent searches all nodes.
    let mut above: Vec<NodeKind> = vec![];
    for (depth, id) in book.walk() {
        let node = book.node(id);
        above.truncate(depth);
        let in_chapter = above.last() == Some(&NodeKind::Chapter);
        above.push(node.kind);
        if hidden.is_some_and(|d| depth <= d) {
            hidden = None;
        }
        if hidden.is_none() && node.exclude {
            hidden = Some(depth);
        }
        if node.kind != NodeKind::Scene {
            if hidden.is_none() {
                (count, loose) = (0, false);
            }
            continue;
        }
        if hidden.is_none() && !in_chapter && !std::mem::replace(&mut loose, true) {
            count = 0;
        }
        first.insert(id, count + 1);
        if hidden.is_none() {
            count += node.text.paras().iter().map(|p| p.notes.len()).sum::<usize>();
        }
    }
    let of = |at: &TextRef| match at {
        TextRef::Scene(id) => first.get(id).copied().unwrap_or(1),
        _ => 1,
    };
    texts.iter().map(of).collect()
}

/// The signs in a paragraph: the number of each among them, and its byte.
fn signs(text: &str) -> impl Iterator<Item = (usize, usize)> {
    text.match_indices(NOTE).map(|(byte, _)| byte).enumerate()
}

impl Editor {
    pub(super) fn count_notes(&mut self, cx: &Cx, other: bool) {
        if other || self.counted_at != Some(*cx.revision) {
            self.counted_at = Some(*cx.revision);
            let texts: Vec<_> = self.flow.pieces.iter().map(|p| p.at).collect();
            self.flow.number_notes(&first_numbers(cx.book, &texts));
        }
    }

    /// Puts a footnote behind the selected words or at the cursor and opens it.
    pub(super) fn add_note(&mut self, cx: &mut Cx) {
        let Some([_, (scene, at)]) = self.edges() else { return };
        let Some(text) = cx.book.text(scene).filter(|_| matches!(scene, TextRef::Scene(_))) else { return };
        let at = text.clamp(at);
        if text.para(at.para).is_block() {
            return;
        }
        let mut text = text.clone();
        edit::insert_note(&mut text, at, Arc::new(Text::default()));
        let Some(note) = text.note_at(at) else { return };
        let cursor = super::Cursor::at(scene, Pos::new(at.para, at.byte + NOTE.len_utf8()));
        self.commit(cx, "footnote", false, vec![(scene, text)], cursor);
        self.open(cx, scene, note, Pos::default());
    }

    /// Makes the signs of a paragraph something to point at and to click.
    pub(super) fn signs(&mut self, ui: &Ui, cx: &mut Cx, id: Id, s: &Shown, at: Pos2) {
        if s.laid.para.notes.is_empty() {
            return;
        }
        let Some(look) = self.flow.look else { return };
        let piece = &self.flow.pieces[s.at.text];
        let scene = piece.at;
        let first = piece.slots.get(s.at.para).map_or(1, |s| s.note);
        let (size, base) = (look.size(s.laid.para.kind), look.baseline(s.laid.para.kind));
        for (n, byte) in signs(&s.laid.para.text) {
            let Some((line, a, b)) = s.laid.spans(byte..byte + NOTE.len_utf8()).next() else { continue };
            let y = at.y + line.y + base;
            let rect = Rect::from_min_max(
                pos2(at.x + a - 2.0, y - size * 1.05),
                pos2(at.x + b + 2.0, y - size * 0.05),
            );
            let inner = Inner { para: s.at.para, part: Part::Note(n) };
            let r = ui.interact(rect, id.with(("sign", scene, s.at.para, n)), Sense::click());
            let label = tr!("Footnote {n}", n = number(first + n));
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
            let open = self.inner.as_ref().is_some_and(|c| (c.scene, c.at) == (scene, inner));
            if open || r.hovered() {
                ui.painter().rect_filled(rect.expand2(eframe::egui::vec2(1.0, 0.0)), 3.0, cx.theme.selection);
            }
            if self.is_inside() {
                self.covered.push(rect);
            }
            let r = r.on_hover_cursor(CursorIcon::PointingHand);
            if r.clicked() {
                let count = |cx: &Cx| cx.book.text(scene).map_or(0, |t| t.para(s.at.para).notes.len());
                let (before, closed) = (count(cx), self.inner.as_ref().map(|c| c.at));
                self.close_child(cx);
                // An empty one in front of it went away.
                let gone = count(cx) < before && closed.is_some_and(|c| c < inner);
                let part = Part::Note(n - usize::from(gone));
                self.open_end(cx, scene, Inner { part, ..inner });
                ui.ctx().request_repaint();
            } else if !open && !is_copy(cx.book) {
                r.on_hover_ui(|ui| {
                    ui.set_max_width(360.0);
                    let words = s.laid.para.notes.get(n).map(|t| t.plain()).unwrap_or_default();
                    ui.label(widgets::text(words, 13.0, 400.0, cx.theme.text));
                });
            }
        }
    }

    /// Where the lines with the sentence of a footnote are, and its number. Beyond the window it is
    /// the edge she would scroll over.
    pub(super) fn sign_place(
        &mut self,
        cx: &Cx,
        text: usize,
        note: Inner,
        origin: Pos2,
    ) -> Option<(Rect, String)> {
        let Part::Note(n) = note.part else { return None };
        let at = At { text, para: note.para };
        let first = self.flow.slot(at)?.note;
        let number = number(first + n);
        let Some(s) = self.flow.shown.iter().find(|s| s.at == at) else {
            let above = self.flow.shown.first().is_some_and(|s| at < s.at);
            let y = if above { -1e4 } else { 1e4 };
            return Some((Rect::from_min_size(pos2(origin.x, y), Default::default()), number));
        };
        let sign = cx.book.text(self.flow.pieces[text].at)?.sign_of(note)?;
        let words = &s.laid.para.text;
        let ends = |c: char| matches!(c, '.' | '!' | '?' | '…' | '。' | '！' | '？' | '؟' | '।');
        let from = words[..sign.byte].trim_end_matches(ends).rfind(ends).map_or(0, |i| i + 1);
        let from = (from..=sign.byte).find(|i| words.is_char_boundary(*i))?;
        let to = match words[..sign.byte].ends_with(ends) {
            true => sign.byte,
            false => words[sign.byte..].find(ends).map_or(words.len(), |i| sign.byte + i),
        };
        let (line, x) = s.laid.caret(sign.byte, false);
        // A sentence over many lines is too much to keep in sight.
        let first = s.laid.caret(from, false).0.max(line.saturating_sub(4));
        let last = s.laid.caret(to, true).0.min(line + 4);
        let y = |line: usize| origin.y + s.y + s.laid.lines[line].y;
        let x = origin.x + x;
        Some((Rect::from_min_max(pos2(x, y(first)), pos2(x, y(last) + s.laid.line_height)), number))
    }

    /// The button of the toolbar and the shortcut do the same.
    pub fn can(&self, action: Action) -> bool {
        let scene = self.cursor.is_some_and(|c| matches!(c.text, TextRef::Scene(_)));
        match action {
            Action::Footnote | Action::Table(..) => scene && self.inner.is_none(),
            Action::SceneBreak | Action::Image(_) => self.inner.is_none(),
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{Format, Language, Para};

    #[test]
    fn numbers_go_through_a_chapter_as_in_the_book() {
        let mut b = Book::new("", "", Language::Turkish);
        let volume = b.first();
        let one = b.children(volume)[0];
        let part = b.add_node(volume, 9, NodeKind::Part, "").unwrap();
        let two = b.add_node(part, 0, NodeKind::Chapter, "").unwrap();
        let mut scene = |parent, notes: usize| {
            let id = b.add_node(parent, usize::MAX, NodeKind::Scene, "").unwrap();
            let mut p = Para::plain("ş");
            (0..notes).for_each(|_| p.push_note(Arc::new("ğ".into()), Format::default()));
            b.node_mut(id).text = vec![p].into();
            id
        };
        let (a, hidden, c) = (scene(one, 2), scene(one, 3), scene(one, 1));
        let (d, e) = (scene(two, 1), scene(two, 1));
        let (loose, after) = (scene(part, 2), scene(part, 1));
        b.node_mut(hidden).exclude = true;
        let texts = [a, hidden, c, d, e, loose, after].map(TextRef::Scene);
        assert_eq!(first_numbers(&b, &texts), [1, 3, 3, 1, 2, 1, 3]);
    }
}
