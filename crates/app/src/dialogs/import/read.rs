//! From a file to its content, with messages the author understands.

use super::{manuscript::Plan, table::Tables};
use crate::i18n::{number, tr};
use loom_core::lang;
use loom_io::{IoError, import};
use std::{fs, io::ErrorKind, path::Path};

/// The endings the file dialog offers.
pub const ENDINGS: [&str; 5] = ["docx", "xlsx", "md", "markdown", "txt"];
/// Far more than any novel with its pictures.
const MAX_BYTES: u64 = 400 << 20;

/// What was found in a file.
pub enum Found {
    Manuscript(Box<Plan>),
    Tables(Box<Tables>),
}

pub fn read(path: &Path) -> Result<Found, String> {
    let ending = path.extension().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
    if path.is_dir() {
        return Err(tr("This is a folder. Please choose a single file.").into());
    }
    if !ENDINGS.contains(&ending.as_str()) {
        return Err(other_kind(&ending).into());
    }
    let size = fs::metadata(path).map_err(|e| reason(&e))?.len();
    if size > MAX_BYTES {
        let size = number((size >> 20) as usize);
        return Err(tr!("The file is far too big: {size} MB. Please divide it first.", size = size));
    }
    let bytes = fs::read(path).map_err(|e| reason(&e))?;
    let manuscript = match ending.as_str() {
        "xlsx" => {
            let tables = Tables::new(import::read_xlsx(&bytes).map_err(|e| explain(&e))?);
            if tables.is_empty() {
                return Err(tr("There is nothing in the tables of this file.").into());
            }
            return Ok(Found::Tables(Box::new(tables)));
        }
        "docx" => import::read_docx(&bytes).map_err(|e| explain(&e))?,
        "txt" => import::read_text(&bytes),
        _ => match str::from_utf8(&bytes) {
            Ok(s) => import::read_markdown(s),
            Err(_) => {
                return Err(tr("The letters of this file are stored in an old way. Save it again as “UTF-8” in your text editor.").into());
            }
        },
    };
    if manuscript.chapters.is_empty() {
        return Err(tr("There is no text in this file.").into());
    }
    let file = lang::stem(path).replace('_', " ");
    Ok(Found::Manuscript(Box::new(Plan::new(manuscript, &file))))
}

fn other_kind(ending: &str) -> &'static str {
    match ending {
        "doc" | "rtf" | "odt" | "pages" | "docm" | "dotx" => {
            tr("Please open it in the program it was made with and save it as a Word document (.docx).")
        }
        "xls" | "ods" | "numbers" | "csv" | "xlsm" => {
            tr("Please open it in the program it was made with and save it as an Excel workbook (.xlsx).")
        }
        "pdf" => tr(
            "A PDF is made of finished pages, so chapters cannot be read from it. Please look for the Word document it was made from.",
        ),
        _ => tr("StoryLoom reads Word (.docx), Excel (.xlsx), Markdown and text files."),
    }
}

fn reason(e: &std::io::Error) -> String {
    match e.kind() {
        ErrorKind::NotFound => tr("The file is not there any more.").into(),
        ErrorKind::PermissionDenied => {
            tr("The file may not be read. If it is open in another program, close it there first.").into()
        }
        _ => tr!("The computer says: {reason}", reason = e),
    }
}

/// The reason as a sentence, without what only a programmer needs. `loom_io` says it in English.
fn explain(e: &IoError) -> String {
    let (IoError::Unreadable(why) | IoError::Failed(why)) = e;
    let word = why.contains("Word");
    if why.starts_with("it is damaged") {
        tr("The file is damaged. Try to open it in Word or Excel and save it again under a new name.").into()
    } else if why.starts_with("it has a password") {
        match word {
            true => tr("The file has a password or was saved by a very old version of Word. Please save it again as a Word document (.docx) without a password."),
            false => tr("The file has a password or was saved by a very old version of Excel. Please save it again as an Excel workbook (.xlsx) without a password."),
        }
        .into()
    } else if why.starts_with("it is not a") {
        match word {
            true => tr("It is not a Word (.docx) file."),
            false => tr("It is not an Excel (.xlsx) file."),
        }
        .into()
    } else if why.starts_with("it is far too big") {
        tr("The file is far too big. Please divide it first.").into()
    } else {
        tr!("The file could not be read: {reason}", reason = why)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(name: &str, bytes: &[u8]) -> String {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        fs::write(&path, bytes).unwrap();
        read(&path).err().unwrap_or_default()
    }

    #[test]
    fn every_problem_has_its_own_words() {
        assert!(message("eski.doc", b"x").contains("(.docx)"));
        assert!(message("tablo.xls", b"x").contains("(.xlsx)"));
        assert!(message("roman.PDF", b"x").contains("PDF"));
        assert!(message("roman", b"x").contains("StoryLoom reads"));
        assert_eq!(message("a.docx", b"hello"), "It is not a Word (.docx) file.");
        assert!(message("a.docx", b"PK\x03\x04 broken").starts_with("The file is damaged."));
        assert!(message("a.xlsx", &[0xD0, 0xCF, 0x11, 0xE0]).contains("password"));
        assert_eq!(message("a.txt", b" \n"), "There is no text in this file.");
        assert!(message("a.md", &[b'a', 0xFE]).contains("UTF-8"));
        assert!(read(Path::new("/gone/a.txt")).err().unwrap().contains("not there"));
        assert!(read(&std::env::temp_dir()).err().unwrap().contains("folder"));
        assert_eq!(message("ROMAN.TXT", "Işık söndü.".as_bytes()), "");
    }
}
