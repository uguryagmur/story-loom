use super::*;
use crate::fonts;
use crate::{
    sample,
    theme::{ThemeKind, install_fonts},
};
use loom_core::{Book, NodeKind, Text};
use loom_io::export::pdf;
use std::process::Command;

/// The pages of a format, as she would see them.
fn pages(book: &Book, format: Format, pdf: PdfOptions) -> Sheets {
    let ctx = Context::default();
    install_fonts(&ctx);
    let edition = Edition::of(book, book.first());
    let mut out = None;
    for _ in 0..3 {
        let made = |ui: &mut Ui| {
            out = Sheets::new(ui, &Theme::of(ThemeKind::Light), &edition, format, &pdf, 250.0);
        };
        ctx.run_ui(RawInput::default(), made).textures_delta.clear();
    }
    out.unwrap()
}
fn words(page: &Page) -> String {
    let rows = page.pieces.iter().flat_map(|p| &p.text.rows[p.rows.clone()]);
    rows.map(|r| r.text() + " ").collect()
}

#[test]
fn the_story_begins_on_a_right_page_and_no_word_is_lost() {
    let mut b = sample::book();
    let first = b.scenes()[0];
    let long: String = (0..2000).map(|i| format!("w{i} ")).collect();
    b.node_mut(first).text = long.trim().into();
    for theme in [PdfTheme::Classic, PdfTheme::Modern, PdfTheme::Romantic] {
        let sheets = pages(&b, Format::Pdf, PdfOptions { theme, ..PdfOptions::default() });
        assert_eq!(sheets.story % 2, 0, "{theme:?}");
        assert_eq!(sheets.spread(sheets.spread_of(sheets.story))[1], Some(sheets.story));
        let text: String = sheets.pages.iter().map(words).collect();
        let missing: Vec<_> =
            (1..2000).filter(|i| !text.split_whitespace().any(|w| w == format!("w{i}"))).collect();
        assert!(missing.is_empty(), "{theme:?}: {missing:?}");
    }
}

#[test]
fn text_stays_on_the_page() {
    for format in [Format::Manuscript, Format::Reading, Format::Epub, Format::Pdf] {
        let sheets = pages(&sample::book(), format, PdfOptions::default());
        assert!(sheets.pages.len() > 2);
        let measure = sheets.size.x - sheets.inner - sheets.outer;
        for page in &sheets.pages {
            for piece in &page.pieces {
                for row in &piece.text.rows[piece.rows.clone()] {
                    let (x, y) = (piece.at.x + row.row.size.x, piece.at.y + row.pos.y);
                    assert!(piece.at.x > -1.0 && x < measure + 2.0, "{format:?} {x} {measure}");
                    assert!(y > 0.0 && y + row.row.size.y < sheets.size.y, "{format:?} {y}");
                }
            }
        }
    }
}

const CJK: &[u8] = include_bytes!("../../../../../../assets/test-fonts/cjk.otf");
const TEXTS: &str = include_str!("../../../../../io/tests/pdf/languages.txt");

/// A novel in one of the languages, with some of every page.
fn novel(language: Language) -> Book {
    let name = format!("== {language:?}");
    let lines: Vec<&str> = TEXTS.lines().skip_while(|l| *l != name).skip(1).take(3).collect();
    let mut b = Book::new(lines[2].split([' ', '、']).next().unwrap(), language.native(), language);
    let volume = b.first();
    b.volume_mut(volume).matter.epigraph = lines[1].into();
    b.volume_mut(volume).matter.contents = false;
    b.trash_node(b.children(volume)[0]);
    for title in ["", b.volume(volume).info.title.clone().as_str(), ""] {
        let chapter = b.add_node(volume, usize::MAX, NodeKind::Chapter, title).unwrap();
        let scene = b.add_node(chapter, usize::MAX, NodeKind::Scene, "").unwrap();
        b.node_mut(scene).text = (0..24).map(|n| Para::plain(lines[n % 3])).collect::<Vec<_>>().into();
    }
    b
}

