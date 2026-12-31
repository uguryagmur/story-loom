//! Footnotes and tables of a Word file, which become footnotes and tables of the book.

use super::*;
use loom_core::{Table, Text};

const EDITED: &[u8] = include_bytes!("edited.docx");

fn run(content: &str) -> String {
    format!("<w:r>{content}</w:r>")
}
fn refers(kind: &str, id: usize) -> String {
    run(&format!("<w:{kind}Reference w:id='{id}'/>"))
}
fn with_notes(body: &str, foot: &str, end: &str) -> Manuscript {
    let foot = format!("<w:footnotes>{foot}</w:footnotes>");
    let end = format!("<w:endnotes>{end}</w:endnotes>");
    let parts = [
        ("footnotes.xml", "footnotes", foot.as_bytes()),
        ("endnotes.xml", "endnotes", end.as_bytes()),
        ("media/a.png", "image", b"\x89PNG\r\n\x1a\nrest"),
    ];
    checked(&docx_with(body, &parts))
}
fn cell(properties: &str, content: &str) -> String {
    format!("<w:tc><w:tcPr>{properties}</w:tcPr>{content}</w:tc>")
}
fn row(cells: &[&str]) -> String {
    format!("<w:tr>{}</w:tr>", cells.iter().map(|c| cell("", &p(c))).collect::<String>())
}
fn table(widths: &[u32], rows: &str) -> String {
    let grid: String = widths.iter().map(|w| format!("<w:gridCol w:w='{w}'/>")).collect();
    format!("<w:tbl><w:tblPr><w:jc w:val='left'/></w:tblPr><w:tblGrid>{grid}</w:tblGrid>{rows}</w:tbl>")
}
fn tables(m: &Manuscript) -> Vec<&Table> {
    paras(m).into_iter().filter_map(|p| p.table.as_deref()).collect()
}
fn rows(t: &Table) -> Vec<String> {
    t.rows.iter().map(|r| r.iter().map(|c| c.readable().join(" / ")).collect::<Vec<_>>().join("|")).collect()
}

// --- footnotes -------------------------------------------------------------------------------

#[test]
fn footnotes_and_endnotes_stay_where_they_are() {
    let foot = "<w:footnote w:id='0' w:type='separator'><w:p/></w:footnote>
        <w:footnote w:id='1'><w:p><w:r><w:footnoteRef/><w:t xml:space='preserve'> Ada </w:t></w:r><w:r><w:rPr><w:i/></w:rPr><w:t>küçüktü.</w:t></w:r></w:p>
        <w:p><w:r><w:t>Çok.</w:t></w:r></w:p><w:p/></w:footnote>
        <w:footnote w:id='2'><w:p/></w:footnote>";
    let end = "<w:endnote w:id='1'><w:p><w:r><w:t>Son not.</w:t></w:r></w:p></w:endnote>";
    let body = format!(
        "<w:p>{}{}{}{}{}</w:p>",
        run("<w:t>Ada</w:t>"),
        refers("footnote", 1),
        run("<w:t xml:space='preserve'> ve deniz</w:t>"),
        refers("endnote", 1) + &refers("footnote", 2) + &refers("footnote", 99),
        run("<w:br/><w:t>Yeni satır</w:t>") + &refers("endnote", 1),
    );
    let m = with_notes(&body, foot, end);
    let all = paras(&m);
    assert_eq!(
        (all[0].text.as_str(), all[1].text.as_str()),
        ("Ada\u{fffc} ve deniz\u{fffc}", "Yeni satır\u{fffc}")
    );
    assert_eq!(all[0].notes[0].plain(), "Ada küçüktü.\nÇok.");
    assert_eq!(with_style(all[0].notes[0].para(0), Style::ITALIC), ["küçüktü."]);
    assert_eq!((all[0].notes[1].plain(), all[1].notes[0].plain()), ("Son not.".into(), "Son not.".into()));
    assert_eq!(m.notes, [""; 0]);
    assert_eq!(m.word_count(), 5 + 3 + 2 + 2);
}

