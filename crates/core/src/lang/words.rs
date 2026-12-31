//! Where words begin and end, also in languages that have no spaces between them.

use unicode_segmentation::UnicodeSegmentation;

/// The letters that Chinese and Japanese are written in. A change from one to the other is the
/// best sign of a new word that can be seen without a dictionary.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Ideograph,
    Hiragana,
    Katakana,
}

fn kind(c: char) -> Option<Kind> {
    match c {
        '\u{3041}'..='\u{3096}' | '\u{309d}'..='\u{309f}' => Some(Kind::Hiragana),
        '\u{30a1}'..='\u{30fa}' | '\u{30fd}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}' => Some(Kind::Katakana),
        '\u{ff66}'..='\u{ff9d}' => Some(Kind::Katakana),
        '々' | '〇' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' => Some(Kind::Ideograph),
        '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{3ffff}' => Some(Kind::Ideograph),
        _ => None,
    }
}
/// The sign for a long vowel belongs to the kana before it.
fn is_long(c: char) -> bool {
    matches!(c, 'ー' | 'ｰ')
}

/// Whether this is a letter of a language that has no spaces.
pub(crate) fn is_unspaced(word: &str) -> bool {
    // All of them have three bytes or more, and the first one is high.
    word.as_bytes().first().is_some_and(|b| *b >= 0xe3)
        && word.chars().next().is_some_and(|c| kind(c).is_some() || is_long(c))
}

/// How many words a text has. Chinese and Japanese are counted in characters, without punctuation.
pub(crate) fn count(text: &str) -> usize {
    text.split(' ').map(count_between_spaces).sum()
}
fn count_between_spaces(text: &str) -> usize {
    // Nearly always this is one Latin word, and to see that is quicker than to look for borders.
    let word = text.trim_matches(|c: char| c.is_ascii_punctuation());
    if word.chars().all(|c| c < '\u{250}' && c.is_alphabetic()) {
        return usize::from(!word.is_empty());
    }
    // The other characters come one by one already, only katakana comes in words.
    let size = |w: &str| match is_unspaced(w) {
        true => w.chars().filter(|c| kind(*c).is_some() || is_long(*c)).count(),
        false => 1,
    };
    text.unicode_words().map(size).sum()
}

/// The words of a text and where they begin, for the cursor. Chinese and Japanese characters of
/// one kind that stand together count as a word.
pub(crate) fn words(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut rest = text.unicode_word_indices().peekable();
    std::iter::from_fn(move || {
        let (start, first) = rest.next()?;
        let now = first.chars().next().and_then(kind);
        let mut end = start + first.len();
        let goes_on =
            |c: char| now.is_some() && (kind(c) == now || (is_long(c) && now != Some(Kind::Ideograph)));
        while let Some((_, next)) = rest.next_if(|(i, w)| *i == end && w.chars().next().is_some_and(goes_on))
        {
            end += next.len();
        }
        Some((start, &text[start..end]))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn every_latin_letter_belongs_to_the_word_around_it() {
        for c in ('\0'..'\u{250}').filter(|c| c.is_alphabetic()) {
            assert_eq!(format!("a{c}{c}b").unicode_words().count(), 1, "{c}");
        }
    }

    proptest! {
        #[test]
        fn the_quick_way_counts_the_same(text in "([a-cığşİé]{1,3}|[ .,:'’_“”()\\-0-9]|[\u{301}\u{200d}я가ह्]|👩‍🚀){0,24}") {
            prop_assert_eq!(count(&text), text.unicode_words().count());
        }
    }
}
