//! Books in all languages: the right letters, in the right order, in the right place.

use super::{THEMES, file, has_poppler, read, squeezed, tool};
use loom_core::{Book, Language, NodeId, NodeKind, Para, ParaKind, Script, Style, TextRef};
use loom_io::{
    FontFile,
    export::{PaperSize, PdfOptions, PdfTheme, Spot, pdf, unprintable},
};
use std::process::Command;

const SAMPLES: &str = include_str!("languages.txt");
const CJK: &[u8] = include_bytes!("../../../../assets/test-fonts/cjk.otf");

/// Stands for the fonts of the computer.
pub fn fonts() -> Vec<FontFile> {
    [Script::Japanese, Script::Chinese, Script::Hangul]
        .map(|script| FontFile { script, serif: false, bytes: CJK, index: 0 })
        .into()
}

/// Three paragraphs in a language: a story, speech, and a number.
pub fn sample(language: Language) -> Vec<&'static str> {
    let name = format!("== {language:?}");
    let lines: Vec<&str> = SAMPLES.lines().skip_while(|l| *l != name).skip(1).collect();
    let end = lines.iter().position(|l| l.starts_with("== ")).unwrap_or(lines.len());
    lines[..end].to_vec()
}

/// A novel of some chapters with all the pages around it.
pub fn novel(language: Language) -> Book {
    let lines = sample(language);
    let title: String = {
        let mut words = lines[2].split_inclusive([' ', '，', '、', '。']);
        let mut title = String::new();
        while title.chars().count() < 12 {
            title += words.next().unwrap_or("……………………");
        }
        title.trim_end_matches([' ', ',', '，', '、', '。']).into()
    };
    let mut b = Book::new(&title, language.native(), language);
    let volume = b.first();
    b.volume_mut(volume).matter.epigraph = lines[1].into();
    b.volume_mut(volume).matter.about_author = lines[0].into();
    b.trash_node(b.children(volume)[0]);
    for c in 0..3 {
        let name = ["", title.as_str(), ""][c];
        let chapter = b.add_node(volume, usize::MAX, NodeKind::Chapter, name).unwrap();
        for s in 0..2 {
            let scene = b.add_node(chapter, usize::MAX, NodeKind::Scene, "").unwrap();
            let mut paras: Vec<Para> = (0..9).map(|n| Para::plain(lines[(n + s + c) % 3])).collect();
            if (c, s) == (0, 1) {
                paras.insert(2, Para::of(ParaKind::Heading(1), title.clone()));
                paras.insert(3, Para::of(ParaKind::Quote, lines[1]));
                paras.insert(4, Para::of(ParaKind::Bullet, lines[0]));
                paras.insert(5, Para::of(ParaKind::Numbered, lines[2]));
            }
            if (c, s) == (1, 0) {
                paras[2].format_range(0..usize::MAX, |f| f.style = Style::ITALIC);
                paras[3].format_range(0..usize::MAX, |f| f.style = Style::BOLD);
            }
            b.node_mut(scene).text = paras.into();
        }
    }
    b
}

/// One scene without any other pages.
pub fn scene(language: Language, paras: Vec<Para>) -> (Book, NodeId) {
    let mut book = Book::new("", "", language);
    let volume = book.first();
    let matter = &mut book.volume_mut(volume).matter;
    (matter.title_page, matter.contents) = (false, false);
    let scene = book.scenes()[0];
    book.node_mut(scene).text = paras.into();
    (book, volume)
}

#[test]
fn every_letter_of_every_language_can_be_printed() {
    for language in Language::ALL {
        let book = novel(language);
        assert_eq!(sample(language).len(), 3, "{language:?}");
        assert_eq!(unprintable(&book, book.first(), &fonts()), [], "{language:?}");
    }
}

