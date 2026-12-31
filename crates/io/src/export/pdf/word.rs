//! Words as glyphs.

use super::fonts::Face;
use krilla::text::GlyphId;
use std::ops::Range;

/// A glyph with its measures in em.
#[derive(Clone, Debug)]
pub struct Glyph {
    pub id: u32,
    /// The bytes of the word it stands for.
    pub text: Range<u32>,
    pub advance: f32,
    pub dx: f32,
    pub dy: f32,
}

impl krilla::text::Glyph for Glyph {
    fn glyph_id(&self) -> GlyphId {
        GlyphId::new(self.id)
    }
    fn text_range(&self) -> Range<usize> {
        self.text.start as usize..self.text.end as usize
    }
    fn x_advance(&self, size: f32) -> f32 {
        self.advance * size
    }
    fn x_offset(&self, size: f32) -> f32 {
        self.dx * size
    }
    fn y_offset(&self, size: f32) -> f32 {
        self.dy * size
    }
    fn y_advance(&self, _: f32) -> f32 {
        0.0
    }
    fn location(&self) -> Option<krilla::surface::Location> {
        None
    }
}

/// Glyphs of one font, from left to right.
#[derive(Clone, Debug)]
pub struct Run {
    /// `None` when no font has the character; an empty box is drawn instead.
    pub face: Option<Face>,
    /// The size compared to that of the word. The measures of the glyphs include it.
    pub scale: f32,
    pub glyphs: Vec<Glyph>,
}

/// Letters without a space between them, all in one style. Measures are in em.
#[derive(Clone, Debug, Default)]
pub struct Word {
    pub text: String,
    /// From left to right, also in Arabic.
    pub runs: Vec<Run>,
    /// Written from right to left.
    pub left: bool,
    pub width: f32,
    pub glyphs: usize,
    /// How far the first and last sign may stand out into the margin.
    pub hang: (f32, f32),
}

impl Word {
    /// The signs no font has, drawn as empty boxes.
    pub fn boxes(&self) -> Vec<&str> {
        let missing = self.runs.iter().filter(|r| r.face.is_none()).flat_map(|r| &r.glyphs);
        missing.map(|g| &self.text[g.text.start as usize..g.text.end as usize]).collect()
    }
    /// The width of the text before each of the given bytes, which must be in order. Ligatures
    /// count in proportion.
    pub fn widths_to(&self, bytes: impl Iterator<Item = usize>) -> Vec<f32> {
        if self.left {
            let runs = self.runs.iter().rev();
            along(runs.flat_map(|r| r.glyphs.iter().rev()), bytes)
        } else {
            along(self.runs.iter().flat_map(|r| &r.glyphs), bytes)
        }
    }
}

fn along<'a>(glyphs: impl Iterator<Item = &'a Glyph>, bytes: impl Iterator<Item = usize>) -> Vec<f32> {
    let mut glyphs = glyphs.peekable();
    let mut x = 0.0;
    bytes
        .map(|byte| {
            while let Some(g) = glyphs.next_if(|g| g.text.end as usize <= byte) {
                x += g.advance;
            }
            let part = glyphs.peek().map_or(0.0, |g| {
                let (start, end) = (g.text.start as usize, g.text.end as usize);
                g.advance * byte.saturating_sub(start) as f32 / (end - start).max(1) as f32
            });
            x + part
        })
        .collect()
}
