//! What the book can become, the measures of its pages, the name of the file, and writing it.

use crate::{
    fonts,
    i18n::{tr, tr_in},
    icons,
};
use loom_core::{Book, Language, NodeId, Para};
use loom_io::{
    Edition, IoError,
    export::{
        self, DocxStyle, PdfOptions, PdfTheme,
        measures::{self, Leaf, Letters},
    },
};
use std::{
    fs::{self, OpenOptions},
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Format {
    #[default]
    Manuscript,
    Reading,
    Epub,
    Pdf,
    Markdown,
    Text,
    /// An encrypted copy to work on, made by `for_editor`.
    Editor,
}

impl Format {
    /// What goes out as a finished file.
    pub const ALL: [Format; 6] =
        [Self::Manuscript, Self::Reading, Self::Epub, Self::Pdf, Self::Markdown, Self::Text];

    pub fn icon(self) -> &'static str {
        match self {
            Self::Manuscript => icons::FILE_TEXT,
            Self::Reading => icons::BOOK_OPEN,
            Self::Epub => icons::TABLET_SMARTPHONE,
            Self::Pdf => icons::PRINTER,
            Self::Markdown => icons::HEADING,
            Self::Text => icons::ALIGN_JUSTIFY,
            Self::Editor => icons::LOCK,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Manuscript => tr("Word manuscript for agents and editors"),
            Self::Reading => tr("Word document for reading"),
            Self::Epub => tr("E-book (EPUB)"),
            Self::Pdf => tr("Print book (PDF)"),
            Self::Markdown => tr("Markdown"),
            Self::Text => tr("Plain text"),
            Self::Editor => tr("For an editor"),
        }
    }
    pub fn purpose(self) -> &'static str {
        match self {
            Self::Manuscript => tr("The standard layout they ask for"),
            Self::Reading => tr("For first readers, to print or comment"),
            Self::Epub => tr("For Kindle, Kobo, Apple Books"),
            Self::Pdf => tr("Pages ready for the printer"),
            Self::Markdown => tr("For websites and other writing apps"),
            Self::Text => tr("Only the words, readable anywhere"),
            Self::Editor => tr(
                "An encrypted copy to correct in StoryLoom. The changes come back to you, to accept or reject.",
            ),
        }
    }
    /// What the author gets, in a sentence or two.
    pub fn details(self) -> &'static str {
        match self {
            Self::Manuscript => tr(
                "Times New Roman 12, double spacing, your contact details and the word count on page one, name and page number on every page. The copyright page and the contents are left out: only a finished book has them.",
            ),
            Self::Reading => {
                tr("Looks like a book: single spacing, a title page, and contents to click through.")
            }
            Self::Epub => tr(
                "One file for all e-readers and shops, with your cover, contents and the pages around the story.",
            ),
            Self::Pdf => tr(
                "Mirrored margins, chapters on right-hand pages, page numbers and hyphenation. All fonts are inside the file.",
            ),
            Self::Markdown => {
                tr("Simple text with # for headings and * for italics. Comments and highlights stay here.")
            }
            Self::Text => tr("No formatting at all, with an empty line between paragraphs."),
            Self::Editor => tr(
                "Your editor corrects the text in StoryLoom, and every change is marked. Back in your book, you accept or reject each one.",
            ),
        }
    }
    pub fn action(self) -> &'static str {
        match self {
            Self::Manuscript | Self::Reading => tr("Save Word document…"),
            Self::Epub => tr("Save e-book…"),
            Self::Pdf => tr("Save PDF…"),
            Self::Markdown => tr("Save Markdown…"),
            Self::Text => tr("Save text…"),
            Self::Editor => tr("Save the copy…"),
        }
    }
    pub fn extension(self) -> &'static str {
        match self {
            Self::Manuscript | Self::Reading => "docx",
            Self::Epub => "epub",
            Self::Pdf => "pdf",
            Self::Markdown => "md",
            Self::Text => "txt",
            Self::Editor => "loomedit",
        }
    }
    /// Comments of the author go into the file.
    pub fn has_comments(self) -> bool {
        matches!(self, Self::Manuscript | Self::Reading)
    }

    /// The content of the file.
    pub fn make(self, book: &Book, volume: NodeId, pdf: &PdfOptions) -> Result<Vec<u8>, IoError> {
        match self {
            Self::Manuscript => export::docx(book, volume, DocxStyle::Manuscript),
            Self::Reading => export::docx(book, volume, DocxStyle::Reading),
            Self::Epub => {
                export::epub(book, volume, &jiff::Timestamp::now().strftime("%Y-%m-%dT%H:%M:%SZ").to_string())
            }
            Self::Pdf => export::pdf(book, volume, pdf, &fonts::for_print()),
            Self::Markdown => Ok(export::markdown(book, volume).into_bytes()),
            Self::Text => Ok(export::text(book, volume).into_bytes()),
            Self::Editor => Err(IoError::Failed("it is written by for_editor".into())),
        }
    }

    /// The name offered for the file: "Tuz Yolu.epub". Agents get the author's name with it.
    pub fn file_name(self, book: &Book, volume: NodeId) -> String {
        let info = &book.volume(volume).info;
        let title = match clean(&info.title) {
            t if !t.is_empty() => t,
            _ => tr_in(book.language, "Untitled##name of a file with a book").into(),
        };
        let author = clean(&info.author);
        let name = match self {
            Self::Manuscript if !author.is_empty() => format!("{author} - {title}"),
            _ => title,
        };
        format!("{}.{}", shorten(&name, 180), self.extension())
    }
    /// The chosen path with the right ending. A name the author did not see is never one that
    /// exists already.
    pub fn path(self, chosen: PathBuf) -> PathBuf {
        if chosen.extension().is_some_and(|e| e.eq_ignore_ascii_case(self.extension())) {
            return chosen;
        }
        let name = chosen.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let with = |s: &str| chosen.with_file_name(format!("{name}{s}.{}", self.extension()));
        let mut path = with("");
        let mut n = 2;
        while path.exists() {
            path = with(&format!(" {n}"));
            n += 1;
        }
        path
    }
}

