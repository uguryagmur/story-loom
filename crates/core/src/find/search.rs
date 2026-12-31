//! Which letters count as the same, and where a wanted text stands in another one.

use super::Query;
use crate::lang::{composed, greek_base, lower_char, words::is_unspaced};
use crate::{Language, NOTE, Text};
use std::ops::Range;
use unicode_normalization::char::decompose_canonical;
use unicode_segmentation::UnicodeSegmentation;

pub(crate) struct Search {
    /// The wanted text as [`Search::same`] writes it.
    chars: Vec<char>,
    /// Which of the common characters a match can begin with: most of a text is passed over by this.
    begins: [bool; 128],
    match_case: bool,
    /// The query has no letter that [`plain`] knows, so that "strasse" finds "Straße", but "ß" only "ß".
    plain: bool,
    whole_word: bool,
    lang: Language,
}

/// Stands for no character: signs of footnotes and vowel signs do not count.
const NONE: char = '\0';

/// The letters one looks for when "ß" or "έ" is too hard to type.
fn plain(lang: Language, c: char) -> Option<[char; 2]> {
    match (lang, c) {
        (Language::German, 'ß' | 'ẞ') => Some(['s', 's']),
        (Language::French, 'œ' | 'Œ') => Some(['o', 'e']),
        (Language::French, 'æ' | 'Æ') => Some(['a', 'e']),
        (Language::Russian, 'ё' | 'Ё') => Some(['е', NONE]),
        (Language::Greek, _) => Some(greek_base(c)).filter(|b| *b != c).map(|b| [lower_char(lang, b), NONE]),
        _ => None,
    }
}

/// Half-width katakana from U+FF61 on.
const FULL_WIDTH: &str = "。「」、・ヲァィゥェォャュョッーアイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワン\u{3099}\u{309a}";

impl Search {
    pub fn new(query: &Query, lang: Language) -> Self {
        let text = composed(&query.text);
        let plain = !query.match_case && text.chars().all(|c| plain(lang, c).is_none());
        // Where words have no spaces between them, nobody can tell a whole one.
        let whole_word = query.whole_word && lang.spaced();
        let mut s = Self {
            chars: vec![],
            begins: [false; 128],
            match_case: query.match_case,
            plain,
            whole_word,
            lang,
        };
        let wanted = text.chars().filter(|c| !s.is_optional(*c));
        s.chars = wanted.flat_map(|c| s.same(c)).filter(|c| *c != NONE).collect();
        s.begins = std::array::from_fn(|i| s.begins(char::from(i as u8)));
        s
    }

    /// French has narrow spaces inside its quotation marks and before "!", which few people type.
    fn is_optional(&self, c: char) -> bool {
        self.lang == Language::French && matches!(c, '\u{a0}' | '\u{202f}')
    }

    /// One form for all characters that count as equal; a few of them are two letters.
    fn same(&self, c: char) -> [char; 2] {
        let one = match c {
            _ if c.is_ascii() => match self.match_case {
                true => c,
                false => lower_char(self.lang, c),
            },
            NOTE => NONE,
            '‘' | '’' | '‚' | '‛' | 'ʼ' | '‹' | '›' | '『' | '』' => '\'',
            '“' | '”' | '„' | '‟' | '«' | '»' | '「' | '」' | '〝' | '〞' | '〟' => '"',
            '\u{a0}' | '\u{202f}' | '\u{3000}' => ' ',
            // Vowel signs, the long line inside words, and signs for the direction of writing.
            '\u{610}'..='\u{61a}' | '\u{640}' | '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{6d6}'..='\u{6dc}' => {
                NONE
            }
            '\u{200e}' | '\u{200f}' | '\u{61c}' => NONE,
            // Whether Hindi letters melt into one is up to who types them.
            '\u{200c}' | '\u{200d}' if self.lang == Language::Hindi => NONE,
            'أ' | 'إ' | 'آ' | 'ٱ' if !self.match_case => 'ا',
            'ى' | 'ی' if !self.match_case => 'ي',
            'ς' if !self.match_case => 'σ',
            // Kana with a sound mark become two, as half-width ones are written; so do Hindi letters
            // with a dot, which have two spellings.
            '\u{304c}'..='\u{30fe}' | '\u{958}'..='\u{95f}' => return parts(c),
            '\u{ff01}'..='\u{ff5e}' => {
                return self.same(char::from_u32(c as u32 - 0xfee0).unwrap_or(c));
            }
            '\u{ff61}'..='\u{ff9f}' => {
                let full = FULL_WIDTH.chars().nth(c as usize - 0xff61).unwrap_or(c);
                return self.same(full);
            }
            _ => match plain(self.lang, c).filter(|_| self.plain) {
                Some(letters) => return letters,
                None if self.match_case => c,
                None => lower_char(self.lang, c),
            },
        };
        [one, NONE]
    }

