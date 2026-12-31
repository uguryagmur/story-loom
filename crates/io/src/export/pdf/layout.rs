//! The whole book as finished pages: front matter, chapters, page numbers and running heads.

use super::{
    PdfTheme,
    breaks::{Goal, Room},
    design::{Design, Page, gutter},
    flow::{Ink, Mark, Row, TOGETHER, paginate, text_rows},
    fonts::{Caps, Fonts},
    hyphen,
    para::{Line, Setting, Type, set},
    picture,
};
use crate::{Edition, IoError, Section, SectionKind};
use krilla::image::Image;
use loom_core::{Align, AssetId, Book, Language, Para, ParaKind, Style};
use std::{cell::RefCell, collections::HashMap, sync::Arc};

/// One page. Marks are relative to the left edge of the text and the top of the paper.
#[derive(Debug, Default)]
pub struct Sheet {
    pub marks: Vec<Mark>,
    numbered: bool,
    headed: bool,
}

#[derive(Debug)]
pub struct Entry {
    pub heading: String,
    /// A part, with chapters below it.
    pub top: bool,
    /// Counted from the first page of the story.
    pub sheet: usize,
}

pub struct Layout {
    pub page: Page,
    /// The first one is a right-hand page.
    pub sheets: Vec<Sheet>,
    /// How many of them come before the story.
    pub front: usize,
    pub entries: Vec<Entry>,
}

pub fn lay_out(book: &Book, edition: &Edition, design: &Design, fonts: &Fonts) -> Result<Layout, IoError> {
    let mut press =
        Press { book, edition, design, fonts, page: Page::new(design, 0.0), images: RefCell::default() };
    // The inner margin depends on the number of pages and the other way round.
    let letters: usize = edition.sections.iter().flat_map(|s| &s.paras).map(|p| p.text.len()).sum();
    let per_page = press.page.lines as f32 * press.page.measure / (design.body.size * 0.45);
    let mut room = gutter((letters as f32 / per_page) as usize);
    loop {
        press.page = Page::new(design, room);
        let layout = press.layout()?;
        let needed = gutter(layout.sheets.len());
        // More room can only mean more pages, so this ends.
        if needed <= room {
            return Ok(layout);
        }
        room = needed;
    }
}

struct Press<'a> {
    book: &'a Book,
    edition: &'a Edition,
    design: &'a Design,
    fonts: &'a Fonts,
    page: Page,
    images: RefCell<HashMap<AssetId, Image>>,
}

/// How a stretch of running text looks.
#[derive(Clone, Copy)]
struct Look {
    kind: Type,
    /// For paragraphs whose alignment the author left open.
    align: Align,
    /// The start of a chapter.
    opening: bool,
}

