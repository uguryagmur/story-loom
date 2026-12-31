//! Every word of a file arrives in the book, and every word of the book in the exported files.

#[path = "export/sample.rs"]
mod sample;

use loom_core::*;
use loom_io::{export::*, import::*};

// --- import --------------------------------------------------------------------------------

/// Everything the author sees of a manuscript, in order.
fn all_of(m: &Manuscript) -> String {
    let mut out = vec![m.title.clone()];
    for c in &m.chapters {
        out.extend([c.part.clone().unwrap_or_default(), c.title.clone()]);
        out.extend(c.scenes.iter().map(|s| s.plain()));
    }
    out.join("\n")
}

const SENTENCES: [&str; 16] = [
    "Kitap bir kenarda duruyordu.",
    "Kitap 3. rafta duruyordu.",
    "Birinci kitap masadaydı.",
    "Birinci bölüm bitmişti.",
    "Yirmi üçüncü bölüm onun en sevdiği bölümdü.",
    "Bölüm 3, Elif’in en sevdiği yerdi.",
    "Bölüm 3’te her şey değişti.",
    "Kısım iki daha uzundu.",
    "On ikinci kısım yarım kaldı.",
    "— Üçüncü bölüm, dedi Işıl.",
    "Yedi, sekiz, dokuz diye saydı.",
    "Part one of the plan was simple.",
    "Part I remember best.",
    "Chapter 3, as he knew, was a lie.",
    "Book two lay on the floor.",
    "One, two, three, she counted.",
];

#[test]
fn sentences_that_begin_like_headings_arrive_whole() {
    for line in SENTENCES {
        for (place, source) in [
            ("alone", format!("Once.\n{line}\nTwice.\n")),
            ("page", format!("Once.\u{c}{line}\nTwice.\n")),
            ("both", format!("Bölüm 1\nOnce.\u{c}{line}\nTwice.\u{c}Bölüm 2\nThrice.\n")),
            ("capitals", format!("Once.\n{}\nTwice.\n", line.to_uppercase())),
        ] {
            let wanted = if place == "capitals" { line.to_uppercase() } else { line.into() };
            let got = all_of(&read_text(source.as_bytes()));
            assert!(got.contains(&wanted), "{place}: {line}: {got}");
        }
        for (place, source) in [
            ("heading", format!("# {line}\n\nOnce.\n\n# x\n\nTwice.\n")),
            ("bold", format!("Once.\n\n**{line}**\n\nTwice.\n")),
            ("second", format!("# Bölüm 1\n\n## {line}\n\nOnce.\n\n## x\n\nTwice.\n")),
        ] {
            let got = all_of(&read_markdown(&source));
            assert!(got.contains(line), "{place}: {line}: {got}");
        }
    }
}

// --- export --------------------------------------------------------------------------------

/// The text of XML without tags.
fn without_tags(xml: &str) -> String {
    let mut out = String::new();
    for piece in xml.split('<') {
        out.push_str(piece.split_once('>').map_or(piece, |p| p.1));
    }
    [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&apos;", "'"), ("&amp;", "&")]
        .iter()
        .fold(out, |s, (name, sign)| s.replace(name, sign))
}

/// Letters and digits: what is left of the words when marks of Markdown and spaces are gone.
fn letters(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Every line of a volume that a reader gets, in order.
fn lines_of(book: &Book, volume: NodeId) -> Vec<String> {
    let v = book.volume(volume);
    let mut out = vec![];
    let mut add = |text: &Text| out.extend(text.paras().iter().map(|p| p.text.clone()));
    for page in [&v.matter.dedication, &v.matter.epigraph] {
        add(page);
    }
    for (_, id) in book.walk_in(volume) {
        let n = book.node(id);
        match n.kind {
            NodeKind::Scene => add(&n.text),
            _ => add(&n.title.as_str().into()),
        }
    }
    add(&v.matter.acknowledgements);
    add(&v.matter.about_author);
    out
}

fn arrives(name: &str, file: &str, lines: &[String]) {
    let mut rest = letters(file);
    for line in lines {
        let line = letters(line);
        let Some(at) = rest.find(&line) else { panic!("{name}: “{line}” is missing") };
        rest.drain(..at + line.len());
    }
}

#[test]
fn every_word_of_the_book_is_in_every_export() {
    for language in [Language::Turkish, Language::EnglishUs] {
        let book = sample::rich_book(language);
        let v = book.first();
        let mut lines = lines_of(&book, v);
        for style in [DocxStyle::Manuscript, DocxStyle::Reading] {
            let files = sample::files(&docx(&book, v, style).unwrap());
            let document = std::str::from_utf8(&files["word/document.xml"]).unwrap();
            arrives("docx", &without_tags(document), &lines);
        }
        let info = &book.volume(v).info;
        let title = [&info.title, &info.subtitle, &info.series, &info.author, &info.publisher];
        lines.splice(0..0, title.map(Clone::clone));
        let files = sample::files(&epub(&book, v, "2027-01-31T18:20:00Z").unwrap());
        let pages = files.iter().filter(|(name, _)| name.contains("section-"));
        let pages: String = pages.map(|(_, xml)| std::str::from_utf8(xml).unwrap()).collect();
        arrives("epub", &without_tags(&pages), &lines);
        arrives("txt", &text(&book, v), &lines);
        arrives("md", &without_tags(&markdown(&book, v).replace("\\<", "")), &lines);
    }
}
