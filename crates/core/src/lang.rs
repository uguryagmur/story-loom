//! Turkish and English letters: upper and lower case, matching and sorting.
//!
//! Turkish pairs i/İ and ı/I, so the usual conversions give wrong results.

use crate::Language;
use std::cmp::Ordering;
use unicode_normalization::UnicodeNormalization;

/// Every letter as one character. macOS writes the "ş" of a file name as an s and a cedilla, and
/// some programs do so in texts; it looks the same, but is not found, sorted or spelled the same.
pub fn composed(s: &str) -> String {
    s.nfc().collect()
}
/// The name of a file as a title: without its ending, every letter as one character.
pub fn stem(path: &std::path::Path) -> String {
    composed(&path.file_stem().unwrap_or(path.as_os_str()).to_string_lossy())
}

pub fn lower(lang: Language, s: &str) -> String {
    s.chars().map(|c| lower_char(lang, c)).collect()
}
pub fn upper(lang: Language, s: &str) -> String {
    if lang == Language::Turkish { s.replace('i', "İ").to_uppercase() } else { s.to_uppercase() }
}

/// İ is the only letter whose usual lower case is more than one character; it becomes a
/// plain i in every language.
pub(crate) fn lower_char(lang: Language, c: char) -> char {
    match c {
        'I' if lang == Language::Turkish => 'ı',
        'İ' => 'i',
        _ if c.is_ascii() => c.to_ascii_lowercase(),
        _ => c.to_lowercase().next().unwrap_or(c),
    }
}

/// Alphabetical order for names and titles; numbers inside sort by value ("Bölüm 2" before "Bölüm 10").
/// Accents, then case, decide only between names that are otherwise the same.
pub fn compare(lang: Language, a: &str, b: &str) -> Ordering {
    let (low_a, low_b) = (lower(lang, a), lower(lang, b));
    units(lang, &low_a).cmp(&units(lang, &low_b)).then_with(|| low_a.cmp(&low_b)).then_with(|| a.cmp(b))
}

/// What is compared at one place of a name, in sorting order.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Unit<'a> {
    Sign(char),
    /// Digits without leading zeros; the longer number is the greater one.
    Number(usize, &'a str),
    Letter(usize),
}

fn units(lang: Language, s: &str) -> Vec<Unit<'_>> {
    let mut out = Vec::with_capacity(s.len());
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let (unit, len) = if digits > 0 {
            let number = rest[..digits].trim_start_matches('0');
            (Some(Unit::Number(number.len(), number)), digits)
        } else if ('\u{300}'..='\u{36f}').contains(&c) {
            (None, c.len_utf8()) // an accent written as a character of its own
        } else {
            (Some(place(lang, c).map_or(Unit::Sign(c), Unit::Letter)), c.len_utf8())
        };
        out.extend(unit);
        rest = &rest[len..];
    }
    out
}

/// Place of a lower case letter in the alphabet; letters of other scripts come after Latin.
fn place(lang: Language, c: char) -> Option<usize> {
    let alphabet = match lang {
        Language::Turkish => "abcçdefgğhıijklmnoöpqrsştuüvwxyz",
        Language::EnglishUs | Language::EnglishUk => "abcdefghijklmnopqrstuvwxyz",
    };
    let at = |c: char| alphabet.chars().position(|l| l == c);
    at(c).or_else(|| at(base(c))).or_else(|| c.is_alphabetic().then_some(100 + c as usize))
}

