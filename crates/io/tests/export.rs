//! The exported files as another program sees them.

#[path = "export/languages.rs"]
mod languages;
#[path = "export/parts.rs"]
mod parts;
#[path = "export/sample.rs"]
mod sample;
#[path = "export/world.rs"]
mod world;

use loom_core::*;
use loom_io::export::*;
use quick_xml::events::Event;
use sample::{Files, files, rich_book};
use std::{process::Command, sync::Arc};

const NOW: &str = "2027-01-31T18:20:00Z";
const LANGUAGES: [Language; 3] = [Language::Turkish, Language::EnglishUs, Language::EnglishUk];

fn word(book: &Book, style: DocxStyle) -> Files {
    let files = files(&docx(book, book.first(), style).unwrap());
    well_formed(&files);
    files
}
fn ebook(book: &Book) -> Files {
    let files = files(&epub(book, book.first(), NOW).unwrap());
    well_formed(&files);
    files
}

/// Checks every XML part: tags, attributes, entities and characters.
fn well_formed(files: &Files) {
    for (name, bytes) in files {
        if [".png", ".jpg", ".css", "mimetype"].iter().any(|e| name.ends_with(e)) {
            continue;
        }
        let xml = std::str::from_utf8(bytes).unwrap();
        let bad = xml
            .chars()
            .find(|c| (*c < ' ' && *c != '\n' && *c != '\t') || matches!(c, '\u{FFFE}' | '\u{FFFF}'));
        assert_eq!(bad, None, "{name}");
        let mut reader = quick_xml::Reader::from_str(xml);
        let mut depth = 0;
        loop {
            match reader.read_event().unwrap_or_else(|e| panic!("{name}: {e}")) {
                Event::Start(e) => {
                    depth += 1;
                    e.attributes().for_each(|a| _ = a.unwrap());
                }
                Event::Empty(e) => e.attributes().for_each(|a| _ = a.unwrap()),
                Event::End(_) => depth -= 1,
                Event::GeneralRef(e) => {
                    let known = ["amp", "lt", "gt", "quot", "apos"];
                    assert!(e.is_char_ref() || known.contains(&&*e), "{name}");
                }
                Event::Eof => break,
                _ => {}
            }
        }
        assert_eq!(depth, 0, "{name}");
    }
}

fn part<'a>(files: &'a Files, name: &str) -> &'a str {
    std::str::from_utf8(&files[name]).unwrap()
}
fn all_pages(files: &Files) -> String {
    files.keys().filter(|n| n.contains("section-")).map(|n| part(files, n)).collect()
}
fn has(xml: &str, wanted: &[&str]) {
    for w in wanted {
        assert!(xml.contains(w), "{w} is missing in {xml}");
    }
}
fn has_not(xml: &str, unwanted: &[&str]) {
    for w in unwanted {
        assert!(!xml.contains(w), "{w} is in {xml}");
    }
}

