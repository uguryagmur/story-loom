//! Selected words that are carried to another place with the mouse.

use super::{
    Cursor, Editor,
    breaks::stands_alone,
    edit, is_copy,
    selection::{Part, join},
};
use crate::cx::Cx;
use crate::i18n::msg;
use eframe::egui::{CursorIcon, Modifiers, Pos2, Ui};
use loom_core::{Format, Pos, Text, TextRef};
use std::ops::Range;

/// How far the mouse moves before it is no longer a click.
const SLIP: f32 = 4.0;

pub struct Carry {
    pub pressed: Pos2,
    /// Where the words would go; `None` until the mouse has moved.
    pub to: Option<Cursor>,
}

impl Carry {
    pub fn new(pressed: Pos2) -> Self {
        Self { pressed, to: None }
    }
    pub fn begins(&self, pointer: Pos2) -> bool {
        self.to.is_some() || self.pressed.distance(pointer) > SLIP
    }
}

/// On a Mac, Option leaves the words where they were and drops a copy; elsewhere it is Ctrl.
pub fn copies(ui: &Ui, m: Modifiers) -> bool {
    if ui.ctx().os().is_mac() { m.alt } else { m.ctrl }
}

impl Editor {
    pub(super) fn carry_icon(&self, ui: &Ui) {
        if self.carry.as_ref().is_some_and(|c| c.to.is_some()) {
            ui.ctx().set_cursor_icon(if copies(ui, ui.input(|i| i.modifiers)) {
                CursorIcon::Copy
            } else {
                CursorIcon::Grabbing
            });
        }
    }

    /// Moves or copies the selection to `to` and selects it there.
    pub(super) fn drop_at(&mut self, cx: &mut Cx, to: Cursor, copy: bool) {
        if is_copy(cx.book) {
            return;
        }
        let parts = self.parts(cx.book);
        let Some([start, end]) = self.edges() else { return };
        if !copy && (self.is_selected(to.text, to.head) || (to.text, to.head) == end || start == end) {
            return;
        }
        let mut words = join(cx.book, &parts);
        if copy {
            // A comment belongs to one place.
            words.change_comments(&|_| None);
        }
        let Some(mut target) = cx.book.text(to.text).cloned() else { return };
        let mut texts: Vec<(TextRef, Text)> = vec![];
        let mut here = None;
        let whole = |(at, r): &Part| cx.book.text(*at).is_some_and(|t| is_whole(t, r));
        let whole = parts.iter().filter(|p| !p.1.is_empty()).all(whole);
        for (at, range) in parts.into_iter().filter(|_| !copy) {
            if at == to.text {
                here = Some(range);
            } else if let Some(mut text) = cx.book.text(at).cloned() {
                let range = gap(&text, range);
                edit::delete(&mut text, range);
                texts.push((at, text));
            }
        }
        let spot = target.clamp(to.head);
        let at = place(&mut target, spot, &words, whole, here);
        let cursor = Cursor { from: to.text, anchor: at.start, ..Cursor::at(to.text, at.end) };
        texts.push((to.text, target));
        self.commit(cx, if copy { msg!("copy text") } else { msg!("move text") }, false, texts, cursor);
    }
}

/// Puts words into a text and takes them away at `from`. Returns where they are then.
fn place(t: &mut Text, to: Pos, words: &Text, whole: bool, from: Option<Range<Pos>>) -> Range<Pos> {
    // The later change comes first, so that it does not move the place of the other one.
    if let Some(from) = from.clone().filter(|f| to <= f.start) {
        let wide = gap(t, from.clone());
        edit::delete(t, if to <= wide.start { wide } else { from });
        return put(t, to, words, whole);
    }
    let there = put(t, to, words, whole);
    let Some(from) = from else { return there };
    // Counted from the end, places behind a change stay the same.
    let back = |t: &Text, p: Pos| (t.paras().len() - p.para, t.para(p.para).text.len() - p.byte);
    let (start, end) = (back(t, there.start), back(t, there.end));
    let wide = gap(t, from.clone());
    edit::delete(t, if wide.end <= to { wide } else { from });
    let forth = |(para, byte): (usize, usize)| {
        let para = t.paras().len().saturating_sub(para);
        t.clamp(Pos::new(para, t.paras().get(para).map_or(0, |p| p.text.len().saturating_sub(byte))))
    };
    forth(start)..forth(end)
}

fn around(t: &Text, at: Pos) -> (Option<char>, Option<char>) {
    let (before, after) = t.para(at.para).text.split_at(at.byte);
    (before.chars().next_back(), after.chars().next())
}
fn in_word(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_alphanumeric() && !stands_alone(c))
}

