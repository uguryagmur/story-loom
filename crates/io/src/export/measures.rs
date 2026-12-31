//! What the pages of a file look like, for showing them before the file is made. Everything here
//! comes from the code that makes the file.

use super::{DocxStyle, PdfOptions, docx, flush, indent, pdf};
use crate::Edition;
use loom_core::{Language, Para};

/// Type for the text or a heading. The size is in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Letters {
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    /// In capitals, with this much room after each, in em.
    pub capitals: Option<f32>,
}

/// A page of text, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leaf {
    pub width: f32,
    pub height: f32,
    /// Margins at the spine and at the cut edge.
    pub inner: f32,
    pub outer: f32,
    /// Base line of the first line of text.
    pub first: f32,
    pub leading: f32,
    /// Lines on a full page.
    pub lines: usize,
}

/// The look of a printed book.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Print {
    pub leaf: Leaf,
    pub body: Letters,
    /// "Chapter 3" above the title.
    pub number: Letters,
    pub title: Letters,
    pub running_head: Letters,
    pub folio: Letters,
    pub centred: bool,
}

/// The first page of a manuscript, in the language of the book.
#[derive(Clone, Debug, PartialEq)]
pub struct FrontPage {
    pub contact: String,
    /// "About 81,000 words", or characters. Empty for a book without text.
    pub length: String,
    pub title: String,
    /// "by Defne Aydın", or empty.
    pub author: String,
}

/// The pages of [`pdf()`](super::pdf()). The room at the spine depends on their number, which is estimated here.
/// `None` if the paper or the letters have an impossible size.
pub fn print(edition: &Edition, options: &PdfOptions) -> Option<Print> {
    pdf::measures(edition, options)
}

/// The page of [`docx()`](super::docx()), and what stands between two scenes.
pub fn word(language: Language, style: DocxStyle) -> (Leaf, &'static str) {
    docx::page_of(language, style)
}

pub fn front_page(edition: &Edition) -> FrontPage {
    docx::front(edition)
}

/// "Aydın / TUZ YOLU / ", before the page number of a manuscript.
pub fn running_head(edition: &Edition) -> String {
    docx::running_head(edition)
}

/// How far the first line of a printed paragraph moves in, in em. `after` is one that follows
/// another, not a heading or a break.
pub fn print_indent(language: Language, para: &Para, after: bool) -> f32 {
    pdf::first_line(language, &para.text, after)
}

/// The same for the files of Word and for ebooks. `usual` is the indent of the format, in em.
pub fn indent_of(language: Language, para: &Para, after: bool, usual: f32) -> f32 {
    match indent(language) {
        _ if flush(language, para, !after) => 0.0,
        Some(characters) => characters as f32,
        None => usual,
    }
}