impl Press<'_> {
    fn word(&self, english: &'static str, turkish: &'static str) -> &'static str {
        if self.edition.language == Language::Turkish { turkish } else { english }
    }

    fn layout(&self) -> Result<Layout, IoError> {
        let mut story = vec![];
        let mut entries = vec![];
        let mut listed = vec![];
        for section in &self.edition.sections {
            use SectionKind::*;
            if !matches!(section.kind, Part | Chapter | Acknowledgements | AboutAuthor) {
                continue;
            }
            to_right(&mut story);
            if section.in_contents() {
                let top = section.kind == Part;
                entries.push(Entry { heading: section.heading(), top, sheet: story.len() });
                listed.push((section, story.len() + 1));
            }
            story.extend(self.section(section)?);
        }
        let mut front = self.front(&listed)?;
        to_right(&mut front);

        let count = front.len();
        for (i, sheet) in front.iter_mut().enumerate() {
            self.number(sheet, i, &roman(i + 1));
        }
        for (i, sheet) in story.iter_mut().enumerate() {
            self.number(sheet, count + i, &(i + 1).to_string());
        }
        front.append(&mut story);
        // Every sheet of paper has two sides.
        to_right(&mut front);
        Ok(Layout { page: self.page, sheets: front, front: count, entries })
    }

    /// Adds the running head and the page number.
    fn number(&self, sheet: &mut Sheet, index: usize, number: &str) {
        let right_page = index.is_multiple_of(2);
        let place = |line: Line| {
            let spare = self.page.measure - line.end();
            line.shifted(match (self.design.centred(), right_page) {
                (true, _) => spare / 2.0,
                (false, true) => spare,
                (false, false) => 0.0,
            })
        };
        if sheet.numbered {
            let line = place(Line::single(self.fonts, self.design.folio(), number));
            sheet.marks.push(Mark { x: 0.0, y: self.page.line(self.page.lines + 1), ink: Ink::Line(line) });
        }
        if sheet.headed {
            let info = &self.edition.info;
            let author = Some(info.author.trim()).filter(|a| !a.is_empty() && !right_page);
            let line = place(self.shortened(self.design.running_head(), author.unwrap_or(info.title.trim())));
            let y = self.page.first - 2.0 * self.page.leading;
            sheet.marks.push(Mark { x: 0.0, y, ink: Ink::Line(line) });
        }
    }

    /// The text on one line; what does not fit is left out.
    fn shortened(&self, kind: Type, text: &str) -> Line {
        let mut line = Line::single(self.fonts, kind, text);
        let mut words: Vec<&str> = text.split_whitespace().collect();
        while line.end() > self.page.measure && words.len() > 1 {
            words.pop();
            line = Line::single(self.fonts, kind, &format!("{}…", words.join(" ")));
        }
        line
    }

    // --- pages from rows ---------------------------------------------------------------

    fn pour(&self, page: &Page, mut rows: Vec<Row>) -> Vec<Sheet> {
        while rows.last().is_some_and(|r| r.gap) {
            rows.pop();
        }
        let pages = paginate(&rows, page.lines);
        let mut rows = rows.into_iter().enumerate().peekable();
        let mut out = vec![];
        for range in pages {
            let mut sheet = Sheet::default();
            let mut used = 0;
            while let Some((_, row)) = rows.next_if(|(i, _)| *i < range.end) {
                if used == 0 && row.gap {
                    continue;
                }
                used += row.lines;
                let y = page.first + (used as f32 - 1.0) * page.leading;
                sheet.marks.extend(row.marks.into_iter().map(|m| Mark { y: y + m.y, ..m }));
            }
            out.push(sheet);
        }
        out
    }

    // --- front matter ------------------------------------------------------------------

    fn front(&self, listed: &[(&Section, usize)]) -> Result<Vec<Sheet>, IoError> {
        let mut out = vec![];
        for section in &self.edition.sections {
            match section.kind {
                SectionKind::Title => self.titles(&mut out),
                SectionKind::Copyright => {
                    if out.len() % 2 == 0 {
                        out.push(Sheet::default());
                    }
                    out.extend(self.copyright(section)?);
                }
                SectionKind::Dedication | SectionKind::Epigraph => {
                    to_right(&mut out);
                    let kind = self.design.body.scaled(1.05).italic();
                    let look = Look { kind, align: self.design.heading_align(), opening: false };
                    let paras: Vec<_> = section.paras.iter().map(source_upright).collect();
                    let mut rows = vec![Row::sink(self.page.lines / 4)];
                    rows.extend(self.paras(&paras, look)?);
                    out.extend(self.pour(&self.page, rows));
                }
                SectionKind::Contents if !listed.is_empty() => {
                    to_right(&mut out);
                    let mut sheets = self.pour(&self.page, self.contents(listed));
                    for (i, s) in sheets.iter_mut().enumerate() {
                        (s.numbered, s.headed) = (true, i > 0);
                    }
                    out.append(&mut sheets);
                }
                _ => {}
            }
        }
        Ok(out)
    }

    /// The half title, an empty page and the title page.
    fn titles(&self, out: &mut Vec<Sheet>) {
        let info = &self.edition.info;
        let align = self.design.heading_align();
        let title = info.title.trim();
        let top = self.page.lines / 5;
        if !title.is_empty() {
            let kind = self.design.title().scaled(0.72);
            let mut rows = vec![Row::sink(top)];
            rows.extend(self.heading(kind, title, align, 2));
            out.extend(self.pour(&self.page, rows));
            to_right(out);
        }
        let mut rows = vec![Row::sink(top)];
        let add = |rows: &mut Vec<Row>, text: &str, kind: Type, high: usize, above: usize| {
            if !text.trim().is_empty() {
                rows.push(Row::sink(above));
                rows.extend(self.heading(kind, text.trim(), align, high));
            }
        };
        let body = self.design.body;
        add(&mut rows, &info.series, body.italic().scaled(1.1), 1, 0);
        add(&mut rows, title, self.design.title().scaled(1.35), 3, 0);
        add(&mut rows, &info.subtitle, body.italic().scaled(1.3), 2, 0);
        add(&mut rows, &info.author, body.caps(Caps::All, 0.12).scaled(1.2), 2, 3);
        let used: usize = rows.iter().map(|r| r.lines).sum();
        add(
            &mut rows,
            &info.publisher,
            body.caps(Caps::Small, 0.06),
            1,
            self.page.lines.saturating_sub(used + 1),
        );
        let used: usize = rows.iter().map(|r| r.lines).sum();
        rows[0].lines = top.saturating_sub(used.saturating_sub(self.page.lines));
        if rows.len() > 1 {
            out.extend(self.pour(&self.page, rows));
        }
    }

    /// Small, at the bottom of the page.
    fn copyright(&self, section: &Section) -> Result<Vec<Sheet>, IoError> {
        let page = self.page.with_leading(self.page.leading * 0.8);
        let kind = self.design.body.scaled(0.8);
        let rows = self.paras(&section.paras, Look { kind, align: Align::Left, opening: false })?;
        let mut sheets = self.pour(&page, rows);
        if let Some(last) = sheets.last_mut() {
            let bottom = last.marks.iter().map(|m| m.y).fold(0.0, f32::max);
            let down = page.line(page.lines - 1) - bottom;
            last.marks.iter_mut().for_each(|m| m.y += down);
        }
        Ok(sheets)
    }

    fn contents(&self, listed: &[(&Section, usize)]) -> Vec<Row> {
        let body = self.design.body;
        let digits = |n: usize| Line::single(self.fonts, body, &n.to_string());
        let room = digits(listed.last().map_or(0, |l| l.1)).end() + body.size;
        // Numbers get a column of their own if any chapter has a title as well.
        let short = |s: &Section| s.number.split_whitespace().last().unwrap_or_default().to_string();
        let split =
            |s: &Section| s.kind == SectionKind::Chapter && !s.number.is_empty() && !s.title.is_empty();
        let widest = listed
            .iter()
            .filter(|(s, _)| split(s))
            .map(|(s, _)| Line::single(self.fonts, body, &short(s)).end() + body.size);
        let column = widest.fold(0.0, f32::max);

        let mut rows = self.top(self.word("Contents", "İçindekiler"), "");
        let last = rows.len() - 1;
        (rows[0].lines, rows[last].lines) = (rows[0].lines / 2, 2);
        for (i, (section, number)) in listed.iter().enumerate() {
            let part = section.kind == SectionKind::Part;
            let kind = if part { body.caps(Caps::Small, 0.06) } else { body };
            let indent = if part || section.number.is_empty() { 0.0 } else { column };
            let text = if split(section) { section.title.clone() } else { section.heading() };
            if part && i > 0 {
                rows.push(Row::gap(1));
            }
            let setting = Setting {
                kind,
                room: Room { width: self.page.measure - indent - room, insets: vec![] },
                goal: Goal::Ragged,
                align: Align::Left,
            };
            let mut lines = set(self.fonts, &Para::plain(text), &setting);
            let last = lines.pop().unwrap_or_default();
            let start = indent + last.end();
            let mut entry = text_rows(lines);
            for r in &mut entry {
                r.marks.iter_mut().for_each(|m| m.x = indent);
                r.after = TOGETHER;
            }
            let digits = digits(*number);
            let digits_at = self.page.measure - digits.end();
            entry.push(Row::line(last.shifted(indent)).with(digits_at, 0.0, Ink::Line(digits)).with(
                0.0,
                0.0,
                Ink::Line(self.leader(start, self.page.measure - room + body.size * 0.5)),
            ));
            if split(section) {
                let number = Line::single(self.fonts, body, &short(section));
                entry[0] = std::mem::take(&mut entry[0]).with(0.0, 0.0, Ink::Line(number));
            }
            if part && let Some(r) = entry.last_mut() {
                r.after = TOGETHER;
            }
            rows.append(&mut entry);
        }
        rows
    }

    /// Dots from one place to another, standing below each other on all lines.
    fn leader(&self, from: f32, to: f32) -> Line {
        let kind = self.design.body.scaled(0.9);
        let pitch = kind.size * 0.6;
        let count = ((to - from - kind.size * 0.4) / pitch).floor();
        if count < 2.0 {
            return Line::default();
        }
        let dot = self.fonts.word(kind.face, ".").width;
        let dots = ".".repeat(count as usize);
        Line::single(self.fonts, Type { track: 0.6 - dot, ..kind }, &dots).shifted(to - count * pitch)
    }

    // --- chapters ----------------------------------------------------------------------

    fn section(&self, section: &Section) -> Result<Vec<Sheet>, IoError> {
        let part = section.kind == SectionKind::Part;
        let mut rows = self.top(&section.title, &section.number);
        if part {
            rows.insert(0, Row::sink(self.page.lines / 8));
        }
        let look = Look { kind: self.design.body, align: Align::Auto, opening: true };
        rows.extend(self.paras(&section.paras, look)?);
        let mut sheets = self.pour(&self.page, rows);
        for (i, s) in sheets.iter_mut().enumerate() {
            (s.numbered, s.headed) = (!part, !part && i > 0);
        }
        Ok(sheets)
    }

    /// The head of a chapter, which starts about a third down the page.
    fn top(&self, title: &str, number: &str) -> Vec<Row> {
        let (title, number) = (title.trim(), number.trim());
        let align = self.design.heading_align();
        let mut head = vec![];
        if !title.is_empty() && !number.is_empty() {
            head.extend(self.heading(self.design.number(), number, align, 1));
        }
        let main = if title.is_empty() { number } else { title };
        if self.design.theme == PdfTheme::Modern && !main.is_empty() {
            let mut rule = Row::sink(1);
            rule = rule.with(0.0, -0.35 * self.page.leading, Ink::Rule(self.page.measure));
            head.push(rule);
        }
        head.extend(self.heading(self.design.title(), main, align, 2));

        let lines = self.page.lines;
        let high: usize = head.iter().map(|r| r.lines).sum();
        let text = (lines as f32 * 0.4) as usize;
        let above = (lines / 5).min(lines.saturating_sub(high + 5));
        let below = text.saturating_sub(above + high).max(2).min(lines.saturating_sub(above + high + 2));
        let mut rows = vec![Row::sink(above)];
        rows.append(&mut head);
        rows.push(Row::sink(below));
        rows
    }

    /// Display text in lines of similar length, smaller if it would not fit. It is one row; its
    /// first line is `high` grid lines high.
    fn heading(&self, mut kind: Type, text: &str, align: Align, high: usize) -> Option<Row> {
        let words = text.split_whitespace().map(|w| Line::single(self.fonts, kind, w).end());
        let widest = words.fold(0.0, f32::max);
        kind.size *= (self.page.measure / widest.max(1.0)).clamp(0.4, 1.0);
        loop {
            let room = Room { width: self.page.measure, insets: vec![] };
            let lines =
                set(self.fonts, &Para::plain(text), &Setting { kind, room, goal: Goal::Balance, align });
            let below = lines.len().checked_sub(1)?;
            let deep = below as f32 * 1.25 * kind.size;
            if deep > self.page.lines as f32 * self.page.leading * 0.35 && kind.size > 4.0 {
                kind.size *= 0.9;
                continue;
            }
            let mut row = Row::sink(high + (deep / self.page.leading).ceil() as usize);
            for (i, line) in lines.into_iter().enumerate() {
                row = row.with(0.0, i as f32 * 1.25 * kind.size - deep, Ink::Line(line));
            }
            return Some(row);
        }
    }

    // --- running text ------------------------------------------------------------------

    fn paras(&self, paras: &[Arc<Para>], look: Look) -> Result<Vec<Row>, IoError> {
        let mut rows: Vec<Row> = vec![];
        let mut before = None;
        let mut indent = false;
        let mut number = 0;
        for para in paras {
            let kind = para.kind;
            let empty = para.text.trim().is_empty();
            if empty && !para.is_block() {
                add_gap(&mut rows);
                indent = false;
                continue;
            }
            let set_off = |k: ParaKind| matches!(k, ParaKind::Quote | ParaKind::Bullet | ParaKind::Numbered);
            if before.is_some_and(|b| b != kind && (set_off(b) || set_off(kind))) {
                add_gap(&mut rows);
            }
            number = if kind == ParaKind::Numbered { number + 1 } else { 0 };
            match kind {
                ParaKind::Body | ParaKind::Table | ParaKind::Screen(_) => {
                    let opening =
                        look.opening && rows.is_empty() && matches!(para.align, Align::Auto | Align::Left);
                    if opening {
                        rows.extend(self.opening(para, look));
                    } else {
                        rows.extend(text_rows(self.body(para, look, indent)));
                    }
                }
                ParaKind::Quote => {
                    let side = 1.8 * look.kind.size;
                    let inset = if before == Some(kind) { look.kind.size } else { 0.0 };
                    rows.extend(self.inner(para, look, side, side, inset));
                }
                ParaKind::Bullet | ParaKind::Numbered => {
                    let side = 1.8 * look.kind.size;
                    let mut item = self.inner(para, look, side, 0.0, 0.0);
                    let sign = if number > 0 { format!("{number}.") } else { "•".into() };
                    let sign = Line::single(self.fonts, look.kind, &sign);
                    let x = side - 0.5 * look.kind.size - sign.end();
                    if let Some(first) = item.first_mut() {
                        first.marks.push(Mark { x, y: 0.0, ink: Ink::Line(sign) });
                    }
                    rows.append(&mut item);
                }
                ParaKind::Heading(level) => {
                    add_gap(&mut rows);
                    let align =
                        if para.align == Align::Auto { self.design.heading_align() } else { para.align };
                    let room = Room { width: self.page.measure, insets: vec![] };
                    let setting =
                        Setting { kind: self.design.heading(level), room, goal: Goal::Balance, align };
                    let lines = set(self.fonts, para, &setting);
                    rows.extend(lines.into_iter().map(|l| Row::line(l).together()));
                }
                ParaKind::SceneBreak => {
                    add_gap(&mut rows);
                    // A break at the edge of a page is easily missed.
                    if let Some(r) = rows.iter_mut().rev().find(|r| !r.gap && r.after == 0) {
                        r.after = 600;
                    }
                    rows.push(Row { after: 600, ..self.ornament() });
                    add_gap(&mut rows);
                }
                ParaKind::Image(id) => rows.extend(self.image(id, para, look)?),
            }
            indent = matches!(kind, ParaKind::Body | ParaKind::Quote | ParaKind::Bullet | ParaKind::Numbered);
            before = Some(kind);
        }
        Ok(rows)
    }

    fn body(&self, para: &Para, look: Look, indent: bool) -> Vec<Line> {
        let align = if para.align == Align::Auto { look.align } else { para.align };
        let goal = if align == Align::Auto { Goal::Justify } else { Goal::Ragged };
        let indented = indent && look.opening && matches!(align, Align::Auto | Align::Left);
        let insets = if indented { vec![1.4 * look.kind.size] } else { vec![] };
        let room = Room { width: self.page.measure, insets };
        set(self.fonts, para, &Setting { kind: look.kind, room, goal, align })
    }

    /// A paragraph that is narrower than the page.
    fn inner(&self, para: &Para, look: Look, left: f32, right: f32, inset: f32) -> Vec<Row> {
        let align = if para.align == Align::Auto { look.align } else { para.align };
        let goal = if align == Align::Auto { Goal::Justify } else { Goal::Ragged };
        let room = Room { width: self.page.measure - left - right, insets: vec![inset] };
        let lines = set(self.fonts, para, &Setting { kind: look.kind, room, goal, align });
        text_rows(lines.into_iter().map(|l| l.shifted(left)).collect())
    }

    fn ornament(&self) -> Row {
        let size = self.design.body.size;
        let sign = match self.design.theme {
            PdfTheme::Modern => {
                let width = 3.0 * size;
                let x = (self.page.measure - width) / 2.0;
                return Row { lines: 1, ..Row::default() }.with(x, -0.25 * size, Ink::Rule(width));
            }
            PdfTheme::Classic => "❦",
            PdfTheme::Romantic => "❧",
        };
        let line = Line::single(self.fonts, self.design.body.scaled(1.2), sign);
        let x = (self.page.measure - line.end()) / 2.0;
        Row::line(line.shifted(x))
    }

    fn image(&self, id: AssetId, para: &Para, look: Look) -> Result<Vec<Row>, IoError> {
        let known = self.images.borrow().get(&id).cloned();
        let image = match (known, self.book.assets.get(&id)) {
            (Some(image), _) => image,
            (None, Some(asset)) => picture::load(asset)?,
            (None, None) => return Err(IoError::Failed("an image is missing in the book".into())),
        };
        self.images.borrow_mut().insert(id, image.clone());

        let kind = look.kind.italic().scaled(0.92);
        let room = Room { width: self.page.measure * 0.9, insets: vec![] };
        let side = self.page.measure * 0.05;
        let caption =
            set(self.fonts, para, &Setting { kind, room, goal: Goal::Balance, align: Align::Center });

        let (leading, size) = (self.page.leading, look.kind.size);
        // From the descenders of the line above to the small letters of the line below.
        let (below_text, above_text) = (0.25 * size, 0.42 * size);
        let highest = (self.page.lines.saturating_sub(caption.len() + 1)).max(1) as f32 * leading;
        // Below 100 dots per inch print looks coarse.
        let (w, h) = (image.size().0.max(1) as f32, image.size().1.max(1) as f32);
        let scale = (self.page.measure / w).min(highest / h).min(0.72);
        let (width, height) = (w * scale, h * scale);
        let lines = ((height + 0.8 * leading + below_text + above_text) / leading).ceil() - 1.0;
        let lines = (lines.max(1.0) as usize).min(self.page.lines);
        let free = (lines + 1) as f32 * leading - below_text - above_text - height;
        let y = -(lines as f32) * leading + below_text + free / 2.0;
        let x = (self.page.measure - width) / 2.0;

        let mut picture = Row { lines, ..Row::default() }.with(x, y, Ink::Image(image, width, height));
        if !caption.is_empty() {
            picture = picture.together();
        }
        let mut rows = vec![picture];
        let count = caption.len();
        for (i, line) in caption.into_iter().enumerate() {
            let row = Row::line(line.shifted(side));
            rows.push(if i + 1 < count { row.together() } else { row });
        }
        if count > 0 {
            rows.push(Row::gap(1));
        }
        Ok(rows)
    }

    // --- the first paragraph of a chapter ----------------------------------------------

    fn opening(&self, para: &Para, look: Look) -> Vec<Row> {
        if self.design.theme == PdfTheme::Romantic
            && let Some(rows) = self.drop_cap(para, look)
        {
            return rows;
        }
        text_rows(self.body(&small_caps(para), look, false))
    }

    /// `None` if the paragraph is too short or does not start with a letter.
    fn drop_cap(&self, para: &Para, look: Look) -> Option<Vec<Row>> {
        const LINES: usize = 3;
        let (size, leading) = (look.kind.size, self.page.leading);
        let text = &para.text;
        let start = text.find(|c: char| !c.is_whitespace())?;
        let letter = start + text[start..].find(|c: char| !matches!(c, '“' | '‘' | '"' | '\'' | '«'))?;
        let first = text[letter..].chars().next().filter(|c| c.is_alphabetic())?;
        let mut end = letter + first.len_utf8();
        end += text[end..].find(|c| !('\u{300}'..='\u{36f}').contains(&c)).unwrap_or(0);

        let height = (LINES - 1) as f32 * leading + self.fonts.metrics(look.kind.face).cap_height * size;
        let plain = Type { face: self.design.body.face, ..look.kind };
        let kind = Type { size: height / self.fonts.metrics(plain.face).cap_height, ..plain };
        let cap = Line::single(self.fonts, kind, &text[letter..end]);
        let quote = Line::single(self.fonts, plain.scaled(1.8), &text[start..letter]);

        let mut rest = Para { align: para.align, ..Para::default() };
        rest.push_from(para, end..text.len());
        let inset = cap.end() + 0.12 * size;
        // The hook of Ç and Ş reaches into the next line.
        let deep = if matches!(first, 'Ç' | 'Ş' | 'Q' | 'J') { LINES + 1 } else { LINES };
        let room = Room { width: self.page.measure, insets: vec![inset; deep] };
        if room.narrowest() < 6.0 * size {
            return None;
        }
        let setting = Setting { kind: look.kind, room, goal: Goal::Justify, align: Align::Auto };
        let lines = set(self.fonts, &small_caps(&rest), &setting);
        if lines.len() < deep {
            return None;
        }
        let mut rows = text_rows(lines);
        rows[..LINES - 1].iter_mut().for_each(|r| r.after = TOGETHER);
        let base = (LINES - 1) as f32 * leading;
        let quote_x = -quote.end() - 0.05 * size;
        rows[0].marks.push(Mark { x: 0.0, y: base, ink: Ink::Line(cap) });
        rows[0].marks.push(Mark { x: quote_x, y: base - height + 1.8 * 0.65 * size, ink: Ink::Line(quote) });
        Some(rows)
    }
}

