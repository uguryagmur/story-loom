mod table;

use super::{printed, runs};
use crate::{Edition, SectionKind, import::fountain};
use loom_core::{Align, Book, Info, NOTE, NodeId, Para, ParaKind, Screen, Style, Text};
use std::{iter::repeat_n, sync::Arc};

/// CommonMark, with strikethrough as on GitHub and `<u>` for underline. Small capitals have no
/// Markdown form and become normal letters.
pub fn markdown(book: &Book, volume: NodeId) -> String {
    write(&Edition::of(book, volume), Form::Markdown)
}

/// Plain text with a blank line between paragraphs. A screenplay is a Fountain file.
pub fn text(book: &Book, volume: NodeId) -> String {
    let edition = Edition::of(book, volume);
    let paras = || edition.sections.iter().flat_map(|s| &s.paras).filter(|p| !p.text.trim().is_empty());
    let screen = paras().filter(|p| matches!(p.kind, ParaKind::Screen(_))).count();
    if screen * 2 > paras().count() {
        let file = write(&edition, Form::Fountain);
        // Without scenes or speeches it would be read as a novel, with all the signs in its text.
        if fountain::is_screenplay(&file) {
            return file;
        }
    }
    write(&edition, Form::Text)
}

#[derive(Clone, Copy, PartialEq)]
enum Form {
    Markdown,
    Text,
    Fountain,
}

fn write(edition: &Edition, form: Form) -> String {
    let (md, play) = (form == Form::Markdown, form == Form::Fountain);
    let has = |kind| edition.sections.iter().any(|s| s.kind == kind);
    // A title page in Fountain is no heading.
    let titled = !play && has(SectionKind::Title) && !edition.info.title.trim().is_empty();
    let line = |s: &str| styled(&Para::plain(s.split_whitespace().collect::<Vec<_>>().join(" ")), md);
    let heading = |level: usize, s: String| match form {
        _ if s.is_empty() => s,
        Form::Markdown => repeat_n('#', level.min(6)).chain([' ']).chain(s.chars()).collect(),
        Form::Fountain => fountain::heading(level.min(6), &s),
        Form::Text => s,
    };

    let mut out = Blocks { text: String::new(), last: ParaKind::Body };
    if play {
        out.add(ParaKind::Body, &title_page(&edition.info, line), "\n\n");
    }
    let mut notes = Notes { md, before: 0, found: vec![] };
    for s in &edition.sections {
        if s.kind == SectionKind::Title && play {
            continue;
        }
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
        for (i, p) in s.paras.iter().enumerate() {
            let next = || s.paras[i + 1..].iter().find(|p| p.is_block() || !p.text.trim().is_empty());
            number = if p.kind == ParaKind::Numbered { number + 1 } else { 0 };
            let body = notes.number(styled(&printed(edition.language, p), md), p);
            let (block, gap) = match p.kind {
                // The heading of the next scene says it.
                ParaKind::SceneBreak
                    if play && next().is_some_and(|p| p.kind == ParaKind::Screen(Screen::Scene)) =>
                {
                    continue;
                }
                ParaKind::SceneBreak => ("* * *".into(), "\n\n"),
                ParaKind::Table => {
                    if let Some(table) = &p.table {
                        let table = if md { table::markdown(table) } else { table::text(table) };
                        let table = if play {
                            table.lines().map(action).collect::<Vec<_>>().join("\n")
                        } else {
                            table
                        };
                        out.add(p.kind, &table, "\n\n");
                    }
                    (body, "\n\n")
                }
                _ if body.is_empty() => continue,
                ParaKind::Heading(l) => (heading(level + usize::from(l.max(1)), body), "\n\n"),
                ParaKind::Quote if md => (format!("> {body}"), "\n>\n"),
                ParaKind::Quote => (format!("    {body}"), "\n\n"),
                ParaKind::Bullet => (format!("{} {body}", if md { '-' } else { '•' }), "\n"),
                ParaKind::Numbered if play => (action(&format!("{number}. {body}")), "\n"),
                ParaKind::Numbered => (format!("{number}. {body}"), "\n"),
                ParaKind::Screen(line) => {
                    let speech = matches!(line, Screen::Parenthetical | Screen::Dialogue)
                        && matches!(
                            out.last,
                            ParaKind::Screen(Screen::Character | Screen::Parenthetical | Screen::Dialogue)
                        );
                    let follows = || {
                        next().is_some_and(|p| {
                            matches!(p.kind, ParaKind::Screen(Screen::Parenthetical | Screen::Dialogue))
                        })
                    };
                    let block = match form {
                        Form::Markdown => body,
                        Form::Text => format!("{}{body}", " ".repeat(margin(line))),
                        Form::Fountain if line == Screen::Action && p.align == Align::Center => {
                            format!("> {} <", fountain::words_with_signs(&body))
                        }
                        Form::Fountain => {
                            fountain::line(line, &body, speech, line != Screen::Character || !follows())
                        }
                    };
                    if speech {
                        // Two spaces keep the lines apart in Markdown.
                        out.continues(p.kind, &block, if md { "  \n" } else { "\n" });
                        continue;
                    }
                    (block, "\n\n")
                }
                ParaKind::Body | ParaKind::Image(_) if play => (action(&body), "\n\n"),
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

/// A line that is not of the screenplay, but would be read as one of its lines. Others can be below.
fn action(words: &str) -> String {
    let line = fountain::line(Screen::Action, words, false, true);
    if line == words.trim() { fountain::line(Screen::Action, words, false, false) } else { line }
}

/// The title and what stands below it. The title is always there: it shows that this is a screenplay.
fn title_page(info: &Info, line: impl Fn(&str) -> String) -> String {
    let title = format!("Title: {}", line(&info.title));
    let mut out = vec![title.trim_end().to_owned()];
    out.extend(Some(line(&info.author)).filter(|a| !a.is_empty()).map(|a| format!("Author: {a}")));
    let more = [&info.subtitle, &info.series, &info.publisher].map(|s| line(s));
    let more: Vec<String> = more.into_iter().filter(|s| !s.is_empty()).map(|s| format!("    {s}")).collect();
    if !more.is_empty() {
        out.push("Notes:".into());
        out.extend(more);
    }
    out.join("\n")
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
