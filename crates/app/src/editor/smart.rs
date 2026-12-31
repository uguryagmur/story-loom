//! Typographic signs for what the keyboard has: quotes, apostrophes, dashes and dots, as each
//! language wants them.

use super::breaks::stands_alone;
use loom_core::{Language, Quotes};
use std::{borrow::Cow, ops::Range};

const NARROW_SPACE: &str = "\u{202F}";
/// Turned quotation marks, which begin a quotation in one language and end it in another.
const MARKS: [char; 6] = ['“', '‘', '„', '‚', '«', '‹'];

/// Whether typing this may change something, so that [`smart`] has to look at it.
pub fn is_trigger(c: char) -> bool {
    matches!(c, '"' | '\'' | '-' | '.' | ' ' | ';' | ':' | '!' | '?' | '«' | '»' | '。')
}

/// What the character just typed in front of `at` turns into, with some before it: which bytes
/// are replaced, and by what.
pub fn smart(text: &str, at: usize, language: Language) -> Option<(Range<usize>, Cow<'static, str>)> {
    use Language::*;
    let typed = text.get(..at)?;
    let (i, c) = typed.char_indices().next_back()?;
    let before = &typed[..i];
    let to = |from: usize, new: &'static str| Some((from..at, Cow::Borrowed(new)));
    match (c, language) {
        // Its input methods give the right signs.
        (_, Japanese) => None,
        ('.' | '。', Chinese) => {
            let words = before.strip_suffix(&format!("{c}{c}"))?;
            let latin = c == '.' && words.ends_with(|c: char| !stands_alone(c) && c != '…');
            if words.ends_with(c) {
                None
            } else if latin {
                to(words.len(), "…")
            } else {
                // Six dots, whether she types three or all.
                to(words.trim_end_matches('…').len(), "……")
            }
        }
        ('.', _) if typed.ends_with("...") && !typed.ends_with("....") => to(at - 3, "…"),
        ('-', _) if typed.ends_with("--") && !typed.ends_with("---") => {
            let wide = language == Chinese && typed[..at - 2].ends_with(stands_alone);
            to(at - 2, if wide { "——" } else { dash(language) })
        }
        ('"' | '\'', _) => to(i, quote(before, &text[at..], c == '"', language)),
        (';' | ':' | '!' | '?', French) => {
            let words = before.trim_end_matches([' ', '\u{A0}']);
            let last = words.chars().next_back()?;
            let none = "!?;:([{«“‘/\u{202F}".contains(last) || (c == ':' && last.is_ascii_digit());
            (!none).then(|| (words.len()..at, format!("{NARROW_SPACE}{c}").into()))
        }
        ('«', French) => to(i, "«\u{A0}"),
        ('»', French) => to(before.trim_end_matches([' ', '\u{A0}']).len(), "\u{A0}»"),
        // She types the space that is there already.
        (' ', French) if before.ends_with("«\u{A0}") => to(i, ""),
        (' ', Dutch) => {
            let word = before.rfind(char::is_whitespace).map_or(0, |i| i + 1);
            let short = ["‘s", "‘t", "‘n", "‘k", "‘m"].contains(&before.get(word..)?);
            short.then(|| (word..at, format!("’{} ", &before[word + '‘'.len_utf8()..]).into()))
        }
        (' ', _) if spaces_dashes(language) => {
            let words = before.strip_suffix('-')?;
            let alone = words.is_empty() || words.ends_with([' ', '\u{A0}']);
            alone.then(|| (words.len()..at, format!("{} ", dash(language)).into()))
        }
        // It looked like the end of a quotation, but the word goes on: ‚Ich hab’s‘.
        (_, German | Czech) if c.is_alphabetic() => {
            let word = before.strip_suffix('‘')?;
            word.ends_with(char::is_alphabetic).then(|| (word.len()..at, format!("’{c}").into()))
        }
        _ => None,
    }
}

