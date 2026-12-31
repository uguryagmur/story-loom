//! Chapters that are not counted: prologues, epilogues and the like.

/// In lower case. Greek also without accents, since capitals have none.
#[rustfmt::skip]
const OUTSIDE: &[&str] = &[
    // English
    "prologue", "prolog", "epilogue", "epilog", "preface", "foreword", "afterword", "introduction", "interlude",
    // Turkish
    "önsöz", "ön söz", "sonsöz", "son söz", "giriş",
    // Arabic
    "مقدمة", "المقدمة", "تمهيد", "توطئة", "استهلال", "خاتمة", "الخاتمة", "فاصل",
    // Chinese
    "序", "序章", "序言", "楔子", "引子", "引言", "前言", "尾声", "终章", "后记", "跋", "间章", "幕间",
    // Czech
    "předmluva", "doslov", "úvod", "mezihra", "závěr",
    // Dutch
    "proloog", "epiloog", "voorwoord", "nawoord", "inleiding", "intermezzo",
    // Finnish
    "prologi", "epilogi", "esipuhe", "alkusanat", "jälkisanat", "loppusanat", "johdanto", "välisoitto",
    // French
    "épilogue", "préface", "postface", "avant-propos", "interlude", "intermède",
    // German
    "vorwort", "nachwort", "einleitung", "einführung", "zwischenspiel",
    // Greek
    "πρόλογος", "προλογος", "επίλογος", "επιλογος", "εισαγωγή", "εισαγωγη", "ιντερλούδιο", "ιντερλουδιο",
    // Hindi
    "प्रस्तावना", "उपसंहार", "भूमिका", "प्राक्कथन", "आमुख",
    // Indonesian
    "prakata", "kata pengantar", "pendahuluan", "penutup",
    // Italian
    "prologo", "epilogo", "prefazione", "postfazione", "premessa", "introduzione", "interludio",
    // Japanese
    "プロローグ", "エピローグ", "終章", "序文", "前書き", "まえがき", "はじめに", "後書き", "あとがき", "おわりに", "幕間",
    // Korean
    "프롤로그", "에필로그", "서장", "종장", "서문", "머리말", "맺음말", "후기", "막간",
    // Norwegian
    "forord", "etterord", "innledning", "mellomspill",
    // Polish
    "przedmowa", "posłowie", "wstęp", "wprowadzenie", "interludium", "zakończenie",
    // Portuguese
    "prólogo", "epílogo", "prefácio", "posfácio", "introdução", "interlúdio",
    // Romanian
    "prefață", "postfață", "cuvânt înainte", "introducere", "interludiu",
    // Russian
    "пролог", "эпилог", "предисловие", "послесловие", "введение", "вступление", "интерлюдия",
    // Spanish
    "prefacio", "epílogo", "introducción", "interludio",
    // Swedish
    "förord", "efterord", "inledning", "mellanspel",
    // Ukrainian
    "епілог", "передмова", "післямова", "вступ", "інтерлюдія",
    // Vietnamese
    "mở đầu", "lời mở đầu", "lời nói đầu", "lời tựa", "lời kết", "lời bạt", "vĩ thanh",
];

/// "Prologue" and "Prologue: The storm", but not "Introduction to flying". The title is in lower case.
pub(crate) fn is_outside(title: &str) -> bool {
    let ends = |rest: &str| rest.is_empty() || rest.starts_with([':', '：', '.', '–', '—', '-']);
    let title = title.trim();
    OUTSIDE.iter().any(|w| title.strip_prefix(w).is_some_and(|rest| ends(rest.trim_start())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Language::*,
        lang::{lower, upper},
    };

    #[test]
    fn every_language_has_its_words() {
        for (lang, title) in [
            (EnglishUs, "Prologue"),
            (EnglishUk, "Foreword"),
            (Turkish, "Giriş"),
            (Indonesian, "Kata Pengantar"),
            (Czech, "Předmluva"),
            (German, "Nachwort"),
            (Spanish, "Epílogo"),
            (French, "Avant-propos"),
            (Italian, "Prefazione"),
            (Dutch, "Voorwoord"),
            (Norwegian, "Etterord"),
            (Polish, "Posłowie"),
            (Portuguese, "Prefácio"),
            (Romanian, "Cuvânt înainte"),
            (Finnish, "Esipuhe"),
            (Swedish, "Förord"),
            (Vietnamese, "Lời mở đầu"),
            (Greek, "Πρόλογος"),
            (Russian, "Пролог"),
            (Ukrainian, "Післямова"),
            (Arabic, "المقدمة"),
            (Hindi, "प्रस्तावना"),
            (Korean, "프롤로그"),
            (Japanese, "プロローグ"),
            (Chinese, "序章"),
        ] {
            let outside = |title: &str| is_outside(&lower(lang, title));
            for title in [title.to_string(), upper(lang, title), format!("{title} : 1")] {
                assert!(outside(&title), "{lang:?}: {title}");
            }
            assert!(!outside(&format!("{title}x")) && !outside(&format!("1 {title}")), "{lang:?}");
        }
        assert!(is_outside("序章：海") && !is_outside("第一章") && !is_outside(""));
    }
}
