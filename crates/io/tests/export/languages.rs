//! Every language: its words, its marks in the files, its direction and its paper.

use super::*;

#[test]
fn every_language_gives_whole_files_with_all_words() {
    std::thread::scope(|scope| {
        for l in Language::ALL {
            scope.spawn(move || {
                let b = world::book(l);
                let [title, author, article] = world::native(l);
                for style in [DocxStyle::Manuscript, DocxStyle::Reading] {
                    let f = word(&b, style);
                    has(part(&f, "word/styles.xml"), &[&format!("\"{}\"", l.locale())]);
                    let whole = part(&f, "word/document.xml").to_string() + part(&f, "word/footnotes.xml");
                    let words = without_tags(&whole);
                    assert_eq!(words.matches(article).count(), 7, "{l:?}");
                    has(&words, &[title, author]);
                }
                let pages = all_pages(&ebook(&b));
                has(&without_tags(&pages), &[title, author, article]);
                for file in [markdown(&b, b.first()), text(&b, b.first())] {
                    has(&file, &[title, author, article]);
                    has_not(&file, &["\u{fffc}"]);
                }
            });
        }
    });
}
fn without_tags(xml: &str) -> String {
    let whole: String = xml.split('<').map(|s| s.split_once('>').map_or(s, |p| p.1)).collect();
    whole.replace("&apos;", "'")
}

#[test]
fn an_arabic_book_runs_from_right_to_left() {
    let b = world::book(Language::Arabic);
    let f = word(&b, DocxStyle::Reading);
    let (doc, styles) = (part(&f, "word/document.xml"), part(&f, "word/styles.xml"));
    has(styles, &["<w:widowControl/><w:bidi/>", "w:bidi=\"ar-SA\"", "<w:lang w:val=\"en-US\""]);
    has(doc, &["<w:bidiVisual/>", "<w:titlePg/><w:bidi/></w:sectPr>", "الفصل الأول: البحر", "المحتويات"]);
    has(doc, &["<w:rPr><w:rtl/></w:rPr><w:t xml:space=\"preserve\">الجزء الأول"]);
    has(doc, &["<w:rPr><w:i/><w:iCs/></w:rPr><w:t xml:space=\"preserve\">The Sea</w:t>"]);
    has_not(part(&f, "word/settings.xml"), &["autoHyphenation"]);
    // Word calls the side where lines start "left"; the author means the paper.
    has(doc, &["<w:jc w:val=\"left\"/></w:pPr><w:r><w:rPr><w:b/>"]);

    let f = ebook(&b);
    has(
        part(&f, "OEBPS/content.opf"),
        &["xml:lang=\"ar\" dir=\"rtl\"", "page-progression-direction=\"rtl\"", "<dc:language>ar<"],
    );
    for page in f.keys().filter(|n| n.ends_with(".xhtml")) {
        has(part(&f, page), &["lang=\"ar\" xml:lang=\"ar\" dir=\"rtl\""]);
    }
    let f = ebook(&world::book(Language::Hindi));
    has_not(part(&f, "OEBPS/content.opf"), &["rtl"]);
    has(part(&word(&world::book(Language::Hindi), DocxStyle::Reading), "word/document.xml"), &["<w:cs/>"]);
}

#[test]
fn chinese_and_japanese_indent_by_characters() {
    for (l, indent, css) in [
        (Language::Japanese, "w:firstLineChars=\"100\" w:firstLine=\"210\"", "p { text-indent: 1em; }"),
        (Language::Chinese, "w:firstLineChars=\"200\" w:firstLine=\"420\"", "p { text-indent: 2em; }"),
    ] {
        let b = world::book(l);
        let f = word(&b, DocxStyle::Reading);
        let styles = part(&f, "word/styles.xml");
        has(styles, &[indent, &format!("w:eastAsia=\"{}\"", l.locale())]);
        // An indent in characters would win over every other one.
        for other in styles.split("<w:ind ").skip(1).filter(|i| !i.starts_with(indent)) {
            assert!(other.split("/>").next().unwrap().contains("w:firstLineChars=\"0\""), "{other}");
        }
        has(part(&f, "word/document.xml"), &["w:hint=\"eastAsia\""]);
        let f = ebook(&b);
        has(part(&f, "OEBPS/style.css"), &[css, "hyphens: none", "text-emphasis"]);
        let flush = all_pages(&f).matches("<p class=\"first\">").count();
        assert_eq!(flush, usize::from(l == Language::Japanese), "only speech, and only in Japanese");
    }
    let mut b = one_scene(vec![Para::plain("\u{3000}海"), Para::plain("海")]);
    b.language = Language::Chinese;
    has(&all_pages(&ebook(&b)), &["<p class=\"first\">\u{3000}海</p>\n<p>海</p>"]);
}

#[test]
fn paper_and_type_of_the_country() {
    let size = |l, style| {
        let f = word(&world::book(l), style);
        let doc = part(&f, "word/document.xml");
        doc.split_once("<w:pgSz ").unwrap().1.split_once("/>").unwrap().0.to_owned()
    };
    for l in Language::ALL {
        let us = l == Language::EnglishUs;
        let a4 = "w:w=\"11906\" w:h=\"16838\"";
        assert_eq!(size(l, DocxStyle::Manuscript), if us { "w:w=\"12240\" w:h=\"15840\"" } else { a4 });
        let a5 = "w:w=\"8391\" w:h=\"11906\"";
        assert_eq!(size(l, DocxStyle::Reading), if us { "w:w=\"7920\" w:h=\"12240\"" } else { a5 });
    }
    // The standard page of German publishers: 30 lines of 60 characters.
    let f = word(&world::book(Language::German), DocxStyle::Manuscript);
    has(part(&f, "word/styles.xml"), &["Courier New", "w:line=\"480\" w:lineRule=\"exact\""]);
    has(
        part(&f, "word/document.xml"),
        &["w:right=\"1633\"", "Zeichen mit Leerzeichen", "von Käthe Groß", "* * *"],
    );
}

#[test]
fn names_stand_as_in_the_language() {
    for (l, header, sorted) in [
        (Language::German, "Groß / DAS MEER / ", Some("Groß, Käthe")),
        (Language::Japanese, "森 花子 / 海 / ", None),
        (Language::Vietnamese, "Nguyễn Thị Hoa / BIỂN / ", None),
    ] {
        let b = world::book(l);
        has(part(&word(&b, DocxStyle::Manuscript), "word/header.xml"), &[header]);
        let f = ebook(&b);
        let package = part(&f, "OEBPS/content.opf");
        match sorted {
            Some(name) => has(package, &[&format!("\"file-as\">{name}<")]),
            None => has_not(package, &["file-as"]),
        }
    }
}
