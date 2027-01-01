use super::*;
use proptest::prelude::*;

const BOLD: Format = Format { style: Style::BOLD, highlight: None, comment: None, change: None };
fn p(para: usize, byte: usize) -> Pos {
    Pos::new(para, byte)
}

/// "a sea¹ and² b" and a table.
fn with_inner() -> Text {
    let mut para = Para::plain("a sea");
    para.push_note(Arc::new("Black".into()), Format::default());
    para.push(" and", BOLD);
    para.push_note(Arc::new("Second note".into()), BOLD);
    para.push(" b", Format::default());
    let mut table = Table::new(2, 2);
    table.rows[1][0] = "cell".into();
    vec![para, Para::table(table, "caption"), Para::plain("end")].into()
}

#[test]
fn footnotes_go_where_their_words_go() {
    let mut t = with_inner();
    t.check();
    assert_eq!(t.readable()[0], "a sea [Black] and [Second note] b");
    let half = Pos::new(0, "a sea\u{fffc} an".len());
    assert_eq!(t.slice(half..t.end()).readable()[0], "d [Second note] b");
    t.insert(half..half, "\n", Format::default());
    assert_eq!(t.readable()[..2], ["a sea [Black] an", "d [Second note] b"]);
    t.delete(half..Pos::new(1, 0));
    t.format(p(0, 0)..p(0, 9), |f| f.style = Style::ITALIC);
    t.check();
    assert_eq!(t, {
        let mut same = with_inner();
        same.format(p(0, 0)..p(0, 9), |f| f.style = Style::ITALIC);
        same
    });
    let sign = Pos::new(0, 5);
    t.delete(sign..t.next(sign));
    t.check();
    assert_eq!(t.readable()[0], "a sea and [Second note] b");
    // Pasted from elsewhere the sign means nothing.
    t.insert(p(0, 0)..p(0, 0), "x\u{fffc}y", Format::default());
    t.check();
    assert_eq!(t.plain().lines().next(), Some("xya sea and b"));
}

#[test]
fn inner_texts_are_found_and_changed() {
    let mut t = with_inner();
    let all: Vec<_> = t.inners().map(|(at, x)| (at, x.plain())).collect();
    assert_eq!(all.len(), 6);
    for (at, words) in &all {
        assert_eq!(t.inner(*at).unwrap().plain(), *words);
    }
    let second = Inner { para: 0, part: Part::Note(1) };
    assert_eq!(t.note_at(t.sign_of(second).unwrap()), Some(second));
    assert_eq!(t.note_at(p(0, 0)), None);
    *t.inner_mut(second).unwrap() = "new".into();
    *t.inner_mut(Inner { para: 1, part: Part::Cell(1, 1) }).unwrap() = "last".into();
    assert_eq!(t.readable(), ["a sea [Black] and [new] b", "caption", " | ", "cell | last", "end"]);
    assert_eq!(t.inner(Inner { para: 1, part: Part::Cell(2, 0) }), None);
    assert_eq!(t.inner_mut(Inner { para: 2, part: Part::Note(0) }), None);
    assert_eq!(t.word_count(), 4 + 1 + 1 + 2 + 1);
}

#[test]
fn tables_stand_alone_like_pictures() {
    let mut t = with_inner();
    t.delete(p(0, 0)..p(0, 0));
    // Words put behind the caption get a paragraph of their own.
    let end = Pos::new(1, 7);
    t.insert(end..end, "The", Format::default());
    t.check();
    assert_eq!(t.para(1).table.as_ref().unwrap().rows.len(), 2);
    assert_eq!(t.slice(p(0, 0)..p(2, 0)).para(1), t.para(1));
    assert!(t.simple().is_simple() && !t.is_simple());
    assert_eq!(t.simple().readable()[3], "cell | ");
    let gone = p(0, 3)..p(2, 3);
    t.delete(gone);
    t.check();
    assert_eq!(t.readable(), ["a s", "end"]);
}

#[test]
fn typing_and_splitting() {
    let mut t = Text::from("Gece çöktü.");
    let end = t.insert(p(0, 4)..p(0, 4), " yavaşça", Format::default());
    assert_eq!(t.plain(), "Gece yavaşça çöktü.");
    let end = t.insert(end..end, "\n", Format::default());
    assert_eq!((t.plain().as_str(), end), ("Gece yavaşça\n çöktü.", p(1, 0)));
    assert_eq!(t.delete(t.prev(end)..end), p(0, "Gece yavaşça".len()));
    assert_eq!(t.plain(), "Gece yavaşça çöktü.");
}

#[test]
fn enter_after_heading_keeps_the_heading() {
    let mut t: Text = vec![Para::of(ParaKind::Heading(1), "Title")].into();
    t.insert(p(0, 5)..p(0, 5), "\n", Format::default());
    assert_eq!(t.para(0).kind, ParaKind::Heading(1));
    assert_eq!(t.paras().len(), 2);
}

#[test]
fn formatting_merges_and_splits() {
    let mut t = Text::from("one two three");
    t.format(p(0, 4)..p(0, 7), |f| f.style = Style::BOLD);
    assert_eq!(t.para(0).marks, [Mark { start: 4, end: 7, format: BOLD }]);
    t.format(p(0, 7)..p(0, 13), |f| f.style = Style::BOLD);
    assert_eq!(t.para(0).marks.len(), 1);
    assert!(t.all_have(p(0, 4)..p(0, 13), Style::BOLD));
    assert!(!t.all_have(p(0, 3)..p(0, 13), Style::BOLD));
    t.format(p(0, 0)..p(0, 13), |f| f.style = Style::default());
    assert!(t.para(0).marks.is_empty());
}

