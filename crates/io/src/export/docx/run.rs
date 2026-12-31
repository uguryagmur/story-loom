//! Stretches of text. Word wants to know which of them are in Arabic, Hebrew or Indian letters:
//! those have a font, a size and an order of their own.

use super::super::escape;
use loom_core::{Language, Script};
use std::fmt::Write;

/// The kinds of letters Word treats in different ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Letters {
    Simple,
    RightToLeft,
    Indian,
}

impl Letters {
    /// Spaces, digits and signs belong to no kind.
    fn of(c: char) -> Option<Self> {
        match c {
            '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}' => {
                Some(Self::RightToLeft)
            }
            '\u{900}'..='\u{dff}' => Some(Self::Indian),
            _ => c.is_alphabetic().then_some(Self::Simple),
        }
    }
    fn usual(language: Language) -> Self {
        match language.script() {
            Script::Arabic => Self::RightToLeft,
            Script::Devanagari => Self::Indian,
            _ => Self::Simple,
        }
    }
    fn mark(self) -> &'static str {
        match self {
            Self::Simple => "",
            Self::RightToLeft => "<w:rtl/>",
            Self::Indian => "<w:cs/>",
        }
    }
}

/// The text in stretches of one kind of letters. What stands between two kinds belongs to the
/// usual letters of the book.
fn stretches(language: Language, text: &str) -> Vec<(Letters, &str)> {
    let usual = Letters::usual(language);
    let mut out: Vec<(Letters, usize)> = vec![(usual, 0)];
    let mut end = 0; // of the last letter
    for (i, c) in text.char_indices() {
        let Some(kind) = Letters::of(c) else { continue };
        let last = out.last().expect("starts with one").0;
        if kind != last {
            if last != usual && kind != usual {
                out.push((usual, end));
            }
            out.push((kind, if kind == usual { end } else { i }));
        }
        end = i + c.len_utf8();
    }
    if out.last().is_some_and(|(kind, _)| *kind != usual) {
        out.push((usual, end));
    }
    let ends: Vec<usize> = out.iter().skip(1).map(|(_, at)| *at).chain([text.len()]).collect();
    let parts = out.iter().zip(ends).map(|((kind, from), to)| (*kind, &text[*from..to]));
    parts.filter(|(_, part)| !part.is_empty()).collect()
}

/// Text in one format, given as run properties.
pub fn text_runs(language: Language, properties: &str, text: &str) -> String {
    let mut o = String::new();
    // Quotation marks and dashes are in Western and Eastern fonts, with different widths.
    let eastern = matches!(language.script(), Script::Japanese | Script::Chinese);
    let hint = if eastern { "<w:rFonts w:hint=\"eastAsia\"/>" } else { "" };
    for (letters, text) in stretches(language, text) {
        o.push_str("<w:r>");
        let mark = letters.mark();
        if !(hint.is_empty() && properties.is_empty() && mark.is_empty()) {
            _ = write!(o, "<w:rPr>{hint}{properties}{mark}</w:rPr>");
        }
        for part in text.split_inclusive(['\t', '\n', '\u{2028}']) {
            let (part, end) = match part.char_indices().next_back() {
                Some((i, '\t')) => (&part[..i], "<w:tab/>"),
                Some((i, '\n' | '\u{2028}')) => (&part[..i], "<w:br/>"),
                _ => (part, ""),
            };
            if !part.is_empty() {
                _ = write!(o, "<w:t xml:space=\"preserve\">{}</w:t>", escape(part));
            }
            o.push_str(end);
        }
        o.push_str("</w:r>");
    }
    o
}

#[cfg(test)]
mod tests {
    use super::{Letters::*, *};

    #[test]
    fn letters_of_another_script_are_runs_of_their_own() {
        let arabic = |s| stretches(Language::Arabic, s);
        assert_eq!(arabic("قال 12!"), [(RightToLeft, "قال 12!")]);
        assert_eq!(
            arabic("في New York, 1943 ليلا"),
            [(RightToLeft, "في "), (Simple, "New York"), (RightToLeft, ", 1943 ليلا")]
        );
        assert_eq!(stretches(Language::Turkish, "Şule 👩‍🚀 3"), [(Simple, "Şule 👩‍🚀 3")]);
        assert_eq!(
            stretches(Language::EnglishUs, "नमस्ते سلام"),
            [(Indian, "नमस्ते"), (Simple, " "), (RightToLeft, "سلام")]
        );
        assert_eq!(stretches(Language::Hindi, ""), []);
        assert!(text_runs(Language::Hindi, "<w:b/>", "क").contains("<w:rPr><w:b/><w:cs/></w:rPr>"));
    }
}
