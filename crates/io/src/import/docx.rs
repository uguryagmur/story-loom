//! Word documents. One pass over the XML collects paragraphs; `split` divides them.

mod dropped;
pub use super::archive::{Archive, Budget, too_big};
use super::parts::{self, Relation, Xml, characters, properties, relations};
use super::split::{self, Line, Role};
use super::styles::{Lists, Props, Purpose, Side, Style, Styles, attr};
use super::{Image, Manuscript};
use crate::IoError;
use dropped::Dropped;
use loom_core::{Align, AssetId, CommentId, Format, Mark, Para, ParaKind};
use quick_xml::events::{BytesStart, Event};
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

const MAX_PARAS: usize = 1_000_000;

/// Reads a Word document. Chapters come from headings, page breaks and lines such as
/// "Chapter 3" or "Bölüm 3"; scenes from "***", "#" and empty-line breaks.
pub fn read_docx(bytes: &[u8]) -> Result<Manuscript, IoError> {
    let mut zip = Archive::open(bytes, "Word (.docx)")?;
    let start = relations(&mut zip, "")?;
    let main = start.iter().find(|r| r.kind == "officeDocument");
    let main = main.map_or("word/document.xml", |r| &r.target).to_owned();
    let Some(document) = parts::text(&mut zip, &main)? else {
        return Err(IoError::Unreadable("it is not a Word (.docx) file".into()));
    };
    let links = relations(&mut zip, &main)?;
    let part = |zip: &mut Archive, kind: &str| match links.iter().find(|r| r.kind == kind) {
        Some(r) => Ok(parts::text(zip, &r.target)?.map(|x| (r.target.clone(), x))),
        None => Ok::<_, IoError>(None),
    };

    let mut doc = Document::default();
    if let Some((_, x)) = part(&mut zip, "styles")? {
        doc.styles = Styles::parse(&x)?;
    }
    if let Some((_, x)) = part(&mut zip, "numbering")? {
        doc.lists = Lists::parse(&x)?;
    }
    for kind in ["comments", "footnotes", "endnotes"] {
        if let Some((name, x)) = part(&mut zip, kind)? {
            let links = relations(&mut zip, &name)?;
            doc.read(&x, &links, &mut zip)?;
        }
    }
    for link in links.iter().filter(|r| r.kind == "header" || r.kind == "footer") {
        if !doc.dropped.headers
            && let Some(x) = parts::text(&mut zip, &link.target)?
        {
            doc.dropped.headers = parts::has_words(&x)?;
        }
    }
    let lines = doc.read(&document, &links, &mut zip)?;
    if !doc.has_body {
        return Err(IoError::Unreadable("it is not a Word (.docx) file".into()));
    }
    let mut out = doc.finish(lines);

    if let Some(core) = start.iter().find(|r| r.kind == "core-properties")
        && let Some(x) = parts::text(&mut zip, &core.target)?
    {
        let (title, author) = properties(&x)?;
        if out.title.is_empty() {
            out.title = title;
        }
        out.author = author;
    }
    Ok(out)
}

/// A paragraph while it is read.
#[derive(Default)]
struct Open {
    para: Para,
    style: Style,
    props: Props,
    /// Pictures before the first word.
    before: Vec<Line>,
    /// Pictures and text boxes that go below the paragraph.
    after: Vec<Line>,
    /// Footnotes and endnotes, by kind and id.
    notes: Vec<(bool, String)>,
    /// The break at its end was deleted with tracked changes.
    joins_next: bool,
    ends_section: bool,
}

/// Inside which kind of properties the reader is.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Within {
    #[default]
    Content,
    Para,
    ParaMark,
    Run,
    Section,
}

#[derive(Default)]
struct Document {
    styles: Styles,
    lists: Lists,

    /// Finished lines of the text, the table cells and text boxes around the current place.
    sinks: Vec<Vec<Line>>,
    /// Cells of the table rows around the current place.
    rows: Vec<Vec<Vec<Line>>>,
    para: Option<Open>,
    /// Paragraphs around the current text box.
    outer: Vec<Option<Open>>,
    /// Start of a paragraph whose end was deleted.
    joined: Option<Open>,
    within: Within,
    run: Props,
    run_style: Props,
    /// For every open field whether its code is being read, not its result.
    fields: Vec<bool>,
    /// For every `AlternateContent` whether one of its versions had something for the book.
    choices: Vec<bool>,
    new_page: bool,
    has_body: bool,
    paras: usize,
    budget: Budget,

