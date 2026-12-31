//! Whole books turned into PDF and read back with poppler, where it is installed.

use loom_core::{Align, Book, Format, Language, NodeKind, Para, ParaKind, Style, Text};
use loom_io::export::{PaperSize, PdfOptions, PdfTheme, pdf};
use std::{
    path::PathBuf,
    process::Command,
    sync::{Arc, LazyLock},
    time::Instant,
};

#[path = "pdf/kinds.rs"]
mod kinds;
#[path = "pdf/languages.rs"]
mod languages;

const THEMES: [PdfTheme; 3] = [PdfTheme::Classic, PdfTheme::Modern, PdfTheme::Romantic];
const TURKISH: &str = include_str!("pdf/turkish.txt");
const ENGLISH: &str = include_str!("pdf/english.txt");

fn file(name: &str, bytes: &[u8]) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

/// Whether the tools of poppler are there. Git for Windows brings a `pdftotext` of xpdf, which knows
/// neither places nor the letters of the world, and counts as none. The computers that test every
/// change must have the right one, or nobody would notice that these tests do nothing.
fn has_poppler() -> bool {
    static FOUND: LazyLock<bool> = LazyLock::new(|| {
        let out = Command::new("pdftotext").arg("-v").output();
        let found =
            out.is_ok_and(|o| String::from_utf8_lossy(&[o.stderr, o.stdout].concat()).contains("Poppler"));
        let needed = cfg!(target_os = "linux") && std::env::var_os("CI").is_some();
        assert!(found || !needed, "pdftotext of poppler is missing: install poppler-utils");
        found
    });
    *FOUND
}

/// The output of a tool of poppler, or `None` if it is not installed.
fn tool(name: &str, args: &[&str], path: &PathBuf) -> Option<String> {
    if !has_poppler() {
        return None;
    }
    let out = Command::new(name).args(args).arg(path).arg("-").output().unwrap();
    assert!(out.status.success(), "{name}: {}", String::from_utf8_lossy(&out.stderr));
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}
/// The text of every page.
fn read(name: &str, bytes: &[u8], order: &str) -> Option<Vec<String>> {
    let text = tool("pdftotext", &["-enc", "UTF-8", order], &file(name, bytes))?;
    let mut pages: Vec<String> = text.split('\u{c}').map(Into::into).collect();
    pages.pop();
    Some(pages)
}
fn squeezed(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace() && *c != '-').collect()
}

fn picture() -> Arc<[u8]> {
    let mut out = std::io::Cursor::new(vec![]);
    let shade = |x: u32, y: u32| image::Luma([(120 + (x / 5 + y / 3) % 100) as u8]);
    image::GrayImage::from_fn(900, 500, shade).write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner().into()
}

/// A book with every kind of page and paragraph.
fn novel(language: Language) -> Book {
    let turkish = language == Language::Turkish;
    let word = |en: &'static str, tr: &'static str| if turkish { tr } else { en };
    let source = if turkish { TURKISH } else { ENGLISH };
    let title = word("The Clock on the Wall", "Işığın Dinlendiği Yer");
    let mut b = Book::new(title, word("Eleanor Fitch", "Şule Çağlayan İnci"), language);
    b.volume_mut(b.first()).info.subtitle = word("A Novel", "Roman").into();
    b.volume_mut(b.first()).info.publisher = word("Riverbank Press", "İğde Yayınları").into();
    b.volume_mut(b.first()).matter.copyright = word(
        "Copyright © 2027 Eleanor Fitch\n\nAll rights reserved. No part of this book may be reproduced in any form without written permission of the author, except for short quotations in reviews.\n\nFirst edition\nISBN 978-0-00-000000-0",
        "Telif hakkı © 2027 Şule Çağlayan İnci\n\nTüm hakları saklıdır. Tanıtım için yapılacak kısa alıntılar dışında yazarın yazılı izni olmaksızın hiçbir yolla çoğaltılamaz.\n\nBirinci baskı\nISBN 978-0-00-000000-0",
    )
    .into();
    let v = b.first();
    b.volume_mut(v).matter.dedication =
        word("For my mother,\nwho kept the lamp lit", "Anneme,\nışığı hiç söndürmeyen").into();
    b.volume_mut(b.first()).matter.epigraph = word(
        "Time is the longest distance between two places.\n— Tennessee Williams",
        "Ne içindeyim zamanın, ne de büsbütün dışında.\n— Ahmet Hamdi Tanpınar",
    )
    .into();
    b.volume_mut(b.first()).matter.acknowledgements = source.lines().nth(2).unwrap().into();
    b.volume_mut(b.first()).matter.about_author = source.lines().nth(5).unwrap().into();

    b.trash_node(b.children(b.first())[0]);
    let titles = if turkish {
        [
            "Mektup",
            "Çengelköy’de Bir Gece",
            "",
            "Pirinç Anahtarın Açtığı Son Kapı ve Ardındaki Sessizlik",
            "Şafak",
        ]
    } else {
        ["The Letter", "A Man at the Gate", "", "In Which the Plaster Cracks and Nobody Is Surprised", "Dawn"]
    };
    let lines: Vec<&str> = source.lines().collect();
    let volume = b.first();
    let mut parent = volume;
    for (i, title) in titles.into_iter().enumerate() {
        if i % 3 == 0 {
            let name = if i == 0 { word("Winter", "Kış") } else { word("Spring", "İlkbahar") };
            parent = b.add_node(volume, usize::MAX, NodeKind::Part, name).unwrap();
        }
        let c = b.add_node(parent, usize::MAX, NodeKind::Chapter, title).unwrap();
        for s in 0..3 {
            let id = b.add_node(c, usize::MAX, NodeKind::Scene, "").unwrap();
            let shift = if s == 0 { [0, 2, 6, 9, 3][i] } else { i * 7 + s * 5 };
            let count = lines.len() + 3 * i - 4 * s;
            let mut paras: Vec<Para> =
                (0..count).map(|n| Para::plain(lines[(shift + n) % lines.len()])).collect();
            if i == 1 && s == 1 {
                extras(&mut b, &mut paras, turkish);
            }
            b.node_mut(id).text = paras.into();
        }
    }
    b
}

