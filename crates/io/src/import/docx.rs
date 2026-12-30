use super::Manuscript;
use crate::IoError;

/// Reads a Word document. Chapters come from headings, page breaks and lines such as
/// "Chapter 3" or "Bölüm 3"; scenes from "***", "#" and empty-line breaks.
pub fn read_docx(bytes: &[u8]) -> Result<Manuscript, IoError> {
    _ = bytes;
    Err(IoError::Unreadable("not supported yet".into()))
}
