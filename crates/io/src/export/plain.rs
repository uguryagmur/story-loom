mod table;

use super::{printed, runs};
use crate::{Edition, SectionKind};
use loom_core::{Book, NOTE, NodeId, Para, ParaKind, Screen, Style, Text};
use std::{iter::repeat_n, sync::Arc};

/// CommonMark, with strikethrough as on GitHub and `<u>` for underline. Small capitals have no
/// Markdown form and become normal letters.
pub fn markdown(book: &Book, volume: NodeId) -> String {
    write(book, volume, true)
}

/// Plain text with a blank line between paragraphs. A screenplay is a Fountain file.
pub fn text(book: &Book, volume: NodeId) -> String {
    write(book, volume, false)
}

fn write(book: &Book, volume: NodeId, md: bool) -> String {
    let edition = Edition::of(book, volume);
    let has = |kind| edition.sections.iter().any(|s| s.kind == kind);
    let titled = has(SectionKind::Title) && !edition.info.title.trim().is_empty();
    let line = |s: &str| styled(&Para::plain(s.split_whitespace().collect::<Vec<_>>().join(" ")), md);
    let heading = |level: usize, s: String| match md {
        true if !s.is_empty() => repeat_n('#', level.min(6)).chain([' ']).chain(s.chars()).collect(),
        _ => s,
    };

    let mut out = Blocks { text: String::new(), last: ParaKind::Body };
    let mut notes = Notes { md, before: 0, found: vec![] };
    for s in &edition.sections {
        if s.kind == SectionKind::Title {
            let info = &edition.info;
            out.add(ParaKind::Body, &heading(1, line(&info.title)), "\n\n");
            for own in [&info.subtitle, &info.series, &info.author, &info.publisher] {
                out.add(ParaKind::Body, &line(own), "\n\n");
            }
            continue;
        }
        let inner = has(SectionKind::Part) && s.kind == SectionKind::Chapter;
        let level = 1 + usize::from(titled) + usize::from(inner);
        let gap = if md { "\n\n" } else { "\n\n\n" };
        out.add(ParaKind::Heading(0), &heading(level, line(&s.heading())), gap);
        let mut number = 0;
        for p in &s.paras {
            number = if p.kind == ParaKind::Numbered { number + 1 } else { 0 };
            let body = notes.number(styled(&printed(edition.language, p), md), p);
            let (block, gap) = match p.kind {
                ParaKind::SceneBreak => ("* * *".into(), "\n\n"),
                ParaKind::Table => {
                    if let Some(table) = &p.table {
                        let table = if md { table::markdown(table) } else { table::text(table) };
                        out.add(p.kind, &table, "\n\n");
                    }
                    (body, "\n\n")
                }
                _ if body.is_empty() => continue,
                ParaKind::Heading(l) => (heading(level + usize::from(l.max(1)), body), "\n\n"),
                ParaKind::Quote if md => (format!("> {body}"), "\n>\n"),
                ParaKind::Quote => (format!("    {body}"), "\n\n"),
                ParaKind::Bullet => (format!("{} {body}", if md { '-' } else { '•' }), "\n"),
                ParaKind::Numbered => (format!("{number}. {body}"), "\n"),
                ParaKind::Screen(line) => {
                    let speech = matches!(line, Screen::Parenthetical | Screen::Dialogue)
                        && matches!(
                            out.last,
                            ParaKind::Screen(Screen::Character | Screen::Parenthetical | Screen::Dialogue)
                        );
                    let block = if md { body } else { format!("{}{body}", " ".repeat(margin(line))) };
                    if speech {
                        // Two spaces keep the lines apart in Markdown.
                        out.continues(p.kind, &block, if md { "  \n" } else { "\n" });
                        continue;
                    }
                    (block, "\n\n")
                }
                ParaKind::Body | ParaKind::Image(_) => (body, "\n\n"),
            };
            out.add(p.kind, &block, gap);
        }
        for note in notes.written() {
            out.add(ParaKind::Body, &note, "\n\n");
        }
    }
    if !out.text.is_empty() {
        out.text.push('\n');
    }
    out.text
}

/// Where a line of a screenplay starts, as a typewriter would set it.
fn margin(line: Screen) -> usize {
    match line {
        Screen::Scene | Screen::Action => 0,
        Screen::Dialogue => 10,
        Screen::Parenthetical => 15,
        Screen::Character => 20,
        Screen::Transition => 45,
    }
}

/// The footnotes of a chapter. In a text they count from 1 again; in Markdown a name stands for one
/// footnote of the whole file, so there they go on.
struct Notes {
    md: bool,
    before: usize,
    found: Vec<Arc<Text>>,
}

