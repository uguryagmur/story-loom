//! Files in and out: Word, Excel, Markdown and text come in; Word, EPUB, PDF, Markdown and
//! text go out. Everything works on bytes in memory; the app reads and writes the files.

mod edition;
pub mod export;
pub mod import;
mod words;

pub use edition::{Edition, Section, SectionKind};

#[derive(Debug, thiserror::Error)]
pub enum IoError {
    #[error("this file cannot be read: {0}")]
    Unreadable(String),
    #[error("the file could not be made: {0}")]
    Failed(String),
}
