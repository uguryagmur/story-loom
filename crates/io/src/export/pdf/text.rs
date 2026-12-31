//! Running text: paragraphs, lists, pictures, footnotes, and the start of a chapter.

use super::{
    PdfTheme,
    breaks::{Goal, Room},
    flow::{HAIRLINE, Ink, Mark, Row, TOGETHER, text_rows},
    layout::{Look, Press},
    line::{Line, Type},
    para::{Setting, alignment, as_book, set},
    picture, script,
};
use crate::IoError;
use loom_core::{Align, AssetId, Format, Language, Para, ParaKind, Style, Text};
use std::sync::Arc;

/// The indent of a paragraph in em. `after` is one that follows another, not a heading or a break.
pub fn first_line(language: Language, text: &str, after: bool) -> f32 {
    match language {
        // The empty half of the bracket is a part of it.
        Language::Japanese if text.trim_start().starts_with(script::opens) => 0.5,
        // In East Asia every paragraph has its indent, also the first one.
        Language::Japanese | Language::Korean => 1.0,
        Language::Chinese => 2.0,
        _ if after => 1.4,
        _ => 0.0,
    }
}

impl Press<'_> {
    /// The paragraphs of a section with their footnotes.
    pub fn running(&self, paras: &[Arc<Para>], look: Look) -> Result<Vec<Row>, IoError> {
        self.notes.borrow_mut().clear();
        let mut rows = self.paras(paras, look)?;
        let notes = self.notes.borrow();
        for row in &mut rows {
            for mark in &row.marks {
                if let Ink::Line(line) = &mark.ink {
                    let texts = line.notes.iter().filter_map(|&n| notes.get(n - 1).map(|text| (n, text)));
                    row.notes.extend(texts.map(|(n, text)| self.footnote(n, text)));
                }
            }
        }
        Ok(rows)
    }

    /// A paragraph as lines. Its footnotes are counted.
    pub fn set(&self, para: &Para, setting: Setting) -> Vec<Line> {
        let mut notes = self.notes.borrow_mut();
        let lines = set(self.fonts, para, &Setting { notes: notes.len(), ..setting });
        notes.extend(para.notes.iter().cloned());
        lines
    }

    fn footnote(&self, number: usize, text: &Text) -> Vec<Line> {
        let kind = self.design.body.scaled(0.82);
        // The number is set like its sign above.
        let mut paras: Vec<Arc<Para>> = text.paras().to_vec();
        if let Some(first) = paras.first_mut() {
            let mut numbered = first.like();
            numbered.push_note(Arc::default(), Format::default());
            numbered.push("\u{202f}", Format::default());
            numbered.push_from(first, 0..first.text.len());
            *first = Arc::new(numbered);
        }
        self.small(&paras, kind, self.page.measure, Align::Auto, number - 1)
    }

    /// The simple text of a footnote or a cell. `Auto` makes full lines.
    pub fn small(
        &self,
        paras: &[Arc<Para>],
        kind: Type,
        width: f32,
        align: Align,
        notes: usize,
    ) -> Vec<Line> {
        let mut out = vec![];
        let mut number = 0;
        for para in paras {
            let own = alignment(self.fonts, para);
            let align = if own == Align::Auto { align } else { own };
            let goal = if align == Align::Auto { Goal::Justify } else { Goal::Ragged };
            number = if para.kind == ParaKind::Numbered { number + 1 } else { 0 };
            let sign = match para.kind {
                ParaKind::Numbered => format!("{number}."),
                ParaKind::Bullet => "•".into(),
                _ => String::new(),
            };
            let kind = if matches!(para.kind, ParaKind::Heading(_)) { kind.bold() } else { kind };
            let side = if sign.is_empty() { 0.0 } else { 1.4 * kind.size };
            let setting = Setting {
                notes,
                flush: goal == Goal::Ragged,
                ..Setting::new(kind, width - side, goal, align)
            };
            let mut lines: Vec<Line> =
                set(self.fonts, para, &setting).into_iter().map(|l| l.shifted(side)).collect();
            if lines.is_empty() {
                lines.push(Line::default());
            }
            if !sign.is_empty() {
                lines[0].spans.splice(0..0, Line::single(self.fonts, kind, &sign).spans);
            }
            out.append(&mut lines);
        }
        out
    }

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
            // Quotations, lists, and scenes of a screenplay.
            let group = |k: ParaKind| match k {
                ParaKind::Quote => 1,
                ParaKind::Bullet => 2,
                ParaKind::Numbered => 3,
                ParaKind::Screen(_) => 4,
                _ => 0,
            };
            if before.is_some_and(|b| group(b) != group(kind)) {
                add_gap(&mut rows);
            }
            number = if kind == ParaKind::Numbered { number + 1 } else { 0 };
            match kind {
                ParaKind::Table => rows.append(&mut self.table(para, look)),
                ParaKind::Screen(screen) => self.screen(screen, para, look, &mut rows),
                ParaKind::Body => {
                    let opening = look.opening
                        && rows.is_empty()
                        && matches!(para.align, Align::Auto | Align::Left)
                        && self.has_capitals();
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
                    let own = alignment(self.fonts, para);
                    let align = if own == Align::Auto {
                        as_book(self.fonts, &para.text, self.design.heading_align())
                    } else {
                        own
                    };
                    let kind = self.design.heading(level);
                    let lines = self.set(para, Setting::new(kind, self.page.measure, Goal::Balance, align));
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
        let own = alignment(self.fonts, para);
        let align = if own == Align::Auto { look.align } else { own };
        let goal = if align == Align::Auto { Goal::Justify } else { Goal::Ragged };
        let mut setting = Setting::new(look.kind, self.page.measure, goal, align);
        if look.opening && matches!(align, Align::Auto | Align::Left) {
            let indent = first_line(self.fonts.language(), &para.text, indent);
            setting.room.insets.push(indent * look.kind.size);
        }
        self.set(para, setting)
    }

    /// A paragraph that is narrower than the page.
    fn inner(&self, para: &Para, look: Look, left: f32, right: f32, inset: f32) -> Vec<Row> {
        let own = alignment(self.fonts, para);
        let align = if own == Align::Auto { look.align } else { own };
        let goal = if align == Align::Auto { Goal::Justify } else { Goal::Ragged };
        let mut setting = Setting::new(look.kind, self.page.measure - left - right, goal, align);
        setting.room.insets.push(inset);
        let lines = self.set(para, setting);
        text_rows(lines.into_iter().map(|l| l.shifted(left)).collect())
    }

    fn ornament(&self) -> Row {
        let size = self.design.body.size;
        let sign = match self.design.theme {
            PdfTheme::Modern => {
                let width = 3.0 * size;
                let x = (self.page.measure - width) / 2.0;
                return Row { lines: 1, ..Row::default() }.with(x, -0.25 * size, Ink::Rule(width, HAIRLINE));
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
            (None, None) => return Err(IoError::MissingPicture),
        };
        self.images.borrow_mut().insert(id, image.clone());

        let caption = self.caption(para, look);
        let (leading, size) = (self.page.leading, look.kind.size);
        // From the descenders of the line above to the small letters of the line below.
        let (below_text, above_text) = (0.25 * size, 0.42 * size);
        let highest = (self.page.lines.saturating_sub(caption.len().max(1))).max(1) as f32 * leading;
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
        rows.extend(caption);
        Ok(rows)
    }

    /// The words below a picture or a table, and a gap after them.
    pub fn caption(&self, para: &Para, look: Look) -> Vec<Row> {
        let kind = self.design.slanted(look.kind).scaled(0.92);
        let width = self.page.measure * 0.9;
        let side = self.page.measure * 0.05;
        let lines = self.set(para, Setting::new(kind, width, Goal::Balance, Align::Center));
        let count = lines.len();
        let mut rows = Vec::with_capacity(count + 1);
        for (i, line) in lines.into_iter().enumerate() {
            let row = Row::line(line.shifted(side));
            rows.push(if i + 1 < count { row.together() } else { row });
        }
        if count > 0 {
            rows.push(Row::gap(1));
        }
        rows
    }

    // --- the first paragraph of a chapter ----------------------------------------------

    /// Whether the letters of the book have small capitals and drop capitals.
    fn has_capitals(&self) -> bool {
        script::main_script(self.fonts.language()).is_none()
    }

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
        let first = text[letter..].chars().next().filter(|c| c.is_uppercase() || c.is_lowercase())?;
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
        let setting = Setting { room, ..Setting::new(look.kind, 0.0, Goal::Justify, Align::Auto) };
        let rest = small_caps(&rest);
        if set(self.fonts, &rest, &setting).len() < deep {
            return None;
        }
        let lines = self.set(&rest, setting);
        let mut rows = text_rows(lines);
        rows[..LINES - 1].iter_mut().for_each(|r| r.after = TOGETHER);
        let base = (LINES - 1) as f32 * leading;
        let quote_x = -quote.end() - 0.05 * size;
        rows[0].marks.push(Mark { x: 0.0, y: base, ink: Ink::Line(cap) });
        rows[0].marks.push(Mark { x: quote_x, y: base - height + 1.8 * 0.65 * size, ink: Ink::Line(quote) });
        Some(rows)
    }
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

pub fn add_gap(rows: &mut Vec<Row>) {
    if rows.last().is_some_and(|r| !r.gap) {
        rows.push(Row::gap(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