fn extras(b: &mut Book, paras: &mut Vec<Para>, turkish: bool) {
    let style = |s| Format { style: s, ..Format::default() };
    let mut mixed = Para::plain(if turkish { "Defterde " } else { "In the notebook " });
    for (text, s) in [
        ("italic", Style::ITALIC),
        (", ", Style::default()),
        ("bold", Style::BOLD),
        (", ", Style::default()),
        ("both of them", Style::BOLD.with(Style::ITALIC, true)),
        (", ", Style::default()),
        ("underlined words", Style::UNDERLINE),
        (", ", Style::default()),
        ("struck out words", Style::STRIKE),
        (" and ", Style::default()),
        ("Small Capitals", Style::SMALL_CAPS),
        (" 😀 followed one another in no order at all.", Style::default()),
    ] {
        mixed.push(text, style(s));
    }
    let quote = |i: usize| Para::of(ParaKind::Quote, paras[i].text.clone());
    let picture = b.add_asset("clock.png", "image/png", picture());
    let right = Para { align: Align::Right, ..Para::plain(if turkish { "Kemal" } else { "Edmund" }) };
    let more = [
        mixed,
        Para::of(ParaKind::Heading(1), if turkish { "Birinci defter" } else { "The first notebook" }),
        quote(3),
        quote(0),
        right,
        Para::of(ParaKind::Heading(2), if turkish { "Yapılacaklar" } else { "Things to do" }),
        Para::of(ParaKind::Bullet, if turkish { "Anahtarı bul" } else { "Find the key" }),
        Para::of(ParaKind::Bullet, paras[2].text.clone()),
        Para::of(ParaKind::Numbered, if turkish { "Su" } else { "Water" }),
        Para::of(ParaKind::Numbered, if turkish { "Ekmek" } else { "Bread" }),
        paras[1].clone(),
        Para::of(
            ParaKind::Image(picture),
            if turkish { "Mutfaktaki saat" } else { "The clock in the kitchen" },
        ),
        paras[4].clone(),
    ];
    paras.splice(6..6, more);
}

/// Chapters of about 3000 words.
fn long(language: Language, words: usize) -> Book {
    let source = if language == Language::Turkish { TURKISH } else { ENGLISH };
    let lines: Vec<&str> = source.lines().collect();
    let mut b = Book::new("Long", "Author", language);
    b.trash_node(b.children(b.first())[0]);
    let (mut count, mut n) = (0, 0);
    while count < words {
        let c = b.add_node(b.first(), usize::MAX, NodeKind::Chapter, "Again").unwrap();
        let s = b.add_node(c, 0, NodeKind::Scene, "").unwrap();
        let mut paras = vec![];
        let mut here = 0;
        while here < 3000 {
            // Other neighbours every time, so that no two pages are the same.
            let line = lines[(n * 7 + n / lines.len()) % lines.len()];
            here += line.split_whitespace().count();
            paras.push(Para::plain(line));
            n += 1;
        }
        count += here;
        b.node_mut(s).text = paras.into();
    }
    b
}

