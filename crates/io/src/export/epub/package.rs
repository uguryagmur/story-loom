use super::super::{escape, family_first, title_of};
use super::{Epub, cover_file, file, image_file};
use crate::SectionKind;
use loom_core::NodeId;
use std::fmt::Write;

struct Entry {
    heading: String,
    file: String,
    children: Vec<Entry>,
}

impl Epub<'_> {
    pub fn package(&self, now: &str) -> String {
        let info = &self.edition.info;
        let isbn = isbn(&info.isbn);
        let mut o = String::from(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="book-id""#,
        );
        let rtl = self.edition.language.rtl();
        _ = writeln!(o, " xml:lang=\"{}\"{}>", self.code, if rtl { " dir=\"rtl\"" } else { "" });
        o.push_str("<metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n");
        _ = writeln!(o, "<dc:identifier id=\"book-id\">{}</dc:identifier>", escape(&self.id()));
        if isbn.is_some() {
            o.push_str("<meta refines=\"#book-id\" property=\"identifier-type\" scheme=\"onix:codelist5\">15</meta>\n");
        }
        _ = writeln!(o, "<dc:title id=\"title\">{}</dc:title>", escape(title_of(&self.edition)));
        o.push_str("<meta refines=\"#title\" property=\"title-type\">main</meta>\n");
        let subtitle = info.subtitle.trim();
        if !subtitle.is_empty() {
            _ = writeln!(o, "<dc:title id=\"subtitle\">{}</dc:title>", escape(subtitle));
            o.push_str("<meta refines=\"#subtitle\" property=\"title-type\">subtitle</meta>\n");
        }
        let author = info.author.trim();
        if !author.is_empty() {
            _ = writeln!(o, "<dc:creator id=\"author\">{}</dc:creator>", escape(author));
            o.push_str("<meta refines=\"#author\" property=\"role\" scheme=\"marc:relators\">aut</meta>\n");
            if let Some((first, last)) = author.rsplit_once(char::is_whitespace)
                && !family_first(self.edition.language)
            {
                let sorted = format!("{last}, {}", first.trim_end());
                _ = writeln!(o, "<meta refines=\"#author\" property=\"file-as\">{}</meta>", escape(&sorted));
            }
        }
        _ = writeln!(o, "<dc:language>{}</dc:language>", self.code);
        if !info.publisher.trim().is_empty() {
            _ = writeln!(o, "<dc:publisher>{}</dc:publisher>", escape(info.publisher.trim()));
        }
        let (series, position) = series(&info.series);
        if !series.is_empty() {
            let name = escape(series);
            _ = writeln!(o, "<meta property=\"belongs-to-collection\" id=\"series\">{name}</meta>");
            o.push_str("<meta refines=\"#series\" property=\"collection-type\">series</meta>\n");
            _ = writeln!(o, "<meta name=\"calibre:series\" content=\"{name}\"/>");
            if let Some(n) = position {
                _ = writeln!(o, "<meta refines=\"#series\" property=\"group-position\">{n}</meta>");
                _ = writeln!(o, "<meta name=\"calibre:series_index\" content=\"{n}\"/>");
            }
        }
        _ = writeln!(o, "<meta property=\"dcterms:modified\">{}</meta>", escape(now));
        self.accessibility(&mut o);
        if self.cover.is_some() {
            o.push_str("<meta name=\"cover\" content=\"cover-image\"/>\n");
        }
        o.push_str("</metadata>\n<manifest>\n");

        let page = "media-type=\"application/xhtml+xml\"";
        _ = writeln!(o, "<item id=\"nav\" href=\"nav.xhtml\" {page} properties=\"nav\"/>");
        o.push_str("<item id=\"ncx\" href=\"toc.ncx\" media-type=\"application/x-dtbncx+xml\"/>\n");
        o.push_str("<item id=\"style\" href=\"style.css\" media-type=\"text/css\"/>\n");
        let mime = |jpeg| if jpeg { "image/jpeg" } else { "image/png" };
        let mut spine = String::new();
        if let Some((_, image)) = &self.cover {
            _ = writeln!(o, "<item id=\"cover\" href=\"cover.xhtml\" {page}/>");
            let (file, mime) = (cover_file(image), mime(image.jpeg));
            _ = writeln!(
                o,
                "<item id=\"cover-image\" href=\"{file}\" media-type=\"{mime}\" properties=\"cover-image\"/>"
            );
            spine.push_str("<itemref idref=\"cover\"/>\n");
        }
        for (i, s) in self.edition.sections.iter().enumerate() {
            if s.kind == SectionKind::Contents {
                spine.push_str("<itemref idref=\"nav\"/>\n");
            } else {
                _ = writeln!(o, "<item id=\"s{i}\" href=\"{}\" {page}/>", file(i));
                _ = writeln!(spine, "<itemref idref=\"s{i}\"/>");
            }
        }
        for (id, image) in &self.images {
            let (file, mime) = (image_file(*id, image), mime(image.jpeg));
            _ = writeln!(o, "<item id=\"image-{}\" href=\"{file}\" media-type=\"{mime}\"/>", id.0);
        }
        let direction = if rtl { " page-progression-direction=\"rtl\"" } else { "" };
        _ = write!(o, "</manifest>\n<spine toc=\"ncx\"{direction}>\n{spine}</spine>\n</package>\n");
        o
    }

    /// What the European Accessibility Act asks shops to show.
    fn accessibility(&self, o: &mut String) {
        let mut meta = |property: &str, value: &str| {
            _ = writeln!(o, "<meta property=\"schema:{property}\">{value}</meta>");
        };
        let pictures = self.cover.is_some() || !self.images.is_empty();
        meta("accessMode", "textual");
        if pictures {
            meta("accessMode", "visual");
        }
        if self.described {
            meta("accessModeSufficient", "textual");
        }
        if pictures {
            meta("accessModeSufficient", "textual,visual");
        }
        for feature in ["structuralNavigation", "tableOfContents", "readingOrder", "displayTransformability"]
        {
            meta("accessibilityFeature", feature);
        }
        if pictures && self.described {
            meta("accessibilityFeature", "alternativeText");
        }
        meta("accessibilityHazard", "none");
        meta("accessibilitySummary", self.words.access);
    }

    /// The ISBN, or an identifier that stays the same for the life of the book.
    fn id(&self) -> String {
        let info = &self.edition.info;
        let words = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut uid = words(&self.book.uid);
        // Each book of a series is a publication of its own; the oldest one keeps the plain name.
        if self.edition.volume != NodeId(1) {
            uid = format!("{uid}-{}", self.edition.volume.0);
        }
        if let Some(isbn) = isbn(&info.isbn) {
            return format!("urn:isbn:{isbn}");
        }
        let is_uuid = uid.len() == 36
            && uid.char_indices().all(|(i, c)| match i {
                8 | 13 | 18 | 23 => c == '-',
                _ => c.is_ascii_hexdigit(),
            });
        match uid.as_str() {
            "" => words(&format!("storyloom-{}-{}", title_of(&self.edition), info.author)),
            _ if is_uuid => format!("urn:uuid:{uid}"),
            _ => format!("storyloom-{uid}"),
        }
    }

    /// Parts with their chapters. Never empty: a book without headings gets its title.
    fn entries(&self) -> Vec<Entry> {
        let mut top: Vec<Entry> = vec![];
        let mut in_part = false;
        for (i, s) in self.edition.sections.iter().enumerate().filter(|(_, s)| s.in_contents()) {
            let entry = Entry { heading: s.heading(), file: file(i), children: vec![] };
            match top.last_mut() {
                Some(part) if in_part && s.kind == SectionKind::Chapter => part.children.push(entry),
                _ => {
                    in_part = s.kind == SectionKind::Part;
                    top.push(entry);
                }
            }
        }
        if top.is_empty() {
            let file = file(self.start());
            top.push(Entry { heading: title_of(&self.edition).into(), file, children: vec![] });
        }
        top
    }

    /// Where the story starts, or the first page of a book without one.
    fn start(&self) -> usize {
        let find = |f: &dyn Fn(SectionKind) -> bool| self.edition.sections.iter().position(|s| f(s.kind));
        find(&|k| matches!(k, SectionKind::Part | SectionKind::Chapter))
            .or_else(|| find(&|k| k != SectionKind::Contents))
            .unwrap_or(0)
    }

    pub fn nav(&self) -> String {
        fn list(out: &mut String, entries: &[Entry]) {
            out.push_str("<ol>\n");
            for e in entries {
                _ = write!(out, "<li><a href=\"{}\">{}</a>", e.file, escape(&e.heading));
                if !e.children.is_empty() {
                    out.push('\n');
                    list(out, &e.children);
                }
                out.push_str("</li>\n");
            }
            out.push_str("</ol>\n");
        }
        let w = self.words;
        let mut o = format!("<nav epub:type=\"toc\" role=\"doc-toc\" id=\"toc\">\n<h1>{}</h1>\n", w.contents);
        list(&mut o, &self.entries());
        o.push_str("</nav>\n<nav epub:type=\"landmarks\" hidden=\"hidden\">\n<ol>\n");
        let mut mark = |kind: &str, file: &str, name: &str| {
            _ = writeln!(o, "<li><a epub:type=\"{kind}\" href=\"{file}\">{name}</a></li>");
        };
        if self.cover.is_some() {
            mark("cover", "cover.xhtml", w.cover);
        }
        if let Some(i) = self.edition.sections.iter().position(|s| s.kind == SectionKind::Title) {
            mark("titlepage", &file(i), w.title_page);
        }
        mark("toc", "nav.xhtml#toc", w.contents);
        mark("bodymatter", &file(self.start()), w.start);
        o.push_str("</ol>\n</nav>\n");
        self.page(w.contents, "frontmatter", &o)
    }

    /// The contents for readers made before EPUB 3.
    pub fn ncx(&self) -> String {
        fn points(out: &mut String, entries: &[Entry], n: &mut usize) {
            for e in entries {
                *n += 1;
                _ = write!(
                    out,
                    "<navPoint id=\"n{n}\" playOrder=\"{n}\"><navLabel><text>{}</text></navLabel><content src=\"{}\"/>",
                    escape(&e.heading),
                    e.file
                );
                points(out, &e.children, n);
                out.push_str("</navPoint>\n");
            }
        }
        let entries = self.entries();
        let depth = if entries.iter().any(|e| !e.children.is_empty()) { 2 } else { 1 };
        let mut o = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1" xml:lang="{}">
<head><meta name="dtb:uid" content="{}"/><meta name="dtb:depth" content="{depth}"/><meta name="dtb:totalPageCount" content="0"/><meta name="dtb:maxPageNumber" content="0"/></head>
<docTitle><text>{}</text></docTitle>
<navMap>
"#,
            self.code,
            escape(&self.id()),
            escape(title_of(&self.edition))
        );
        points(&mut o, &entries, &mut 0);
        o.push_str("</navMap>\n</ncx>\n");
        o
    }
}

