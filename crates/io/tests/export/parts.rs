//! Footnotes, tables, screenplays and remarks of an editor.

use super::{world::row, *};

fn one(note: &str) -> Arc<Text> {
    Arc::new(note.into())
}
/// Two chapters: two footnotes in the first, one in the second.
fn with_notes() -> Book {
    let mut p = Para::plain("One");
    p.push_note(one("First.\nMore."), Format::default());
    p.push(" two", Format { style: Style::BOLD, ..Format::default() });
    p.push_note(one("*Second*."), Format { style: Style::BOLD, ..Format::default() });
    p.push(".", Format::default());
    let mut b = one_scene(vec![p]);
    let c = b.add_node(b.first(), usize::MAX, NodeKind::Chapter, "").unwrap();
    let s = b.add_node(c, 0, NodeKind::Scene, "").unwrap();
    let mut p = Para::plain("Three");
    p.push_note(one("Third."), Format::default());
    b.node_mut(s).text = vec![p].into();
    b.check();
    b
}
fn with_table(header: bool, rows: &[&[&str]], caption: &str) -> Book {
    let rows = rows.iter().map(|r| row(r)).collect();
    one_scene(vec![Para::table(Table { rows, header, widths: vec![] }, caption), Para::plain("End.")])
}
fn first_chapter(all: &str) -> &str {
    let (_, chapter) = all.split_once("Chapter 1\n\n").unwrap();
    chapter.trim_end()
}

// --- footnotes ---------------------------------------------------------------------------

#[test]
fn footnotes_are_footnotes_of_word() {
    let f = word(&with_notes(), DocxStyle::Reading);
    let (doc, notes) = (part(&f, "word/document.xml"), part(&f, "word/footnotes.xml"));
    has(
        doc,
        &[
            "One</w:t></w:r><w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr><w:footnoteReference w:id=\"1\"/>",
        ],
    );
    // Word looks for it in every section, and nowhere else.
    let sections: Vec<&str> = doc.split("<w:sectPr>").skip(1).collect();
    assert!(sections.len() > 1);
    for section in sections {
        has(section, &["<w:footnotePr><w:numRestart w:val=\"eachSect\"/></w:footnotePr><w:type"]);
    }
    has_not(doc, &["\u{fffc}", "First."]);
    for id in
        ["w:type=\"separator\" w:id=\"-1\"", "w:type=\"continuationSeparator\" w:id=\"0\"", "w:id=\"3\""]
    {
        assert_eq!(notes.matches(id).count(), 1, "{id}");
    }
    assert_eq!(notes.matches("<w:footnoteRef/>").count(), 3, "one mark for each, not for each paragraph");
    has(notes, &["More.", "*Second*.", "Third."]);
    has(part(&f, "word/settings.xml"), &["<w:footnote w:id=\"-1\"/>"]);

    let f = word(&one_scene(vec![Para::plain("None.")]), DocxStyle::Reading);
    assert!(!f.contains_key("word/footnotes.xml"));
}

/// LibreOffice refuses a whole file for a comment in a footnote.
#[test]
fn a_comment_in_a_footnote_is_on_its_mark() {
    let mut b = one_scene(vec![]);
    let ids: [CommentId; 2] = std::array::from_fn(|_| b.new_id());
    for (id, text) in ids.iter().zip(["outer", "inner"]) {
        b.comments.insert(*id, Comment { text: text.into(), ..Comment::default() });
    }
    let on = |id, style| Format { comment: Some(id), style, ..Format::default() };
    let mut inside = Para::plain("A ");
    inside.push("small", on(ids[1], Style::default()));
    inside.push(" word", on(ids[1], Style::BOLD));
    let mut p = Para::default();
    p.push("before", on(ids[0], Style::default()));
    p.push_note(Arc::new(vec![inside].into()), on(ids[0], Style::default()));
    p.push("after", on(ids[0], Style::default()));
    let s = b.scenes()[0];
    b.node_mut(s).text = vec![p].into();
    b.check();
    let f = word(&b, DocxStyle::Manuscript);
    has_not(part(&f, "word/footnotes.xml"), &["comment"]);
    has(part(&f, "word/comments.xml"), &[">“small word”</w:t><w:br/>", ">inner</w:t>", ">outer</w:t>"]);
    let doc = part(&f, "word/document.xml");
    let order = [
        "commentRangeStart w:id=\"0\"",
        ">before<",
        "commentRangeStart w:id=\"1\"",
        "footnoteReference",
        "commentRangeEnd w:id=\"1\"",
        ">after<",
        "commentRangeEnd w:id=\"0\"",
    ];
    let places = order.map(|tag| doc.find(tag).unwrap());
    assert!(places.is_sorted(), "{doc}");
}