/// The dash between parts of a sentence.
fn dash(language: Language) -> &'static str {
    use Language::*;
    match language {
        Czech | Dutch | Finnish | German | Greek | Italian | Norwegian | Polish | Swedish | Vietnamese => "–",
        _ => "—",
    }
}
/// Whether it has spaces around it and begins the speeches of a dialogue, so that a hyphen between
/// spaces is meant as one.
fn spaces_dashes(language: Language) -> bool {
    use Language::*;
    dash(language) == "–" || matches!(language, French | Portuguese | Romanian | Russian | Ukrainian)
}

/// The mark for one of the two quote keys between these words.
fn quote(before: &str, after: &str, double: bool, language: Language) -> &'static str {
    use Language::*;
    let q @ Quotes { open, close, inner_open, inner_close } = language.quotes();
    let single = |mark: &str| matches!(mark, "‘" | "’" | "‚");
    let is_open = |open: &str, close: &str| {
        let count = |mark: &str| before.matches(mark.trim_matches('\u{A0}')).count();
        if open == close { count(open) % 2 == 1 } else { count(open) > count(close) }
    };
    // The pair this key stands for, and whether a quotation inside another one has the same key.
    let (pair, nested) = match (single(open), single(inner_open)) {
        (false, true) => (if double { (open, close) } else { (inner_open, inner_close) }, false),
        (true, false) => (if double { (inner_open, inner_close) } else { (open, close) }, false),
        _ if double => ((open, close), true),
        _ => (("‘", "’"), false),
    };

    let last = before.chars().next_back();
    let opens = match last {
        // There words begin after an apostrophe, and single quotation marks are hardly used.
        _ if !double && matches!(language, French | Greek | Italian) => false,
        _ if language == Chinese && !last.is_some_and(|c| !double && c.is_ascii_alphabetic()) => {
            !is_open(pair.0, pair.1)
        }
        None | Some('(' | '[' | '{' | '/' | '¿' | '¡') => true,
        // “He was—” ends a speech that was cut off; other dashes come before one.
        Some('—' | '–') => !is_open(pair.0, pair.1),
        Some(c) if MARKS.contains(&c) => {
            ![q.close, q.inner_close].iter().any(|m| m.trim_start_matches('\u{A0}').starts_with(c))
        }
        Some(c) => c.is_whitespace(),
    };
    if nested {
        return match opens {
            true if is_open(open, close) => inner_open,
            true => open,
            false if is_open(inner_open, inner_close) => inner_close,
            false => close,
        };
    }
    match opens {
        true => pair.0,
        // An apostrophe, unless a quotation ends here.
        false if !double && pair.1 != "’" => {
            let ends = is_open(pair.0, pair.1) && !after.starts_with(char::is_alphanumeric);
            if ends { pair.1 } else { "’" }
        }
        false => pair.1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Language::*;

    /// What becomes of keys pressed one after the other.
    fn typed(language: Language, keys: &str) -> String {
        let mut text = String::new();
        for key in keys.chars() {
            text.push(key);
            if let Some((range, new)) = smart(&text, text.len(), language) {
                assert!(is_trigger(key) || key.is_alphabetic());
                text.replace_range(range, &new);
            }
        }
        text
    }

    #[test]
    fn turkish_and_english() {
        for language in [Turkish, EnglishUs, EnglishUk] {
            for (keys, becomes) in [
                ("\"", "“"),
                ("dedi \"", "dedi “"),
                ("\"Geldim.\"", "“Geldim.”"),
                ("(\"", "(“"),
                ("\"'", "“‘"),
                ("İstanbul'un", "İstanbul’un"),
                ("\"He was--\"", "“He was—”"),
                ("Then--\"", "Then—“"),
                ("a...", "a…"),
                ("a - b - 5: c!", "a - b - 5: c!"),
                ("- Geldin mi?", "- Geldin mi?"),
            ] {
                assert_eq!(typed(language, keys), becomes, "{language:?}");
            }
        }
        for text in ["", "a", "a-", "---", "a..", "....", "ğ"] {
            assert_eq!(smart(text, text.len(), Turkish), None, "{text}");
        }
    }

    #[test]
    fn every_language_has_its_own_quotes() {
        let keys = "\"Ela 'da' x\"";
        let nested = "\"Ela \"da\" x\"";
        for (language, keys, becomes) in [
            (German, keys, "„Ela ‚da‘ x“"),
            (Czech, keys, "„Ela ‚da‘ x“"),
            (Dutch, "'Ela \"da\" x'", "‘Ela “da” x’"),
            (Norwegian, keys, "«Ela ‘da’ x»"),
            (Swedish, keys, "”Ela ’da’ x”"),
            (Finnish, "\"'Da', sa.\"", "”’Da’, sa.”"),
            (Portuguese, keys, "“Ela ‘da’ x”"),
            (Indonesian, keys, "“Ela ‘da’ x”"),
            (Vietnamese, keys, "“Ela ‘da’ x”"),
            (Hindi, "\"उसने 'हाँ' कहा\"", "“उसने ‘हाँ’ कहा”"),
            (Korean, "\"그 '네' 말\"", "“그 ‘네’ 말”"),
            (Spanish, nested, "«Ela “da” x»"),
            (Spanish, "¿\"Qué\"?", "¿«Qué»?"),
            (Italian, nested, "«Ela “da” x»"),
            (Greek, nested, "«Ela “da” x»"),
            (French, nested, "«\u{A0}Ela “da” x\u{A0}»"),
            (Russian, nested, "«Ela „da“ x»"),
            (Ukrainian, nested, "«Ela „da“ x»"),
            (Polish, nested, "„Ela «da» x”"),
            (Romanian, nested, "„Ela «da» x”"),
            (Arabic, "\"قال \"نعم\" ثم\"", "«قال “نعم” ثم»"),
            (Chinese, "他说：\"我'不'去。\"", "他说：“我‘不’去。”"),
            (Japanese, "\"a\"...--", "\"a\"...--"),
        ] {
            assert_eq!(typed(language, keys), becomes, "{language:?}");
        }
    }

    #[test]
    fn an_apostrophe_stays_one() {
        for language in Language::ALL.into_iter().filter(|l| *l != Japanese) {
            assert_eq!(typed(language, "l'a"), "l’a", "{language:?}");
            // Inside of a quotation as well.
            assert_eq!(typed(language, "\"l'a").trim_start_matches(|c| c != 'l'), "l’a", "{language:?}");
        }
        assert_eq!(typed(German, "'Ich hab's', sagte Hans' Frau"), "‚Ich hab’s‘, sagte Hans’ Frau");
        assert_eq!(typed(Dutch, "'s avonds in 't huis"), "’s avonds in ’t huis");
        assert_eq!(typed(Italian, "un po' di 'ndrangheta"), "un po’ di ’ndrangheta");
        assert_eq!(typed(Ukrainian, "м'яч"), "м’яч");
    }

    #[test]
    fn dashes_and_dots() {
        for (language, keys, becomes) in [
            (German, "Er - ja - ging--", "Er – ja – ging–"),
            (German, "Nord-Süd-Weg", "Nord-Süd-Weg"),
            (Russian, "- Да, - он - друг", "— Да, — он — друг"),
            (Polish, "- Tak - on", "– Tak – on"),
            (Spanish, "--Sí --dijo", "—Sí —dijo"),
            (Chinese, "我想--不。", "我想——不。"),
            (Chinese, "我想......", "我想……"),
            (Chinese, "我想。。。", "我想……"),
            (Chinese, "ok...", "ok…"),
            (Arabic, "نعم...", "نعم…"),
        ] {
            assert_eq!(typed(language, keys), becomes, "{language:?}");
        }
    }

    #[test]
    fn french_spaces() {
        for (keys, becomes) in [
            ("Quoi?", "Quoi\u{202F}?"),
            ("Quoi ?!", "Quoi\u{202F}?!"),
            ("Oui: \" non\" et 10:30", "Oui\u{202F}: «\u{A0}non\u{A0}» et 10:30"),
            ("« Oui »; bon", "«\u{A0}Oui\u{A0}»\u{202F}; bon"),
            ("(?)", "(?)"),
            ("- Va--t'en!", "— Va—t’en\u{202F}!"),
        ] {
            assert_eq!(typed(French, keys), becomes);
        }
        assert_eq!(typed(German, "Was? Ja: gut!"), "Was? Ja: gut!");
    }
}