/// Replaces every third word with a made-up one: a real novel has tens of thousands of different
/// words.
fn varied(mut book: Book) -> Book {
    const SYLLABLES: [&str; 24] = [
        "ka", "le", "min", "dor", "ta", "ri", "ses", "lan", "mu", "ge", "ber", "is", "yo", "nel", "su",
        "par", "ti", "kol", "ve", "ram", "bu", "den", "la", "sin",
    ];
    let mut seed = 7usize;
    for id in book.scenes() {
        let text = book.node(id).text.plain();
        let words = text.split(' ').enumerate().map(|(i, w)| {
            if i % 3 != 0 || w.contains('\n') {
                return w.to_string();
            }
            seed = (seed * 1_103_515_245 + 12_345) % (1 << 31);
            (0..2 + seed / 64 % 3).map(|k| SYLLABLES[(seed >> (8 + 5 * k)) % 24]).collect()
        });
        let words: Vec<String> = words.collect();
        book.node_mut(id).text = words.join(" ").as_str().into();
    }
    book
}

/// Paragraphs with places where a line may not end, and formats that change inside words.
fn awkward(source: &str) -> Vec<Para> {
    let style = |n: usize| Format { style: Style(n as u8), ..Format::default() };
    let mut out = vec![];
    for (i, line) in source.lines().filter(|l| l.len() > 40).enumerate() {
        out.push(Para::plain(line.replace(' ', "\u{a0}")));
        // The first words, a little longer every time, up to more than one line.
        let words: Vec<&str> = line.split(' ').take(4 + i % 12).collect();
        out.push(Para::plain(format!("{} —", words.join("\u{a0}"))));
        let mut pieces = Para::default();
        for (n, c) in line.chars().enumerate() {
            pieces.push(&c.to_string(), style(n / (1 + i % 5) % 16));
        }
        out.push(pieces);
        let mut glued = Para::default();
        for (n, word) in words.iter().enumerate() {
            glued.push(word, style(n % 3));
        }
        out.push(glued);
    }
    out
}

/// The whole text of the PDF is the whole text of the book, letter by letter.
#[test]
fn every_word_is_printed_once_and_in_order() {
    let options = [
        PdfOptions::default(),
        PdfOptions { paper: PaperSize::ALL[3], theme: PdfTheme::Modern, font_size: 12.5 },
    ];
    for (language, source, chapter) in
        [(Language::Turkish, TURKISH, "Bölüm"), (Language::EnglishUs, ENGLISH, "Chapter")]
    {
        let mut book = long(language, 6000);
        let last = *book.scenes().last().unwrap();
        book.node_mut(last).text = awkward(source).into();
        let first = book.first();
        let matter = &mut book.volume_mut(first).matter;
        (matter.title_page, matter.contents) = (false, false);
        let mut text = String::new();
        for (i, s) in book.scenes().iter().enumerate() {
            text += &format!("{chapter} {} Again {} ", i + 1, book.node(*s).text.plain());
        }
        for (n, options) in options.iter().enumerate() {
            let bytes = pdf(&book, first, options, &[]).unwrap();
            let Some(pages) = read(&format!("order-{language:?}-{n}.pdf"), &bytes, "-raw") else { return };
            // Without running heads and page numbers.
            let mut got = String::new();
            for page in &pages {
                let mut lines: Vec<&str> = page.lines().filter(|l| !l.trim().is_empty()).collect();
                lines.pop_if(|l| matches!(l.trim(), "Author" | "Long"));
                lines.pop_if(|l| l.trim().parse::<u32>().is_ok());
                got.push_str(&squeezed(&lines.concat()));
            }
            let (got, text): (Vec<char>, Vec<char>) =
                (got.chars().collect(), squeezed(&text).chars().collect());
            let same = got.iter().zip(&text).take_while(|(a, b)| a == b).count();
            let near =
                |s: &[char]| s[same.saturating_sub(40)..s.len().min(same + 40)].iter().collect::<String>();
            assert!(got == text, "{language:?} {n}: {} is printed as {}", near(&text), near(&got));
        }
    }
}

#[test]
fn the_contents_name_the_right_pages() {
    let book = novel(Language::Turkish);
    for theme in THEMES {
        let bytes = pdf(&book, book.first(), &PdfOptions { theme, ..PdfOptions::default() }, &[]).unwrap();
        let Some(pages) = read(&format!("contents-{theme:?}.pdf"), &bytes, "-layout") else { return };
        assert_eq!(pages.len() % 2, 0);
        let contents = pages.iter().position(|p| p.contains("İçindekiler")).unwrap();
        assert_eq!(contents % 2, 0, "on a right-hand page");
        let first = pages.iter().position(|p| p.trim_start().starts_with("Kısım 1")).unwrap();
        for title in ["Mektup", "Çengelköy’de Bir Gece", "Şafak", "Yazar Hakkında"] {
            let line = pages[contents].lines().find(|l| l.contains(title)).unwrap();
            let digits = line.rsplit(|c: char| !c.is_ascii_digit()).next().unwrap();
            let number: usize = digits.parse().unwrap_or_else(|_| panic!("{line}"));
            let page = &pages[first + number - 1];
            assert!(page.contains(title), "{title} is not on page {number}: {page}");
            assert_eq!(number % 2, 1);
            assert_eq!(page.trim_end().lines().last().unwrap().trim(), digits);
        }
        assert!(pages[1].trim().is_empty() && pages[first - 1].trim().is_empty());
        assert!(pages[3].contains("Telif hakkı"));
    }
}

