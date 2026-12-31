//! Screenplays as plain text, in the form of Fountain (fountain.io): what a line is follows from
//! capitals and empty lines. Final Draft, Celtx, Highland and others write such files.

mod emphasis;
mod signs;

use super::plain::source_lines;
use super::remarks::{On, Remarks};
use super::split::{self, Line, Role};
use super::{Manuscript, Notice, encoding, pieces, words};
use emphasis::emphasised;
use loom_core::{Align, Comment, ParaKind, Screen};
use signs::{is_scene_heading, is_speaker, is_transition};
use std::ops::Range;

/// A `.fountain` file.
pub fn read_fountain(bytes: &[u8]) -> Manuscript {
    read(&encoding::decode(bytes))
}

/// Whether a text is a screenplay and nothing else: scenes and speeches make up a good part of its
/// paragraphs. A novel that quotes one, or shouts, has too few of them.
pub fn is_screenplay(source: &str) -> bool {
    if !source.lines().any(|l| is_scene_heading(l.trim(), false)) {
        return false;
    }
    let source = source_lines(source);
    let lines: Vec<&str> = source.iter().map(|l| l.1.trim()).collect();
    let (mut all, mut scenes, mut speeches) = (0, 0, 0);
    for block in lines.split(|l| l.is_empty()).filter(|b| !b.is_empty()) {
        all += 1;
        if is_scene_heading(block[0], false) {
            scenes += 1;
        } else if block.len() > 1 && is_speaker(block[0]) && !block[0].ends_with(['.', ',']) {
            speeches += 1;
        }
    }
    let page = title_line(lines[0]).is_some_and(|l| l.0 == "title");
    scenes > 0 && speeches > 0 && page || scenes > 1 && speeches > 1 && (scenes + speeches) * 4 >= all
}

/// `Title: …` and the like at the start of a file, folded, with the value.
fn title_line(line: &str) -> Option<(String, String)> {
    const NAMES: [&str; 14] = [
        "title",
        "credit",
        "author",
        "authors",
        "source",
        "draft date",
        "date",
        "contact",
        "copyright",
        "notes",
        "revision",
        "written by",
        "format",
        "episode",
    ];
    let (name, value) = line.split_once(':').filter(|_| !line.starts_with([' ', '\t']))?;
    let name = words::fold(name.trim());
    NAMES.contains(&name.as_str()).then(|| (name, value.trim().to_owned()))
}

pub fn read(source: &str) -> Manuscript {
    let mut reader = Reader::default();
    let source = reader.take_remarks(source);
    let lines = source_lines(&source);
    let mut rest = lines.iter().map(|l| l.1.as_str()).collect::<Vec<_>>();
    let page = reader.title_page(&rest);
    rest.drain(..page);
    // Programs that print to a text file centre the names and break the lines.
    reader.printed = rest.iter().any(|l| l.starts_with("          ") && is_speaker(l.trim()));
    for (i, line) in rest.iter().enumerate() {
        reader.line(line, rest.get(i + 1).copied().unwrap_or(""));
    }
    reader.finish()
}

#[derive(Default)]
struct Reader {
    lines: Vec<Line>,
    remarks: Remarks,
    /// Notes of the author in the order of their places in the text, and how many have been met.
    notes: Vec<String>,
    met: usize,
    /// For the next words.
    waiting: Vec<On>,
    /// The line above is empty.
    blank: bool,
    speaks: bool,
    printed: bool,
    /// Another line stands right above.
    below: bool,
    title: String,
    author: String,
    details: Vec<String>,
}

/// Stands where a note was. No text has this character.
const PLACE: char = '\u{fdd0}';