/// Books that are likely to break something.
fn ugly_books() -> Vec<(&'static str, Book)> {
    let bare = Book::new("", "", Language::Turkish);

    let mut nothing = Book::default();
    nothing.volume_mut(nothing.first()).matter.title_page = false;

    let mut no_chapters = Book::new("Loose", "A", Language::EnglishUs);
    let chapter = no_chapters.children(no_chapters.first())[0];
    no_chapters.trash_node(chapter);
    let scene = no_chapters.add_node(no_chapters.first(), 0, NodeKind::Scene, "").unwrap();
    no_chapters.node_mut(scene).text = "Only a scene.".into();
    no_chapters.volume_mut(no_chapters.first()).matter.title_page = false;

    let nasty = "<b>&amp; \"it's\" ]]> \u{0}\u{1}\u{b}\u{FFFE}\u{85}👩‍🚀 İı\ttab";
    let mut broken = Book::new(nasty, nasty, Language::EnglishUk);
    let scene = broken.scenes()[0];
    let c = broken.new_id();
    let missing: CommentId = broken.new_id();
    let comment = Comment { text: nasty.into(), created: "not a date".into(), ..Comment::default() };
    broken.comments.insert(c, comment);
    let png = broken.add_asset("x", "image/png", b"\x89PNG\r\n\x1a\n broken".as_slice().into());
    let mut text: Text = vec![
        Para::plain(nasty),
        Para::of(ParaKind::Image(png), nasty),
        Para::of(ParaKind::Image(AssetId(9999)), ""),
        Para::of(ParaKind::Heading(0), nasty),
        Para::of(ParaKind::Heading(200), nasty),
    ]
    .into();
    text.format(Pos::new(0, 0)..Pos::new(0, 5), |f| f.comment = Some(c));
    text.format(Pos::new(3, 0)..Pos::new(4, 5), |f| f.comment = Some(missing));
    broken.node_mut(scene).text = text;
    broken.uid = nasty.into();
    let v = broken.first();
    let info = &mut broken.volume_mut(v).info;
    for field in
        [&mut info.subtitle, &mut info.series, &mut info.publisher, &mut info.isbn, &mut info.contact]
    {
        *field = nasty.into();
    }
    info.cover = Some(png);

    vec![
        ("bare", bare),
        ("nothing", nothing),
        ("no chapters", no_chapters),
        ("broken", broken),
        ("long", long(600, 40)),
    ]
}

fn long(scenes: usize, words: usize) -> Book {
    let mut b = Book::new("Uzun", "Işıl Yılmaz", Language::Turkish);
    let mut chapter = b.children(b.first())[0];
    let line = "Gece çöktü, ışıklar söndü ve kimse konuşmadı. ".repeat(6);
    for i in 0..scenes {
        if i % 12 == 0 {
            chapter = b.add_node(b.first(), usize::MAX, NodeKind::Chapter, "Yol").unwrap();
        }
        let s = b.add_node(chapter, usize::MAX, NodeKind::Scene, "").unwrap();
        let mut text: Text = vec![Para::plain(line.trim()); words.div_ceil(42)].into();
        text.format(Pos::new(0, 5)..Pos::new(0, 12), |f| f.style = Style::ITALIC);
        b.node_mut(s).text = text;
    }
    b
}

#[test]
fn ugly_books_give_whole_files() {
    for (_, book) in ugly_books() {
        for style in [DocxStyle::Manuscript, DocxStyle::Reading] {
            word(&book, style);
        }
        ebook(&book);
        markdown(&book, book.first());
        text(&book, book.first());
    }
}

#[test]
fn equal_books_give_equal_files() {
    let (a, b) = (rich_book(Language::Turkish), rich_book(Language::Turkish));
    assert_eq!(epub(&a, a.first(), NOW).unwrap(), epub(&b, b.first(), NOW).unwrap());
    for style in [DocxStyle::Manuscript, DocxStyle::Reading] {
        assert_eq!(docx(&a, a.first(), style).unwrap(), docx(&b, b.first(), style).unwrap());
    }
}

// --- Word --------------------------------------------------------------------------------