/// The words of a PDF: page, left, top, right, bottom in points, and the word.
type Word = (usize, [f32; 4], String);
/// `None` without the `pdftotext` of poppler. Git for Windows brings that of xpdf, which has no places.
fn printed(name: &str, bytes: &[u8]) -> Option<(Vec2, Vec<Word>)> {
    let version = Command::new("pdftotext").arg("-v").output();
    if !version.is_ok_and(|v| String::from_utf8_lossy(&[v.stderr, v.stdout].concat()).contains("Poppler")) {
        let needed = cfg!(target_os = "linux") && std::env::var_os("CI").is_some();
        assert!(!needed, "pdftotext of poppler is missing: install poppler-utils");
        return None;
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    let out = Command::new("pdftotext").args(["-bbox"]).arg(&path).arg("-").output().unwrap();
    let html = String::from_utf8(out.stdout).unwrap();
    let number = |line: &str, name: &str| -> f32 {
        let at = line.find(&format!("{name}=\"")).unwrap() + name.len() + 2;
        line[at..].split('"').next().unwrap().parse().unwrap()
    };
    let (mut page, mut size, mut words) = (0, Vec2::ZERO, vec![]);
    for line in html.lines().map(str::trim) {
        if line.starts_with("<page") {
            (page, size) = (page + 1, vec2(number(line, "width"), number(line, "height")));
        } else if line.starts_with("<word") {
            let place = ["xMin", "yMin", "xMax", "yMax"].map(|n| number(line, n));
            let word = line.split_once('>').unwrap().1.trim_end_matches("</word>");
            words.push((page - 1, place, word.to_string()));
        }
    }
    Some((size, words))
}

/// Left and right edge and the rows of the text on a page of the preview, in points.
fn text_of(sheets: &Sheets, page: usize, scale: f32) -> (f32, f32, usize) {
    let left_page = sheets.spread(sheets.spread_of(page))[0] == Some(page);
    let margin = if left_page { sheets.outer } else { sheets.inner };
    let (mut left, mut right, mut rows) = (f32::MAX, 0.0f32, 0);
    for piece in &sheets.pages[page].pieces {
        for row in &piece.text.rows[piece.rows.clone()] {
            let from = margin + piece.at.x + row.pos.x;
            (left, right) = (left.min(from), right.max(from + row.row.size.x));
            rows += 1;
        }
    }
    (left / scale, right / scale, rows)
}

#[test]
fn the_preview_is_like_the_printed_book() {
    fonts::fix(CJK);
    for language in
        [Language::Arabic, Language::Hindi, Language::Japanese, Language::German, Language::Turkish]
    {
        for theme in [PdfTheme::Classic, PdfTheme::Modern, PdfTheme::Romantic] {
            let what = format!("{language:?} {theme:?}");
            let book = novel(language);
            let options = PdfOptions { theme, ..PdfOptions::default() };
            let sheets = pages(&book, Format::Pdf, options);
            let bytes = pdf(&book, book.first(), &options, &fonts::for_print()).unwrap();
            let Some((size, words)) = printed("book.pdf", &bytes) else { return };
            let scale = sheets.size.x / size.x;
            assert!((sheets.size.y / scale - size.y).abs() < 0.1, "{what}");

            // The second page of the first chapter is full.
            let story = sheets.story;
            let full = story + 1;
            let on = |page: usize| words.iter().filter(move |w| w.0 == page);
            let head = on(story).map(|w| w.1[1]).fold(f32::MAX, f32::min);
            assert!(head > 0.1 * size.y, "{what}: the story begins on page {story}");
            assert!(on(story - 1).next().is_none(), "{what}: an empty page before the story");
            let left = on(full).map(|w| w.1[0]).fold(f32::MAX, f32::min);
            let right = on(full).map(|w| w.1[2]).fold(0.0, f32::max);
            let seen = text_of(&sheets, full, scale);
            // The lines of the preview are not stretched where Arabic ends them, on the left.
            let (start, end) = if language.rtl() { (14.0, 6.0) } else { (6.0, 14.0) };
            assert!((seen.0 - left).abs() < start, "{what}: left {} is {left}", seen.0);
            assert!((seen.1 - right).abs() < end, "{what}: right {} is {right}", seen.1);

            // Lines, with those of the head and the page number.
            let mut lines: Vec<f32> = on(full).map(|w| (w.1[1] + w.1[3]) / 2.0).collect();
            lines.sort_by(f32::total_cmp);
            // Signs of other fonts and vowel signs make some words higher.
            lines.dedup_by(|a, b| (*a - *b).abs() < 9.0);
            assert!(lines.len().abs_diff(seen.2) <= 2, "{what}: {} lines are {}", seen.2, lines.len());
        }
    }
}

#[test]
fn the_words_of_the_pages_are_in_the_language_of_the_book() {
    fonts::fix(CJK);
    let text = |language, format| {
        let sheets = pages(&novel(language), format, PdfOptions::default());
        let pieces = sheets.pages.iter().flat_map(|p| &p.pieces);
        pieces.map(|p| p.text.job.text.clone() + "\n").collect::<String>()
    };
    for (language, chapter) in
        [(Language::German, "Kapitel 1"), (Language::Hindi, "अध्याय 1"), (Language::Japanese, "第一章")]
    {
        assert!(text(language, Format::Pdf).contains(chapter), "{language:?}");
    }
    let edition = |language| {
        let book = novel(language);
        measures::front_page(&Edition::of(&book, book.first()))
    };
    for language in [Language::German, Language::Hindi] {
        let front = edition(language);
        let seen = text(language, Format::Manuscript);
        assert!(!front.length.is_empty() && seen.contains(&front.length), "{seen}");
        assert!(seen.contains(&front.author), "{seen}");
    }
}

/// The first line of a paragraph is set by itself, because of its indent.
#[test]
fn no_word_is_lost_where_letters_join() {
    fonts::fix(CJK);
    for language in [Language::Arabic, Language::Hindi] {
        let mut book = novel(language);
        let scenes = book.scenes();
        let text = book.node(scenes[0]).text.plain();
        let mut words = text.split_whitespace().filter(|w| !w.contains(|c: char| c.is_ascii_digit())).cycle();
        let mut numbers = 100..700;
        let paras = (0..20).map(|_| {
            let one: Vec<String> =
                numbers.by_ref().take(30).map(|n| format!("{} {n}", words.next().unwrap())).collect();
            Para::plain(one.join(" "))
        });
        book.node_mut(scenes[0]).text = paras.collect::<Vec<_>>().into();
        for scene in &scenes[1..] {
            book.node_mut(*scene).text = Text::default();
        }
        let sheets = pages(&book, Format::Pdf, PdfOptions::default());
        let seen: String = sheets.pages.iter().map(self::words).collect();
        let found = seen.split(|c: char| !c.is_ascii_digit()).filter(|n| n.len() == 3);
        let mut found: Vec<u32> = found.map(|n| n.parse().unwrap()).collect();
        found.sort_unstable();
        assert_eq!(found, (100..700).collect::<Vec<_>>(), "{language:?}");
    }
}

#[test]
fn an_arabic_book_opens_from_the_right() {
    let sheets = pages(&novel(Language::Arabic), Format::Pdf, PdfOptions::default());
    let story = sheets.story;
    assert_eq!(sheets.spread(sheets.spread_of(story)), [Some(story), Some(story - 1)]);
    let sheets = pages(&novel(Language::Arabic), Format::Reading, PdfOptions::default());
    assert_eq!(sheets.spread(0), [Some(1), Some(0)]);
}

#[test]
fn a_footnote_is_a_small_number() {
    let mut b = sample::book();
    let mut para = Para::plain("Suna waited");
    para.push_note(Arc::new(Text::from("Until six.")), Default::default());
    para.push(" for the ferry.", Default::default());
    let first = b.scenes()[0];
    b.node_mut(first).text = vec![para].into();
    let sheets = pages(&b, Format::Pdf, PdfOptions::default());
    let text: String = sheets.pages.iter().map(words).collect();
    assert!(text.contains("waited¹ for the ferry."), "{text}");
}

/// `cargo test -p storyloom --lib pictures_of_the_pages -- --ignored` writes target/shots/pages-*.png.
#[test]
#[ignore = "writes pictures"]
fn pictures_of_the_pages() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&folder).unwrap();
    for kind in [ThemeKind::Light, ThemeKind::Dark, ThemeKind::Parchment] {
        fonts::fix(CJK);
        let paint = move |ui: &mut Ui| {
            install_fonts(ui.ctx());
            let t = Theme::of(kind);
            let all = ui.max_rect();
            ui.painter().rect_filled(all, 0.0, t.bg);
            let languages = [Language::Arabic, Language::Hindi, Language::Japanese, Language::German];
            for (row, language) in languages.into_iter().enumerate() {
                let book = novel(language);
                let edition = Edition::of(&book, book.first());
                let shown = [(Format::Pdf, 1), (Format::Pdf, 0), (Format::Manuscript, 0)];
                for (column, (format, further)) in shown.into_iter().enumerate() {
                    // The font for tests has not all signs of its first page.
                    if format == Format::Manuscript && language == Language::Japanese {
                        continue;
                    }
                    let Some(s) = Sheets::new(ui, &t, &edition, format, &PdfOptions::default(), 250.0) else {
                        continue;
                    };
                    let number = if format == Format::Pdf { s.spread_of(s.story) + further } else { 0 };
                    let min = all.min + vec2(column as f32 * 530.0, row as f32 * 400.0);
                    s.paint(ui, &t, Rect::from_min_size(min, vec2(530.0, 400.0)), number);
                }
            }
        };
        let mut h = egui_kittest::Harness::builder().with_size(vec2(1590.0, 1600.0)).wgpu().build_ui(paint);
        h.run_steps(4);
        h.render().unwrap().save(folder.join(format!("pages-{kind:?}.png"))).unwrap();
    }
}

#[test]
fn an_arabic_book_stands_at_the_right() {
    let mut b = sample::book();
    b.language = loom_core::Language::Arabic;
    for id in b.scenes() {
        b.node_mut(id).text =
            "كان البحر هادئا في الميناء ولم يكن هناك أحد سوى Ela. ".repeat(12).as_str().into();
    }
    for format in [Format::Manuscript, Format::Reading, Format::Epub, Format::Pdf] {
        let sheets = pages(&b, format, PdfOptions::default());
        let measure = sheets.size.x - sheets.inner - sheets.outer;
        let mut full = 0;
        for piece in sheets.pages.iter().flat_map(|p| &p.pieces) {
            for row in &piece.text.rows[piece.rows.clone()] {
                let ink = row.row.visuals.mesh.calc_bounds();
                if !ink.is_positive() {
                    continue;
                }
                let (left, right) = (ink.left(), ink.right());
                let at = piece.at.x + row.pos.x;
                assert!(at + left > -2.0 && at + right < measure + 4.0, "{format:?} {at} {ink} {measure}");
                full += usize::from((at + right - measure).abs() < 4.0);
            }
        }
        assert!(full > 20, "{format:?} {full}");
    }
}
