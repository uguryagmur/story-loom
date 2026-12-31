//! Pages written as PDF.

use super::{
    flow::Ink,
    fonts::{Face, Family, Fonts},
    layout::{Layout, Sheet},
    line::{Line, Span},
    word::Glyph,
};
use crate::IoError;
use krilla::{
    Document, SerializeSettings,
    color::luma,
    destination::XyzDestination,
    geom::{PathBuilder, Point, Rect, Size, Transform},
    metadata::{Metadata, PageLayout, TextDirection},
    outline::{Outline, OutlineNode},
    page::{NumberingStyle, PageLabel, PageSettings},
    paint::{Fill, Stroke},
    surface::Surface,
};
use loom_core::{Info, Language};
use std::num::NonZeroU32;

/// Thickness of the outline that makes letters bold in a font without bold ones, in em.
const OUTLINE: f32 = 0.03;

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
            let left = if (i % 2 == 0) != layout.mirrored { page.inner } else { page.outer };
            let mirror = layout.mirrored.then_some(page.measure);
            draw(&mut out.surface(), sheet, left, mirror, fonts);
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
        _ => language.locale(),
    };
    let mut out = Metadata::new()
        .language(code.into())
        .creator("StoryLoom".into())
        .producer("StoryLoom".into())
        .page_layout(PageLayout::TwoPageRight);
    if language.rtl() {
        // Together with this, "right" is the side of the cover: the first page stands on the left.
        out = out.text_direction(TextDirection::RightToLeft);
    }
    if !info.title.trim().is_empty() {
        out = out.title(info.title.trim().into());
    }
    if !info.author.trim().is_empty() {
        out = out.authors(vec![info.author.trim().into()]);
    }
    out
}