#[test]
fn manuscript_format() {
    let f = word(&rich_book(Language::EnglishUs), DocxStyle::Manuscript);
    let (doc, styles) = (part(&f, "word/document.xml"), part(&f, "word/styles.xml"));
    has(
        doc,
        &[
            "<w:pgSz w:w=\"12240\" w:h=\"15840\"/>",
            "w:top=\"1440\" w:right=\"1440\"",
            "<w:titlePg/>",
            "12 Harbour Lane",
            "About 430 words",
            "by Ada Marlowe",
            ">#</w:t>",
            "Chapter 1: The Letter",
            "<w:highlight w:val=\"yellow\"/>",
            "<w:smallCaps/>",
        ],
    );
    has_not(doc, &["All rights reserved", "TOC \\o"]);
    has(
        styles,
        &[
            "Times New Roman",
            "w:val=\"en-US\"",
            "<w:sz w:val=\"24\"/>",
            "w:line=\"480\"",
            "w:firstLine=\"720\"",
        ],
    );
    has(part(&f, "word/header.xml"), &["Marlowe / THE NIGHT TRAIN / ", " PAGE "]);

    let f = word(&rich_book(Language::Turkish), DocxStyle::Manuscript);
    let doc = part(&f, "word/document.xml");
    has(doc, &["<w:pgSz w:w=\"11906\" w:h=\"16838\"/>", " sözcük", "Yazan: Işıl Yılmaz", "Bölüm 1: Mektup"]);
    has(part(&f, "word/styles.xml"), &["w:val=\"tr-TR\""]);
    let f = word(&rich_book(Language::EnglishUk), DocxStyle::Manuscript);
    has(part(&f, "word/document.xml"), &["<w:pgSz w:w=\"11906\" w:h=\"16838\"/>"]);
    has(part(&f, "word/styles.xml"), &["w:val=\"en-GB\""]);
}

#[test]
fn styles_and_lists_that_the_text_uses_exist() {
    for language in LANGUAGES {
        for style in [DocxStyle::Manuscript, DocxStyle::Reading] {
            let f = word(&rich_book(language), style);
            let doc: String = f
                .iter()
                .filter(|(n, _)| n.ends_with(".xml"))
                .map(|(_, b)| String::from_utf8_lossy(b))
                .collect();
            for (open, define) in [
                ("<w:pStyle w:val=\"", "w:styleId=\""),
                ("<w:basedOn w:val=\"", "w:styleId=\""),
                ("<w:next w:val=\"", "w:styleId=\""),
                ("<w:numId w:val=\"", "<w:num w:numId=\""),
                ("w:anchor=\"", "w:name=\""),
            ] {
                for used in doc.split(open).skip(1) {
                    let used = &used[..=used.find('"').unwrap()];
                    assert!(doc.contains(&format!("{define}{used}")), "{define}{used}");
                }
            }
            let relations = part(&f, "word/_rels/document.xml.rels");
            for used in doc.split("r:embed=\"").skip(1) {
                has(relations, &[&format!("Id=\"{}\"", &used[..used.find('"').unwrap()])]);
            }
            for target in relations.split("Target=\"").skip(1) {
                assert!(f.contains_key(&format!("word/{}", &target[..target.find('"').unwrap()])));
            }
        }
    }
}

#[test]
fn comments_become_word_comments() {
    let f = word(&rich_book(Language::EnglishUs), DocxStyle::Manuscript);
    let (doc, comments) = (part(&f, "word/document.xml"), part(&f, "word/comments.xml"));
    has(
        comments,
        &["w:author=\"Ada Marlowe\"", "w:initials=\"AM\"", "w:date=\"2027-01-31T18:20:00\"", "Too early?"],
    );
    assert_eq!(comments.matches("<w:comment ").count(), 2);
    for tag in ["<w:commentRangeStart ", "<w:commentRangeEnd ", "<w:commentReference "] {
        assert_eq!(doc.matches(tag).count(), 2, "a comment over two paragraphs is one comment");
    }
    has(
        part(&f, "word/commentsExtended.xml"),
        &["\"00000001\" w15:done=\"0\"", "\"00000002\" w15:done=\"1\""],
    );
}

#[test]
fn numbered_lists_start_again() {
    let mut b = Book::new("Lists", "", Language::EnglishUs);
    let s = b.scenes()[0];
    let item = |s: &str| Para::of(ParaKind::Numbered, s);
    b.node_mut(s).text = vec![item("a"), item("b"), Para::plain("x"), item("c")].into();
    let f = word(&b, DocxStyle::Manuscript);
    let doc = part(&f, "word/document.xml");
    let count = |n: u8| doc.matches(&format!("<w:numId w:val=\"{n}\"/>")).count();
    assert_eq!([count(2), count(3)], [2, 1]);
}