/// A title as part of a file name that every system accepts.
fn clean(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            ':' => out.push_str(" - "),
            '/' | '\\' | '|' => out.push('-'),
            '*' | '?' | '"' | '<' | '>' => {}
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let out = out.trim_matches(|c: char| c == '.' || c == '-' || c.is_whitespace());
    // Names that Windows keeps for devices, also with an ending: "Con.epub".
    let device = out.split('.').next().unwrap_or_default().trim().to_ascii_uppercase();
    let numbered = |p: &str| device.strip_prefix(p).is_some_and(|n| n.len() == 1 && n != "0");
    if ["CON", "PRN", "AUX", "NUL"].contains(&device.as_str()) || numbered("COM") || numbered("LPT") {
        return format!("_{out}");
    }
    out.into()
}

/// File names have at most 255 bytes.
fn shorten(s: &str, bytes: usize) -> &str {
    if s.len() <= bytes {
        return s;
    }
    let cut = &s[..s.floor_char_boundary(bytes)];
    cut.rsplit_once(' ').map_or(cut, |(words, _)| words).trim_end_matches([' ', '.', '-'])
}

/// Writes beside the target first and then takes its place, so that an older file survives
/// everything that can go wrong.
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if path.is_dir() {
        return Err(ErrorKind::IsADirectory.into());
    }
    let temp = path.with_file_name(format!(".storyloom-{}.saving", std::process::id()));
    _ = fs::remove_file(&temp);
    let written = OpenOptions::new().write(true).create_new(true).open(&temp).and_then(|mut file| {
        file.write_all(bytes)?;
        file.sync_all()
    });
    let done = written.and_then(|()| fs::rename(&temp, path));
    if done.is_err() {
        _ = fs::remove_file(&temp);
    }
    done
}

/// Why a file could not be written, for the author.
pub fn reason(e: &io::Error) -> String {
    match e.kind() {
        ErrorKind::PermissionDenied => {
            tr("The file is open in another program, or this folder cannot be changed. Close it or choose another folder.").into()
        }
        ErrorKind::ReadOnlyFilesystem => tr("This disk is read-only. Choose another folder.").into(),
        ErrorKind::NotFound => tr("The folder does not exist any more. Choose another one.").into(),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => tr("The disk is full. Make some room or choose another one.").into(),
        ErrorKind::IsADirectory => tr("There is a folder with this name already. Choose another name.").into(),
        // Windows: another program holds the file.
        _ if cfg!(windows) && matches!(e.raw_os_error(), Some(32 | 33)) => {
            tr("The file is open in another program. Close it there and try again.").into()
        }
        _ => tr!("The computer says: {reason}", reason = e),
    }
}

/// Why the content of a file could not be made, for the author.
pub fn problem(e: &IoError) -> String {
    match e {
        IoError::MissingPicture => {
            tr("A picture is missing in the book. Take it out of the text or add it again.").into()
        }
        IoError::BadPicture { name, .. } => tr!(
            "The picture “{name}” cannot be printed. Put a smaller copy or another file in its place.",
            name = name
        ),
        IoError::Failed(_) => tr("Something went wrong inside the program. Your book is safe.").into(),
    }
}