/// The source below an italic quotation, "— Name", stands upright.
fn source_upright(para: &Arc<Para>) -> Arc<Para> {
    if !para.text.trim_start().starts_with(hyphen::is_dash) {
        return para.clone();
    }
    let mut out = Para::clone(para);
    out.format_range(0..para.text.len(), |f| {
        f.style = f.style.with(Style::ITALIC, !f.style.has(Style::ITALIC))
    });
    Arc::new(out)
}

/// The paragraph with its first few words in small capitals.
fn small_caps(para: &Para) -> Para {
    let mut end = 0;
    let mut words = 0;
    for part in para.text.split_inclusive(char::is_whitespace) {
        let word = part.trim_end();
        if !word.is_empty() {
            words += 1;
        }
        let stop = word.ends_with(|c: char| !c.is_alphanumeric());
        if words > 1 && end + word.len() > 32 {
            break;
        }
        end += part.len();
        if stop || (words >= 3 && end >= 14) {
            break;
        }
    }
    let mut out = para.clone();
    out.format_range(0..end, |f| f.style = f.style.with(Style::SMALL_CAPS, true));
    out
}

fn add_gap(rows: &mut Vec<Row>) {
    if rows.last().is_some_and(|r| !r.gap) {
        rows.push(Row::gap(1));
    }
}

