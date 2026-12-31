mod body;
mod inner;
mod run;
mod style;

use super::measures::{FrontPage, Leaf};
use super::{Parts, escape, family_first, pack, title_of};
use crate::{Edition, IoError, SectionKind, words::words};
use body::{Body, Remarked};
use loom_core::{Book, Comment, Edit, Language, NodeId, Para, lang};
use run::text_runs;
use std::fmt::Write;
use style::Layout;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DocxStyle {
    /// Standard manuscript format for agents and editors: Times New Roman 12, double spacing,
    /// contact details and word count on page one, "Surname / TITLE / page" in the header.
    /// Leaves out the copyright page and the contents, which only a finished book has.
    #[default]
    Manuscript,
    /// Looks like a book: serif, single spacing, title page and contents.
    Reading,
}

const HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const W: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";
const RELATION: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml";

pub fn docx(book: &Book, volume: NodeId, style: DocxStyle) -> Result<Vec<u8>, IoError> {
    let mut edition = Edition::of(book, volume);
    if style == DocxStyle::Manuscript {
        use SectionKind::*;
        edition.sections.retain(|s| !matches!(s.kind, Title | Copyright | Contents));
    }
    let has = |kind| edition.sections.iter().any(|s| s.kind == kind);
    let layout = Layout {
        style,
        language: book.language,
        has_parts: has(SectionKind::Part),
        title_page: style == DocxStyle::Manuscript || has(SectionKind::Title),
    };
    let mut body = Body::new(book, &layout);
    if style == DocxStyle::Manuscript {
        front_page(&edition, &layout, &mut body);
    }
    body.sections(&edition);

    let (edge, edge_style, tag, before_number) = match style {
        DocxStyle::Manuscript => ("header", "Header", "w:hdr", running_head(&edition)),
        DocxStyle::Reading => ("footer", "Footer", "w:ftr", String::new()),
    };
    let edge_xml = format!(
        "{HEAD}<{tag} {W}><w:p><w:pPr><w:pStyle w:val=\"{edge_style}\"/></w:pPr>{}\
         <w:fldSimple w:instr=\" PAGE \"><w:r><w:t>2</w:t></w:r></w:fldSimple></w:p></{tag}>",
        text_runs(book.language, "", &before_number),
    );
    let last_page = body.page();
    let document = format!(
        "{HEAD}<w:document {W} xmlns:r=\"{RELATION}\" \
         xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" \
         xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
         xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><w:body>{}{}</w:body></w:document>",
        body.xml, last_page,
    );

    let mut types = String::from(
        "<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
         <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
         <Default Extension=\"png\" ContentType=\"image/png\"/>\
         <Default Extension=\"jpg\" ContentType=\"image/jpeg\"/>\
         <Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/>",
    );
    let mut relations = String::new();
    let mut parts: Parts = vec![];
    let mut add = |id: &str, name: &str, kind: &str, relation: &str, xml: String| {
        _ = write!(types, "<Override PartName=\"/word/{name}.xml\" ContentType=\"{TYPE}.{kind}+xml\"/>");
        if !relation.is_empty() {
            _ = write!(relations, "<Relationship Id=\"{id}\" Type=\"{relation}\" Target=\"{name}.xml\"/>");
        }
        parts.push((format!("word/{name}.xml"), xml.into_bytes().into()));
    };
    let office = |kind: &str| format!("{RELATION}/{kind}");
    add("", "document", "document.main", "", document);
    add("rIdStyles", "styles", "styles", &office("styles"), layout.styles());
    add("rIdSettings", "settings", "settings", &office("settings"), layout.settings(!body.notes.is_empty()));
    add("rIdNumbering", "numbering", "numbering", &office("numbering"), layout.numbering(body.lists));
    add("rIdEdge", edge, edge, &office(edge), edge_xml);
    if !body.notes.is_empty() {
        add("rIdFootnotes", "footnotes", "footnotes", &office("footnotes"), footnotes(&body.notes));
    }
    if !body.comments.is_empty() {
        let (comments, extended) = comments(book, &edition, &body.comments);
        add("rIdComments", "comments", "comments", &office("comments"), comments);
        let relation = "http://schemas.microsoft.com/office/2011/relationships/commentsExtended";
        add("rIdCommentsExtended", "commentsExtended", "commentsExtended", relation, extended);
    }
    for (id, image) in &body.images {
        let file = format!("media/image{}.{}", id.0, if image.jpeg { "jpg" } else { "png" });
        _ = write!(
            relations,
            "<Relationship Id=\"rIdImage{}\" Type=\"{RELATION}/image\" Target=\"{file}\"/>",
            id.0
        );
        parts.push((format!("word/{file}"), image.bytes.into()));
    }

    let relationships = |inner: &str| {
        let ns = "http://schemas.openxmlformats.org/package/2006/relationships";
        format!("{HEAD}<Relationships xmlns=\"{ns}\">{inner}</Relationships>").into_bytes()
    };
    let root = format!(
        "<Relationship Id=\"rId1\" Type=\"{RELATION}/officeDocument\" Target=\"word/document.xml\"/>\
         <Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties\" \
         Target=\"docProps/core.xml\"/>"
    );
    let types = format!(
        "{HEAD}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">{types}</Types>"
    );
    let mut all: Parts = vec![
        ("[Content_Types].xml".into(), types.into_bytes().into()),
        ("_rels/.rels".into(), relationships(&root).into()),
        ("docProps/core.xml".into(), properties(&edition, &layout).into_bytes().into()),
        ("word/_rels/document.xml.rels".into(), relationships(&relations).into()),
    ];
    all.append(&mut parts);
    pack(&all)
}

