//! The first pages of the finished book, set with her own text in the chosen layout. The
//! measures are those of the exporters; only the ends of the lines may differ a little.

use super::{
    Format,
    formats::{Kind, Look},
    specimen::garamond,
};
use crate::{
    bidi,
    i18n::{count, tr, within},
    mirror,
    theme::{Theme, serif, serif_italic},
};
use eframe::egui::{
    epaint::text::{TextWrapping, VariationCoords},
    text::{LayoutJob, TextFormat},
    *,
};
use loom_core::{Align as Side, Language, Para, ParaKind, Style, lang};
use loom_io::{
    Edition, Section, SectionKind,
    export::{PdfOptions, PdfTheme},
};
use std::{ops::Range, sync::Arc};

/// More than anybody looks through here.
const PAGES: usize = 24;
/// Longer paragraphs are cut: they fill all pages alone.
const LONGEST: usize = 40_000;

/// Rows of a set text; `at` is where its first row would begin, from the corner of the text.
pub struct Piece {
    pub text: Arc<Galley>,
    pub at: Pos2,
    pub rows: Range<usize>,
}

#[derive(Default)]
pub struct Page {
    pub pieces: Vec<Piece>,
    /// Rules, from left to right.
    pub rules: Vec<(f32, f32, f32)>,
}

/// The pages, set for one size on the screen.
#[derive(Default)]
pub struct Sheets {
    pub pages: Vec<Page>,
    pub size: Vec2,
    pub inner: f32,
    pub outer: f32,
    /// The page on which the story begins.
    pub story: usize,
    pub print: bool,
    /// The book goes on to the left, so its first page is the left one.
    pub rtl: bool,
}

struct Setter<'a> {
    ui: &'a Ui,
    look: Look,
    /// Pixels per point of the page.
    scale: f32,
    language: Language,
    ink: Color32,
    pages: Vec<Page>,
    /// The next free line.
    line: usize,
}

impl Sheets {
    pub fn new(
        ui: &Ui,
        t: &Theme,
        edition: &Edition,
        format: Format,
        pdf: &PdfOptions,
        width: f32,
    ) -> Option<Self> {
        let look = Look::of(format, pdf, edition.language)?;
        let scale = width / look.page.x;
        let mut s =
            Setter { ui, look, scale, language: edition.language, ink: t.ink, pages: vec![], line: 0 };
        let mut story = None;
        if format == Format::Manuscript {
            s.front_page(edition);
        }
        for section in &edition.sections {
            if s.pages.len() >= PAGES {
                break;
            }
            match section.kind {
                SectionKind::Title | SectionKind::Copyright if format == Format::Manuscript => {}
                SectionKind::Title => s.title_page(edition),
                // Its page numbers are only known when the whole book is set.
                SectionKind::Contents => {}
                _ => {
                    let from = s.section(section);
                    if matches!(section.kind, SectionKind::Part | SectionKind::Chapter) {
                        story.get_or_insert(from);
                        s.edges(edition, section, from, story.unwrap_or(from));
                    }
                }
            }
        }
        s.pages.truncate(PAGES);
        Some(Self {
            size: s.look.page * scale,
            inner: s.look.inner * scale,
            outer: s.look.outer * scale,
            story: story.unwrap_or(0).min(s.pages.len().saturating_sub(1)),
            print: s.look.print.is_some(),
            rtl: edition.language.rtl(),
            pages: s.pages,
        })
    }

    /// The pages of an opened book in the order of reading: the story begins on the second one.
    pub fn spread(&self, number: usize) -> [Option<usize>; 2] {
        let right = if self.print { 2 * number } else { 2 * number + 1 };
        [right.checked_sub(1), Some(right)].map(|p| p.filter(|p| *p < self.pages.len()))
    }
    pub fn spreads(&self) -> usize {
        self.pages.len() / 2 + if self.print { 1 } else { self.pages.len() % 2 }
    }
    pub fn spread_of(&self, page: usize) -> usize {
        if self.print { page.div_ceil(2) } else { page / 2 }
    }
}
/// The base line of the first row, from the top of the text.
fn base(text: &Galley) -> f32 {
    text.rows.first().map_or(0.0, |r| r.pos.y + r.row.glyphs.first().map_or(0.0, |g| g.pos.y))
}