#[test]
fn reading_style_is_a_clean_book() {
    let f = word(&rich_book(Language::Turkish), DocxStyle::Reading);
    let doc = part(&f, "word/document.xml");
    has(
        doc,
        &["İçindekiler", "TOC \\o \"1-2\"", "w:val=\"TOC1\"", "w:val=\"TOC2\"", "Kısım 1: Kış", "Teşekkür"],
    );
    assert_eq!(doc.matches("<w:sectPr>").count(), 10, "every page of its own is a section");
    has(doc, &["w:val=\"FirstParagraph\"", "* * *", "Tüm hakları saklıdır", "w:val=\"EndHeading\""]);
    has_not(doc, &["w:highlight", "w:comment"]);
    assert!(!f.contains_key("word/comments.xml"));
    has(part(&f, "word/styles.xml"), &["<w:jc w:val=\"both\"/>", "Georgia"]);
    has(part(&f, "word/footer.xml"), &[" PAGE "]);
}

// --- EPUB --------------------------------------------------------------------------------

#[test]
fn epub_has_everything_shops_ask_for() {
    let book = rich_book(Language::Turkish);
    let bytes = epub(&book, book.first(), NOW).unwrap();
    assert_eq!(&bytes[30..58], b"mimetypeapplication/epub+zip");
    let f = ebook(&book);
    has(
        part(&f, "OEBPS/content.opf"),
        &[
            "<dc:identifier id=\"book-id\">urn:isbn:9780306406157<",
            "<dc:title id=\"title\">Gece Treni</dc:title>",
            "\"title-type\">subtitle<",
            "\"file-as\">Yılmaz, Işıl<",
            "<dc:language>tr</dc:language>",
            "<dc:publisher>Deniz Yayınları</dc:publisher>",
            "\"belongs-to-collection\" id=\"series\">Gece Üçlemesi<",
            "\"group-position\">2<",
            "name=\"calibre:series_index\" content=\"2\"",
            "\"dcterms:modified\">2027-01-31T18:20:00Z<",
            "properties=\"cover-image\"",
            "schema:accessibilityFeature\">alternativeText<",
            "schema:accessibilityHazard\">none<",
        ],
    );
    let nav = part(&f, "OEBPS/nav.xhtml");
    has(nav, &["İçindekiler", ">Kısım 1: Kış</a>\n<ol>", ">Bölüm 1: Mektup</a>", ">Teşekkür</a>"]);
    has(part(&f, "OEBPS/toc.ncx"), &["content=\"urn:isbn:9780306406157\"", "<text>Bölüm 1: Mektup</text>"]);
    let pages = all_pages(&f);
    has(
        &pages,
        &[
            "role=\"doc-chapter\"",
            "role=\"doc-dedication\"",
            "<em>",
            "<strong>",
            "class=\"small-caps\"",
            "<blockquote>",
            "<ul>",
            "<ol>",
            "role=\"separator\"",
            "alt=\"Eski istasyon, 1943\"",
            "<figcaption>",
        ],
    );
    has_not(&pages, &["Çok mu erken?", "mark", "comment", "yellow"]);
}

#[test]
fn epub_identifier_without_isbn_is_the_book() {
    let mut b = Book::new("T", "A", Language::EnglishUs);
    for (uid, id) in [
        ("6f1c2a34-0b1d-4e5f-8a9b-0c1d2e3f4a5b", "urn:uuid:6f1c2a34-0b1d-4e5f-8a9b-0c1d2e3f4a5b"),
        ("sample", "storyloom-sample"),
        ("", "storyloom-T-A"),
    ] {
        b.uid = uid.into();
        has(
            part(&ebook(&b), "OEBPS/content.opf"),
            &[&format!("<dc:identifier id=\"book-id\">{id}</dc:identifier>")],
        );
    }
}

