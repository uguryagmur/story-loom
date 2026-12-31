//! Every word of a file arrives in the book, and every word of the book in the exported files.

#[path = "export/sample.rs"]
mod sample;

use loom_core::*;
use loom_io::{export::*, import::*};
use std::io::{Cursor, Write};
use zip::{ZipWriter, write::SimpleFileOptions};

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

/// Puts another word for each `@`, so that a lost one has a name.
fn with_words(source: &str, from: usize) -> (String, Vec<String>) {
    let words: Vec<_> = (0..source.matches('@').count()).map(|n| format!("söz{}k", from + n)).collect();
    let mut words_left = words.iter();
    let place = |c: char| if c == '@' { words_left.next().cloned().unwrap_or_default() } else { c.into() };
    (source.chars().map(place).collect(), words)
}

/// Everything of a manuscript that is in the book afterwards, and what the author is told.
fn all_with_remarks(m: &Manuscript) -> String {
    let told = format!("{:?}", m.notes);
    let mut book = Book::new("", "", Language::Turkish);
    let first = book.first();
    let texts = m.clone().add_to_book(&mut book, first);
    assert!(!texts.is_empty());
    book.check();
    let info = &book.volume(first).info;
    let mut out = vec![told, info.title.clone(), info.author.clone()];
    for (_, id) in book.walk() {
        out.push(book.node(id).title.clone());
        out.extend(book.node(id).text.readable());
    }
    for c in book.comments.values() {
        out.push(c.text.clone());
        let Some(from) = &c.from else { continue };
        out.push(from.author.clone());
        if let Some(Edit::Deleted(w) | Edit::DeletedBefore(w) | Edit::Replaced(w)) = &from.change {
            out.push(w.clone());
        }
    }
    out.join("\n")
}

/// A Word file with everything an author and her editor can put in, at every place.
fn full_docx() -> (Vec<u8>, Vec<String>) {
    let run = |text: &str| format!("<w:r><w:t xml:space='preserve'>{text} </w:t></w:r>");
    let by = "w:id='1' w:author='@' w:date='2027-01-31T18:20:00Z'";
    let new = format!("<w:ins {by}>{}</w:ins>", run("@"));
    let gone = format!("<w:del {by}><w:r><w:delText>@ </w:delText></w:r></w:del>");
    let moved = format!("<w:moveFrom {by}>{}</w:moveFrom><w:moveTo {by}>{}</w:moveTo>", run("@"), run("@"));
    let foot = |id| format!("<w:r><w:footnoteReference w:id='{id}'/></w:r>");
    let end = "<w:r><w:endnoteReference w:id='1'/></w:r>";
    let on = |id, inner: &str| {
        format!(
            "<w:commentRangeStart w:id='{id}'/>{inner}<w:commentRangeEnd w:id='{id}'/><w:r><w:commentReference w:id='{id}'/></w:r>"
        )
    };
    let p = |inner: &str| format!("<w:p>{inner}</w:p>");
    let styled = |style, inner: &str| format!("<w:p><w:pPr><w:pStyle w:val='{style}'/></w:pPr>{inner}</w:p>");
    let cell = |inner: &str| format!("<w:tc>{inner}</w:tc>");
    let nested = format!("<w:tbl><w:tr>{}{}</w:tr></w:tbl>", cell(&p(&run("@"))), cell(&p(&run("@"))));
    let table = format!(
        "<w:tbl><w:tr>{}{}</w:tr><w:tr>{}{}</w:tr></w:tbl>",
        cell(&p(&(run("@") + &foot(3)))),
        cell(&(p(&on(2, &run("@"))) + &p(&run("@")))),
        cell(&(nested + &p(&run("@")))),
        cell(&p(&(new.clone() + &gone))),
    );
    let frame = format!("<w:tbl><w:tr>{}</w:tr></w:tbl>", cell(&(p(&run("@")) + &p(&run("@")))));
    let box_ = p(&format!(
        "<w:r><w:pict><w:txbxContent>{}</w:txbxContent></w:pict></w:r>{}",
        p(&run("@")),
        run("@")
    ));
    let lost = format!("<w:p><w:pPr><w:rPr><w:del {by}/></w:rPr></w:pPr>{gone}</w:p>");
    let body = [
        p(&run("@ @")),
        styled("Heading1", &(on(0, &on(1, &run("@"))) + &foot(1))),
        p(&(run("@") + &new + &gone + &run("@") + &foot(2) + &run("@") + end)),
        p(&(gone.clone() + &run("@") + &moved)),
        lost,
        p(&run("@")),
        table,
        frame,
        box_,
        p(&run("* * *")),
        p(&on(3, &(gone.clone() + &new))),
        styled("Heading1", &run("@")),
        p(&run("@")),
        "<w:sectPr><w:headerReference r:id='rId4'/></w:sectPr>".into(),
    ];
    let note = |kind: &str, id: usize, inner: &str| format!("<w:{kind} w:id='{id}'>{inner}</w:{kind}>");
    let two = p(&run("@")) + &p(&(run("@") + &new));
    let feet =
        note("footnote", 1, &p(&run("@"))) + &note("footnote", 2, &two) + &note("footnote", 3, &p(&run("@")));
    let comment = |id| {
        format!(
            "<w:comment {}>{}</w:comment>",
            by.replace("'1'", &format!("'{id}'")),
            p(&run("@")) + &p(&run("@"))
        )
    };
    let sources = [
        ("document.xml", "officeDocument", body.concat()),
        ("footnotes.xml", "footnotes", feet),
        ("endnotes.xml", "endnotes", note("endnote", 1, &p(&run("@")))),
        ("comments.xml", "comments", (0..4).map(comment).collect()),
        ("header1.xml", "header", p(&run("@"))),
    ];
    let mut z = ZipWriter::new(Cursor::new(vec![]));
    let mut add = |name: &str, xml: &str| {
        z.start_file(name, SimpleFileOptions::default()).unwrap();
        z.write_all(xml.as_bytes()).unwrap();
    };
    let mut all = vec![];
    let mut links = String::new();
    for (i, (name, kind, source)) in sources.iter().enumerate() {
        let (xml, words) = with_words(source, all.len());
        all.extend(words);
        let root = name.split('.').next().unwrap();
        let xml = match i {
            0 => format!("<w:document><w:body>{xml}</w:body></w:document>"),
            _ => format!("<w:{root}>{xml}</w:{root}>"),
        };
        add(&format!("word/{name}"), &xml);
        links += &format!("<Relationship Id='rId{i}' Type='http://x/{kind}' Target='{name}'/>");
    }
    add("word/_rels/document.xml.rels", &format!("<Relationships>{links}</Relationships>"));
    add(
        "_rels/.rels",
        "<Relationships><Relationship Id='r1' Type='x/officeDocument' Target='word/document.xml'/></Relationships>",
    );
    (z.finish().unwrap().into_inner(), all)
}