impl Reader {
    /// `[[notes]]` and `/* what was cut */` become comments.
    fn take_remarks(&mut self, source: &str) -> String {
        let source = source.replace(PLACE, "");
        let mut out = String::with_capacity(source.len());
        let mut rest = source.as_str();
        // Without an end, the signs are words like others.
        let mut open = [("[[", "]]"), ("/*", "*/")].map(|(a, b)| (a, b, true));
        while let Some((at, n)) =
            (0..2).filter(|n| open[*n].2).filter_map(|n| Some((rest.find(open[n].0)?, n))).min()
        {
            let (start, end, _) = open[n];
            let inner = &rest[at + start.len()..];
            let Some(len) = inner.find(end) else {
                open[n].2 = false;
                continue;
            };
            out.push_str(&rest[..at]);
            let words = inner[..len].trim();
            if !words.is_empty() {
                self.notes.push(words.replace("\r\n", "\n"));
                out.push(PLACE);
            }
            rest = &inner[len + end.len()..];
        }
        out + rest
    }

    /// Reads `Title: …` and the like at the start and returns how many lines it has.
    fn title_page(&mut self, lines: &[&str]) -> usize {
        if lines.first().and_then(|l| title_line(l)).is_none() {
            return 0;
        }
        let end = lines.iter().position(|l| l.trim().is_empty()).unwrap_or(lines.len());
        let mut all: Vec<(String, String)> = vec![];
        for line in &lines[..end] {
            self.wait(line);
            match (title_line(line), all.last_mut()) {
                (Some(new), _) => all.push(new),
                (_, Some((_, value))) => {
                    *value += if value.is_empty() { "" } else { " " };
                    *value += line.trim();
                }
                _ => {}
            }
        }
        for (name, value) in all {
            let value: String = value.replace(['*', '_', PLACE], "");
            let value = value.trim().to_owned();
            match name.as_str() {
                _ if value.is_empty() => {}
                "title" => self.title = value,
                "author" | "authors" => self.author = value,
                _ => self.details.push(format!("{name}: {value}")),
            }
        }
        end
    }

    fn line(&mut self, line: &str, next: &str) {
        let words = line.trim();
        let bare = words.trim_matches(|c: char| c == PLACE || c.is_whitespace());
        if bare.is_empty() {
            if words.contains(PLACE) {
                self.wait(words);
            } else if !(self.speaks && line == "  ") {
                // Two spaces are an empty line in a speech.
                (self.blank, self.speaks) = (true, false);
            }
            return;
        }
        let opens = std::mem::take(&mut self.blank) || self.lines.is_empty();
        self.below = !opens;
        let ends = next.trim().is_empty();
        let sections = bare.bytes().take_while(|b| *b == b'#').count();
        if (1..=6).contains(&sections) {
            let title = words.replacen(&"#".repeat(sections), "", 1);
            self.push(ParaKind::Body, Role::Heading(sections as u8), title.trim());
        } else if bare.starts_with("===") && bare.bytes().all(|b| b == b'=') {
            self.speaks = false;
        } else if let Some(summary) = words.strip_prefix('=') {
            // What happens here, for the author only.
            self.remark(summary.replace(PLACE, "").trim());
            self.wait(words);
            self.blank = opens;
        } else if let Some(centred) = words.strip_prefix('>').and_then(|w| w.strip_suffix('<')) {
            self.push(ParaKind::Screen(Screen::Action), Role::Text, centred.trim());
            if let Some(l) = self.lines.last_mut() {
                l.para.align = Align::Center;
            }
        } else {
            let (kind, words) = self.kind(words, opens, ends);
            self.speaks = matches!(kind, Screen::Character | Screen::Parenthetical | Screen::Dialogue);
            self.push(ParaKind::Screen(kind), Role::Text, words);
        }
    }

