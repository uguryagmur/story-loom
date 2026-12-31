//! Whole files, from bytes to a book. The files in `import/` were made with LibreOffice; tricky
//! documents are built here as Word would write them.

#[path = "import/excel.rs"]
mod excel;
#[path = "import/languages.rs"]
mod languages;
#[path = "import/notes.rs"]
mod notes;
#[path = "import/remarks.rs"]
mod remarks;
#[path = "import/word.rs"]
mod word;

use loom_core::{Align, Book, CommentId, Edit, Highlight, Language, Para, ParaKind, SheetKind, Style, Text};
use loom_io::import::*;
use std::io::{Cursor, Read, Write};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

const ROMAN: &[u8] = include_bytes!("import/roman.docx");
const TYPED: &[u8] = include_bytes!("import/typed.docx");
const NOTES: &[u8] = include_bytes!("import/notes.xlsx");
const GRID: &[u8] = include_bytes!("import/grid.xlsx");

// --- building files --------------------------------------------------------------------------

fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut z = ZipWriter::new(Cursor::new(vec![]));
    for (name, bytes) in files {
        z.start_file(*name, SimpleFileOptions::default()).unwrap();
        z.write_all(bytes).unwrap();
    }
    z.finish().unwrap().into_inner()
}

/// A Word file with this body and more parts, given as name, relation and XML.
fn docx_with(body: &str, parts: &[(&str, &str, &[u8])]) -> Vec<u8> {
    let document = format!("<w:document xmlns:w='w' xmlns:r='r'><w:body>{body}</w:body></w:document>");
    let start = "<Relationships><Relationship Id='r1' Type='x/officeDocument' Target='/word/document2.xml'/></Relationships>";
    let mut links = String::from("<Relationships>");
    for (i, (name, kind, _)) in parts.iter().enumerate() {
        links += &format!("<Relationship Id='rId{i}' Type='http://x/{kind}' Target='{name}'/>");
    }
    links += "</Relationships>";
    let names: Vec<String> = parts.iter().map(|p| format!("word/{}", p.0)).collect();
    let mut files: Vec<(&str, &[u8])> = vec![
        ("_rels/.rels", start.as_bytes()),
        ("word/document2.xml", document.as_bytes()),
        ("word/_rels/document2.xml.rels", links.as_bytes()),
    ];
    files.extend(names.iter().zip(parts).map(|(n, p)| (n.as_str(), p.2)));
    zip(&files)
}
fn docx(body: &str) -> Vec<u8> {
    docx_with(body, &[])
}
fn read(body: &str) -> Manuscript {
    checked(&docx(body))
}
fn p(text: &str) -> String {
    format!("<w:p><w:r><w:t xml:space='preserve'>{text}</w:t></w:r></w:p>")
}
fn styled(style: &str, text: &str) -> String {
    format!("<w:p><w:pPr><w:pStyle w:val='{style}'/></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>")
}

// --- looking at results ----------------------------------------------------------------------