    fn begins(&self, c: char) -> bool {
        self.chars.first() == Some(&self.same(c)[0])
    }

    fn next(&self, text: &str, from: usize) -> Option<Range<usize>> {
        text[from..].char_indices().find_map(|(i, c)| {
            let start = from + i;
            let begins = self.begins.get(c as usize).copied().unwrap_or_else(|| self.begins(c));
            begins.then(|| self.end(&text[start..]))?.map(|len| start..start + len)
        })
    }

    /// How long the match at the start of `text` is, if there is one.
    fn end(&self, text: &str) -> Option<usize> {
        let mut wanted = self.chars.iter().copied().peekable();
        let mut end = 0;
        for (i, c) in text.char_indices() {
            let [one, two] = self.same(c);
            let Some(want) = wanted.peek().copied() else {
                match c {
                    // It makes another letter of the last one: ｶ and ﾞ are ガ, ड and its dot are ड़.
                    _ if matches!(one, '\u{3099}' | '\u{309a}' | '\u{93c}') => return None,
                    // Vowel signs belong to the letter before them.
                    _ if one == NONE && c != NOTE => end = i + c.len_utf8(),
                    _ => break,
                }
                continue;
            };
            if one == NONE || (one != want && self.is_optional(c)) {
                continue;
            }
            wanted.next_if_eq(&one)?;
            if two != NONE {
                wanted.next_if_eq(&two)?;
            }
            end = i + c.len_utf8();
        }
        wanted.peek().is_none().then_some(end)
    }

    /// Whether the wanted text is somewhere in this one.
    pub fn is_in(&self, text: &str) -> bool {
        self.next(text, 0).is_some()
    }
    /// Whether it is in this text, its footnotes or its tables.
    pub fn is_in_text(&self, text: &Text) -> bool {
        text.paras().iter().any(|p| self.is_in(&p.text) || p.inners().any(|(_, t)| self.is_in_text(t)))
    }

    /// All places in one paragraph.
    pub fn all(&self, text: &str) -> Vec<Range<usize>> {
        let mut out = vec![];
        let mut limits = None;
        let mut from = 0;
        while let Some(m) = self.next(text, from) {
            if self.whole_word {
                let limits = limits.get_or_insert_with(|| word_limits(text));
                if !self.is_word(text, &m, limits) {
                    from = m.start + text[m.start..].chars().next().map_or(1, char::len_utf8);
                    continue;
                }
            }
            from = m.end;
            out.push(m);
        }
        out
    }

    fn is_word(&self, text: &str, m: &Range<usize>, limits: &[usize]) -> bool {
        let limit = |at| limits.binary_search(&at).is_ok();
        (limit(m.start) || self.follows_article(&text[..m.start]))
            && (limit(m.end) || self.has_ending(&text[m.end..]))
    }

    fn is_apostrophe(&self, c: char) -> bool {
        self.same(c)[0] == '\''
    }
    /// "l’" and "d’" are words of their own: l’homme, dell’arte, d’água.
    fn follows_article(&self, before: &str) -> bool {
        matches!(self.lang, Language::French | Language::Italian | Language::Portuguese)
            && before.chars().next_back().is_some_and(|c| self.is_apostrophe(c))
    }
    /// Whether what comes after a word is only its ending: İstanbul’da, Emma’s, Kennedy’ego, EU:n.
    fn has_ending(&self, after: &str) -> bool {
        use Language::*;
        let mut after = after.chars();
        let Some(c) = after.next() else { return false };
        match self.lang {
            Turkish | Polish | French | Italian | Portuguese => self.is_apostrophe(c),
            Finnish => c == ':' || self.is_apostrophe(c),
            Swedish => c == ':',
            EnglishUs | EnglishUk | German | Dutch => {
                self.is_apostrophe(c)
                    && matches!(after.next(), Some('s' | 'S'))
                    && !after.next().is_some_and(char::is_alphanumeric)
            }
            _ => false,
        }
    }
}

fn parts(c: char) -> [char; 2] {
    let (mut out, mut n) = ([NONE; 2], 0);
    decompose_canonical(c, |part| {
        if let Some(place) = out.get_mut(n) {
            *place = part;
        }
        n += 1;
    });
    out
}

/// Where words begin and end. Chinese and Japanese ones inside other texts can end anywhere.
fn word_limits(text: &str) -> Vec<usize> {
    let mut out = Vec::with_capacity(text.len() / 3);
    for (start, word) in text.split_word_bound_indices() {
        match is_unspaced(word) {
            true => out.extend(word.char_indices().map(|(i, _)| start + i)),
            false => out.push(start),
        }
    }
    out.push(text.len());
    out
}

#[cfg(test)]
mod tests;