#[test]
fn a_book_without_headings_still_has_contents() {
    let (_, book) = ugly_books().swap_remove(2);
    has(part(&ebook(&book), "OEBPS/nav.xhtml"), &["<a href=\"section-0002.xhtml\">Loose</a>"]);
}

/// Needs Java and epubcheck; `EPUBCHECK` is the path of its jar.
#[test]
#[ignore = "needs Java and epubcheck"]
fn epubcheck_finds_nothing() {
    let jar = std::env::var("EPUBCHECK").unwrap_or("/tmp/sl/tools/epubcheck-5.4.0/epubcheck.jar".into());
    let mut books = ugly_books();
    books.extend([("rich tr", rich_book(LANGUAGES[0])), ("rich us", rich_book(LANGUAGES[1]))]);
    books.extend(Language::ALL.map(|l| (l.name(), world::book(l))));
    let count = books.len();
    let paths = books.into_iter().map(|(name, book)| {
        let path = format!("{}/{}.epub", env!("CARGO_TARGET_TMPDIR"), name.replace(' ', "-"));
        std::fs::write(&path, epub(&book, book.first(), NOW).unwrap()).unwrap();
        path
    });
    let program = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/export/CheckAll.java");
    let run = Command::new("java").args(["-cp", &jar, program]).args(paths).output().unwrap();
    let said = String::from_utf8_lossy(&run.stdout) + String::from_utf8_lossy(&run.stderr);
    println!("{said}");
    assert!(run.status.success());
    assert_eq!(said.matches("No errors or warnings detected").count(), count);
}

/// Writes the example books to look at in Word, LibreOffice or a reader.
#[test]
#[ignore = "writes files to look at"]
fn write_examples() {
    let folder = env!("CARGO_TARGET_TMPDIR");
    let mut books = ugly_books();
    books.extend([("tr", rich_book(Language::Turkish)), ("us", rich_book(Language::EnglishUs))]);
    books.extend(Language::ALL.map(|l| (l.name(), world::book(l))));
    for (name, book) in books {
        let name = name.replace(' ', "-");
        let files = [
            ("manuscript.docx", docx(&book, book.first(), DocxStyle::Manuscript).unwrap()),
            ("reading.docx", docx(&book, book.first(), DocxStyle::Reading).unwrap()),
            ("md", markdown(&book, book.first()).into_bytes()),
            ("txt", text(&book, book.first()).into_bytes()),
        ];
        for (file, bytes) in files {
            std::fs::write(format!("{folder}/{name}.{file}"), bytes).unwrap();
        }
    }
    println!("{folder}");
}

/// Run with `--release`.
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_150_000_words() {
    let book = long(600, 250);
    let words: usize = book.scenes().iter().map(|s| book.node(*s).text.word_count()).sum();
    assert!(words >= 150_000, "{words}");
    let time = |name: &str, run: &dyn Fn() -> usize| {
        let start = std::time::Instant::now();
        let bytes = run();
        println!("{name}: {:?}, {bytes} bytes, {words} words", start.elapsed());
        assert!(start.elapsed().as_secs_f32() < 1.0, "{name}");
    };
    time("manuscript", &|| docx(&book, book.first(), DocxStyle::Manuscript).unwrap().len());
    time("reading", &|| docx(&book, book.first(), DocxStyle::Reading).unwrap().len());
    time("epub", &|| epub(&book, book.first(), NOW).unwrap().len());
    time("markdown", &|| markdown(&book, book.first()).len());
    time("text", &|| text(&book, book.first()).len());
}

// --- Markdown and text ---------------------------------------------------------------------

fn one_scene(paras: Vec<Para>) -> Book {
    let mut b = Book::new("Title", "Author", Language::EnglishUs);
    let s = b.scenes()[0];
    b.node_mut(s).text = paras.into();
    b
}
/// The Markdown of the first scene.
fn md(paras: Vec<Para>) -> String {
    let book = one_scene(paras);
    markdown(&book, book.first()).split_once("## Chapter 1\n\n").unwrap().1.trim_end().into()
}
fn styled(parts: &[(&str, Style)]) -> Vec<Para> {
    let mut p = Para::default();
    parts.iter().for_each(|(s, style)| p.push(s, Format { style: *style, ..Format::default() }));
    vec![p]
}

