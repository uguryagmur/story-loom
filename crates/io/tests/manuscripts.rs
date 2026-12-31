//! Novels as people type them in Word who never heard of heading styles. Good ones must fall into
//! chapters and scenes, nasty ones must stay whole.
//!
//! One line is one paragraph. In front of `|` stands how it looks: `b` bold, `c` centred, `r`
//! right, `i` italic, `p` on a new page. `~5` stands for five paragraphs of prose.

use loom_io::import::{Manuscript, read_docx, read_text};
use std::io::{Cursor, Write};
use zip::{ZipWriter, write::SimpleFileOptions};

const TURKISH: &str = include_str!("pdf/turkish.txt");
const ENGLISH: &str = include_str!("pdf/english.txt");

/// Look and text of every paragraph.
fn paragraphs(source: &str, prose: &str) -> Vec<(String, String)> {
    let mut prose = prose.lines().filter(|l| !l.is_empty()).cycle();
    let mut out = vec![];
    for line in source.trim_matches('\n').lines().map(str::trim) {
        if let Some(n) = line.strip_prefix('~') {
            out.extend(prose.by_ref().take(n.parse().unwrap()).map(|l| (String::new(), l.to_owned())));
            continue;
        }
        let (look, text) = line.split_once('|').unwrap_or(("", line));
        out.push((look.into(), text.trim().into()));
    }
    out
}

fn word(source: &str, prose: &str) -> Manuscript {
    let mut body = String::new();
    for (look, text) in paragraphs(source, prose) {
        let on = |sign: char, xml: &'static str| if look.contains(sign) { xml } else { "" };
        body += &format!(
            "<w:p><w:pPr>{}{}{}</w:pPr><w:r><w:rPr>{}{}</w:rPr><w:t xml:space='preserve'>{text}</w:t></w:r></w:p>",
            on('p', "<w:pageBreakBefore/>"),
            on('c', "<w:jc w:val='center'/>"),
            on('r', "<w:jc w:val='right'/>"),
            on('b', "<w:b/>"),
            on('i', "<w:i/>"),
        );
    }
    let xml = format!("<w:document xmlns:w='w'><w:body>{body}</w:body></w:document>");
    let mut zip = ZipWriter::new(Cursor::new(vec![]));
    zip.start_file("word/document.xml", SimpleFileOptions::default()).unwrap();
    zip.write_all(xml.as_bytes()).unwrap();
    let m = read_docx(&zip.finish().unwrap().into_inner()).unwrap();
    nothing_is_lost(source, prose, &m);
    m
}

/// Every word is in the text or in a title; only numbers of chapters and signs may be missing.
fn nothing_is_lost(source: &str, prose: &str, m: &Manuscript) {
    let mut there: Vec<String> = vec![];
    for c in &m.chapters {
        there.extend([c.part.clone().unwrap_or_default(), c.title.clone()]);
        there.extend(c.scenes.iter().map(|s| s.plain()));
    }
    let there = there.join("\n");
    for (_, text) in paragraphs(source, prose) {
        let numbered = text.chars().count() < 30 && !text.contains(' ')
            || ["bölüm", "BÖLÜM", "Bölüm", "Chapter", "CHAPTER", "Kısım"].iter().any(|w| text.contains(w));
        assert!(numbered || there.contains(&text), "lost: {text}");
    }
}

/// The title of every chapter with the number of its scenes.
fn shape(m: &Manuscript) -> Vec<(&str, usize)> {
    m.chapters.iter().map(|c| (c.title.as_str(), c.scenes.len())).collect()
}
fn turkish(source: &str) -> Vec<(String, usize)> {
    shape(&word(source, TURKISH)).into_iter().map(|(t, n)| (t.into(), n)).collect()
}
fn english(source: &str) -> Vec<(String, usize)> {
    shape(&word(source, ENGLISH)).into_iter().map(|(t, n)| (t.into(), n)).collect()
}
#[track_caller]
fn same(found: Vec<(String, usize)>, wanted: &[(&str, usize)]) {
    let found: Vec<_> = found.iter().map(|(t, n)| (t.as_str(), *n)).collect();
    assert_eq!(found, wanted);
}

// --- chapters ------------------------------------------------------------------------------

#[test]
fn titles_that_are_only_bold() {
    let book = "
        b|Mektup
        ~9
        b|Eski Konak
        ~12
        b|Kim var orada?
        ~8
        b|Işığın Dinlendiği Yer
        ~10";
    // Without any empty line a question is only a question.
    same(turkish(book), &[("Mektup", 1), ("Eski Konak", 1), ("Işığın Dinlendiği Yer", 1)]);
    let apart = book.replace("b|", "\nb|");
    same(
        turkish(&apart),
        &[("Mektup", 1), ("Eski Konak", 1), ("Kim var orada?", 1), ("Işığın Dinlendiği Yer", 1)],
    );
}

