use super::super::{Picture, bare, escape, flush, picture, printed, runs, title_of};
use super::{DocxStyle, Layout, run::text_runs};
use crate::{Edition, Section, SectionKind, words::words};
use loom_core::{Align, AssetId, Book, CommentId, Format, Highlight, NOTE, Para, ParaKind, Style};
use std::{collections::BTreeMap, fmt::Write, sync::Arc};

/// A comment in the file.
pub struct Remarked {
    pub id: CommentId,
    /// The words it is on, if it cannot stand there itself.
    pub quote: String,
}

/// Writes the paragraphs of the document and notes what they refer to.
pub struct Body<'a> {
    pub book: &'a Book,
    pub layout: &'a Layout,
    pub xml: String,
    pub images: BTreeMap<AssetId, Picture<'a>>,
    /// The comment with number `n` in the file is `comments[n]`.
    pub comments: Vec<Remarked>,
    /// The paragraphs of each footnote.
    pub notes: Vec<String>,
    /// How many numbered lists there are.
    pub lists: usize,
    /// The comment that goes on, with its number.
    open: Option<(CommentId, usize)>,
    new_page: bool,
    /// Where the settings of the last paragraph end in `xml`.
    settings_end: usize,
    sections: usize,
    headings: usize,
    pictures: usize,
    /// Nothing follows the last table yet. Word needs a paragraph between two tables, and after
    /// a table at the end of a page.
    after_table: bool,
}

/// Paragraph settings that differ from its style.
#[derive(Default)]
pub struct Extra {
    pub list: Option<usize>,
    pub before: Option<u32>,
    pub after: Option<u32>,
    pub align: Align,
    pub keep_next: bool,
}

impl<'a> Body<'a> {
    pub fn new(book: &'a Book, layout: &'a Layout) -> Self {
        Self {
            book,
            layout,
            xml: String::new(),
            images: BTreeMap::new(),
            comments: vec![],
            notes: vec![],
            lists: 0,
            open: None,
            new_page: false,
            settings_end: 0,
            sections: 0,
            headings: 0,
            pictures: 0,
            after_table: false,
        }
    }

    /// The next paragraph starts on a new page. This is a section break, because Word ignores
    /// the space above a heading after a page break.
    pub fn new_page(&mut self) {
        self.new_page = true;
    }

    /// A line of plain text, with more space before it than its style has.
    pub fn line(&mut self, style: &str, before: Option<u32>, text: &str) {
        self.para(style, Extra { before, ..Extra::default() }, &self.plain(text));
    }

    fn plain(&self, text: &str) -> String {
        text_runs(self.layout.language, "", text)
    }

    /// Page settings; the first ones also hold the header or footer of the whole document.
    pub fn page(&mut self) -> String {
        self.end_table();
        self.sections += 1;
        self.layout.page(self.sections == 1)
    }

    fn para(&mut self, style: &str, extra: Extra, content: &str) {
        if std::mem::take(&mut self.new_page) {
            let page = self.page();
            self.xml.insert_str(self.settings_end, &page);
        }
        self.after_table = false;
        _ = write!(self.xml, "<w:p><w:pPr>{}", self.settings(style, &extra));
        self.settings_end = self.xml.len();
        _ = write!(self.xml, "</w:pPr>{content}</w:p>");
    }

    /// The settings of a paragraph, without their tag.
    pub fn settings(&self, style: &str, extra: &Extra) -> String {
        let mut o = String::new();
        if style != "Normal" {
            _ = write!(o, "<w:pStyle w:val=\"{style}\"/>");
        }
        if extra.keep_next {
            o.push_str("<w:keepNext/>");
        }
        if let Some(list) = extra.list {
            _ = write!(o, "<w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"{list}\"/></w:numPr>");
        }
        if extra.before.is_some() || extra.after.is_some() {
            let side = |name, n: Option<u32>| n.map_or(String::new(), |n| format!(" w:{name}=\"{n}\""));
            _ = write!(o, "<w:spacing{}{}/>", side("before", extra.before), side("after", extra.after));
        }
        // In a text from right to left Word calls the side where lines start "left".
        let side = match (extra.align, self.layout.language.rtl()) {
            (Align::Auto, _) => return o,
            (Align::Center, _) => "center",
            (Align::Left, false) | (Align::Right, true) => "left",
            (Align::Right, false) | (Align::Left, true) => "right",
        };
        if side != "left" {
            o.push_str(&self.layout.indent(""));
        }
        _ = write!(o, "<w:jc w:val=\"{side}\"/>");
        o
    }

