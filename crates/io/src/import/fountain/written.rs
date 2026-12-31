//! The other way: lines of a file that will be read as what they are in the book.

use super::{emphasised, title_line, what};
use loom_core::{ParaKind, Screen};

/// The words with a sign in front if they would be read as something else without it. `speaks`: the
/// line belongs to a speech above it; `ends`: there is no line right below.
pub fn line(kind: Screen, words: &str, speaks: bool, ends: bool) -> String {
    let words = words_with_signs(words.trim());
    let forced = match kind {
        Screen::Scene => format!(".{words}"),
        Screen::Action => format!("!{words}"),
        Screen::Character => format!("@{words}"),
        Screen::Transition => format!("> {words}"),
        Screen::Parenthetical => format!("({words})"),
        Screen::Dialogue => format!("~{words}"),
    };
    // Sections, summaries and title pages are found before the lines of the story.
    let other = !speaks && (words.starts_with(['#', '=']) || title_line(&words).is_some());
    let known = !other && what(&words, speaks, true, ends) == (kind, &words);
    if known {
        words
    } else if what(&forced, speaks, true, ends).0 == kind {
        forced
    } else if other {
        // "# 1" cannot be the heading of a scene. As a chapter or a comment it would leave the story.
        format!("!{words}")
    } else {
        words
    }
}

/// The heading of a part or chapter.
pub fn heading(level: usize, words: &str) -> String {
    format!("{} {}", "#".repeat(level), words_with_signs(words))
}

/// The words with `\` before signs that would make them bold, italic or underlined.
pub fn words_with_signs(words: &str) -> String {
    if emphasised(ParaKind::Body, words).text == words {
        return words.into();
    }
    words.replace('\\', "\\\\").replace('*', "\\*").replace('_', "\\_")
}
