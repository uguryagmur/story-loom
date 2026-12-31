//! Writing the finished book.

mod docx;
mod epub;
pub mod measures;
mod pdf;
mod plain;

pub use docx::{DocxStyle, docx};
pub use epub::epub;
pub use pdf::{PaperSize, PdfOptions, PdfTheme, Spot, Unprintable, pdf, unprintable};
pub use plain::{markdown, text};

use crate::{IoError, edition::Edition, words::words};
use loom_core::{AssetId, Book, Format, Language, NOTE, Para, ParaKind, Screen, Script, lang};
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

/// The paragraph as it is printed: some lines of a screenplay are in capitals.
fn printed(language: Language, p: &Para) -> Cow<'_, Para> {
    if !matches!(p.kind, ParaKind::Screen(Screen::Scene | Screen::Character | Screen::Transition)) {
        return Cow::Borrowed(p);
    }
    let mut out = p.like();
    let mut notes = p.notes.iter();
    for (range, format) in p.segments() {
        for (i, part) in p.text[range].split(NOTE).enumerate() {
            if i > 0
                && let Some(note) = notes.next()
            {
                out.push_note(note.clone(), format);
            }
            out.push(&lang::upper(language, part), format);
        }
    }
    Cow::Owned(out)
}

/// The words of a paragraph without the signs of its footnotes.
fn bare(p: &Para) -> String {
    p.text.replace(NOTE, "").trim().into()
}

/// Whether long words are divided at the end of a line.
fn hyphenated(language: Language) -> bool {
    matches!(language.script(), Script::Latin | Script::Cyrillic | Script::Greek)
        && language != Language::Vietnamese
}

/// Whether type for emphasis and ornament leans in this script.
fn slanted(language: Language) -> bool {
    matches!(language.script(), Script::Latin | Script::Cyrillic | Script::Greek)
}

/// Chinese and Japanese indent every paragraph by whole characters, also the first of a chapter.
fn indent(language: Language) -> Option<u32> {
    match language.script() {
        Script::Japanese => Some(1),
        Script::Chinese => Some(2),
        _ => None,
    }
}

/// Whether a paragraph has no indent. `first` is one after a heading or a break.
fn flush(language: Language, p: &Para, first: bool) -> bool {
    match language.script() {
        // Speech starts at the edge; a wide space is an indent the author typed.
        Script::Japanese => p.text.starts_with(['\u{3000}', '「', '『', '（']),
        Script::Chinese => p.text.starts_with('\u{3000}'),
        _ => first,
    }
}

/// Whether a name starts with the family, so that lists and headers show it as it is.
fn family_first(language: Language) -> bool {
    matches!(language.script(), Script::Hangul | Script::Japanese | Script::Chinese)
        || language == Language::Vietnamese
}

/// The title of the book for places that cannot stay empty.
fn title_of(edition: &Edition) -> &str {
    match edition.info.title.trim() {
        "" => words(edition.language).untitled,
        title => title,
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
