//! More Korean nouns than the Hunspell dictionary has.

use crate::{letters::spelled, lines};
use loom_core::Language;
use std::collections::HashSet;

/// Lines for the list of extra words: each noun with another one whose particles it takes. Those of
/// two syllables come first and apart, because so many of them are alike that they would crowd out
/// better corrections. The nouns
/// come from a list that was collected by a program, so nouns that look like a slip in a common
/// word are left out: an author gains more from the mark than from a rare word.
pub fn nouns(all: &str, known: &[(String, Vec<u32>)], reject: &str, common: &str) -> [String; 2] {
    let known: HashSet<&str> = known.iter().map(|(word, _)| word.as_str()).collect();
    let wrong: Vec<&str> = lines(reject).map(|(word, _)| word).collect();
    let common: HashSet<String> = lines(common).map(|(word, _)| letters(word)).collect();
    let near: HashSet<String> = common.iter().flat_map(|word| shorter(word)).collect();
    let is_slip =
        |word: &str| near.contains(word) || shorter(word).any(|w| near.contains(&w) || common.contains(&w));
    let good = |noun: &&str| {
        let (word, syllables) = (letters(noun), noun.chars().count());
        let is_whole = noun.chars().all(|c| matches!(c, '가'..='힣'));
        is_whole
            && syllables > 1
            && !known.contains(word.as_str())
            && !(syllables == 2 && is_slip(&word))
            && !wrong.iter().any(|w| noun.contains(w))
    };
    let (short, long): (Vec<_>, Vec<_>) = all.lines().filter(good).partition(|n| n.chars().count() == 2);
    [short, long].map(|nouns| nouns.iter().map(|noun| format!("{noun} {}\n", like(noun))).collect())
}

fn letters(word: &str) -> String {
    spelled(Language::Korean, word).into_iter().collect()
}

/// The word with one letter left out. Two words that share one of these differ in one letter.
fn shorter(word: &str) -> impl Iterator<Item = String> {
    word.char_indices().map(move |(at, c)| format!("{}{}", &word[..at], &word[at + c.len_utf8()..]))
}

/// The particles depend on the last letter: 사람은, 이불로, 나무는.
fn like(noun: &str) -> &'static str {
    match letters(noun).chars().last() {
        Some('\u{11af}') => "이불",
        Some('\u{11a8}'..='\u{11c2}') => "사람",
        _ => "나무",
    }
}