fn properties(edition: &Edition, layout: &Layout) -> String {
    format!(
        "{HEAD}<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" \
         xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>{}</dc:title><dc:creator>{}</dc:creator>\
         <dc:language>{}</dc:language></cp:coreProperties>",
        escape(title_of(edition)),
        escape(edition.info.author.trim()),
        layout.code(),
    )
}

/// The words of the first page of a manuscript.
pub fn front(edition: &Edition) -> FrontPage {
    let own = words(edition.language);
    let author = edition.info.author.trim();
    let contact = match edition.info.contact.trim() {
        "" => author,
        contact => contact,
    };
    let chapters = edition.sections.iter().filter(|s| s.kind == SectionKind::Chapter);
    let count = |p: &Para| if own.in_characters { characters(p) } else { p.word_count() };
    let length = match rounded(chapters.flat_map(|s| &s.paras).map(|p| count(p)).sum()) {
        0 => String::new(),
        n => own.length.replace("{n}", &thousands(n, own.thousands)),
    };
    FrontPage {
        contact: contact.into(),
        length,
        title: title_of(edition).into(),
        author: if author.is_empty() { String::new() } else { own.by.replace("{name}", author) },
    }
}

/// The page for a book in this language, and what stands between its scenes.
pub fn page_of(language: Language, style: DocxStyle) -> (Leaf, &'static str) {
    let layout = Layout { style, language, has_parts: false, title_page: false };
    (layout.leaf(), layout.scene_break())
}

/// Contact details and word count at the top, title and author in the middle.
fn front_page(edition: &Edition, layout: &Layout, body: &mut Body) {
    let FrontPage { contact, length: words, title, author } = front(edition);
    let mut lines = 0;
    for (i, line) in contact.lines().chain(contact.is_empty().then_some("")).enumerate() {
        let count = if i == 0 && !words.is_empty() { format!("\t{words}") } else { String::new() };
        body.line("Contact", None, &format!("{}{count}", line.trim()));
        lines += 1;
    }
    // One line of contact details is about 276 twips high.
    let before = (layout.text_height() / 2).saturating_sub(700 + lines * 276).max(480);
    body.line("Title", Some(before), &title);
    let subtitle = edition.info.subtitle.trim();
    if !subtitle.is_empty() {
        body.line("Subtitle", None, subtitle);
    }
    if !author.is_empty() {
        body.line("Author", None, &author);
    }
    body.new_page();
}

