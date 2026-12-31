//! The look of the document: page, styles, lists. Lengths are twips (1/20 point).

use super::super::{hyphenated, indent, slanted};
use super::{DocxStyle, HEAD, Leaf, W};
use loom_core::{Language, Screen, Script};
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
    /// Left and right.
    side: u32,
    /// Above and below.
    edge: u32,
}

/// The names Word knows for the letters of the West, of the East and those with an order or shapes
/// of their own. The author has them; elsewhere the system takes the next best.
struct Fonts {
    western: &'static str,
    eastern: &'static str,
    complex: &'static str,
}

/// How the lines of a manuscript are set.
struct Lines {
    /// 240 is single spacing.
    height: u32,
    /// Exactly so high, for a page with a fixed number of lines.
    exact: bool,
}

impl Layout {
    fn paper(&self) -> Page {
        let manuscript = self.style == DocxStyle::Manuscript;
        let even = |width, height, margin| Page { width, height, side: margin, edge: margin };
        match (manuscript, self.language) {
            (true, Language::EnglishUs) => even(12240, 15840, 1440),
            (true, _) => match self.standard_line() {
                Some(line) => Page { side: (11906 - line) / 2, edge: 1210, ..even(11906, 16838, 0) },
                None => even(11906, 16838, 1440),
            },
            (false, Language::EnglishUs) => even(7920, 12240, 1080),
            (false, _) => even(8391, 11906, 1080),
        }
    }
    /// Publishers in Germany and Japan count pages of 30 lines with 60 or 40 characters of 12 points.
    /// This is the width of such a line.
    fn standard_line(&self) -> Option<u32> {
        match self.language {
            Language::German => Some(60 * 144),
            Language::Japanese => Some(40 * 240),
            _ => None,
        }
    }
    fn fonts(&self) -> Fonts {
        let manuscript = self.style == DocxStyle::Manuscript;
        let western = match (self.language, manuscript) {
            (Language::German, true) => "Courier New",
            // Georgia lacks letters of Vietnamese, and its small figures look odd among others.
            (Language::Vietnamese, _) | (_, true) => "Times New Roman",
            _ if !slanted(self.language) => "Times New Roman",
            _ => "Georgia",
        };
        let eastern = match (self.language.script(), manuscript) {
            (Script::Japanese, true) => "MS Mincho",
            (Script::Japanese, false) => "Yu Mincho",
            (Script::Chinese, _) => "SimSun",
            (Script::Hangul, _) => "Batang",
            _ => western,
        };
        let complex = if self.language.script() == Script::Devanagari { "Mangal" } else { western };
        Fonts { western, eastern, complex }
    }
    fn lines(&self) -> Lines {
        let manuscript = self.style == DocxStyle::Manuscript;
        let height = match self.language.script() {
            Script::Chinese | Script::Hangul => 360,
            Script::Japanese if !manuscript => 360,
            _ if manuscript => 480,
            _ => 288,
        };
        Lines { height, exact: manuscript && self.standard_line().is_some() }
    }
    /// The languages of Western, Eastern and other letters, as attributes.
    fn languages(&self) -> String {
        let own = self.code();
        let (western, eastern, complex) = match self.language.script() {
            Script::Japanese | Script::Chinese | Script::Hangul => ("en-US", own, "ar-SA"),
            Script::Arabic | Script::Devanagari => ("en-US", "en-US", own),
            _ => (own, own, "ar-SA"),
        };
        format!("w:val=\"{western}\" w:eastAsia=\"{eastern}\" w:bidi=\"{complex}\"")
    }
    /// The indent of a paragraph that has none in its first line. `more` are attributes. An indent in
    /// characters would win over one in lengths.
    pub fn indent(&self, more: &str) -> String {
        let characters = if indent(self.language).is_some() { " w:firstLineChars=\"0\"" } else { "" };
        let first = if more.contains("w:hanging") { "" } else { " w:firstLine=\"0\"" };
        format!("<w:ind{more}{characters}{first}/>")
    }
    /// Between two scenes. Manuscripts in English have a "#".
    pub fn scene_break(&self) -> &'static str {
        let hash = matches!(self.language, Language::EnglishUs | Language::EnglishUk | Language::Turkish);
        if hash && self.style == DocxStyle::Manuscript { "#" } else { "* * *" }
    }
    pub fn text_width(&self) -> u32 {
        let p = self.paper();
        p.width - 2 * p.side
    }
    pub fn text_height(&self) -> u32 {
        let p = self.paper();
        p.height - 2 * p.edge
    }
    /// The page in points.
    pub fn leaf(&self) -> Leaf {
        let Page { width, height, side, edge } = self.paper();
        let points = |twips: u32| twips as f32 / 20.0;
        let Lines { height: line, exact } = self.lines();
        let size = self.size() as f32 / 2.0;
        // "Single" is about 1.15 times the size of the letters.
        let leading = if exact { points(line) } else { line as f32 / 240.0 * size * 1.15 };
        Leaf {
            width: points(width),
            height: points(height),
            inner: points(side),
            outer: points(side),
            first: points(edge) + size,
            leading,
            lines: (points(self.text_height()) / leading) as usize,
        }
    }
    /// Of the running text, in half points.
    fn size(&self) -> u32 {
        if self.style == DocxStyle::Manuscript { 24 } else { 21 }
    }
    pub fn code(&self) -> &'static str {
        self.language.locale()
    }
    /// Heading level of a chapter; a part is always 1.
    pub fn chapter_level(&self) -> u8 {
        1 + u8::from(self.has_parts)
    }

    /// The settings of a section. The first one also has the header or footer, which the
    /// others take over.
    ///
    /// Every section says itself that its footnotes start at 1: Word ignores this in the settings of
    /// the document. LibreOffice (26.8) shows "0" from the second chapter on, until its own setting
    /// for footnotes is changed; what helps there numbers wrongly in Word.
    pub fn page(&self, first: bool) -> String {
        let Page { width, height, side, edge: margin } = self.paper();
        let edge = if self.style == DocxStyle::Manuscript { "header" } else { "footer" };
        let half = margin / 2;
        let reference = format!("<w:{edge}Reference w:type=\"default\" r:id=\"rIdEdge\"/>");
        format!(
            "<w:sectPr>{}<w:footnotePr><w:numRestart w:val=\"eachSect\"/></w:footnotePr>\
             <w:type w:val=\"nextPage\"/><w:pgSz w:w=\"{width}\" w:h=\"{height}\"/>\
             <w:pgMar w:top=\"{margin}\" w:right=\"{side}\" w:bottom=\"{margin}\" w:left=\"{side}\" \
             w:header=\"{half}\" w:footer=\"{half}\" w:gutter=\"0\"/>{}{}</w:sectPr>",
            if first { &reference } else { "" },
            if first && self.title_page { "<w:titlePg/>" } else { "" },
            if self.language.rtl() { "<w:bidi/>" } else { "" },
        )
    }

    pub fn settings(&self, footnotes: bool) -> String {
        let hyphenation = match self.style {
            DocxStyle::Reading if hyphenated(self.language) => {
                "<w:autoHyphenation/><w:consecutiveHyphenLimit w:val=\"2\"/>"
            }
            _ => "",
        };
        let lines = "<w:footnotePr><w:footnote w:id=\"-1\"/><w:footnote w:id=\"0\"/></w:footnotePr>";
        format!(
            "{HEAD}<w:settings {W}>{hyphenation}<w:characterSpacingControl w:val=\"doNotCompress\"/>{}<w:compat>\
             <w:compatSetting w:name=\"compatibilityMode\" w:uri=\"http://schemas.microsoft.com/office/word\" \
             w:val=\"15\"/></w:compat><w:themeFontLang {}/></w:settings>",
            if footnotes { lines } else { "" },
            self.languages(),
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
        let Fonts { western, eastern, complex } = self.fonts();
        let size = self.size();
        let size_of_letter = size * 10;
        // Arabic letters look small beside others of the same size.
        let size_complex = if self.language.rtl() { size + 4 } else { size };
        let mut o = format!(
            "{HEAD}<w:styles {W}><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"{western}\" \
             w:hAnsi=\"{western}\" w:eastAsia=\"{eastern}\" w:cs=\"{complex}\"/><w:sz w:val=\"{size}\"/>\
             <w:szCs w:val=\"{size_complex}\"/><w:lang {}/></w:rPr>\
             </w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/>\
             </w:pPr></w:pPrDefault></w:docDefaults>",
            self.languages()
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
        let flush = &*self.indent("");
        let italic = if slanted(self.language) { "<w:i/><w:iCs/>" } else { "" };
        let size =
            |half_points: u32| format!("<w:sz w:val=\"{half_points}\"/><w:szCs w:val=\"{half_points}\"/>");
        let space =
            |before: u32, after: u32| format!("<w:spacing w:before=\"{before}\" w:after=\"{after}\"/>");
        let single = |before: u32, after: u32| {
            format!(
                "<w:spacing w:before=\"{before}\" w:after=\"{after}\" w:line=\"240\" w:lineRule=\"auto\"/>"
            )
        };

        let Lines { height, exact } = self.lines();
        let by_characters = indent(self.language);
        let own_indent = match by_characters {
            Some(n) => {
                format!("<w:ind w:firstLineChars=\"{}\" w:firstLine=\"{}\"/>", n * 100, n * size_of_letter)
            }
            None => format!("<w:ind w:firstLine=\"{}\"/>", choose(book, 720, 340)),
        };
        add(
            "Normal",
            "Normal",
            "",
            "",
            &format!(
                "<w:widowControl/>{}<w:spacing w:line=\"{height}\" w:lineRule=\"{}\"/>{own_indent}<w:jc w:val=\"{}\"/>",
                if self.language.rtl() { "<w:bidi/>" } else { "" },
                if exact { "exact" } else { "auto" },
                choose(book, "left", "both"),
            ),
            "",
        );
        // After a heading or a break; in Japanese where a paragraph has its own indent.
        let first = if book || by_characters.is_some() {
            add("FirstParagraph", "First Paragraph", "Normal", "Normal", flush, "");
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
                (_, false) => (240, 0, LEFT, "<w:b/><w:bCs/>".into()),
                (l, true) if l == chapter => (1500, 700, CENTER, size(34)),
                (1, true) => (3200, 0, CENTER, size(44)),
                (l, true) if l == chapter + 1 => (400, 160, CENTER, size(25)),
                (_, true) => (320, 120, CENTER, format!("{italic}{}", size(22))),
            };
            let paragraph = format!(
                "<w:keepNext/><w:keepLines/><w:suppressAutoHyphens/>{}{flush}{look}<w:outlineLvl w:val=\"{}\"/>",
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
            format!("<w:keepNext/><w:suppressAutoHyphens/>{}{flush}{CENTER}", space(0, choose(book, 0, 200)));
        add("Title", "Title", "Normal", "Author", &title, &if book { size(56) } else { String::new() });
        let centered = format!("{flush}{CENTER}");
        let subtitle = if book { format!("{italic}{}", size(26)) } else { String::new() };
        add("Subtitle", "Subtitle", "Normal", "Author", &centered, &subtitle);
        let author = format!("{}{flush}{CENTER}", space(choose(book, 0, 600), 0));
        add("Author", "Author", "Normal", "Normal", &author, &if book { size(26) } else { String::new() });

        // Space around a group of quotes or list items, not between them.
        let (around, group) = choose(book, (0, ""), (140, "<w:contextualSpacing/>"));
        let quote = format!(
            "{}{}{group}",
            space(around, around),
            self.indent(&format!(" w:left=\"{0}\" w:right=\"{0}\"", choose(book, 720, 400)))
        );
        add("Quote", "Quote", "Normal", "Normal", &quote, "");
        for (id, name, list) in [("ListBullet", "List Bullet", 1), ("ListNumber", "List Number", 2)] {
            let paragraph = format!(
                "<w:numPr><w:numId w:val=\"{list}\"/></w:numPr>{}{}{group}",
                space(around, around),
                self.indent(" w:left=\"720\" w:hanging=\"360\"")
            );
            add(id, name, "Normal", "", &paragraph, "");
        }
        let scene = format!("{}{flush}{CENTER}", space(choose(book, 0, 240), choose(book, 0, 240)));
        add("SceneBreak", "Scene Break", "Normal", first, &scene, "");
        let figure = format!("{}{flush}{CENTER}", single(240, 120));
        add("Figure", "Figure", "Normal", "Caption", &figure, "");
        let caption = format!("{}{flush}{CENTER}", single(0, 240));
        add("Caption", "caption", "Normal", "Normal", &caption, &if book { size(18) } else { String::new() });
        let dedication = if book { italic } else { "" };
        add("Dedication", "Dedication", "Normal", "", &centered, dedication);
        add("Epigraph", "Epigraph", "Quote", "", "", "");

        if book {
            let copyright = format!("{flush}{LEFT}");
            add("Copyright", "Copyright", "Normal", "", &copyright, &size(17));
            let heading = format!("<w:keepNext/>{}{flush}{CENTER}", space(800, 500));
            add("TOCHeading", "TOC Heading", "Normal", "Normal", &heading, &size(34));
            for level in 1..=chapter {
                let paragraph = format!(
                    "<w:tabs><w:tab w:val=\"right\" w:leader=\"dot\" w:pos=\"{}\"/></w:tabs>{}{}{LEFT}",
                    self.text_width(),
                    space(if self.has_parts && level == 1 { 160 } else { 40 }, 40),
                    self.indent(&format!(" w:left=\"{}\"", u32::from(level - 1) * 340))
                );
                add(&format!("TOC{level}"), &format!("toc {level}"), "Normal", "Normal", &paragraph, "");
            }
            add("Footer", "footer", "Normal", "", &centered, &size(18));
        } else {
            let contact = format!(
                "<w:tabs><w:tab w:val=\"right\" w:pos=\"{}\"/></w:tabs>{}{flush}",
                self.text_width(),
                single(0, 0)
            );
            add("Contact", "Contact", "Normal", "", &contact, "");
            let header = format!("{}{flush}<w:jc w:val=\"right\"/>", single(0, 0));
            add("Header", "header", "Normal", "", &header, "");
        }
        let comment = format!("{}{flush}{LEFT}", single(0, 0));
        add("CommentText", "annotation text", "Normal", "", &comment, &size(20));
        let note = format!("{}{flush}", single(0, 40));
        add("FootnoteText", "footnote text", "Normal", "", &note, &size(choose(book, 20, 17)));
        let cell = format!("<w:suppressAutoHyphens/>{}{flush}{LEFT}", single(0, 0));
        add("TableText", "Table Text", "Normal", "", &cell, &size(choose(book, 22, 18)));
        add("TableHeading", "Table Heading", "TableText", "", "<w:keepNext/>", "<w:b/><w:bCs/>");
        let end =
            format!("<w:spacing w:before=\"0\" w:after=\"0\" w:line=\"20\" w:lineRule=\"exact\"/>{flush}");
        add("TableEnd", "Table End", "Normal", "Normal", &end, "");
        for line in Screen::ALL {
            let (paragraph, run) = self.screen(line);
            add(
                Self::screen_style(line),
                Self::screen_name(line),
                "Normal",
                Self::after(line),
                &paragraph,
                &run,
            );
        }
        o.push_str(
            "<w:style w:type=\"character\" w:styleId=\"CommentReference\"><w:name w:val=\"annotation reference\"/>\
             <w:rPr><w:sz w:val=\"16\"/><w:szCs w:val=\"16\"/></w:rPr></w:style>\
             <w:style w:type=\"character\" w:styleId=\"FootnoteReference\"><w:name w:val=\"footnote reference\"/>\
             <w:rPr><w:vertAlign w:val=\"superscript\"/></w:rPr></w:style></w:styles>",
        );
        o
    }

    /// The name other programs know the lines of a screenplay by.
    fn screen_name(line: Screen) -> &'static str {
        match line {
            Screen::Scene => "Scene Heading",
            Screen::Action => "Action",
            Screen::Character => "Character",
            Screen::Parenthetical => "Parenthetical",
            Screen::Dialogue => "Dialogue",
            Screen::Transition => "Transition",
        }
    }
    pub fn screen_style(line: Screen) -> &'static str {
        match line {
            Screen::Scene => "SceneHeading",
            other => Self::screen_name(other),
        }
    }
    /// What one writes next.
    fn after(line: Screen) -> &'static str {
        Self::screen_style(match line {
            Screen::Scene | Screen::Action | Screen::Dialogue => Screen::Action,
            Screen::Character | Screen::Parenthetical => Screen::Dialogue,
            Screen::Transition => Screen::Scene,
        })
    }
    /// The settings of a line of a screenplay. The measures are the usual ones, from the left edge of a
    /// page with a margin of an inch; a small page has the same proportions.
    fn screen(&self, line: Screen) -> (String, String) {
        const PAGE: u32 = 9360;
        let (start, width, before, keep) = match line {
            Screen::Scene => (720, 8640, 480, true),
            Screen::Action => (720, 8640, 240, false),
            Screen::Character => (3888, 5000, 240, true),
            Screen::Parenthetical => (3024, 3300, 0, true),
            Screen::Dialogue => (2160, 5040, 0, false),
            Screen::Transition => (720, 8640, 240, false),
        };
        let manuscript = self.style == DocxStyle::Manuscript;
        let all = self.text_width();
        let start = if manuscript {
            start
        } else if start == 720 {
            0
        } else {
            start * all / PAGE
        };
        let width = if manuscript { width } else { width * all / PAGE };
        let end = all.saturating_sub(start + width);
        let next = if keep { "<w:keepNext/><w:keepLines/>" } else { "" };
        let side = if line == Screen::Transition { "right" } else { "left" };
        let paragraph = format!(
            "{next}<w:suppressAutoHyphens/><w:spacing w:before=\"{before}\" w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/>\
             {}<w:jc w:val=\"{side}\"/>",
            self.indent(&format!(" w:left=\"{start}\" w:right=\"{end}\""))
        );
        // A page of a screenplay is a minute on the screen if its letters are all equally wide.
        let run = match manuscript && slanted(self.language) {
            true => "<w:rFonts w:ascii=\"Courier New\" w:hAnsi=\"Courier New\" w:cs=\"Courier New\"/>",
            false => "",
        };
        (paragraph, run.into())
    }
}
