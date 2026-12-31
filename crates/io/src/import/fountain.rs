//! Screenplays as plain text, in the form of Fountain (fountain.io): what a line is follows from
//! capitals and empty lines. Final Draft, Celtx, Highland and others write such files.

mod signs;

use super::plain::source_lines;
use super::remarks::{On, Remarks};
use super::split::{self, Line, Role};
use super::{Manuscript, encoding, pieces};
use loom_core::{Align, Comment, Para, ParaKind, Screen};
use signs::{is_scene_heading, is_speaker, is_transition};

/// A `.fountain` file.
pub fn read_fountain(bytes: &[u8]) -> Manuscript {
    read(&encoding::decode(bytes))
}

/// Whether a text is a screenplay and nothing else: scenes and speakers make up a good part of its
/// lines. A novel that quotes one, or shouts, has too few of them.
pub fn is_screenplay(source: &str) -> bool {
    if !source.lines().any(|l| is_scene_heading(l.trim(), false)) {
        return false;
    }
    let source = source_lines(source);
    let lines: Vec<&str> = source.iter().map(|l| l.1.trim()).collect();
    let filled = lines.iter().filter(|l| !l.is_empty()).count();
    let (mut scenes, mut speeches, mut spoken) = (0, 0, 0);
    let mut speaks = false;
    for (i, line) in lines.iter().enumerate() {
        let next = lines.get(i + 1).copied().unwrap_or("");
        let opens = i == 0 || lines[i - 1].is_empty();
        if line.is_empty() {
            speaks = false;
        } else if opens && is_scene_heading(line, false) {
            scenes += 1;
        } else if opens && !next.is_empty() && is_speaker(line) && !line.ends_with(['.', ',']) {
            speeches += 1;
            speaks = true;
        } else if speaks {
            spoken += 1;
        }
    }
    scenes > 1 && speeches > 1 && (scenes + speeches + spoken) * 3 >= filled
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
        const NAMES: [&str; 14] = [
            "title", "credit", "author", "authors", "source", "draft date", "date", "contact", "copyright",
            "notes", "revision", "written by", "format", "episode",
        ];
        let name = |l: &str| {
            let (name, value) = l.split_once(':')?;
            let known = NAMES.contains(&name.trim().to_lowercase().as_str());
            known.then(|| (name.trim().to_lowercase(), value.trim().to_owned()))
        };
        if lines.first().and_then(|l| name(l)).is_none() {
            return 0;
        }
        let end = lines.iter().position(|l| l.trim().is_empty()).unwrap_or(lines.len());
        let mut all: Vec<(String, String)> = vec![];
        for line in &lines[..end] {
            match (name(line), all.last_mut()) {
                (Some(new), _) if !line.starts_with([' ', '\t']) => all.push(new),
                (_, Some((_, value))) => {
                    *value += if value.is_empty() { "" } else { " " };
                    *value += line.trim();
                }
                _ => {}
            }
        }
        for (name, value) in all {
            let value: String = value.replace(['*', '_'], "");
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
        let ends = next.trim().is_empty();
        let sections = bare.bytes().take_while(|b| *b == b'#').count();
        if (1..=6).contains(&sections) {
            let title = words.replacen(&"#".repeat(sections), "", 1);
            self.push(ParaKind::Body, Role::Heading(sections as u8), title.trim());
        } else if bare.starts_with("===") && bare.bytes().all(|b| b == b'=') {
            self.speaks = false;
        } else if let Some(summary) = words.strip_prefix('=') {
            // What happens here, for the author only.
            self.waiting.push(on(self.remarks.add(comment(summary.replace(PLACE, "").trim()))));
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
        let goes_on = self.printed && matches!(kind, ParaKind::Screen(Screen::Action | Screen::Dialogue));
        let above = self.lines.last_mut().filter(|l| goes_on && l.para.kind == kind);
        // In a printed file the lines of one speech or one paragraph stand right below each other.
        let mut para = match above {
            Some(l) if self.met_line => std::mem::take(&mut l.para),
            _ => Para::of(kind, ""),
        };
        let _ = (&mut para, role, words);
    }
}