/// Reads a document and checks the rules every text of a book must keep.
fn checked(bytes: &[u8]) -> Manuscript {
    let m = read_docx(bytes).unwrap();
    let texts = || m.chapters.iter().flat_map(|c| &c.scenes);
    texts().for_each(|t| t.check());
    for p in texts().flat_map(|t| t.paras()) {
        assert!(!p.text.contains('\u{2028}'));
        for m2 in &p.marks {
            assert!(m2.format.comment.is_none_or(|c| (c.0 as usize) < m.comments.len()));
        }
        if let ParaKind::Image(n) = p.kind {
            assert!((n.0 as usize) < m.images.len());
        }
    }
    m
}
fn paras(m: &Manuscript) -> Vec<&Para> {
    m.chapters.iter().flat_map(|c| &c.scenes).flat_map(|s| s.paras()).map(|p| &**p).collect()
}
/// A paragraph with its footnotes in brackets, a table with its rows below the caption.
fn readable(p: &Para) -> Vec<String> {
    let mut lines = p.readable();
    if p.table.is_some() && lines[0].is_empty() {
        lines.remove(0);
    }
    lines
}
/// `part/title[scene|scene]`, paragraphs joined with a slash.
fn shape(m: &Manuscript) -> Vec<String> {
    let lines = |s: &Text| s.paras().iter().flat_map(|p| readable(p)).collect::<Vec<_>>().join(" / ");
    let scenes = |c: &Chapter| c.scenes.iter().map(lines).collect::<Vec<_>>();
    let part = |c: &Chapter| c.part.as_ref().map_or(String::new(), |p| format!("{p}/"));
    m.chapters.iter().map(|c| format!("{}{}[{}]", part(c), c.title, scenes(c).join("|"))).collect()
}
/// The words of the comments.
fn said(m: &Manuscript) -> Vec<&str> {
    m.comments.iter().map(|c| c.text.as_str()).collect()
}
/// The stretches of a paragraph that have this style.
fn with_style(p: &Para, style: Style) -> Vec<&str> {
    p.segments().into_iter().filter(|(_, f)| f.style.has(style)).map(|(r, _)| &p.text[r]).collect()
}
/// The commented words with what the comment says: + for new words, − for deleted ones.
fn changes(m: &Manuscript) -> Vec<(String, String)> {
    let mut out: Vec<(String, u64, String)> = vec![];
    let texts = || m.chapters.iter().flat_map(|c| &c.scenes);
    for p in texts().flat_map(|t| std::iter::once(t).chain(t.inners().map(|i| i.1))).flat_map(|t| t.paras()) {
        for (r, f) in p.segments() {
            let Some(id) = f.comment.map(|c| c.0) else { continue };
            let c = &m.comments[id as usize];
            let change = match c.from.as_ref().and_then(|f| f.change.as_ref()) {
                Some(Edit::Inserted) => "+".into(),
                Some(Edit::Deleted(words)) => format!("− {words}"),
                None => String::new(),
            };
            let author = c.from.as_ref().map_or("", |f| f.author.as_str());
            let said = [author, &change, &c.text].into_iter().filter(|s| !s.is_empty());
            let said = said.collect::<Vec<_>>().join(" ");
            match out.last_mut() {
                Some(last) if last.1 == id => last.0 += &p.text[r],
                _ => out.push((p.text[r].into(), id, said)),
            }
        }
    }
    out.into_iter().map(|(words, _, said)| (words, said)).collect()
}
/// All words of the document that are missing in the manuscript.
fn left_out(bytes: &[u8]) -> Vec<String> {
    let mut xml = String::new();
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    let name =
        if zip.by_name("word/document.xml").is_ok() { "word/document.xml" } else { "word/document2.xml" };
    zip.by_name(name).unwrap().read_to_string(&mut xml).unwrap();
    // The second copy of text boxes for old versions of Word.
    while let (Some(a), Some(b)) = (xml.find("<mc:Fallback>"), xml.find("</mc:Fallback>")) {
        xml.replace_range(a..b + 14, "");
    }
    let mut all = String::new();
    for gap in ["</w:p>", "<w:br/>", "<w:br w:type=\"page\"/>", "<w:tab/>"] {
        xml = xml.replace(gap, "<w:t> </w:t>");
    }
    for piece in xml.split("<w:t").skip(1) {
        let is_text = piece.starts_with(['>', ' ']);
        let text = piece.split_once('>').and_then(|(_, t)| t.split_once("</w:t>"));
        if let (true, Some((t, _))) = (is_text, text) {
            all += &t.replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&");
        }
    }
    let m = checked(bytes);
    let mut there = format!("{} ", m.title);
    for c in &m.chapters {
        there += &format!("{} {} ", c.part.clone().unwrap_or_default(), c.title);
        there.extend(c.scenes.iter().flat_map(|s| s.readable()).map(|l| l + " "));
    }
    let mut there: Vec<&str> = there.split_whitespace().collect();
    let mut missing = vec![];
    for word in all.split_whitespace() {
        match there.iter().position(|w| *w == word) {
            Some(i) => _ = there.swap_remove(i),
            None => missing.push(word.to_owned()),
        }
    }
    missing
}

// --- Word ------------------------------------------------------------------------------------

