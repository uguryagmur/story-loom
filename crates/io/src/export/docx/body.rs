use super::super::{Picture, escape, picture, runs, title_of};
use super::{DocxStyle, Layout};
use crate::{Edition, Section, SectionKind};
use loom_core::{Align, AssetId, Book, CommentId, Format, Highlight, Language, Para, ParaKind, Style};
use std::{collections::BTreeMap, fmt::Write, sync::Arc};

/// Writes the paragraphs of the document and notes what they refer to.
pub struct Body<'a> {
    book: &'a Book,
    layout: &'a Layout,
    pub xml: String,
    pub images: BTreeMap<AssetId, Picture<'a>>,
    /// The comment with number `n` in the file is `comments[n]`.
    pub comments: Vec<CommentId>,
    /// How many numbered lists there are.
    pub lists: usize,
    open: Option<CommentId>,
    new_page: bool,
    /// Where the settings of the last paragraph end in `xml`.
    settings_end: usize,
    sections: usize,
    headings: usize,
    pictures: usize,
}

/// Paragraph settings that differ from its style.
#[derive(Default)]
struct Extra {
    list: Option<usize>,
    before: Option<u32>,
    align: Align,
    keep_next: bool,
}

impl<'a> Body<'a> {
    pub fn new(book: &'a Book, layout: &'a Layout) -> Self {
        Self {
            book,
            layout,
            xml: String::new(),
            images: BTreeMap::new(),
            comments: vec![],
            lists: 0,
            open: None,
            new_page: false,
            settings_end: 0,
            sections: 0,
            headings: 0,
            pictures: 0,
        }
    }

    /// The next paragraph starts on a new page. This is a section break, because Word ignores
    /// the space above a heading after a page break.
    pub fn new_page(&mut self) {
        self.new_page = true;
    }

    /// A line of plain text, with more space before it than its style has.
    pub fn line(&mut self, style: &str, before: Option<u32>, text: &str) {
        self.para(style, Extra { before, ..Extra::default() }, &text_runs("", text));
    }

    /// Page settings; the first ones also hold the header or footer of the whole document.
    pub fn page(&mut self) -> String {
        self.sections += 1;
        self.layout.page(self.sections == 1)
    }

    fn para(&mut self, style: &str, extra: Extra, content: &str) {
        if std::mem::take(&mut self.new_page) {
            let page = self.page();
            self.xml.insert_str(self.settings_end, &page);
        }
        let o = &mut self.xml;
        o.push_str("<w:p><w:pPr>");
        if style != "Normal" {
            _ = write!(o, "<w:pStyle w:val=\"{style}\"/>");
        }
        if extra.keep_next {
            o.push_str("<w:keepNext/>");
        }
        if let Some(list) = extra.list {
            _ = write!(o, "<w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"{list}\"/></w:numPr>");
        }
        if let Some(before) = extra.before {
            _ = write!(o, "<w:spacing w:before=\"{before}\"/>");
        }
        o.push_str(match extra.align {
            Align::Auto => "",
            Align::Left => "<w:jc w:val=\"left\"/>",
            Align::Center => "<w:ind w:firstLine=\"0\"/><w:jc w:val=\"center\"/>",
            Align::Right => "<w:ind w:firstLine=\"0\"/><w:jc w:val=\"right\"/>",
        });
        self.settings_end = o.len();
        _ = write!(o, "</w:pPr>{content}</w:p>");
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
        let turkish = self.book.language == Language::Turkish;
        self.line("TOCHeading", None, if turkish { "İçindekiler" } else { "Contents" });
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
            let text = text_runs("", &s.heading());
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
                text_runs("", &heading)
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
        let mut first = true;
        let mut previous = None;
        for (i, p) in s.paras.iter().enumerate() {
            let mut extra = Extra { align: p.align, before: before.take(), ..Extra::default() };
            let mut style = match p.kind {
                ParaKind::Body if first && reading && body == "Normal" => "FirstParagraph",
                ParaKind::Body | ParaKind::Table | ParaKind::Screen(_) => body,
                ParaKind::Quote => "Quote",
                ParaKind::Bullet => "ListBullet",
                ParaKind::Numbered => "ListNumber",
                ParaKind::SceneBreak => "SceneBreak",
                ParaKind::Image(_) => "Caption",
                ParaKind::Heading(_) => "",
            };
            let level;
            match p.kind {
                ParaKind::Heading(l) => {
                    level = format!("Heading{}", self.layout.chapter_level() + l.clamp(1, 3));
                    style = &level;
                }
                ParaKind::Bullet => extra.list = Some(1),
                ParaKind::Numbered => {
                    self.lists += usize::from(previous != Some(ParaKind::Numbered));
                    extra.list = Some(self.lists + 1);
                }
                ParaKind::Image(id) => {
                    let caption = !p.text.trim().is_empty();
                    if let Some(drawing) = self.drawing(id, p.text.trim()) {
                        let keep_next = caption;
                        let before = extra.before.take();
                        self.para(
                            "Figure",
                            Extra { before, align: p.align, keep_next, list: None },
                            &drawing,
                        );
                    }
                    if !caption {
                        previous = Some(p.kind);
                        continue;
                    }
                }
                _ => {}
            }
            let content = if p.kind == ParaKind::SceneBreak {
                text_runs("", if reading { "* * *" } else { "#" })
            } else {
                self.runs(p, &s.paras[i + 1..])
            };
            self.para(style, extra, &content);
            let empty = p.kind == ParaKind::Body && p.text.trim().is_empty();
            first = empty || matches!(p.kind, ParaKind::SceneBreak | ParaKind::Heading(_));
            previous = Some(p.kind);
        }
    }