    comments: Vec<String>,
    comment_ids: HashMap<String, usize>,
    open_comments: Vec<usize>,
    /// Those of them that no other covers yet.
    uncovered: Vec<usize>,
    /// For a comment without text of its own, the one that covers its place.
    covered_by: HashMap<usize, usize>,
    notes: HashMap<(bool, String), Vec<Line>>,
    images: Vec<Image>,
    image_ids: HashMap<String, Option<usize>>,
    left: usize,
    justified: usize,
    dropped: Dropped,
}

impl Document {
    fn read(&mut self, xml: &str, links: &[Relation], zip: &mut Archive) -> Result<Vec<Line>, IoError> {
        self.image_ids.clear();
        self.sinks = vec![vec![]];
        let mut xml = Xml::new(xml);
        let mut text: Option<String> = None;
        let mut note_id = String::new();
        while let Some(event) = xml.event()? {
            match &event {
                Event::Start(e) => {
                    let name = e.local_name();
                    let name = name.as_ref();
                    if self.skips(name) {
                        xml.skip(e)?;
                        continue;
                    }
                    match name {
                        "t" => text = Some(String::new()),
                        "footnote" | "endnote" | "comment" => {
                            // Separator lines have a type.
                            note_id = if attr(e, "type").is_some_and(|t| t != "normal") {
                                String::new()
                            } else {
                                attr(e, "id").unwrap_or_default()
                            };
                            self.sinks.push(vec![]);
                        }
                        "blip" => self.image(attr(e, "embed"), links, zip)?,
                        "imagedata" => self.image(attr(e, "id"), links, zip)?,
                        _ => self.start(name, e)?,
                    }
                }
                Event::End(e) => {
                    let name = e.local_name();
                    match name.as_ref() {
                        "t" => {
                            if let Some(t) = text.take() {
                                self.push(&t);
                            }
                        }
                        name @ ("footnote" | "endnote" | "comment") => {
                            let lines = self.close_sink()?;
                            if name == "comment" {
                                let body: Vec<&str> = lines.iter().map(|l| l.para.text.trim()).collect();
                                self.comment_ids.insert(note_id.clone(), self.comments.len());
                                self.comments.push(body.join("\n").trim().into());
                            } else if !note_id.is_empty() {
                                self.notes.insert((name == "endnote", note_id.clone()), lines);
                            }
                        }
                        name => self.end(name)?,
                    }
                }
                other => {
                    if let Some(t) = &mut text {
                        t.push_str(&characters(other).unwrap_or_default());
                    }
                }
            }
        }
        self.close_sink()
    }

    /// Whether an element with everything in it is left out.
    fn skips(&mut self, name: &str) -> bool {
        match name {
            "del" | "moveFrom" if self.within == Within::Content => {
                self.dropped.deletions += usize::from(name == "del");
                true
            }
            "Choice" | "Fallback" => self.choices.last() == Some(&true),
            "sdtPr" | "tblPr" | "trPr" | "tcPr" | "tblGrid" => true,
            // The formatting before a tracked change.
            _ => name.ends_with("Change"),
        }
    }

    fn start(&mut self, name: &str, e: &BytesStart) -> Result<(), IoError> {
        match (self.within, name) {
            // Word uses it for the font of an emoji, too.
            (_, "AlternateContent") => self.choices.push(false),
            (Within::Para, "rPr") => self.within = Within::ParaMark,
            (Within::ParaMark, "del" | "moveFrom") => {
                if let Some(p) = &mut self.para {
                    p.joins_next = true;
                }
            }
            (Within::Para, "sectPr") => {
                self.within = Within::Section;
                if let Some(p) = &mut self.para {
                    p.ends_section = true;
                }
            }
            (Within::Section, "type") => {
                if let Some(p) = &mut self.para
                    && attr(e, "val").as_deref() == Some("continuous")
                {
                    p.ends_section = false;
                }
            }
            (Within::Para, "pStyle") => {
                let style = self.styles.get(attr(e, "val").as_deref());
                if let Some(p) = &mut self.para {
                    p.style = style;
                }
            }
            (Within::Para, _) => {
                if let Some(p) = &mut self.para {
                    p.props.read(name, e);
                }
            }
            (Within::Run, "rStyle") => {
                let style = self.styles.get(attr(e, "val").as_deref());
                if style.purpose != Purpose::Hyperlink {
                    self.run_style = style.props;
                }
            }
            (Within::Run, "vanish") => self.dropped.hidden = true,
            (Within::Run, _) => self.run.read(name, e),
            (Within::ParaMark | Within::Section, _) => {}
            (Within::Content, _) => self.content(name, e)?,
        }
        Ok(())
    }

