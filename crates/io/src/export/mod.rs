//! Writing the finished book.

mod docx;
mod epub;
mod pdf;
mod plain;

pub use docx::{DocxStyle, docx};
pub use epub::epub;
pub use pdf::{PaperSize, PdfOptions, PdfTheme, Spot, Unprintable, pdf, unprintable};
pub use plain::{markdown, text};

use crate::{IoError, edition::Edition};
use loom_core::{AssetId, Book, Format, Language, Para};
use std::{
    borrow::Cow,
    io::{Cursor, Write},
};
use zip::{CompressionMethod, DateTime, ZipWriter, write::SimpleFileOptions};

/// Text for XML, without the characters XML does not allow.
fn escape(s: &str) -> Cow<'_, str> {
    let bad = |c: char| (c.is_control() && c != '\t' && c != '\n') || matches!(c, '\u{FFFE}' | '\u{FFFF}');
    if s.contains(bad) { quick_xml::escape::escape(s.replace(bad, "")) } else { quick_xml::escape::escape(s) }
}

/// The text in stretches of equal format. Highlights and comments are working notes of the
/// author; without `notes` they are dropped.
fn runs(p: &Para, notes: bool) -> Vec<(Format, &str)> {
    let mut out: Vec<(Format, std::ops::Range<usize>)> = vec![];
    for (range, format) in p.segments() {
        let format = if notes { format } else { Format { style: format.style, ..Format::default() } };
        match out.last_mut() {
            Some((f, r)) if *f == format => r.end = range.end,
            _ => out.push((format, range)),
        }
    }
    out.into_iter().map(|(f, r)| (f, &p.text[r])).collect()
}

/// The title of the book for places that cannot stay empty.
fn title_of(edition: &Edition) -> &str {
    match (edition.info.title.trim(), edition.language) {
        ("", Language::Turkish) => "Adsız",
        ("", _) => "Untitled",
        (title, _) => title,
    }
}

struct Picture<'a> {
    bytes: &'a [u8],
    jpeg: bool,
    width: u32,
    height: u32,
}

/// An image of the book, judged by its content. `None` if it is missing or damaged.
fn picture(book: &Book, id: AssetId) -> Option<Picture<'_>> {
    let bytes = &*book.assets.get(&id)?.bytes;
    let format = image::guess_format(bytes).ok()?;
    let jpeg = match format {
        image::ImageFormat::Jpeg => true,
        image::ImageFormat::Png => false,
        _ => return None,
    };
    let (width, height) =
        image::ImageReader::with_format(Cursor::new(bytes), format).into_dimensions().ok()?;
    (width > 0 && height > 0).then_some(Picture { bytes, jpeg, width, height })
}

type Parts<'a> = Vec<(String, Cow<'a, [u8]>)>;

/// Packs the parts in the given order, always with the same date. Images and the `mimetype`
/// of an EPUB are stored as they are.
fn pack(parts: &Parts) -> Result<Vec<u8>, IoError> {
    let failed = |e: &dyn std::fmt::Display| IoError::Failed(e.to_string());
    let mut zip = ZipWriter::new(Cursor::new(vec![]));
    for (name, bytes) in parts {
        let stored = name == "mimetype" || name.ends_with(".png") || name.ends_with(".jpg");
        let method = if stored { CompressionMethod::Stored } else { CompressionMethod::Deflated };
        let options =
            SimpleFileOptions::default().compression_method(method).last_modified_time(DateTime::default());
        zip.start_file(name.as_str(), options).map_err(|e| failed(&e))?;
        zip.write_all(bytes).map_err(|e| failed(&e))?;
    }
    Ok(zip.finish().map_err(|e| failed(&e))?.into_inner())
}
