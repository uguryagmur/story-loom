use super::*;
use loom_core::CommentId;

fn text(s: &str) -> Line {
    Line { para: Para::plain(s), ..Line::default() }
}
fn styled(level: u8, s: &str) -> Line {
    Line { role: Role::Heading(level), ..text(s) }
}
fn centred(s: &str) -> Line {
    let mut l = text(s);
    l.para.align = Align::Center;
    l
}
fn page(l: Line) -> Line {
    Line { new_page: true, ..l }
}
/// `part/title[scene|scene]` for every chapter; paragraphs are joined with a space.
fn shape(lines: Vec<Line>) -> String {
    let m = split(lines, &mut Remarks::default());
    let chapters: Vec<String> = m
        .chapters
        .iter()
        .map(|c| {
            let part = c.part.as_ref().map_or(String::new(), |p| format!("{p}/"));
            let scenes: Vec<String> = c.scenes.iter().map(|s| s.plain().replace('\n', " ")).collect();
            format!("{part}{}[{}]", c.title, scenes.join("|"))
        })
        .collect();
    let title = if m.title.is_empty() { String::new() } else { format!("{}: ", m.title) };
    title + &chapters.join(" ")
}
fn typed(s: &str) -> String {
    shape(s.lines().map(text).collect())
}

#[test]
fn one_level_of_headings_makes_chapters() {
    let lines = vec![
        styled(2, "Chapter 1: The Sea"),
        text("a"),
        styled(2, "Bölüm 2"),
        text("b"),
        styled(3, "x"),
        text("c"),
    ];
    assert_eq!(shape(lines), "The Sea[a] [b x c]");
    let lines = vec![
        styled(1, "1. The Sea"),
        text("a"),
        styled(1, "10. Yıl"),
        text("b"),
        styled(1, "III"),
        text("c"),
    ];
    assert_eq!(shape(lines), "The Sea[a] 10. Yıl[b] [c]");
}

#[test]
fn two_levels_make_parts_and_chapters() {
    let lines = |last: &str| {
        vec![
            styled(1, "Prologue"),
            text("p"),
            styled(1, "Winter"),
            styled(2, "One"),
            text("a"),
            styled(2, "Snow"),
            text("b"),
            styled(1, "Part 2: Spring"),
            text("Epigraph."),
            styled(2, last),
            text("c"),
        ]
    };
    assert_eq!(shape(lines("Sun")), "Prologue[p] Winter/[a] Snow[b] Spring/Sun[Epigraph.|c]");
    // Headings below only some chapters stay in the text.
    let lines =
        vec![styled(1, "A"), styled(2, "x"), text("a"), styled(2, "y"), text("b"), styled(1, "B"), text("c")];
    assert_eq!(shape(lines), "A[x a y b] B[c]");
    let lines =
        vec![styled(1, "Chapter 1"), styled(2, "The Sea"), text("a"), styled(1, "Chapter 2"), text("b")];
    assert_eq!(shape(lines), "The Sea[a] [b]");
}

#[test]
fn a_single_highest_heading_is_the_title() {
    let lines = |t| vec![styled(1, t), styled(2, "A"), text("a"), styled(2, "B"), text("b")];
    assert_eq!(shape(lines("Salt")), "Salt: A[a] B[b]");
    assert_eq!(shape(lines("Part One")), "/A[a] B[b]");
}

#[test]
fn title_style() {
    let title = |s| Line { role: Role::Title, ..text(s) };
    assert_eq!(shape(vec![title("Tuz"), title("Yolu"), text("a")]), "Tuz Yolu: [a]");
    let lines = vec![title("One"), text("a"), title("Sea"), text("b"), title("Sky"), text("c")];
    assert_eq!(shape(lines), "[a] Sea[b] Sky[c]");
}

#[test]
fn typed_headings_without_styles() {
    assert_eq!(
        typed("Prolog\np\nBÖLÜM BİR\na\n2. Bölüm: Deniz\nb\nEpilog\ne"),
        "Prolog[p] [a] Deniz[b] Epilog[e]"
    );
    assert_eq!(typed("Birinci Kısım\nBölüm 1\na\nBölüm 2\nb\nİkinci Kısım\nBölüm 3\nc"), "/[a] [b] /[c]");
    assert_eq!(
        typed("Chapter 1\nTHE SEA\nIt was cold.\nChapter 2\nHe said no."),
        "THE SEA[It was cold.] [He said no.]"
    );
    assert_eq!(
        typed("Chapter 1\na\nChapter two was hard to write.\nb"),
        "[a Chapter two was hard to write. b]"
    );
}