    fn content(&mut self, name: &str, e: &BytesStart) -> Result<(), IoError> {
        match name {
            "p" => {
                self.end_para()?;
                let start = self.joined.take().unwrap_or_default();
                let style = self.styles.get(None);
                self.para = Some(Open { style, props: Props::default(), joins_next: false, ..start });
            }
            "body" => self.has_body = true,
            "pPr" => self.within = Within::Para,
            "rPr" => self.within = Within::Run,
            "r" => (self.run, self.run_style) = Default::default(),
            "tab" | "ptab" => self.push("\t"),
            "br" => match attr(e, "type").as_deref() {
                Some("page") => self.page_break()?,
                Some("column") => {}
                _ => self.push("\u{2028}"),
            },
            "cr" => self.push("\u{2028}"),
            "noBreakHyphen" => self.push("\u{2011}"),
            "sym" => {
                let code = attr(e, "char").and_then(|c| u32::from_str_radix(&c, 16).ok());
                let wingdings = attr(e, "font").is_some_and(|f| f == "Wingdings");
                // Word makes the first ones itself out of :) and -->.
                let sign = match code.map(|c| c | 0xF000) {
                    Some(0xF04A) if wingdings => '☺',
                    Some(0xF04C) if wingdings => '☹',
                    Some(0xF0E0) if wingdings => '→',
                    Some(0xF0DF) if wingdings => '←',
                    _ => {
                        self.dropped.symbols += 1;
                        code.map(|c| if c < 0x100 { c | 0xF000 } else { c })
                            .and_then(char::from_u32)
                            .filter(|c| !c.is_control())
                            .unwrap_or('\u{FFFD}')
                    }
                };
                self.push(sign.encode_utf8(&mut [0; 4]));
            }
            // An emoji. Without a sign that can be read, the other version of it counts.
            "symEx" => {
                let code = attr(e, "char").and_then(|c| u32::from_str_radix(&c, 16).ok());
                if let Some(sign) = code.and_then(char::from_u32).filter(|c| !c.is_control()) {
                    self.push(sign.encode_utf8(&mut [0; 4]));
                }
            }
            "ins" => self.dropped.insertions += 1,
            "fldChar" => match attr(e, "fldCharType").as_deref() {
                Some("begin") => self.fields.push(true),
                Some("separate") => {
                    if let Some(f) = self.fields.last_mut() {
                        *f = false;
                    }
                }
                _ => _ = self.fields.pop(),
            },
            "footnoteReference" | "endnoteReference" => {
                self.found();
                if let (Some(p), Some(id)) = (&mut self.para, attr(e, "id")) {
                    p.notes.push((name == "endnoteReference", id));
                }
            }
            "commentRangeStart" => {
                if let Some(c) = self.comment(e) {
                    self.open_comments.push(c);
                    self.uncovered.push(c);
                }
            }
            "commentRangeEnd" => {
                if let Some(c) = self.comment(e) {
                    self.close_comment(c);
                }
            }
            "commentReference" => {
                if let Some(c) = self.comment(e) {
                    self.close_comment(c);
                    self.place_comment(c)?;
                }
            }
            "txbxContent" => {
                self.found();
                self.outer.push(self.para.take());
                self.sinks.push(vec![]);
            }
            "tbl" => {
                self.dropped.tables += 1;
                self.outer.push(self.para.take());
            }
            "tr" => self.rows.push(vec![]),
            "tc" => self.sinks.push(vec![]),
            "altChunk" => self.dropped.documents += 1,
            "chart" | "relIds" => {
                self.found();
                self.dropped.images += 1;
            }
            _ => {}
        }
        Ok(())
    }

