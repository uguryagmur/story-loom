//! The languages a book can be written in and the app can speak. Adding one: AGENTS.md.

use serde::{Deserialize, Serialize};

/// The names are stored in the files: never rename one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Language {
    Turkish,
    #[default]
    EnglishUs,
    EnglishUk,
    Arabic,
    /// Simplified.
    Chinese,
    Czech,
    Dutch,
    Finnish,
    French,
    German,
    Greek,
    Hindi,
    Indonesian,
    Italian,
    Japanese,
    Korean,
    /// Bokmål.
    Norwegian,
    Polish,
    /// Brazilian.
    Portuguese,
    Romanian,
    Russian,
    Spanish,
    Swedish,
    Ukrainian,
    Vietnamese,
}

/// The letters a language is written in, as far as fonts and line breaks care.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Script {
    Latin,
    Cyrillic,
    Greek,
    Arabic,
    Devanagari,
    Hangul,
    Japanese,
    Chinese,
}

/// Quotation marks: for speech, and for a quotation inside it. French ones have their space inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quotes {
    pub open: &'static str,
    pub close: &'static str,
    pub inner_open: &'static str,
    pub inner_close: &'static str,
}

struct Facts {
    /// For `lang` in files and the system: `de-DE`.
    locale: &'static str,
    name: &'static str,
    native: &'static str,
    script: Script,
    quotes: [&'static str; 4],
}

impl Language {
    /// English and Turkish first, then by their own names.
    pub const ALL: [Self; 25] = [
        Self::EnglishUs,
        Self::EnglishUk,
        Self::Turkish,
        Self::Indonesian,
        Self::Czech,
        Self::German,
        Self::Spanish,
        Self::French,
        Self::Italian,
        Self::Dutch,
        Self::Norwegian,
        Self::Polish,
        Self::Portuguese,
        Self::Romanian,
        Self::Finnish,
        Self::Swedish,
        Self::Vietnamese,
        Self::Greek,
        Self::Russian,
        Self::Ukrainian,
        Self::Arabic,
        Self::Hindi,
        Self::Korean,
        Self::Japanese,
        Self::Chinese,
    ];

    #[rustfmt::skip]
    fn facts(self) -> Facts {
        use Script::*;
        let f = |locale, name, native, script, quotes| Facts { locale, name, native, script, quotes };
        match self {
            Self::Turkish => f("tr-TR", "Turkish", "Türkçe", Latin, ["“", "”", "‘", "’"]),
            Self::EnglishUs => f("en-US", "English (US)", "English (US)", Latin, ["“", "”", "‘", "’"]),
            Self::EnglishUk => f("en-GB", "English (UK)", "English (UK)", Latin, ["“", "”", "‘", "’"]),
            Self::Arabic => f("ar-SA", "Arabic", "العربية", Arabic, ["«", "»", "“", "”"]),
            Self::Chinese => f("zh-CN", "Chinese", "中文", Chinese, ["“", "”", "‘", "’"]),
            Self::Czech => f("cs-CZ", "Czech", "Čeština", Latin, ["„", "“", "‚", "‘"]),
            Self::Dutch => f("nl-NL", "Dutch", "Nederlands", Latin, ["‘", "’", "“", "”"]),
            Self::Finnish => f("fi-FI", "Finnish", "Suomi", Latin, ["”", "”", "’", "’"]),
            Self::French => f("fr-FR", "French", "Français", Latin, ["«\u{a0}", "\u{a0}»", "“", "”"]),
            Self::German => f("de-DE", "German", "Deutsch", Latin, ["„", "“", "‚", "‘"]),
            Self::Greek => f("el-GR", "Greek", "Ελληνικά", Greek, ["«", "»", "“", "”"]),
            Self::Hindi => f("hi-IN", "Hindi", "हिन्दी", Devanagari, ["“", "”", "‘", "’"]),
            Self::Indonesian => f("id-ID", "Indonesian", "Bahasa Indonesia", Latin, ["“", "”", "‘", "’"]),
            Self::Italian => f("it-IT", "Italian", "Italiano", Latin, ["«", "»", "“", "”"]),
            Self::Japanese => f("ja-JP", "Japanese", "日本語", Japanese, ["「", "」", "『", "』"]),
            Self::Korean => f("ko-KR", "Korean", "한국어", Hangul, ["“", "”", "‘", "’"]),
            Self::Norwegian => f("nb-NO", "Norwegian", "Norsk", Latin, ["«", "»", "‘", "’"]),
            Self::Polish => f("pl-PL", "Polish", "Polski", Latin, ["„", "”", "«", "»"]),
            Self::Portuguese => f("pt-BR", "Portuguese", "Português", Latin, ["“", "”", "‘", "’"]),
            Self::Romanian => f("ro-RO", "Romanian", "Română", Latin, ["„", "”", "«", "»"]),
            Self::Russian => f("ru-RU", "Russian", "Русский", Cyrillic, ["«", "»", "„", "“"]),
            Self::Spanish => f("es-ES", "Spanish", "Español", Latin, ["«", "»", "“", "”"]),
            Self::Swedish => f("sv-SE", "Swedish", "Svenska", Latin, ["”", "”", "’", "’"]),
            Self::Ukrainian => f("uk-UA", "Ukrainian", "Українська", Cyrillic, ["«", "»", "„", "“"]),
            Self::Vietnamese => f("vi-VN", "Vietnamese", "Tiếng Việt", Latin, ["“", "”", "‘", "’"]),
        }
    }

