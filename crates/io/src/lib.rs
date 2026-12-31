//! Files in and out: Word, Excel, Markdown and text come in; Word, EPUB, PDF, Markdown and
//! text go out. Everything works on bytes in memory; the app reads and writes the files.

mod edition;
pub mod export;
pub mod import;
mod words;

pub use edition::{Edition, Section, SectionKind};

/// A font of the computer for Chinese, Japanese or Korean, which the program does not bring along.
#[derive(Clone, Copy)]
pub struct FontFile {
    pub script: loom_core::Script,
    pub serif: bool,
    pub bytes: &'static [u8],
    /// The number of the font in a collection.
    pub index: u32,
}

#[derive(Debug, thiserror::Error)]
pub enum IoError {
    #[error("a picture is missing in the book")]
    MissingPicture,
    #[error("the picture “{name}” cannot be printed: {why}")]
    BadPicture { name: String, why: String },
    #[error("the file could not be made: {0}")]
    Failed(String),
}