    fn end_table(&mut self) {
        if self.after_table {
            self.para("TableEnd", Extra::default(), "");
        }
    }

    pub fn sections(&mut self, edition: &Edition) {
        for s in &edition.sections {
            self.new_page |= !self.xml.is_empty();
            match s.kind {
                SectionKind::Title => self.title_page(edition),
                SectionKind::Contents => self.contents(edition),
                _ => self.section(s),
            }
        }
        if self.xml.is_empty() {
            self.para("Normal", Extra::default(), "");
        }
    }

    fn title_page(&mut self, edition: &Edition) {
        let info = &edition.info;
        self.line("Title", Some(2400), title_of(edition));
        for (style, before, text) in [
            ("Subtitle", None, &info.subtitle),
            ("Subtitle", None, &info.series),
            ("Author", None, &info.author),
            ("Author", Some(2400), &info.publisher),
        ] {
            if !text.trim().is_empty() {
                self.line(style, before, text.trim());
            }
        }
    }

    /// A contents field with its entries. It has no page numbers, because only Word knows
    /// them; "Update field" adds them.
    fn contents(&mut self, edition: &Edition) {
        let listed: Vec<&Section> = edition.sections.iter().filter(|s| s.in_contents()).collect();
        if listed.is_empty() {
            return;
        }
        self.xml.push_str(
            "<w:sdt><w:sdtPr><w:docPartObj><w:docPartGallery w:val=\"Table of Contents\"/><w:docPartUnique/>\
             </w:docPartObj></w:sdtPr><w:sdtContent>",
        );
        self.line("TOCHeading", None, words(self.layout.language).contents);
        let field = |kind: &str| format!("<w:r><w:fldChar w:fldCharType=\"{kind}\"/></w:r>");
        let deepest = self.layout.chapter_level();
        for (i, s) in listed.iter().enumerate() {
            let mut content = String::new();
            if i == 0 {
                _ = write!(
                    content,
                    "{}<w:r><w:instrText xml:space=\"preserve\"> TOC \\o \"1-{deepest}\" \\h \\z \\u </w:instrText></w:r>{}",
                    field("begin"),
                    field("separate")
                );
            }
            let text = self.plain(&s.heading());
            _ = write!(
                content,
                "<w:hyperlink w:anchor=\"{}\" w:history=\"1\">{text}</w:hyperlink>",
                bookmark(i + 1)
            );
            if i + 1 == listed.len() {
                content.push_str(&field("end"));
            }
            let level = if s.kind == SectionKind::Chapter { deepest } else { 1 };
            self.para(&format!("TOC{level}"), Extra::default(), &content);
        }
        self.xml.push_str("</w:sdtContent></w:sdt>");
        // Updating the field replaces everything in it, so the section ends outside.
        self.para("TOC1", Extra::default(), "");
    }