/// With `mirror`, the width of the text, all places are counted from the right.
fn draw(surface: &mut Surface, sheet: &Sheet, left: f32, mirror: Option<f32>, fonts: &Fonts) {
    surface.set_fill(Some(Fill { paint: luma::Color::black().into(), ..Fill::default() }));
    surface.set_stroke(None);
    for mark in &sheet.marks {
        let y = mark.y;
        let place = |wide: f32| left + mirror.map_or(mark.x, |all| all - mark.x - wide);
        match &mark.ink {
            Ink::Line(line) if mirror.is_some() => {
                draw_line(surface, &line.clone().turned(0.0), place(0.0), y, fonts);
            }
            Ink::Line(line) => draw_line(surface, line, place(0.0), y, fonts),
            Ink::Rule(width, thick) => bar(surface, place(*width), y, *width, *thick),
            Ink::Image(image, width, height) => {
                if let Some(size) = Size::from_wh(*width, *height) {
                    surface.push_transform(&Transform::from_translate(place(*width), y));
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
    y: f32,
    face: Face,
    size: f32,
    /// In reading order, while the glyphs always run from left to right.
    text: String,
    glyphs: Vec<Glyph>,
    /// What rounding has left over, in em.
    rest: f32,
}

impl Stretch {
    /// Adds text and tells at which byte it starts.
    fn write(&mut self, text: &str) -> u32 {
        if !self.face.left {
            let start = self.text.len() as u32;
            self.text.push_str(text);
            return start;
        }
        self.text.insert_str(0, text);
        for g in &mut self.glyphs {
            g.text = g.text.start + text.len() as u32..g.text.end + text.len() as u32;
        }
        0
    }
    /// Advances are rounded to the unit of PDF fonts, which makes files much smaller.
    fn push(&mut self, glyph: Glyph) {
        let wanted = glyph.advance + self.rest;
        let advance = (wanted * 1000.0).round() / 1000.0;
        self.rest = wanted - advance;
        self.glyphs.push(Glyph { advance, ..glyph });
    }
    fn draw(self, surface: &mut Surface, fonts: &Fonts) {
        let (start, font) = (Point::from_xy(self.x, self.y), fonts.pdf_font(self.face));
        let outlined = fonts.is_outlined(self.face);
        if outlined {
            let stroke = Stroke {
                paint: luma::Color::black().into(),
                width: OUTLINE * self.size,
                ..Stroke::default()
            };
            surface.set_stroke(Some(stroke));
        }
        if self.glyphs.iter().any(|g| g.text.is_empty()) {
            let (letters, first, added) = apart(self.glyphs);
            surface.draw_glyphs(start, &letters, font.clone(), &self.text, self.size, false);
            let start = Point::from_xy(self.x + first * self.size, self.y);
            surface.draw_glyphs(start, &added, font, &self.text, self.size, false);
        } else {
            surface.draw_glyphs(start, &self.glyphs, font, &self.text, self.size, false);
        }
        if outlined {
            surface.set_stroke(None);
        }
    }
}

/// Takes out the glyphs without text, which would tear words apart when text is copied. They come
/// with the place of the first one.
fn apart(glyphs: Vec<Glyph>) -> (Vec<Glyph>, f32, Vec<Glyph>) {
    let (mut letters, mut added): (Vec<Glyph>, Vec<Glyph>) = (vec![], vec![]);
    let (mut first, mut gap) = (0.0, 0.0);
    for glyph in glyphs {
        if glyph.text.is_empty() {
            *added.last_mut().map_or(&mut first, |g| &mut g.advance) = gap;
            gap = 0.0;
            added.push(glyph);
        } else {
            gap += glyph.advance;
            letters.push(glyph);
        }
    }
    (letters, first, added)
}

fn draw_line(surface: &mut Surface, line: &Line, left: f32, y: f32, fonts: &Fonts) {
    let mut done: Vec<Stretch> = vec![];
    let mut open: Option<Stretch> = None;
    let mut end = 0.0;
    for span in &line.spans {
        let gap = span.x - end;
        if gap > 0.01 && !span.spaced {
            done.extend(open.take());
        }
        if let Some(s) = open.as_mut().filter(|_| gap > 0.01) {
            let at = s.write(" ");
            let id = fonts.metrics(s.face).space_glyph;
            s.push(Glyph { id, text: at..at + 1, advance: gap / s.size, dx: 0.0, dy: 0.0 });
        }
        let mut x = left + span.x;
        let base = y - span.rise;
        for run in &span.word.runs {
            let bytes = run
                .glyphs
                .iter()
                .map(|g| g.text.start)
                .min()
                .zip(run.glyphs.iter().map(|g| g.text.end).max());
            let Some((from, to)) = bytes else { continue };
            let size = span.kind.size * run.scale;
            let fits = |s: &Stretch| Some(s.face) == run.face && s.size == size && s.y == base;
            if open.as_ref().is_some_and(|s| !fits(s)) {
                done.extend(open.take());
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
                y: base,
                face,
                size,
                text: String::new(),
                glyphs: vec![],
                rest: 0.0,
            });
            let at = s.write(&span.word.text[from as usize..to as usize]);
            for (n, g) in run.glyphs.iter().enumerate() {
                let bytes = match face.family {
                    // Programs that copy text take the parts of a syllable for words of their own.
                    Family::Devanagari => from..to,
                    Family::Naskh if is_added(&run.glyphs, n) => g.text.start..g.text.start,
                    _ => g.text.clone(),
                };
                let text = bytes.start - from + at..bytes.end - from + at;
                let advance = g.advance / run.scale + span.track / size;
                s.push(Glyph { text, advance, dx: g.dx / run.scale, dy: g.dy / run.scale, ..*g });
                x += advance * size;
            }
        }
        end = span.x + span.width;
    }
    done.extend(open);
    if line.left {
        // Programs that copy text often take it in the order of the file.
        done.reverse();
    }
    done.into_iter().for_each(|s| s.draw(surface, fonts));

    for (wanted, height) in [(Span::underlined as fn(&Span) -> bool, -0.14), (Span::struck, 0.22)] {
        for group in line.spans.chunk_by(|a, b| wanted(a) && wanted(b)).filter(|g| wanted(&g[0])) {
            let (first, last) = (&group[0], &group[group.len() - 1]);
            let size = first.kind.size;
            let width = last.x + last.width - first.x;
            bar(surface, left + first.x, y - height * size, width, size * 0.05);
        }
    }
}

/// The dots and vowels of an Arabic letter are glyphs without a width of their own. The body of
/// the letter stands for all of it when text is copied.
fn is_added(glyphs: &[Glyph], n: usize) -> bool {
    let same = |g: &&Glyph| g.text == glyphs[n].text;
    let (before, after) = (glyphs[..n].iter().rev(), glyphs[n + 1..].iter());
    glyphs[n].advance == 0.0 && before.take_while(same).chain(after.take_while(same)).any(|g| g.advance > 0.0)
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
