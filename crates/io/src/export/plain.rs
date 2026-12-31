use super::runs;
use crate::{Edition, SectionKind};
use loom_core::{Book, NodeId, Para, ParaKind, Style};
use std::iter::repeat_n;

/// CommonMark, with strikethrough as on GitHub and `<u>` for underline. Small capitals have no
/// Markdown form and become normal letters.
pub fn markdown(book: &Book, volume: NodeId) -> String {
    write(book, volume, true)
}

/// Plain text with a blank line between paragraphs.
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
            let body = styled(p, md);
            let (block, gap) = match p.kind {
                ParaKind::SceneBreak => ("* * *".into(), "\n\n"),
                _ if body.is_empty() => continue,
                ParaKind::Heading(l) => (heading(level + usize::from(l.max(1)), body), "\n\n"),
                ParaKind::Quote if md => (format!("> {body}"), "\n>\n"),
                ParaKind::Quote => (format!("    {body}"), "\n\n"),
                ParaKind::Bullet => (format!("{} {body}", if md { '-' } else { '•' }), "\n"),
                ParaKind::Numbered => (format!("{number}. {body}"), "\n"),
                ParaKind::Body | ParaKind::Image(_) | ParaKind::Table | ParaKind::Screen(_) => (body, "\n\n"),
            };
            out.add(p.kind, &block, gap);
        }
    }
    if !out.text.is_empty() {
        out.text.push('\n');
    }
    out.text
}

struct Blocks {
    text: String,
    last: ParaKind,
}

impl Blocks {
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
