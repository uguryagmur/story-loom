//! Pages written as PDF.

use super::{
    flow::Ink,
    fonts::{Face, Fonts, Glyph},
    layout::{Layout, Sheet},
    para::{Line, Span},
};
use crate::IoError;
use krilla::{
    Document, SerializeSettings,
    color::luma,
    destination::XyzDestination,
    geom::{PathBuilder, Point, Rect, Size, Transform},
    metadata::{Metadata, PageLayout},
    outline::{Outline, OutlineNode},
    page::{NumberingStyle, PageLabel, PageSettings},
    paint::Fill,
    surface::Surface,
};
use loom_core::{Info, Language};
use std::num::NonZeroU32;

const HAIRLINE: f32 = 0.5;

pub fn write(layout: Layout, fonts: &Fonts, info: &Info) -> Result<Vec<u8>, IoError> {
    let settings = SerializeSettings { enable_tagging: false, ..SerializeSettings::default() };
    let mut document = Document::new_with(settings);
    document.set_metadata(metadata(info, fonts.language()));

    let page = layout.page;
    let failed = || IoError::Failed("the page size is not valid".into());
    let size = Size::from_wh(page.width, page.height).ok_or_else(failed)?;
    let whole = Rect::from_xywh(0.0, 0.0, page.width, page.height);
    for (i, sheet) in layout.sheets.iter().enumerate() {
        let (style, number) = if i < layout.front {
            (NumberingStyle::LowerRoman, i + 1)
        } else {
            (NumberingStyle::Arabic, i - layout.front + 1)
        };
        let settings = PageSettings::new(size)
            .with_crop_box(whole)
            .with_bleed_box(whole)
            .with_trim_box(whole)
            .with_page_label(PageLabel::new(Some(style), None, NonZeroU32::new(number as u32)));
        let mut out = document.start_page_with(settings);
        if !sheet.marks.is_empty() {
            let left = if i % 2 == 0 { page.inner } else { page.outer };
            draw(&mut out.surface(), sheet, left, fonts);
        }
    }

    let mut outline = Outline::new();
    let mut part: Option<OutlineNode> = None;
    for entry in &layout.entries {
        let target = XyzDestination::new(layout.front + entry.sheet, Point::from_xy(0.0, 0.0));
        let node = OutlineNode::new(entry.heading.clone(), target);
        if entry.top {
            part.replace(node.with_open(true)).into_iter().for_each(|n| outline.push_child(n));
        } else if let Some(p) = &mut part {
            p.push_child(node);
        } else {
            outline.push_child(node);
        }
    }
    part.into_iter().for_each(|n| outline.push_child(n));
    document.set_outline(outline);
    document.finish().map_err(|e| IoError::Failed(e.to_string()))
}

fn metadata(info: &Info, language: Language) -> Metadata {
    let code = match language {
        Language::Turkish => "tr",
        Language::EnglishUs => "en-US",
        Language::EnglishUk => "en-GB",
    };
    let mut out = Metadata::new()
        .language(code.into())
        .creator("StoryLoom".into())
        .producer("StoryLoom".into())
        .page_layout(PageLayout::TwoPageRight);
    if !info.title.trim().is_empty() {
        out = out.title(info.title.trim().into());
    }
    if !info.author.trim().is_empty() {
        out = out.authors(vec![info.author.trim().into()]);
    }
    out
}

fn draw(surface: &mut Surface, sheet: &Sheet, left: f32, fonts: &Fonts) {
    surface.set_fill(Some(Fill { paint: luma::Color::black().into(), ..Fill::default() }));
    surface.set_stroke(None);
    for mark in &sheet.marks {
        let (x, y) = (left + mark.x, mark.y);
        match &mark.ink {
            Ink::Line(line) => draw_line(surface, line, x, y, fonts),
            Ink::Rule(width) => bar(surface, x, y, *width, HAIRLINE),
            Ink::Image(image, width, height) => {
                if let Some(size) = Size::from_wh(*width, *height) {
                    surface.push_transform(&Transform::from_translate(x, y));
                    surface.draw_image(image.clone(), size);
                    surface.pop();
                }
            }
        }
    }
}