#[test]
fn a_turkish_novel_with_heading_styles() {
    let m = checked(ROMAN);
    assert_eq!(m.title, "Tuz Yolu");
    assert_eq!(
        shape(&m),
        [
            "Kış/Fırtına[Elif sabah erkenden kalktı; ığüşöç İĞÜŞÖÇ harfleri yerli yerindeydi. / “Gidiyorum,” dedi Işıl. Kimse duymadı.|Ertesi gün sarı bir ışık vardı. / Bir mektup: deniz seni çağırıyor. / Anahtar / Harita / Önce bak / Sonra git]",
            "[Satır bir / satır iki. / Ad | Yaş / Işıl | 42]",
            "/Deniz & Ada[Son.]",
            "Epilog[Bitti <gerçekten>.]",
        ]
    );
    let all = paras(&m);
    assert_eq!(with_style(all[0], Style::ITALIC), ["sabah"]);
    assert_eq!(with_style(all[0], Style::BOLD), ["kalktı"]);
    assert_eq!(with_style(all[0], Style::UNDERLINE), ["ığüşöç İĞÜŞÖÇ"]);
    assert_eq!(with_style(all[1], Style(3)), ["Işıl"]);
    assert_eq!(with_style(all[1], Style::STRIKE), ["Kimse"]);
    assert_eq!(all[2].align, Align::Right);
    assert_eq!(all[2].marks[0].format.highlight, Some(Highlight::Yellow));
    use ParaKind::*;
    let kinds: Vec<_> = all[2..8].iter().map(|p| p.kind).collect();
    assert_eq!(kinds, [Body, Quote, Bullet, Bullet, Numbered, Numbered]);
    assert_eq!(m.notes, [""; 0]);
    assert_eq!(
        left_out(ROMAN),
        ["Birinci", "Kısım:", "Bölüm", "1:", "*", "*", "*", "Bölüm", "2", "İkinci", "Kısım", "Bölüm", "3:"]
    );
}

#[test]
fn a_novel_without_styles_but_with_comments_and_changes() {
    let m = checked(TYPED);
    assert_eq!((m.title.as_str(), m.author.as_str()), ("The Salt Road", "Defne Aydın"));
    assert_eq!(m.chapters.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["The Sea", "THE ISLAND"]);
    let first = &m.chapters[0].scenes;
    assert_eq!(first[0].plain(), "For my mother");
    assert_eq!(
        first[1].readable(),
        ["It was cold, very cold indeed [In winter.].", "She slowly went home.\tFar away."]
    );
    assert!(first[2].plain().starts_with("A link and a box."));
    let p = first[1].para(0);
    assert_eq!(with_style(p, Style::ITALIC), ["cold"]);
    assert_eq!(with_style(p.notes[0].para(0), Style::ITALIC), ["winter"]);
    assert_eq!(with_style(first[1].para(1), Style::SMALL_CAPS), ["away"]);
    let comment = p.marks.iter().find(|m| m.format.comment == Some(CommentId(0))).unwrap();
    assert_eq!(&p.text[comment.start..comment.end], " very cold");
    assert_eq!(said(&m), ["Too cold?", "", ""], "and two changes");
    assert_eq!(
        (m.comments[0].from.as_ref().unwrap().author.as_str(), m.comments[0].created.as_str()),
        ("B", "2024-01-01T00:00")
    );
    assert!(first[2].para(0).marks.is_empty(), "links are plain text");
    assert_eq!(
        left_out(TYPED),
        ["CHAPTER", "ONE:", "indeed.", "#", "CHAPTER", "TWO"],
        "the full stop is behind the footnote"
    );
}

#[test]
fn turkish_style_ids_and_inherited_formats() {
    let styles = "<w:styles>
        <w:style w:type='paragraph' w:default='1' w:styleId='Normal'><w:pPr><w:jc w:val='both'/></w:pPr></w:style>
        <w:style w:type='paragraph' w:styleId='Balk1'><w:name w:val='heading 1'/><w:rPr><w:b/></w:rPr></w:style>
        <w:style w:type='paragraph' w:styleId='Dusunce'><w:rPr><w:i/></w:rPr></w:style>
        <w:style w:type='paragraph' w:styleId='Ic'><w:basedOn w:val='Dusunce'/></w:style>
        <w:style w:type='character' w:styleId='Vurgu'><w:rPr><w:i/><w:b/></w:rPr></w:style>
        <w:style w:type='paragraph' w:styleId='T1'><w:name w:val='toc 1'/></w:style>
    </w:styles>";
    let body = [
        styled("T1", "Bölüm 1\t3"),
        styled("Balk1", "BÖLÜM 1: IŞIK"),
        "<w:p><w:pPr><w:pStyle w:val='Ic'/></w:pPr><w:r><w:t>düşün</w:t></w:r><w:r><w:rPr><w:i w:val='0'/></w:rPr><w:t>ce</w:t></w:r>\
         <w:r><w:rPr><w:rStyle w:val='Vurgu'/></w:rPr><w:t> roman</w:t></w:r></w:p>"
            .into(),
        "<w:p><w:pPr><w:jc w:val='left'/></w:pPr><w:r><w:t>sol</w:t></w:r></w:p>".into(),
        p("a"),
        p("b"),
    ];
    let m = checked(&docx_with(&body.concat(), &[("styles.xml", "styles", styles.as_bytes())]));
    assert_eq!(shape(&m), ["IŞIK[düşünce roman / sol / a / b]"]);
    let all = paras(&m);
    assert_eq!(with_style(all[0], Style::ITALIC), ["düşün"]);
    assert_eq!(with_style(all[0], Style::BOLD), [" roman"]);
    assert_eq!((all[1].align, all[2].align), (Align::Left, Align::Auto));
    assert_eq!(m.notes, ["The table of contents was left out; the app makes its own"]);
}

