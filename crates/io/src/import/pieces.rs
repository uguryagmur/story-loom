//! Paragraphs taken apart and put together again: their words, formats and footnotes.

use super::words;
use loom_core::{Format, Mark, Para, Text};
use std::{ops::Range, sync::Arc};

pub enum Piece<'a> {
    Words(&'a str),
    Note(&'a Arc<Text>),
}

/// The paragraph as stretches of one format, with the footnotes where they belong.
pub fn pieces(p: &Para) -> Vec<(Piece<'_>, Format)> {
    let mut out = vec![];
    let mut notes = p.notes.iter();
    for (range, format) in p.segments() {
        for (i, words) in p.text[range].split(loom_core::NOTE).enumerate() {
            if i > 0 {
                out.extend(notes.next().map(|n| (Piece::Note(n), format)));
            }
            if !words.is_empty() {
                out.push((Piece::Words(words), format));
            }
        }
    }
    out
}

/// The paragraph with its footnotes in brackets, for places that cannot have any.
pub fn without_notes(p: Para) -> Para {
    if p.notes.is_empty() {
        return p;
    }
    let mut out = p.like();
    for (piece, format) in pieces(&p) {
        match piece {
            Piece::Words(s) => out.push(s, format),
            Piece::Note(note) => {
                out.push(" [", Format::default());
                push_line(&mut out, note);
                out.push("]", Format::default());
            }
        }
    }
    out
}

/// Appends a footnote as one line.
fn push_line(to: &mut Para, note: &Text) {
    for (i, p) in note.paras().iter().enumerate() {
        to.push(if i > 0 { " " } else { "" }, Format::default());
        to.push_from(p, 0..p.text.len());
    }
}

/// One paragraph for each line: lines are the only line breaks the app knows.
pub fn lines(p: Para) -> Vec<Para> {
    if !p.text.contains('\u{2028}') {
        return vec![p];
    }
    let mut out = vec![p.like()];
    for (piece, format) in pieces(&p) {
        match piece {
            Piece::Words(s) => {
                for (i, words) in s.split('\u{2028}').enumerate() {
                    if i > 0 {
                        out.push(p.like());
                    }
                    out.last_mut().expect("starts with one").push(words, format);
                }
            }
            Piece::Note(n) => out.last_mut().expect("starts with one").push_note(n.clone(), format),
        }
    }
    out
}

/// The paragraph without spaces and tabs around it: indents come from the style of the book.
pub fn trimmed(p: Para) -> Para {
    let text = p.text.trim();
    if text.len() == p.text.len() {
        return p;
    }
    let start = p.text.len() - p.text.trim_start().len();
    let mut out = p.like();
    out.push_from(&p, start..start + text.len());
    out
}

/// How many bytes a copy of the paragraph takes, with everything in it.
pub fn bytes(p: &Para) -> usize {
    let cells = p.table.iter().flat_map(|t| t.rows.iter().flatten());
    let inner = cells.chain(p.notes.iter().map(|n| &**n)).flat_map(|t| t.paras());
    p.text.len()
        + p.marks.len() * size_of::<Mark>()
        + inner.map(|p| size_of::<Para>() + bytes(p)).sum::<usize>()
}

/// What is longer is no word, and only its start or end counts.
const LONG: usize = 500;

/// The first word of a text, with the signs around it.
pub fn first_word(text: &str) -> Range<usize> {
    let start = text.len() - text.trim_start().len();
    let end = text[start..].char_indices().enumerate().find(|(n, (_, c))| *n == LONG || c.is_whitespace());
    let word = end.map_or(text.len(), |(_, (i, _))| start + i);
    // Without spaces between the words it would be the whole sentence.
    let short = text[start..word].char_indices().take_while(|(_, c)| words::is_spaceless(*c)).count();
    let short = text[start..word].char_indices().nth(short.min(2)).filter(|_| short > 0);
    start..short.map_or(word, |(i, _)| start + i)
}

/// The last word of a text, with the signs around it. Empty if there is none.
pub fn last_word(text: &str) -> Range<usize> {
    let text = text.trim_end();
    let before = text.char_indices().rev().enumerate().find(|(n, (_, c))| *n == LONG || c.is_whitespace());
    let word = before.map_or(0, |(_, (i, c))| i + c.len_utf8());
    let short = text[word..].chars().rev().take_while(|c| words::is_spaceless(*c)).count().min(2);
    let start = text.char_indices().rev().nth(short.max(1) - 1).map_or(word, |(i, _)| i);
    (if short > 0 { start } else { word })..text.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::Style;

    #[test]
    fn words_at_both_ends() {
        for (text, first, last) in [
            ("Hot tea. ", "Hot", "tea."),
            (" one", "one", "one"),
            ("彼は海を見た。", "彼は", "た。"),
            ("第一 章", "第一", "章"),
            ("", "", ""),
        ] {
            assert_eq!((&text[first_word(text)], &text[last_word(text)]), (first, last), "{text}");
        }
        let long = "ş".repeat(LONG + 9);
        assert_eq!((first_word(&long), last_word(&long)), (0..LONG * 2, 18..long.len()));
    }

    #[test]
    fn footnotes_stay_with_their_lines() {
        let bold = Format { style: Style::BOLD, ..Format::default() };
        let mut p = Para::plain("a\u{2028}b");
        p.push_note(Arc::new("n\nm".into()), bold);
        p.push("\u{2028}c", bold);
        let all = lines(p.clone());
        assert_eq!(all.iter().map(|l| l.notes.len()).collect::<Vec<_>>(), [0, 1, 0]);
        assert_eq!((all[2].text.as_str(), all[2].marks[0].format), ("c", bold));
        Text::from(all).check();
        assert_eq!(without_notes(p).text, "a\u{2028}b [n m]\u{2028}c");
    }
}