#[test]
fn footnotes_of_an_ebook_lead_there_and_back() {
    let f = ebook(&with_notes());
    let pages: Vec<&str> = f.keys().filter(|n| n.contains("section-")).map(|n| part(&f, n)).collect();
    let (one, two) = (pages[pages.len() - 2], pages[pages.len() - 1]);
    for (page, count) in [(one, 2), (two, 1)] {
        for n in 1..=count {
            has(
                page,
                &[
                    &format!(
                        "epub:type=\"noteref\" role=\"doc-noteref\" id=\"ref-{n}\" href=\"#note-{n}\">{n}</a>"
                    ),
                    &format!("<aside id=\"note-{n}\" epub:type=\"footnote\" role=\"doc-footnote\">"),
                    &format!("role=\"doc-backlink\" href=\"#ref-{n}\""),
                ],
            );
        }
        assert_eq!(page.matches("<aside").count(), count);
        has(page, &["<section class=\"notes\" epub:type=\"footnotes\""]);
    }
    has(one, &["First.</p>\n<p>More.</p>"]);
}

#[test]
fn footnotes_in_markdown_and_text_follow_the_chapter() {
    let b = with_notes();
    assert_eq!(
        markdown(&b, b.first()),
        "# Title\n\nAuthor\n\n## Chapter 1\n\nOne[^1] **two[^2]**.\n\n[^1]: First.\n\n    More.\n\n\
         [^2]: \\*Second\\*.\n\n## Chapter 2\n\nThree[^3]\n\n[^3]: Third.\n",
        "a name can stand for one footnote of the file only"
    );
    assert_eq!(
        text(&b, b.first()),
        "Title\n\nAuthor\n\n\nChapter 1\n\nOne[1] two[2].\n\n[1] First.\n    More.\n\n[2] *Second*.\n\n\n\
         Chapter 2\n\nThree[1]\n\n[1] Third.\n"
    );
}

// --- tables ------------------------------------------------------------------------------

#[test]
fn tables_are_tables_of_word() {
    let mut b = with_table(true, &[&["Name", "Age"], &["Ada", "36"]], "People");
    let s = b.scenes()[0];
    let p = b.node_mut(s).text.para_mut(0);
    Arc::make_mut(p.table.as_mut().unwrap()).widths = vec![1, 3];
    let f = word(&b, DocxStyle::Reading);
    let doc = part(&f, "word/document.xml");
    has(
        doc,
        &[
            "<w:tblGrid><w:gridCol w:w=\"1440\"/><w:gridCol w:w=\"4320\"/></w:tblGrid>",
            "<w:cantSplit/><w:tblHeader/>",
            "<w:pStyle w:val=\"TableHeading\"/>",
            "</w:tbl><w:p><w:pPr><w:pStyle w:val=\"Caption\"/>",
        ],
    );
    assert_eq!(doc.matches("<w:tblHeader/>").count(), 1);
}