impl Notes {
    fn mark(&self, n: usize) -> String {
        if self.md { format!("[^{}]", self.before + n) } else { format!("[{n}]") }
    }

    /// Puts numbers in the places of the footnotes of a paragraph.
    fn number(&mut self, body: String, p: &Para) -> String {
        if p.notes.is_empty() {
            return body;
        }
        let mut out = String::new();
        for (i, part) in body.split(NOTE).enumerate() {
            if i > 0
                && let Some(note) = p.notes.get(i - 1)
            {
                self.found.push(note.clone());
                out.push_str(&self.mark(self.found.len()));
            }
            out.push_str(part);
        }
        out
    }

    /// The footnotes with their numbers. The next chapter starts without any.
    fn written(&mut self) -> Vec<String> {
        let found = std::mem::take(&mut self.found);
        let written = found.iter().enumerate().map(|(i, note)| {
            let lines = note.paras().iter().map(|p| styled(p, self.md)).filter(|l| !l.is_empty());
            // Four spaces keep a paragraph in the footnote.
            let lines = lines.collect::<Vec<_>>().join(if self.md { "\n\n    " } else { "\n    " });
            format!("{}{} {lines}", self.mark(i + 1), if self.md { ":" } else { "" })
        });
        let written = written.collect();
        self.before += found.len();
        written
    }
}

struct Blocks {
    text: String,
    last: ParaKind,
}

impl Blocks {
    /// Adds a line that belongs to the block before it.
    fn continues(&mut self, kind: ParaKind, line: &str, gap: &str) {
        self.text.push_str(gap);
        self.text.push_str(line);
        self.last = kind;
    }

    /// Adds a block unless it is empty. `gap` separates it from a block of the same kind.
    fn add(&mut self, kind: ParaKind, block: &str, gap: &str) {
        if block.is_empty() {
            return;
        }
        if !self.text.is_empty() {
            let own = self.last == kind || matches!(kind, ParaKind::Heading(0));
            self.text.push_str(if own { gap } else { "\n\n" });
        }
        self.text.push_str(block);
        self.last = kind;
    }
}

/// One paragraph without white space around it, in Markdown with its styles.
fn styled(p: &Para, md: bool) -> String {
    let text = p.text.trim();
    if !md {
        return text.into();
    }
    let skipped = p.text.len() - p.text.trim_start().len();
    let mut trimmed = Para::default();
    trimmed.push_from(p, skipped..skipped + text.len());

    let runs = runs(&trimmed, false);
    let mut out = String::new();
    for (i, (format, part)) in runs.iter().enumerate() {
        let core = part.trim();
        if format.style.with(Style::SMALL_CAPS, false) == Style::default() || core.is_empty() {
            escape(&mut out, part);
            continue;
        }
        let (before, after) = part.split_once(core).unwrap_or_default();
        out.push_str(before);
        // Asterisks only work next to a space or a punctuation mark, and not next to others.
        let free = |c: char| !c.is_alphanumeric() && !matches!(c, '*' | '~' | '>' | '<');
        let next = after.chars().next().map(|c| (c, true)).or_else(|| {
            runs.get(i + 1).map(|(f, s)| (s.chars().next().unwrap_or(' '), f.style == Style::default()))
        });
        let simple = out.chars().next_back().is_none_or(free)
            && next.is_none_or(|(c, plain)| c.is_whitespace() || (plain && free(c)));
        let tags = [
            (Style::UNDERLINE, "<u>", "</u>"),
            (Style::STRIKE, if simple { "~~" } else { "<s>" }, if simple { "~~" } else { "</s>" }),
            (Style::BOLD, if simple { "**" } else { "<strong>" }, if simple { "**" } else { "</strong>" }),
            (Style::ITALIC, if simple { "*" } else { "<em>" }, if simple { "*" } else { "</em>" }),
        ];
        let used = tags.iter().filter(|(style, ..)| format.style.has(*style));
        used.clone().for_each(|(_, open, _)| out.push_str(open));
        escape(&mut out, core);
        used.rev().for_each(|(.., close)| out.push_str(close));
        out.push_str(after);
    }
    out
}

/// Keeps characters of the author from being read as Markdown.
fn escape(out: &mut String, s: &str) {
    for (i, c) in s.char_indices() {
        let first = out.is_empty();
        let after_number = matches!(c, '.' | ')')
            && !first
            && out.len() < 10
            && out.bytes().all(|b| b.is_ascii_digit())
            && s[i + 1..].chars().next().is_none_or(char::is_whitespace);
        let special = match c {
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '#' | '~' => true,
            '&' => s[i + 1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '#'),
            '>' | '-' | '+' => first,
            _ => after_number,
        };
        if special {
            out.push('\\');
        }
        out.push(c);
    }
}