    fn end(&mut self, name: &str) -> Result<(), IoError> {
        match name {
            "pPr" | "sectPr" | "rPr" => {
                self.within = match self.within {
                    Within::ParaMark | Within::Section => Within::Para,
                    _ => Within::Content,
                }
            }
            "p" => self.end_para()?,
            "AlternateContent" => {
                if self.choices.pop() == Some(true) {
                    self.found();
                }
            }
            "txbxContent" => {
                let lines = self.close_sink()?;
                self.para = self.outer.pop().flatten();
                match &mut self.para {
                    Some(p) => p.after.extend(lines),
                    None => self.emit(lines)?,
                }
            }
            "tc" => {
                let lines = self.close_sink()?;
                if let Some(row) = self.rows.last_mut() {
                    row.push(lines);
                }
            }
            "tr" => {
                if let Some(cells) = self.rows.pop() {
                    // The text of a table in a table is copied once for every table around it.
                    self.budget.take(cells.iter().map(|c| size(c)).sum())?;
                    self.emit(row_lines(cells))?;
                }
            }
            "tbl" => self.para = self.outer.pop().flatten(),
            _ => {}
        }
        Ok(())
    }

    fn emit(&mut self, lines: impl IntoIterator<Item = Line>) -> Result<(), IoError> {
        if let Some(sink) = self.sinks.last_mut() {
            let before = sink.len();
            sink.extend(lines);
            self.paras += sink.len() - before;
        }
        if self.paras > MAX_PARAS { Err(too_big()) } else { Ok(()) }
    }

    /// Ends the text, cell, text box or note around the current place.
    fn close_sink(&mut self) -> Result<Vec<Line>, IoError> {
        self.end_para()?;
        if let Some(p) = self.joined.take() {
            self.para = Some(p);
            self.end_para()?;
        }
        Ok(self.sinks.pop().unwrap_or_default())
    }

    /// Notes that the version of an `AlternateContent` around the current place says something.
    fn found(&mut self) {
        if let Some(c) = self.choices.last_mut() {
            *c = true;
        }
    }

    fn push(&mut self, text: &str) {
        if self.fields.contains(&true) || text.is_empty() {
            return;
        }
        self.found();
        // Text goes on after a paragraph inside a paragraph, as in shapes from PowerPoint.
        let p = self.para.get_or_insert_with(|| Open { style: self.styles.get(None), ..Open::default() });
        let mut format = if matches!(p.style.purpose, Purpose::Heading(_) | Purpose::Title) {
            self.run.format(&self.run_style, &Props::default())
        } else {
            self.run.format(&self.run_style, &p.style.props)
        };
        if let Some(&top) = self.open_comments.last() {
            format.comment = Some(CommentId(top as u64));
            for c in self.uncovered.extract_if(.., |c| *c != top) {
                self.covered_by.entry(c).or_insert(top);
            }
        }
        if text.contains(['\n', '\r']) {
            p.para.push(&text.replace("\r\n", " ").replace(['\n', '\r'], " "), format);
        } else {
            p.para.push(text, format);
        }
    }

    fn page_break(&mut self) -> Result<(), IoError> {
        let Some(p) = &mut self.para else { return Ok(()) };
        if p.para.text.trim().is_empty() && p.before.is_empty() && p.after.is_empty() {
            // Spaces and empty lines before a new page say nothing.
            p.para = Para::default();
            self.new_page = true;
            return Ok(());
        }
        // What follows in the same paragraph goes to the next page, and so does its end.
        let rest = Open {
            style: p.style.clone(),
            props: p.props.clone(),
            joins_next: std::mem::take(&mut p.joins_next),
            ends_section: std::mem::take(&mut p.ends_section),
            ..Open::default()
        };
        self.end_para()?;
        self.new_page = true;
        self.para = Some(rest);
        Ok(())
    }

    fn comment(&self, e: &BytesStart) -> Option<usize> {
        self.comment_ids.get(&attr(e, "id")?).copied()
    }

    fn close_comment(&mut self, c: usize) {
        self.open_comments.retain(|o| *o != c);
        self.uncovered.retain(|o| *o != c);
    }

    /// A comment on a place and not on words belongs to the word before it.
    fn place_comment(&mut self, c: usize) -> Result<(), IoError> {
        let Some(p) = &mut self.para else { return Ok(()) };
        self.budget.take(p.para.marks.len())?;
        let id = CommentId(c as u64);
        if self.covered_by.contains_key(&c) || p.para.marks.iter().any(|m| m.format.comment == Some(id)) {
            return Ok(());
        }
        let text = p.para.text.trim_end();
        let word = text
            .rfind(char::is_whitespace)
            .map_or(0, |i| i + text[i..].chars().next().map_or(0, char::len_utf8));
        let (end, mut taken) = (text.len(), None);
        for (r, f) in p.para.segments() {
            if r.start < end && word < r.end {
                taken = taken.or(f.comment);
            }
        }
        match taken {
            Some(t) => _ = self.covered_by.insert(c, t.0 as usize),
            None => {
                // This makes a copy of the paragraph.
                self.budget.take(bytes(&p.para))?;
                p.para.format_range(word..end, |f| f.comment = Some(id));
            }
        }
        Ok(())
    }

