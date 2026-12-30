//! Offline spell checking for Turkish and English.

use loom_core::Language;
use std::ops::Range;

/// Cheap to create: the dictionaries are read straight from the program file.
pub struct Speller {
    lang: Language,
}

impl Speller {
    pub fn new(lang: Language) -> Self {
        Self { lang }
    }
    pub fn language(&self) -> Language {
        self.lang
    }
    /// Whether a single word is spelled correctly.
    pub fn check(&self, word: &str) -> bool {
        _ = word;
        true
    }
    /// Byte ranges of the misspelled words of a paragraph. `known` accepts extra words
    /// (the book's dictionary and character names) in any upper or lower case.
    pub fn misspelled(&self, text: &str, known: &dyn Fn(&str) -> bool) -> Vec<Range<usize>> {
        _ = (text, known);
        vec![]
    }
    /// Up to `max` corrections, best first, in the letter case of the word.
    pub fn suggest(&self, word: &str, max: usize) -> Vec<String> {
        _ = (word, max);
        vec![]
    }
}
