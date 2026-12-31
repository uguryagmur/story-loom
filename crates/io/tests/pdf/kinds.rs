//! Footnotes, tables and screenplays on real pages.

use super::{
    ENGLISH, THEMES, file, languages,
    languages::{Placed, boxes, scene},
};
use loom_core::{Book, Format, Language, NodeId, NodeKind, Para, ParaKind, Screen, Table, Text};
use loom_io::export::{PaperSize, PdfOptions, PdfTheme, pdf, unprintable};
use std::sync::Arc;

/// Words that are easy to find again: `n1 n2 n3 …`.
fn counted(letter: &str, words: usize) -> String {
    (1..=words).map(|n| format!("{letter}{n}")).collect::<Vec<_>>().join(" ")
}
fn noted(text: &str, note: &str, rest: &str) -> Para {
    let mut para = Para::plain(text);
    para.push_note(Arc::new(Text::from(note)), Format::default());
    para.push(rest, Format::default());
    para
}
fn made(name: &str, paras: Vec<Para>) -> Option<Vec<Vec<Placed>>> {
    let (book, volume) = scene(Language::EnglishUs, paras);
    printed(name, &book, volume)
}
fn printed(name: &str, book: &Book, volume: NodeId) -> Option<Vec<Vec<Placed>>> {
    boxes(&format!("kinds-{name}.pdf"), &pdf(book, volume, &PdfOptions::default(), &[]).unwrap())
}
/// Page and box of a word that is there once.
fn find<'a>(pages: &'a [Vec<Placed>], word: &str) -> (usize, &'a Placed) {
    let all = pages.iter().enumerate().flat_map(|(i, p)| p.iter().map(move |w| (i, w)));
    let found: Vec<_> = all.filter(|(_, w)| w.text == word).collect();
    assert_eq!(found.len(), 1, "{word}: {found:?}");
    found[0]
}
fn height(w: &Placed) -> f32 {
    w.bottom - w.top
}

#[test]
fn a_footnote_stands_at_the_foot_of_its_page() {
    let mut paras: Vec<Para> = ENGLISH.lines().take(9).map(Para::plain).collect();
    paras.insert(4, noted("Here is asign", "Firstnote with a few words.", " and more."));
    paras.push(noted("The lastline", "Secondnote.", ""));
    let Some(pages) = made("foot", paras) else { return };
    for (sign, note) in [("asign", "Firstnote"), ("lastline", "Secondnote.")] {
        let find = |word: &str| {
            let all = pages.iter().enumerate().flat_map(|(i, p)| p.iter().map(move |w| (i, w)));
            all.into_iter().find(|(_, w)| w.text.contains(word)).unwrap_or_else(|| panic!("{word}"))
        };
        let ((at, sign), (page, note)) = (find(sign), find(note));
        assert_eq!(at, page);
        assert!(note.top > sign.bottom && height(note) < 0.9 * height(sign), "{sign:?} {note:?}");
        // Nothing but the page number is below the notes.
        let text =
            pages[page].iter().filter(|w| w.top > note.bottom && !w.text.chars().all(|c| c.is_ascii_digit()));
        assert!(text.clone().all(|w| height(w) < 0.95 * height(sign)), "{:?}", text.collect::<Vec<_>>());
    }
}

/// The numbers before the notes `Note…`, from top to bottom.
fn numbers(pages: &[Vec<Placed>]) -> Vec<String> {
    let mut all = vec![];
    for page in pages {
        let mut notes: Vec<&Placed> = page.iter().filter(|w| w.text == "Note").collect();
        notes.sort_by(|a, b| a.top.total_cmp(&b.top));
        for note in notes {
            let number = page.iter().find(|w| w.right < note.left && (w.top - note.top).abs() < 1.0);
            all.push(number.map_or(String::new(), |w| w.text.clone()));
        }
    }
    all
}

