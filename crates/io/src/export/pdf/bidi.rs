//! Right to left: which way a paragraph runs, and in which order the parts of a line stand.

use unicode_bidi::{BidiClass, BidiInfo, Level, bidi_class};

fn is_rtl(c: char) -> bool {
    matches!(bidi_class(c), BidiClass::R | BidiClass::AL)
}

/// Whether a paragraph starts at the right side. One letter in the direction of the book is
/// enough to follow the book; a paragraph wholly in another script goes its own way.
pub fn runs_left(text: &str, book: bool) -> bool {
    if text.is_ascii() && !book {
        return false;
    }
    let with_book = |c: char| if book { is_rtl(c) } else { bidi_class(c) == BidiClass::L };
    let against = |c: char| if book { bidi_class(c) == BidiClass::L } else { is_rtl(c) };
    let mut other = false;
    for c in text.chars() {
        if with_book(c) {
            return book;
        }
        other |= against(c);
    }
    book != other
}

/// The level of every byte by the rules of Unicode, or `None` if everything runs to the right.
pub fn levels(text: &str, left: bool) -> Option<Vec<Level>> {
    if !left && !text.chars().any(is_rtl) {
        return None;
    }
    let base = if left { Level::rtl() } else { Level::ltr() };
    Some(BidiInfo::new(text, Some(base)).levels)
}

/// The parts of a line, given in reading order, as they follow each other from the side where the
/// paragraph starts.
pub fn order(levels: &[Level], left: bool) -> Vec<usize> {
    let mut order = BidiInfo::reorder_visual(levels);
    if left {
        order.reverse();
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_paragraph_follows_the_book_if_it_can() {
        for (text, book, left) in [
            ("كتاب", true, true),
            ("iPhone هو هاتف", true, true),
            ("Only English", true, false),
            ("12.5", true, true),
            ("", true, true),
            ("", false, false),
            ("Bir كتاب sözcüğü", false, false),
            ("كتاب جديد", false, true),
            ("1943 …", false, false),
        ] {
            assert_eq!(runs_left(text, book), left, "{text}");
        }
    }

    #[test]
    fn numbers_and_foreign_words_keep_their_order() {
        assert!(levels("Plain “text” ğ", false).is_none());
        // Words: A B 1 2 C, the numbers running to the right.
        let l = |n: u8| Level::new(n).unwrap();
        assert_eq!(order(&[l(1), l(1), l(2), l(2), l(1)], true), [0, 1, 3, 2, 4]);
        assert_eq!(order(&[l(0), l(1), l(1), l(0)], false), [0, 2, 1, 3]);
        let levels = levels("سنة 1943", true).unwrap();
        assert_eq!((levels[0], *levels.last().unwrap()), (l(1), l(2)));
    }
}
