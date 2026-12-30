use crate::IoError;
use loom_core::Book;

/// EPUB 3 that passes the official checker. `now` is the UTC time, `2027-01-31T18:20:00Z`.
pub fn epub(book: &Book, now: &str) -> Result<Vec<u8>, IoError> {
    _ = (book, now);
    Err(IoError::Failed("not supported yet".into()))
}