#[test]
fn word_has_a_paragraph_after_every_table() {
    let mut b = with_table(false, &[&["a"]], "");
    let s = b.scenes()[0];
    let table = (*b.node(s).text.paras()[0]).clone();
    let missing = Para::of(ParaKind::Image(AssetId(99)), "");
    b.node_mut(s).text = vec![table.clone(), table.clone(), missing, table].into();
    let c = b.add_node(b.first(), 9, NodeKind::Chapter, "").unwrap();
    let s = b.add_node(c, 0, NodeKind::Scene, "").unwrap();
    b.node_mut(s).text = "End.".into();
    for style in [DocxStyle::Manuscript, DocxStyle::Reading] {
        let f = word(&b, style);
        let doc = part(&f, "word/document.xml");
        assert_eq!(doc.matches("</w:tbl>").count(), 3);
        assert_eq!(doc.matches("</w:tbl><w:p>").count(), 3);
        // The settings of a page are in a paragraph of the text, not of a cell.
        for cell in doc.split("<w:tbl>").skip(1).map(|t| t.split("</w:tbl>").next().unwrap()) {
            has_not(cell, &["<w:sectPr>"]);
        }
    }
}

#[test]
fn tables_of_an_ebook() {
    let pages = all_pages(&ebook(&with_table(true, &[&["Name", "Age"], &["Ada", "36\nor 37"]], "People")));
    has(
        &pages,
        &[
            "<figure class=\"table\">\n<table>\n<thead>\n<tr><th scope=\"col\">Name</th><th scope=\"col\">Age</th></tr>\n</thead>",
            "<td>Ada</td><td>\n<p class=\"first\">36</p>\n<p>or 37</p>\n</td>",
            "</table>\n<figcaption>People</figcaption>\n</figure>",
        ],
    );
    let pages = all_pages(&ebook(&with_table(false, &[&["1", "2", "3", "4"]], "")));
    has(&pages, &["class=\"table wide\"", "<tbody>\n<tr><td>1</td>"]);
    has_not(&pages, &["<thead>", "<figcaption>"]);
}

#[test]
fn tables_of_markdown() {
    let b = with_table(true, &[&["Name", "A|B"], &["*Ada*", "one\ntwo"]], "People");
    assert_eq!(
        first_chapter(&markdown(&b, b.first())),
        "| Name | A\\|B |\n| --- | --- |\n| \\*Ada\\* | one<br>two |\n\nPeople\n\nEnd."
    );
    let b = with_table(false, &[&["a", "b"]], "");
    assert_eq!(first_chapter(&markdown(&b, b.first())), "|  |  |\n| --- | --- |\n| a | b |\n\nEnd.");
}

#[test]
fn tables_of_text_fit_the_line_or_become_lists() {
    let b = with_table(true, &[&["Name", "Age"], &["Şule", "36\nor 37"], &["日本語", "4"]], "People");
    assert_eq!(
        first_chapter(&text(&b, b.first())),
        "Name    Age\n------  -----\nŞule    36\n        or 37\n日本語  4\n\nPeople\n\nEnd."
    );
    let long = "word ".repeat(20);
    let long = long.trim();
    let b = with_table(true, &[&["Name", "Story"], &["Ada", long], &["Bo", ""]], "");
    let wanted = format!("Name: Ada\nStory: {long}\n\nName: Bo\nStory:\n\nEnd.");
    assert_eq!(first_chapter(&text(&b, b.first())), wanted);
    let b = with_table(false, &[&["Ada", long]], "");
    assert_eq!(first_chapter(&text(&b, b.first())), format!("Ada\n{long}\n\nEnd."));
}

// --- screenplay --------------------------------------------------------------------------

fn play(language: Language) -> Book {
    use Screen::*;
    let line = |kind, s: &str| Para::of(ParaKind::Screen(kind), s);
    let mut b = one_scene(vec![
        line(Scene, "iç. istasyon – gece"),
        line(Action, "Işıl waits."),
        line(Character, "Işıl"),
        line(Parenthetical, "(quietly)"),
        line(Dialogue, "Is he here?"),
        line(Dialogue, "Is he?"),
        line(Transition, "Cut to:"),
    ]);
    b.language = language;
    b
}

