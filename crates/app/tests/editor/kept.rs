//! Nothing goes away that she did not select, and nothing comes twice.

use super::{inside::*, *};

fn choose(h: &mut H, a: Pos, b: Pos) {
    let text = h.state().texts[0];
    h.state_mut().editor.select(text, a..b);
    h.run();
}
fn cut(h: &mut H) -> String {
    let words = copied(h);
    h.event(Event::Cut);
    h.run();
    words
}
fn paste(h: &mut H, words: &str) {
    h.event(Event::Paste(words.into()));
    h.run();
}
fn tables(h: &H) -> usize {
    h.state().text(0).paras().iter().filter(|p| p.table.is_some()).count()
}

#[test]
fn backspace_at_a_table_without_a_caption_leaves_it() {
    let picture = Para::of(ParaKind::Image(AssetId(7)), "resim");
    for first in [picture, table(&["x"], "ilk")] {
        let mut h = desk(vec![first, table(&["önemli|veriler"], ""), Para::plain("sonra")]);
        let before = lines(&h);
        go_in(&mut h, 1, Part::Cell(0, 0));
        keys(&mut h, &[Key::Escape, Key::Backspace]);
        assert_eq!(lines(&h), before);
        assert_eq!(head(&h).para, 0, "the cursor goes into the caption above");
    }
}

#[test]
fn a_whole_caption_is_only_its_words() {
    let start = || desk(vec![Para::plain("önce"), table(&["gizli|hücre"], "Tablo"), Para::plain("sonra")]);
    let mut h = start();
    choose(&mut h, p(1, 0), p(1, 5));
    let words = copied(&mut h);
    assert_eq!(words, "Tablo");
    choose(&mut h, p(2, 5), p(2, 5));
    paste(&mut h, &words);
    assert_eq!(lines(&h), ["önce", "Tablo", "gizli | hücre", "sonraTablo"]);

    let mut h = start();
    choose(&mut h, p(1, 0), p(1, 5));
    let words = cut(&mut h);
    choose(&mut h, p(2, 5), p(2, 5));
    paste(&mut h, &words);
    assert_eq!(lines(&h), ["önce", "", "gizli | hücre", "sonraTablo"]);
}

#[test]
fn a_selection_that_ends_in_a_caption_takes_its_table_once() {
    let pic = Para::of(ParaKind::Image(AssetId(7)), "resim");
    for first in [Para::of(ParaKind::SceneBreak, ""), pic, table(&["x"], "ilk"), Para::plain("önce")] {
        let mut h = desk(vec![first.clone(), table(&["gizli|hücre"], "Tablo adı"), Para::plain("son")]);
        let before = tables(&h);
        choose(&mut h, p(0, 0), p(1, 5));
        let words = cut(&mut h);
        assert_eq!(lines(&h), [" adı", "son"]);
        let end = h.state().text(0).end();
        choose(&mut h, end, end);
        paste(&mut h, &words);
        assert_eq!(tables(&h), before);
        assert_eq!(lines(&h).iter().filter(|l| l.contains("gizli")).count(), 1);
        undo(&mut h);
        undo(&mut h);
        assert_eq!(h.state().text(0).para(0), &first);
    }
}

#[test]
fn a_picture_in_front_of_a_table_is_cut_and_comes_back() {
    let pic = Para::of(ParaKind::Image(AssetId(7)), "");
    let all = vec![pic.clone(), table(&["a|b"], ""), Para::plain("son")];
    let mut h = desk(all.clone());
    h.state_mut().session.book.uid = "one".into();
    choose(&mut h, p(0, 0), p(1, 0));
    let words = cut(&mut h);
    assert!(!words.is_empty(), "the system does not paste nothing");
    assert_eq!((h.state().text(0).para(0), tables(&h)), (&Para::default(), 1));
    paste(&mut h, &words);
    assert_eq!(*h.state().text(0), Text::from(all));
}

/// Another project in the same window, with two comments of its own.
fn other_project(h: &mut H) {
    let mut book = Book::new("B", "", Language::Turkish);
    book.uid = "another".into();
    let scene = TextRef::Scene(book.scenes()[0]);
    for text in ["B notu 1", "B notu 2", "B notu 3"] {
        let id = book.new_id();
        book.comments.insert(id, Comment { text: text.into(), ..Comment::default() });
        book.add_asset(text, "image/png", text.as_bytes().into());
    }
    let desk = h.state_mut();
    (desk.session, desk.texts, desk.editor) =
        (Session::new(book, None, None), vec![scene], Editor::default());
    h.run();
    h.get_by_role(Role::MultilineTextInput).focus();
    h.run();
}