#[test]
fn a_sign_of_the_author_does_not_stand_beside_the_number() {
    let note = "<w:footnote w:id='1'><w:p><w:r><w:t>n</w:t></w:r></w:p></w:footnote>";
    let own = run("<w:footnoteReference w:customMarkFollows='1' w:id='1'/><w:t>*</w:t>");
    let m = with_notes(&format!("<w:p>{}{own}{}</w:p>", run("<w:t>a</w:t>"), run("<w:t>*b</w:t>")), note, "");
    assert_eq!(shape(&m), ["[a [n]*b]"]);
}

#[test]
fn footnotes_in_titles_cells_and_captions_keep_their_words() {
    let foot: String = (1..=4)
        .map(|i| format!("<w:footnote w:id='{i}'><w:p><w:r><w:t>note {i}</w:t></w:r></w:p></w:footnote>"))
        .collect();
    let heading = format!(
        "<w:p><w:pPr><w:pStyle w:val='Heading1'/></w:pPr>{}{}</w:p>",
        run("<w:t>Bölüm 1: Deniz</w:t>"),
        refers("footnote", 1)
    );
    let typed = format!("<w:p>{}{}</w:p>", run("<w:t>***</w:t>"), refers("footnote", 2));
    let in_cell =
        format!("<w:p>{}{}{}</w:p>", run("<w:t>tea</w:t>"), refers("footnote", 3), run("<w:t>, hot</w:t>"));
    let rows = format!("<w:tr>{}{}</w:tr>", cell("", &in_cell), cell("", &p("x")));
    let caption = format!(
        "<w:p><w:pPr><w:pStyle w:val='Caption'/></w:pPr>{}{}</w:p>",
        run("<w:t>Drinks</w:t>"),
        refers("footnote", 4)
    );
    let body = heading + &p("Bir.") + &typed + &p("İki.") + &table(&[], &rows) + &caption;
    let m = with_notes(&body, &foot, "");
    assert_eq!(shape(&m), ["Deniz[Bir. [note 1]|İki. [note 2] / Drinks [note 4] / tea [note 3], hot | x]"]);
    assert_eq!(m.notes, ["2 footnotes were turned into text in brackets"]);
    // Without any text below there is only the list of what was left out.
    let title =
        "<w:p><w:pPr><w:pStyle w:val='Heading1'/></w:pPr>".to_owned() + &refers("footnote", 1) + "</w:p>";
    let m = with_notes(&title, &foot, "");
    assert_eq!(m.notes, ["A footnote has no place in the text: “note 1”"]);
}

#[test]
fn pictures_and_tables_in_footnotes() {
    let picture = run("<w:drawing><a:blip r:embed='rId2'/></w:drawing>");
    let inner = table(&[], &(row(&["a", "b"]) + &row(&["c", "d"])));
    let foot =
        format!("<w:footnote w:id='1'><w:p>{picture}{}</w:p>{inner}</w:footnote>", run("<w:t>See</w:t>"));
    let foot = format!("<w:footnotes>{foot}</w:footnotes>");
    let links = "<Relationships><Relationship Id='rId2' Type='x/image' Target='a.png'/></Relationships>";
    let parts = [
        ("footnotes.xml", "footnotes", foot.as_bytes()),
        ("_rels/footnotes.xml.rels", "x", links.as_bytes()),
        ("a.png", "image", b"\x89PNG\r\n\x1a\nrest"),
    ];
    let m =
        checked(&docx_with(&format!("<w:p>{}{}</w:p>", run("<w:t>x</w:t>"), refers("footnote", 1)), &parts));
    assert_eq!(shape(&m), ["[x [See a | b c | d] / ]"]);
    assert!(matches!(paras(&m)[1].kind, ParaKind::Image(_)));
}

// --- tables ----------------------------------------------------------------------------------

