//! Word documents that once lost words, changed their order or were too much for the memory.

use super::*;

const EMOJI: &[u8] = include_bytes!("emoji.docx");
const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest";
const PICTURE: &str = "<w:r><w:drawing><a:blip r:embed='rId0'/></w:drawing></w:r>";

fn run(content: &str) -> String {
    format!("<w:r>{content}</w:r>")
}
fn choice(choice: &str, fallback: &str) -> String {
    format!(
        "<mc:AlternateContent><mc:Choice Requires='x'>{choice}</mc:Choice><mc:Fallback>{fallback}</mc:Fallback></mc:AlternateContent>"
    )
}
/// An emoji as Word writes it: the font and the sign both in two versions.
fn emoji(code: &str, sign: &str) -> String {
    let font = choice("", "<w:rFonts w:ascii='Segoe UI Emoji'/>");
    let sign = choice(&format!("<w16se:symEx w16se:char='{code}'/>"), &format!("<w:t>{sign}</w:t>"));
    run(&format!("<w:rPr>{font}<w:i/></w:rPr>{sign}"))
}
fn text_box(content: &str) -> String {
    let content = format!("<w:txbxContent>{content}</w:txbxContent>");
    run(&choice(&content, &content))
}
fn with_picture(body: &str) -> Manuscript {
    checked(&docx_with(body, &[("media/a.png", "image", PNG)]))
}
fn with_notes(body: &str, notes: &str) -> Vec<u8> {
    let notes = format!("<w:footnotes>{notes}</w:footnotes>");
    docx_with(body, &[("footnotes.xml", "footnotes", notes.as_bytes())])
}
fn note(id: usize, content: &str) -> String {
    format!("<w:footnote w:id='{id}'>{content}</w:footnote>")
}
fn refers(id: usize) -> String {
    run(&format!("<w:footnoteReference w:id='{id}'/>"))
}
fn too_big(bytes: &[u8]) -> bool {
    read_docx(bytes).is_err_and(|e| e.to_string().contains("too big"))
}

#[test]
fn a_document_from_libreoffice_with_emoji_notes_captions_and_a_table() {
    let m = checked(EMOJI);
    assert_eq!(
        shape(&m),
        [
            "Işık[Elif güldü 😊 ve sustu. 👩‍🚀 geldi. [Kışın olur 🌊.] / Ada haritası / Sonra uyudu. /  / Kutudaki resim 🏝 / Ad | Yaş / Işıl 🎨 | 42 / Son [Bitti.]]"
        ]
    );
    assert_eq!(with_style(paras(&m)[1], Style::ITALIC), ["haritası"]);
    assert!([1, 3].iter().all(|i| matches!(paras(&m)[*i].kind, ParaKind::Image(_))));
    assert_eq!(m.images.len(), 2);
}

#[test]
fn a_caption_with_a_line_break_keeps_its_formats_in_place() {
    let caption = "<w:p><w:pPr><w:pStyle w:val='Caption'/></w:pPr><w:r><w:t>Ada</w:t><w:br/></w:r><w:r><w:rPr><w:i/></w:rPr><w:t>ş</w:t><w:br/><w:t>x</w:t></w:r></w:p>";
    let m = with_picture(&format!("<w:p>{PICTURE}</w:p>{caption}"));
    let p = paras(&m)[0];
    assert_eq!(p.text, "Ada ş x");
    assert_eq!(with_style(p, Style::ITALIC), ["ş x"]);
}

#[test]
fn emoji_from_word_are_there_once() {
    let body = format!("<w:p>{}{}{}</w:p>", run("<w:t>a</w:t>"), emoji("1F60A", "😊"), run("<w:t>b</w:t>"));
    let m = read(&body);
    assert_eq!(shape(&m), ["[a😊b]"]);
    assert_eq!(with_style(paras(&m)[0], Style::ITALIC), ["😊"]);
    // In a text box, which has two versions of its own.
    assert_eq!(shape(&read(&format!("<w:p>{}</w:p>", text_box(&body)))), ["[a😊b]"]);
}

#[test]
fn the_second_version_counts_where_the_first_says_nothing() {
    // A drawing made with a pen, and a picture for programs that do not know it.
    let ink = run(&choice("<w14:contentPart r:id='rId7'/>", PICTURE));
    let m = with_picture(&format!("<w:p>{ink}{}</w:p>", run("<w:t>a</w:t>")));
    assert!(matches!(paras(&m)[0].kind, ParaKind::Image(_)));
    assert_eq!(m.images.len(), 1);
    let two = "<mc:AlternateContent><mc:Choice><w:t>a</w:t></mc:Choice><mc:Choice><w:t>b</w:t></mc:Choice></mc:AlternateContent>";
    assert_eq!(shape(&read(&format!("<w:p>{}</w:p>", run(two)))), ["[a]"]);
}

#[test]
fn words_after_a_paragraph_inside_a_paragraph_stay() {
    // Shapes pasted from PowerPoint have paragraphs of their own in the middle of a run.
    let shape_text = run("<a:p><a:r><a:t>shape</a:t></a:r></a:p>");
    let body = format!("<w:p>{}{shape_text}{}</w:p>", run("<w:t>before</w:t>"), run("<w:t>after</w:t>"));
    assert_eq!(shape(&read(&body)), ["[before / shape / after]"]);
}

#[test]
fn a_page_break_in_a_joined_paragraph_keeps_the_order() {
    let deleted = "<w:pPr><w:rPr><w:del w:id='1'/></w:rPr></w:pPr>";
    let long = "word ".repeat(40);
    let body = format!(
        "<w:p>{deleted}<w:r><w:t>{long}</w:t><w:br w:type='page'/><w:t>Second </w:t></w:r></w:p>{}{}",
        p("half."),
        p("Third.")
    );
    assert_eq!(shape(&read(&body)), [format!("[{}]", long.trim()), "[Second half. / Third.]".into()]);
}