#[test]
fn words_split_into_runs_come_together() {
    let run = |t: &str| format!("<w:r><w:rPr><w:i/></w:rPr><w:t>{t}</w:t></w:r>");
    let m = read(&format!("<w:p>{}<w:proofErr/>{}{}</w:p>", run("ya"), run("ğ"), run("mur")));
    let p = paras(&m)[0];
    assert_eq!((p.text.as_str(), p.marks.len()), ("yağmur", 1));
}

#[test]
fn special_characters_and_line_breaks() {
    let m = read(
        "<w:p><w:r><w:tab/><w:t>a</w:t><w:tab/><w:t>b\u{a0}c</w:t><w:noBreakHyphen/><w:t>d&#x131; &amp; e</w:t><w:br/><w:t>f</w:t>\
         <w:sym w:font='Wingdings' w:char='F04A'/></w:r></w:p>",
    );
    assert_eq!(shape(&m), ["[a\tb\u{a0}c\u{2011}dı & e / f☺]"]);
}

#[test]
fn tracked_changes_and_fields() {
    let m = read(
        "<w:p><w:pPr><w:rPr><w:del w:id='1'/></w:rPr></w:pPr><w:r><w:t>One </w:t></w:r><w:del><w:r><w:delText>no</w:delText></w:r></w:del></w:p>\
         <w:p><w:r><w:rPr><w:b/><w:rPrChange><w:rPr><w:i/></w:rPr></w:rPrChange></w:rPr><w:t>line</w:t></w:r>\
         <w:moveFrom><w:r><w:t>moved</w:t></w:r></w:moveFrom><w:ins><w:r><w:t> in</w:t></w:r></w:ins><w:moveTo><w:r><w:t> moved</w:t></w:r></w:moveTo></w:p>\
         <w:p><w:r><w:fldChar w:fldCharType='begin'/></w:r><w:r><w:instrText> HYPERLINK </w:instrText><w:t>code</w:t></w:r><w:r><w:fldChar w:fldCharType='separate'/></w:r>\
         <w:r><w:t>result</w:t></w:r><w:r><w:fldChar w:fldCharType='end'/></w:r><w:fldSimple w:instr='DATE'><w:r><w:t> 2024</w:t></w:r></w:fldSimple></w:p>\
         <w:p><w:r><w:fldChar w:fldCharType='begin'/></w:r></w:p><w:p><w:r><w:t>never hidden</w:t></w:r></w:p>",
    );
    assert_eq!(shape(&m), ["[One line in moved / result 2024 / never hidden]"]);
    assert_eq!(with_style(paras(&m)[0], Style::BOLD), ["line"]);
    let words = |a: usize| changes(&m).into_iter().nth(a).unwrap();
    assert_eq!(words(0), ("One".into(), "− no".into()));
    assert_eq!(words(1), (" in moved".into(), "− moved".into()));
    assert_eq!(changes(&m).len(), 2);
    assert_eq!(
        m.notes[1..],
        [
            "2 tracked changes were accepted and are comments now",
            "Tracked changes of the formatting were accepted without a comment"
        ]
    );
}