/// With spaces, footnotes and tables, as programs count them.
fn characters(p: &Para) -> usize {
    p.readable().iter().map(|line| line.chars().count()).sum()
}

/// Editors want a round number: to the next thousand for novels, finer for short texts.
fn rounded(words: usize) -> usize {
    let step = match words {
        0..1_000 => 10,
        1_000..10_000 => 100,
        _ => 1_000,
    };
    (words + step / 2) / step * step
}

fn thousands(n: usize, mark: &str) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(mark);
        }
        out.push(c);
    }
    out
}

/// "Yılmaz / GECE TRENİ / ", before the page number.
pub fn running_head(edition: &Edition) -> String {
    let title = title_of(edition);
    let title = title.split_once([':', '：']).map_or(title, |(main, _)| main).trim();
    let mut short = String::new();
    for word in title.split_whitespace() {
        if !short.is_empty() {
            if short.chars().count() + word.chars().count() > 24 {
                break;
            }
            short.push(' ');
        }
        short.push_str(word);
    }
    let author = edition.info.author.trim();
    let surname = match family_first(edition.language) {
        true => author,
        false => author.split_whitespace().next_back().unwrap_or_default(),
    };
    [surname, &lang::upper(edition.language, &short)]
        .iter()
        .filter(|s| !s.is_empty())
        .map(|s| format!("{s} / "))
        .collect()
}

/// The footnotes. The first two are the lines above them, which Word asks for.
fn footnotes(notes: &[String]) -> String {
    let mut o = format!("{HEAD}<w:footnotes {W}>");
    for (id, kind) in [(-1, "separator"), (0, "continuationSeparator")] {
        _ = write!(
            o,
            "<w:footnote w:type=\"{kind}\" w:id=\"{id}\"><w:p><w:pPr><w:pStyle w:val=\"FootnoteText\"/></w:pPr>\
             <w:r><w:{kind}/></w:r></w:p></w:footnote>"
        );
    }
    for (i, note) in notes.iter().enumerate() {
        _ = write!(o, "<w:footnote w:id=\"{}\">{note}</w:footnote>", i + 1);
    }
    o.push_str("</w:footnotes>");
    o
}

/// What a comment says, with the words of a footnote it is on and the change an editor made.
fn said(edition: &Edition, c: &Comment, quote: &str) -> String {
    let own = words(edition.language);
    let marks = edition.language.quotes();
    let quote =
        if quote.is_empty() { String::new() } else { format!("{}{quote}{}", marks.open, marks.close) };
    let change = match c.from.as_ref().and_then(|from| from.change.as_ref()) {
        None => String::new(),
        Some(Edit::Inserted) => own.inserted.into(),
        Some(Edit::Deleted(text) | Edit::DeletedBefore(text) | Edit::Replaced(text)) => {
            own.deleted.replace("{text}", text)
        }
    };
    let lines = [&quote, &change, &c.text];
    lines.into_iter().filter(|l| !l.trim().is_empty()).map(|l| &**l).collect::<Vec<_>>().join("\n")
}