#[test]
fn without_a_font_of_the_computer_the_author_is_told() {
    let book = novel(Language::Japanese);
    let found = unprintable(&book, book.first(), &[]);
    assert!(found.iter().any(|u| u.sign == "夜" && matches!(u.spot, Spot::Text(TextRef::Scene(_)))));
    assert!(pdf(&book, book.first(), &PdfOptions::default(), &[]).unwrap().starts_with(b"%PDF"));
    let broken = FontFile { script: Script::Japanese, serif: true, bytes: b"no font", index: 3 };
    assert_eq!(unprintable(&book, book.first(), &[broken]), found);
    // A broken font does not stand in the way of a good one.
    let both: Vec<FontFile> = [broken].into_iter().chain(fonts()).collect();
    assert_eq!(unprintable(&book, book.first(), &both), []);
}

/// The text of the PDF, letter by letter, is the text of the book.
#[test]
fn the_words_of_every_language_can_be_copied() {
    std::thread::scope(|threads| {
        for language in Language::ALL {
            threads.spawn(move || {
                let paras: Vec<Para> =
                    sample(language).into_iter().cycle().take(12).map(Para::plain).collect();
                let wanted: String = paras.iter().map(|p| squeezed(&p.text)).collect();
                let (book, volume) = scene(language, paras);
                let bytes = pdf(&book, volume, &PdfOptions::default(), &fonts()).unwrap();
                let Some(pages) = read(&format!("copy-{language:?}.pdf"), &bytes, "-raw") else { return };
                // Without the page numbers.
                let lines = pages.iter().flat_map(|p| p.lines()).filter(|l| l.trim().parse::<u32>().is_err());
                let got: String = lines.map(squeezed).collect();
                if language.rtl() {
                    // Poppler has its own order of the words in a line and of the vowel signs.
                    let plain = |s: &str| {
                        s.replace(|c| matches!(c, '\u{64b}'..='\u{652}' | '\u{202a}'..='\u{202e}'), "")
                    };
                    let got = plain(&pages.join(" "));
                    for word in plain(&sample(language).join(" ")).split(|c: char| !c.is_alphanumeric()) {
                        assert!(got.contains(word), "{language:?}: {word}");
                    }
                } else {
                    let same = got.chars().zip(wanted.chars()).take_while(|(a, b)| a == b).count();
                    let near = |s: &str| s.chars().skip(same.saturating_sub(20)).take(50).collect::<String>();
                    assert!(got.ends_with(&wanted), "{language:?}: {} is {}", near(&wanted), near(&got));
                }
            });
        }
    });
}

#[test]
fn each_script_has_its_font_and_only_the_letters_it_uses() {
    for (language, name) in [
        (Language::Russian, "EBGaramond"),
        (Language::Greek, "EBGaramond"),
        (Language::Vietnamese, "EBGaramond"),
        (Language::Arabic, "NotoNaskhArabic"),
        (Language::Hindi, "NotoSerifDevanagari"),
        (Language::Japanese, "CJK"),
        (Language::Korean, "CJK"),
    ] {
        let book = novel(language);
        let bytes = pdf(&book, book.first(), &PdfOptions::default(), &fonts()).unwrap();
        assert!(bytes.len() < 400_000, "{language:?}: {}", bytes.len());
        let path = file(&format!("fonts-{language:?}.pdf"), &bytes);
        if !has_poppler() {
            return;
        }
        let list = Command::new("pdffonts").arg(&path).output().unwrap();
        let list = String::from_utf8_lossy(&list.stdout);
        assert!(list.contains(name), "{language:?}: {list}");
        for font in list.lines().skip(2) {
            assert!(font.contains(" yes yes yes "), "{font}");
        }
    }
}

