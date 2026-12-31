//! What a book says by itself in each language: "Chapter 3", "Contents", "About the Author".

mod table;

use loom_core::{Language, Script};
pub(crate) use table::words;

/// As a publisher of the country prints it. A pattern has `{…}` where something belongs.
pub(crate) struct BookWords {
    /// `{n}`, see [`part`].
    pub part: &'static str,
    /// `{n}`, see [`chapter`].
    pub chapter: &'static str,
    /// Between the number and the title of a chapter in one line.
    pub between: &'static str,
    pub contents: &'static str,
    pub cover: &'static str,
    pub image: &'static str,
    /// Where the story begins.
    pub start: &'static str,
    pub title_page: &'static str,
    /// Footnotes.
    pub notes: &'static str,
    /// From a footnote to its place in the text.
    pub back: &'static str,
    /// What an e-book tells shops about its accessibility.
    pub access: &'static str,
    /// Stands for a name that is missing.
    pub author: &'static str,
    pub untitled: &'static str,
    /// `{name}` of the author, on the first page of a manuscript.
    pub by: &'static str,
    /// `{n}` words, or characters with their spaces where publishers count those.
    pub length: &'static str,
    pub in_characters: bool,
    /// Between groups of digits.
    pub thousands: &'static str,
    pub acknowledgements: &'static str,
    pub about_author: &'static str,
    /// An editor added the words.
    pub inserted: &'static str,
    /// An editor took out `{text}`.
    pub deleted: &'static str,
}

/// "Part 2"
pub(crate) fn part(language: Language, n: usize) -> String {
    words(language).part.replace("{n}", &number(language, n))
}
/// "Chapter 3"
pub(crate) fn chapter(language: Language, n: usize) -> String {
    words(language).chapter.replace("{n}", &number(language, n))
}

/// The number of a chapter: in most languages digits.
fn number(language: Language, n: usize) -> String {
    match language.script() {
        Script::Arabic => arabic(n),
        Script::Chinese => han(n, true),
        Script::Japanese => han(n, false),
        _ => None,
    }
    .unwrap_or_else(|| n.to_string())
}

/// "الثالث", the third. From a hundred on digits are easier to read.
fn arabic(n: usize) -> Option<String> {
    const ONES: [&str; 11] = [
        "",
        "الأول",
        "الثاني",
        "الثالث",
        "الرابع",
        "الخامس",
        "السادس",
        "السابع",
        "الثامن",
        "التاسع",
        "العاشر",
    ];
    const TENS: [&str; 8] =
        ["العشرون", "الثلاثون", "الأربعون", "الخمسون", "الستون", "السبعون", "الثمانون", "التسعون"];
    // The one of "twenty-first" and "eleventh" is another word than "first".
    let one = |n: usize| if n == 1 { "الحادي" } else { ONES[n] };
    Some(match (n, n % 10) {
        (1..=10, _) => ONES[n].into(),
        (11..20, ones) => format!("{} عشر", one(ones)),
        (20..100, 0) => TENS[n / 10 - 2].into(),
        (20..100, ones) => format!("{} و{}", one(ones), TENS[n / 10 - 2]),
        _ => return None,
    })
}

/// "二十一". Chinese says "一百零一" for 101, Japanese "百一".
fn han(n: usize, chinese: bool) -> Option<String> {
    if !(1..10_000).contains(&n) {
        return None;
    }
    let digits: Vec<char> = "零一二三四五六七八九".chars().collect();
    let mut out = String::new();
    let mut gap = false;
    for (value, sign) in [(1000, "千"), (100, "百"), (10, "十"), (1, "")] {
        let digit = n / value % 10;
        if digit == 0 {
            gap = !out.is_empty();
            continue;
        }
        if gap && chinese {
            out.push(digits[0]);
        }
        gap = false;
        let silent = digit == 1 && if chinese { value == 10 && n < 20 } else { value > 1 };
        if !silent {
            out.push(digits[digit]);
        }
        out.push_str(sign);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_as_words() {
        let all = |f: &dyn Fn(usize) -> Option<String>, n: &[usize]| {
            n.iter().map(|n| f(*n).unwrap_or_default()).collect::<Vec<_>>().join(" ")
        };
        assert_eq!(
            all(&|n| han(n, true), &[1, 10, 11, 20, 35, 100, 101, 110, 115, 1000, 1005, 2340]),
            "一 十 十一 二十 三十五 一百 一百零一 一百一十 一百一十五 一千 一千零五 二千三百四十"
        );
        assert_eq!(all(&|n| han(n, false), &[3, 10, 21, 100, 101, 118]), "三 十 二十一 百 百一 百十八");
        assert_eq!(all(&arabic, &[1, 10]), "الأول العاشر");
        assert_eq!(arabic(11).unwrap(), "الحادي عشر");
        assert_eq!(arabic(12).unwrap(), "الثاني عشر");
        assert_eq!(arabic(20).unwrap(), "العشرون");
        assert_eq!(arabic(21).unwrap(), "الحادي والعشرون");
        assert_eq!(arabic(99).unwrap(), "التاسع والتسعون");
        for n in [0, 100, 10_000] {
            assert_eq!(number(Language::Arabic, n), n.to_string());
        }
        assert_eq!(number(Language::Chinese, 10_000), "10000");
    }

    #[test]
    fn chapters_and_parts() {
        for (language, wanted) in [
            (Language::EnglishUs, "Part 2, Chapter 3"),
            (Language::Turkish, "Kısım 2, Bölüm 3"),
            (Language::German, "Teil 2, Kapitel 3"),
            (Language::Finnish, "Osa 2, Luku 3"),
            (Language::Japanese, "第二部, 第三章"),
            (Language::Korean, "제2부, 제3장"),
            (Language::Arabic, "الجزء الثاني, الفصل الثالث"),
        ] {
            assert_eq!(format!("{}, {}", part(language, 2), chapter(language, 3)), wanted);
        }
    }

    #[test]
    fn every_language_has_words_of_its_own_in_the_right_shape() {
        let mut seen = std::collections::BTreeSet::new();
        for l in Language::ALL {
            let w = words(l);
            for (pattern, place) in [
                (w.part, "{n}"),
                (w.chapter, "{n}"),
                (w.by, "{name}"),
                (w.length, "{n}"),
                (w.deleted, "{text}"),
            ] {
                assert_eq!((pattern.matches(place).count(), pattern.matches('{').count()), (1, 1), "{l:?}");
            }
            let plain = [
                w.contents,
                w.cover,
                w.image,
                w.start,
                w.title_page,
                w.notes,
                w.back,
                w.access,
                w.author,
                w.untitled,
                w.acknowledgements,
                w.about_author,
                w.inserted,
            ];
            for word in plain {
                assert!(!word.is_empty() && word.trim() == word && !word.contains(['{', '<', '&']), "{l:?}");
            }
            assert!(seen.insert(w.access) || l.code() == "en", "{l:?}");
        }
    }
}
