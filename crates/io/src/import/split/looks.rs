//! Chapter titles that only look like titles: short lines, bold or centred, without a style, a
//! number or the word "chapter".
//!
//! A bold line can also be a sign, a headline or a name before a speech. So single lines decide
//! nothing: the lines of one look must form chapters, from the start of the book on, each with
//! enough text below it.

use super::{Line, Mark, SHORT_FRONT, next_filled};
use crate::import::words;
use loom_core::{ParaKind, Style};

/// What stands before a title: nothing, one empty line, more of them, or a new page.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Apart {
    No,
    Line,
    Lines,
    Page,
}

/// The lines that are titles of chapters. Empty if the book does not have such titles.
pub fn titles(lines: &[Line], marks: &[Mark]) -> Vec<usize> {
    let bold = |l: &Line| l.is_all(Style::BOLD);
    let find = |look: &dyn Fn(&Line) -> bool| Looks { lines, marks, look }.titles();
    let either = find(&|l| bold(l) || l.is_centred());
    // Nobody gives a sign or a poem a page of its own, whatever it looks like.
    if let Some((found, Apart::Page)) = either {
        return found;
    }
    let count = |found: &Option<(Vec<usize>, Apart)>| found.as_ref().map_or(0, |f| f.0.len());
    let both = find(&|l| bold(l) && l.is_centred());
    let one = [find(&Line::is_centred), find(&bold)].into_iter().max_by_key(count).flatten();
    // The stricter look has fewer lines that are something else.
    let best = if count(&one) >= 2 * count(&both) { one } else { both };
    best.map_or(vec![], |f| f.0)
}

struct Looks<'a> {
    lines: &'a [Line],
    marks: &'a [Mark],
    look: &'a dyn Fn(&Line) -> bool,
}

impl Looks<'_> {
    fn has_look(&self, i: usize) -> bool {
        self.marks[i] == Mark::Text && self.lines[i].is_text() && (self.look)(&self.lines[i])
    }

    /// Short, and not a number. `strict` leaves out what could be a sentence.
    fn could_be_title(&self, i: usize, strict: bool) -> bool {
        const SPOKEN: [char; 9] = ['-', '–', '—', '“', '"', '‘', '\'', '«', '„'];
        const NEVER_LAST: [char; 4] = ['.', ',', ';', ':'];
        const RARELY_LAST: [char; 7] = ['!', '?', '…', '"', '”', '’', '»'];
        let text = self.lines[i].para.text.trim();
        self.has_look(i)
            && self.lines[i].para.kind == ParaKind::Body
            && self.lines[i].words() <= 8
            && text.chars().count() <= 60
            && text.contains(char::is_alphanumeric)
            && !text.starts_with(SPOKEN)
            && !text.ends_with(NEVER_LAST)
            && !(strict && text.ends_with(RARELY_LAST))
            && words::numbered(text).is_none()
    }

    fn apart(&self, i: usize) -> Apart {
        let blank = self.marks[..i].iter().rev().take_while(|m| **m == Mark::Blank).count();
        match blank {
            _ if self.lines[i].new_page || blank == i => Apart::Page,
            _ if self.marks[i - 1 - blank] != Mark::Text => Apart::Page,
            0 => Apart::No,
            1 => Apart::Line,
            _ => Apart::Lines,
        }
    }

    /// Neighbours of the same look, first and last. Poems, lists and title pages have many.
    fn runs(&self) -> Vec<Vec<usize>> {
        let mut out: Vec<Vec<usize>> = vec![];
        for i in (0..self.lines.len()).filter(|i| self.has_look(*i)) {
            match out.last_mut() {
                Some(run) if next_filled(self.marks, run[run.len() - 1]) == Some(i) => run.push(i),
                _ => out.push(vec![i]),
            }
        }
        out
    }

    /// The titles, and how all of them are set apart.
    fn titles(&self) -> Option<(Vec<usize>, Apart)> {
        let runs = self.runs();
        // Titles with a second line, such as a date, have it nearly everywhere.
        let pairs = runs.iter().filter(|r| r.len() == 2).count() * 2 > runs.len();
        let title_of = |run: &Vec<usize>| match run.len() {
            1 => Some(run[0]),
            2 if pairs => Some(run[0]),
            // The title page is followed by the first title.
            n if self.lines[..run[0]].iter().all(|l| l.words() == 0) => {
                Some(run[n - if pairs { 2 } else { 1 }])
            }
            _ => None,
        };
        let singles: Vec<usize> = runs.iter().filter_map(title_of).collect();
        // The words "The End" have nothing below them.
        let kept = |strict| {
            let fits =
                move |i: &usize| self.could_be_title(*i, strict) && next_filled(self.marks, *i).is_some();
            singles.iter().copied().filter(fits).collect::<Vec<_>>()
        };
        let mut found = kept(true);
        let apart = [Apart::Page, Apart::Lines, Apart::Line, Apart::No]
            .into_iter()
            .find(|a| found.iter().filter(|i| self.apart(**i) >= *a).count() * 3 >= found.len() * 2)?;
        // The look is known now, so "Who is there?" can be a title, too.
        if apart > Apart::No {
            found = kept(false);
        }
        found.retain(|i| self.apart(*i) >= apart);
        // A title page: the name of the book, and of the author.
        if found.len() > 1 && self.words(found[0] + 1, found[1]) < 30 {
            found.remove(0);
        }
        self.are_chapters(&found, apart).then_some((found, apart))
    }

    fn are_chapters(&self, found: &[usize], apart: Apart) -> bool {
        let least = if apart >= Apart::Lines { 2 } else { 3 };
        if found.len() < least {
            return false;
        }
        let ends = found[1..].iter().copied().chain([self.lines.len()]);
        let mut long: Vec<usize> =
            found.iter().zip(ends).map(|(from, to)| self.words(from + 1, to)).collect();
        long.sort_unstable();
        let enough = if apart == Apart::Page { 10 } else { 50 };
        // Text of the same look below: then the look says nothing.
        let alike: usize =
            (0..self.lines.len()).filter(|i| self.has_look(*i)).map(|i| self.lines[i].words()).sum();
        let story = self.marks[..found[0]].iter().rposition(|m| matches!(m, Mark::Chapter { .. }));
        let usual = long[long.len() / 2];
        let from_the_start = story.is_some() || self.words(0, found[0]) < SHORT_FRONT.min(usual / 2);
        usual >= enough
            && alike * 4 <= self.words(0, self.lines.len())
            && (from_the_start || apart == Apart::Page)
    }

    fn words(&self, from: usize, to: usize) -> usize {
        self.lines[from..to].iter().map(Line::words).sum()
    }
}
