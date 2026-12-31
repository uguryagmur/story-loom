//! Screenplays as plain text, in the form of Fountain (fountain.io): what a line is follows from
//! capitals and empty lines. Final Draft, Celtx, Highland and others write such files.

mod emphasis;
mod signs;
mod written;

use super::plain::source_lines;
use super::remarks::{On, Remarks};
use super::split::{self, Line, Role};
use super::{Manuscript, Notice, encoding, pieces, words};
use emphasis::emphasised;
use loom_core::{Align, Comment, NOTE, Para, ParaKind, Screen};
use signs::{is_scene_heading, is_speaker, is_transition};
use std::ops::Range;
pub use written::{heading, line, words_with_signs};

/// A `.fountain` file.
pub fn read_fountain(bytes: &[u8]) -> Manuscript {
    read(&encoding::decode(bytes))
}

/// Whether a text is a screenplay and nothing else: scenes and speeches make up a good part of its
/// paragraphs. A novel that quotes one, or shouts, has too few of them. Signs that say what a line
/// is only count below a title page, because a novel can have them, too.
pub fn is_screenplay(source: &str) -> bool {
    let page = source.lines().next().and_then(title_line).is_some_and(|l| l.0 == "title");
    let is_scene = |l: &str| is_scene_heading(l, false) || page && forced_scene(l).is_some();
    if !source.lines().any(|l| is_scene(l.trim())) {
        return false;
    }
    let source = source_lines(source);
    let lines: Vec<&str> = source.iter().map(|l| l.1.trim()).collect();
    let (mut all, mut scenes, mut speeches) = (0, 0, 0);
    for block in lines.split(|l| l.is_empty()).filter(|b| !b.is_empty()) {
        all += 1;
        let speaker = || is_speaker(block[0]) && !block[0].ends_with(['.', ',']);
        if is_scene(block[0]) {
            scenes += 1;
        } else if block.len() > 1 && (page && block[0].starts_with('@') || speaker()) {
            speeches += 1;
        }
    }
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

/// The words of a line that a dot makes the heading of a scene. "…" and "..." begin sentences.
fn forced_scene(line: &str) -> Option<&str> {
    let words = line.strip_prefix('.')?;
    words.starts_with(|c: char| c.is_alphanumeric() || "“„«\"'‘(「『".contains(c)).then_some(words)
}

/// What a line is, and its words without the sign that says so. `opens` and `ends`: there is no line
/// right above or below it.
fn what(words: &str, speaks: bool, opens: bool, ends: bool) -> (Screen, &str) {
    let rest = |sign: char| words.strip_prefix(sign).map(str::trim).filter(|w| !w.is_empty());
    let bare = words.trim_end_matches(PLACE).trim_end();
    if speaks {
        let aside = bare.starts_with(['(', '（']) && bare.ends_with([')', '）']);
        let kind = if aside { Screen::Parenthetical } else { Screen::Dialogue };
        return (kind, rest('~').unwrap_or(words));
    }
    if let Some(words) = rest('!') {
        return (Screen::Action, words);
    }
    if let Some(words) = forced_scene(words) {
        // "12 ANGRY MEN" has no number.
        let numbered = is_scene_heading(words, true);
        return (
            Screen::Scene,
            if numbered { signs::without_number(words) } else { signs::without_mark(words) },
        );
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

/// Stands where a note was. No text has this character.
const PLACE: char = '\u{fdd0}';

impl Reader {
    /// `[[notes]]` and `/* what was cut */` become comments.
    fn take_remarks(&mut self, source: &str) -> String {
        const SIGNS: [(&str, &str); 2] = [("[[", "]]"), ("/*", "*/")];
        let source = source.replace([PLACE, NOTE], "");
        let mut out = String::with_capacity(source.len());
        let mut done = 0;
        // Where each kind starts next, so that it is not looked for again behind every other one.
        let mut next = SIGNS.map(|(start, _)| source.find(start));
        while let Some((at, n)) = (0..2).filter_map(|n| Some((next[n]?, n))).min() {
            let (start, end) = SIGNS[n];
            let inner = at + start.len();
            // Without an end, the signs are words like others.
            let Some(len) = source[inner..].find(end) else {
                next[n] = None;
                continue;
            };
            out.push_str(&source[done..at]);
            let words = source[inner..inner + len].trim();
            if !words.is_empty() {
                self.notes.push(words.replace("\r\n", "\n"));
                out.push(PLACE);
            }
            done = inner + len + end.len();
            for (next, (start, _)) in next.iter_mut().zip(SIGNS) {
                if next.is_some_and(|at| at < done) {
                    *next = source[done..].find(start).map(|i| done + i);
                }
            }
        }
        out + &source[done..]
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
        if self.speaks {
            // Whatever it starts with: a speech goes on until an empty line.
            let (kind, words) = what(words, true, opens, ends);
            self.push(ParaKind::Screen(kind), Role::Text, words);
            return;
        }
        let sections = bare.bytes().take_while(|b| *b == b'#').count();
        if (1..=6).contains(&sections) {
            let title = words.replacen(&"#".repeat(sections), "", 1);
            self.push(ParaKind::Body, Role::Heading(sections as u8), title.trim());
        } else if bare.starts_with("===") && bare.bytes().all(|b| b == b'=') {
            // A new page.
        } else if opens && ends && words::is_ornament(bare) {
            self.lines.push(Line { para: Para::of(ParaKind::SceneBreak, ""), ..Line::default() });
            self.wait(words);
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
            let (kind, words) = what(words, false, opens, ends);
            self.speaks = kind == Screen::Character;
            self.push(ParaKind::Screen(kind), Role::Text, words);
        }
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
        for (range, format) in marked.segments() {
            for (i, here) in marked.text[range].split(PLACE).enumerate() {
                if i > 0 {
                    self.wait(PLACE.encode_utf8(&mut [0; 4]));
                    if !para.text.trim().is_empty() {
                        let last = pieces::last_word(&para.text);
                        remarks.extend(self.waiting.drain(..).map(|on| (last.clone(), on)));
                    }
                }
                para.push(here, format);
                if !self.waiting.is_empty() && !para.text.trim().is_empty() {
                    let first = pieces::first_word(&para.text);
                    remarks.extend(self.waiting.drain(..).map(|on| (first.clone(), on)));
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