#[test]
fn footnotes_are_counted_in_each_chapter() {
    let mut book = Book::new("", "", Language::EnglishUs);
    let volume = book.first();
    let matter = &mut book.volume_mut(volume).matter;
    (matter.title_page, matter.contents) = (false, false);
    book.trash_node(book.children(volume)[0]);
    for _ in 0..2 {
        let chapter = book.add_node(volume, usize::MAX, NodeKind::Chapter, "").unwrap();
        for _ in 0..2 {
            let scene = book.add_node(chapter, usize::MAX, NodeKind::Scene, "").unwrap();
            let mut heading = noted("A heading", "Note of a heading.", "");
            heading.kind = ParaKind::Heading(1);
            let mut table = Table::new(1, 1);
            table.rows[0][0] = "Cell".into();
            let mut caption = Para::table(table, "Caption");
            caption.push_note(Arc::new("Note of a caption.".into()), Format::default());
            book.node_mut(scene).text = vec![heading, noted("Words", "Note of words.", "."), caption].into();
        }
    }
    let Some(pages) = printed("chapters", &book, volume) else { return };
    assert_eq!(numbers(&pages), ["1", "2", "3", "4", "5", "6"].repeat(2));
}

#[test]
fn a_long_footnote_goes_on_at_the_next_page() {
    let mut paras: Vec<Para> = ENGLISH.lines().chain(ENGLISH.lines()).take(24).map(Para::plain).collect();
    paras.insert(2, noted("Look below", &counted("n", 500), "."));
    let Some(pages) = made("long-note", paras) else { return };
    let on: Vec<usize> = (1..=500).map(|n| find(&pages, &format!("n{n}")).0).collect();
    assert!(on.is_sorted() && on[499] > on[0] && on[499] < on[0] + 4, "{} {}", on[0], on[499]);
    assert_eq!(pages.iter().position(|p| p.iter().any(|w| w.text == "Look")), Some(on[0]));
    // Text and notes share the pages.
    let size = height(find(&pages, "n300").1);
    let large = pages[on[499]].iter().filter(|w| height(w) > size * 1.1).count();
    assert!(large > 20, "{large}");
    for page in &pages {
        assert!(page.iter().all(|w| w.bottom < PaperSize::ALL[1].height.max(700.0)));
    }
}

fn cells(rows: usize, columns: usize, text: impl Fn(usize, usize) -> String) -> Table {
    let mut table = Table::new(rows, columns);
    for (r, row) in table.rows.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate() {
            *cell = text(r, c).as_str().into();
        }
    }
    table
}

#[test]
fn a_table_repeats_its_head_and_keeps_its_rows_whole() {
    let words = |r: usize, c: usize| match r {
        0 => format!("Head{c}"),
        _ => (0..3 + r * 7 % 9).map(|w| format!("r{r}c{c}w{w}")).collect::<Vec<_>>().join(" "),
    };
    let table = Table { header: true, widths: vec![1, 3, 2], ..cells(24, 3, words) };
    let paras = vec![
        Para::plain(ENGLISH.lines().next().unwrap()),
        Para::table(table, "Thecaption"),
        Para::plain("After"),
    ];
    let Some(pages) = made("table", paras) else { return };
    let with: Vec<usize> = (0..pages.len())
        .filter(|&p| {
            pages[p].iter().any(|w| w.text.starts_with("r"))
                && pages[p].iter().any(|w| w.text.contains("c0w"))
        })
        .collect();
    assert!(with.len() > 1);
    for &p in &with {
        let head = pages[p].iter().find(|w| w.text == "Head0").expect("each page has the head");
        assert!(pages[p].iter().filter(|w| w.text.contains("c0w")).all(|w| w.top > head.top));
    }
    for r in 1..24 {
        let on: Vec<usize> = (0..3)
            .flat_map(|c| (0..3 + r * 7 % 9).map(move |w| (c, w)))
            .map(|(c, w)| find(&pages, &format!("r{r}c{c}w{w}")).0)
            .collect();
        assert!(on.iter().all(|p| *p == on[0]), "row {r} is torn");
        // Cells start at the same height and columns stand side by side.
        let [a, b, c] = [0, 1, 2].map(|c| find(&pages, &format!("r{r}c{c}w0")).1);
        assert!((a.top - b.top).abs() < 0.1 && (b.top - c.top).abs() < 0.1);
        assert!(b.left - a.left < c.left - b.left, "the shares of the columns");
    }
    let caption = find(&pages, "Thecaption");
    assert_eq!(caption.0, find(&pages, "r23c0w0").0);
}

