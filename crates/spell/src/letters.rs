//! The letters of the languages: lower case, composed accents, vowels.

use loom_core::{Language, Script};
use unicode_normalization::UnicodeNormalization;

/// Lower case letter by letter; Turkish pairs I/ı and İ/i.
pub fn lower_char(lang: Language, c: char) -> char {
    match (lang, c) {
        (Language::Turkish, 'I') => 'ı',
        (_, 'İ') => 'i',
        _ if c.is_ascii() => c.to_ascii_lowercase(),
        _ => c.to_lowercase().next().unwrap_or(c),
    }
}

pub fn upper_char(lang: Language, c: char) -> char {
    match (lang, c) {
        (Language::Turkish, 'i') => 'İ',
        _ if c.is_ascii() => c.to_ascii_uppercase(),
        _ => c.to_uppercase().next().unwrap_or(c),
    }
}

pub fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '’' | '‘' | 'ʼ' | '`' | '´')
}

/// The letters of a word with one kind of apostrophe, accents joined to their letters
/// (macOS likes to keep them apart) and without soft hyphens.
pub fn letters(word: &str) -> Vec<char> {
    let mut out: Vec<char> = Vec::with_capacity(word.len());
    for c in word.chars() {
        match c {
            _ if c.is_ascii_alphabetic() => out.push(c),
            _ if is_apostrophe(c) => out.push('\''),
            '\u{ad}' | '\u{200b}'..='\u{200d}' | '\u{2060}' => {}
            '\u{300}'..='\u{36f}' => match out.last_mut() {
                Some(last) => *last = compose(*last, c),
                None => out.push(c),
            },
            _ => out.push(c),
        }
    }
    out
}

/// The letters of a word as the dictionary of the language has them: Korean syllables taken apart
/// into their letters, Arabic without vowel signs, Cyrillic without the marks of stress.
pub fn spelled(lang: Language, word: &str) -> Vec<char> {
    let script = lang.script();
    if matches!(lang, Language::Turkish | Language::EnglishUs | Language::EnglishUk) {
        return letters(word);
    }
    let mut out: Vec<char> = Vec::with_capacity(word.len());
    let mut add = |c: char| match c {
        '\u{ad}' | '\u{200b}'..='\u{200d}' | '\u{2060}' => {}
        '\u{300}'..='\u{36f}' if script != Script::Latin => {}
        '\u{610}'..='\u{61a}' | '\u{640}' | '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{6d6}'..='\u{6ed}' => {}
        'ٱ' => out.push('ا'),
        // Romanian on older keyboards.
        'ş' if lang == Language::Romanian => out.push('ș'),
        'ţ' if lang == Language::Romanian => out.push('ț'),
        'Ş' if lang == Language::Romanian => out.push('Ș'),
        'Ţ' if lang == Language::Romanian => out.push('Ț'),
        // Dutch has a character for both letters, which hardly anybody writes.
        'ĳ' => out.extend(['i', 'j']),
        'Ĳ' => out.extend(['I', 'J']),
        _ if is_apostrophe(c) => out.push('\''),
        _ => out.push(c),
    };
    match script {
        Script::Hangul => word.nfd().for_each(&mut add),
        _ if word.is_ascii() => word.chars().for_each(&mut add),
        _ => word.nfc().for_each(&mut add),
    }
    out
}

/// What the author sees of letters made by [`spelled`].
pub fn written(lang: Language, letters: impl IntoIterator<Item = char>) -> String {
    match lang.script() {
        Script::Hangul => letters.into_iter().nfc().collect(),
        _ => letters.into_iter().collect(),
    }
}

fn compose(base: char, mark: char) -> char {
    let row = match mark {
        '\u{300}' => "aàeèiìoòuùAÀEÈIÌOÒUÙ",
        '\u{301}' => "aáeéiíoóuúAÁEÉIÍOÓUÚ",
        '\u{302}' => "aâeêiîoôuûAÂEÊIÎOÔUÛ",
        '\u{303}' => "aãnñoõAÃNÑOÕ",
        '\u{306}' => "gğGĞ",
        '\u{307}' => "IİiiııII",
        '\u{308}' => "aäeëiïoöuüAÄEËIÏOÖUÜ",
        '\u{30a}' => "aåAÅ",
        '\u{327}' => "cçsşCÇSŞ",
        _ => return base,
    };
    let mut pairs = row.chars();
    while let (Some(from), Some(to)) = (pairs.next(), pairs.next()) {
        if from == base {
            return to;
        }
    }
    base
}

/// The letter without an accent the language does not need: kâğıt, café.
pub fn fold(lang: Language, c: char) -> char {
    match c {
        'â' => 'a',
        'î' => 'i',
        'û' => 'u',
        _ if lang == Language::Turkish || c.is_ascii() => c,
        'à' | 'á' | 'ä' | 'ã' | 'å' => 'a',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'ï' => 'i',
        'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
        'ù' | 'ú' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        _ => c,
    }
}

pub fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'ı' | 'i' | 'o' | 'ö' | 'u' | 'ü' | 'â' | 'î' | 'û')
}

/// Whether the letter is one of the script of the language. Others are not ours to judge.
pub fn is_own(lang: Language, c: char) -> bool {
    match lang.script() {
        Script::Latin => c.is_alphabetic() && is_latin(c),
        Script::Cyrillic => matches!(c, '\u{400}'..='\u{52f}'),
        Script::Greek => c.is_alphabetic() && matches!(c, '\u{370}'..='\u{3ff}' | '\u{1f00}'..='\u{1fff}'),
        Script::Arabic => c.is_alphabetic() && matches!(c, '\u{620}'..='\u{6ff}'),
        Script::Devanagari => matches!(c, '\u{900}'..='\u{963}' | '\u{971}'..='\u{97f}'),
        Script::Hangul => matches!(c, '\u{1100}'..='\u{11ff}'),
        Script::Japanese | Script::Chinese => false,
    }
}

/// Latin letters.
pub fn is_latin(c: char) -> bool {
    c.is_ascii() || matches!(c, '\u{c0}'..='\u{24f}' | '\u{1e00}'..='\u{1eff}')
}