    /// The text of a paragraph. A comment may go on in the paragraphs that follow.
    fn runs(&mut self, p: &Para, following: &[Arc<Para>]) -> String {
        let mut o = String::with_capacity(p.text.len() + 64);
        let known = |c: Option<CommentId>| c.filter(|id| self.book.comments.contains_key(id));
        for (format, text) in runs(p, self.layout.style == DocxStyle::Manuscript) {
            let comment = known(format.comment);
            if comment != self.open {
                close(&mut self.open, self.comments.len(), &mut o);
                if let Some(id) = comment {
                    _ = write!(o, "<w:commentRangeStart w:id=\"{}\"/>", self.comments.len());
                    self.comments.push(id);
                    self.open = comment;
                }
            }
            o.push_str(&text_runs(&run_style(format), text));
        }
        if self.open.is_some() {
            let next = following.iter().find(|p| !p.text.is_empty()).and_then(|p| p.marks.first());
            if next.filter(|m| m.start == 0).and_then(|m| known(m.format.comment)) != self.open {
                close(&mut self.open, self.comments.len(), &mut o);
            }
        }
        o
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

/// Ends the open comment, which is the last one of `count`.
fn close(open: &mut Option<CommentId>, count: usize, o: &mut String) {
    if open.take().is_some() {
        let n = count - 1;
        _ = write!(
            o,
            "<w:commentRangeEnd w:id=\"{n}\"/><w:r><w:rPr><w:rStyle w:val=\"CommentReference\"/></w:rPr>\
             <w:commentReference w:id=\"{n}\"/></w:r>"
        );
    }
}

fn bookmark(heading: usize) -> String {
    format!("_Toc{heading:06}")
}

/// Text in one format, given as run properties.
pub fn text_runs(properties: &str, text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let mut o = String::from("<w:r>");
    if !properties.is_empty() {
        _ = write!(o, "<w:rPr>{properties}</w:rPr>");
    }
    for part in text.split_inclusive(['\t', '\n', '\u{2028}']) {
        let (part, end) = match part.char_indices().next_back() {
            Some((i, '\t')) => (&part[..i], "<w:tab/>"),
            Some((i, '\n' | '\u{2028}')) => (&part[..i], "<w:br/>"),
            _ => (part, ""),
        };
        if !part.is_empty() {
            _ = write!(o, "<w:t xml:space=\"preserve\">{}</w:t>", escape(part));
        }
        o.push_str(end);
    }
    o.push_str("</w:r>");
    o
}

fn run_style(format: Format) -> String {
    let mut o = String::new();
    for (style, tag) in [
        (Style::BOLD, "<w:b/>"),
        (Style::ITALIC, "<w:i/>"),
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
