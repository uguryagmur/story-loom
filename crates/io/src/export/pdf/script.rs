//! What the letters of each script ask of the typesetter.

use harfrust::Script;
use loom_core::Language;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Latin, Cyrillic, Greek: letters that stand side by side.
    Letters,
    /// Arabic and Hindi: the letters of a word hang together, and no room may come between them.
    Joined,
    /// Korean: syllables in words.
    Syllables,
    /// Chinese characters, kana and their signs: a line may end between any two of them.
    Free,
}

pub fn is_free(c: char) -> bool {
    script_of(c) == Some(Script::HAN)
}

/// `None` for signs that all scripts share.
pub fn script_of(c: char) -> Option<Script> {
    Some(match c as u32 {
        0x41..=0x5a | 0x61..=0x7a | 0xaa | 0xba | 0xc0..=0xd6 | 0xd8..=0xf6 | 0xf8..=0x2af => Script::LATIN,
        0x1e00..=0x1eff | 0xfb00..=0xfb06 => Script::LATIN,
        0x370..=0x37d | 0x37f..=0x386 | 0x388..=0x3ff | 0x1f00..=0x1fff => Script::GREEK,
        0x400..=0x52f | 0x1c80..=0x1c8f | 0x2de0..=0x2dff | 0xa640..=0xa69f => Script::CYRILLIC,
        0x600..=0x6ff | 0x750..=0x77f | 0x870..=0x8ff | 0xfb50..=0xfdff | 0xfe70..=0xfefe => Script::ARABIC,
        0x900..=0x97f | 0x1cd0..=0x1cff | 0xa8e0..=0xa8ff => Script::DEVANAGARI,
        0x1100..=0x11ff | 0x3130..=0x318f | 0xa960..=0xa97f | 0xac00..=0xd7ff => Script::HANGUL,
        // Kana and Chinese characters are set together; one script does for both.
        0x2e80..=0x312f | 0x3190..=0x9fff | 0xf900..=0xfaff | 0xff00..=0xffef | 0x20000..=0x3ffff => {
            Script::HAN
        }
        _ => return None,
    })
}

pub fn kind_of(script: Script) -> Kind {
    match script {
        Script::ARABIC | Script::DEVANAGARI => Kind::Joined,
        Script::HANGUL => Kind::Syllables,
        Script::HAN => Kind::Free,
        _ => Kind::Letters,
    }
}

/// The script most of the book is in, if it is not one of [`Kind::Letters`].
pub fn main_script(language: Language) -> Option<Script> {
    use loom_core::Script as S;
    match language.script() {
        S::Arabic => Some(Script::ARABIC),
        S::Devanagari => Some(Script::DEVANAGARI),
        S::Hangul => Some(Script::HANGUL),
        S::Japanese | S::Chinese => Some(Script::HAN),
        S::Latin | S::Cyrillic | S::Greek => None,
    }
}

/// Whether a text may have letters that need more than [`Kind::Letters`]: a quick look at a byte.
pub fn is_rare(byte: u8) -> bool {
    byte >= 0xd6 && !matches!(byte, 0xe1 | 0xe2)
}

/// Signs that are as wide as a character in Chinese and Japanese, and narrow everywhere else.
pub fn is_wide_there(c: char) -> bool {
    matches!(c, '“' | '”' | '‘' | '’' | '…' | '‥' | '—' | '―' | '·')
}
pub fn is_kana(c: char) -> bool {
    matches!(c, '\u{3041}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}' | '\u{ff66}'..='\u{ff9f}')
}

pub fn opens(c: char) -> bool {
    "「『（【〈《〔［｛〖〘〝“‘".contains(c)
}
pub fn closes(c: char) -> bool {
    "、。，．」』）】〉》〕］｝〗〙〟”’".contains(c)
}
/// Of two full-width signs one gives up the empty half between them: 」「 or 。」.
pub fn squeezes(a: char, b: char) -> bool {
    (closes(a) && (closes(b) || opens(b))) || (opens(a) && opens(b))
}

/// Whether a line may end between two signs, one of which is [`Kind::Free`].
pub fn may_part(a: char, b: char) -> bool {
    const NOT_FIRST: &str =
        "・：；？！ー々〻ヽヾゝゞ゛゜～〜％ぁぃぅぇぉっゃゅょゎゕゖァィゥェォッャュョヮヵヶ,.:;!?)]}%»›·";
    const NOT_LAST: &str = "￥＄([{«‹$¥£€№";
    const PAIRS: &str = "—―…‥";
    !(closes(b) || NOT_FIRST.contains(b))
        && !(opens(a) || NOT_LAST.contains(a))
        && !(a == b && PAIRS.contains(a))
}

/// Whether a little room belongs between two signs: a Latin word or number in Japanese or Chinese.
pub fn wants_air(a: char, b: char) -> bool {
    let word = |c: char| c.is_alphanumeric();
    word(a) && word(b) && is_free(a) != is_free(b)
}

/// Whether two Arabic letters are written in one stroke.
pub fn joins(before: &str, next: char) -> bool {
    let mark = |c: char| matches!(c, '\u{610}'..='\u{61a}' | '\u{64b}'..='\u{65f}' | '\u{670}');
    let letter = |c: char| script_of(c) == Some(Script::ARABIC) && c.is_alphabetic() && !mark(c);
    let last = before.chars().rev().find(|c| !mark(*c));
    letter(next) && next != 'ء' && last.is_some_and(|c| letter(c) && !"اأإآٱدذرزژڈڑوؤۇۆۈةء".contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_keep_signs_where_they_belong() {
        for (a, b) in
            [('た', '。'), ('た', '」'), ('「', 'い'), ('き', 'ゃ'), ('…', '…'), ('コ', 'ー'), ('好', '，')]
        {
            assert!(!may_part(a, b), "{a}{b}");
        }
        for (a, b) in [('い', 'つ'), ('。', 'そ'), ('」', 'と'), ('す', '「'), ('年', '1'), ('…', 'あ')]
        {
            assert!(may_part(a, b), "{a}{b}");
        }
    }

    #[test]
    fn arabic_letters_know_their_neighbours() {
        assert!(joins("كت", 'ا') && joins("بَ", 'ي'));
        assert!(!joins("كتا", 'ب') && !joins("ب ", 'ت') && !joins("a", 'ت') && !joins("", 'ت'));
    }

    #[test]
    fn every_language_has_letters_of_its_script() {
        for l in Language::ALL {
            let first = l.native().chars().find(|c| c.is_alphabetic()).unwrap();
            let script = script_of(first).unwrap();
            assert_eq!(kind_of(script), main_script(l).map_or(Kind::Letters, kind_of), "{l:?}");
            let rare = l.native().bytes().any(is_rare);
            assert_eq!(rare, main_script(l).is_some(), "{l:?}");
        }
    }
}
