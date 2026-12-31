//! Letters and words in every language: upper and lower case, sorting, where words begin and end.
//!
//! Turkish pairs i/İ and ı/I, so the usual conversions give wrong results.

#[cfg(test)] mod oldcmp;
mod outside;
mod sort;
pub(crate) mod words;

use crate::Language;
pub(crate) use outside::is_outside;
pub use sort::compare;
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
    let low = s.chars().map(|c| lower_char(lang, c)).collect();
    if lang == Language::Greek && s.contains('Σ') { with_final_sigmas(s, low) } else { low }
}
pub fn upper(lang: Language, s: &str) -> String {
    match lang {
        Language::Turkish => s.replace('i', "İ").to_uppercase(),
        Language::Greek => without_accents(s).to_uppercase(),
        _ => s.to_uppercase(),
    }
}

/// Σ at the end of a word is ς, everywhere else σ. `low` has as many characters as `s`.
fn with_final_sigmas(s: &str, low: String) -> String {
    let mut in_word = false;
    let mut next = s.chars().skip(1);
    let mut one = |(c, low): (char, char)| {
        let ends = in_word && !next.next().is_some_and(char::is_alphabetic);
        in_word = c.is_alphabetic();
        if c == 'Σ' && ends { 'ς' } else { low }
    };
    s.chars().zip(low.chars()).map(&mut one).collect()
}

/// Greek capitals have no accents: "Μάιος" is "ΜΑΪΟΣ". The two dots stay, and where an accent has
/// kept two vowels apart they take its place.
fn without_accents(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut apart = false;
    for c in s.chars() {
        let plain = greek_base(c);
        out.push(plain);
        let dots = matches!(c, 'ϊ' | 'ΐ' | 'ϋ' | 'ΰ' | 'Ϊ' | 'Ϋ') || (apart && matches!(c, 'ι' | 'υ'));
        if dots {
            out.push('\u{308}');
        }
        apart = matches!(c, 'ά' | 'έ' | 'ό' | 'ύ' | 'Ά' | 'Έ' | 'Ό' | 'Ύ');
    }
    composed(&out)
}

/// A Greek letter without its accents and breathings; every other character as it is.
pub(crate) fn greek_base(c: char) -> char {
    match c {
        '\u{386}'..='\u{3ce}' | '\u{1f00}'..='\u{1fff}' => c.nfd().next().unwrap_or(c),
        _ => c,
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use Language::{EnglishUk, EnglishUs, Turkish};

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
}