#[test]
fn a_screenplay_has_the_styles_other_programs_know() {
    for style in [DocxStyle::Manuscript, DocxStyle::Reading] {
        let f = word(&play(Language::Turkish), style);
        let (doc, styles) = (part(&f, "word/document.xml"), part(&f, "word/styles.xml"));
        for name in ["Scene Heading", "Action", "Character", "Parenthetical", "Dialogue", "Transition"] {
            has(styles, &[&format!("<w:name w:val=\"{name}\"/>")]);
            has(doc, &[&format!("<w:pStyle w:val=\"{}\"/>", name.replace(' ', ""))]);
        }
        has(doc, &["İÇ. İSTASYON – GECE", "IŞIL</w:t>", "(quietly)", "Is he here?"]);
        assert_eq!(styles.contains("Courier New"), style == DocxStyle::Manuscript);
    }
    // Three and a half inches for what is said, two and a half from the edge of the paper.
    let f = word(&play(Language::EnglishUs), DocxStyle::Manuscript);
    has(part(&f, "word/styles.xml"), &["<w:ind w:left=\"2160\" w:right=\"2160\" w:firstLine=\"0\"/>"]);
}

#[test]
fn a_screenplay_in_the_other_files() {
    let b = play(Language::Turkish);
    let pages = all_pages(&ebook(&b));
    has(
        &pages,
        &[
            "<p class=\"scene-heading\">İÇ. İSTASYON – GECE</p>",
            "<p class=\"character\">IŞIL</p>",
            "<p class=\"dialogue\">Is he here?</p>",
        ],
    );
    let mut b = play(Language::EnglishUs);
    let speech = "ISTASYON – GECE\n\nIşıl waits.\n\nIŞIL\n(quietly)\nIs he here?\nIs he?\n\nCUT TO:\n";
    has(&text(&b, b.first()), &["Title: Title\nAuthor: Author\n\n", speech]);
    has(&markdown(&b, b.first()), &["IŞIL  \n(quietly)  \nIs he here?  \nIs he?\n\nCUT TO:"]);
    // In a novel, the lines stand where a typewriter would set them, without signs.
    let s = b.scenes()[0];
    let mut novel = b.node(s).text.clone();
    novel.insert(novel.end()..novel.end(), &"\nShe closed the script.".repeat(9), Format::default());
    b.node_mut(s).text = novel;
    for i in 7..16 {
        b.node_mut(s).text.para_mut(i).kind = ParaKind::Body;
    }
    let speech = "Işıl waits.\n\n                    IŞIL\n               (quietly)\n          Is he here?\n          Is he?";
    has(&text(&b, b.first()), &["Title\n\nAuthor\n\n", speech]);
}

// --- remarks of an editor ----------------------------------------------------------------

#[test]
fn an_editor_keeps_the_name_and_the_change() {
    let mut b = one_scene(vec![Para::plain("One two three four")]);
    let s = b.scenes()[0];
    let changes = [(Some(Edit::Inserted), ""), (Some(Edit::Deleted("old".into())), "Why?"), (None, "Nice")];
    for (i, (change, text)) in changes.into_iter().enumerate() {
        let id = b.new_id();
        let from = Some(Remark { author: "Max Editor".into(), change });
        b.comments.insert(id, Comment { text: text.into(), from, ..Comment::default() });
        b.node_mut(s).text.format(Pos::new(0, i * 4)..Pos::new(0, i * 4 + 3), |f| f.comment = Some(id));
    }
    let f = word(&b, DocxStyle::Manuscript);
    let comments = part(&f, "word/comments.xml");
    assert_eq!(comments.matches("w:author=\"Max Editor\" w:initials=\"ME\"").count(), 3);
    has(comments, &[">Inserted</w:t>", ">Deleted: “old”</w:t><w:br/>", ">Why?</w:t>", ">Nice</w:t>"]);
    b.language = Language::German;
    has(part(&word(&b, DocxStyle::Manuscript), "word/comments.xml"), &["Eingefügt", "Gelöscht: „old“"]);
}
