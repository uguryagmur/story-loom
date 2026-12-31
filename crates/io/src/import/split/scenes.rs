//! Scenes that have no mark such as "***": after a page break, after more empty lines than
//! usual, or after a single one where an empty line is something special.

use super::{Line, Mark, count};
use crate::import::words;
use loom_core::{Align, ParaKind, Style};

/// Whether a new scene starts at each line.
pub fn find(lines: &[Line], marks: &[Mark], notes: &mut Vec<String>) -> Vec<bool> {
    let gaps = gaps(marks);
    let close = gaps.iter().filter(|g| g.empty == 0).count();
    let dense = close * 2 >= gaps.len();
    let limit = if dense { 2 } else { 3 };
    let marked = marks.contains(&Mark::Break) || gaps.iter().any(|g| g.empty >= limit);
    let lone = if !marked && close * 4 >= gaps.len() * 3 { lone_lines(lines, &gaps) } else { vec![] };

    let mut starts = vec![false; lines.len()];
    let (mut page, mut single) = (0, 0);
    for g in &gaps {
        let new_page = lines[g.after].new_page;
        page += usize::from(new_page);
        // "Szene 3" stays as words of the author.
        let named = lines[g.after].is_scene_heading();
        starts[g.after] = new_page || named || g.empty >= limit;
        single += usize::from(dense && g.empty == 1 && !new_page && !named);
    }
    single = single.saturating_sub(lone.len());
    if page > 0 {
        notes.push(format!("{} inside a chapter became new scenes", count(page, "page break")));
    }
    if !lone.is_empty() {
        notes.push(match lone.len() {
            1 => "A new scene starts after a single empty line".into(),
            n => format!("New scenes start after {n} single empty lines"),
        });
    }
    if single > 0 {
        notes.push(format!(
            "{} left out; if they separated scenes, split the scenes there",
            if single == 1 { "1 empty line was".into() } else { format!("{single} single empty lines were") }
        ));
    }
    lone.into_iter().for_each(|i| starts[i] = true);
    starts
}

/// Two paragraphs of a chapter with the number of empty lines between them.
struct Gap {
    before: usize,
    after: usize,
    empty: usize,
}

fn gaps(marks: &[Mark]) -> Vec<Gap> {
    let mut out = vec![];
    let mut last: Option<usize> = None;
    let mut empty = 0;
    for (i, mark) in marks.iter().enumerate() {
        match mark {
            Mark::Blank => empty += 1,
            Mark::Text | Mark::Heading(_) | Mark::Opening => {
                if let Some(before) = last.filter(|_| *mark != Mark::Opening) {
                    out.push(Gap { before, after: i, empty });
                }
                (last, empty) = (Some(i), 0);
            }
            _ => (last, empty) = (None, 0),
        }
    }
    out
}

/// The first lines of scenes that are only separated by one empty line. Letters, poems and
/// pictures have empty lines around them, too, and are no scenes.
fn lone_lines(lines: &[Line], gaps: &[Gap]) -> Vec<usize> {
    /// A letter in the story is not longer than this many words.
    const LETTER: usize = 300;
    let mut out = vec![];
    let mut letter: Option<usize> = None;
    for g in gaps.iter().filter(|g| g.empty == 1 && !lines[g.after].new_page) {
        let ends_letter = letter
            .take()
            .is_some_and(|from| lines[from..g.after].iter().map(Line::words).sum::<usize>() < LETTER);
        let opens_letter = lines[g.before].text().trim_end().ends_with(':') || is_greeting(&lines[g.after]);
        if opens_letter {
            letter = Some(g.after);
        } else if !ends_letter && !is_set_off(lines, g.before, false) && !is_set_off(lines, g.after, true) {
            out.push(g.after);
        }
    }
    out
}

/// "Dear John," and "Sevgili Elif,"
fn is_greeting(line: &Line) -> bool {
    line.words() <= 5 && line.text().trim_end().ends_with(',')
}

/// Something inside a scene that stands apart from the story: a poem, a letter, a sign, a picture.
fn is_set_off(lines: &[Line], at: usize, down: bool) -> bool {
    let line = &lines[at];
    if !line.is_text() || line.para.kind != ParaKind::Body || line.is_all(Style::ITALIC) {
        return true;
    }
    if matches!(line.para.align, Align::Center | Align::Right) {
        return true;
    }
    // A signature or a line of a poem ends without a full stop.
    let unfinished = |l: &Line| {
        let text = l.text();
        let text = text.trim_end();
        l.words() <= 10 && !text.ends_with(words::ENDS) && !text.ends_with(['—', '–', ')'])
    };
    let verse: Vec<&Line> = if down {
        lines[at..].iter().take_while(|l| !l.is_blank()).take(4).collect()
    } else {
        lines[..=at].iter().rev().take_while(|l| !l.is_blank()).take(4).collect()
    };
    let open = verse.iter().filter(|l| unfinished(l)).count();
    unfinished(line) || (verse.iter().all(|l| l.words() <= 10) && open * 2 >= verse.len())
}
