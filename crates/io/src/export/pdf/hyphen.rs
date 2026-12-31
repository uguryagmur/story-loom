//! Where a word may be divided at the end of a line.

use hypher::Lang;
use loom_core::Language;
use unicode_segmentation::UnicodeSegmentation;

/// A place inside a word where a line may end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cut {
    pub byte: usize,
    /// Whether a hyphen has to be added there.
    pub hyphen: bool,
}

const SOFT_HYPHEN: char = '\u{ad}';

pub fn is_dash(c: char) -> bool {
    matches!(c, '-' | '\u{2010}' | '–' | '—')
}
fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '’')
}
fn is_letter(c: char) -> bool {
    c.is_alphabetic() || ('\u{300}'..='\u{36f}').contains(&c)
}

/// The word without soft hyphens, and its cuts in order. Soft hyphens set by the author replace
/// the rules of the language.
pub fn divide(word: &str, language: Language) -> (String, Vec<Cut>) {
    if word.contains(SOFT_HYPHEN) {
        let mut text = String::with_capacity(word.len());
        let mut cuts: Vec<Cut> = vec![];
        for part in word.split(SOFT_HYPHEN) {
            if !text.is_empty() && cuts.last().is_none_or(|c| c.byte < text.len()) {
                cuts.push(Cut { byte: text.len(), hyphen: true });
            }
            text.push_str(part);
        }
        cuts.retain(|c| c.byte < text.len());
        return (text, cuts);
    }
    (word.into(), cuts(word, language))
}

fn cuts(word: &str, language: Language) -> Vec<Cut> {
    let mut out = vec![];
    let address = word.contains("://") || word.contains('@') || word.starts_with("www.");
    let mut before = None;
    let mut chars = word.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let end = at + c.len_utf8();
        let next = chars.peek().map(|n| n.1);
        let splits = if address { matches!(c, '/' | '.' | '@' | '-' | '_') } else { is_dash(c) || c == '/' };
        if splits && before.is_some_and(char::is_alphanumeric) && next.is_some_and(char::is_alphanumeric) {
            out.push(Cut { byte: end, hyphen: false });
        }
        before = Some(c);
    }
    let compound = out.iter().any(|c| !word[..c.byte].ends_with(['–', '—']));
    if address || compound {
        return out;
    }

    let mut start = None;
    for (at, c) in word.char_indices().chain([(word.len(), ' ')]) {
        match start {
            None if is_letter(c) => start = Some(at),
            Some(s) if !is_letter(c) && !is_apostrophe(c) => {
                syllables(&word[s..at], s, language, &mut out);
                start = None;
            }
            _ => {}
        }
    }
    out.sort_by_key(|c| c.byte);
    out
}

/// Cuts of letters with apostrophes between them.
fn syllables(word: &str, offset: usize, language: Language, out: &mut Vec<Cut>) {
    let turkish = language == Language::Turkish;
    let mut at = 0;
    for part in word.split_inclusive(is_apostrophe) {
        let letters = part.trim_end_matches(is_apostrophe);
        // The Turkish apostrophe takes the place of the hyphen: Ankara' / dan.
        if turkish && at > 2 && opens_syllable(letters) {
            out.push(Cut { byte: offset + at, hyphen: false });
        }
        let lang = if turkish { Lang::Turkish } else { Lang::English };
        if letters.chars().count() >= if turkish { 4 } else { 5 } {
            // The patterns know small letters only, and the small form of İ is longer than İ.
            // Any vowel of the same length gives the same syllables.
            let plain = if turkish { letters.replace('İ', "ı") } else { letters.into() };
            let mut byte = 0;
            for syllable in hypher::hyphenate(&plain, lang) {
                if byte > 0 {
                    out.push(Cut { byte: offset + at + byte, hyphen: true });
                }
                byte += syllable.len();
            }
        }
        at += part.len();
    }
}

/// Whether Turkish letters start with a consonant and a vowel, like "dan" but unlike "in".
fn opens_syllable(letters: &str) -> bool {
    let vowel = |c: char| "aeıioöuüâîûAEIİOÖUÜÂÎÛ".contains(c);
    let mut chars = letters.chars();
    matches!((chars.next(), chars.next()), (Some(a), Some(b)) if !vowel(a) && vowel(b))
}

/// Every place between two characters, for words that are wider than a line.
pub fn anywhere(word: &str) -> Vec<Cut> {
    word.grapheme_indices(true)
        .skip(1)
        .map(|(byte, next)| Cut {
            byte,
            hyphen: word[..byte].ends_with(is_letter) && next.starts_with(is_letter),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(word: &str, language: Language) -> String {
        let (text, cuts) = divide(word, language);
        let mut out = String::new();
        let mut at = 0;
        for c in cuts {
            out.push_str(&text[at..c.byte]);
            out.push_str(if c.hyphen { "·" } else { "|" });
            at = c.byte;
        }
        out + &text[at..]
    }

    #[test]
    fn turkish_words_divide_by_syllables() {
        let tr = |w| shown(w, Language::Turkish);
        assert_eq!(tr("karanlıktaki"), "ka·ran·lık·ta·ki");
        assert_eq!(tr("İstanbul'da,"), "İs·tan·bul'|da,");
        assert_eq!(tr("“Ankara’dan"), "“An·ka·ra’|dan");
        assert_eq!(tr("Ahmet'in"), "Ah·met'in");
        assert_eq!(tr("İĞNELER"), "İĞ·NE·LER");
        assert_eq!(tr("şöyleydi"), "şöy·ley·di");
        assert_eq!(tr("evi"), "evi");
        assert_eq!(tr("öğretmenlerimizden"), "öğ·ret·men·le·ri·miz·den");
    }

    #[test]
    fn english_words_divide_by_patterns() {
        let en = |w| shown(w, Language::EnglishUs);
        assert_eq!(en("extensive"), "ex·ten·sive");
        assert_eq!(en("well-known"), "well-|known");
        assert_eq!(en("—silence—nothing"), "—si·lence—|noth·ing");
        assert_eq!(en("don't"), "don't");
        assert_eq!(en("https://a.org/b"), "https://a.|org/|b");
        assert_eq!(en("1943"), "1943");
    }

    #[test]
    fn soft_hyphens_win() {
        assert_eq!(shown("\u{ad}ab\u{ad}\u{ad}cdefghij\u{ad}", Language::EnglishUs), "ab·cdefghij");
        assert_eq!(shown("\u{ad}", Language::EnglishUs), "");
    }

    #[test]
    fn an_endless_word_divides_anywhere() {
        let cuts = anywhere("aa👩‍👩‍👧1b");
        assert_eq!(cuts.len(), 4);
        assert_eq!((cuts[0].hyphen, cuts[1].hyphen), (true, false));
        assert!(anywhere("").is_empty());
    }
}
