//! Markdown: headings, lists, quotes, tables and footnotes. What is inside a line: `inline`.

mod inline;
mod notes;
mod table;

use super::plain::source_lines;
use super::split::{self, Line, Role};
use super::{Manuscript, Notice, remarks::Remarks, words};
use inline::inline;
use loom_core::{Para, ParaKind};
use notes::Notes;

pub fn read_markdown(source: &str) -> Manuscript {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let (notes, lines) = Notes::take(source_lines(source));
    let mut reader = Markdown { notes, ..Markdown::default() };
    let mut rest = lines.as_slice();
    if let Some(end) = front_matter(rest) {
        for (_, l) in &rest[1..end] {
            reader.property(l);
        }
        rest = &rest[end + 1..];
    }
    while let Some((_, line)) = rest.first() {
        let used = reader.table(rest);
        if used == 0 {
            reader.line(line, rest.get(1).map_or("", |l| &l.1));
        }
        rest = &rest[used.max(1)..];
    }
    reader.end_para();
    let left = reader.notes.left().map(|words| Line { para: Para::plain(&words), ..Line::default() });
    reader.out.extend(left);

    let mut out = split::split(reader.out, &mut Remarks::default());
    if !reader.title.is_empty() {
        out.title = reader.title;
    }
    out.author = reader.author;
    if !reader.properties.is_empty() {
        out.notes.push(Notice::DetailsLeftOut(reader.properties));
    }
    if reader.pictures > 0 {
        out.notes.push(Notice::PicturesDescribed(reader.pictures));
    }
    out
}

/// Number of the line that closes a block of `name: value` lines between two `---`.
fn front_matter(lines: &[(bool, String)]) -> Option<usize> {
    if lines.first()?.1.trim_end() != "---" {
        return None;
    }
    let end = lines.iter().skip(1).position(|l| matches!(l.1.trim_end(), "---" | "..."))? + 1;
    let is_named =
        |l: &str| l.split_once(':').is_some_and(|(name, _)| !name.is_empty() && !name.contains(' '));
    // What belongs to a property stands below one; without any, these are words between two lines.
    let is_property = |l: &str| l.starts_with([' ', '-', '#']) || is_named(l);
    let first = |l: &str| is_named(l) && !l.starts_with(['-', '#']);
    (first(&lines[1].1) && lines[1..end].iter().all(|l| is_property(&l.1))).then_some(end)
}

#[derive(Default)]
struct Markdown {
    out: Vec<Line>,
    /// Lines of the open paragraph.
    para: String,
    kind: ParaKind,
    /// The line above is empty.
    blank: bool,
    code: bool,
    title: String,
    author: String,
    properties: Vec<String>,
    pictures: usize,
    notes: Notes,
}

impl Markdown {
    /// Reads a table, if one starts here, and returns how many lines it has.
    fn table(&mut self, rest: &[(bool, String)]) -> usize {
        let found = (!self.code).then(|| table::table(rest, &mut self.notes)).flatten();
        let Some((para, used, pictures)) = found else { return 0 };
        self.end_para();
        self.blank = false;
        self.pictures += pictures;
        self.out.push(Line { para, ..Line::default() });
        used
    }

    fn property(&mut self, line: &str) {
        let (name, value) = line.split_once(':').unwrap_or(("", line));
        let value = value.trim().trim_matches(['"', '\'']);
        match name {
            "title" => self.title = value.into(),
            "author" => self.author = value.into(),
            _ if line.trim().is_empty() => {}
            _ => self.properties.push(line.trim().into()),
        }
    }