    fn image(&mut self, id: Option<String>, links: &[Relation], zip: &mut Archive) -> Result<(), IoError> {
        self.found();
        let id = id.unwrap_or_default();
        let known = match self.image_ids.get(&id) {
            Some(n) => *n,
            None => {
                let link = links.iter().find(|r| r.id == id);
                let bytes = link.map_or(Ok(None), |r| zip.read(&r.target))?.unwrap_or_default();
                let mime = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
                    Some("image/png")
                } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
                    Some("image/jpeg")
                } else {
                    None
                };
                let n = mime.zip(link).map(|(mime, link)| {
                    let name = link.target.rsplit('/').next().unwrap_or_default().into();
                    self.images.push(Image { name, mime: mime.into(), bytes: bytes.into() });
                    self.images.len() - 1
                });
                self.image_ids.insert(id, n);
                n
            }
        };
        match (known, &mut self.para) {
            (Some(n), Some(p)) => {
                let para = Para::of(ParaKind::Image(AssetId(n as u64)), "");
                let line = Line { para, ..Line::default() };
                if p.para.text.trim().is_empty() {
                    p.para = Para::default();
                    p.before.push(line);
                } else {
                    p.after.push(line);
                }
            }
            _ => self.dropped.images += 1,
        }
        Ok(())
    }

    fn end_para(&mut self) -> Result<(), IoError> {
        // Field codes stay within a paragraph; a missing end must not hide the rest.
        self.fields.iter_mut().for_each(|f| *f = false);
        let Some(mut p) = self.para.take() else { return Ok(()) };
        if p.joins_next {
            self.joined = Some(p);
            return Ok(());
        }
        let ends_section = p.ends_section;
        for id in std::mem::take(&mut p.notes) {
            // A note can be referred to more than once.
            let Some(note) = self.notes.get(&id) else { continue };
            self.budget.take(size(note))?;
            self.dropped.notes += 1;
            let mut words = Para::default();
            for l in note {
                if l.para.is_block() {
                    p.after.push(l.clone());
                } else if !l.para.text.trim().is_empty() {
                    words.push(if words.text.is_empty() { "" } else { " " }, Format::default());
                    words.push_from(&l.para, inner(&l.para.text));
                }
            }
            p.para.push(" [", Format::default());
            p.para.push_from(&words, 0..words.text.len());
            p.para.push("]", Format::default());
        }

        let style = &p.style;
        if style.purpose == Purpose::Contents && !p.para.text.trim().is_empty() {
            self.dropped.contents = true;
            return Ok(());
        }
        if style.purpose == Purpose::Caption
            && let Some(last) = self.sinks.last_mut().and_then(|s| s.last_mut())
            && matches!(last.para.kind, ParaKind::Image(_))
            && last.para.text.is_empty()
            && p.before.is_empty()
        {
            for (at, format) in p.para.segments() {
                last.para.push(&p.para.text[at].replace('\u{2028}', " "), format);
            }
            return self.emit(p.after);
        }

        let list = self.lists.get(&p.props, &style.props);
        let role = match (p.props.outline, style.purpose, style.props.outline) {
            (Some(n @ 0..9), ..) => Role::Heading(n + 1),
            (Some(_), ..) => Role::Text,
            (None, Purpose::Heading(n), _) => Role::Heading(n),
            (None, Purpose::Title, _) => Role::Title,
            (None, _, Some(n @ 0..9)) => Role::Heading(n + 1),
            _ if list.chapter => Role::Heading(1),
            _ => Role::Text,
        };
        p.para.kind = match style.purpose {
            Purpose::Quote => ParaKind::Quote,
            _ => list.kind,
        };
        p.para.align = match p.props.side.or(style.props.side) {
            Some(Side::Center) => Align::Center,
            Some(Side::Right) => Align::Right,
            Some(Side::Left) => {
                self.left += 1;
                Align::Left
            }
            Some(Side::Both) => {
                self.justified += 1;
                Align::Auto
            }
            None => Align::Auto,
        };
        let new_page =
            std::mem::take(&mut self.new_page) || p.props.new_page.or(style.props.new_page).unwrap_or(false);
        let first = Line {
            role,
            new_page,
            numbered: role != Role::Text && (list.chapter || list.kind == ParaKind::Numbered),
            para: Para::default(),
        };
        let mut lines = p.before;
        if role == Role::Text {
            // Lines are the only line breaks the app knows.
            let mut start = 0;
            let ends: Vec<usize> = p.para.text.match_indices('\u{2028}').map(|(i, _)| i).collect();
            for end in ends.into_iter().chain([p.para.text.len()]) {
                let mut para = Para { kind: p.para.kind, align: p.para.align, ..Para::default() };
                para.push_from(&p.para, start..end);
                let has_image = !lines.is_empty() && start == 0;
                if !(has_image && para.text.trim().is_empty()) {
                    lines.push(Line { para, role, ..Line::default() });
                }
                start = end + '\u{2028}'.len_utf8();
            }
        } else if !lines.is_empty() && p.para.text.trim().is_empty() && !first.numbered {
            // A picture in a heading style is no heading.
        } else {
            lines.push(Line { para: p.para, ..first.clone() });
        }
        if let Some(l) = lines.first_mut() {
            l.new_page = new_page;
        }
        self.new_page = ends_section;
        lines.append(&mut p.after);
        self.emit(lines)
    }

    fn finish(self, mut lines: Vec<Line>) -> Manuscript {
        // Left is only worth keeping where the rest is justified.
        if self.left >= self.justified {
            for l in lines.iter_mut().filter(|l| l.para.align == Align::Left) {
                l.para.align = Align::Auto;
            }
        }
        let mut out = split::split(lines);
        out.images = self.images;
        out.comments = self.comments;
        self.dropped.describe(&mut out.notes);

        let scenes = || out.chapters.iter().flat_map(|c| &c.scenes);
        let used: HashSet<usize> = scenes()
            .flat_map(|s| s.paras())
            .flat_map(|p| &p.marks)
            .filter_map(|m| m.format.comment.map(|c| c.0 as usize))
            .collect();
        for c in 0..out.comments.len() {
            if used.contains(&c) || out.comments[c].is_empty() {
                continue;
            }
            let text = out.comments[c].clone();
            match self.covered_by.get(&c).filter(|o| used.contains(o)) {
                Some(&other) => {
                    let there = &mut out.comments[other];
                    *there = if c < other { format!("{text}\n{there}") } else { format!("{there}\n{text}") };
                }
                None => out.notes.push(format!("A comment has no place in the text: “{text}”")),
            }
        }
        out
    }
}