#[test]
fn contents_typed_by_hand_are_not_chapters() {
    let list = "Bölüm 1\nBölüm 2\nBölüm 3\n\nBölüm 1\na\nBölüm 2\nb\nBölüm 3\nc";
    assert_eq!(typed(list), "[Bölüm 1 Bölüm 2 Bölüm 3|a] [b] [c]");
}

#[test]
fn numbers_as_headings_or_scenes() {
    assert_eq!(typed("1\na\n2\nb\n1984\nc"), "[a] [b 1984 c]");
    assert_eq!(typed("IV\na\nV\nb"), "[a] [b]");
    assert_eq!(typed("a\nOne.\nTwo.\nThree.\nb"), "[a One. Two. Three. b]");
    assert_eq!(typed("Chapter 1\n1\na\n2\nb\nChapter 2\nc"), "[a|b] [c]");
    assert_eq!(shape(vec![centred("1. Sea"), text("a"), centred("2. Sky"), text("b")]), "Sea[a] Sky[b]");
    assert_eq!(typed("1. Buy milk\n2. Buy bread"), "[1. Buy milk 2. Buy bread]");
}

#[test]
fn pages_as_chapters() {
    let long = "word ".repeat(40);
    let long = long.trim();
    let lines = vec![centred("Salt"), text("by Ela"), page(centred("The Sea")), text(long), page(text(long))];
    assert_eq!(shape(lines), format!("The Sea[Salt by Ela|{long}] [{long}]"));
    assert_eq!(shape(vec![text(long), page(text("b"))]), format!("[{long}] [b]"));
    let lines = vec![styled(1, "A"), text("a"), page(text("b")), page(styled(1, "B")), text("c")];
    assert_eq!(shape(lines), "A[a|b] B[c]");
}

#[test]
fn scenes_by_marks_and_empty_lines() {
    assert_eq!(typed("a\n***\n\n#\nb\nc\n* * *"), "[a|b c]");
    assert_eq!(typed("a\nb\n\n\nc\nd\n\ne\nf"), "[a b|c d e f]");
    assert_eq!(typed("a\n\nb\n\nc\n\nd\n\n\n\ne"), "[a b c d|e]");
    assert_eq!(typed("\n\n\na\n\n\n"), "[a]");
}

#[test]
fn nothing_and_only_headings() {
    assert_eq!(shape(vec![]), "");
    assert_eq!(typed("\n\n***\n"), "");
    assert_eq!(shape(vec![styled(1, "Part 1"), styled(1, "Part 2: End")]), "/[] End/[]");
    assert_eq!(shape(vec![styled(1, "Chapter 1"), styled(1, "Chapter 2")]), "[] []");
}

#[test]
fn comments_and_footnotes_on_a_heading_move_to_the_text() {
    let mut remarks = Remarks::default();
    let mut h = styled(1, "Chapter 1");
    let mut star = text("***");
    for (star_line, range) in [(false, 0..7), (false, 8..9), (true, 0..3)] {
        let p = if star_line { &mut star.para } else { &mut h.para };
        let remark = remarks.add(loom_core::Comment { text: range.start.to_string(), ..Default::default() });
        remarks.put(p, vec![(range, On { remark, beside: false })]).unwrap();
    }
    h.para.push_note(Arc::new("Dipnot.".into()), Format::default());
    let mut m = split(vec![h, text("  First words."), star, text("Last")], &mut remarks);
    let (comments, lost) = remarks.settle(&mut m.chapters[0].scenes.iter_mut().collect::<Vec<_>>());
    let p = m.chapters[0].scenes[0].para(0);
    assert_eq!((p.text.as_str(), p.marks[0].end), ("First words.\u{fffc}", 5));
    assert_eq!((p.marks[0].format.comment, p.notes[0].plain().as_str()), (Some(CommentId(0)), "Dipnot."));
    let said: Vec<_> = comments.iter().map(|c| c.text.as_str()).collect();
    assert_eq!((said, lost.len(), m.chapters[0].title.as_str()), (vec!["0\n8", "0"], 0, ""));
}

