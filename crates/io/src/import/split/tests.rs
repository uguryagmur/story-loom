use super::*;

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
    let m = split(lines);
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
fn a_comment_on_a_heading_moves_to_the_text() {
    let mut h = styled(1, "Chapter 1");
    h.para.format_range(0..9, |f| f.comment = Some(CommentId(0)));
    let m = split(vec![h, text("  First words.")]);
    let p = m.chapters[0].scenes[0].para(0);
    assert_eq!((p.text.as_str(), p.marks[0].end), ("First words.", 5));
    assert_eq!(p.marks[0].format.comment, Some(CommentId(0)));
}
