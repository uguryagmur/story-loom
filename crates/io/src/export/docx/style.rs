//! The look of the document: page, styles, lists. Lengths are twips (1/20 point).

use super::{DocxStyle, HEAD, W};
use loom_core::Language;
use std::fmt::Write;

pub struct Layout {
    pub style: DocxStyle,
    pub language: Language,
    pub has_parts: bool,
    /// The first page has no header or footer.
    pub title_page: bool,
}

struct Page {
    width: u32,
    height: u32,
    margin: u32,
}

impl Layout {
    fn paper(&self) -> Page {
        match (self.style, self.language) {
            (DocxStyle::Manuscript, Language::EnglishUs) => {
                Page { width: 12240, height: 15840, margin: 1440 }
            }
            (DocxStyle::Manuscript, _) => Page { width: 11906, height: 16838, margin: 1440 },
            (DocxStyle::Reading, Language::EnglishUs) => Page { width: 7920, height: 12240, margin: 1080 },
            (DocxStyle::Reading, _) => Page { width: 8391, height: 11906, margin: 1080 },
        }
    }
    pub fn text_width(&self) -> u32 {
        let p = self.paper();
        p.width - 2 * p.margin
    }
    pub fn text_height(&self) -> u32 {
        let p = self.paper();
        p.height - 2 * p.margin
    }
    pub fn code(&self) -> &'static str {
        match self.language {
            Language::Turkish => "tr-TR",
            Language::EnglishUs => "en-US",
            Language::EnglishUk => "en-GB",
        }
    }
    /// Heading level of a chapter; a part is always 1.
    pub fn chapter_level(&self) -> u8 {
        1 + u8::from(self.has_parts)
    }

    /// The settings of a section. The first one also has the header or footer, which the
    /// others take over.
    pub fn page(&self, first: bool) -> String {
        let Page { width, height, margin } = self.paper();
        let edge = if self.style == DocxStyle::Manuscript { "header" } else { "footer" };
        let reference = format!("<w:{edge}Reference w:type=\"default\" r:id=\"rIdEdge\"/>");
        format!(
            "<w:sectPr>{}<w:type w:val=\"nextPage\"/><w:pgSz w:w=\"{width}\" w:h=\"{height}\"/>\
             <w:pgMar w:top=\"{margin}\" w:right=\"{margin}\" w:bottom=\"{margin}\" w:left=\"{margin}\" \
             w:header=\"{2}\" w:footer=\"{2}\" w:gutter=\"0\"/>{}</w:sectPr>",
            if first { &reference } else { "" },
            if first && self.title_page { "<w:titlePg/>" } else { "" },
            margin / 2
        )
    }

    pub fn settings(&self) -> String {
        let hyphenation = match self.style {
            DocxStyle::Manuscript => "",
            DocxStyle::Reading => "<w:autoHyphenation/><w:consecutiveHyphenLimit w:val=\"2\"/>",
        };
        format!(
            "{HEAD}<w:settings {W}>{hyphenation}<w:characterSpacingControl w:val=\"doNotCompress\"/><w:compat>\
             <w:compatSetting w:name=\"compatibilityMode\" w:uri=\"http://schemas.microsoft.com/office/word\" \
             w:val=\"15\"/></w:compat><w:themeFontLang w:val=\"{}\"/></w:settings>",
            self.code()
        )
    }

    /// List 1 has bullets; lists 2 and up are numbered and each starts at 1.
    pub fn numbering(&self, numbered: usize) -> String {
        let level = |format: &str, text: &str, style: &str| {
            format!(
                "<w:multiLevelType w:val=\"singleLevel\"/><w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/>\
                 <w:numFmt w:val=\"{format}\"/><w:pStyle w:val=\"{style}\"/><w:lvlText w:val=\"{text}\"/>\
                 <w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"720\" w:hanging=\"360\"/></w:pPr></w:lvl>"
            )
        };
        let mut o = format!(
            "{HEAD}<w:numbering {W}><w:abstractNum w:abstractNumId=\"0\">{}</w:abstractNum>\
             <w:abstractNum w:abstractNumId=\"1\">{}</w:abstractNum>\
             <w:num w:numId=\"1\"><w:abstractNumId w:val=\"0\"/></w:num>",
            level("bullet", "•", "ListBullet"),
            level("decimal", "%1.", "ListNumber"),
        );
        for n in 0..numbered.max(1) {
            _ = write!(
                o,
                "<w:num w:numId=\"{}\"><w:abstractNumId w:val=\"1\"/><w:lvlOverride w:ilvl=\"0\">\
                 <w:startOverride w:val=\"1\"/></w:lvlOverride></w:num>",
                n + 2
            );
        }
        o.push_str("</w:numbering>");
        o
    }

    pub fn styles(&self) -> String {
        let book = self.style == DocxStyle::Reading;
        fn choose<T>(book: bool, manuscript: T, reading: T) -> T {
            if book { reading } else { manuscript }
        }
        let (font, size) = choose(book, ("Times New Roman", 24), ("Georgia", 21));
        let mut o = format!(
            "{HEAD}<w:styles {W}><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"{font}\" \
             w:hAnsi=\"{font}\" w:eastAsia=\"{font}\" w:cs=\"{font}\"/><w:sz w:val=\"{size}\"/>\
             <w:szCs w:val=\"{size}\"/><w:lang w:val=\"{0}\" w:eastAsia=\"{0}\" w:bidi=\"ar-SA\"/></w:rPr>\
             </w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/>\
             </w:pPr></w:pPrDefault></w:docDefaults>",
            self.code()
        );
        let mut add = |id: &str, name: &str, based: &str, next: &str, paragraph: &str, run: &str| {
            let default = if id == "Normal" { " w:default=\"1\"" } else { "" };
            _ = write!(
                o,
                "<w:style w:type=\"paragraph\"{default} w:styleId=\"{id}\"><w:name w:val=\"{name}\"/>"
            );
            if !based.is_empty() {
                _ = write!(o, "<w:basedOn w:val=\"{based}\"/>");
            }
            if !next.is_empty() {
                _ = write!(o, "<w:next w:val=\"{next}\"/>");
            }
            o.push_str("<w:qFormat/>");
            if !paragraph.is_empty() {
                _ = write!(o, "<w:pPr>{paragraph}</w:pPr>");
            }
            if !run.is_empty() {
                _ = write!(o, "<w:rPr>{run}</w:rPr>");
            }
            o.push_str("</w:style>");
        };
        const LEFT: &str = "<w:jc w:val=\"left\"/>";
        const CENTER: &str = "<w:jc w:val=\"center\"/>";
        const FLUSH: &str = "<w:ind w:firstLine=\"0\"/>";
        let size =
            |half_points: u32| format!("<w:sz w:val=\"{half_points}\"/><w:szCs w:val=\"{half_points}\"/>");
        let space =
            |before: u32, after: u32| format!("<w:spacing w:before=\"{before}\" w:after=\"{after}\"/>");
        let single = |before: u32, after: u32| {
            format!(
                "<w:spacing w:before=\"{before}\" w:after=\"{after}\" w:line=\"240\" w:lineRule=\"auto\"/>"
            )
        };

        add(
            "Normal",
            "Normal",
            "",
            "",
            choose(
                book,
                "<w:widowControl/><w:spacing w:line=\"480\" w:lineRule=\"auto\"/><w:ind w:firstLine=\"720\"/><w:jc w:val=\"left\"/>",
                "<w:widowControl/><w:spacing w:line=\"288\" w:lineRule=\"auto\"/><w:ind w:firstLine=\"340\"/><w:jc w:val=\"both\"/>",
            ),
            "",
        );
        // After a heading or a break.
        let first = if book {
            add("FirstParagraph", "First Paragraph", "Normal", "Normal", FLUSH, "");
            "FirstParagraph"
        } else {
            "Normal"
        };

        let chapter = self.chapter_level();
        for level in 1..=chapter + 3 {
            let (before, after, look, run) = match (level, book) {
                // About a third down the page.
                (l, false) if l == chapter => (3600, 480, CENTER, String::new()),
                (1, false) => (3600, 0, CENTER, String::new()),
                (_, false) => (240, 0, LEFT, "<w:b/>".into()),
                (l, true) if l == chapter => (1500, 700, CENTER, size(34)),
                (1, true) => (3200, 0, CENTER, size(44)),
                (l, true) if l == chapter + 1 => (400, 160, CENTER, size(25)),
                (_, true) => (320, 120, CENTER, format!("<w:i/>{}", size(22))),
            };
            let paragraph = format!(
                "<w:keepNext/><w:keepLines/><w:suppressAutoHyphens/>{}{FLUSH}{look}<w:outlineLvl w:val=\"{}\"/>",
                space(before, after),
                level - 1
            );
            add(&format!("Heading{level}"), &format!("heading {level}"), "Normal", first, &paragraph, &run);
        }
        // Acknowledgements after a book in parts: looks like a chapter, stands beside the parts.
        if self.has_parts {
            add("EndHeading", "End Matter Heading", "Heading2", first, "<w:outlineLvl w:val=\"0\"/>", "");
        }

        let title =
            format!("<w:keepNext/><w:suppressAutoHyphens/>{}{FLUSH}{CENTER}", space(0, choose(book, 0, 200)));
        add("Title", "Title", "Normal", "Author", &title, &if book { size(56) } else { String::new() });
        let centered = format!("{FLUSH}{CENTER}");
        let subtitle = if book { format!("<w:i/>{}", size(26)) } else { String::new() };
        add("Subtitle", "Subtitle", "Normal", "Author", &centered, &subtitle);
        let author = format!("{}{FLUSH}{CENTER}", space(choose(book, 0, 600), 0));
        add("Author", "Author", "Normal", "Normal", &author, &if book { size(26) } else { String::new() });

        // Space around a group of quotes or list items, not between them.
        let (around, group) = choose(book, (0, ""), (140, "<w:contextualSpacing/>"));
        let quote = format!(
            "{}<w:ind w:left=\"{1}\" w:right=\"{1}\" w:firstLine=\"0\"/>{group}",
            space(around, around),
            choose(book, 720, 400)
        );
        add("Quote", "Quote", "Normal", "Normal", &quote, "");
        for (id, name, list) in [("ListBullet", "List Bullet", 1), ("ListNumber", "List Number", 2)] {
            let paragraph = format!(
                "<w:numPr><w:numId w:val=\"{list}\"/></w:numPr>{}<w:ind w:left=\"720\" w:hanging=\"360\"/>{group}",
                space(around, around)
            );
            add(id, name, "Normal", "", &paragraph, "");
        }
        let scene = format!("{}{FLUSH}{CENTER}", space(choose(book, 0, 240), choose(book, 0, 240)));
        add("SceneBreak", "Scene Break", "Normal", first, &scene, "");
        let figure = format!("{}{FLUSH}{CENTER}", single(240, 120));
        add("Figure", "Figure", "Normal", "Caption", &figure, "");
        let caption = format!("{}{FLUSH}{CENTER}", single(0, 240));
        add("Caption", "caption", "Normal", "Normal", &caption, &if book { size(18) } else { String::new() });
        let dedication = if book { "<w:i/>" } else { "" };
        add("Dedication", "Dedication", "Normal", "", &centered, dedication);
        add("Epigraph", "Epigraph", "Quote", "", "", "");

        if book {
            let copyright = format!("{FLUSH}{LEFT}");
            add("Copyright", "Copyright", "Normal", "", &copyright, &size(17));
            let heading = format!("<w:keepNext/>{}{FLUSH}{CENTER}", space(800, 500));
            add("TOCHeading", "TOC Heading", "Normal", "Normal", &heading, &size(34));
            for level in 1..=chapter {
                let paragraph = format!(
                    "<w:tabs><w:tab w:val=\"right\" w:leader=\"dot\" w:pos=\"{}\"/></w:tabs>{}<w:ind w:left=\"{}\" \
                     w:firstLine=\"0\"/>{LEFT}",
                    self.text_width(),
                    space(if self.has_parts && level == 1 { 160 } else { 40 }, 40),
                    u32::from(level - 1) * 340
                );
                add(&format!("TOC{level}"), &format!("toc {level}"), "Normal", "Normal", &paragraph, "");
            }
            add("Footer", "footer", "Normal", "", &centered, &size(18));
        } else {
            let contact = format!(
                "<w:tabs><w:tab w:val=\"right\" w:pos=\"{}\"/></w:tabs>{}{FLUSH}",
                self.text_width(),
                single(0, 0)
            );
            add("Contact", "Contact", "Normal", "", &contact, "");
            let header = format!("{}{FLUSH}<w:jc w:val=\"right\"/>", single(0, 0));
            add("Header", "header", "Normal", "", &header, "");
        }
        let comment = format!("{}{FLUSH}{LEFT}", single(0, 0));
        add("CommentText", "annotation text", "Normal", "", &comment, &size(20));
        o.push_str(
            "<w:style w:type=\"character\" w:styleId=\"CommentReference\"><w:name w:val=\"annotation reference\"/>\
             <w:rPr><w:sz w:val=\"16\"/><w:szCs w:val=\"16\"/></w:rPr></w:style></w:styles>",
        );
        o
    }
}
