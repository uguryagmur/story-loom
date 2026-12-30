use crate::IoError;
use loom_core::Book;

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

/// A print-ready book: mirrored margins, chapters on right-hand pages, page numbers, running
/// heads, hyphenation in the language of the book, embedded fonts.
pub fn pdf(book: &Book, options: &PdfOptions) -> Result<Vec<u8>, IoError> {
    _ = (book, options);
    Err(IoError::Failed("not supported yet".into()))
}