#[test]
fn markdown_of_a_book() {
    let mut b = one_scene(vec![
        Para::plain("One."),
        Para::of(ParaKind::Heading(1), "Inside"),
        Para::of(ParaKind::Quote, "Q1"),
        Para::of(ParaKind::Quote, "Q2"),
        Para::of(ParaKind::Bullet, "a"),
        Para::of(ParaKind::Bullet, "b"),
        Para::of(ParaKind::Numbered, "c"),
        Para::of(ParaKind::Numbered, "d"),
        Para::of(ParaKind::Image(AssetId(7)), "The caption"),
        Para::of(ParaKind::Image(AssetId(7)), ""),
        Para::plain("End."),
    ]);
    let c = b.children(b.first())[0];
    b.node_mut(c).title = "The *Star*".into();
    let s = b.add_node(c, 1, NodeKind::Scene, "").unwrap();
    b.node_mut(s).text = "Two.".into();
    assert_eq!(
        markdown(&b, b.first()),
        "# Title\n\nAuthor\n\n## Chapter 1: The \\*Star\\*\n\nOne.\n\n### Inside\n\n> Q1\n>\n> Q2\n\n\
         - a\n- b\n\n1. c\n2. d\n\nThe caption\n\nEnd.\n\n* * *\n\nTwo.\n"
    );
    assert_eq!(
        text(&b, b.first()),
        "Title\n\nAuthor\n\n\nChapter 1: The *Star*\n\nOne.\n\nInside\n\n    Q1\n\n    Q2\n\n\
         • a\n• b\n\n1. c\n2. d\n\nThe caption\n\nEnd.\n\n* * *\n\nTwo.\n"
    );
}

#[test]
fn markdown_keeps_signs_of_the_author() {
    for (source, wanted) in [
        ("5 * 3 _x_ `c` [a] <b> \\ ~", "5 \\* 3 \\_x\\_ \\`c\\` \\[a\\] \\<b> \\\\ \\~"),
        ("# not a heading", "\\# not a heading"),
        ("- no list", "\\- no list"),
        ("+ no list", "\\+ no list"),
        ("> no quote", "\\> no quote"),
        ("1984. yılında", "1984\\. yılında"),
        ("Saat 5. Sonra", "Saat 5. Sonra"),
        ("3.5 km", "3.5 km"),
        ("Tom & Ada &amp; &#38;", "Tom & Ada \\&amp; \\&\\#38;"),
        ("    not code", "not code"),
        ("— Evet — dedi. 👩‍🚀", "— Evet — dedi. 👩‍🚀"),
    ] {
        assert_eq!(md(vec![Para::plain(source)]), wanted);
    }
}

#[test]
fn markdown_emphasis_that_every_program_reads() {
    let (n, b, i) = (Style::default(), Style::BOLD, Style::ITALIC);
    let bi = b.with(i, true);
    for (parts, wanted) in [
        (vec![("a ", n), ("b", b), (" c", n)], "a **b** c"),
        (vec![("a", n), (" b ", i), ("c", n)], "a *b* c"),
        (vec![("“", n), ("Dur!", i), ("” dedi", n)], "“*Dur!*” dedi"),
        (vec![("Dur!", i), ("dedi", n)], "<em>Dur!</em>dedi"),
        (vec![("a", b), ("b", bi)], "<strong>a</strong><strong><em>b</em></strong>"),
        (vec![("a ", b), ("b", bi)], "**a** ***b***"),
        (vec![("x", Style::UNDERLINE), (" ", n), ("y", Style::STRIKE)], "<u>x</u> ~~y~~"),
        (vec![("x", Style::SMALL_CAPS)], "x"),
        (vec![("a", n), (" ", b), ("b", n)], "a b"),
    ] {
        assert_eq!(md(styled(&parts)), wanted);
    }
}