    fn section(&mut self, s: &Section) {
        let heading = s.heading();
        if !heading.is_empty() {
            let style = match s.kind {
                SectionKind::Part => "Heading1".into(),
                SectionKind::Chapter => format!("Heading{}", self.layout.chapter_level()),
                _ if self.layout.has_parts => "EndHeading".into(),
                _ => "Heading1".into(),
            };
            self.headings += 1;
            let n = self.headings;
            let content = format!(
                "<w:bookmarkStart w:id=\"{n}\" w:name=\"{}\"/>{}<w:bookmarkEnd w:id=\"{n}\"/>",
                bookmark(n),
                self.plain(&heading)
            );
            self.para(&style, Extra::default(), &content);
        }
        // Pages without a heading start lower, as in a printed book.
        let mut before = heading.is_empty().then(|| self.layout.text_height() / 4);
        let body = match s.kind {
            SectionKind::Copyright => "Copyright",
            SectionKind::Dedication => "Dedication",
            SectionKind::Epigraph => "Epigraph",
            _ => "Normal",
        };
        let reading = self.layout.style == DocxStyle::Reading;
        let language = self.layout.language;
        let mut first = true;
        let mut previous = None;
        for (i, p) in s.paras.iter().enumerate() {
            // Space around a table comes from its neighbours.
            let table = |p: Option<&Arc<Para>>| p.is_some_and(|p| p.kind == ParaKind::Table);
            let mut extra = Extra { align: p.align, before: before.take(), ..Extra::default() };
            extra.after = table(s.paras.get(i + 1)).then_some(TABLE_GAP);
            if self.after_table && extra.before.is_none() {
                extra.before = Some(TABLE_GAP);
            }
            let flush = flush(language, p, first && reading);
            let mut style = match p.kind {
                ParaKind::Body if flush && body == "Normal" => "FirstParagraph",
                ParaKind::Body => body,
                ParaKind::Quote => "Quote",
                ParaKind::Bullet => "ListBullet",
                ParaKind::Numbered => "ListNumber",
                ParaKind::SceneBreak => "SceneBreak",
                ParaKind::Image(_) | ParaKind::Table => "Caption",
                ParaKind::Screen(line) => Layout::screen_style(line),
                ParaKind::Heading(_) => "",
            };
            let level;
            match p.kind {
                ParaKind::Heading(l) => {
                    level = format!("Heading{}", self.layout.chapter_level() + l.clamp(1, 3));
                    style = &level;
                }
                ParaKind::Bullet => extra.list = Some(1),
                ParaKind::Numbered => extra.list = Some(self.numbered(previous)),
                ParaKind::Image(id) => {
                    let caption = !p.text.trim().is_empty();
                    if let Some(drawing) = self.drawing(id, &bare(p)) {
                        let before = extra.before.take();
                        let figure = Extra { before, align: p.align, keep_next: caption, ..Extra::default() };
                        self.para("Figure", figure, &drawing);
                    }
                    if !caption {
                        previous = Some(p.kind);
                        continue;
                    }
                }
                ParaKind::Table => {
                    let caption = !p.text.trim().is_empty();
                    if let Some(before) = extra.before.take() {
                        self.para("TableEnd", Extra { before: Some(before), ..Extra::default() }, "");
                    }
                    if let Some(table) = &p.table {
                        let xml = self.table_xml(table, caption);
                        self.xml.push_str(&xml);
                        self.after_table = true;
                    }
                    if !caption {
                        previous = Some(p.kind);
                        first = false;
                        continue;
                    }
                    extra.before = Some(TABLE_GAP / 2);
                }
                _ => {}
            }
            let content = if p.kind == ParaKind::SceneBreak {
                self.plain(if self.layout.hash_breaks() { "#" } else { "* * *" })
            } else {
                self.runs(&printed(language, p), &s.paras[i + 1..])
            };
            self.para(style, extra, &content);
            let empty = p.kind == ParaKind::Body && p.text.trim().is_empty();
            first = empty || matches!(p.kind, ParaKind::SceneBreak | ParaKind::Heading(_));
            previous = Some(p.kind);
        }
    }

    /// The list of a numbered paragraph: a new one unless it follows another.
    pub fn numbered(&mut self, previous: Option<ParaKind>) -> usize {
        self.lists += usize::from(previous != Some(ParaKind::Numbered));
        self.lists + 1
    }

    /// The text of a paragraph. A comment may go on in the paragraphs that follow.
    pub fn runs(&mut self, p: &Para, following: &[Arc<Para>]) -> String {
        let mut o = String::with_capacity(p.text.len() + 64);
        let book = self.book;
        let known = |c: Option<CommentId>| c.filter(|id| book.comments.contains_key(id));
        let mut notes = p.notes.iter();
        for (format, text) in runs(p, self.layout.style == DocxStyle::Manuscript) {
            let comment = known(format.comment);
            if comment != self.open.map(|(id, _)| id) {
                close(&mut self.open, &mut o);
                if let Some(id) = comment {
                    let n = self.comments.len();
                    start_comment(n, &mut o);
                    self.comments.push(Remarked { id, quote: String::new() });
                    self.open = Some((id, n));
                }
            }
            let style = run_style(format);
            for (i, part) in text.split(NOTE).enumerate() {
                if i > 0
                    && let Some(note) = notes.next()
                {
                    o.push_str(&self.note(note));
                }
                o.push_str(&text_runs(self.layout.language, &style, part));
            }
        }
        if let Some((open, _)) = self.open {
            let next = following.iter().find(|p| !p.text.is_empty()).and_then(|p| p.marks.first());
            if next.filter(|m| m.start == 0).and_then(|m| m.format.comment) != Some(open) {
                close(&mut self.open, &mut o);
            }
        }
        o
    }

