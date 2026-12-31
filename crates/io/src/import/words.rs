//! Lines that divide a book: "Chapter 3", "BÖLÜM ÜÇ: Deniz", "Birinci Kısım", "Epilog", "* * *".

mod east;
mod foreign;
mod languages;

pub use foreign::{is_scene, spelled};

use loom_core::{Language, lang};
use std::ops::Range;
use unicode_normalization::UnicodeNormalization;

/// Turkish lower case without accents and with one kind of i, so that "BÖLÜM", "Bölüm" and
/// "Bolum" are equal. Turkish rules also fit other languages here because ı and i become the
/// same. Digits of all scripts become 0 to 9.
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in lang::lower(Language::Turkish, s).chars() {
        match c {
            _ if c.is_ascii() => out.push(c),
            // Letters that are not made of parts.
            '\u{2e80}'..='\u{ff00}' => out.push(c),
            '٠'..='٩' | '۰'..='۹' | '०'..='९' | '０'..='９' => {
                let zero = ['٠', '۰', '०', '０'].into_iter().rfind(|z| *z <= c).unwrap_or(c);
                out.push(char::from(b'0' + (u32::from(c) - u32::from(zero)) as u8));
            }
            _ => out.extend(c.nfkd().filter(|c| !is_accent(*c)).map(plain)),
        }
    }
    for (letter, two) in [('ß', "ss"), ('æ', "ae"), ('œ', "oe")] {
        if out.contains(letter) {
            out = out.replace(letter, two);
        }
    }
    out
}

fn plain(c: char) -> char {
    match c {
        'ı' => 'i',
        'ø' => 'o',
        'ł' => 'l',
        'đ' => 'd',
        'ς' => 'σ',
        'ى' => 'ي',
        'ة' => 'ه',
        // Two ways to write a nasal vowel in Hindi.
        '\u{901}' => '\u{902}',
        _ => c,
    }
}

/// Two names with the same key are the same name, whatever their case.
pub fn key(name: &str) -> String {
    let lower = lang::lower(Language::Turkish, name);
    let words: Vec<&str> = lower.split_whitespace().collect();
    // The dot is what other lower-case rules make of İ.
    words.join(" ").chars().filter(|c| *c != '\u{307}').map(|c| if c == 'ı' { 'i' } else { c }).collect()
}

/// Signs at the end of a sentence or of speech.
pub const ENDS: [char; 18] =
    ['.', '!', '?', '…', '"', '”', '’', '»', '。', '！', '？', '」', '』', '।', '؟', '۔', '“', '«'];

/// How many words a text has. Without spaces between them, two letters count as one.
pub fn count(s: &str) -> usize {
    let words = |w: &str| {
        if w.is_ascii() { 1 } else { w.chars().filter(|c| is_spaceless(*c)).count().div_ceil(2).max(1) }
    };
    s.split_whitespace().map(words).sum()
}