#[test]
fn a_table_with_names_widths_and_merged_cells() {
    let bold = |s: &str| format!("<w:p><w:r><w:rPr><w:b/></w:rPr><w:t>{s}</w:t></w:r></w:p>");
    let names =
        format!("<w:tr>{}{}{}</w:tr>", cell("", &bold("Ad")), cell("", &bold("Yaş")), cell("", &bold("Not")));
    let wide = format!(
        "<w:tr>{}{}</w:tr>",
        cell("<w:gridSpan w:val='2'/>", &p("Işıl")),
        cell("", &(p("a") + &p("b")))
    );
    let down =
        |c: &str, v: &str| format!("<w:tr>{}{}{}</w:tr>", cell(v, c), cell("", &p("1")), cell("", "<w:p/>"));
    let body = table(
        &[1000, 3000, 1000],
        &(names + &wide + &down(&p("Can"), "<w:vMerge w:val='restart'/>") + &down("<w:p/>", "<w:vMerge/>")),
    );
    let m = read(&(p("x") + &body + &p("y")));
    let t = tables(&m)[0];
    assert_eq!(rows(t), ["Ad|Yaş|Not", "Işıl||a / b", "Can|1|", "|1|"]);
    assert!(t.header);
    assert_eq!(t.shares(), [0.2, 0.6, 0.2]);
    assert_eq!(m.notes, [""; 0]);
}

#[test]
fn the_first_row_only_names_the_columns_if_it_looks_so() {
    let header = |xml: &str| tables(&read(xml))[0].header;
    let two = row(&["a", "b"]) + &row(&["c", "d"]);
    assert!(!header(&table(&[], &two)));
    let marked = |v: &str| {
        table(&[], &two.replacen("<w:tr>", &format!("<w:tr><w:trPr><w:tblHeader{v}/></w:trPr>"), 1))
    };
    assert!(header(&marked("")) && !header(&marked(" w:val='0'")));
    let bold = table(&[], &two).replace("<w:r>", "<w:r><w:rPr><w:b/></w:rPr>");
    assert!(!header(&bold), "everything is bold");
}

#[test]
fn cells_that_are_not_quite_below_each_other_make_no_empty_columns() {
    // Every row goes over the third line of the grid.
    let wide = |a: &str, b: &str| {
        format!("<w:tr>{}{}</w:tr>", cell("", &p(a)), cell("<w:gridSpan w:val='2'/>", &p(b)))
    };
    let m = read(&table(&[2000, 1500, 500], &(wide("a", "b") + &wide("c", "d"))));
    assert_eq!(rows(tables(&m)[0]), ["a|b", "c|d"]);
    assert_eq!(tables(&m)[0].widths, [0u16; 0], "both are as wide");
    // A row that begins further right, and one that is too short.
    let late = format!("<w:tr><w:trPr><w:gridBefore w:val='1'/></w:trPr>{}</w:tr>", cell("", &p("late")));
    let m = read(&table(&[1, 1], &(row(&["a", "b"]) + &late + &row(&["c"]))));
    assert_eq!(rows(tables(&m)[0]), ["a|b", "|late", "c|"]);
    let huge = format!("<w:tr>{}</w:tr>", cell("<w:gridSpan w:val='4000000000'/>", &p("a")).repeat(3));
    assert_eq!(rows(tables(&read(&table(&[], &huge)))[0]), ["a|a|a"]);
}

#[test]
fn a_frame_around_text_is_no_table() {
    let one =
        |content: &str| table(&[9000], &format!("<w:tr>{}{}</w:tr>", cell("", "<w:p/>"), cell("", content)));
    let long = "word ".repeat(40);
    let novel =
        one(&(styled("Heading1", "Bölüm 1") + &p(&long) + &styled("Heading1", "Bölüm 2: Kara") + &p("Son.")));
    let m = read(&novel);
    assert_eq!(shape(&m), [format!("[{}]", long.trim()), "Kara[Son.]".into()]);
    assert_eq!(m.notes, ["1 table was turned into text"]);
    assert!(tables(&read(&one(&p("KAPALI")))).is_empty());
    assert_eq!(shape(&read(&(one("<w:p/>") + &p("a")))), ["[a]"]);
    // Two pages beside each other.
    let page = |s: &str| cell("", &p(s).repeat(50));
    let m = read(&table(&[], &format!("<w:tr>{}{}</w:tr>", page("a"), page("b"))));
    assert_eq!((tables(&m).len(), paras(&m).len()), (0, 100));
}