#[test]
fn a_shared_image_is_stored_once() {
    let mut b = one_scene(vec![]);
    let bytes: Arc<[u8]> = sample::png(8, 8).into();
    let id = b.add_asset("wrong name.gif", "image/jpeg", bytes);
    let s = b.scenes()[0];
    b.node_mut(s).text = vec![Para::of(ParaKind::Image(id), "a"), Para::of(ParaKind::Image(id), "b")].into();
    b.volume_mut(b.first()).info.cover = Some(id);
    let count = |f: &Files| f.keys().filter(|n| n.ends_with(".png")).count();
    assert_eq!(count(&word(&b, DocxStyle::Reading)), 1);
    assert_eq!(count(&ebook(&b)), 2, "the cover and the image");
}

/// Two books in one series: `Salt` with two chapters and `Ash` with one.
fn series() -> (Book, NodeId, NodeId) {
    let mut b = Book::new("Salt", "Ada", Language::EnglishUs);
    let one = b.first();
    let s = b.scenes()[0];
    b.node_mut(s).text = "First words of salt.".into();
    let c = b.add_node(one, usize::MAX, NodeKind::Chapter, "").unwrap();
    let s = b.add_node(c, usize::MAX, NodeKind::Scene, "").unwrap();
    b.node_mut(s).text = "More salt.".into();
    let two = b.add_volume(1, "Ash");
    let c = b.add_node(two, usize::MAX, NodeKind::Chapter, "").unwrap();
    let s = b.add_node(c, usize::MAX, NodeKind::Scene, "").unwrap();
    b.node_mut(s).text = "Only ash.".into();
    b.volume_mut(one).matter.dedication = "For salt".into();
    b.volume_mut(two).matter.dedication = "For ash".into();
    b.check();
    (b, one, two)
}

#[test]
fn every_book_of_a_series_exports_alone() {
    let (b, one, two) = series();
    let (salt, ash) = (markdown(&b, one), markdown(&b, two));
    has(&salt, &["Salt", "First words of salt.", "More salt.", "Chapter 1", "Chapter 2"]);
    has_not(&salt, &["ash"]);
    // The chapters of the second book count from one again.
    has(&ash, &["Ash", "Only ash.", "Chapter 1"]);
    has_not(&ash, &["salt", "Chapter 2"]);
    has_not(&text(&b, two), &["salt"]);

    let pages = |v| all_pages(&files(&epub(&b, v, "2027-01-01T00:00:00Z").unwrap()));
    has(&pages(one), &["More salt.", "For salt"]);
    has_not(&pages(one), &["Only ash.", "For ash"]);
    has(&pages(two), &["Only ash.", "For ash"]);
    has_not(&pages(two), &["More salt.", "For salt"]);
    let document =
        |v| part(&files(&docx(&b, v, DocxStyle::Reading).unwrap()), "word/document.xml").to_owned();
    has(&document(two), &["Only ash."]);
    has_not(&document(two), &["salt"]);
}

#[test]
fn every_book_of_a_series_has_its_own_epub_identifier() {
    let (b, one, two) = series();
    let id = |v| {
        let files = files(&epub(&b, v, "2027-01-01T00:00:00Z").unwrap());
        let page =
            files.values().filter_map(|f| std::str::from_utf8(f).ok()).find(|f| f.contains("<dc:identifier"));
        let (_, rest) = page.unwrap().split_once("<dc:identifier").unwrap();
        rest.split_once("</dc:identifier>").unwrap().0.split_once('>').unwrap().1.to_owned()
    };
    assert_ne!(id(one), id(two));
    assert!(id(one).contains(&b.uid) && id(two).contains(&b.uid));
}