    /// `de-DE`, for the language marks of files.
    pub fn locale(self) -> &'static str {
        self.facts().locale
    }
    /// Two letters: `de`. Both kinds of English are `en`.
    pub fn code(self) -> &'static str {
        &self.locale()[..2]
    }
    /// In English.
    pub fn name(self) -> &'static str {
        self.facts().name
    }
    /// In the language itself.
    pub fn native(self) -> &'static str {
        self.facts().native
    }
    pub fn script(self) -> Script {
        self.facts().script
    }
    pub fn quotes(self) -> Quotes {
        let [open, close, inner_open, inner_close] = self.facts().quotes;
        Quotes { open, close, inner_open, inner_close }
    }
    /// Written from right to left.
    pub fn rtl(self) -> bool {
        self.script() == Script::Arabic
    }
    /// Has spaces between its words, so that lines break there and words can be looked up.
    pub fn spaced(self) -> bool {
        !matches!(self.script(), Script::Japanese | Script::Chinese)
    }
    /// Authors measure their books in characters, not in words. [`crate::Text::word_count`] counts so.
    pub fn counts_characters(self) -> bool {
        !self.spaced()
    }
    /// The language for a name the system gives: `de_AT.UTF-8`, `zh-Hans-CN`, `no`.
    pub fn from_locale(name: &str) -> Option<Self> {
        let name = name.to_ascii_lowercase();
        let code = name.split(['-', '_', '.', '@']).next().unwrap_or_default();
        match code {
            "en" => {
                let us = ["en", "us", "ca", "ph"];
                let region = name.split(['-', '_', '.', '@']).nth(1).unwrap_or("us");
                Some(if us.contains(&region) || region.contains("utf") {
                    Self::EnglishUs
                } else {
                    Self::EnglishUk
                })
            }
            "no" | "nn" => Some(Self::Norwegian),
            _ => Self::ALL.into_iter().find(|l| l.code() == code),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_language_is_there_once_and_24_have_their_own_code() {
        let codes: BTreeSet<_> = Language::ALL.iter().map(|l| l.code()).collect();
        let wanted = "en es fr de it pt nl pl ru uk tr ar hi ja ko zh vi el sv nb fi cs ro id";
        assert_eq!(codes, wanted.split(' ').collect());
        assert_eq!(Language::ALL.iter().map(|l| l.locale()).collect::<BTreeSet<_>>().len(), 25);
    }

    #[test]
    fn the_names_of_systems_are_understood() {
        for l in Language::ALL {
            assert_eq!(Language::from_locale(l.locale()), Some(l));
        }
        for (name, l) in [
            ("de_AT.UTF-8", Language::German),
            ("zh-Hans-CN", Language::Chinese),
            ("no", Language::Norwegian),
            ("nn_NO", Language::Norwegian),
            ("en", Language::EnglishUs),
            ("en.UTF-8", Language::EnglishUs),
            ("en_AU.UTF-8", Language::EnglishUk),
            ("pt_PT@euro", Language::Portuguese),
        ] {
            assert_eq!(Language::from_locale(name), Some(l), "{name}");
        }
        assert_eq!(Language::from_locale("C.UTF-8"), None);
        assert_eq!(Language::from_locale(""), None);
    }

    #[test]
    fn stored_names_stay() {
        let names = serde_json::to_string(&Language::ALL[..4]).unwrap();
        assert_eq!(names, r#"["EnglishUs","EnglishUk","Turkish","Indonesian"]"#);
    }
}