/// A word on a page.
#[derive(Clone, Debug)]
pub struct Placed {
    pub text: String,
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

/// All words of every page with their places, or `None` without the tool.
pub fn boxes(name: &str, bytes: &[u8]) -> Option<Vec<Vec<Placed>>> {
    let html = tool("pdftotext", &["-bbox"], &file(name, bytes))?;
    let number = |line: &str, key: &str| -> f32 {
        line.split(&format!("{key}=\"")).nth(1).unwrap().split('"').next().unwrap().parse().unwrap()
    };
    let word = |line: &str| {
        let text = line.split('>').nth(1).unwrap().split('<').next().unwrap();
        // Arabic letters come as they stand, from the left.
        let arabic = text.contains(|c| matches!(c, '\u{600}'..='\u{6ff}'));
        let text = if arabic { text.chars().rev().collect() } else { text.to_string() };
        let [left, right, top, bottom] = ["xMin", "xMax", "yMin", "yMax"].map(|key| number(line, key));
        Placed { text, left, right, top, bottom }
    };
    let pages = html.split("<page ").skip(1);
    Some(pages.map(|p| p.lines().filter(|l| l.contains("<word ")).map(word).collect()).collect())
}

#[test]
fn an_arabic_book_is_a_mirror_of_an_english_one() {
    let book = novel(Language::Arabic);
    let options = PdfOptions { theme: PdfTheme::Modern, ..PdfOptions::default() };
    let bytes = pdf(&book, book.first(), &options, &[]).unwrap();
    let Some(pages) = boxes("mirror.pdf", &bytes) else { return };
    let raw = String::from_utf8_lossy(&bytes);
    assert!(raw.contains("/Direction /R2L") || raw.contains("/Direction/R2L") || !raw.contains("/Catalog"));
    let width = options.paper.width;
    let left = |page: usize| pages[page].iter().map(|w| w.left).fold(f32::MAX, f32::min);
    let right = |page: usize| width - pages[page].iter().map(|w| w.right).fold(0.0, f32::max);
    let full: Vec<usize> = (0..pages.len()).filter(|&p| pages[p].len() > 150).collect();
    assert!(full.len() > 4);
    for &p in &full {
        // The spine is at the right of the first page, and the wide margin with it.
        let (spine, edge) = if p % 2 == 0 { (right(p), left(p)) } else { (left(p), right(p)) };
        assert!(edge - spine > -20.0 && (spine - edge).abs() > 1.0, "{p}: {spine} {edge}");
        // Page numbers stand at the outer edge.
        let numbers = pages[p].iter().filter(|w| w.text.parse::<u32>().is_ok_and(|n| n < 100));
        let number = numbers.max_by(|a, b| a.bottom.total_cmp(&b.bottom)).unwrap();
        assert_eq!(number.left < width / 2.0, p % 2 == 0, "{p}: {number:?}");
    }
}

#[test]
fn arabic_lines_run_from_right_to_left() {
    let paras = vec![Para::plain("كلمة ثانية ثالثة 1943 Old House خامسة")];
    let (book, volume) = scene(Language::Arabic, paras);
    let bytes = pdf(&book, volume, &PdfOptions::default(), &[]).unwrap();
    let Some(pages) = boxes("line-order.pdf", &bytes) else { return };
    let at = |word: &str| {
        pages[0].iter().find(|w| w.text == word).unwrap_or_else(|| panic!("{word}: {pages:?}")).left
    };
    let order = ["كلمة", "ثانية", "ثالثة", "1943", "House", "Old", "خامسة"].map(at);
    assert!(order.is_sorted_by(|a, b| a > b), "{order:?}");
}

#[test]
fn an_arabic_word_in_a_turkish_novel_has_its_letters() {
    let text = "Kapının üstünde بيت الضوء yazıyordu, altında ise दीपक ve 夜 vardı.";
    let (book, volume) = scene(Language::Turkish, vec![Para::plain(text)]);
    assert_eq!(unprintable(&book, volume, &fonts()), []);
    let left = unprintable(&book, volume, &[]);
    assert_eq!(left.iter().map(|u| u.sign.as_str()).collect::<Vec<_>>(), ["夜"]);
    let bytes = pdf(&book, volume, &PdfOptions::default(), &fonts()).unwrap();
    let Some(pages) = boxes("arabic-word.pdf", &bytes) else { return };
    let at = |word: &str| {
        pages[0].iter().find(|w| w.text == word).unwrap_or_else(|| panic!("{word}: {pages:?}")).left
    };
    assert!(at("üstünde") < at("الضوء") && at("الضوء") < at("بيت") && at("بيت") < at("yazıyordu,"));
}

/// The lines of all pages as they stand on the paper. Put together from the places of the words,
/// because older versions of poppler break the lines of Japanese text where the page does not.
fn lines(language: Language, text: &str, width: f32) -> Option<Vec<String>> {
    let (book, volume) = scene(language, vec![Para::plain(text)]);
    let paper = PaperSize { name: "", width, height: 600.0 };
    let bytes = pdf(&book, volume, &PdfOptions { paper, ..PdfOptions::default() }, &fonts()).unwrap();
    let mut all = vec![];
    for mut words in boxes(&format!("lines-{language:?}-{width}.pdf"), &bytes)? {
        // Letters of another font on the same line are a little higher or lower.
        let middle = |w: &Placed| (w.top + w.bottom) / 2.0;
        words.sort_by(|a, b| middle(a).total_cmp(&middle(b)));
        for line in words.chunk_by(|a, b| middle(b) - middle(a) < 4.0) {
            let mut line: Vec<&Placed> = line.iter().collect();
            line.sort_by(|a, b| a.left.total_cmp(&b.left));
            all.push(line.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" "));
        }
    }
    Some(all.into_iter().filter(|l| l.parse::<u32>().is_err()).collect())
}