#[test]
fn unusual_parts_of_a_document_keep_their_words() {
    let m = read(
        "<w:p><w:r><w:rPr><w:vanish/><w:highlight w:val='cyan'/></w:rPr><w:t>hidden</w:t></w:r>\
         <w:r><w:rPr><w:highlight w:val='green'/></w:rPr><w:t> green</w:t></w:r>\
         <w:r><w:rPr><w:highlight w:val='none'/></w:rPr><w:t> none</w:t><w:cr/><w:t><![CDATA[a &lt; b]]> &quot;c&quot; &apos;d&apos;</w:t></w:r></w:p>\
         <w:p><w:pPr><w:sectPr><w:type w:val='continuous'/></w:sectPr></w:pPr><w:r><w:t>same page</w:t></w:r></w:p>\
         <w:p><w:r><w:t>two\nlines</w:t><w:sym w:font='Webdings' w:char='61'/></w:r></w:p><w:altChunk/>",
    );
    assert_eq!(shape(&m), ["[hidden green none / a &lt; b \"c\" 'd' / same page / two lines\u{f061}]"]);
    let colours: Vec<_> = paras(&m)[0].marks.iter().map(|k| k.format.highlight).collect();
    assert_eq!(colours, [Some(Highlight::Blue), Some(Highlight::Green)]);
    assert_eq!(
        m.notes,
        [
            "1 symbol from a special font may look different",
            "1 document inside the file could not be read",
            "Hidden text is now visible"
        ]
    );
}

#[test]
fn a_document_in_utf_16_is_read() {
    let xml = format!("<w:document xmlns:w='w'><w:body>{}</w:body></w:document>", p("Işık söndü."));
    let wide: Vec<u8> =
        "\u{feff}".encode_utf16().chain(xml.encode_utf16()).flat_map(u16::to_le_bytes).collect();
    assert_eq!(shape(&checked(&zip(&[("word/document.xml", &wide)]))), ["[Işık söndü.]"]);
}

#[test]
fn automatic_numbers_as_chapter_headings() {
    let numbering = "<w:numbering><w:abstractNum w:abstractNumId='0'><w:lvl w:ilvl='0'><w:numFmt w:val='decimal'/><w:lvlText w:val='%1. Bölüm'/></w:lvl></w:abstractNum>
        <w:num w:numId='5'><w:abstractNumId w:val='0'/></w:num></w:numbering>";
    let heading = |t: &str| {
        format!(
            "<w:p><w:pPr><w:numPr><w:ilvl w:val='0'/><w:numId w:val='5'/></w:numPr></w:pPr><w:r><w:t>{t}</w:t></w:r></w:p>"
        )
    };
    let body = [heading(""), p("a"), heading("Deniz"), p("b")].concat();
    let m = checked(&docx_with(&body, &[("numbering.xml", "numbering", numbering.as_bytes())]));
    assert_eq!(shape(&m), ["[a]", "Deniz[b]"]);
}

#[test]
fn outline_levels_and_long_headings() {
    let level = |n: u8, t: &str| {
        format!("<w:p><w:pPr><w:outlineLvl w:val='{n}'/></w:pPr><w:r><w:t>{t}</w:t></w:r></w:p>")
    };
    let long = "kelime ".repeat(60);
    let m = read(
        &[level(0, "Deniz"), p("a"), level(9, "b"), level(0, long.trim()), level(0, "Kara"), p("c")].concat(),
    );
    assert_eq!(shape(&m), [format!("Deniz[a / b / {}]", long.trim()), "Kara[c]".into()]);
}

#[test]
fn page_breaks_inside_paragraphs() {
    let long = "word ".repeat(40);
    let m = read(&format!(
        "<w:p><w:r><w:t>{long}</w:t><w:br w:type='page'/><w:t>Next page.</w:t></w:r></w:p><w:p><w:pPr><w:sectPr/></w:pPr></w:p>{}",
        p("Third.")
    ));
    assert_eq!(shape(&m), [format!("[{}]", long.trim()), "[Next page.]".into(), "[Third.]".into()]);
}

#[test]
fn pictures_and_captions() {
    let drawing = |id: &str| format!("<w:r><w:drawing><a:blip r:embed='{id}'/></w:drawing></w:r>");
    let body = format!(
        "<w:p>{}</w:p>{}<w:p><w:r><w:t>text</w:t></w:r>{}{}</w:p>",
        drawing("rId0"),
        styled("Caption", "Harita"),
        drawing("rId0"),
        drawing("rId1")
    );
    let png = b"\x89PNG\r\n\x1a\nrest";
    let m = checked(&docx_with(&body, &[("media/a.png", "image", png), ("media/b.emf", "image", b"emf")]));
    let kinds: Vec<_> =
        paras(&m).iter().map(|p| (matches!(p.kind, ParaKind::Image(_)), p.text.clone())).collect();
    assert_eq!(kinds, [(true, "Harita".into()), (false, "text".into()), (true, String::new())]);
    assert_eq!(
        (m.images.len(), m.images[0].name.as_str(), m.images[0].mime.as_str()),
        (1, "a.png", "image/png")
    );
    assert_eq!(m.notes, ["1 picture could not be taken over; only PNG and JPEG work"]);
}

