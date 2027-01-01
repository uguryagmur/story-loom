//! Whether the one with a name does something here and now, and whether a place is where it happens.
//!
//! What is remembered, usual, or only wished for does not count.

use super::{lists::Lists, words::Word};
use crate::{Language, lang};

/// What the text says somebody does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    /// Says words that stand in the text.
    Speaks,
    /// A verb of the lists: somebody does this with body and voice.
    Acts,
    /// Something that the sea, the rain or a feeling could do as well, if the name is such a word.
    Vague,
}

/// Whether the words before this one, in its paragraph, lead into a memory, or its sentence tells
/// what was usual or long ago.
fn is_memory(words: &[Word], i: usize, language: Language, lists: &Lists) -> bool {
    let here = words[i].sentence;
    let told = |w: &&Word| !w.spoken;
    // "She thought of Nell. Nell climbed out of every window."
    let thought =
        |w: &[Word]| !w[0].spoken && w[0].stem == "thought" && matches!(w[1].stem, "of" | "about" | "back");
    if language != Language::Turkish && words[..i].windows(2).any(thought) {
        return true;
    }
    words[..i].iter().filter(told).any(|w| w.is(language, lists.memory))
        || words[i..]
            .iter()
            .take_while(|w| w.sentence == here)
            .filter(told)
            .any(|w| w.is(language, lists.memory))
        || around(words, i).filter(told).any(|w| w.is(language, lists.usual))
}

fn around<'a, 'b>(words: &'b [Word<'a>], i: usize) -> impl Iterator<Item = &'b Word<'a>> {
    let here = words[i].sentence;
    let start = words[..i].iter().rposition(|w| w.sentence != here).map_or(0, |n| n + 1);
    words[start..].iter().take_while(move |w| w.sentence == here)
}

fn closes_speech(gap: &str) -> bool {
    gap.contains(['”', '"', '»', '’', '“'])
}

pub fn deed(
    words: &[Word],
    mut from: usize,
    mut to: usize,
    language: Language,
    lists: &Lists,
) -> Option<Deed> {
    // “Come,” said Mrs. Whitlock.
    while from > 0 && words[from - 1].capital() && words[from - 1].is(language, lists.titles) {
        from -= 1;
    }
    let first = &words[from];
    if first.spoken || !words[to - 1].tail.is_empty() || is_memory(words, from, language, lists) {
        return None;
    }
    let same = |w: &&Word| w.sentence == first.sentence && !w.spoken;
    // “Come,” said Elif. But: She said Elif was ill.
    let speech = from.checked_sub(1).map(|i| &words[i]).filter(same);
    if speech.is_some_and(|w| w.is(language, lists.speech)) && first.gap == " " {
        let as_he = from.checked_sub(2).map(|i| &words[i]).filter(|w| w.is(language, &["diye"]));
        return [speech, as_he].into_iter().flatten().any(|w| closes_speech(w.gap)).then_some(Deed::Speaks);
    }
    let turkish = language == Language::Turkish;
    if turkish && words.get(to).is_some_and(|w| w.gap == " " && w.is(language, lists.titles_after)) {
        if !words[to].tail.is_empty() {
            return None;
        }
        to += 1;
    }
    // "Near Elif stood a lamp": only at the start, or behind a comma, she is the one who does it.
    let before = from.checked_sub(1).map(|i| &words[i]).filter(same);
    if !(first.first || first.gap.contains(',') || before.is_some_and(|w| w.is(language, lists.joins))) {
        return None;
    }
    let rest: Vec<&Word> = words[to..].iter().take_while(same).collect();
    match turkish {
        true => turkish_deed(&rest, lists),
        false => english_deed(&rest, language, lists, closes_speech(first.gap)),
    }
}

fn english_deed(rest: &[&Word], language: Language, lists: &Lists, quoted: bool) -> Option<Deed> {
    let skip = usize::from(rest.first().is_some_and(|w| w.stem.ends_with("ly")));
    let verb = rest.get(skip).filter(|w| w.gap == " " && !w.capital() && !w.is(language, lists.far))?;
    if quoted && verb.is(language, lists.speech) {
        Some(Deed::Speaks)
    } else if verb.is(language, lists.acts) {
        Some(Deed::Acts)
    } else {
        (verb.stem.len() > 4 && verb.stem.ends_with("ed")).then_some(Deed::Vague)
    }
}

/// In Turkish the verb ends the clause, and the one who does it stands bare at its start.
fn turkish_deed(rest: &[&Word], lists: &Lists) -> Option<Deed> {
    const NOBODY: [&str; 9] =
        ["gibi", "için", "kadar", "hakkında", "değil", "yok", "diye", "ailesi", "ailesinin"];
    let after = rest.first()?;
    if after.capital() || !matches!(after.gap, " " | ", ") || after.is(Language::Turkish, &NOBODY) {
        return None;
    }
    for (i, w) in rest.iter().enumerate() {
        // "Elif gelince Kerem sustu": somebody else does it.
        if w.capital() && w.tail.is_empty() {
            return None;
        }
        let next = rest.get(i + 1);
        let ends =
            next.is_none_or(|n| n.gap.contains(',') || n.is(Language::Turkish, &["ve", "ama", "sonra"]));
        if let Some(stem) = did(w, lists).filter(|_| ends) {
            return Some(if lists.nature.contains(&stem) { Deed::Vague } else { Deed::Acts });
        }
    }
    None
}

