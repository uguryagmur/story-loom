//! Letters and words in every language: upper and lower case, sorting, where words begin and end.
//!
//! Turkish pairs i/İ and ı/I, so the usual conversions give wrong results.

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
    match lang {
        // Σ at the end of a word is ς, which only the conversion of whole texts knows.
        Language::Greek => s.replace('İ', "i").to_lowercase(),
        _ => s.chars().map(|c| lower_char(lang, c)).collect(),
    }
}
pub fn upper(lang: Language, s: &str) -> String {
    match lang {
        Language::Turkish => s.replace('i', "İ").to_uppercase(),
        Language::Greek => without_accents(&composed(s)).to_uppercase(),
        _ => s.to_uppercase(),
    }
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
mod languages;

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
    fn greek_case() {
        let lower = |s| lower(Language::Greek, s);
        let upper = |s| upper(Language::Greek, s);
        assert_eq!(lower("Ο ΣΟΦΟΣ ΟΔΥΣΣΕΑΣ, Σ."), "ο σοφος οδυσσεας, σ.");
        assert_eq!(lower("İZMİR"), "izmir");
        assert_eq!(upper("Μάιος, ρολόι, προϊόν, Ταΰγετος"), "ΜΑΪΟΣ, ΡΟΛΟΪ, ΠΡΟΪΟΝ, ΤΑΫΓΕΤΟΣ");
        assert_eq!(upper("ᾠδή και\u{301} café"), "ΩΔΗ ΚΑΙ CAFÉ");
    }

    #[test]
    fn only_the_dotted_capital_has_a_longer_lower_case() {
        let longer = (char::MIN..=char::MAX).filter(|c| c.to_lowercase().count() > 1);
        assert_eq!(longer.collect::<String>(), "İ");
    }
}