#[test]
fn a_page_break_in_the_last_paragraph_of_a_section_keeps_both_pages() {
    let long = "word ".repeat(40);
    let body = format!(
        "<w:p><w:pPr><w:sectPr/></w:pPr><w:r><w:t>{long}</w:t><w:br w:type='page'/><w:t>{long}</w:t></w:r></w:p>{}",
        p(&long)
    );
    assert_eq!(read(&body).chapters.len(), 3);
}

#[test]
fn a_document_that_ends_in_the_middle_is_an_error() {
    let xml = format!("<w:document><w:body>{}{}</w:body></w:document>", p("One &amp; two."), p("Üç."));
    let read = |xml: &str| read_docx(&zip(&[("word/document.xml", xml.as_bytes())]));
    assert_eq!(shape(&read(&xml).unwrap()), ["[One & two. / Üç.]"]);
    for (cut, _) in xml.char_indices() {
        assert!(read(&xml[..cut]).is_err(), "{}", &xml[..cut]);
    }
    let notes = "<w:footnotes><w:footnote w:id='1'><w:p><w:r><w:t>Lo";
    let bytes = docx_with(&p("a"), &[("footnotes.xml", "footnotes", notes.as_bytes())]);
    assert!(read_docx(&bytes).unwrap_err().to_string().contains("damaged"));
}

#[test]
fn a_novel_with_hundreds_of_footnotes_is_read() {
    let words = "Uzun bir dipnot, birkaç cümle. ".repeat(20);
    let notes: String = (1..=800).map(|i| note(i, &(p(&words) + &p("Son.")))).collect();
    let body: String =
        (1..=800).map(|i| format!("<w:p><w:r><w:t>Metin</w:t></w:r>{}</w:p>", refers(i))).collect();
    let m = checked(&with_notes(&body, &notes));
    assert_eq!(m.notes, ["800 footnotes were turned into text in brackets"]);
    let end = format!("Metin [{} Son.]", words.trim());
    assert!(paras(&m).len() == 800 && paras(&m).iter().all(|p| p.text == end));
}

#[test]
fn notes_that_are_referred_to_again_and_again_do_not_fill_the_memory() {
    let long = "x".repeat(1 << 20);
    assert!(too_big(&with_notes(&format!("<w:p>{}</w:p>", refers(1).repeat(150)), &note(1, &p(&long)))));
    // Little text, but many formats, pictures or empty lines.
    let formats: String =
        (0..2000).map(|_| "<w:r><w:t>a</w:t></w:r><w:r><w:rPr><w:b/></w:rPr><w:t>a</w:t></w:r>").collect();
    let body = format!("<w:p>{}</w:p>", refers(1).repeat(2000));
    assert!(too_big(&with_notes(&body, &note(1, &format!("<w:p>{formats}</w:p>")))));
    assert!(too_big(&with_notes(&body, &note(1, &"<w:p/>".repeat(2000)))));
    // Each note refers twice to the one before.
    let twice = |i: usize| note(i, &format!("<w:p><w:r><w:t>a</w:t></w:r>{0}{0}</w:p>", refers(i - 1)));
    let notes: String = (1..=25).map(twice).collect();
    assert!(too_big(&with_notes(&p("a"), &notes)));
}

#[test]
fn tables_in_tables() {
    let nested = |depth: usize| {
        "<w:tbl><w:tr><w:tc>".repeat(depth)
            + &p("a")
            + &format!("</w:tc><w:tc>{}</w:tc></w:tr></w:tbl>", p("x")).repeat(depth)
    };
    assert_eq!(shape(&read(&nested(8))), [format!("[a{}]", " | x".repeat(8))]);
    assert!(too_big(&docx(&nested(20_000))));
}

#[test]
fn endless_comments_and_breaks_do_not_hang() {
    let n = 20_000;
    let comment = |i| format!("<w:comment w:id='{i}'><w:p><w:r><w:t>c</w:t></w:r></w:p></w:comment>");
    let comments = format!("<w:comments>{}</w:comments>", (0..n).map(comment).collect::<String>());
    let open: String = (0..n).map(|i| format!("<w:commentRangeStart w:id='{i}'/>")).collect();
    let body = format!("<w:p>{open}{}</w:p>", run("<w:t>a</w:t>").repeat(n));
    let m = checked(&docx_with(&body, &[("comments.xml", "comments", comments.as_bytes())]));
    assert_eq!(m.comments.last().unwrap().len(), 2 * n - 1, "all of them are at the only word");
    let spaces = run(&format!("<w:t xml:space='preserve'>{}</w:t>", " ".repeat(10 * n)));
    let breaks = run("<w:br w:type='page'/>").repeat(n) + &PICTURE.repeat(n);
    let m = with_picture(&format!("<w:p>{spaces}{breaks}</w:p>"));
    assert_eq!(paras(&m).len(), n);
}

#[test]
fn headers_with_words_are_left_out_and_said() {
    let said = |content: &str| {
        let part = format!("<w:hdr><w:p>{content}</w:p></w:hdr>");
        let m = checked(&docx_with(&p("Kar yağdı."), &[("header1.xml", "header", part.as_bytes())]));
        m.notes.iter().any(|n| n.contains("Headers and footers"))
    };
    assert!(said(&run("<w:t>Tuz Yolu</w:t>")));
    // A page number alone is nothing to talk about.
    assert!(!said(&run("<w:instrText> PAGE </w:instrText><w:t>12</w:t>")));
}