#[test]
fn comments_and_highlights_stay_out() {
    let mut book = Book::new("T", "A", Language::EnglishUs);
    let mut para = Para::plain("");
    let marked = Format {
        highlight: Some(loom_core::Highlight::Yellow),
        comment: Some(loom_core::CommentId(7)),
        ..Format::default()
    };
    para.push("Marked words.", marked);
    let scene = book.scenes()[0];
    book.node_mut(scene).text = vec![para].into();
    let marked = pdf(&book, book.first(), &PdfOptions::default(), &[]).unwrap();
    book.node_mut(scene).text = "Marked words.".into();
    assert_eq!(marked, pdf(&book, book.first(), &PdfOptions::default(), &[]).unwrap());
}

#[test]
fn the_same_book_gives_the_same_file() {
    let book = novel(Language::EnglishUs);
    assert_eq!(
        pdf(&book, book.first(), &PdfOptions::default(), &[]).unwrap(),
        pdf(&book, book.first(), &PdfOptions::default(), &[]).unwrap()
    );
}

fn with_scenes(texts: &[&str]) -> Book {
    let mut book = Book::new("", "", Language::EnglishUs);
    book.trash_node(book.children(book.first())[0]);
    for t in texts {
        let c = book.add_node(book.first(), usize::MAX, NodeKind::Chapter, "").unwrap();
        let s = book.add_node(c, 0, NodeKind::Scene, "").unwrap();
        book.node_mut(s).text = Text::from(*t);
    }
    book
}

#[test]
fn odd_books_still_print() {
    let endless = "a".repeat(5000);
    let books = [
        Book::default(),
        with_scenes(&[]),
        Book::new("", "", Language::Turkish),
        with_scenes(&["One.", "Two.", "Three.", "", "Five."]),
        with_scenes(&[
            &endless,
            "\u{200d}\u{fe0f}",
            "\n\n\n",
            "👩‍👩‍👧👍🏽 كتاب 書",
            "\u{ad}\u{ad} \u{a0}",
            "“",
            "—",
            "“‘A",
        ]),
        with_scenes(&[ENGLISH, TURKISH]),
    ];
    let papers = [PaperSize::ALL[1], PaperSize::ALL[3], PaperSize { name: "", width: 72.0, height: 72.0 }];
    std::thread::scope(|threads| {
        for theme in THEMES {
            let books = &books;
            threads.spawn(move || {
                for paper in papers {
                    for font_size in [4.0, 11.0, 30.0, 72.0] {
                        for (i, book) in books.iter().enumerate() {
                            let made = pdf(book, book.first(), &PdfOptions { paper, theme, font_size }, &[]);
                            let fine = made.is_ok_and(|b| b.starts_with(b"%PDF"));
                            assert!(fine, "{i} {paper:?} {theme:?} {font_size}");
                        }
                    }
                }
            });
        }
    });
}

#[test]
fn a_broken_image_is_an_error_with_its_name() {
    let mut book = Book::new("T", "A", Language::EnglishUs);
    let id = book.add_asset("map.png", "image/png", vec![1, 2, 3].into());
    let scene = book.scenes()[0];
    book.node_mut(scene).text = vec![Para::of(ParaKind::Image(id), "")].into();
    let error = pdf(&book, book.first(), &PdfOptions::default(), &[]).unwrap_err().to_string();
    assert!(error.contains("map.png"), "{error}");
}

/// Files to look at: `cargo test --release -p loom-io --test pdf -- --ignored --nocapture`.
#[test]
#[ignore = "writes samples and measures the time"]
fn samples() {
    for language in [Language::Turkish, Language::EnglishUs] {
        for theme in THEMES {
            let book = novel(language);
            let bytes =
                pdf(&book, book.first(), &PdfOptions { theme, ..PdfOptions::default() }, &[]).unwrap();
            println!("{}", file(&format!("{language:?}-{theme:?}.pdf"), &bytes).display());
        }
        for words in [150_000, 300_000] {
            let book = varied(long(language, words));
            let start = Instant::now();
            let bytes = pdf(&book, book.first(), &PdfOptions::default(), &[]).unwrap();
            let time = start.elapsed();
            let path = file(&format!("{language:?}-{words}.pdf"), &bytes);
            println!("{} {time:?} {} KB", path.display(), bytes.len() / 1024);
        }
    }
}
