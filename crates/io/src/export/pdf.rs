mod bidi;
mod breaks;
mod design;
mod draw;
mod flow;
mod fonts;
mod hyphen;
mod layout;
mod line;
mod para;
mod picture;
mod screen;
mod script;
mod signs;
mod table;
mod text;
mod word;

pub use signs::{Spot, Unprintable, unprintable};

use crate::{Edition, FontFile, IoError};
use loom_core::{Book, NodeId};

/// Width and height in points (1/72 inch).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaperSize {
    pub name: &'static str,
    pub width: f32,
    pub height: f32,
}
impl PaperSize {
    pub const ALL: [PaperSize; 7] = [
        PaperSize { name: "5 × 8 in", width: 360.0, height: 576.0 },
        PaperSize { name: "5.5 × 8.5 in", width: 396.0, height: 612.0 },
        PaperSize { name: "6 × 9 in", width: 432.0, height: 648.0 },
        PaperSize { name: "Pocket 4.25 × 6.87 in", width: 306.0, height: 494.64 },
        PaperSize { name: "13.5 × 21 cm", width: 382.68, height: 595.28 },
        PaperSize { name: "A5", width: 419.53, height: 595.28 },
        PaperSize { name: "A4", width: 595.28, height: 841.89 },
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PdfTheme {
    /// EB Garamond, centred headings, ornaments.
    #[default]
    Classic,
    /// Literata, headings to the left, thin rules.
    Modern,
    /// EB Garamond Italic headings, drop capitals.
    Romantic,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PdfOptions {
    pub paper: PaperSize,
    pub theme: PdfTheme,
    pub font_size: f32,
}
impl Default for PdfOptions {
    fn default() -> Self {
        Self { paper: PaperSize::ALL[1], theme: PdfTheme::Classic, font_size: 11.0 }
    }
}

/// A print-ready book: mirrored margins, chapters on right-hand pages (in Arabic left-hand ones),
/// page numbers, running heads, footnotes, hyphenation in the language of the book, embedded fonts.
///
/// `fonts` are those of the computer for Chinese, Japanese and Korean; the program has all others.
pub fn pdf(
    book: &Book,
    volume: NodeId,
    options: &PdfOptions,
    fonts: &[FontFile],
) -> Result<Vec<u8>, IoError> {
    let edition = Edition::of(book, volume);
    let design = design::Design::new(options, edition.language)?;
    let fonts = fonts::Fonts::new(edition.language, fonts)
        .ok_or_else(|| IoError::Failed("the fonts of the program are damaged".into()))?;
    let layout = layout::lay_out(book, &edition, &design, &fonts)?;
    draw::write(layout, &fonts, &edition.info)
}