/// The letter without its accent.
fn base(c: char) -> char {
    match c {
        'à'..='æ' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
        'ð' | 'ď' | 'đ' => 'd',
        'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => 'g',
        'ĥ' | 'ħ' => 'h',
        'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => 'i',
        'ĵ' => 'j',
        'ķ' => 'k',
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' | 'œ' => 'o',
        'ŕ' | 'ŗ' | 'ř' => 'r',
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' | 'ß' => 's',
        'ţ' | 'ť' | 'ŧ' | 'ț' => 't',
        'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
        'ŵ' => 'w',
        'ý' | 'ÿ' | 'ŷ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        _ => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Language::{EnglishUk, EnglishUs, Turkish};

    fn sorted<'a>(lang: Language, names: &[&'a str]) -> Vec<&'a str> {
        let mut v = names.to_vec();
        v.reverse();
        v.sort_by(|a, b| compare(lang, a, b));
        v
    }

    #[test]
    fn letters_of_a_mac_file_name_are_put_together() {
        let apart = "Gu\u{308}nes\u{327}in I\u{307}kinci Yag\u{306}muru";
        assert_eq!(composed(apart), "Güneşin İkinci Yağmuru");
        assert_eq!(composed("ışık"), "ışık");
        assert_eq!(stem(std::path::Path::new("/x/Kıs\u{327}.v2.docx")), "Kış.v2");
    }

    #[test]
    fn turkish_case() {
        assert_eq!(lower(Turkish, "ISPARTA İzmir ÇĞÖŞÜ"), "ısparta izmir çğöşü");
        assert_eq!(upper(Turkish, "ısparta izmir çğöşü"), "ISPARTA İZMİR ÇĞÖŞÜ");
        assert_eq!((lower(EnglishUs, "ISLE"), upper(EnglishUk, "isle")), ("isle".into(), "ISLE".into()));
        assert_eq!(lower(EnglishUs, "İzmir"), "izmir");
        assert_eq!((lower(Turkish, ""), upper(Turkish, "👩‍🚀")), (String::new(), "👩‍🚀".into()));
    }

    #[test]
    fn only_the_dotted_capital_has_a_longer_lower_case() {
        let longer = (char::MIN..=char::MAX).filter(|c| c.to_lowercase().count() > 1);
        assert_eq!(longer.collect::<String>(), "İ");
    }

    #[test]
    fn turkish_alphabet() {
        let names = [
            "Can", "Çağla", "Deniz", "Gül", "Ğ", "Hale", "Hâle", "Irmak", "İzmir", "Jale", "Oya", "Ömer",
            "Pınar", "Quentin", "Rana", "Suna", "Şule", "Umut", "Ülkü", "Veli", "William", "Xenia", "Yıldız",
            "Zeynep",
        ];
        assert_eq!(sorted(Turkish, &names), names);
        assert_eq!(sorted(Turkish, &["ılık", "Işık", "iğne", "İnci"]), ["ılık", "Işık", "iğne", "İnci"]);
    }

    #[test]
    fn english_keeps_accents_beside_their_letter() {
        let names = ["Cab", "Çelik", "Cub", "Emil", "Émile", "Ernest", "Irmak", "Işıl", "Zoe", "Zoë"];
        assert_eq!(sorted(EnglishUs, &names), names);
        let foreign = ["Ángel", "Đorđe", "Ólafur", "Øyvind", "Řehoř", "Šárka", "Țepeș", "Úrsula", "Ždana"];
        let mixed = ["Zoe", "Tom", "Rita", "Sue", "Oz", "Ute", "Dora", "Anna"];
        let all = sorted(EnglishUs, &[&foreign[..], &mixed].concat());
        assert_eq!(
            all.join(" "),
            "Ángel Anna Dora Đorđe Ólafur Øyvind Oz Řehoř Rita Šárka Sue Țepeș Tom Úrsula Ute Ždana Zoe"
        );
        // Accents typed as characters of their own, as files from a Mac have them.
        assert_eq!(sorted(EnglishUs, &["Zoe", "E\u{301}mile", "Emil"]), ["Emil", "E\u{301}mile", "Zoe"]);
    }

    #[test]
    fn numbers_by_value() {
        let names = ["", "2. Bölüm", "10. Bölüm", "Bölüm 2", "Bölüm 010", "Bölüm 11", "Bölüm Son"];
        assert_eq!(sorted(Turkish, &names), names);
        let huge = "9".repeat(60);
        assert_eq!(compare(Turkish, &huge, &format!("1{huge}")), Ordering::Less);
        assert_eq!(compare(Turkish, "7", "007"), Ordering::Greater);
        assert_eq!(compare(Turkish, "Ayşe", "Ayşe"), Ordering::Equal);
    }
}