/// The comments, and the part in which Word keeps whether they are resolved.
fn comments(book: &Book, edition: &Edition, remarks: &[Remarked]) -> (String, String) {
    let missing = words(edition.language).author;
    let writer = Some(edition.info.author.trim()).filter(|a| !a.is_empty()).unwrap_or(missing);
    let mut list = String::new();
    let mut states = String::new();
    let all = remarks.iter().enumerate();
    for (i, c, quote) in all.filter_map(|(i, r)| Some((i, book.comments.get(&r.id)?, &r.quote))) {
        let editor = c.from.as_ref().map(|from| from.author.trim()).filter(|a| !a.is_empty());
        let author = editor.unwrap_or(writer);
        let initials: String = author.split_whitespace().filter_map(|w| w.chars().next()).collect();
        let date = if is_date(&c.created) { format!(" w:date=\"{}:00\"", c.created) } else { String::new() };
        _ = write!(
            list,
            "<w:comment w:id=\"{i}\" w:author=\"{}\"{date} w:initials=\"{}\"><w:p w14:paraId=\"{:08X}\"><w:pPr>\
             <w:pStyle w:val=\"CommentText\"/></w:pPr><w:r><w:rPr><w:rStyle w:val=\"CommentReference\"/></w:rPr>\
             <w:annotationRef/></w:r>{}</w:p></w:comment>",
            escape(author),
            escape(&initials),
            i + 1,
            text_runs(edition.language, "", &said(edition, c, quote)),
        );
        let done = u8::from(c.resolved);
        _ = write!(states, "<w15:commentEx w15:paraId=\"{:08X}\" w15:done=\"{done}\"/>", i + 1);
    }
    let mc = "xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\"";
    (
        format!(
            "{HEAD}<w:comments {W} {mc} xmlns:w14=\"http://schemas.microsoft.com/office/word/2010/wordml\" \
             mc:Ignorable=\"w14\">{list}</w:comments>"
        ),
        format!(
            "{HEAD}<w15:commentsEx {mc} xmlns:w15=\"http://schemas.microsoft.com/office/word/2012/wordml\" \
             mc:Ignorable=\"w15\">{states}</w15:commentsEx>"
        ),
    )
}

/// `2027-01-31T18:20`; Word refuses the whole file for a wrong date.
fn is_date(s: &str) -> bool {
    let number = |range: std::ops::Range<usize>, from: u32, to: u32| {
        s.get(range)
            .filter(|n| n.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|n| n.parse().ok())
            .is_some_and(|n: u32| (from..=to).contains(&n))
    };
    let days = match s.get(5..7) {
        Some("02") => 28,
        Some("04" | "06" | "09" | "11") => 30,
        _ => 31,
    };
    s.len() == 16
        && [(4, '-'), (7, '-'), (10, 'T'), (13, ':')]
            .iter()
            .all(|(i, c)| s.get(*i..).is_some_and(|r| r.starts_with(*c)))
        && number(0..4, 1, 9999)
        && number(5..7, 1, 12)
        && (number(8..10, 1, days) || s.get(5..10) == Some("02-29"))
        && number(11..13, 0, 23)
        && number(14..16, 0, 59)
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::Language;

    #[test]
    fn word_counts_for_editors() {
        assert_eq!([0, 4, 87, 1_449, 84_600].map(rounded), [0, 0, 90, 1_400, 85_000]);
        assert_eq!(thousands(85_000, "."), "85.000");
        assert_eq!(thousands(1_234_567, ","), "1,234,567");
        assert_eq!(thousands(90, ","), "90");
    }

    #[test]
    fn header_with_a_short_title() {
        let mut b =
            Book::new("The Long Way Home from the Sea: A Novel", "Ada  Lovelace", Language::EnglishUs);
        let head = |b: &Book| running_head(&Edition::of(b, b.first()));
        assert_eq!(head(&b), "Lovelace / THE LONG WAY HOME FROM / ");
        b.volume_mut(b.first()).info = Default::default();
        assert_eq!(head(&b), "UNTITLED / ");
    }

    #[test]
    fn dates_that_word_accepts() {
        assert!(is_date("2027-01-31T18:20") && is_date("2028-02-29T00:00"));
        for bad in
            ["", "2027-01-31", "2027-13-01T10:00", "2027-02-30T10:00", "2027-01-31 18:20", "2027-01-31T1ğ20"]
        {
            assert!(!is_date(bad), "{bad}");
        }
    }
}