#[test]
fn titles_that_are_only_centred() {
    let book = "
        c|The Letter

        ~9


        c|Green Wax

        ~12


        c|Blackbirds

        ~9";
    same(english(book), &[("The Letter", 1), ("Green Wax", 1), ("Blackbirds", 1)]);
}

#[test]
fn a_title_page_a_prologue_and_the_end_are_no_titles() {
    let book = "
        cb|TUZ YOLU
        cb|Ela Aydın
        c|Roman

        cb|Prolog

        ~6

        cb|Deniz
        c|3 Mayıs 1943

        ~8

        cb|Kara
        c|İzmir

        ~8

        cb|Ada
        c|On yıl sonra

        ~8

        cb|SON";
    let m = word(book, TURKISH);
    assert_eq!(shape(&m), [("Prolog", 2), ("Deniz", 1), ("Kara", 1), ("Ada", 1)]);
    assert!(m.chapters[0].scenes[0].plain().starts_with("TUZ YOLU\nEla Aydın"));
    assert!(m.chapters[1].scenes[0].plain().starts_with("3 Mayıs 1943\n"));
    assert!(m.chapters[3].scenes[0].plain().ends_with("\nSON"));
}

#[test]
fn bold_and_centred_titles_on_new_pages_in_one_book() {
    let book = "
        cb|The Salt Road
        c|by Defne Aydın
        pb|The Letter
        ~9
        pc|Green Wax
        ~9
        pb|The Garden
        ~9
        c|KEEP OUT
        ~3
        pc|Who Is There?
        ~9";
    same(english(book), &[("The Letter", 2), ("Green Wax", 1), ("The Garden", 1), ("Who Is There?", 1)]);
}

#[test]
fn chapter_words_in_both_languages() {
    let book = "
        BİRİNCİ BÖLÜM
        ~5
        Bölüm 2
        ~5
        c|3. Bölüm
        b|Deniz
        ~5
        DÖRDÜNCÜ BÖLÜM: ATEŞ
        ~5";
    same(turkish(book), &[("", 1), ("", 1), ("Deniz", 1), ("ATEŞ", 1)]);
    let book = "
        Chapter One
        ~5
        CHAPTER TWO
        ~5
        b|Chapter Three
        c|The Garden
        ~5";
    same(english(book), &[("", 1), ("", 1), ("The Garden", 1)]);
}

#[test]
fn numbers_alone_are_chapters_also_between_prologue_and_epilogue() {
    same(turkish("1.\n~5\n2.\n~5\n3.\n~5"), &[("", 1), ("", 1), ("", 1)]);
    same(english("c|I\n~5\nc|II\n~5\nc|III\n~5"), &[("", 1), ("", 1), ("", 1)]);
    let book = "b|Prolog\n~4\n1\n~4\n2\n~4\n3\n~4\nb|Epilog\n~4";
    same(turkish(book), &[("Prolog", 1), ("", 1), ("", 1), ("", 1), ("Epilog", 1)]);
}

#[test]
fn numbers_that_start_again_are_the_scenes_of_named_chapters() {
    let book = "
        b|Deniz
        1
        ~5
        2
        ~5
        b|Kara
        1
        ~5
        2
        ~5
        3
        ~5
        b|Ada
        1
        ~5
        2
        ~5";
    same(turkish(book), &[("Deniz", 2), ("Kara", 3), ("Ada", 2)]);
}

// --- no chapters ---------------------------------------------------------------------------

#[test]
fn signs_headlines_and_emphasis_are_no_chapters() {
    let book = "
        ~9
        cb|KAPALI
        ~7
        b|Yangın Kontrol Altında
        ~9
        cb|GİRİLMEZ
        ~5
        b|Kırk Yıl Sonra Bulunan Tren
        ~8";
    same(turkish(book), &[("", 1)]);
    // The name of the book above, and a headline in it.
    let book = "
        cb|The Clock on the Wall

        ~9

        cb|MILL BURNS DOWN

        ~9";
    same(english(book), &[("", 1)]);
}

