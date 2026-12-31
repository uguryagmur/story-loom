//! The letters of both languages: lower case, composed accents, vowels.

use loom_core::Language;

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

/// Letters of other scripts are not ours to judge.
pub fn is_latin(c: char) -> bool {
    c.is_ascii() || matches!(c, '\u{c0}'..='\u{24f}' | '\u{1e00}'..='\u{1eff}')
}
