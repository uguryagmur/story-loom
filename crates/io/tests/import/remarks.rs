//! Comments and tracked changes of an editor in a Word file.

use super::*;

fn run(text: &str) -> String {
    format!("<w:r><w:t xml:space='preserve'>{text}</w:t></w:r>")
}
fn change(name: &str, author: &str, content: &str) -> String {
    format!("<w:{name} w:id='1' w:author='{author}' w:date='2027-01-31T18:20:00Z'>{content}</w:{name}>")
}
fn ins(author: &str, text: &str) -> String {
    change("ins", author, &run(text))
}
fn del(author: &str, text: &str) -> String {
    change("del", author, &run(text).replace("w:t", "w:delText"))
}
/// A paragraph whose end is new or was deleted.
fn ends(name: &str, author: &str, content: &str) -> String {
    let mark = change(name, author, "");
    format!("<w:p><w:pPr><w:rPr>{mark}</w:rPr></w:pPr>{content}</w:p>")
}
fn para(content: &str) -> String {
    format!("<w:p>{content}</w:p>")
}
fn on(id: usize, content: &str) -> String {
    format!(
        "<w:commentRangeStart w:id='{id}'/>{content}<w:commentRangeEnd w:id='{id}'/><w:r><w:commentReference w:id='{id}'/></w:r>"
    )
}
/// Comments by author and words; the paragraph of each has its number as an id.
fn comments(all: &[(&str, &str)]) -> String {
    let one = |(i, (author, text)): (usize, &(&str, &str))| {
        format!(
            "<w:comment w:id='{i}' w:author='{author}' w:date='2027-01-31T18:2{i}:00Z'><w:p/><w:p w14:paraId='A{i}'>{}</w:p></w:comment>",
            run(text)
        )
    };
    format!("<w:comments>{}</w:comments>", all.iter().enumerate().map(one).collect::<String>())
}
fn commented(body: &str, all: &[(&str, &str)], extended: &str) -> Manuscript {
    let extended = format!("<w15:commentsEx>{extended}</w15:commentsEx>");
    let all = comments(all);
    let parts = [
        ("comments.xml", "comments", all.as_bytes()),
        ("commentsExtended.xml", "commentsExtended", extended.as_bytes()),
    ];
    checked(&docx_with(body, &parts))
}
#[track_caller]
fn same(m: &Manuscript, wanted: &[(&str, &str)]) {
    let found = changes(m);
    assert_eq!(found.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect::<Vec<_>>(), wanted);
}

// --- comments --------------------------------------------------------------------------------

#[test]
fn answers_go_below_their_comment() {
    let all = [("Ayşe", "Emin misin?"), ("Can", "Evet."), ("Ayşe", "Peki."), ("Can", "Güzel.")];
    let extended = "<w15:commentEx w15:paraId='A0' w15:done='1'/><w15:commentEx w15:paraId='A1' w15:paraIdParent='A0' w15:done='1'/>
        <w15:commentEx w15:paraId='A2' w15:paraIdParent='A1' w15:done='1'/><w15:commentEx w15:paraId='A3' w15:done='0'/>
        <w15:commentEx w15:paraId='A0' w15:paraIdParent='A3'/><w15:commentEx w15:paraId='gone'/>";
    let body = para(&(on(0, &on(1, &on(2, &run("Deniz")))) + &run(" ve ") + &on(3, &run("ada"))));
    let m = commented(&body, &all, extended);
    same(&m, &[("Deniz", "Ayşe Emin misin?\nCan: Evet.\nAyşe: Peki."), ("ada", "Can Güzel.")]);
    assert_eq!((m.comments.len(), m.comments[0].created.as_str()), (2, "2027-01-31T18:20"));
    assert_eq!(m.notes, [""; 0]);
    let m = commented(
        &body,
        &all,
        &extended.replace("<w15:commentEx w15:paraId='A0' w15:paraIdParent='A3'/>", ""),
    );
    assert_eq!(m.comments.iter().map(|c| c.resolved).collect::<Vec<_>>(), [true, false]);
}

#[test]
fn a_comment_inside_another_one_keeps_its_own_words() {
    let all = [("A", "wide"), ("B", "narrow"), ("B", "same")];
    let body = para(&on(0, &(run("one ") + &on(1, &on(2, &run("two"))) + &run(" three"))));
    same(&commented(&body, &all, ""), &[("one ", "A wide"), ("two", "B narrow\nsame"), (" three", "A wide")]);
}