/// The number of pages as written at the start of our own PDF files.
pub fn pages(pdf: &[u8]) -> Option<usize> {
    const MARK: &[u8] = b"/Type/Pages/Count ";
    let head = &pdf[..pdf.len().min(4096)];
    let at = head.windows(MARK.len()).position(|w| w == MARK)? + MARK.len();
    let digits: String = head[at..].iter().map(|b| *b as char).take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

#[derive(Clone, Copy)]
pub struct Kind {
    pub garamond: bool,
    pub size: f32,
    pub weight: f32,
    pub italic: bool,
    /// Capitals, with this much room between them.
    pub caps: Option<f32>,
}
impl Kind {
    pub fn scaled(self, by: f32) -> Self {
        Self { size: self.size * by, ..self }
    }
    pub fn italic(self) -> Self {
        Self { italic: true, ..self }
    }
    pub fn caps(self, track: f32) -> Self {
        Self { caps: Some(track), ..self }
    }
}

/// How a page is set. The measures are those of the exporters.
pub struct Look {
    pub leaf: Leaf,
    pub body: Kind,
    pub number: Kind,
    pub title: Kind,
    pub running_head: Kind,
    pub folio: Kind,
    /// Number and title on one line, like in the Word files.
    pub joined: bool,
    pub centred: bool,
    pub justified: bool,
    /// Of the first line of a paragraph, in em.
    pub indent: f32,
    /// Lines above the head of a chapter, and the line its text starts at.
    pub above: usize,
    pub text_at: usize,
    pub ornament: &'static str,
    /// "Aydın / TUZ YOLU / 2" above every page.
    pub manuscript: bool,
    /// The design of a printed book; its pages lie side by side.
    pub print: Option<PdfTheme>,
}

impl Look {
    pub fn of(format: Format, pdf: &PdfOptions, edition: &Edition) -> Option<Self> {
        let language = edition.language;
        let plain = |garamond, size| Kind { garamond, size, weight: 400.0, italic: false, caps: None };
        let word = |(leaf, ornament): (Leaf, _), body: Kind, title: Kind, above: f32| Self {
            leaf,
            body,
            number: title,
            title,
            running_head: body,
            folio: body,
            joined: true,
            centred: true,
            justified: true,
            indent: 1.62,
            above: (above / leaf.leading) as usize,
            text_at: ((above + 24.0) / leaf.leading) as usize + 2,
            ornament,
            manuscript: false,
            print: None,
        };
        Some(match format {
            Format::Manuscript => {
                let body = plain(true, 12.6);
                let page = measures::word(language, DocxStyle::Manuscript);
                Self { justified: false, indent: 2.86, manuscript: true, ..word(page, body, body, 180.0) }
            }
            Format::Reading => {
                let body = plain(false, 10.0);
                word(measures::word(language, DocxStyle::Reading), body, body.scaled(1.62), 75.0)
            }
            // A reader for ebooks has a page of its own; this is a common one.
            Format::Epub => {
                let (width, height, margin, leading) = (330.0, 470.0, 26.0, 17.4);
                let body = plain(false, 12.0);
                let leaf = Leaf {
                    width,
                    height,
                    inner: margin,
                    outer: margin,
                    first: margin + body.size,
                    leading,
                    lines: ((height - 2.0 * margin) / leading) as usize,
                };
                Self {
                    joined: false,
                    number: body.scaled(1.04).caps(0.08),
                    indent: 1.4,
                    ..word((leaf, "* * *"), body, body.scaled(1.6), 52.0)
                }
            }
            Format::Pdf => Self::print(edition, pdf)?,
            Format::Markdown | Format::Text | Format::Editor => return None,
        })
    }

    fn print(edition: &Edition, o: &PdfOptions) -> Option<Self> {
        let print = measures::print(edition, o)?;
        let garamond = o.theme != PdfTheme::Modern;
        let kind = |l: Letters| Kind {
            garamond,
            size: l.size,
            weight: if l.bold { 700.0 } else { 400.0 },
            italic: l.italic,
            caps: l.capitals,
        };
        let leaf = print.leaf;
        Some(Self {
            leaf,
            body: kind(print.body),
            number: kind(print.number),
            title: kind(print.title),
            running_head: kind(print.running_head),
            folio: kind(print.folio),
            joined: false,
            centred: print.centred,
            justified: true,
            indent: 0.0,
            above: leaf.lines / 5,
            text_at: (leaf.lines as f32 * 0.4) as usize,
            ornament: match o.theme {
                PdfTheme::Classic => "❦",
                PdfTheme::Modern => "",
                PdfTheme::Romantic => "❧",
            },
            manuscript: false,
            print: Some(o.theme),
        })
    }
    pub fn measure(&self) -> f32 {
        self.leaf.width - self.leaf.inner - self.leaf.outer
    }
    /// How far the first line of a paragraph moves in, in points. `after` is one that follows
    /// another, not a heading or a break.
    pub fn first_line(&self, language: Language, para: &Para, after: bool) -> f32 {
        let em = match self.print {
            Some(_) => measures::print_indent(language, para, after),
            None => measures::indent_of(language, para, after, self.indent),
        };
        em * self.body.size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(title: &str, author: &str, format: Format) -> String {
        let book = Book::new(title, author, Language::Turkish);
        format.file_name(&book, book.first())
    }

    #[test]
    fn file_names_keep_turkish_letters_and_lose_forbidden_signs() {
        assert_eq!(named("Şule'nin Ağıdı", "", Format::Epub), "Şule'nin Ağıdı.epub");
        assert_eq!(named("Kış: 1/2 <Işık?>", "", Format::Pdf), "Kış - 1-2 Işık.pdf");
        assert_eq!(named(" \"Ne?\" \n\\ ... ", "", Format::Text), "Ne.txt");
        assert_eq!(named("Tuz Yolu", "Defne Aydın", Format::Manuscript), "Defne Aydın - Tuz Yolu.docx");
        assert_eq!(named("Tuz Yolu", "Defne Aydın", Format::Reading), "Tuz Yolu.docx");
        assert_eq!(named("???", " ", Format::Manuscript), "Adsız.docx");
        let english = Book::new("", "", Language::EnglishUs);
        assert_eq!(Format::Markdown.file_name(&english, english.first()), "Untitled.md");
        assert_eq!(named("Con", "", Format::Pdf), "_Con.pdf");
        assert_eq!(named("Contact", "", Format::Pdf), "Contact.pdf");
    }

    #[test]
    fn long_titles_fit_on_every_disk() {
        let name = named(&"Çok uzun ".repeat(80), &"ğ".repeat(300), Format::Manuscript);
        assert!(name.len() <= 200 && name.ends_with(".docx"), "{name}");
        let name = named(&"Çok uzun ".repeat(80), "", Format::Manuscript);
        assert!(name.len() > 150 && (name.ends_with("Çok.docx") || name.ends_with("uzun.docx")), "{name}");
    }

    #[test]
    fn a_missing_ending_is_added_without_replacing_anything() {
        let dir = tempfile::tempdir().unwrap();
        let at = |s: &str| dir.path().join(s);
        assert_eq!(Format::Pdf.path(at("a.PDF")), at("a.PDF"));
        assert_eq!(Format::Pdf.path(at("Vol. 2")), at("Vol. 2.pdf"));
        fs::write(at("Vol. 2.pdf"), "old").unwrap();
        assert_eq!(Format::Pdf.path(at("Vol. 2")), at("Vol. 2 2.pdf"));
    }

    #[test]
    fn a_failed_write_leaves_everything_as_it_was() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Işık.pdf");
        write(&path, b"old").unwrap();
        write(&path, b"new").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");

        let folder = dir.path().join("folder.pdf");
        fs::create_dir(&folder).unwrap();
        assert_eq!(write(&folder, b"x").unwrap_err().kind(), ErrorKind::IsADirectory);
        let gone = write(&dir.path().join("gone/a.pdf"), b"x").unwrap_err();
        assert!(reason(&gone).contains("does not exist"));
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2, "nothing is left behind");
    }

    #[test]
    fn what_goes_wrong_is_said_in_sentences() {
        assert!(problem(&IoError::MissingPicture).starts_with("A picture is missing in the book."));
        let bad = IoError::BadPicture { name: "map.png".into(), why: "unexpected end".into() };
        assert!(problem(&bad).starts_with("The picture “map.png” cannot be printed."));
        for e in [bad, IoError::Failed("unexpected end".into())] {
            assert!(!problem(&e).contains("unexpected"), "what a library says is in English");
        }
    }

    #[test]
    fn every_format_makes_a_file() {
        let book = crate::sample::book();
        for format in Format::ALL {
            let bytes = format.make(&book, book.first(), &PdfOptions::default()).unwrap();
            assert!(!bytes.is_empty());
            assert_eq!(pages(&bytes).is_some_and(|n| n > 8), format == Format::Pdf);
        }
    }
}