/// One line without tabs and double spaces.
pub fn squeeze(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Signs on letters, and those that only say how letters join or which way they run.
fn is_accent(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{640}' | '\u{93c}' | '\u{94d}'
        | '\u{200c}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// Letters of scripts without spaces between the words.
pub fn is_spaceless(c: char) -> bool {
    matches!(c, '\u{2e80}'..='\u{312f}' | '\u{31a0}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{ff00}'..='\u{ffef}' | '\u{20000}'..='\u{3ffff}')
}

/// A run of letters and digits, folded, with its place in the line.
pub struct Token {
    pub at: Range<usize>,
    pub word: String,
}

pub fn tokens(line: &str) -> Vec<Token> {
    let mut out: Vec<Token> = vec![];
    for (i, c) in line.char_indices() {
        if !c.is_alphanumeric() && !is_accent(c) {
            continue;
        }
        let end = i + c.len_utf8();
        match out.last_mut() {
            Some(t) if t.at.end == i => t.at.end = end,
            _ => out.push(Token { at: i..end, word: String::new() }),
        }
    }
    for t in &mut out {
        t.word = fold(&line[t.at.clone()]);
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Part,
    Chapter,
    /// Prologue, epilogue and the like: a chapter known by its name.
    Named,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    pub kind: Kind,
    pub number: Option<u32>,
    pub title: String,
    /// The title follows without any mark between, as in "Chapter One was the hardest".
    pub loose: bool,
    /// A comma follows, as in "Chapter 3, she thought".
    pub comma: bool,
    /// Whether a loose title and the number come apart.
    pub apart: Apart,
}

/// "Bölüm 3 Deniz" is chapter 3 with the title "Deniz", but "Part I Remember" is a title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Apart {
    /// A sentence, or words that belong to the number: "Chapter One Hundred Ways to Leave".
    Never,
    /// If the chapter before or after it has the number before or after this one: "Part I Remember".
    Neighbour,
    /// Unless the chapter before says that this is another one: "Chapter One Night".
    Likely,
    Always,
}

fn apart(title: &str, number: &Number, word: &str) -> Apart {
    let next = tokens(title).into_iter().next().map_or(String::new(), |t| t.word);
    let digits = word.starts_with(|c: char| c.is_ascii_digit());
    let counts = || foreign::is_measure(&next, number.value) && !(digits && number.value == 1);
    if title.starts_with(|c: char| c.is_lowercase()) || !number.ordinal && counts() {
        Apart::Never
    } else if number.ordinal || digits {
        Apart::Always
    } else {
        match roman(word) {
            Some(_) if word.len() == 1 => Apart::Neighbour,
            Some(_) => Apart::Always,
            None => Apart::Likely,
        }
    }
}

/// The heading of a line whose number and name end at `end`.
fn made(line: &str, kind: Kind, number: Option<(&Number, &str)>, end: usize) -> Option<Heading> {
    let (title, loose) = title_after(&line[end..])?;
    let comma = line[end..].trim_start().starts_with([',', '،', '，']);
    let apart = number.map_or(Apart::Never, |(n, word)| apart(&title, n, word));
    let number = number.map(|n| n.0.value);
    let short = title.split(' ').count() <= 12;
    short.then_some(Heading { kind, number, title, loose, comma, apart })
}

/// Whether the text of a list such as "Chapter %1" or "第%1章" names chapters.
pub fn counts_chapters(list: &str) -> bool {
    let text = fold(list);
    let filled = ["%1", "%2", "%3"].iter().fold(list.to_owned(), |s, n| s.replace(n, "1"));
    let is_chapter = |h: Heading| h.kind == Kind::Chapter && h.number.is_some();
    text.contains("chapter") || text.contains("bolum") || heading(&filled).is_some_and(is_chapter)
}

/// Whether only spaces and marks stand before the first word of a line.
fn leads(line: &str, first: &Token) -> bool {
    line[..first.at.start].chars().all(|c| c.is_whitespace() || is_separator(c) || is_accent(c) || c == '[')
}

const UNITS: [[&str; 3]; 9] = [
    ["one", "bir", "birinci"],
    ["two", "iki", "ikinci"],
    ["three", "uc", "ucuncu"],
    ["four", "dort", "dorduncu"],
    ["five", "bes", "besinci"],
    ["six", "alti", "altinci"],
    ["seven", "yedi", "yedinci"],
    ["eight", "sekiz", "sekizinci"],
    ["nine", "dokuz", "dokuzuncu"],
];
const TEENS: [&str; 10] = [
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const TENS: [[&str; 3]; 9] = [
    ["", "on", "onuncu"],
    ["twenty", "yirmi", "yirminci"],
    ["thirty", "otuz", "otuzuncu"],
    ["forty", "kirk", "kirkinci"],
    ["fifty", "elli", "ellinci"],
    ["sixty", "altmis", "altmisinci"],
    ["seventy", "yetmis", "yetmisinci"],
    ["eighty", "seksen", "sekseninci"],
    ["ninety", "doksan", "doksaninci"],
];
const NAMED: [&str; 10] = [
    "prologue",
    "prolog",
    "epilogue",
    "epilog",
    "interlude",
    "onsoz",
    "ondeyis",
    "sonsoz",
    "sondeyis",
    "coda",
];

struct Number {
    value: u32,
    /// "Birinci" and "3.", but not "bir".
    ordinal: bool,
    used: usize,
}

fn unit(word: &str) -> Option<(u32, bool)> {
    let i = UNITS.iter().position(|u| u.contains(&word))?;
    Some((i as u32 + 1, UNITS[i][2] == word))
}

fn roman(word: &str) -> Option<u32> {
    let mut value = 0;
    let mut left = word;
    for (n, sign) in
        [(50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")].map(|(n, s)| (n, s))
    {
        let most = if matches!(n, 10 | 1) { 3 } else { 1 };
        for _ in 0..most {
            if let Some(rest) = left.strip_prefix(sign) {
                (left, value) = (rest, value + n);
            }
        }
    }
    (left.is_empty() && value > 0).then_some(value)
}

/// The number written at the start of `t`: 3, III, three, üç, üçüncü, yirmi bir, twenty-one.
fn number(line: &str, t: &[Token]) -> Option<Number> {
    let first = t.first()?;
    let w = first.word.as_str();
    if w.bytes().all(|b| b.is_ascii_digit()) {
        let value = (w.len() <= 3).then(|| w.parse().ok())??;
        let suffix = t.get(1).is_some_and(|s| {
            matches!(s.word.as_str(), "inci" | "nci" | "uncu" | "ncu")
                && matches!(&line[first.at.end..s.at.start], "'" | "’" | "")
        });
        let dot = line[first.at.end..].starts_with('.');
        return Some(Number { value, ordinal: dot || suffix, used: 1 + usize::from(suffix) });
    }
    if let Some(i) = TEENS.iter().position(|x| *x == w) {
        return Some(Number { value: i as u32 + 10, ordinal: false, used: 1 });
    }
    if let Some((value, ordinal)) = unit(w) {
        return Some(Number { value, ordinal, used: 1 });
    }
    for (i, names) in TENS.iter().enumerate() {
        let value = (i as u32 + 1) * 10;
        if names[2] == w {
            return Some(Number { value, ordinal: true, used: 1 });
        }
        for ten in names[..2].iter().filter(|n| !n.is_empty()) {
            let Some(rest) = w.strip_prefix(ten) else { continue };
            if let Some((u, ordinal)) = unit(rest) {
                return Some(Number { value: value + u, ordinal, used: 1 });
            }
            if rest.is_empty() {
                if let Some(next) = t.get(1)
                    && matches!(&line[first.at.end..next.at.start], " " | "-")
                    && let Some((u, ordinal)) = unit(&next.word)
                {
                    return Some(Number { value: value + u, ordinal, used: 2 });
                }
                return Some(Number { value, ordinal: false, used: 1 });
            }
        }
    }
    let value = roman(w)?;
    Some(Number { value, ordinal: line[first.at.end..].starts_with('.'), used: 1 })
}

/// What stands between a chapter number and its title.
fn is_separator(c: char) -> bool {
    matches!(
        c,
        ':' | '.'
            | '-'
            | '–'
            | '—'
            | '|'
            | ','
            | ')'
            | ']'
            | '·'
            | '~'
            | '*'
            | '\t'
            | '\u{2028}'
            | '：'
            | '．'
            | '、'
            | '，'
            | '،'
            | '。'
            | '।'
            | '（'
            | '）'
    )
}

/// The title in what follows a number, and whether a mark stands before it.
fn title_after(rest: &str) -> Option<(String, bool)> {
    let trimmed = rest.trim_start_matches([' ', '\u{a0}']);
    let separated = trimmed.is_empty() || trimmed.starts_with(is_separator);
    if !separated && trimmed.len() == rest.len() {
        return None; // "Bölüm 3'te"
    }
    let title = trimmed.trim_start_matches(|c: char| is_separator(c) || c.is_whitespace());
    let title = title.trim_end_matches(|c: char| {
        c.is_whitespace() || matches!(c, '-' | '–' | '—' | '|' | '~' | '*' | ':' | ']')
    });
    Some((squeeze(title), !separated))
}

/// Recognises a line that names a part or chapter by word and number, or by a name such as
/// "Prologue". Judges the words only, not where the line stands or how it looks.
pub fn heading(line: &str) -> Option<Heading> {
    if line.len() > 600 || line.chars().count() > 200 {
        return None;
    }
    let t = tokens(line);
    let known = if line.len() > 200 { None } else { turkish_or_english(line, &t) };
    known.or_else(|| foreign::heading(line, &t)).or_else(|| east::heading(line))
}

fn turkish_or_english(line: &str, t: &[Token]) -> Option<Heading> {
    let first = t.first().filter(|f| leads(line, f))?;
    let kind = |word: &str| match word {
        "chapter" | "bolum" | "ch" => Some(Kind::Chapter),
        "part" | "kisim" | "book" | "kitap" | "cilt" | "volume" => Some(Kind::Part),
        _ => None,
    };
    if NAMED.contains(&first.word.as_str()) || (first.word == "son" && t.len() == 2 && t[1].word == "bolum") {
        let end = if first.word == "son" { t[1].at.end } else { first.at.end };
        let h = made(line, Kind::Named, None, end)?;
        return Some(Heading { title: squeeze(line), ..h });
    }
    if let Some(kind) = kind(&first.word) {
        let n = number(line, &t[1..])?;
        let gap = &line[first.at.end..t[1].at.start];
        if gap.chars().count() > 4 || !gap.chars().all(|c| c.is_whitespace() || is_separator(c) || c == '#') {
            return None;
        }
        return made(line, kind, Some((&n, &t[1].word)), t[n.used].at.end);
    }
    // Turkish puts the number first: "3. Bölüm", "Birinci Bölüm".
    let n = number(line, t).filter(|n| n.ordinal)?;
    let word = t.get(n.used).filter(|w| matches!(w.word.as_str(), "bolum" | "kisim" | "kitap" | "cilt"))?;
    made(line, kind(&word.word)?, Some((&n, &first.word)), word.at.end)
}

/// A line that is or starts with a number: "3", "- IV -", "Three", "3. The Sea".
/// Returns the number and the title after it.
pub fn numbered(line: &str) -> Option<(u32, String)> {
    turkish_or_english_number(line).or_else(|| east::numbered(line).filter(|_| line.len() <= 200))
}

fn turkish_or_english_number(line: &str) -> Option<(u32, String)> {
    if line.len() > 200 {
        return None;
    }
    let t = tokens(line);
    let first = t.first()?;
    if line[..first.at.start].chars().any(|c| !c.is_whitespace() && !is_separator(c)) {
        return None;
    }
    let n = number(line, &t).filter(|n| (1..=300).contains(&n.value))?;
    let lower_roman = first.word.bytes().all(|b| b"ivxl".contains(&b))
        && line[first.at.clone()].chars().any(char::is_lowercase);
    let (title, loose) = title_after(&line[t[n.used - 1].at.end..])?;
    (!loose && !lower_roman && title.split(' ').count() <= 12).then_some((n.value, title))
}

/// Whether the line only holds an ornament: "***", "* * *", "#", "⁂", "---", "~".
pub fn is_ornament(line: &str) -> bool {
    let (mut signs, mut dashes) = (0, 0);
    for c in line.chars().filter(|c| !c.is_whitespace()) {
        match c {
            '-' | '–' | '—' | '―' | '=' | '_' | '+' => dashes += 1,
            '*' | '#' | '~' | '§' | '·' | '•' | '°' | '※' | '⁂' | '⁎' | '⁑' | '∗' | '∙' | '∼' | '★' | '☆'
            | '☙' | '❦' | '❧' => signs += 1,
            // Geometric shapes, dingbat stars and flowers, ornament blocks, symbol fonts.
            '\u{25a0}'..='\u{25ff}'
            | '\u{2719}'..='\u{274b}'
            | '\u{2756}'
            | '\u{1f650}'..='\u{1f67f}'
            | '\u{f000}'..='\u{f0ff}' => signs += 1,
            _ => return false,
        }
    }
    // A single dash can be an unfinished line of dialogue.
    signs > 0 || dashes > 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapter_lines_in_both_languages() {
        for (line, number, title) in [
            ("Chapter 3", 3, ""),
            ("CHAPTER THREE: The Sea", 3, "The Sea"),
            ("Chapter Twenty-One – Home", 21, "Home"),
            ("Chapter Twenty - One Night", 20, "One Night"),
            ("chapter iv.", 4, ""),
            ("Ch. 12", 12, ""),
            ("Bölüm 3", 3, ""),
            ("BÖLÜM - 3", 3, ""),
            ("Bo\u{308}lu\u{308}m 3", 3, ""),
            ("3. Bölüm", 3, ""),
            ("1.BÖLÜM: IŞIK", 1, "IŞIK"),
            ("3'üncü Bölüm", 3, ""),
            ("BÖLÜM ÜÇ", 3, ""),
            ("Birinci Bölüm", 1, ""),
            ("ALTINCI BÖLÜM", 6, ""),
            ("On İkinci Bölüm - Kış Bitti mi?", 12, "Kış Bitti mi?"),
            ("onbirinci bölüm", 11, ""),
            ("KIRK DÖRDÜNCÜ BÖLÜM", 44, ""),
            ("- Bölüm 7 -", 7, ""),
        ] {
            let h = heading(line).unwrap_or_else(|| panic!("{line}"));
            assert_eq!(
                (h.kind, h.number, h.title.as_str(), h.loose),
                (Kind::Chapter, Some(number), title, false),
                "{line}"
            );
        }
        assert!(heading("Chapter One was the hardest to write.").unwrap().loose);
        for line in ["Part Two", "2. Kısım", "KISIM II", "İkinci Kitap"] {
            let h = heading(line).unwrap();
            assert_eq!((h.kind, h.number), (Kind::Part, Some(2)), "{line}");
        }
        assert_eq!(heading("Prolog: 1943").unwrap().title, "Prolog: 1943");
        assert_eq!(heading("SON BÖLÜM").unwrap().kind, Kind::Named);
    }

    #[test]
    fn ordinary_lines_are_not_chapters() {
        for line in [
            "Üç bölüm okudu.",
            "Bölüm 3'te her şey değişti.",
            "Chapter",
            "Parting is hard.",
            "“Chapter 3,” she said.",
            "Bölüm bölüm okudu",
            "",
            "…",
        ] {
            assert_eq!(heading(line), None, "{line}");
        }
    }

    #[test]
    fn numbers_alone_or_before_a_title() {
        assert_eq!(numbered("3"), Some((3, String::new())));
        assert_eq!(numbered("- IV -"), Some((4, String::new())));
        assert_eq!(numbered("ÜÇ"), Some((3, String::new())));
        assert_eq!(numbered("3. The Sea"), Some((3, "The Sea".into())));
        for line in ["1984", "3 kişi geldi", "mix", "IIII", "VX", "i"] {
            assert_eq!(numbered(line), None, "{line}");
        }
    }

    #[test]
    fn ornaments() {
        for line in ["***", "* * *", "#", "⁂", "---", "- - -", "~", "❦", "\u{f0a7}", "◆"] {
            assert!(is_ornament(line), "{line}");
        }
        for line in ["", "  ", "—", "...", "…", "?!", "a", "👍", "❤", "* a"] {
            assert!(!is_ornament(line), "{line}");
        }
    }

    #[test]
    fn names_are_equal_in_any_case() {
        assert_eq!(key("IŞIL  Aydın"), key("Işıl aydın"));
        assert_eq!(key("İLYAS"), key("ilyas"));
        assert_ne!(key("Oya"), key("Öya"));
    }
}