#[test]
fn a_very_high_row_is_torn_and_wide_words_break() {
    let words = |r: usize, c: usize| match (r, c) {
        (1, 0) => counted("h", 700),
        (2, 1) => "x".repeat(300),
        _ => format!("cell{r}{c}"),
    };
    let mut table = cells(4, 2, words);
    table.rows[3][0] = vec![Para::plain("one1"), Para::plain("two2"), Para::plain("three3")].into();
    let Some(pages) = made("high", vec![Para::table(table, "")]) else { return };
    let on: Vec<usize> = (1..=700).map(|n| find(&pages, &format!("h{n}")).0).collect();
    assert!(on.is_sorted() && on[699] > on[0]);
    let [one, two, three] = ["one1", "two2", "three3"].map(|w| find(&pages, w).1);
    assert!(one.top < two.top && two.top < three.top && one.left == two.left);
    let width = PdfOptions::default().paper.width;
    assert!(pages.iter().flatten().all(|w| w.left > 20.0 && w.right < width - 20.0));
}

#[test]
fn quotation_marks_in_a_cell_stand_at_its_edge() {
    let table = cells(1, 3, |_, _| "“Oh,” he said. ".repeat(12));
    let Some(pages) = made("flush", vec![Para::table(table, "")]) else { return };
    let edge = find_all(&pages, "“Oh,”")[0].left;
    let starts = find_all(&pages, "“Oh,”").into_iter().filter(|w| (w.left - edge).abs() < 8.0);
    let starts: Vec<f32> = starts.map(|w| w.left).collect();
    assert!(starts.len() > 2 && starts.iter().all(|x| (x - edge).abs() < 0.1), "{starts:?}");
}
fn find_all<'a>(pages: &'a [Vec<Placed>], word: &str) -> Vec<&'a Placed> {
    pages.iter().flatten().filter(|w| w.text == word).collect()
}

#[test]
fn an_arabic_table_starts_at_the_right() {
    let table = cells(2, 3, |r, c| [["أول", "ثاني", "ثالث"], ["رابع", "خامس", "سادس"]][r][c].into());
    let (book, volume) = scene(Language::Arabic, vec![Para::table(table, "")]);
    let Some(pages) = printed("arabic", &book, volume) else { return };
    let at = ["أول", "ثاني", "ثالث"].map(|w| find(&pages, w).1.left);
    assert!(at[0] > at[1] && at[1] > at[2], "{at:?}");
}

/// A little film; `lead` lines of action push it down the page.
fn film(lead: usize) -> Vec<Para> {
    let screen = |s, text: &str| Para::of(ParaKind::Screen(s), text);
    let mut out: Vec<Para> = (0..lead).map(|_| screen(Screen::Action, "Rain.")).collect();
    out.extend([
        screen(Screen::Scene, "Int. lighthouse – night"),
        screen(Screen::Action, "The lamp turns."),
        screen(Screen::Character, "Eleanor"),
        screen(Screen::Parenthetical, "(whispering)"),
        screen(Screen::Dialogue, ENGLISH.lines().next().unwrap()),
        screen(Screen::Transition, "Cut to:"),
    ]);
    out
}

#[test]
fn a_screenplay_has_its_usual_places() {
    let Some(pages) = made("film", film(0)) else { return };
    let left = find(&pages, "INT.").1.left;
    let edge = pages[0].iter().map(|w| w.right).fold(0.0, f32::max);
    let part = |x: f32| (x - left) / (edge - left);
    assert!((part(find(&pages, "ELEANOR").1.left) - 0.37).abs() < 0.02);
    assert!((part(find(&pages, "(whispering)").1.left) - 0.27).abs() < 0.02);
    assert!(part(find(&pages, "TO:").1.right) > 0.98);
    let (top, bottom) = (find(&pages, "(whispering)").1.bottom, find(&pages, "TO:").1.top);
    let said: Vec<&Placed> = pages[0].iter().filter(|w| w.top > top - 2.0 && w.bottom < bottom).collect();
    assert!(said.len() > 10);
    assert!(said.iter().all(|w| part(w.left) > 0.17 && part(w.right) < 0.80));
}

