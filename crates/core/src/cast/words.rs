//! A paragraph as words that know their sentence and whether somebody is speaking.

use super::lists::Lists;
use crate::{Language, lang};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug)]
pub struct Word<'a> {
    pub at: usize,
    /// Without what follows an apostrophe: "Elif" of "Elif’in".
    pub stem: &'a str,
    pub tail: &'a str,
    /// What stands between the word before and this one.
    pub gap: &'a str,
    pub sentence: usize,
    /// The first of its sentence: its capital says nothing.
    pub first: bool,
    pub spoken: bool,
}

impl Word<'_> {
    pub fn capital(&self) -> bool {
        self.stem.chars().next().is_some_and(char::is_uppercase)
    }
    pub fn is(&self, language: Language, list: &[&str]) -> bool {
        let word = lang::lower(language, self.stem);
        list.contains(&word.as_str())
    }
    pub fn end(&self) -> usize {
        self.at + self.stem.len() + if self.tail.is_empty() { 0 } else { self.tail.len() + 1 }
    }
}

/// Whether the speech opens (`Some(true)`) or closes with this sign, if it does either.
fn quote(c: char, open: bool, before: Option<char>, after: Option<char>) -> Option<bool> {
    let letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    match c {
        '“' | '„' => Some(c == '„' || !open),
        '”' | '»' => Some(false),
        '«' => Some(true),
        '"' => Some(!open),
        '‘' if !letter(before) => Some(true),
        '’' if open && !letter(after) => Some(false),
        _ => None,
    }
}

pub fn words<'a>(text: &'a str, language: Language, lists: Option<&Lists>) -> Vec<Word<'a>> {
    let mut out: Vec<Word> = vec![];
    let mut spoken = false;
    // "– Come in, said Elif": where the speech ends cannot be told.
    let dash = text.trim_start().starts_with(['–', '—', '-']);
    let (mut end, mut sentence, mut first) = (0, 0, true);
    for (at, word) in text.unicode_word_indices() {
        let gap = &text[end..at];
        let title = out.last().is_some_and(|w| lists.is_some_and(|l| w.is(language, l.titles)));
        for (i, c) in gap.char_indices() {
            let before = text[..end + i].chars().next_back();
            let after = text[end + i + c.len_utf8()..].chars().next();
            if let Some(opens) = quote(c, spoken, before, after) {
                spoken = opens;
                if opens {
                    first = true;
                }
            }
            if matches!(c, '.' | '!' | '?' | '…' | ':' | '。' | '！' | '？' | ';') && !(c == '.' && title)
            {
                first = true;
            }
        }
        if first && !out.is_empty() {
            sentence += 1;
        }
        let (stem, tail) = match word.char_indices().find(|(_, c)| matches!(c, '\'' | '’')) {
            Some((i, c)) => (&word[..i], &word[i + c.len_utf8()..]),
            None => (word, ""),
        };
        out.push(Word { at, stem, tail, gap, sentence, first, spoken: spoken || dash });
        (end, first) = (at + word.len(), false);
    }
    out
}

/// The sentence around a word, for the author to read.
pub fn sentence(text: &str, words: &[Word], i: usize) -> Range<usize> {
    let this = words[i].sentence;
    let start = words.iter().find(|w| w.sentence == this).map_or(0, |w| w.at);
    let next = words.iter().find(|w| w.sentence > this);
    let last = words.iter().rfind(|w| w.sentence == this).map_or(text.len(), Word::end);
    let end = next.map_or(text.len(), |w| w.at);
    let closing = text[last..end].find(['“', '«', '„', '‘']).map_or(end, |i| last + i);
    start..closing
}