/// The digits of a valid ISBN-13 or ISBN-10.
fn isbn(s: &str) -> Option<String> {
    let s = s.trim().trim_start_matches("ISBN").trim_start_matches(':');
    let digits: String = s.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
    let value = |c: char| c.to_digit(10);
    let sum = match digits.len() {
        13 => digits.chars().map(value).zip([1, 3].into_iter().cycle()).map(|(d, w)| Some(d? * w)).sum(),
        10 => {
            let (body, last) = digits.split_at_checked(9)?;
            let last = if last == "X" { Some(10) } else { last.chars().next().and_then(value) };
            body.chars().map(value).chain([last]).zip((1..=10).rev()).map(|(d, w)| Some(d? * w)).sum()
        }
        _ => None,
    };
    let sum: u32 = sum?;
    let fits = if digits.len() == 13 { sum.is_multiple_of(10) } else { sum.is_multiple_of(11) };
    fits.then_some(digits)
}

/// What stands before the number of a book in its series, in the languages of the books.
#[rustfmt::skip]
const BOOK: [&str; 47] = [
    "#", "Book", "book", "Kitap", "kitap", "Vol.", "Volume", "volume", "Cilt", "cilt", "Band", "Teil", "Buch",
    "Tome", "tome", "Livre", "Libro", "libro", "Volumen", "Tomo", "tomo", "Livro", "livro", "Deel", "deel",
    "Boek", "Tom", "tom", "Księga", "Kniha", "kniha", "Díl", "díl", "Volumul", "Cartea", "Bok", "bok", "Del", "Osa",
    "Книга", "книга", "Том", "том", "Βιβλίο", "Buku", "Tập", "الكتاب",
];

