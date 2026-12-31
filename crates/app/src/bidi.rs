//! Text that is written from right to left, with numbers and other words in it.
//!
//! egui shapes the letters of a word, but puts words one after the other from left to right.
//! `mirror` puts all that is painted into the right order, the editor does it for its own lines.

use unicode_bidi::{Direction, Level, ParagraphBidiInfo, get_base_direction};

/// Characters that are written from right to left, or make others so.
fn turns(c: char) -> bool {
    c >= '\u{590}'
        && matches!(c, '\u{590}'..='\u{8FF}' | '\u{200F}' | '\u{202B}' | '\u{202E}' | '\u{2067}'
            | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFE}' | '\u{10800}'..='\u{10FFF}' | '\u{1E800}'..='\u{1EFFF}')
}
/// Whether anything in a text is written from right to left. Quick, so that nobody has to wonder.
pub fn has_rtl(text: &str) -> bool {
    text.chars().any(turns)
}

/// Arabic letters and signs: what the Arabic fonts of the app have and the others do not.
pub fn is_arabic(c: char) -> bool {
    matches!(c, '\u{600}'..='\u{6FF}' | '\u{750}'..='\u{77F}' | '\u{8A0}'..='\u{8FF}'
        | '\u{FB50}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFE}')
}

/// Whether a paragraph goes from right to left: its first letter decides, and `otherwise` if it
/// has none.
pub fn is_rtl(text: &str, otherwise: bool) -> bool {
    if !otherwise && !has_rtl(text) {
        return false;
    }
    match get_base_direction(text) {
        Direction::Rtl => true,
        Direction::Ltr => false,
        Direction::Mixed => otherwise,
    }
}

fn level(rtl: bool) -> Level {
    if rtl { Level::rtl() } else { Level::ltr() }
}

/// For each byte of a paragraph how deep it stands in texts of the other direction; odd ones go
/// from right to left.
pub fn levels(text: &str, rtl: bool) -> Vec<Level> {
    ParagraphBidiInfo::new(text, Some(level(rtl))).levels
}

/// The places of the characters of one line from left to right, given their levels in the
/// paragraph. Spaces at the end of the line stay at its end.
pub fn order(chars: &[char], levels: &[Level], rtl: bool) -> Vec<usize> {
    let mut levels = levels.to_vec();
    let (mut end, base) = (true, level(rtl));
    for (c, l) in chars.iter().zip(&mut levels).rev() {
        end = *c == '\t' || (end && (c.is_whitespace() || matches!(c, '\u{2066}'..='\u{2069}')));
        if end {
            *l = base;
        }
    }
    ParagraphBidiInfo::reorder_visual(&levels)
}

const PAIRS: [char; 14] = ['(', ')', '[', ']', '{', '}', '<', '>', '«', '»', '‹', '›', '≤', '≥'];
/// Whether a character looks the other way in a text from right to left, as a bracket does.
pub fn has_pair(c: char) -> bool {
    PAIRS.contains(&c)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Capitals stand for Hebrew letters, as in the examples of Unicode.
    fn real(c: char) -> char {
        match c {
            'A'..='Z' => char::from_u32(0x5D0 + c as u32 - 'A' as u32).expect("a Hebrew letter"),
            // Isolates, which are not seen.
            '>' => '\u{2067}',
            '<' => '\u{2066}',
            '=' => '\u{2069}',
            c => c,
        }
    }
    /// The other one of a pair of brackets.
    fn mirrored(c: char) -> char {
        PAIRS.iter().position(|p| *p == c).map_or(c, |i| PAIRS[i ^ 1])
    }
    fn seen(text: &str, rtl: bool) -> String {
        let chars: Vec<char> = text.chars().collect();
        let written: String = chars.iter().copied().map(real).collect();
        let by_byte = levels(&written, rtl);
        let levels: Vec<Level> = written.char_indices().map(|(i, _)| by_byte[i]).collect();
        let written: Vec<char> = written.chars().collect();
        let shown = |i: usize| if levels[i].is_rtl() { mirrored(chars[i]) } else { chars[i] };
        let order =
            order(&written, &levels, rtl).into_iter().filter(|i| !"<>=".contains(chars[*i])).map(shown);
        order.collect()
    }

    #[test]
    fn the_examples_of_unicode() {
        for (text, rtl, looks) in [
            // UAX #9, 3.4, Reordering Resolved Levels.
            ("car means CAR.", false, "car means RAC."),
            ("<car MEANS CAR.=", true, "car RAC SNAEM."),
            (">car MEANS CAR.=", true, ".RAC SNAEM car"),
            (
                "he said “>car MEANS CAR=.” “>IT DOES=,” she agreed.",
                false,
                "he said “RAC SNAEM car.” “SEOD TI,” she agreed.",
            ),
            ("DID YOU SAY ’<he said “>car MEANS CAR=”=‘?", true, "?‘he said “RAC SNAEM car”’ YAS UOY DID"),
            // Numbers go on from left to right.
            ("PRICE 1234 NOW", true, "WON 1234 ECIRP"),
            ("PRICE 12.5, 3-4", true, "3-4 ,12.5 ECIRP"),
            ("IT IS 50% ok", true, "ok 50% SI TI"),
            ("abc DEF 123 ghi", false, "abc 123 FED ghi"),
            // A bracket belongs to the words around it: rule N0.
            ("ab(CD EF)gh", true, "gh(FE DC)ab"),
            ("smith (FABRIKAM ARABIC) HEBREW", true, "WERBEH (CIBARA MAKIRBAF) smith"),
            ("FOO(BAR) x", false, "(RAB)OOF x"),
            // The space at the end of a line stays at its end: rule L1.
            ("abc DEF ", false, "abc FED "),
            ("DEF abc ", true, " abc FED"),
            ("only latin.", false, "only latin."),
        ] {
            assert_eq!(seen(text, rtl), looks, "{text}");
        }
    }

    #[test]
    fn the_first_letter_decides() {
        for (text, otherwise, rtl) in [
            ("«نعم» abc", false, true),
            ("“Ela” نعم", true, false),
            ("1987…", false, false),
            ("1987…", true, true),
            ("", true, true),
            ("", false, false),
        ] {
            assert_eq!(is_rtl(text, otherwise), rtl, "{text}");
        }
    }
}
