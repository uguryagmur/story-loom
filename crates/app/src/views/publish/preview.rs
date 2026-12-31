//! The first pages of the finished book, set with her own text in the chosen layout. The
//! measures are those of the exporters; only the ends of the lines may differ a little.

use super::{
    Format,
    formats::{Kind, Look},
    specimen::garamond,
};
use crate::{
    bidi::{has_rtl, is_rtl, wrapped},
    theme::{Theme, serif, serif_italic},
};
use eframe::egui::{
    epaint::text::{TextWrapping, VariationCoords},
    text::{LayoutJob, TextFormat},
    *,
};
use loom_core::{Align as Side, Language, NOTE, Para, ParaKind, Script, Style, lang};
use loom_io::{
    Edition, Section, SectionKind,
    export::{
        PdfOptions, PdfTheme,
        measures::{self, FrontPage, Leaf},
    },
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
    /// The book is read from right to left, and so is an opened one.
    pub mirrored: bool,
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
        let look = Look::of(format, pdf, edition)?;
        let scale = width / look.leaf.width;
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
            size: vec2(s.look.leaf.width, s.look.leaf.height) * scale,
            inner: s.look.leaf.inner * scale,
            outer: s.look.leaf.outer * scale,
            story: story.unwrap_or(0).min(s.pages.len().saturating_sub(1)),
            print: s.look.print.is_some(),
            mirrored: s.language.rtl(),
            pages: s.pages,
        })
    }

    /// The pages of an opened book, from left to right. The first one is on the right, or on the
    /// left if the book is `mirrored`.
    pub fn spread(&self, number: usize) -> [Option<usize>; 2] {
        let later = if self.print { 2 * number } else { 2 * number + 1 };
        let pages = [later.checked_sub(1), Some(later)].map(|p| p.filter(|p| *p < self.pages.len()));
        if self.mirrored { [pages[1], pages[0]] } else { pages }
    }
    pub fn spreads(&self) -> usize {
        self.pages.len() / 2 + if self.print { 1 } else { self.pages.len() % 2 }
    }
    pub fn spread_of(&self, page: usize) -> usize {
        if self.print { page.div_ceil(2) } else { page / 2 }
    }
}
/// The number of a footnote, "¹²".
fn raised(number: usize) -> String {
    const DIGITS: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    number.to_string().bytes().map(|d| DIGITS[usize::from(d - b'0')]).collect()
}
/// The base line of the first row, from the top of the text.
fn base(text: &Galley) -> f32 {
    text.rows.first().map_or(0.0, |r| r.pos.y + r.row.glyphs.first().map_or(0.0, |g| g.pos.y))
}