/// "The Loom, Book 2" is number 2 of "The Loom"; "Area 51" is just a name.
fn series(s: &str) -> (&str, Option<u32>) {
    let s = s.trim();
    let rest = s.trim_end_matches(|c: char| c.is_ascii_digit());
    let Ok(number) = s[rest.len()..].parse() else { return (s, None) };
    let mut name = rest.trim_end();
    if let Some(mark) = BOOK.iter().find(|mark| name.ends_with(**mark)) {
        name = &name[..name.len() - mark.len()];
    }
    let marked = name.len() < rest.trim_end().len() || name.ends_with(',');
    let name = name.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ':' | '-' | '–' | '('));
    if marked && !name.is_empty() { (name, Some(number)) } else { (s, None) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isbn_with_a_check_digit() {
        assert_eq!(isbn("ISBN 978-0-306-40615-7").as_deref(), Some("9780306406157"));
        assert_eq!(isbn("0-8044-2957-X").as_deref(), Some("080442957X"));
        for bad in ["", "978-0-306-40615-8", "12345", "978030640615X", "ışığışığı1", "0-X044-2957-X"]
        {
            assert_eq!(isbn(bad), None, "{bad}");
        }
    }

    #[test]
    fn number_of_a_series() {
        assert_eq!(series("The Loom, Book 2"), ("The Loom", Some(2)));
        assert_eq!(series("Gece Üçlemesi #3"), ("Gece Üçlemesi", Some(3)));
        assert_eq!(series("Gece, 3"), ("Gece", Some(3)));
        assert_eq!(series("Der Webstuhl, Band 2"), ("Der Webstuhl", Some(2)));
        assert_eq!(series("Станок, книга 4"), ("Станок", Some(4)));
        assert_eq!(series("Area 51"), ("Area 51", None));
        assert_eq!(series("Book 1"), ("Book 1", None));
        assert_eq!(series(""), ("", None));
    }
}