#[test]
fn a_play_and_a_chat_are_no_chapters() {
    let play = "c|ELİF\nNeredeydin bunca zaman?\nc|KEMAL\nUzakta.\n".repeat(12);
    same(turkish(&play), &[("", 1)]);
    let chat =
        format!("~6\n{}~6", "b|Ayşe\nGeliyor musun?\nb|Kemal\nYoldayım, on dakikaya oradayım.\n".repeat(6));
    same(turkish(&chat), &[("", 1)]);
}

#[test]
fn poems_stay_in_one_piece() {
    let centred = "
        ~6

        c|Denizin üstünde ince bir duman
        c|Ne gelen var ne giden
        c|Bir ışık söner uzakta

        c|Kimse bilmez adını
        c|Rüzgâr söyler geceye
        c|Bir ışık söner uzakta

        ~6";
    same(turkish(centred), &[("", 1)]);
    same(turkish(&centred.replace("c|", "")), &[("", 1)]);
    let punctuated = "
        ~6
        He opened the book and read aloud:

        The lamp is low, the tide is high,
        the garden gate is open;
        no footstep on the gravel now,
        no word that could be spoken.

        The blackbird keeps the garden wall,
        the clock has lost its number,
        and all the letters in the drawer
        are folded into slumber.

        ~6";
    same(english(punctuated), &[("", 1)]);
}

#[test]
fn letters_stay_in_one_piece() {
    let letter = "
        ~7

        r|İzmir, 3 Mayıs 1943

        Sevgili Ayşe,

        Bu mektup eline geçtiğinde ben çoktan yola çıkmış olacağım. Kapıyı kilitleme, ama ışığı da yakma.
        Anneme bir şey söyleme.

        Kemal

        ~7";
    same(turkish(letter), &[("", 1)]);
    let quoted = "
        ~7
        On the back of the photograph somebody had written:

        i|Do not wait for me. The mill is sold and the river is colder than you think.

        ~7";
    same(english(quoted), &[("", 1)]);
}

#[test]
fn talk_about_chapters_is_no_heading() {
    let book = "
        ~4
        — Birinci bölüm, dedi.
        — Bölüm 3
        Birinci bölüm.
        Bölüm 3, Elif’in en sevdiği yerdi.
        Prolog, kitabın en zor yeriydi.
        ~4
        “Bölüm 5,” diye fısıldadı.
        Üç.
        ~4";
    same(turkish(book), &[("", 1)]);
    let book = "
        ~4
        Chapter 3, as he knew, was a lie.
        Chapter two was hard to write.
        — Chapter Four, she said.
        Part one of the plan was simple.
        ~4
        Three.
        Two.
        One.
        ~4
        1943
        ~4";
    same(english(book), &[("", 1)]);
}

#[test]
fn a_text_that_is_bold_or_centred_throughout_says_nothing() {
    let bold: Vec<String> = TURKISH.lines().map(|l| format!("b|{l}")).collect();
    same(turkish(&bold.join("\n")), &[("", 1)]);
    let list = "~5\nb|Ekmek\nb|Süt\nb|Tuz\n~5\nb|Un\nb|Şeker\nb|Yağ\n~5";
    same(turkish(list), &[("", 1)]);
}

// --- scenes --------------------------------------------------------------------------------

#[test]
fn a_lone_empty_line_starts_a_scene() {
    let book = "
        Chapter One
        ~8

        ~9

        ~7
        Chapter Two
        ~8

        ~6";
    let m = word(book, ENGLISH);
    assert_eq!(shape(&m), [("", 3), ("", 2)]);
    assert_eq!(m.notes, ["New scenes start after 3 single empty lines"]);
    let text = paragraphs(book, ENGLISH).iter().map(|p| p.1.clone()).collect::<Vec<_>>().join("\r\n");
    assert_eq!(shape(&read_text(text.as_bytes())), [("", 3), ("", 2)]);
}

#[test]
fn an_empty_line_means_nothing_where_scenes_have_marks_or_all_paragraphs_have_one() {
    let marked = "Bölüm 1\n~8\n\n~8\n***\n~8\nBölüm 2\n~8";
    let m = word(marked, TURKISH);
    assert_eq!(shape(&m), [("", 2), ("", 1)]);
    assert!(m.notes[0].starts_with("1 empty line was left out"));
    same(turkish("Bölüm 1\n~8\n\n~8\n\n\n~8\nBölüm 2\n~8"), &[("", 2), ("", 1)]);
    same(turkish(&format!("Bölüm 1\n{}Bölüm 2\n~3", "~1\n\n".repeat(20))), &[("", 1), ("", 1)]);
    // Pasted from here and there: half of the paragraphs have an empty line.
    same(turkish(&"~2\n\n~1\n\n".repeat(8)), &[("", 1)]);
}