/// How many bytes a copy of these lines takes.
fn size(lines: &[Line]) -> usize {
    lines.iter().map(|l| size_of::<Line>() + bytes(&l.para)).sum()
}
fn bytes(p: &Para) -> usize {
    p.text.len() + p.marks.len() * size_of::<Mark>()
}

/// The range of a text without the spaces around it.
fn inner(text: &str) -> Range<usize> {
    text.len() - text.trim_start().len()..text.trim_end().len()
}

/// A table row as one paragraph with " | " between the cells. Text in a single cell stays as
/// it is, because such tables only draw a frame.
fn row_lines(cells: Vec<Vec<Line>>) -> Vec<Line> {
    let filled = |c: &Vec<Line>| c.iter().any(|l| !l.para.text.trim().is_empty());
    if cells.iter().filter(|c| filled(c)).count() < 2 {
        let empty =
            cells.iter().all(|c| c.iter().all(|l| l.para.text.trim().is_empty() && !l.para.is_block()));
        return if empty { vec![] } else { cells.into_iter().flatten().collect() };
    }
    let mut row = Line::default();
    let mut images = vec![];
    for (i, cell) in cells.into_iter().enumerate() {
        row.para.push(if i > 0 { " | " } else { "" }, Format::default());
        let mut space = "";
        for l in cell {
            row.new_page |= l.new_page;
            if l.para.is_block() {
                images.push(l);
            } else if !l.para.text.trim().is_empty() {
                row.para.push(space, Format::default());
                row.para.push_from(&l.para, inner(&l.para.text));
                space = " ";
            }
        }
    }
    std::iter::once(row).chain(images).collect()
}
