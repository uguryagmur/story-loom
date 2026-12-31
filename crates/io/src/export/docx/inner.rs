//! Texts inside the text: footnotes and tables.

use super::super::printed;
use super::{
    DocxStyle,
    body::{Body, Extra, Remarked, end_comment, start_comment},
    run::text_runs,
};
use loom_core::{Book, ParaKind, Table, Text};
use std::fmt::Write;

/// The comments in a text, each with the words it is on.
fn remarks(book: &Book, text: &Text) -> Vec<Remarked> {
    let mut out: Vec<Remarked> = vec![];
    for p in text.paras() {
        for mark in &p.marks {
            let Some(id) = mark.format.comment.filter(|id| book.comments.contains_key(id)) else { continue };
            let words = &p.text[mark.start..mark.end];
            match out.iter_mut().find(|r| r.id == id) {
                Some(known) => known.quote.push_str(words),
                None => out.push(Remarked { id, quote: words.into() }),
            }
        }
    }
    out
}

impl Body<'_> {
    /// Keeps a footnote and gives the mark that stands for it. LibreOffice does not open a file with
    /// comments in footnotes, so they are on the mark and quote their words.
    pub fn note(&mut self, note: &Text) -> String {
        let manuscript = self.layout.style == DocxStyle::Manuscript;
        let remarks = if manuscript { remarks(self.book, note) } else { vec![] };
        let mut note = note.clone();
        note.format(note.start()..note.end(), |f| f.comment = None);
        let language = self.layout.language;
        let order = if language.rtl() { "<w:rtl/>" } else { "" };
        let look = format!("<w:rPr><w:rStyle w:val=\"FootnoteReference\"/>{order}</w:rPr>");
        let mark = format!("<w:r>{look}<w:footnoteRef/></w:r>{}", text_runs(language, "", " "));
        let xml = self.inner(&note, "FootnoteText", &mark, false);
        self.notes.push(xml);
        let mut o = String::new();
        let numbers = self.comments.len()..self.comments.len() + remarks.len();
        numbers.clone().for_each(|n| start_comment(n, &mut o));
        _ = write!(o, "<w:r>{look}<w:footnoteReference w:id=\"{}\"/></w:r>", self.notes.len());
        numbers.for_each(|n| end_comment(n, &mut o));
        self.comments.extend(remarks);
        o
    }

    /// The paragraphs of a footnote or a cell. `mark` stands before the first one.
    fn inner(&mut self, text: &Text, style: &str, mark: &str, keep_next: bool) -> String {
        self.aside(|body| {
            let mut o = String::new();
            let mut previous = None;
            for (i, p) in text.paras().iter().enumerate() {
                let list = match p.kind {
                    ParaKind::Bullet => Some(1),
                    ParaKind::Numbered => Some(body.numbered(previous)),
                    _ => None,
                };
                let settings =
                    body.settings(style, &Extra { list, align: p.align, keep_next, ..Extra::default() });
                let content = body.runs(&printed(body.layout.language, p), &text.paras()[i + 1..]);
                let mark = if i == 0 { mark } else { "" };
                _ = write!(o, "<w:p><w:pPr>{settings}</w:pPr>{mark}{content}</w:p>");
                previous = Some(p.kind);
            }
            o
        })
    }

    /// `captioned`: the last row stays on the page of the caption.
    pub fn table_xml(&mut self, table: &Table, captioned: bool) -> String {
        let all = self.layout.text_width() as f32;
        let widths: Vec<u32> = table.shares().iter().map(|share| (share * all) as u32).collect();
        let mirrored = if self.layout.language.rtl() { "<w:bidiVisual/>" } else { "" };
        let line =
            |side: &str| format!("<w:{side} w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"808080\"/>");
        let mut o = format!(
            "<w:tbl><w:tblPr>{mirrored}<w:tblW w:w=\"{}\" w:type=\"dxa\"/><w:tblBorders>{}{}{}</w:tblBorders>\
             <w:tblLayout w:type=\"fixed\"/><w:tblCellMar><w:top w:w=\"60\" w:type=\"dxa\"/>\
             <w:left w:w=\"100\" w:type=\"dxa\"/><w:bottom w:w=\"60\" w:type=\"dxa\"/>\
             <w:right w:w=\"100\" w:type=\"dxa\"/></w:tblCellMar></w:tblPr><w:tblGrid>",
            widths.iter().sum::<u32>(),
            line("top"),
            line("bottom"),
            line("insideH"),
        );
        widths.iter().for_each(|w| _ = write!(o, "<w:gridCol w:w=\"{w}\"/>"));
        o.push_str("</w:tblGrid>");
        for (i, row) in table.rows.iter().enumerate() {
            let header = table.header && i == 0;
            let repeat = if header { "<w:tblHeader/>" } else { "" };
            _ = write!(o, "<w:tr><w:trPr><w:cantSplit/>{repeat}</w:trPr>");
            let style = if header { "TableHeading" } else { "TableText" };
            let keep_next = header || (captioned && i + 1 == table.rows.len());
            for (cell, width) in row.iter().zip(&widths) {
                let inner = self.inner(cell, style, "", keep_next);
                _ = write!(o, "<w:tc><w:tcPr><w:tcW w:w=\"{width}\" w:type=\"dxa\"/></w:tcPr>{inner}</w:tc>");
            }
            o.push_str("</w:tr>");
        }
        o.push_str("</w:tbl>");
        o
    }
}