#[test]
fn typing_continues_the_style_but_not_the_comment() {
    let mut t = Text::from("word");
    t.format(p(0, 0)..p(0, 4), |f| {
        f.style = Style::BOLD;
        f.comment = Some(CommentId(1));
    });
    assert_eq!(t.para(0).typing_format(4), BOLD);
    assert_eq!(t.para(0).typing_format(0), Format::default());
}

#[test]
fn blocks_keep_their_own_paragraph() {
    let brk: Text = vec![Para::of(ParaKind::SceneBreak, "")].into();
    let mut t = Text::from("before after");
    let end = t.replace(p(0, 6)..p(0, 6), &brk);
    t.check();
    assert_eq!(t.plain(), "before\n\n after");
    assert_eq!((t.para(1).kind, end), (ParaKind::SceneBreak, p(2, 0)));
    let end = t.insert(p(1, 0)..p(1, 0), "x", Format::default());
    t.check();
    assert_eq!((t.plain().as_str(), end), ("before\n\nx\n after", p(2, 1)));
}

#[test]
fn words_of_a_caption_are_words_and_not_the_picture() {
    let picture = ParaKind::Image(AssetId(7));
    let t: Text = vec![Para::plain("above"), Para::of(picture, "Old house"), Para::plain("below")].into();
    let kinds = |a, b| t.slice(a..b).paras().iter().map(|p| p.kind).collect::<Vec<_>>();
    const BODY: ParaKind = ParaKind::Body;
    assert_eq!(kinds(p(1, 4), p(1, 9)), [BODY]);
    assert_eq!(kinds(p(1, 0), p(1, 3)), [BODY]);
    assert_eq!(kinds(p(1, 4), p(2, 5)), [BODY, BODY], "from the middle of the caption");
    assert_eq!(kinds(p(0, 2), p(1, 0)), [BODY, BODY], "up to the picture");
    assert_eq!(kinds(p(0, 2), p(1, 3)), [BODY, picture]);
    assert_eq!(kinds(p(1, 0), p(1, 9)), [BODY], "the whole caption is not the picture");
    assert_eq!(kinds(p(1, 0), p(2, 0)), [picture, BODY]);
    assert_eq!(kinds(p(0, 5), p(1, 9)), [BODY, picture]);
}

#[test]
fn words_in_turkish() {
    let t = Text::from("İstanbul'da yağmur, ışık!");
    assert_eq!(t.word_count(), 3);
    let w = t.word_at(p(0, "İstanbul'da ya".len()));
    assert_eq!(t.slice(w).plain(), "yağmur");
    assert_eq!(t.next_word(p(0, 0)), p(0, "İstanbul'da".len()));
    assert_eq!(t.prev_word(p(0, "İstanbul'da".len())), p(0, 0));
}

fn any_text() -> impl Strategy<Value = Text> {
    let kind = prop_oneof![
        6 => Just(ParaKind::Body), 1 => Just(ParaKind::Quote), 1 => Just(ParaKind::Heading(2)),
        1 => Just(ParaKind::SceneBreak), 1 => Just(ParaKind::Image(AssetId(1)))
    ];
    let para = (kind, "[a-cğİı é👩‍🚀]{0,8}", 0usize..9, 0usize..9, 0u8..4).prop_map(|(kind, s, a, b, st)| {
        let s = if kind == ParaKind::SceneBreak { String::new() } else { s };
        let mut t: Text = vec![Para::of(kind, s)].into();
        t.format(p(0, a)..p(0, b), |f| f.style = Style(st));
        (*t.paras[0]).clone()
    });
    prop::collection::vec(para, 1..5).prop_map(Text::from)
}

proptest! {
    #[test]
    fn replace_keeps_all_text_and_invariants(
        t in any_text(), w in any_text(), a in (0usize..5, 0usize..12), b in (0usize..5, 0usize..12)
    ) {
        let (a, b) = t.ordered(p(a.0, a.1)..p(b.0, b.1));
        let squash = |t: &Text| t.plain().replace('\n', "");
        let expect = format!("{}{}{}", squash(&t.slice(t.start()..a)), squash(&w), squash(&t.slice(b..t.end())));
        let mut out = t.clone();
        let end = out.replace(a..b, &w);
        out.check();
        prop_assert_eq!(squash(&out), expect);
        prop_assert_eq!(out.clamp(end), end);
        prop_assert_eq!(squash(&out.slice(out.start()..end)), format!("{}{}", squash(&t.slice(t.start()..a)), squash(&w)));
    }

    #[test]
    fn moving_reaches_both_ends(t in any_text()) {
        let mut pos = t.start();
        for _ in 0..200 { pos = t.next(pos); }
        prop_assert_eq!(pos, t.end());
        for _ in 0..200 { pos = t.prev_word(pos); }
        prop_assert_eq!(pos, t.start());
        for _ in 0..200 { pos = t.next_word(pos); }
        prop_assert_eq!(pos, t.end());
    }

    #[test]
    fn json_round_trip(t in any_text()) {
        let json = serde_json::to_string(&t).unwrap();
        prop_assert_eq!(serde_json::from_str::<Text>(&json).unwrap(), t);
    }
}
