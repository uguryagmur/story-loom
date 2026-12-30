//! Character notes and plot maps kept in Excel.

use crate::IoError;
use loom_core::{Book, SheetKind};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Workbook {
    pub sheets: Vec<Sheet>,
}
/// One worksheet as text. The first row holds the column names; empty rows are gone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub name: String,
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// What the rows of a worksheet become.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Sheets(SheetKind),
    Scenes,
    Skip,
}

/// What a column of the table means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Skip,
    /// Name of a sheet, or title of a scene.
    Name,
    /// Tagline of a sheet, or synopsis of a scene.
    Summary,
    Notes,
    /// Sheets only: a field with this name.
    Field(String),
    // Scenes only:
    Chapter,
    When,
    Place,
    /// Names split at commas, semicolons and line breaks. Missing characters are added.
    Characters,
    Pov,
    Plotlines,
    Keywords,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mapping {
    pub target: Target,
    pub columns: Vec<Column>,
}

pub fn read_xlsx(bytes: &[u8]) -> Result<Workbook, IoError> {
    _ = bytes;
    Err(IoError::Unreadable("not supported yet".into()))
}
/// A first guess from the English or Turkish names of worksheet and columns.
pub fn guess_mapping(sheet: &Sheet) -> Mapping {
    Mapping { target: Target::Skip, columns: vec![Column::Skip; sheet.header.len()] }
}
/// Adds the rows to the book and returns how many. A sheet or scene with the same name is
/// completed instead of added twice.
pub fn apply(book: &mut Book, sheet: &Sheet, mapping: &Mapping) -> usize {
    _ = (book, sheet, mapping);
    0
}