/// Adds an empty page if the next one would be a left-hand page.
fn to_right(sheets: &mut Vec<Sheet>) {
    if sheets.len() % 2 == 1 {
        sheets.push(Sheet::default());
    }
}

fn roman(mut n: usize) -> String {
    let mut out = String::new();
    for (value, sign) in [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ] {
        while n >= value {
            out.push_str(sign);
            n -= value;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::{PaperSize, PdfOptions};
    use loom_core::NodeKind;

    fn made(book: &Book, options: &PdfOptions) -> Layout {
        let edition = Edition::of(book, book.first());
        let fonts = Fonts::new(edition.language).unwrap();
        lay_out(book, &edition, &Design::new(options).unwrap(), &fonts).unwrap()
    }
    fn texts(sheet: &Sheet) -> Vec<String> {
        let lines = sheet.marks.iter().filter_map(|m| if let Ink::Line(l) = &m.ink { Some(l) } else { None });
        lines.map(|l| l.spans.iter().map(|s| s.word.text.as_str()).collect::<Vec<_>>().join(" ")).collect()
    }
    /// Chapters of a few pages each with a break after every tenth paragraph.
    fn book(chapters: usize, paras: usize) -> Book {
        let mut b = Book::new("Title", "Author", Language::EnglishUs);
        b.trash_node(b.children(b.first())[0]);
        for c in 0..chapters {
            let id = b.add_node(b.first(), usize::MAX, NodeKind::Chapter, "Heading").unwrap();
            let scene = b.add_node(id, 0, NodeKind::Scene, "").unwrap();
            let para = |i: usize| match i % 10 {
                9 => Para::of(ParaKind::SceneBreak, ""),
                _ => Para::plain("some quiet words ".repeat(3 + (i * 7 + c) % 23)),
            };
            b.node_mut(scene).text = (0..paras).map(para).collect::<Vec<_>>().into();
        }
        b
    }

    #[test]
    fn chapters_start_right_and_empty_pages_are_empty() {
        let layout = made(&book(5, 41), &PdfOptions::default());
        assert_eq!((layout.front % 2, layout.sheets.len() % 2), (0, 0));
        assert_eq!(layout.entries.len(), 5);
        for e in &layout.entries {
            assert_eq!(e.sheet % 2, 0);
            let first = texts(&layout.sheets[layout.front + e.sheet]);
            assert!(first.contains(&"Heading".into()));
            assert!(!first.contains(&"Title".into()), "no running head above a chapter");
            assert_eq!(first.last(), Some(&(e.sheet + 1).to_string()));
        }
        for (i, sheet) in layout.sheets.iter().enumerate().skip(layout.front) {
            let texts = texts(sheet);
            assert_ne!(texts.len(), 1, "a page number alone on page {i}");
            if !sheet.headed {
                continue;
            }
            assert_eq!(texts.last().unwrap(), if i % 2 == 0 { "Title" } else { "Author" });
        }
    }

    #[test]
    fn every_break_between_scenes_is_visible() {
        for paras in 11..40 {
            let layout = made(&book(1, paras), &PdfOptions::default());
            let signs = layout.sheets.iter().flat_map(texts).filter(|t| t == "❦").count();
            // A break at the very end of a chapter separates nothing and is left out.
            assert_eq!(signs, (paras - 1) / 10, "{paras}");
        }
    }

    #[test]
    fn everything_stands_on_the_line_grid_inside_the_page() {
        for theme in [PdfTheme::Classic, PdfTheme::Romantic] {
            let layout = made(&book(3, 41), &PdfOptions { theme, ..PdfOptions::default() });
            let page = layout.page;
            for sheet in layout.sheets.iter().skip(layout.front).filter(|s| s.headed) {
                for m in &sheet.marks {
                    let line = (m.y - page.first) / page.leading;
                    assert!((line - line.round()).abs() < 0.01 && line <= page.lines as f32 + 1.01, "{line}");
                }
            }
        }
    }

    #[test]
    fn the_inner_margin_grows_with_the_book() {
        let small = made(&book(1, 9), &PdfOptions::default());
        let large = made(&book(60, 80), &PdfOptions::default());
        assert!(large.sheets.len() > 300);
        assert!(large.page.inner >= small.page.inner + 18.0);
        assert!(large.page.inner >= gutter(large.sheets.len()));
    }

    #[test]
    fn a_long_title_in_large_letters_keeps_its_page() {
        let mut b = book(1, 3);
        b.volume_mut(b.first()).info.title =
            "A Very Long Title About Clocks and Kitchens and Other Extraordinary Things".into();
        let options = PdfOptions { paper: PaperSize::ALL[3], font_size: 20.0, ..PdfOptions::default() };
        let layout = made(&b, &options);
        assert!(texts(&layout.sheets[2]).contains(&"Author".into()));
        assert!(layout.sheets[3].marks.is_empty());
    }

    #[test]
    fn drop_capitals_need_room_and_a_letter() {
        let first = |text: &str| {
            let mut b = Book::new("", "", Language::Turkish);
            let scene = b.scenes()[0];
            b.node_mut(scene).text = text.into();
            let layout = made(&b, &PdfOptions { theme: PdfTheme::Romantic, ..PdfOptions::default() });
            let sheet = &layout.sheets[layout.front];
            sheet
                .marks
                .iter()
                .any(|m| matches!(&m.ink, Ink::Line(l) if l.spans.iter().any(|s| s.kind.size > 40.0)))
        };
        let words = " sakin sözcükler".repeat(30);
        assert!(first(&format!("Şimdi{words}")) && first(&format!("“İşte{words}")));
        assert!(!first("Kısa.") && !first(&format!("— Evet{words}")) && !first(&format!("“{words}")[..4]));
    }

    #[test]
    fn small_capitals_stop_after_a_few_words() {
        let lead = |t: &str| {
            let p = small_caps(&Para::plain(t));
            p.marks.first().map_or(0, |m| m.end)
        };
        assert_eq!(lead("The letter arrived on a Tuesday"), "The letter arrived ".len());
        assert_eq!(lead("“Run!” he said"), "“Run!” ".len());
        assert_eq!(lead("O"), 1);
        assert_eq!(lead(""), 0);
    }

    #[test]
    fn roman_numbers() {
        assert_eq!([1, 4, 9, 14, 49, 1999].map(roman), ["i", "iv", "ix", "xiv", "xlix", "mcmxcix"]);
    }
}
