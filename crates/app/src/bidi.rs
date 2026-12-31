//! Text that is written from right to left, with numbers and other words in it.
//!
//! egui shapes the letters of a word, but puts words one after the other from left to right. So
//! whoever shows Arabic has to bring the words into the order in which they are seen.

use crate::i18n;
use eframe::egui::{Context, TextFormat, epaint::text::LayoutJob};
use std::borrow::Cow;
use unicode_bidi::{Direction, Level, ParagraphBidiInfo, get_base_direction};
use unicode_segmentation::UnicodeSegmentation;

/// A sign without width in front of which egui stops shaping letters together.
const APART: char = '\u{200E}';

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

/// The other one of a pair of brackets.
fn mirrored(c: char) -> char {
    const PAIRS: [char; 14] = ['(', ')', '[', ']', '{', '}', '<', '>', '«', '»', '‹', '›', '≤', '≥'];
    PAIRS.iter().position(|p| *p == c).map_or(c, |i| PAIRS[i ^ 1])
}

/// One line for a label, in the order in which egui has to get it to look right. A text without
/// Arabic comes back as it is. Never store it, compare it, or give it to a screen reader.
pub fn line(text: &str) -> Cow<'_, str> {
    if has_rtl(text) { Cow::Owned(turned(text, base(text))) } else { Cow::Borrowed(text) }
}

/// The direction of a label with Arabic in it: that of the menus, if they are in Arabic.
fn base(text: &str) -> bool {
    i18n::language().rtl() || is_rtl(text, false)
}

fn turned(text: &str, rtl: bool) -> String {
    let levels = levels(text, rtl);
    let parts: Vec<(usize, &str)> = text.grapheme_indices(true).collect();
    let firsts: Vec<char> = parts.iter().filter_map(|p| p.1.chars().next()).collect();
    let part_levels: Vec<Level> = parts.iter().map(|p| levels[p.0]).collect();
    let order = order(&firsts, &part_levels, rtl);

    let shaped = |i: usize| is_arabic(firsts[i]);
    let mut out = String::with_capacity(text.len() + 8);
    let mut n = 0;
    while n < order.len() {
        // Arabic letters beside each other: egui turns them around itself.
        let mut end = n + 1;
        while end < order.len() && shaped(order[n]) && shaped(order[end]) && order[end] + 1 == order[end - 1]
        {
            end += 1;
        }
        if n > 0 && shaped(order[n]) && shaped(order[n - 1]) && order[n] != order[n - 1] + 1 {
            out.push(APART);
        }
        for i in order[n..end].iter().rev() {
            match parts[*i].1 {
                part if part_levels[*i].is_rtl() => out.extend(part.chars().map(mirrored)),
                part => out.push_str(part),
            }
        }
        n = end;
    }
    out
}

/// Text for a label of several lines at most `width` wide, with a line break wherever one ends;
/// otherwise like [`line`]. egui must not break the lines itself: it would take the last words first.
/// If [`is_rtl`], the lines belong to the right side.
pub fn wrapped<'a>(ctx: &Context, text: &'a str, format: &TextFormat, width: f32) -> Cow<'a, str> {
    if !has_rtl(text) {
        return Cow::Borrowed(text);
    }
    let measure = |s: &str| {
        let mut job = LayoutJob::single_section(line(s).into_owned(), format.clone());
        job.wrap.max_width = f32::INFINITY;
        ctx.fonts_mut(|f| f.layout_job(job)).size().x
    };
    let space = measure(" ");
    let mut out = String::with_capacity(text.len() + 8);
    for (n, para) in text.split('\n').enumerate() {
        if n > 0 {
            out.push('\n');
        }
        let rtl = base(para);
        let (mut from, mut used) = (0, 0.0);
        let mut at = 0;
        for word in para.split_inclusive(' ') {
            let wide = measure(word.trim_end_matches(' '));
            if at > from && used + wide > width {
                out += &turned(para[from..at].trim_end_matches(' '), rtl);
                out.push('\n');
                (from, used) = (at, 0.0);
            }
            at += word.len();
            used += wide + space;
        }
        out += &turned(&para[from..], rtl);
    }
    Cow::Owned(out)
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

    #[test]
    fn lines_for_egui() {
        assert!(matches!(line("Ağustos — 2027 日本"), Cow::Borrowed(_)));
        // The words are turned, their letters stay as they are, since egui turns them.
        assert_eq!(line("نعم لا"), "لا نعم");
        assert_eq!(line("مفتاح Ela رقم"), "رقم Ela مفتاح");
        assert_eq!(line("Ela: نعم 25"), "Ela: 25 نعم");
        assert_eq!(line("(نعم) abc"), "abc (نعم)");
        assert_eq!(line("قال [abc]!"), "![abc] قال");
    }
}