#[test]
fn no_line_starts_or_ends_with_the_wrong_sign() {
    for language in [Language::Japanese, Language::Chinese] {
        let text = sample(language).concat().repeat(3);
        for width in [150.0, 171.0, 200.0, 263.0, 330.0] {
            let Some(lines) = lines(language, &text, width) else { return };
            assert!(lines.len() > 5);
            for l in &lines {
                assert!(
                    !l.starts_with(['。', '、', '，', '」', '』', '”', '？', '：', '》', 'っ', 'ょ', 'ー']),
                    "{l}"
                );
                assert!(!l.ends_with(['「', '『', '“', '《']), "{l}");
            }
        }
    }
}

#[test]
fn small_words_stay_with_the_next_one() {
    for (language, text, bad) in [
        (Language::Polish, "a w tym domu i z tego okna w nocy o tej porze a k temu u nas ", " awziouk"),
        (Language::Czech, "a v tom domě i z toho okna k ránu s ním o tom u nás ", " avzksoui"),
    ] {
        for width in [150.0, 180.0, 230.0] {
            let Some(lines) = lines(language, &text.repeat(12), width) else { return };
            for l in &lines[..lines.len() - 1] {
                let last = l.split(' ').next_back().unwrap();
                assert!(last.len() > 1 || !bad.contains(last), "{l}");
            }
        }
    }
    for width in [150.0, 180.0, 230.0] {
        let text = "Quoi ! dit-il ; viens : « Jamais ! » Ah ? ".repeat(12);
        let Some(lines) = lines(Language::French, &text, width) else { return };
        for l in &lines {
            assert!(!l.starts_with(['!', ';', ':', '?', '»']) && !l.ends_with('«'), "{l}");
        }
    }
}

#[test]
fn every_language_in_every_look() {
    std::thread::scope(|threads| {
        for language in Language::ALL {
            threads.spawn(move || {
                let book = novel(language);
                for theme in THEMES {
                    for (paper, font_size) in
                        [(PaperSize::ALL[3], 14.0), (PaperSize { name: "", width: 80.0, height: 90.0 }, 30.0)]
                    {
                        let options = PdfOptions { paper, theme, font_size };
                        assert!(pdf(&book, book.first(), &options, &fonts()).unwrap().starts_with(b"%PDF"));
                    }
                }
            });
        }
    });
}

/// Books to look at. `CJK=…/NotoSerifCJK-VF.ttc` takes a real font, of which 0 is Japanese, 1 Korean
/// and 2 Chinese.
#[test]
#[ignore = "writes samples"]
fn samples_in_all_languages() {
    let mut fonts = fonts();
    if let Ok(path) = std::env::var("CJK") {
        let bytes: &'static [u8] = std::fs::read(path).unwrap().leak();
        let scripts = [Script::Japanese, Script::Hangul, Script::Chinese];
        fonts = (0..)
            .zip(scripts)
            .map(|(index, script)| FontFile { script, serif: true, bytes, index })
            .collect();
    }
    for language in Language::ALL {
        let book = novel(language);
        for theme in THEMES {
            let options = PdfOptions { theme, ..PdfOptions::default() };
            let bytes = pdf(&book, book.first(), &options, &fonts).unwrap();
            println!("{}", file(&format!("look-{language:?}-{theme:?}.pdf"), &bytes).display());
        }
    }
}