#[test]
fn all_comments_on_a_title_or_beside_words_arrive() {
    let all = [("A", "title"), ("B", "number"), ("A", "point"), ("A", "nowhere")];
    let heading =
        "<w:pPr><w:pStyle w:val='Heading1'/></w:pPr>".to_owned() + &on(0, &run("Deniz")) + &on(1, &run(" 3"));
    let body = para(&heading) + &para(&(run("Kar yağdı") + &on(2, "") + &run(", dedi.")));
    let m = commented(&body, &all, "");
    same(&m, &[("Kar", "A title\nB: number"), ("yağdı", "A point")]);
    assert_eq!(m.notes, ["A comment has no place in the text: “nowhere”"]);
    // On the title of the last chapter, which has no text.
    let m = commented(&(para(&run("Kar yağdı.")) + &para(&heading)), &all[..2], "");
    same(&m, &[("yağdı.", "A title\nB: number")]);
}

#[test]
fn comments_in_footnotes_and_cells() {
    let all = comments(&[("A", "note"), ("B", "cell")]);
    let foot = format!(
        "<w:footnotes><w:footnote w:id='1'>{}</w:footnote></w:footnotes>",
        para(&on(0, &run("Dipnot")))
    );
    let cell = |c: &str| format!("<w:tc>{c}</w:tc>");
    let body = para(&(run("x") + "<w:r><w:footnoteReference w:id='1'/></w:r>"))
        + &format!("<w:tbl><w:tr>{}{}</w:tr></w:tbl>", cell(&para(&on(1, &run("a")))), cell(&p("b")));
    let parts =
        [("comments.xml", "comments", all.as_bytes()), ("footnotes.xml", "footnotes", foot.as_bytes())];
    let m = checked(&docx_with(&body, &parts));
    same(&m, &[("Dipnot", "A note"), ("a", "B cell")]);
    let mut book = Book::new("", "", Language::Turkish);
    let volume = book.first();
    m.add_to_book(&mut book, volume);
    book.check();
    let text = &book.node(book.scenes()[0]).text;
    let ids: Vec<_> = text.inners().filter_map(|(_, t)| t.para(0).marks.first()?.format.comment).collect();
    assert_eq!(ids.iter().map(|id| book.comments[id].text.as_str()).collect::<Vec<_>>(), ["note", "cell"]);
}

// --- tracked changes -------------------------------------------------------------------------

#[test]
fn each_change_is_a_comment_on_its_words() {
    let body = para(
        &[&run("The "), &ins("Ann", "old "), &run("house was "), &del("Ann", "very "), &run("cold.")]
            .map(|s| s.as_str())
            .concat(),
    );
    let m = read(&body);
    assert_eq!(shape(&m), ["[The old house was cold.]"]);
    same(&m, &[("old ", "Ann +"), ("was", "Ann − very")]);
    assert_eq!(m.comments[0].created, "2027-01-31T18:20");
    // At the start there is no word before.
    same(&read(&para(&(del("Ann", "Then ") + &run("he left.")))), &[("he", "Ann − Then")]);
    assert!(read(&para(&ins("Ann", ""))).comments.is_empty());
}

#[test]
fn changes_of_one_person_that_touch_are_one_comment() {
    let replaced = run("a ")
        + &del("Ann", "big")
        + &ins("Ann", "small ")
        + &del("Ann", " red")
        + &ins("Ann", "blue")
        + &run(" x");
    same(&read(&para(&replaced)), &[("small blue", "Ann − big red")]);
    let two = run("a ") + &ins("Ann", "b") + &ins("Ben", "c") + &run(" ") + &ins("Ben", "d");
    same(&read(&para(&two)), &[("b", "Ann +"), ("c", "Ben +"), ("d", "Ben +")]);
    // Ben deletes what Ann wrote.
    let undone = run("one") + &change("ins", "Ann", &del("Ben", " two")) + &run(" three");
    let m = read(&para(&undone));
    same(&m, &[("one", "Ben − two")]);
    assert_eq!(shape(&m), ["[one three]"]);
    // A moved sentence is gone here and new there.
    let moved = para(&(run("a") + &change("moveFrom", "Ann", &run(" gone"))))
        + &para(&change("moveTo", "Ann", &run("gone")));
    same(&read(&moved), &[("a", "Ann − gone"), ("gone", "Ann +")]);
}