    fn line(&mut self, line: &str, next: &str) {
        let fence = |s: &str| s.trim_start().starts_with("```") || s.trim_start().starts_with("~~~");
        if self.code {
            self.code = !fence(line);
            if self.code {
                self.out.push(Line { para: Para::plain(line), ..Line::default() });
            }
            return;
        }
        let mut words = line.trim();
        if words.is_empty() {
            self.end_para();
            // The first empty line only ends the paragraph.
            if self.blank {
                self.out.push(Line::default());
            }
            self.blank = true;
            return;
        }
        self.blank = false;
        if fence(line) {
            self.end_para();
            self.code = true;
            // A name after the fence is a language; anything else is text.
            let info = words.trim_start_matches(['`', '~']);
            if info.contains(char::is_whitespace) || words.ends_with("```") && !info.is_empty() {
                self.code = false;
                self.out.push(Line { para: Para::plain(words), ..Line::default() });
            }
            return;
        }
        // Below a sentence, a line is a break and not the underline of a heading.
        let sentence = self.para.ends_with(['.', '!', '?', '…', ',', '"', '”', '’', '»', '*', '_']);
        let body = !self.para.is_empty() && self.kind == ParaKind::Body;
        if body && is_underline(words) && !(sentence && words.starts_with('-')) {
            let role = Role::Heading(if words.starts_with('=') { 1 } else { 2 });
            let text = std::mem::take(&mut self.para);
            self.push(role, ParaKind::Body, &text);
            return;
        }
        if words::is_ornament(words) {
            self.end_para();
            self.out.push(Line { para: Para::of(ParaKind::SceneBreak, ""), ..Line::default() });
            return;
        }
        let hashes = words.bytes().take_while(|b| *b == b'#').count() as u8;
        if (1..=6).contains(&hashes) && words[usize::from(hashes)..].starts_with([' ', '\t']) {
            self.end_para();
            let text = words.trim_start_matches('#').trim();
            let bare = text.trim_end_matches('#');
            let text = if bare.ends_with(' ') { bare.trim_end() } else { text };
            self.push(Role::Heading(hashes), ParaKind::Body, text);
            return;
        }
        if let Some(rest) = words.strip_prefix('>') {
            if self.kind != ParaKind::Quote {
                self.end_para();
            }
            self.kind = ParaKind::Quote;
            words = rest.trim_start_matches(['>', ' ']);
            if words.is_empty() {
                self.end_para();
                return;
            }
        } else if let Some((kind, rest)) = list_item(words, self.in_numbers()) {
            // A number that only happens to start a line does not begin a list.
            if self.para.is_empty() || self.kind != ParaKind::Body || kind == ParaKind::Bullet {
                self.end_para();
                self.kind = kind;
                words = rest;
            }
        }
        if !self.para.is_empty() {
            self.para.push(' ');
        }
        let hard = line.ends_with("  ") || words.ends_with('\\');
        self.para.push_str(words.strip_suffix('\\').unwrap_or(words));
        if hard && !next.trim().is_empty() {
            let kind = self.kind;
            self.end_para();
            self.kind = kind;
        }
    }

    /// Whether the paragraph above is an item of a numbered list.
    fn in_numbers(&self) -> bool {
        if !self.para.is_empty() {
            return self.kind == ParaKind::Numbered;
        }
        let last = self.out.iter().rfind(|l| !l.para.text.is_empty() || l.para.is_block());
        last.is_some_and(|l| l.para.kind == ParaKind::Numbered)
    }

    fn end_para(&mut self) {
        let text = std::mem::take(&mut self.para);
        let kind = std::mem::take(&mut self.kind);
        if !text.is_empty() {
            self.push(Role::Text, kind, &text);
        }
    }

    fn push(&mut self, role: Role, kind: ParaKind, text: &str) {
        let mut para = Para::of(kind, "");
        self.pictures += inline(text, &mut para, &mut self.notes);
        self.out.push(Line { para, role, ..Line::default() });
    }
}

/// The line below a heading: `===` or `---`.
fn is_underline(s: &str) -> bool {
    s.len() > 1 && (s.bytes().all(|b| b == b'=') || s.bytes().all(|b| b == b'-'))
}