impl Setter<'_> {
    fn format(&self, kind: Kind, style: Style, leading: f32) -> TextFormat {
        let italic = kind.italic != style.has(Style::ITALIC);
        let family = match (kind.garamond, italic) {
            // The typeface of the print has no letters of these scripts.
            _ if !self.western() => serif(),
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
            // Arabic letters hold together.
            extra_letter_spacing: if self.language.rtl() { 0.0 } else { kind.caps.unwrap_or(0.0) * size },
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
        self.ui.fonts_mut(|f| f.layout_job(job))
    }
    /// A short text of one kind.
    fn plain(&self, text: &str, kind: Kind) -> Arc<Galley> {
        let text = if kind.caps.is_some() { lang::upper(self.language, text) } else { text.into() };
        let format = self.format(kind, Style::default(), kind.size * 1.25);
        let text = wrapped(self.ui.ctx(), &text, &format, self.look.measure() * self.scale).into_owned();
        let job = LayoutJob::single_section(text, format);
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
        (self.look.leaf.first + line as f32 * self.look.leaf.leading) * self.scale
    }

    /// Places rows that stand together, with the base line of the first one on `line`.
    fn place(&mut self, text: Arc<Galley>, line: usize, align: Side) {
        let width = self.look.measure() * self.scale;
        let top = self.y(line) - base(&text);
        let count = text.rows.len();
        for row in 0..count {
            let x = Self::aligned(align, width, text.rows[row].row.size.x);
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
        if self.look.centred { Side::Center } else { self.mirrored(Side::Left) }
    }
    /// The side of a page in a book that is read from right to left.
    fn mirrored(&self, side: Side) -> Side {
        match side {
            Side::Left if self.language.rtl() => Side::Right,
            Side::Right if self.language.rtl() => Side::Left,
            side => side,
        }
    }
    fn western(&self) -> bool {
        matches!(self.language.script(), Script::Latin | Script::Cyrillic | Script::Greek)
    }
    /// A heading at the next free line. It takes as many lines as it needs.
    fn heading(&mut self, text: &str, kind: Kind, align: Side) {
        if text.trim().is_empty() {
            return;
        }
        let set = self.plain(text.trim(), kind);
        let high = (set.size().y / self.scale / self.look.leaf.leading).ceil() as usize;
        self.place(set, self.line, align);
        self.line += high.max(1);
    }

    /// One group of lines on the title page of a printed book: `above` free lines, then the text,
    /// whose first line is `high` lines high.
    fn group(&mut self, text: &str, kind: Kind, above: usize, high: usize) {
        if !text.trim().is_empty() {
            self.line += above + high - 1;
            self.heading(text, kind, self.align());
        }
    }

    fn title_page(&mut self, edition: &Edition) {
        let info = &edition.info;
        let (align, body, title) = (self.align(), self.look.body, self.look.title);
        let slanted = if self.western() { body.italic() } else { body };
        if self.look.print.is_some() {
            // A page with the title alone comes first.
            if !info.title.trim().is_empty() {
                self.open(true);
                self.line = self.look.above;
                self.group(&info.title, title.scaled(0.72), 0, 2);
            }
            self.open(true);
            self.line = self.look.above;
            self.group(&info.series, slanted.scaled(1.1), 0, 1);
            self.group(&info.title, title.scaled(1.35), 0, 3);
            self.group(&info.subtitle, slanted.scaled(1.3), 0, 2);
            self.group(&info.author, body.caps(0.12).scaled(1.2), 3, 2);
        } else {
            self.open(true);
            let big = if self.look.joined { body.scaled(2.1) } else { title.scaled(1.35) };
            self.line = self.look.leaf.lines / 4;
            self.heading(&info.series, slanted.scaled(1.1), align);
            self.line += 1;
            self.heading(&info.title, big, align);
            self.heading(&info.subtitle, slanted.scaled(1.3), align);
            self.line += 2;
            self.heading(&info.author, body.scaled(1.2), align);
        }
        self.line = self.line.max(self.look.leaf.lines.saturating_sub(1));
        self.heading(&info.publisher, body, align);
    }

    /// What editors look for: whom to write to, how long it is, and the title.
    fn front_page(&mut self, edition: &Edition) {
        let FrontPage { contact, length, title, author } = measures::front_page(edition);
        let body = self.look.body;
        self.open(false);
        for (text, side) in [(length, Side::Right), (contact, Side::Left)] {
            let set = self.plain(&text, body);
            let side = self.mirrored(side);
            self.place(set, 0, side);
        }
        self.line = self.look.leaf.lines / 2 - 1;
        self.heading(&title, body.scaled(1.2), Side::Center);
        self.heading(&edition.info.subtitle, body, Side::Center);
        self.heading(&author, body, Side::Center);
    }

    /// Returns its first page.
    fn section(&mut self, section: &Section) -> usize {
        use SectionKind::*;
        let from = self.open(!matches!(section.kind, Copyright));
        let mut kind = self.look.body;
        match section.kind {
            Copyright => {
                kind = kind.scaled(0.8);
                self.line = if self.look.print.is_some() { 0 } else { self.look.leaf.lines / 2 };
            }
            Dedication | Epigraph => {
                kind = kind.scaled(1.05);
                kind.italic = self.western();
                self.line = self.look.leaf.lines / 4;
            }
            _ => self.head(section),
        }
        let story = matches!(section.kind, Part | Chapter | Acknowledgements | AboutAuthor);
        self.paras(&section.paras, kind, story);
        if section.kind == Copyright && self.look.print.is_some() && self.pages.len() == from + 1 {
            // It stands at the bottom of the page.
            let left = self.look.leaf.lines.saturating_sub(self.line) as f32;
            let down = left * self.look.leaf.leading * self.scale;
            self.pages[from].pieces.iter_mut().for_each(|p| p.at.y += down);
        }
        from
    }

    fn head(&mut self, section: &Section) {
        let part = section.kind == SectionKind::Part;
        let sink = if part && self.look.print.is_some() { self.look.leaf.lines / 8 } else { 0 };
        self.line = self.look.above + sink;
        let align = self.align();
        if self.look.joined {
            self.heading(&section.heading(), self.look.title, align);
        } else {
            let both = !section.title.is_empty() && !section.number.is_empty();
            if both {
                self.heading(&section.number, self.look.number, align);
            }
            if self.look.print == Some(PdfTheme::Modern) && !section.heading().is_empty() {
                let y = self.y(self.line) - 0.35 * self.look.leaf.leading * self.scale;
                let width = self.look.measure() * self.scale;
                self.page().rules.push((0.0, width, y));
                self.line += 1;
            }
            self.line += usize::from(self.look.title.size > 1.5 * self.look.body.size);
            let main = if section.title.is_empty() { &section.number } else { &section.title };
            self.heading(main, self.look.title, align);
        }
        self.line = (self.line + 1).max(self.look.text_at + sink).min(self.look.leaf.lines.saturating_sub(2));
    }

    fn paras(&mut self, paras: &[Arc<Para>], kind: Kind, story: bool) {
        let mut fresh = true;
        let mut notes = 0;
        for (i, para) in paras.iter().enumerate() {
            let para = &self.shown(para, story, &mut notes);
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
                    let mut kind = self.look.body.scaled(1.2);
                    kind.italic = self.western();
                    self.heading(&para.text, kind, self.align());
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
                let start = matches!(para.align, Side::Auto | Side::Left);
                let indent = match para.kind {
                    ParaKind::Body if story && start => self.look.first_line(self.language, para, !fresh),
                    _ => 0.0,
                };
                if indent == 0.0 {
                    self.flow(para, kind, 0.0, usize::MAX, 0);
                } else {
                    self.beside(para, kind, indent, 1, 0);
                }
            }
            fresh = false;
        }
    }
    /// The paragraph as it stands on the page: the signs of the footnotes are numbers, and a
    /// dedication stands like a heading.
    fn shown(&self, para: &Para, story: bool, notes: &mut usize) -> Para {
        let mut out = para.like();
        for (range, format) in para.segments() {
            for (i, part) in para.text[range].split(NOTE).enumerate() {
                if i > 0 {
                    *notes += 1;
                    out.push(&raised(*notes), format);
                }
                out.push(part, format);
            }
        }
        if out.align == Side::Auto && !story {
            out.align = self.align();
        }
        out
    }
    /// Turns the page if fewer lines are left.
    fn need(&mut self, lines: usize) {
        if self.line + lines > self.look.leaf.lines {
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
            let sign = self.plain(self.look.ornament, self.look.body.scaled(1.2));
            self.place(sign, line, Side::Center);
        }
        self.line += 3;
    }

    /// Running text from the byte `from` on, over as many pages as it needs, at most `most`
    /// rows. Returns the text and how many of its rows were used.
    fn flow(&mut self, para: &Para, kind: Kind, left: f32, most: usize, from: usize) -> (Arc<Galley>, usize) {
        let rtl = is_rtl(&para.text, self.language.rtl());
        let align = if rtl && para.align == Side::Auto { Side::Right } else { para.align };
        let quote = para.kind == ParaKind::Quote;
        let side = 1.8 * self.look.body.size;
        // On the side where the lines begin.
        let left = left
            + if quote || matches!(para.kind, ParaKind::Bullet | ParaKind::Numbered) { side } else { 0.0 };
        let mut end = (from + LONGEST).min(para.text.len());
        while !para.text.is_char_boundary(end) {
            end -= 1;
        }
        let mut job = LayoutJob::default();
        let mut at = from;
        let format = |style| self.format(kind, style, self.look.leaf.leading);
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
        let width = self.look.measure() - left - if quote { side } else { 0.0 };
        if has_rtl(&job.text) {
            // Its lines are put in order first, all in one format.
            let format = format(Style::default());
            let text = wrapped(self.ui.ctx(), &job.text, &format, width * self.scale).into_owned();
            job = LayoutJob::single_section(text, format);
        }
        let set = self.set(job, width, self.look.justified && align == Side::Auto);
        let count = set.rows.len().min(most);
        let row_high = self.look.leaf.leading * self.scale;
        let start = if rtl { self.look.measure() - left - width } else { left } * self.scale;
        let room = width * self.scale;
        let x = |row: usize| start + Self::aligned(align, room, set.rows[row].row.size.x);
        let mut row = 0;
        while row < count && self.pages.len() <= PAGES {
            if self.line >= self.look.leaf.lines {
                self.turn();
            }
            let take = (self.look.leaf.lines - self.line).min(count - row);
            let top = self.y(self.line) - base(&set) - row as f32 * row_high;
            if matches!(align, Side::Auto | Side::Left) {
                self.page().pieces.push(Piece {
                    text: set.clone(),
                    at: pos2(start, top),
                    rows: row..row + take,
                });
            } else {
                for row in row..row + take {
                    self.page().pieces.push(Piece {
                        text: set.clone(),
                        at: pos2(x(row), top),
                        rows: row..row + 1,
                    });
                }
            }
            row += take;
            self.line += take;
        }
        (set, count)
    }

    /// Running text whose first `rows` begin further to the right: beside a large letter, or
    /// with an indent, which justified text cannot have by itself.
    fn beside(&mut self, para: &Para, kind: Kind, left: f32, rows: usize, start: usize) {
        let (first, rows) = self.flow(para, kind, left, rows, start);
        let from = start + self.used(&para.text[start..], &first.rows[..rows]);
        if from < para.text.len() {
            self.flow(para, kind, 0.0, usize::MAX, from);
        }
    }
    /// How many bytes of the text stand in its first rows.
    fn used(&self, text: &str, rows: &[epaint::text::PlacedRow]) -> usize {
        let after = |count: usize| text.char_indices().nth(count).map_or(text.len(), |c| c.0);
        if !matches!(self.language.script(), Script::Arabic | Script::Devanagari) && !has_rtl(text) {
            return after(rows.iter().map(|r| r.char_count_including_newline().0).sum());
        }
        // Letters that join have more or fewer signs than characters, but the spaces stay.
        let is_space = |c: char| c == ' ';
        let signs = || rows.iter().flat_map(|r| &r.glyphs).map(|g| g.chr);
        let breaks = rows.iter().filter(|r| r.ends_with_newline).count();
        let spaces = signs().filter(|c| is_space(*c)).count() + breaks;
        let at = match spaces.checked_sub(1) {
            Some(last) => text.match_indices(is_space).nth(last).map_or(text.len(), |s| s.0 + 1),
            None => 0,
        };
        match signs().next_back() {
            // The line ends with a hyphen or a dash.
            Some(c) if !is_space(c) && breaks == 0 => {
                text[at..].find(c).map_or(text.len(), |found| at + found + c.len_utf8())
            }
            _ => at,
        }
    }

    /// The first letter over three lines, with the text beside it. `false` if there is no letter.
    fn drop_cap(&mut self, para: &Para, kind: Kind) -> bool {
        let Some(first) = para.text.chars().next().filter(|c| c.is_uppercase() || c.is_lowercase()) else {
            return false;
        };
        if para.kind != ParaKind::Body || para.text.chars().count() < 180 || !self.western() {
            return false;
        }
        self.need(4);
        // Its capitals are 0.65 of the size high.
        let size = 2.0 * self.look.leaf.leading / 0.65 + kind.size;
        let cap = self.plain(&first.to_string(), Kind { size, ..kind });
        let wide = cap.size().x / self.scale + 2.5;
        let line = self.line;
        self.place(cap, line + 2, Side::Left);
        self.beside(para, kind, wide, 3, first.len_utf8());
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
                (false, true) => Side::Right,
                (false, false) => Side::Left,
            };
            let side = self.mirrored(side);
            let Look { body, folio, running_head, .. } = self.look;
            let Leaf { first, leading, lines, .. } = self.look.leaf;
            match self.look.print {
                Some(_) if section.kind != SectionKind::Part => {
                    self.edge(index, &number, folio, first + (lines + 1) as f32 * leading, side);
                    if index > from {
                        let head = Some(info.author.trim()).filter(|a| !a.is_empty() && !right);
                        self.edge(
                            index,
                            head.unwrap_or(info.title.trim()),
                            running_head,
                            first - 2.0 * leading,
                            side,
                        );
                    }
                }
                None if self.look.manuscript => {
                    let head = measures::running_head(edition) + &number;
                    let side = self.mirrored(Side::Right);
                    self.edge(index, &head, body, 44.0, side);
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
mod tests;