/// Lines that begin like a heading but whose first words belong to the sentence or the name.
const NO_NUMBERS: [&str; 14] = [
    "Kitap bir kenarda duruyordu.",
    "Birinci kitap masadaydı.",
    "İkinci kısım zordu!",
    "Yirmi üçüncü bölüm onun en sevdiği bölümdü.",
    "Üçüncü Bölüm, dedi Elif.",
    "Bölüm 3, Elif’in en sevdiği yerdi.",
    "Kitap 3. rafta duruyordu.",
    "Kısım iki en uzun olanıydı…",
    "— Birinci bölüm, dedi.",
    "— Bölüm 3",
    "Part one of the plan was simple.",
    "Part I Remember",
    "Chapter One was about Ada.",
    "Book two, the red one, was gone.",
];

#[test]
fn a_sentence_at_the_top_of_a_page_stays_whole() {
    for line in NO_NUMBERS {
        let got = shape(vec![text("a"), page(text(line)), text("b")]);
        assert!(got.contains(line), "{line}: {got}");
        if line.ends_with(['.', '!', '…']) {
            assert_eq!(got, format!("[a|{line} b]"));
        }
    }
    assert_eq!(shape(vec![text("a"), page(text("Bölüm 3 Deniz")), text("b")]), "Deniz[a|b]");
}

#[test]
fn a_heading_that_is_a_sentence_or_a_name_keeps_all_its_words() {
    for line in NO_NUMBERS.into_iter().chain(["I, Claudius", "Bir, iki, üç", "One, two, three"]) {
        for heading in [styled(1, line), centred(line), page(centred(line))] {
            let got = shape(vec![heading, text("b"), centred("2. x"), text("c")]);
            assert!(got.contains(line), "{line}: {got}");
        }
    }
}

#[test]
fn clean_headings_lose_only_their_number() {
    for (line, title) in [
        ("Chapter 3", ""),
        ("Chapter Three.", ""),
        ("Bölüm 3", ""),
        ("BÖLÜM ÜÇ", ""),
        ("3. Bölüm", ""),
        ("- Bölüm 7 -", ""),
        ("Birinci Bölüm", ""),
        ("Birinci bölüm.", ""),
        ("Yirmi Üçüncü Bölüm", ""),
        ("Yirmi Üçüncü Bölüm: Kış Bitti mi?", "Kış Bitti mi?"),
        ("On İkinci Bölüm - Kış Bitti mi?", "Kış Bitti mi?"),
        ("BÖLÜM 3 – KİM GELDİ?", "KİM GELDİ?"),
        ("Chapter 3: He said no.", "He said no."),
    ] {
        for heading in [styled(1, line), page(text(line)), centred(line)] {
            assert_eq!(shape(vec![heading, text("b")]), format!("{title}[b]"), "{line}");
        }
    }
    for (line, title) in [
        ("Kısım II: Dönüş", "Dönüş"),
        ("KISIM II", ""),
        ("İkinci Kısım", ""),
        ("Kitap Bir – Deniz", "Deniz"),
        ("Birinci Kitap", ""),
    ] {
        for heading in [styled(1, line), page(text(line)), centred(line)] {
            assert_eq!(shape(vec![heading, text("b")]), format!("{title}/[b]"), "{line}");
        }
    }
}

#[test]
fn parts_stand_before_their_pages() {
    let long = "word ".repeat(40);
    let long = long.trim();
    let lines = vec![
        text("Birinci Kısım"),
        page(text(long)),
        page(text(long)),
        page(text("İkinci Kısım")),
        page(text(long)),
    ];
    assert_eq!(shape(lines), format!("/[{long}] [{long}] /[{long}]"));
}

#[test]
fn endless_headings_are_quick() {
    let m = split((0..200_000).map(|_| text("Chapter 1")).collect(), &mut Remarks::default());
    assert!(m.word_count() > 0);
    let threes = (0..150_000).map(|i| if i % 4 == 3 { text("x") } else { text(&format!("Chapter 1: {i}")) });
    split(threes.collect(), &mut Remarks::default());
    let bold = |i: usize| match i % 4 {
        3 => text("x"),
        _ => centred("a"),
    };
    split((0..200_000).map(bold).collect(), &mut Remarks::default());
}

