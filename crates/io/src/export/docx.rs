use crate::IoError;
use loom_core::Book;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DocxStyle {
    /// Standard manuscript format for agents and editors: Times New Roman 12, double spacing,
    /// contact details and word count on page one, "Surname / TITLE / page" in the header.
    #[default]
    Manuscript,
    /// Looks like a book: serif, single spacing, title page and contents.
    Reading,
}

pub fn docx(book: &Book, style: DocxStyle) -> Result<Vec<u8>, IoError> {
    _ = (book, style);
    Err(IoError::Failed("not supported yet".into()))
}