#[track_caller]
fn all_there(kind: &str, m: &Manuscript, words: &[String]) {
    let got = all_with_remarks(m);
    let lost: Vec<_> = words.iter().filter(|w| !got.contains(w.as_str())).collect();
    assert!(lost.is_empty(), "{kind}: {lost:?} are missing in\n{got}");
}

#[test]
fn every_word_of_a_word_file_is_in_the_book_or_told() {
    let (file, words) = full_docx();
    assert!(words.len() > 60, "{}", words.len());
    let m = read_docx(&file).unwrap();
    all_there("docx", &m, &words);
    let inners = || m.chapters.iter().flat_map(|c| &c.scenes).flat_map(|s| s.inners());
    assert!(inners().count() > 5, "footnotes and tables stay what they are");
}

#[test]
fn every_word_of_markdown_and_fountain_is_in_the_book_or_told() {
    let source = "---\ntitle: @\nauthor: @\nmood: @\n---\n\n# @ [^a]\n\n@ **@**[^b] ~~@~~ <!-- @ -->\n\n\
        | @ | @ |\n|---|---|\n| @[^c] | *@* |\n\n- @\n  - @\n\n> @\n\n![@](x.png) [@](http://x)\n\n\
        [^a]: @\n[^b]: @\n\n    @\n[^c]: @\n[^d]: @\n";
    let (source, words) = with_words(source, 0);
    all_there("md", &read_markdown(&source), &words);
    let source = "Title: @\nAuthor: @\nDraft: @\n\n# @\n\nINT. @ - DAY #@#\n\n= @\n\n@ *@* [[@]]\n\n\
        AYŞE @ ^\n(@)\n@\n\n> @ <\n\n> @:\n\n/* @\n@ */\n\n~@\n\n.@\n\n!@\n";
    let (source, words) = with_words(source, 0);
    all_there("fountain", &read_fountain(source.as_bytes()), &words);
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