/// The kind of a list and the text after its sign. `goes_on`: the item above has a number.
fn list_item(s: &str, goes_on: bool) -> Option<(ParaKind, &str)> {
    if let Some(rest) = s.strip_prefix(['-', '*', '+']) {
        return rest.starts_with([' ', '\t']).then(|| (ParaKind::Bullet, rest.trim_start()));
    }
    let digits = s.bytes().take_while(u8::is_ascii_digit).count();
    let rest = s[digits..].strip_prefix(['.', ')'])?;
    // "3. Bölüm" is a heading, a lone "3." a number, and "1984. yılında" a sentence.
    let is_item = (1..=9).contains(&digits)
        && rest.starts_with([' ', '\t'])
        && (goes_on || &s[..digits] == "1")
        && words::heading(s).is_none();
    is_item.then(|| (ParaKind::Numbered, rest.trim_start()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(m: &Manuscript) -> Vec<Vec<String>> {
        m.chapters.iter().map(|c| c.scenes.iter().map(|s| s.plain()).collect()).collect()
    }

    #[test]
    fn a_number_that_starts_a_sentence_stays() {
        let m = read_markdown("1984. yılında geldi.\n\n3. gün gitti.\n\n1. Su\n2. Ekmek\n\n3. Tuz\n\nSon.");
        assert_eq!(plain(&m), [["1984. yılında geldi.\n3. gün gitti.\nSu\nEkmek\nTuz\nSon."]]);
    }

    #[test]
    fn hostile_markdown_is_quick() {
        for piece in [
            "*a ",
            "*a_ ",
            "[",
            "[a](",
            "**a*b",
            "x`",
            "![",
            "<b",
            "^[a",
            "[^a]",
            "[^a]: b\n",
            "|",
            "|-",
            "a|\n-|\n",
        ] {
            let source = piece.repeat(50_000);
            assert!(!read_markdown(&source).chapters.is_empty());
            let closed = format!("[^a]: words\n\n{}]", piece.repeat(10_000));
            assert!(!read_markdown(&closed).chapters.is_empty());
        }
    }

    #[test]
    fn footnotes() {
        let m = read_markdown(
            "# Sea[^t]\n\nOne[^1] two^[*in* line], [^no] and `[^c]`.\n\n[^1]: First\ngoes *on*.\n\n    Second, see [^t].\n\n[^t]: On the title.\n[^c]: Code.\n[^u]: Unused.\n\nThree[^1].",
        );
        let text = &m.chapters[0].scenes[0];
        text.check();
        assert_eq!(m.chapters[0].title, "Sea");
        assert_eq!(
            text.readable(),
            [
                "One [First goes on. Second, see [^t].] two [in line], [^no] and [^c]. [On the title.]",
                "[^u]: Unused.",
                "Three [First goes on. Second, see [^t].].",
                "[^c]: Code.",
            ]
        );
        assert_eq!(text.para(0).notes[0].paras().len(), 2);
        assert_eq!(text.para(0).notes[0].para(0).marks[0].format.style, loom_core::Style::ITALIC);
        assert_eq!((m.chapters[0].scenes.len(), m.notes.len()), (1, 0));
    }

    #[test]
    fn tables() {
        let m = read_markdown(
            "Before\n| Name | Age |\n|:--|--:|\n| *Işık* \\| x[^1] | 42<br>or 43 | more |\n| Ada |\nAfter\n\n| a | b\n\n||\n|-|-|\n|1|2|\n\n[^1]: Note.\n\n```\na|b\n-|-\n```",
        );
        let text = &m.chapters[0].scenes[0];
        text.check();
        assert_eq!(
            text.readable(),
            [
                "Before",
                "",
                "Name | Age | ",
                "Işık | x [Note.] | 42 or 43 | more",
                "Ada |  | ",
                "After",
                "| a | b",
                "",
                "1 | 2",
                "a|b",
                "-|-"
            ]
        );
        let table = text.para(1).table.as_ref().unwrap();
        assert!(table.header && !text.para(4).table.as_ref().unwrap().header);
        assert_eq!(table.rows[1][1].paras().len(), 2);
        assert_eq!(table.rows[1][1].para(0).align, loom_core::Align::Right);
    }

    #[test]
    fn markdown_book() {
        let m = read_markdown(
            "---\ntitle: \"Tuz Yolu\"\nauthor: Defne\ntags: x\n---\n# Chapter 1: Sea\nOne *line*\nand more.\n\n---\n\n> Quote\n> goes on\n\n- a\n- b\n1. c\n\n### Inside\n![Map](m.png)\n\nSky\n===\nRoses,  \nviolets.\n",
        );
        assert_eq!((m.title.as_str(), m.author.as_str()), ("Tuz Yolu", "Defne"));
        assert_eq!(m.chapters.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["Sea", "Sky"]);
        assert_eq!(
            plain(&m),
            [vec!["One line and more.", "Quote goes on\na\nb\nc\nInside\nMap"], vec!["Roses,\nviolets."]]
        );
        let kinds: Vec<_> = m.chapters[0].scenes[1].paras().iter().map(|p| p.kind).collect();
        use ParaKind::*;
        assert_eq!(kinds, [Quote, Bullet, Bullet, Numbered, Heading(2), Body]);
        assert_eq!(m.notes, [Notice::DetailsLeftOut(vec!["tags: x".into()]), Notice::PicturesDescribed(1)]);
    }

    #[test]
    fn every_word_of_code_and_quotes_arrives() {
        let source = "a\n```text\n# no heading\n  two  words\n```\nb\n``` not code ```\n> one\n>\n> two\n\n~~~\nopen to the end";
        assert_eq!(
            plain(&read_markdown(source)),
            [["a\n# no heading\ntwo  words\nb\n``` not code ```\none\ntwo\nopen to the end"]]
        );
    }

    #[test]
    fn a_line_below_a_sentence_is_a_break() {
        assert_eq!(
            plain(&read_markdown("He left.\n---\nShe came.\n\n***\nEnd.")),
            [["He left.", "She came.", "End."]]
        );
        assert_eq!(read_markdown("# Salt\n\n## One\na\n\n## The Sea\nb").title, "Salt");
        assert!(read_markdown("").chapters.is_empty());
        assert_eq!(plain(&read_markdown("---\nHe left: gone.\n---\nx")), [["He left: gone.", "x"]]);
        for opening in ["# Bölüm\n- merhaba dedi", "- merhaba dedi", "  Merhaba."] {
            let m = read_markdown(&format!("---\n{opening}\n---\n\nson"));
            assert_eq!((m.word_count() > 1, m.notes.len()), (true, 0), "{opening}");
        }
    }
}