#[test]
fn comments_on_the_same_words_or_on_none() {
    let comments = "<w:comments><w:comment w:id='7'><w:p><w:r><w:t>First</w:t></w:r></w:p><w:p><w:r><w:t>more</w:t></w:r></w:p></w:comment>
        <w:comment w:id='8'><w:p><w:r><w:t>Reply</w:t></w:r></w:p></w:comment>
        <w:comment w:id='9'><w:p><w:r><w:t>Point</w:t></w:r></w:p></w:comment>
        <w:comment w:id='10'><w:p><w:r><w:t>Lost</w:t></w:r></w:p></w:comment></w:comments>";
    let body = "<w:p><w:commentRangeStart w:id='7'/><w:commentRangeStart w:id='8'/><w:r><w:t>Hot tea</w:t></w:r><w:commentRangeEnd w:id='7'/><w:r><w:commentReference w:id='7'/></w:r>\
        <w:commentRangeEnd w:id='8'/><w:r><w:commentReference w:id='8'/></w:r><w:r><w:t> at last</w:t></w:r><w:r><w:commentReference w:id='9'/></w:r></w:p>";
    let m = checked(&docx_with(body, &[("comments.xml", "comments", comments.as_bytes())]));
    let p = paras(&m)[0];
    let marked: Vec<_> = p
        .marks
        .iter()
        .map(|k| (&p.text[k.start..k.end], m.comments[k.format.comment.unwrap().0 as usize].text.as_str()))
        .collect();
    assert_eq!(marked, [("Hot tea", "First\nmore\nReply"), ("last", "Point")]);
    assert_eq!(m.notes, ["A comment has no place in the text: “Lost”"]);
}

#[test]
fn tables_that_only_draw_a_frame_keep_their_paragraphs() {
    let cell = |c: &str| format!("<w:tc>{c}</w:tc>");
    let inner = format!("<w:tbl><w:tr>{}{}</w:tr></w:tbl>", cell(&p("x")), cell(&(p("y") + &p("z"))));
    let m = read(&format!("<w:tbl><w:tr>{}</w:tr></w:tbl>{}", cell(&(p("a") + &p("b") + &inner)), p("c")));
    assert_eq!(shape(&m), ["[a / b / x | y z / c]"]);
    assert_eq!(m.notes, ["1 table was turned into text"]);
}

// --- broken and hostile files ----------------------------------------------------------------

#[test]
fn other_files_give_an_error_that_helps() {
    let message = |b: &[u8]| read_docx(b).unwrap_err().to_string();
    assert!(message(b"").contains("not a Word"));
    assert!(message(b"{\\rtf1 hello}").contains("not a Word"));
    assert!(message(NOTES).contains("not a Word"));
    assert!(message(&zip(&[("a", b"b")])).contains("not a Word"));
    assert!(message(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1]).contains("password"));
    assert!(read_xlsx(b"PK\x03\x04").is_err());
    assert!(read_xlsx(ROMAN).is_err());
    assert!(read_docx(&docx("<w:p><w:r></w:p>")).is_err());
    assert!(read_docx(&docx("")).unwrap().chapters.is_empty());
}