#[test]
fn a_name_in_a_screenplay_never_stands_alone_at_the_foot() {
    for lead in 8..28 {
        let Some(pages) = made(&format!("film-{lead}"), film(lead)) else { return };
        let (page, name) = find(&pages, "ELEANOR");
        assert_eq!(find(&pages, "(whispering)").0, page);
        let place = find(&pages, "(whispering)").1.bottom;
        assert!(pages[page].iter().any(|w| w.top > place - 2.0 && w.left < name.left), "{lead}");
        let (page, _) = find(&pages, "INT.");
        assert_eq!(find(&pages, "lamp").0, page, "{lead}");
    }
}

#[test]
fn signs_in_footnotes_and_cells_are_found() {
    let table = cells(1, 1, |_, _| "😀".into());
    let (book, volume) = scene(Language::EnglishUs, vec![noted("A", "🦊", ""), Para::table(table, "")]);
    let signs: Vec<String> = unprintable(&book, volume, &[]).into_iter().map(|u| u.sign).collect();
    assert_eq!(signs, ["🦊", "😀"]);
}

#[test]
fn all_kinds_print_on_every_page() {
    std::thread::scope(|threads| {
        for language in [Language::EnglishUs, Language::Arabic, Language::Japanese, Language::Hindi] {
            for theme in THEMES {
                threads.spawn(move || {
                    let (book, volume) = everything(language);
                    for (width, font_size) in [(432.0, 11.0), (72.0, 72.0), (200.0, 30.0)] {
                        let paper = PaperSize { name: "", width, height: width * 1.5 };
                        let options = PdfOptions { paper, theme, font_size };
                        assert!(
                            pdf(&book, volume, &options, &languages::fonts()).unwrap().starts_with(b"%PDF")
                        );
                    }
                });
            }
        }
    });
}

/// Footnotes, a long table and a screenplay between ordinary paragraphs.
fn everything(language: Language) -> (Book, NodeId) {
    let lines = languages::sample(language);
    let spaced = language.spaced();
    let piece = |n: usize, long: usize| -> String {
        let line = lines[n % 3];
        if spaced {
            line.split(' ').skip(n % 5).take(long).collect::<Vec<_>>().join(" ")
        } else {
            line.chars().skip(n % 5).take(long * 2).collect()
        }
    };
    let mut paras: Vec<Para> =
        (0..6).map(|n| noted(&piece(n, 14), &lines[(n + 1) % 3].repeat(1 + n / 5), lines[n % 3])).collect();
    paras.push(Para::plain(lines[1]));
    let table = cells(16, 3, |r, c| if r == 0 { piece(c, 1) } else { piece(r + c, 1 + (r * 5 + c * 3) % 9) });
    paras.push(Para::table(Table { header: true, widths: vec![2, 3, 3], ..table }, piece(1, 6)));
    paras.extend(lines.iter().map(|l| Para::plain(*l)));
    for (screen, long) in [
        (Screen::Scene, 4),
        (Screen::Action, 40),
        (Screen::Character, 1),
        (Screen::Parenthetical, 2),
        (Screen::Dialogue, 30),
        (Screen::Character, 1),
        (Screen::Dialogue, 12),
        (Screen::Transition, 2),
    ] {
        paras.push(Para::of(ParaKind::Screen(screen), piece(long, long)));
    }
    paras.extend(lines.iter().map(|l| Para::plain(*l)));
    scene(language, paras)
}

/// Books to look at.
#[test]
#[ignore = "writes samples"]
fn samples_of_all_kinds() {
    for language in
        [Language::EnglishUs, Language::Turkish, Language::Arabic, Language::Japanese, Language::Hindi]
    {
        let (book, volume) = everything(language);
        for theme in [PdfTheme::Classic, PdfTheme::Modern, PdfTheme::Romantic] {
            let bytes =
                pdf(&book, volume, &PdfOptions { theme, ..PdfOptions::default() }, &languages::fonts())
                    .unwrap();
            println!("{}", file(&format!("kinds-{language:?}-{theme:?}.pdf"), &bytes).display());
        }
    }
}