    /// Does something with a text inside this one, which has comments of its own.
    pub fn aside<T>(&mut self, write: impl FnOnce(&mut Self) -> T) -> T {
        let outer = self.open.take();
        let done = write(self);
        self.open = outer;
        done
    }

    fn drawing(&mut self, id: AssetId, caption: &str) -> Option<String> {
        const TWIP: f64 = 635.0; // in EMU, the unit of drawings
        const PIXEL: f64 = 9525.0;
        let image = picture(self.book, id)?;
        let (w, h) = (f64::from(image.width) * PIXEL, f64::from(image.height) * PIXEL);
        let (max_w, max_h) =
            (f64::from(self.layout.text_width()), f64::from(self.layout.text_height()) * 0.6);
        let scale = (max_w * TWIP / w).min(max_h * TWIP / h).min(1.0);
        let (w, h) = ((w * scale).max(1.0) as u64, (h * scale).max(1.0) as u64);
        self.images.insert(id, image);
        self.pictures += 1;
        let n = self.pictures;
        let caption = escape(caption);
        Some(format!(
            "<w:r><w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\"><wp:extent cx=\"{w}\" cy=\"{h}\"/>\
             <wp:docPr id=\"{n}\" name=\"Image {n}\" descr=\"{caption}\"/><a:graphic>\
             <a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic>\
             <pic:nvPicPr><pic:cNvPr id=\"{n}\" name=\"Image {n}\"/><pic:cNvPicPr/></pic:nvPicPr>\
             <pic:blipFill><a:blip r:embed=\"rIdImage{}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>\
             <pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{w}\" cy=\"{h}\"/></a:xfrm>\
             <a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic>\
             </wp:inline></w:drawing></w:r>",
            id.0
        ))
    }
}

/// Space above and below a table.
const TABLE_GAP: u32 = 200;

/// Ends the open comment.
fn close(open: &mut Option<(CommentId, usize)>, o: &mut String) {
    if let Some((_, n)) = open.take() {
        end_comment(n, o);
    }
}
pub fn start_comment(n: usize, o: &mut String) {
    _ = write!(o, "<w:commentRangeStart w:id=\"{n}\"/>");
}
pub fn end_comment(n: usize, o: &mut String) {
    _ = write!(
        o,
        "<w:commentRangeEnd w:id=\"{n}\"/><w:r><w:rPr><w:rStyle w:val=\"CommentReference\"/></w:rPr>\
         <w:commentReference w:id=\"{n}\"/></w:r>"
    );
}

fn bookmark(heading: usize) -> String {
    format!("_Toc{heading:06}")
}

fn run_style(format: Format) -> String {
    let mut o = String::new();
    for (style, tag) in [
        (Style::BOLD, "<w:b/><w:bCs/>"),
        (Style::ITALIC, "<w:i/><w:iCs/>"),
        (Style::SMALL_CAPS, "<w:smallCaps/>"),
        (Style::STRIKE, "<w:strike/>"),
    ] {
        if format.style.has(style) {
            o.push_str(tag);
        }
    }
    o.push_str(match format.highlight {
        None => "",
        Some(Highlight::Yellow) => "<w:highlight w:val=\"yellow\"/>",
        Some(Highlight::Green) => "<w:highlight w:val=\"green\"/>",
        Some(Highlight::Blue) => "<w:highlight w:val=\"cyan\"/>",
        Some(Highlight::Pink) => "<w:highlight w:val=\"magenta\"/>",
    });
    if format.style.has(Style::UNDERLINE) {
        o.push_str("<w:u w:val=\"single\"/>");
    }
    o
}
