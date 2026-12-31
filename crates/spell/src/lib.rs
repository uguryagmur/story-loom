//! Offline spell checking for Turkish and English.

mod dawg;
mod letters;
mod lexicon;
mod suffix;
mod suggest;
mod words;

use letters::{is_apostrophe, is_latin, letters, lower_char};
use lexicon::Lexicon;
use loom_core::Language;
use std::ops::Range;
use words::Shape;

/// Cheap to create: the dictionaries are read straight from the program file.
pub struct Speller {
    lang: Language,
    own: Lexicon,
    /// Lends its proper names: a Turkish novel may have a Mary, an English one a Zeynep.
    other: Lexicon,
}

/// Names of institutions and the like, up to this many capitals, are not checked.
const SHORT_CAPITALS: usize = 4;
/// No real word with endings is longer; broken input can be.
const LONGEST: usize = 60;

impl Speller {
    pub fn new(lang: Language) -> Self {
        let other = match lang {
            Language::Turkish => Language::EnglishUs,
            Language::EnglishUs | Language::EnglishUk => Language::Turkish,
        };
        Self { lang, own: Lexicon::new(lang), other: Lexicon::new(other) }
    }

    pub fn language(&self) -> Language {
        self.lang
    }

    /// Whether a single word is spelled correctly.
    pub fn check(&self, word: &str) -> bool {
        self.misspelled(word, &|_| false).is_empty()
    }

    /// Byte ranges of the misspelled words of a paragraph. `known` accepts extra words
    /// (the book's dictionary and character names) in any upper or lower case.
    ///
    /// Of a word with an apostrophe only the part before it is reported if that part is unknown,
    /// so that the author can add the name itself to the dictionary.
    pub fn misspelled(&self, text: &str, known: &dyn Fn(&str) -> bool) -> Vec<Range<usize>> {
        let mut out = vec![];
        for group in words::groups(text) {
            let from = out.len();
            for (i, range) in group.iter().enumerate() {
                let next = group.get(i + 1).map(|r| &text[r.clone()]);
                if next.is_some_and(|next| self.stutters(&text[range.clone()], next)) {
                    continue;
                }
                if let Some(bad) = self.wrong_part(text, range, known) {
                    out.push(bad);
                }
            }
            if out.len() > from
                && let [first, .., last] = &group[..]
            {
                let joined: Vec<char> = letters(&text[first.start..last.end]);
                let joined: Vec<char> = joined.into_iter().filter(|&c| !words::is_hyphen(c)).collect();
                if self.accepts(&joined) || known(&text[first.start..last.end]) {
                    out.truncate(from);
                }
            }
        }
        out
    }

    /// "Gi-git", "wh-what".
    fn stutters(&self, part: &str, next: &str) -> bool {
        let lower =
            |s: &str| -> Vec<char> { letters(s).into_iter().map(|c| lower_char(self.lang, c)).collect() };
        let part = lower(part);
        part.len() <= 3 && lower(next).starts_with(&part)
    }

    fn wrong_part(
        &self,
        text: &str,
        range: &Range<usize>,
        known: &dyn Fn(&str) -> bool,
    ) -> Option<Range<usize>> {
        let word = &text[range.clone()];
        let raw = letters(word);
        let is_letter = |c: &char| *c == '\'' || c.is_alphabetic() && is_latin(*c);
        if raw.len() < 2 || !raw.iter().all(is_letter) || self.accepts(&raw) || known(word) {
            return None;
        }
        if self.lang != Language::Turkish && self.clipped(text, range, &raw) {
            return None;
        }
        if let Some((at, mark)) = word.char_indices().rfind(|&(_, c)| is_apostrophe(c)) {
            let name = &word[..at];
            let ending = letters(&word[at + mark.len_utf8()..]);
            let short = Shape::of(&letters(name));
            let is_known = known(name)
                || name.chars().count() == 1
                || (short == Shape::Upper && name.chars().count() <= SHORT_CAPITALS);
            if is_known {
                return (!self.ending_fits_name(&letters(name), &ending, true)).then(|| range.clone());
            }
            let base = letters(name);
            return Some(if self.accepts(&base) { range.clone() } else { range.start..range.start + at });
        }
        if Shape::of(&raw) == Shape::Upper && (raw.len() <= SHORT_CAPITALS || is_roman(&raw))
            || self.lang == Language::Turkish
                && raw.len() <= LONGEST
                && self.own.known_with_ending(word, known)
        {
            return None;
        }
        Some(range.clone())
    }

    /// 'tis, 'em, goin', o': letters left out in speech.
    fn clipped(&self, text: &str, range: &Range<usize>, raw: &[char]) -> bool {
        let lower = || raw.iter().map(|&c| lower_char(self.lang, c));
        let before = text[..range.start].chars().next_back().is_some_and(is_apostrophe);
        let after = text[range.end..].chars().next().is_some_and(is_apostrophe);
        before && self.own.contains(std::iter::once('\'').chain(lower()))
            || after
                && (self.own.contains(lower().chain(['\'']))
                    || raw.ends_with(&['i', 'n']) && self.own.contains(lower().chain(['g'])))
    }

    /// Checks one word, with or without an apostrophe, against the dictionaries only.
    fn accepts(&self, raw: &[char]) -> bool {
        if self.accepts_whole(raw) {
            return true;
        }
        raw.len() <= LONGEST
            && raw.iter().rposition(|&c| c == '\'').is_some_and(|at| {
                let (base, ending) = (&raw[..at], &raw[at + 1..]);
                at > 0 && self.accepts(base) && self.ending_fits_name(base, ending, false)
            })
    }

    fn accepts_whole(&self, raw: &[char]) -> bool {
        self.own.accepts(raw) || self.is_other_name(raw) || {
            let short = words::without_drawl(raw);
            short.iter().any(|raw| self.own.accepts(raw))
        }
    }

    fn is_other_name(&self, raw: &[char]) -> bool {
        self.other.is_name(raw)
            || self.lang == Language::Turkish && self.other.name_with_ending(raw, self.lang)
    }

    fn ending_fits_name(&self, name: &[char], ending: &[char], foreign: bool) -> bool {
        let ending: Vec<char> = ending.iter().map(|&c| lower_char(self.lang, c)).collect();
        let foreign = foreign || self.other.is_name(name) && !self.own.is_name(name);
        match self.lang {
            Language::Turkish => self.own.ending_fits_name(name, &ending, foreign),
            Language::EnglishUs | Language::EnglishUk => {
                matches!(ending.iter().collect::<String>().as_str(), "s" | "d" | "ll" | "ve" | "re")
            }
        }
    }
}

fn is_roman(word: &[char]) -> bool {
    word.iter().all(|c| matches!(c, 'I' | 'V' | 'X' | 'L' | 'C' | 'D' | 'M'))
}
