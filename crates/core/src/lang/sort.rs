//! Alphabetical order. Every language has its own: in Swedish å, ä and ö are the last letters, in
//! Czech ch follows h, Chinese goes by the sound of the characters.
//!
//! The rules are those of Unicode (CLDR). `collation.postcard` has only what the languages of the
//! app need; `tools/collation` makes it.

use crate::Language;
use icu_collator::{
    Collator, CollatorPreferences,
    preferences::{CollationCaseFirst, CollationNumericOrdering},
};
use icu_locale_core::LanguageIdentifier;
use icu_provider_blob::BlobDataProvider;
use std::{cmp::Ordering, sync::OnceLock};

static RULES: &[u8] = include_bytes!("collation.postcard");
static SORTERS: [OnceLock<Collator>; Language::ALL.len()] = [const { OnceLock::new() }; Language::ALL.len()];

/// Alphabetical order for names and titles; numbers inside sort by value ("Bölüm 2" before "Bölüm 10").
/// Accents, then case, decide only between names that are otherwise the same.
pub fn compare(lang: Language, a: &str, b: &str) -> Ordering {
    let sorter = SORTERS[lang as usize].get_or_init(|| sorter(lang));
    sorter.as_borrowed().compare(a, b).then_with(|| a.cmp(b))
}

fn sorter(lang: Language) -> Collator {
    let rules = BlobDataProvider::try_new_from_static_blob(RULES).expect("the rules are part of the program");
    let with = |code: &str| {
        let code: LanguageIdentifier = code.parse().ok()?;
        let mut wanted = CollatorPreferences::default();
        wanted.locale_preferences = (&code).into();
        wanted.numeric_ordering = Some(CollationNumericOrdering::True);
        wanted.case_first = Some(CollationCaseFirst::Upper);
        Collator::try_new_with_buffer_provider(&rules, wanted, Default::default()).ok()
    };
    // Unicode has both kinds of Norwegian under one name.
    let code = if lang == Language::Norwegian { "no" } else { lang.code() };
    // English, German and others have no rules of their own.
    with(code).or_else(|| with("und")).expect("the general rules are part of the program")
}

#[cfg(test)]
mod tests {
    use super::*;
    use Language::*;

    fn sorted<'a>(lang: Language, names: &[&'a str]) -> Vec<&'a str> {
        let mut v = names.to_vec();
        v.reverse();
        v.sort_by(|a, b| compare(lang, a, b));
        v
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