#[test]
fn pictures_and_comments_go_to_another_project() {
    let mut h = desk(vec![Para::plain("abc")]);
    let scene = h.state().texts[0];
    let bytes: std::sync::Arc<[u8]> = b"deniz"[..].into();
    let book = &mut h.state_mut().session.book;
    book.uid = "one".into();
    let asset = book.add_asset("deniz.png", "image/png", bytes.clone());
    let id: CommentId = book.new_id();
    let note = Comment { text: "A notu".into(), created: "2027-01-31T18:20".into(), ..Comment::default() };
    book.comments.insert(id, note.clone());
    let marked = |s: &str| {
        let mut p = Para::default();
        p.push(s, Format { comment: Some(id), ..Format::default() });
        p
    };
    let mut cells = table(&["x"], "");
    std::sync::Arc::make_mut(cells.table.as_mut().unwrap()).rows[0][0] = vec![marked("hücre")].into();
    let all = vec![Para::of(ParaKind::Image(asset), "resim"), marked("yorumlu"), cells];
    *book.text_mut(scene).unwrap() = all.into();
    h.state_mut().session.revision += 1;
    h.run();
    press(&mut h, CMD, Key::A);
    let words = cut(&mut h);

    other_project(&mut h);
    let start = h.state().session.book.clone();
    paste(&mut h, &words);
    let book = &h.state().session.book;
    book.check();
    let text = h.state().text(0);
    let ParaKind::Image(new) = text.para(0).kind else { panic!("the picture is gone") };
    assert_eq!(book.assets[&new], Asset { name: "deniz.png".into(), mime: "image/png".into(), bytes });
    assert_eq!(book.assets.len(), 4);
    let own = text.para(1).marks[0].format.comment.unwrap();
    let cell = text.para(2).table.as_ref().unwrap().rows[0][0].para(0).marks[0].format.comment;
    assert_eq!((&book.comments[&own], cell), (&note, Some(own)));
    assert_eq!(book.comments.len(), 4);

    undo(&mut h);
    assert_eq!(h.state().session.book, start, "one step");
}

#[test]
fn a_picture_that_is_nowhere_leaves_its_words() {
    let mut h = desk(vec![Para::of(ParaKind::Image(AssetId(3)), "resim"), Para::plain("son")]);
    h.state_mut().session.book.uid = "one".into();
    press(&mut h, CMD, Key::A);
    let words = copied(&mut h);
    other_project(&mut h);
    paste(&mut h, &words);
    let kinds: Vec<_> = h.state().text(0).paras().iter().map(|p| p.kind).collect();
    assert_eq!((lines(&h), kinds), (vec!["resim".into(), "son".into()], vec![ParaKind::Body; 2]));
}

#[test]
fn a_comment_stays_in_one_place() {
    let mut h = desk(vec![noted("Bir^ iki", &["dipnot"]), Para::plain("son")]);
    h.state_mut().session.book.uid = "one".into();
    let places = |h: &H| {
        let book = &h.state().session.book;
        storyloom::editor::remarks::in_text(book, h.state().texts[0]).len()
    };
    let marks = |h: &H| {
        let text = h.state().text(0);
        let all = text.inners().map(|i| i.1).chain([text]);
        all.flat_map(|t| t.paras()).flat_map(|p| &p.marks).filter(|m| m.format.comment.is_some()).count()
    };
    // One on a word and one inside of the footnote.
    choose(&mut h, p(0, 0), p(0, 3));
    apply(&mut h, Action::Comment);
    go_in(&mut h, 0, Part::Note(0));
    press(&mut h, CMD, Key::A);
    apply(&mut h, Action::Comment);
    assert_eq!((places(&h), marks(&h)), (2, 2));

    let line = h.state().text(0).para(0).text.len();
    choose(&mut h, p(0, 0), p(0, line));
    let words = copied(&mut h);
    choose(&mut h, p(1, 3), p(1, 3));
    paste(&mut h, &words);
    assert_eq!(lines(&h), ["Bir [dipnot] iki", "sonBir [dipnot] iki"]);
    assert_eq!(marks(&h), 2, "a copy has none, not even in the footnote");
    undo(&mut h);

    // What was cut brings them along, but only once.
    choose(&mut h, p(0, 0), p(0, line));
    let words = cut(&mut h);
    assert_eq!(marks(&h), 0);
    choose(&mut h, p(1, 3), p(1, 3));
    paste(&mut h, &words);
    paste(&mut h, &words);
    assert_eq!((places(&h), marks(&h)), (2, 2));
    assert_eq!(lines(&h), ["", "sonBir [dipnot] ikiBir [dipnot] iki"]);
}

#[test]
fn a_spelling_from_a_menu_of_before_changes_nothing() {
    let mut h = open(&["x"]);
    press(&mut h, CMD, Key::A);
    typed(&mut h, "Bugün yağmurr vardı.");
    let line = h.get_by_role(Role::MultilineTextInput).rect().top();
    choose(&mut h, p(0, 12), p(0, 12));
    let word = h.output().platform_output.ime.unwrap().cursor_rect.center();
    assert!(word.y > line);
    right_click(&mut h, word);
    assert!(h.query_by_label("yağmur").is_some(), "the menu has suggestions");
    // With the menu still open she undoes what she has typed.
    undo(&mut h);
    assert_eq!(plain(&h), "x");
    if let Some(item) = h.query_by_label("yağmur") {
        item.click();
        h.run();
    }
    assert_eq!(plain(&h), "x");
}

#[test]
fn undo_from_a_cell_gives_the_keyboard_to_the_footnote() {
    let mut h = desk(vec![noted("Bir^ iki", &["not"]), table(&["a|b"], "")]);
    go_in(&mut h, 0, Part::Note(0));
    typed(&mut h, "ş");
    go_in(&mut h, 1, Part::Cell(0, 0));
    typed(&mut h, "ç");
    assert_eq!(lines(&h), ["Bir [şnot] iki", "", "ça | b"]);
    undo(&mut h);
    undo(&mut h);
    typed(&mut h, "ğ");
    assert_eq!(lines(&h), ["Bir [ğnot] iki", "", "a | b"]);
}
