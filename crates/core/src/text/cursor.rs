//! Moving through a text: by characters as the author sees them, and by words.

use crate::{Pos, Text, lang::words::words};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

impl Text {
    pub fn next(&self, pos: Pos) -> Pos {
        let pos = self.clamp(pos);
        match self.para(pos.para).text[pos.byte..].graphemes(true).next() {
            Some(g) => Pos::new(pos.para, pos.byte + g.len()),
            None if pos.para + 1 < self.paras.len() => Pos::new(pos.para + 1, 0),
            None => pos,
        }
    }
    pub fn prev(&self, pos: Pos) -> Pos {
        let pos = self.clamp(pos);
        match self.para(pos.para).text[..pos.byte].graphemes(true).next_back() {
            Some(g) => Pos::new(pos.para, pos.byte - g.len()),
            None if pos.para > 0 => Pos::new(pos.para - 1, self.paras[pos.para - 1].text.len()),
            None => pos,
        }
    }
    /// End of the current or next word.
    pub fn next_word(&self, pos: Pos) -> Pos {
        let pos = self.clamp(pos);
        let text = &self.para(pos.para).text;
        if pos.byte == text.len() {
            return self.next(pos);
        }
        let end = words(text).map(|(i, w)| i + w.len()).find(|&e| e > pos.byte);
        Pos::new(pos.para, end.unwrap_or(text.len()))
    }
    /// Start of the current or previous word.
    pub fn prev_word(&self, pos: Pos) -> Pos {
        let pos = self.clamp(pos);
        if pos.byte == 0 {
            return self.prev(pos);
        }
        let text = &self.para(pos.para).text;
        let start = words(text).map(|(i, _)| i).take_while(|&i| i < pos.byte).last();
        Pos::new(pos.para, start.unwrap_or(0))
    }
    /// The word around a position, or an empty range.
    pub fn word_at(&self, pos: Pos) -> Range<Pos> {
        let pos = self.clamp(pos);
        let text = &self.para(pos.para).text;
        let word = words(text).find(|(i, w)| *i <= pos.byte && pos.byte <= i + w.len());
        let (s, e) = word.map_or((pos.byte, pos.byte), |(i, w)| (i, i + w.len()));
        Pos::new(pos.para, s)..Pos::new(pos.para, e)
    }
}