/// Whether a range begins and ends with whole words.
fn is_whole(t: &Text, r: &Range<Pos>) -> bool {
    let cut = |at| matches!(around(t, at), (a, b) if in_word(a) && in_word(b));
    !cut(r.start) && !cut(r.end)
}

/// The words with the space that would be left over without them.
fn gap(t: &Text, range: Range<Pos>) -> Range<Pos> {
    let Range { start, end } = range;
    let words = start.para == end.para && in_word(around(t, start).1) && is_whole(t, &(start..end));
    let (before, after) = (around(t, start).0, around(t, end).1);
    if !words {
        start..end
    } else if after == Some(' ') && matches!(before, None | Some(' ')) {
        start..t.next(end)
    } else if before == Some(' ') {
        t.prev(start)..end
    } else {
        start..end
    }
}

/// Inserts words with a space where they would grow together with others.
fn put(t: &mut Text, at: Pos, words: &Text, whole: bool) -> Range<Pos> {
    let mut words = words.clone();
    let (first, last) = (around(&words, words.start()).1, around(&words, words.end()).0);
    // Beside a picture, table or break only words find room in the caption.
    let below = t.para(at.para).is_block() && !edit::fits_caption(t.para(at.para), &words);
    let (before, after) = if below { (None, None) } else { around(t, at) };
    let mut start = if below { Pos::new(at.para + 1, 0) } else { at };
    let closing = |c: char| {
        matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | '…' | '”' | '’' | ')' | '»' | '،' | '؛' | '؟' | '।')
    };
    if whole && in_word(first) && (in_word(before) || before.is_some_and(closing)) {
        words.insert(words.start()..words.start(), " ", Format::default());
        start.byte += 1;
    }
    let last_word = in_word(last) || last.is_some_and(closing);
    let space = whole && last_word && in_word(after);
    if space {
        words.insert(words.end()..words.end(), " ", Format::default());
    }
    let mut end = edit::paste(t, at..at, &words);
    if space {
        end = t.prev(end);
    }
    t.clamp(start)..end
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{AssetId, Para, ParaKind};

    /// Moves the first `words` in `text` to `|`.
    fn moved(text: &str, words: &str) -> (String, String) {
        let to = text.find('|').expect("a place to go");
        let text = text.replace('|', "");
        let from = text.find(words).expect("the words");
        let pos = |byte: usize| {
            let para = text[..byte].matches('\n').count();
            Pos::new(para, byte - text[..byte].rfind('\n').map_or(0, |i| i + 1))
        };
        let mut t = Text::from(text.as_str());
        let from = pos(from)..pos(from + words.len());
        let (carried, whole) = (t.slice(from.clone()), is_whole(&t, &from));
        let at = place(&mut t, pos(to), &carried, whole, Some(from));
        t.check();
        (t.plain(), t.slice(at).plain())
    }

    #[test]
    fn words_move_with_their_spaces() {
        let is = |text, words, new: &str| assert_eq!(moved(text, words), (new.into(), words.into()));
        is("Ela dün |adaya gitti.", "Ela", "dün Ela adaya gitti.");
        is("Ela |dün adaya gitti.", "gitti", "Ela gitti dün adaya.");
        is("Ela dün gitti|.", "dün", "Ela gitti dün.");
        is("Işık söndü.\nGece| çöktü.", "söndü", "Işık.\nGece söndü çöktü.");
        is("|Işık söndü.\nGece çöktü.", "Gece", "Gece Işık söndü.\nçöktü.");
        is("Kar|anlık", "lık", "Karlıkan");
        is("bir\niki\nüç|", "bir\niki\n", "üç bir\niki\n");
    }

    #[test]
    fn what_goes_below_a_picture_is_selected_without_it() {
        let picture = Para::of(ParaKind::Image(AssetId(7)), "Old house");
        let mut t: Text = vec![picture.clone(), Para::plain("end")].into();
        let at = put(&mut t, Pos::new(0, 3), &"one\ntwo".into(), true);
        assert_eq!((t.plain().as_str(), t.para(0)), ("Old house\none\ntwo\nend", &picture));
        assert_eq!(t.slice(at).plain(), "one\ntwo");
        // A single line goes into the caption.
        let at = put(&mut t, Pos::new(0, 3), &"red".into(), true);
        assert_eq!((t.para(0).text.as_str(), t.slice(at).plain().as_str()), ("Old red house", "red"));
    }
}