    /// What a line is, and its words without the sign that says so.
    fn kind<'a>(&self, words: &'a str, opens: bool, ends: bool) -> (Screen, &'a str) {
        let rest = |sign: char| words.strip_prefix(sign).map(str::trim).filter(|w| !w.is_empty());
        let bare = words.trim_end_matches(PLACE).trim_end();
        if self.speaks {
            let aside = bare.starts_with(['(', '（']) && bare.ends_with([')', '）']);
            let kind = if aside { Screen::Parenthetical } else { Screen::Dialogue };
            return (kind, rest('~').unwrap_or(words));
        }
        if let Some(words) = rest('!') {
            return (Screen::Action, words);
        }
        if let Some(words) = rest('.').filter(|w| w.starts_with(char::is_alphanumeric)) {
            return (Screen::Scene, signs::without_number(words));
        }
        if let Some(words) = rest('>') {
            return (Screen::Transition, words);
        }
        if let Some(words) = rest('@') {
            return (Screen::Character, words.trim_end_matches('^').trim_end());
        }
        if opens && is_scene_heading(bare, true) {
            return (Screen::Scene, signs::without_number(words));
        }
        if opens && ends && is_transition(bare) {
            return (Screen::Transition, words);
        }
        if opens && !ends && is_speaker(bare) {
            return (Screen::Character, words.trim_end_matches('^').trim_end());
        }
        (Screen::Action, rest('~').unwrap_or(words))
    }

    fn push(&mut self, kind: ParaKind, role: Role, words: &str) {
        let marked = emphasised(kind, words);
        let goes_on = self.printed && matches!(kind, ParaKind::Screen(Screen::Action | Screen::Dialogue));
        // In a printed file the lines of one speech or one paragraph stand right below each other.
        let above = self.lines.last_mut().filter(|l| self.below && goes_on && l.para.kind == kind);
        let (mut para, new) = match above {
            Some(l) => (std::mem::take(&mut l.para), false),
            None => (marked.like(), true),
        };
        if !new {
            para.push(" ", Default::default());
        }
        let mut remarks: Vec<(Range<usize>, On)> = vec![];
        let mut at = 0;
        for part in marked.text.split_inclusive(PLACE) {
            let here = part.trim_end_matches(PLACE);
            para.push_from(&marked, at..at + here.len());
            at += part.len();
            if !para.text.trim().is_empty() {
                let first = pieces::first_word(&para.text);
                remarks.extend(self.waiting.drain(..).map(|on| (first.clone(), on)));
            }
            if part.len() > here.len() {
                self.wait(part);
                if !para.text.trim().is_empty() {
                    let last = pieces::last_word(&para.text);
                    remarks.extend(self.waiting.drain(..).map(|on| (last.clone(), on)));
                }
            }
        }
        // Only a file with more notes than any author writes has no room for them.
        if self.remarks.put(&mut para, remarks.clone()).is_err() {
            self.waiting.extend(remarks.into_iter().map(|r| r.1));
        }
        match self.lines.last_mut().filter(|_| !new) {
            Some(l) => l.para = para,
            None => self.lines.push(Line { para, role, ..Line::default() }),
        }
    }

    /// Keeps the notes that stand in these words for the next ones.
    fn wait(&mut self, words: &str) {
        for _ in words.matches(PLACE) {
            let note = self.notes.get_mut(self.met).map(std::mem::take).unwrap_or_default();
            self.met += 1;
            self.remark(&note);
        }
    }
    fn remark(&mut self, words: &str) {
        if !words.is_empty() {
            let remark = self.remarks.add(Comment { text: words.into(), ..Comment::default() });
            self.waiting.push(On { remark, beside: true });
        }
    }

    fn finish(mut self) -> Manuscript {
        if let Some(last) = self.lines.iter_mut().rfind(|l| !l.para.text.trim().is_empty()) {
            let word = pieces::last_word(&last.para.text);
            let waiting = self.waiting.iter().map(|on| (word.clone(), *on)).collect();
            // What finds no room is told as lost by `settle`.
            let _ = self.remarks.put(&mut last.para, waiting);
        }
        let mut out = split::split(self.lines, &mut self.remarks);
        self.remarks.settle_in(&mut out);
        if !self.title.is_empty() {
            out.title = self.title;
        }
        out.author = self.author;
        if !self.details.is_empty() {
            out.notes.push(Notice::DetailsLeftOut(self.details));
        }
        out
    }
}