#[test]
fn captions_above_and_below_a_table() {
    let caption = |s: &str| styled("Caption", s);
    let t = |s: &str| table(&[], &row(&[s, "x"]));
    let m =
        read(&[caption("One"), t("a"), caption("Two"), t("b"), t("c"), caption("Three"), p("end")].concat());
    assert_eq!(shape(&m), ["[One / a | x / Two / b | x / Three / c | x / end]"]);
    assert_eq!(tables(&m).len(), 3);
}

#[test]
fn a_table_and_a_picture_in_a_cell() {
    let picture = "<w:p><w:r><w:drawing><a:blip r:embed='rId2'/></w:drawing></w:r></w:p>";
    let inner = table(&[], &(row(&["x", "y"]) + &row(&["z", ""])));
    let outer =
        format!("<w:tr>{}{}</w:tr>", cell("", &(p("a") + &inner)), cell("", &(picture.to_owned() + &p("b"))));
    let m = with_notes(&(table(&[], &outer) + &p("c")), "", "");
    assert_eq!(rows(tables(&m)[0]), ["a / x | y / z | |b"]);
    let kinds: Vec<_> = paras(&m).iter().map(|p| matches!(p.kind, ParaKind::Image(_))).collect();
    assert_eq!(kinds, [false, true, false]);
}

#[test]
fn a_table_is_not_the_end_of_a_paragraph_that_goes_on() {
    let deleted = "<w:p><w:pPr><w:rPr><w:del w:id='1'/></w:rPr></w:pPr><w:r><w:t>Before</w:t></w:r></w:p>";
    let m = read(&(deleted.to_owned() + &table(&[], &row(&["a", "b"]))));
    assert_eq!(shape(&m), ["[Before / a | b]"]);
}

#[test]
fn a_large_table_is_quick_and_an_endless_one_is_refused() {
    let m = read(&table(&[], &row(&["a", "b", "c"]).repeat(3000)));
    assert_eq!(tables(&m)[0].rows.len(), 3000);
    let wide = format!("<w:tr>{}</w:tr>", "<w:tc/>".repeat(20_000));
    let long = table(&[], &(wide + &row(&["a", "b"]).repeat(20_000)));
    assert!(read_docx(&docx(&long)).unwrap_err().to_string().contains("too big"));
}

// --- a file from LibreOffice -----------------------------------------------------------------

#[test]
fn a_file_with_everything_an_editor_leaves() {
    let m = checked(EDITED);
    let text = |i: usize| m.chapters[0].scenes[0].para(i).readable().join(" / ");
    assert_eq!(m.chapters.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["Işık", "Kara"]);
    assert_eq!(text(0), "Elif [Işıl’ın kızı.] sabah erkenden kalktı.");
    let t = tables(&m)[0];
    assert_eq!(rows(t), ["Ad|Yaş|Meslek", "Işıl|42|Ressam", "Can||Denizci"]);
    assert!(t.header && t.widths[2] > t.widths[1]);
    assert_eq!(
        changes(&m),
        [
            ("Deniz yoktu.".into(), "Ayşe Emin misin?".into()),
            ("yavaşça".into(), "Ayşe − hızla".into()),
            ("Işıl".into(), "Can − da".into()),
            ("çok uzun".into(), "Can +".into()),
        ]
    );
    assert_eq!(m.comments[0].created, "2027-01-31T18:20");
    assert_eq!(m.notes, ["3 tracked changes were accepted and are comments now"]);
    let _: &Text = &m.chapters[1].scenes[0];
}