fn bar(surface: &mut Surface, x: f32, y: f32, width: f32, height: f32) {
    let mut path = PathBuilder::new();
    if let Some(rect) = Rect::from_xywh(x, y - height / 2.0, width, height) {
        path.push_rect(rect);
    }
    if let Some(path) = path.finish() {
        surface.draw_path(&path);
    }
}

/// Words of one face that are written together, with real spaces between them, so that the text
/// can be copied and searched.
struct Stretch {
    x: f32,
    face: Face,
    size: f32,
    text: String,
    glyphs: Vec<Glyph>,
    /// What rounding has left over, in em.
    rest: f32,
}

impl Stretch {
    /// Advances are rounded to the unit of PDF fonts, which makes files much smaller.
    fn push(&mut self, glyph: Glyph) {
        let wanted = glyph.advance + self.rest;
        let advance = (wanted * 1000.0).round() / 1000.0;
        self.rest = wanted - advance;
        self.glyphs.push(Glyph { advance, ..glyph });
    }
    fn draw(self, surface: &mut Surface, y: f32, fonts: &Fonts) {
        let (start, font) = (Point::from_xy(self.x, y), fonts.pdf_font(self.face));
        surface.draw_glyphs(start, &self.glyphs, font, &self.text, self.size, false);
    }
}

fn draw_line(surface: &mut Surface, line: &Line, left: f32, y: f32, fonts: &Fonts) {
    let mut open: Option<Stretch> = None;
    let mut end = 0.0;
    for span in &line.spans {
        let size = span.kind.size;
        let gap = span.x - end;
        if let Some(s) = open.as_mut().filter(|_| gap > 0.01) {
            let at = s.text.len() as u32;
            let id = fonts.metrics(s.face).space_glyph;
            s.text.push(' ');
            s.push(Glyph { id, text: at..at + 1, advance: gap / s.size, dx: 0.0, dy: 0.0 });
        }
        let mut x = left + span.x;
        for run in &span.word.runs {
            let (Some(first), Some(last)) = (run.glyphs.first(), run.glyphs.last()) else { continue };
            if open.as_ref().is_some_and(|s| Some(s.face) != run.face || s.size != size) {
                open.take().into_iter().for_each(|s| s.draw(surface, y, fonts));
            }
            let Some(face) = run.face else {
                for g in &run.glyphs {
                    empty_box(surface, x, y, size);
                    x += g.advance * size + span.track;
                }
                continue;
            };
            let s = open.get_or_insert_with(|| Stretch {
                x,
                face,
                size,
                text: String::new(),
                glyphs: vec![],
                rest: 0.0,
            });
            let (from, base) = (first.text.start, s.text.len() as u32);
            s.text.push_str(&span.word.text[from as usize..last.text.end as usize]);
            for g in &run.glyphs {
                let text = g.text.start - from + base..g.text.end - from + base;
                let advance = g.advance + span.track / size;
                s.push(Glyph { text, advance, ..*g });
                x += advance * size;
            }
        }
        end = span.x + span.width;
    }
    open.into_iter().for_each(|s| s.draw(surface, y, fonts));

    for (wanted, height) in [(Span::underlined as fn(&Span) -> bool, -0.14), (Span::struck, 0.22)] {
        for group in line.spans.chunk_by(|a, b| wanted(a) && wanted(b)).filter(|g| wanted(&g[0])) {
            let (first, last) = (&group[0], &group[group.len() - 1]);
            let size = first.kind.size;
            let width = last.x + last.width - first.x;
            bar(surface, left + first.x, y - height * size, width, size * 0.05);
        }
    }
}

/// Stands for a character that no font has.
fn empty_box(surface: &mut Surface, x: f32, y: f32, size: f32) {
    let stroke = 0.04 * size;
    let (x, width, height) = (x + 0.08 * size, 0.44 * size, 0.6 * size);
    let (middle, half) = (x + width / 2.0, height / 2.0);
    for edge in [y - stroke / 2.0, y - height + stroke / 2.0] {
        bar(surface, x, edge, width, stroke);
    }
    for edge in [middle - width / 2.0, middle + width / 2.0 - stroke] {
        bar(surface, edge, y - half, stroke, height);
    }
}