#[test]
fn damaged_files_never_panic() {
    let step = |len: usize| (len / 60).max(1);
    for bytes in [ROMAN, TYPED, NOTES, GRID] {
        for cut in (0..bytes.len()).step_by(step(bytes.len())) {
            _ = read_docx(&bytes[..cut]);
            _ = read_xlsx(&bytes[..cut]);
            let mut b = bytes.to_vec();
            b[cut] ^= 0x55;
            _ = read_docx(&b);
            _ = read_xlsx(&b);
        }
    }
    // The XML itself, without the check sums of the zip file in the way.
    let mut xml = String::new();
    ZipArchive::new(Cursor::new(TYPED))
        .unwrap()
        .by_name("word/document.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    let body = &xml[xml.find("<w:body>").unwrap() + 8..xml.find("</w:body>").unwrap()];
    let tags: Vec<usize> = body.match_indices("<w:").map(|(i, _)| i).collect();
    for i in tags.iter().step_by(step(tags.len())) {
        _ = read_docx(&docx(&body[..*i]));
        let name = body[i + 3..].split(['>', ' ', '/']).next().unwrap();
        _ = read_docx(&docx(&body.replace(&format!("w:{name}"), "w:p")));
        _ = read_docx(&docx(&body.replace(&format!("w:{name}"), "w:txbxContent")));
    }
}

#[test]
fn deep_nesting_is_no_problem() {
    let n = 20_000;
    _ = read_docx(&docx(&("<w:tbl><w:tr><w:tc><w:p>".repeat(n) + &"</w:p></w:tc></w:tr></w:tbl>".repeat(n))));
    _ = read_docx(&docx(
        &("<w:p><w:r><w:txbxContent>".repeat(n) + &"</w:txbxContent></w:r></w:p>".repeat(n)),
    ));
}

#[test]
fn a_zip_bomb_is_refused() {
    let zeros = vec![b' '; 201 << 20];
    let bomb = zip(&[("word/document.xml", &zeros)]);
    assert!(bomb.len() < 1 << 20);
    assert!(read_docx(&bomb).unwrap_err().to_string().contains("too big"));
    assert!(read_xlsx(&bomb).unwrap_err().to_string().contains("too big"));
}

/// `cargo test -p loom-io --release --test import -- --ignored speed --nocapture`
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_a_long_novel() {
    let mut body = String::new();
    for c in 1..=50 {
        body += &styled("Heading1", &format!("Bölüm {c}"));
        for i in 0..75 {
            body += "<w:p w:rsidR='00AB12CD' w:rsidRDefault='00AB12CD'><w:pPr><w:pStyle w:val='Normal'/><w:jc w:val='both'/><w:rPr><w:lang w:val='tr-TR'/></w:rPr></w:pPr>";
            for w in 0..10 {
                let italic = if w == i % 10 { "<w:i/>" } else { "" };
                body += &format!(
                    "<w:r w:rsidRPr='00EF34'><w:rPr>{italic}<w:lang w:val='tr-TR'/></w:rPr><w:t xml:space='preserve'>Elif denize uzun uzun baktı. </w:t></w:r>"
                );
            }
            body += "</w:p>";
        }
        body += &p("***");
    }
    let bytes = docx(&body);
    let start = std::time::Instant::now();
    let m = read_docx(&bytes).unwrap();
    let read = start.elapsed();
    assert!(m.word_count() >= 150_000, "{}", m.word_count());
    let mut book = Book::new("", "", Language::Turkish);
    let first = book.first();
    m.add_to_book(&mut book, first);
    println!("read in {read:?}, with adding to the book {:?}", start.elapsed());
    assert!(start.elapsed().as_secs_f32() < 1.0);
}

// --- Excel -----------------------------------------------------------------------------------

fn import(book: &mut Book, bytes: &[u8]) -> Vec<usize> {
    let sheets = read_xlsx(bytes).unwrap().sheets;
    let volume = book.first();
    let counts = sheets.iter().map(|s| apply(book, volume, s, &guess_mapping(s))).collect();
    book.check();
    counts
}

#[test]
fn character_notes_and_plot_from_excel() {
    let w = read_xlsx(NOTES).unwrap();
    assert_eq!(w.sheets[0].name, "Karakterler");
    assert_eq!(w.sheets[0].rows[0], ["Işıl Aydın", "42", "Ressam", "Denizden korkar.\nÇay içer."]);
    assert_eq!(w.sheets[0].rows[1][1], "60,5");
    let dates: Vec<_> = w.sheets[1].rows.iter().map(|r| (r[0].as_str(), r[2].as_str())).collect();
    assert_eq!(dates, [("2", "3 Mayıs 1943"), ("2", "9 Mayıs 1943"), ("1", "1 Aralık 1950")]);

    let mut b = Book::new("", "", Language::Turkish);
    assert_eq!(import(&mut b, NOTES), [2, 3]);
    let people: Vec<_> = b.sheets.values().filter(|s| s.kind == SheetKind::Character).collect();
    assert_eq!(people.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Işıl Aydın", "İlyas", "Can"]);
    assert_eq!((people[0].tagline.as_str(), people[0].fields[0].value.as_str()), ("Ressam", "42"));
    assert_eq!(people[0].notes.plain(), "Denizden korkar.\nÇay içer.");
    assert_eq!(b.sheets.values().filter(|s| s.kind == SheetKind::Place).count(), 1);

    assert_eq!(b.children(b.first()).len(), 2);
    let title = |id: &loom_core::NodeId| b.node(*id).title.clone();
    assert_eq!(b.scenes().iter().map(title).collect::<Vec<_>>(), ["Mektup", "Fırtına", "Kaçış"]);
    assert_eq!(b.story_order().iter().map(title).collect::<Vec<_>>(), ["Fırtına", "Kaçış", "Mektup"]);
    let storm = b.node(b.scenes()[1]);
    assert_eq!((storm.characters.len(), storm.when.as_str()), (3, "3 Mayıs 1943"));
    assert_eq!(b.sheets[&storm.pov.unwrap()].name, "Can");

    // The same file again changes nothing.
    let before = b.clone();
    assert_eq!(import(&mut b, NOTES), [2, 3]);
    assert!(before == b);
}

#[test]
fn a_plot_map_laid_out_as_a_grid() {
    let mut b = Book::new("", "", Language::EnglishUs);
    let elif = b.add_sheet(SheetKind::Character, "Elif Yılmaz");
    assert_eq!(import(&mut b, GRID), [4]);
    assert_eq!((b.children(b.first()).len(), b.sheets.len(), b.plotlines.len()), (3, 1, 1));
    let scenes: Vec<_> = b.scenes().iter().map(|id| b.node(*id).clone()).collect();
    assert_eq!(scenes[0].title, "She finds the key in the…");
    assert_eq!(scenes[0].synopsis, "She finds the key in the old boat and hides it.");
    assert_eq!(scenes[0].characters, [elif].into());
    assert_eq!(b.plotlines[scenes[1].plotlines.first().unwrap()].name, "The missing map");
    assert_eq!(scenes[1].notes.plain(), "ask Can");
    assert_eq!(b.children(b.children(b.first())[2]).len(), 2);
    let before = b.clone();
    import(&mut b, GRID);
    assert!(before == b);
}

#[test]
fn a_plot_joins_the_imported_novel() {
    let mut b = Book::new("", "", Language::Turkish);
    let first = b.first();
    checked(ROMAN).add_to_book(&mut b, first);
    let scenes = b.scenes().len();
    import(&mut b, NOTES);
    let titles: Vec<_> = b.walk().iter().map(|(_, id)| b.node(*id).title.clone()).collect();
    assert_eq!(b.scenes().len(), scenes + 3);
    let at = |t: &str| titles.iter().position(|x| x == t).unwrap();
    assert!(at("Fırtına") < at("Mektup") && at("Mektup") < at("Kaçış") && at("Kaçış") < at("Deniz & Ada"));
}

#[test]
fn a_novel_becomes_the_second_book_of_a_series() {
    let mut b = Book::new("Tuz", "Ela", Language::Turkish);
    let scene = b.scenes()[0];
    b.node_mut(scene).text = "İlk kitap.".into();
    let one = b.first();
    let before = (b.walk_in(one), b.volume(one).info.clone());
    let two = b.add_volume(1, "Kül");
    checked(ROMAN).add_to_book(&mut b, two);
    b.check();
    assert_eq!((b.walk_in(one), b.volume(one).info.clone()), before);
    assert!(b.walk_in(two).len() > before.0.len());
    assert_eq!(b.node(scene).text, "İlk kitap.".into());
    assert_eq!(b.volumes(), [one, two]);
}

#[test]
fn a_plot_from_excel_goes_to_the_chosen_book() {
    let mut b = Book::new("Tuz", "Ela", Language::Turkish);
    let one = b.first();
    let two = b.add_volume(1, "Kül");
    let before = b.walk_in(one);
    let sheets = read_xlsx(NOTES).unwrap().sheets;
    let counts: Vec<usize> = sheets.iter().map(|s| apply(&mut b, two, s, &guess_mapping(s))).collect();
    b.check();
    assert!(counts.iter().sum::<usize>() > 0);
    assert_eq!(b.walk_in(one), before);
    assert!(b.walk_in(two).len() > 3);
}