/// Number and title without a mark between them, one case for each decision.
#[test]
fn a_title_comes_apart_from_its_number() {
    for (line, title) in [
        ("Chapter 3 The Sea", "The Sea"),
        ("CHAPTER 3 THE SEA", "THE SEA"),
        ("Chapter Three The Sea", "The Sea"),
        ("Bölüm 3 Deniz", "Deniz"),
        ("BÖLÜM 3 DENİZ", "DENİZ"),
        ("Bölüm Üç Deniz", "Deniz"),
        ("3. Bölüm Deniz", "Deniz"),
        ("Üçüncü Bölüm Deniz", "Deniz"),
        ("Bölüm III Kim Geldi?", "Kim Geldi?"),
        ("Kapitel 3 Das Meer", "Das Meer"),
        ("Drittes Kapitel Das Meer", "Das Meer"),
        ("Chapitre trois La mer", "La mer"),
        ("Tercer capítulo El mar", "El mar"),
        ("3. luku Meri", "Meri"),
        ("Глава третья Море", "Море"),
        ("الفصل الثالث البحر", "البحر"),
        ("अध्याय तीन समुद्र", "समुद्र"),
        ("第三章 海", "海"),
        ("제3장 바다", "바다"),
        // The number counts what follows, or the words are a sentence.
        ("Chapter One Hundred Ways to Leave", "Chapter One Hundred Ways to Leave"),
        ("Chapter One More Time", "Chapter One More Time"),
        ("Chapter One Day", "Chapter One Day"),
        ("Chapter 2 Years Later", "Chapter 2 Years Later"),
        ("Bölüm Bir Gün", "Bölüm Bir Gün"),
        ("Bölüm 3 Yıl Sonra", "Bölüm 3 Yıl Sonra"),
        ("Kapitel Zwei Jahre später", "Kapitel Zwei Jahre später"),
        ("Chapter One was the hardest", "Chapter One was the hardest"),
        ("Bölüm üç daha uzundu", "Bölüm üç daha uzundu"),
        ("Chapter 3, She Said", "Chapter 3, She Said"),
        // A single letter can be a word.
        ("Chapter I Remember", "Chapter I Remember"),
        ("Capitolo I Promessi Sposi", "Capitolo I Promessi Sposi"),
        // No number at all.
        ("Part Time", "Part Time"),
        ("Chapter Onerous Duties", "Chapter Onerous Duties"),
        ("Bölüm Birlikte", "Bölüm Birlikte"),
    ] {
        assert_eq!(shape(vec![styled(1, line), text("a")]), format!("{title}[a]"), "{line}");
    }
    let next = |a: &str, b: &str| shape(vec![styled(1, a), text("a"), styled(1, b), text("b")]);
    assert_eq!(next("Chapter I The Sea", "Chapter II The Land"), "The Sea[a] The Land[b]");
    assert_eq!(next("Chapter Four Rain", "Chapter Two Men"), "Rain[a] Chapter Two Men[b]");
    assert_eq!(next("Chapter 1 Rain", "Chapter Seven Dwarfs"), "Rain[a] Chapter Seven Dwarfs[b]");
}

#[test]
fn numbers_in_order_make_headings_of_plain_lines() {
    let shape = |s: &str| typed(&s.replace('/', "\n"));
    assert_eq!(shape("Bölüm 1 Deniz/a/Bölüm 2 Dağ/b"), "Deniz[a] Dağ[b]");
    assert_eq!(shape("第一章初见/a/第二章离别/b"), "初见[a] 离别[b]");
    assert_eq!(shape("a/Bölüm 7 Deniz/b"), "[a Bölüm 7 Deniz b]");
    assert_eq!(shape("Chapter 1/a/Chapter 2 Havana was hot./b"), "[a Chapter 2 Havana was hot. b]");
    assert_eq!(shape("Drei/a/Vier/b"), "[a] [b]");
    assert_eq!(shape("Elf/a"), "[Elf a]");
    // Typed by hand at the start, then the book.
    assert_eq!(
        shape("Bölüm 1 A/Bölüm 2 B/Bölüm 3 C/x/Bölüm 1 A/a/Bölüm 2 B/b"),
        "A[Bölüm 1 A Bölüm 2 B Bölüm 3 C x|a] B[b]"
    );
}

#[test]
fn named_scenes_begin_new_scenes() {
    assert_eq!(typed("Kapitel 1\nSzene 1\na\nSzene 2: Nacht\nb"), "[Szene 1 a|Szene 2: Nacht b]");
    assert_eq!(typed("Chapter 1\nScene 1\na\nScene 2\nb"), "[Scene 1 a Scene 2 b]");
}