impl Setter<'_> {
    fn format(&self, kind: Kind, style: Style, leading: f32) -> TextFormat {
        let italic = kind.italic != style.has(Style::ITALIC);
        let family = match (kind.garamond, italic) {
            (true, _) => garamond(self.ui, italic),
            (false, true) => serif_italic(),
            (false, false) => serif(),
        };
        let size = kind.size * self.scale;
        let weight = if style.has(Style::BOLD) { 700.0 } else { kind.weight };
        let line = |on: bool| if on { Stroke::new(0.6, self.ink) } else { Stroke::NONE };
        TextFormat {
            font_id: FontId::new(size, family),
            color: self.ink,
            extra_letter_spacing: kind.caps.unwrap_or(0.0) * size,
            line_height: Some(leading * self.scale),
            coords: VariationCoords::new([(b"wght", weight)]),
            underline: line(style.has(Style::UNDERLINE)),
            strikethrough: line(style.has(Style::STRIKE)),
            ..TextFormat::default()
        }
    }
    fn set(&self, mut job: LayoutJob, width: f32, justify: bool) -> Arc<Galley> {
        job.wrap = TextWrapping { max_width: width * self.scale, ..TextWrapping::default() };
        job.justify = justify;
        mirror::on_page(self.ui.fonts_mut(|f| f.layout_job(job)), self.language.rtl())
    }
    /// A short text of one kind.
    fn plain(&self, text: &str, kind: Kind) -> Arc<Galley> {
        let text = if kind.caps.is_some() { lang::upper(self.language, text) } else { text.into() };
        let job = LayoutJob::single_section(text, self.format(kind, Style::default(), kind.size * 1.25));
        self.set(job, self.look.measure(), false)
    }

    fn page(&mut self) -> &mut Page {
        if self.pages.is_empty() {
            self.pages.push(Page::default());
        }
        self.pages.last_mut().expect("there is at least one page")
    }
    fn turn(&mut self) {
        self.pages.push(Page::default());
        self.line = 0;
    }
    /// A new section: on the next page, or in print on the next one on the right.
    fn open(&mut self, right: bool) -> usize {
        if right && self.look.print.is_some() && self.pages.len() % 2 == 1 {
            self.pages.push(Page::default());
        }
        self.turn();
        self.pages.len() - 1
    }
    fn y(&self, line: usize) -> f32 {
        (self.look.first + line as f32 * self.look.leading) * self.scale
    }

    /// Places rows that stand together, with the base line of the first one on `line`.
    fn place(&mut self, text: Arc<Galley>, line: usize, align: Side) {
        let width = self.look.measure() * self.scale;
        let top = self.y(line) - base(&text);
        let count = text.rows.len();
        for row in 0..count {
            let row_at = &text.rows[row];
            let x = Self::aligned(align, width, row_at.row.size.x) - row_at.pos.x;
            let piece = Piece { text: text.clone(), at: pos2(x, top), rows: row..row + 1 };
            self.page().pieces.push(piece);
        }
    }
    /// Where something so wide begins in a column of `room` pixels.
    fn aligned(align: Side, room: f32, wide: f32) -> f32 {
        match align {
            Side::Center => (room - wide) / 2.0,
            Side::Right => room - wide,
            _ => 0.0,
        }
    }
    fn align(&self) -> Side {
        if self.look.centred { Side::Center } else { self.start() }
    }
    /// Where lines begin.
    fn start(&self) -> Side {
        if self.language.rtl() { Side::Right } else { Side::Left }
    }
    fn end(&self) -> Side {
        if self.language.rtl() { Side::Left } else { Side::Right }
    }
    /// A heading at the next free line. It takes as many lines as it needs.
    fn heading(&mut self, text: &str, kind: Kind, align: Side) {
        if text.trim().is_empty() {
            return;
        }
        let set = self.plain(text.trim(), kind);
        let high = (set.size().y / self.scale / self.look.leading).ceil() as usize;
        self.place(set, self.line, align);
        self.line += high.max(1);
    }

    fn title_page(&mut self, edition: &Edition) {
        let info = &edition.info;
        self.open(true);
        let (align, body) = (self.align(), self.look.body);
        let big = if self.look.joined { body.scaled(2.1) } else { self.look.title.scaled(1.35) };
        self.line = self.look.lines / 4;
        self.heading(&info.series, body.italic().scaled(1.1), align);
        self.line += 1;
        self.heading(&info.title, big, align);
        self.heading(&info.subtitle, body.italic().scaled(1.3), align);
        self.line += 2;
        let author = if self.look.print.is_some() { body.caps(0.12).scaled(1.2) } else { body.scaled(1.2) };
        self.heading(&info.author, author, align);
        self.line = self.line.max(self.look.lines.saturating_sub(1));
        self.heading(&info.publisher, body, align);
    }

    /// What editors look for: whom to write to, how long it is, and the title.
    fn front_page(&mut self, edition: &Edition) {
        let info = &edition.info;
        let (author, body) = (info.author.trim(), self.look.body);
        self.open(false);
        let story = edition.sections.iter().filter(|s| s.kind == SectionKind::Chapter);
        let words: usize = story.flat_map(|s| &s.paras).map(|p| p.word_count()).sum();
        let step = match words {
            0..1_000 => 10,
            1_000..10_000 => 100,
            _ => 1_000,
        };
        // Like the file, in the language of the book.
        let words = (words + step / 2) / step * step;
        let words = within(self.language, || {
            count!(words, "About {n} word", "About {n} words##on the first page of a manuscript")
        });
        let set = self.plain(&words, body);
        self.place(set, 0, self.end());
        let contact = Some(info.contact.trim()).filter(|c| !c.is_empty()).unwrap_or(author);
        let set = self.plain(contact, body);
        self.place(set, 0, self.start());
        self.line = self.look.lines / 2 - 1;
        self.heading(&info.title, body.scaled(1.2), Side::Center);
        self.heading(&info.subtitle, body, Side::Center);
        if !author.is_empty() {
            let by = within(self.language, || tr!("by {author}##below the title of a book", author = author));
            self.heading(&by, body, Side::Center);
        }
    }

    /// Returns its first page.
    fn section(&mut self, section: &Section) -> usize {
        use SectionKind::*;
        let from = self.open(!matches!(section.kind, Copyright));
        let mut kind = self.look.body;
        match section.kind {
            Copyright => {
                kind = kind.scaled(0.85);
                self.line = self.look.lines / 2;
            }
            Dedication | Epigraph => {
                kind = kind.scaled(1.05).italic();
                self.line = self.look.lines / 4;
            }
            _ => self.head(section),
        }
        let story = matches!(section.kind, Part | Chapter | Acknowledgements | AboutAuthor);
        self.paras(&section.paras, kind, story);
        from
    }

    fn head(&mut self, section: &Section) {
        let part = section.kind == SectionKind::Part;
        self.line = self.look.above + if part { self.look.lines / 8 } else { 0 };
        let align = self.align();
        if self.look.joined {
            self.heading(&section.heading(), self.look.title, align);
        } else {
            let both = !section.title.is_empty() && !section.number.is_empty();
            if both {
                self.heading(&section.number, self.look.number, align);
            }
            if self.look.print == Some(PdfTheme::Modern) && !section.heading().is_empty() {
                let y = self.y(self.line) - 0.35 * self.look.leading * self.scale;
                let width = self.look.measure() * self.scale;
                self.page().rules.push((0.0, width, y));
                self.line += 1;
            }
            self.line += usize::from(self.look.title.size > 1.5 * self.look.body.size);
            let main = if section.title.is_empty() { &section.number } else { &section.title };
            self.heading(main, self.look.title, align);
        }
        self.line = (self.line + 1).max(self.look.text_at).min(self.look.lines.saturating_sub(2));
    }

    fn paras(&mut self, paras: &[Arc<Para>], kind: Kind, story: bool) {
        let mut fresh = true;
        for (i, para) in paras.iter().enumerate() {
            if self.pages.len() > PAGES {
                return;
            }
            match para.kind {
                ParaKind::SceneBreak => {
                    self.ornament();
                    fresh = true;
                    continue;
                }
                ParaKind::Heading(_) => {
                    self.line += 1;
                    self.need(3);
                    self.heading(&para.text, self.look.body.scaled(1.2).italic(), self.align());
                    fresh = true;
                    continue;
                }
                ParaKind::Image(_) => {
                    // The place of a picture; the words are what this is about.
                    self.need(6);
                    let width = self.look.measure() * self.scale;
                    let ends = [self.line, self.line + 5].map(|line| (0.0, width, self.y(line)));
                    self.page().rules.extend(ends);
                    self.line += 6;
                }
                _ => {}
            }
            let cap = i == 0 && story && self.look.print == Some(PdfTheme::Romantic);
            if !(cap && self.drop_cap(para, kind)) {
                let start = para.align == Side::Auto || para.align == self.start();
                if fresh || !story || !start || para.kind != ParaKind::Body {
                    self.flow(para, kind, 0.0, usize::MAX, 0);
                } else {
                    self.beside(para, kind, self.look.indent, 1, 0);
                }
            }
            fresh = false;
        }
    }
    /// Turns the page if fewer lines are left.
    fn need(&mut self, lines: usize) {
        if self.line + lines > self.look.lines {
            self.turn();
        }
    }
    fn ornament(&mut self) {
        self.need(4);
        let line = self.line + 1;
        if self.look.ornament.is_empty() {
            let (middle, half) = (self.look.measure() / 2.0, 1.5 * self.look.body.size);
            let y = self.y(line) - 0.25 * self.look.body.size * self.scale;
            let ends = [(middle - half) * self.scale, (middle + half) * self.scale];
            self.page().rules.push((ends[0], ends[1], y));
        } else {
            let sign = self.plain(self.look.ornament, self.look.body.scaled(1.1));
            self.place(sign, line, Side::Center);
        }
        self.line += 3;
    }

    /// Running text from the byte `from` on, over as many pages as it needs, at most `most`
    /// rows. Returns the text and how many of its rows were used.
    fn flow(&mut self, para: &Para, kind: Kind, left: f32, most: usize, from: usize) -> (Arc<Galley>, usize) {
        let align = if para.align == Side::Auto { self.start() } else { para.align };
        let quote = para.kind == ParaKind::Quote;
        let left = left
            + if quote || matches!(para.kind, ParaKind::Bullet | ParaKind::Numbered) { 18.0 } else { 0.0 };
        let mut end = (from + LONGEST).min(para.text.len());
        while !para.text.is_char_boundary(end) {
            end -= 1;
        }
        let mut job = LayoutJob::default();
        let mut at = from;
        let format = |style| self.format(kind, style, self.look.leading);
        let add = |job: &mut LayoutJob, range: Range<usize>, style| {
            if let Some(text) = para.text.get(range).filter(|s| !s.is_empty()) {
                job.append(text, 0.0, format(style));
            }
        };
        for mark in &para.marks {
            let (start, stop) = (mark.start.clamp(at, end.max(at)), mark.end.min(end));
            add(&mut job, at..start, Style::default());
            if start < stop {
                add(&mut job, start..stop, mark.format.style);
                at = stop;
            } else {
                at = start;
            }
        }
        add(&mut job, at..end, Style::default());
        let width = self.look.measure() - left - if quote { 18.0 } else { 0.0 };
        let set = self.set(job, width, self.look.justified && para.align == Side::Auto);
        let count = set.rows.len().min(most);
        let row_high = self.look.leading * self.scale;
        let before = if !self.language.rtl() {
            left
        } else if quote {
            18.0
        } else {
            0.0
        };
        let inset = before * self.scale + Self::aligned(align, width * self.scale, set.size().x);
        let mut row = 0;
        while row < count && self.pages.len() <= PAGES {
            if self.line >= self.look.lines {
                self.turn();
            }
            let take = (self.look.lines - self.line).min(count - row);
            let top = self.y(self.line) - base(&set) - row as f32 * row_high;
            let at = pos2(inset, top);
            self.page().pieces.push(Piece { text: set.clone(), at, rows: row..row + take });
            row += take;
            self.line += take;
        }
        (set, count)
    }

    /// Running text whose first `rows` begin further to the right: beside a large letter, or
    /// with an indent, which justified text cannot have by itself.
    fn beside(&mut self, para: &Para, kind: Kind, left: f32, rows: usize, start: usize) {
        let (first, rows) = self.flow(para, kind, left, rows, start);
        let used = mirror::chars_in(&first, rows);
        let from = para.text[start..].char_indices().nth(used).map_or(para.text.len(), |c| start + c.0);
        if from < para.text.len() {
            self.flow(para, kind, 0.0, usize::MAX, from);
        }
    }

    /// The first letter over two lines, with the text beside it. `false` if there is no letter.
    fn drop_cap(&mut self, para: &Para, kind: Kind) -> bool {
        let Some(first) = para.text.chars().next().filter(|c| c.is_alphabetic()) else { return false };
        // An Arabic letter is joined to the next one.
        if self.language.rtl() || bidi::is_arabic(first) {
            return false;
        }
        if para.kind != ParaKind::Body || para.text.chars().count() < 120 {
            return false;
        }
        self.need(3);
        let cap = self.plain(&first.to_string(), Kind { size: self.look.leading * 2.1, ..kind });
        let wide = cap.size().x / self.scale + 2.5;
        let line = self.line;
        self.place(cap, line + 1, Side::Left);
        self.beside(para, kind, wide, 2, first.len_utf8());
        true
    }

    /// Page numbers and running heads of a section that begins on the page `from`.
    fn edges(&mut self, edition: &Edition, section: &Section, from: usize, story: usize) {
        let info = &edition.info;
        for index in from..self.pages.len() {
            let right = index % 2 == 0;
            let number = (index + 1 - story).to_string();
            let side = match (self.look.centred, right) {
                (true, _) => Side::Center,
                (false, true) => self.end(),
                (false, false) => self.start(),
            };
            let Look { body, first, leading, lines, print, .. } = self.look;
            match print {
                Some(theme) if section.kind != SectionKind::Part => {
                    self.edge(index, &number, body.scaled(0.92), first + (lines + 1) as f32 * leading, side);
                    if index > from {
                        let head = Some(info.author.trim()).filter(|a| !a.is_empty() && !right);
                        let kind = match theme {
                            PdfTheme::Romantic => body.scaled(0.92).italic(),
                            _ => body.scaled(0.85).caps(0.09),
                        };
                        self.edge(
                            index,
                            head.unwrap_or(info.title.trim()),
                            kind,
                            first - 2.0 * leading,
                            side,
                        );
                    }
                }
                None if self.look.ornament == "#" => {
                    let name = info.author.split_whitespace().last().unwrap_or("");
                    let head = [name, &lang::upper(self.language, info.title.trim()), &number];
                    let head: Vec<_> = head.into_iter().filter(|s| !s.is_empty()).collect();
                    self.edge(index, &head.join(" / "), body, 44.0, self.end());
                }
                _ => {}
            }
        }
    }
    /// One line outside of the text, with its base line at `y`.
    fn edge(&mut self, page: usize, text: &str, kind: Kind, y: f32, align: Side) {
        let set = self.plain(text, kind);
        let x = Self::aligned(align, self.look.measure() * self.scale, set.size().x);
        let (rows, at) = (0..set.rows.len().min(1), pos2(x, y * self.scale - base(&set)));
        self.pages[page].pieces.push(Piece { text: set, at, rows });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        sample,
        theme::{ThemeKind, install_fonts},
    };
    use loom_core::Book;

    /// The pages of a format, as she would see them.
    fn pages(book: &Book, format: Format, pdf: PdfOptions) -> Sheets {
        let ctx = Context::default();
        install_fonts(&ctx);
        let edition = Edition::of(book, book.first());
        let mut out = None;
        for _ in 0..3 {
            let made = |ui: &mut Ui| {
                out = Sheets::new(ui, &Theme::of(ThemeKind::Light), &edition, format, &pdf, 250.0);
            };
            ctx.run_ui(RawInput::default(), made).textures_delta.clear();
        }
        out.unwrap()
    }
    fn words(page: &Page) -> String {
        let rows = page.pieces.iter().flat_map(|p| &p.text.rows[p.rows.clone()]);
        rows.map(|r| r.text() + " ").collect()
    }

    #[test]
    fn the_story_begins_on_a_right_page_and_no_word_is_lost() {
        let mut b = sample::book();
        let first = b.scenes()[0];
        let long: String = (0..2000).map(|i| format!("w{i} ")).collect();
        b.node_mut(first).text = long.trim().into();
        for theme in [PdfTheme::Classic, PdfTheme::Modern, PdfTheme::Romantic] {
            let sheets = pages(&b, Format::Pdf, PdfOptions { theme, ..PdfOptions::default() });
            assert_eq!(sheets.story % 2, 0, "{theme:?}");
            assert_eq!(sheets.spread(sheets.spread_of(sheets.story))[1], Some(sheets.story));
            let text: String = sheets.pages.iter().map(words).collect();
            let missing: Vec<_> =
                (1..2000).filter(|i| !text.split_whitespace().any(|w| w == format!("w{i}"))).collect();
            assert!(missing.is_empty(), "{theme:?}: {missing:?}");
        }
    }

    #[test]
    fn an_arabic_book_stands_at_the_right() {
        let mut b = sample::book();
        b.language = loom_core::Language::Arabic;
        for id in b.scenes() {
            b.node_mut(id).text =
                "كان البحر هادئا في الميناء ولم يكن هناك أحد سوى Ela. ".repeat(12).as_str().into();
        }
        for format in [Format::Manuscript, Format::Reading, Format::Epub, Format::Pdf] {
            let sheets = pages(&b, format, PdfOptions::default());
            let measure = sheets.size.x - sheets.inner - sheets.outer;
            let mut full = 0;
            for piece in sheets.pages.iter().flat_map(|p| &p.pieces) {
                for row in &piece.text.rows[piece.rows.clone()] {
                    let ink = row.row.visuals.mesh.calc_bounds();
                    if !ink.is_positive() {
                        continue;
                    }
                    let (left, right) = (ink.left(), ink.right());
                    let at = piece.at.x + row.pos.x;
                    assert!(
                        at + left > -2.0 && at + right < measure + 4.0,
                        "{format:?} {at} {ink} {measure}"
                    );
                    full += usize::from((at + right - measure).abs() < 4.0);
                }
            }
            assert!(full > 20, "{format:?} {full}");
        }
    }

    #[test]
    fn text_stays_on_the_page() {
        for format in [Format::Manuscript, Format::Reading, Format::Epub, Format::Pdf] {
            let sheets = pages(&sample::book(), format, PdfOptions::default());
            assert!(sheets.pages.len() > 2);
            let measure = sheets.size.x - sheets.inner - sheets.outer;
            for page in &sheets.pages {
                for piece in &page.pieces {
                    for row in &piece.text.rows[piece.rows.clone()] {
                        let (x, y) = (piece.at.x + row.row.size.x, piece.at.y + row.pos.y);
                        assert!(piece.at.x > -1.0 && x < measure + 2.0, "{format:?} {x} {measure}");
                        assert!(y > 0.0 && y + row.row.size.y < sheets.size.y, "{format:?} {y}");
                    }
                }
            }
        }
    }
}