/// The stem of a verb that says what somebody did or is doing. "Giderdi", "gitmişti" and "gitmedi"
/// say something else, and "yorgundu" is no verb.
fn did(w: &Word, lists: &Lists) -> Option<&'static str> {
    if !w.tail.is_empty() {
        return None;
    }
    let word = lang::lower(Language::Turkish, w.stem);
    let known = |stem: &str| lists.acts.iter().find(|a| **a == stem).copied();
    const PAST: [&str; 8] = ["dı", "di", "du", "dü", "tı", "ti", "tu", "tü"];
    if let Some(going) = word.strip_suffix("du").unwrap_or(&word).strip_suffix("yor") {
        // "bekliyor" of "bekle", "gidiyor" of "git", "bakıyor" of "bak"
        let stem = going.strip_suffix(['ı', 'i', 'u', 'ü'])?;
        let hard = stem.strip_suffix('d').map(|s| format!("{s}t"));
        let long = ["a", "e", "ı", "i", "u", "ü"].iter().find_map(|v| known(&format!("{stem}{v}")));
        return known(stem).or_else(|| hard.and_then(|s| known(&s))).or(long);
    }
    PAST.iter().find_map(|e| word.strip_suffix(e)).and_then(known)
}

/// Whether the name stands where that of a place does: "in Salt Harbour", "Kadıköy’de".
pub fn is_inside(words: &[Word], from: usize, to: usize, language: Language, lists: &Lists) -> bool {
    if language == Language::Turkish {
        return matches!(
            words[to - 1].tail,
            "de" | "da" | "te" | "ta" | "nde" | "nda" | "deki" | "daki" | "teki" | "taki"
        );
    }
    // "He looked at Rose" is about no place.
    words[to - 1].tail.is_empty()
        && inside_word(words, from, language).is_some_and(|i| words[i].is(language, lists.inside))
}

fn is_at(words: &[Word], from: usize, language: Language) -> bool {
    language != Language::Turkish
        && inside_word(words, from, language).is_some_and(|i| words[i].is(language, &["at"]))
}

/// The word before the name and its article.
fn inside_word(words: &[Word], from: usize, language: Language) -> Option<usize> {
    let before = from.checked_sub(1)?;
    if words[before].is(language, &["the"]) { before.checked_sub(1) } else { Some(before) }
}

/// Whether what is told happens in this place now. "The doctor in Fenwick", "she had been happy in
/// London" and "he has a son in Norwick" can be said anywhere.
pub fn happens_in(words: &[Word], from: usize, to: usize, language: Language, lists: &Lists) -> bool {
    if words[from].spoken
        || words[to - 1].tail.ends_with("ki")
        || !(is_inside(words, from, to, language, lists) || is_at(words, from, language))
        || is_memory(words, from, language, lists)
    {
        return false;
    }
    let start = from - words[..from].iter().rev().take_while(|w| w.sentence == words[from].sentence).count();
    let sentence: Vec<&Word> = around(words, from).collect();
    if language == Language::Turkish {
        let end = sentence.iter().rev().find(|w| !w.spoken).map(|w| lang::lower(language, w.stem));
        let Some(end) = end.as_deref() else { return false };
        // "İzmir’de bir kızı vardı": whose daughter is there, he need not be.
        let owned = sentence.len() > 1
            && matches!(end, "vardı" | "var" | "yoktu" | "yok")
            && sentence[sentence.len() - 2].stem.ends_with(['ı', 'i', 'u', 'ü']);
        let other = [
            "mıştı", "mişti", "muştu", "müştü", "rdı", "rdi", "rdu", "rdü", "zdı", "zdi", "mış", "miş",
            "muş", "müş",
        ];
        let now = did(sentence[sentence.len() - 1], lists).is_some()
            || end == "vardı"
            || !other.iter().any(|e| end.ends_with(e));
        let next = words.get(to).filter(|w| w.sentence == words[from].sentence);
        // "İzmir’de yaşayan kızı"
        let describes = next.is_some_and(|w| w.stem.ends_with("an") || w.stem.ends_with("en"));
        return from - start <= 2 && !owned && now && !describes;
    }
    if sentence.iter().any(|w| w.is(language, &["had", "has", "have", "would", "will"])) {
        return false;
    }
    let Some(inside) = inside_word(words, from, language).filter(|i| *i >= start) else { return false };
    let Some(verb) = inside.checked_sub(1).filter(|i| *i >= start).map(|i| &words[i]) else { return true };
    words[inside].gap.contains(',')
        || verb.is(language, lists.joins)
        || verb.is(language, lists.acts)
        || verb.is(language, &["was", "were", "met", "here", "arrived", "waited", "landed", "stopped"])
}