#[test]
fn whole_paragraphs() {
    let new = p("One.")
        + &ends("ins", "Ann", &ins("Ann", "Two."))
        + &ends("ins", "Ann", &ins("Ann", "Three."))
        + &p("Four.");
    let m = read(&new);
    assert_eq!((shape(&m), m.comments.len()), (vec!["[One. / Two. / Three. / Four.]".into()], 1));
    same(&m, &[("Two.Three.", "Ann +")]);
    let gone = p("One.")
        + &ends("del", "Ann", &del("Ann", "Two."))
        + &ends("del", "Ann", &del("Ann", "Three."))
        + &p("Four.");
    let m = read(&gone);
    assert_eq!(shape(&m), ["[One. / Four.]"]);
    same(&m, &[("Four.", "Ann − Two.\nThree.")]);
    // Only the end of a paragraph: two became one, and one became two.
    let m = read(
        &(ends("del", "Ann", &run("One ")) + &p("two.") + &ends("ins", "Ann", &run("Three")) + &p("four.")),
    );
    assert_eq!(shape(&m), ["[One two. / Three / four.]"]);
    same(&m, &[("One", "Ann − ¶"), ("Three", "Ann + ¶")]);
    // The last paragraph, and one in a table.
    let last = p("One.") + &para(&del("Ann", "Two."));
    same(&read(&last), &[("One.", "Ann − Two.")]);
}

#[test]
fn deleted_rows_notes_and_pictures() {
    let row = |mark: &str, a: &str, b: &str| {
        format!("<w:tr><w:trPr>{mark}</w:trPr><w:tc>{}</w:tc><w:tc>{}</w:tc></w:tr>", para(a), para(b))
    };
    let gone = row(&change("del", "Ann", ""), &del("Ann", "x"), &del("Ann", "y"));
    let m = read(&format!(
        "<w:tbl>{}{gone}{}</w:tbl>",
        row("", &run("a"), &run("b")),
        row("", &run("c"), &run("d"))
    ));
    assert_eq!(shape(&m), ["[a | b / c | d]"]);
    same(&m, &[("c", "Ann − x − y")]);

    let foot = format!(
        "<w:footnotes><w:footnote w:id='1'>{}</w:footnote></w:footnotes>",
        para(&del("Ann", "Dipnot"))
    );
    let kept = "<w:footnotes><w:footnote w:id='1'><w:p><w:r><w:t>Dipnot</w:t></w:r></w:p></w:footnote></w:footnotes>";
    let body = para(
        &(run("Ada")
            + &change(
                "del",
                "Ann",
                "<w:r><w:drawing><a:blip r:embed='x'/></w:drawing><w:footnoteReference w:id='1'/></w:r>",
            )),
    );
    for foot in [foot.as_str(), kept] {
        let m = checked(&docx_with(&body, &[("footnotes.xml", "footnotes", foot.as_bytes())]));
        assert_eq!(shape(&m), ["[Ada]"]);
        assert!(changes(&m)[0].1.contains("Dipnot"), "{:?}", changes(&m));
        assert!(paras(&m)[0].notes.is_empty());
    }
}

#[test]
fn a_comment_and_a_change_on_the_same_words() {
    let all = [("Ann", "Better?")];
    let m = commented(&para(&on(0, &(del("Ann", "big") + &ins("Ann", "small")))), &all, "");
    same(&m, &[("small", "Ann − big Better?")]);
    let m = commented(&para(&on(0, &ins("Ben", "small"))), &all, "");
    same(&m, &[("small", "Ben + Ann: Better?")]);
    let m = commented(&para(&on(0, &(run("a ") + &ins("Ben", "small") + &run(" house")))), &all, "");
    same(&m, &[("a ", "Ann Better?"), ("small", "Ben +"), (" house", "Ann Better?")]);
}

#[test]
fn hundreds_of_changes_are_quick() {
    let one = |i: usize| {
        run("word ") + &del("Ann", &format!("old{i}")) + &ins("Ann", &format!("new{i}")) + &run(" and ")
    };
    let body: String =
        (0..2000).map(|i| para(&(0..10).map(|j| one(i * 10 + j)).collect::<String>())).collect();
    let m = read(&body);
    assert_eq!(m.comments.len(), 20_000);
    same(&read(&para(&(one(7) + &one(8)))), &[("new7", "Ann − old7"), ("new8", "Ann − old8")]);
    // All in one paragraph, and nothing but deletions.
    let m =
        read(&para(&(0..20_000).map(|i| run("x ") + &del("Ann", &format!("old{i}"))).collect::<String>()));
    assert_eq!(m.comments.len(), 20_000);
    let gone =
        read(&para(&(run("x ") + &(0..5000).map(|i| del(&format!("P{i}"), "old")).collect::<String>())));
    assert_eq!((gone.comments.len(), changes(&gone).len()), (1, 1));
}
