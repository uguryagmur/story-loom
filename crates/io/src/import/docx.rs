//! Word documents. One pass over the XML collects paragraphs; `split` divides them.

mod changes;
mod dropped;
mod paragraph;
mod screenplay;
mod tables;
use super::archive::{Archive, Budget};
use super::notice::{Office, Problem};
use super::parts::{self, Relation, Xml, characters, properties, relations};
use super::remarks::{On, Remarks};
use super::split::{self, Line};
use super::styles::{Lists, Props, Purpose, Styles, attr};
use super::{Image, Manuscript, pieces};
use changes::{Change, Changes, Who};
use dropped::Dropped;
use loom_core::{Align, AssetId, CommentId, Edit, Para, ParaKind, Text};
use paragraph::Open;
use quick_xml::events::{BytesStart, Event};
use std::{collections::HashMap, sync::Arc};
use tables::{Cell, Grid, Row};

const MAX_PARAS: usize = 1_000_000;

/// Reads a Word document. Chapters come from headings, page breaks and lines such as
/// "Chapter 3" or "Bölüm 3"; scenes from "***", "#" and empty-line breaks.
pub fn read_docx(bytes: &[u8]) -> Result<Manuscript, Problem> {
    let mut zip = Archive::open(bytes, Office::Word)?;
    let start = relations(&mut zip, "")?;
    let main = start.iter().find(|r| r.kind == "officeDocument");
    let main = main.map_or("word/document.xml", |r| &r.target).to_owned();
    let Some(document) = parts::text(&mut zip, &main)? else {
        return Err(Problem::OtherKind(Office::Word));
    };
    let links = relations(&mut zip, &main)?;
    let part = |zip: &mut Archive, kind: &str| match links.iter().find(|r| r.kind == kind) {
        Some(r) => Ok(parts::text(zip, &r.target)?.map(|x| (r.target.clone(), x))),
        None => Ok::<_, Problem>(None),
    };

    let mut doc = Document::default();
    if let Some((_, x)) = part(&mut zip, "styles")? {
        doc.styles = Styles::parse(&x)?;
    }
    if let Some((_, x)) = part(&mut zip, "numbering")? {
        doc.lists = Lists::parse(&x)?;
    }
    for kind in ["comments", "footnotes", "endnotes"] {
        if let Some((name, x)) = part(&mut zip, kind)? {
            let links = relations(&mut zip, &name)?;
            doc.read(&x, &links, &mut zip)?;
        }
        if kind == "comments"
            && let Some((_, x)) = part(&mut zip, "commentsExtended")?
        {
            doc.join_answers(&x)?;
        }
    }
    for link in links.iter().filter(|r| r.kind == "header" || r.kind == "footer") {
        if let Some(x) = parts::text(&mut zip, &link.target)?
            && let Some(words) = parts::words(&x)?
            && !doc.dropped.headers.contains(&words)
        {
            doc.dropped.headers.push(words);
        }
    }
    let lines = doc.read(&document, &links, &mut zip)?;
    if !doc.has_body {
        return Err(Problem::OtherKind(Office::Word));
    }
    let mut out = doc.finish(lines)?;

    if let Some(core) = start.iter().find(|r| r.kind == "core-properties")
        && let Some(x) = parts::text(&mut zip, &core.target)?
    {
        let (title, author) = properties(&x)?;
        if out.title.is_empty() {
            out.title = title;
        }
        out.author = author;
    }
    Ok(out)
}

/// Inside which kind of properties the reader is.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Within {
    #[default]
    Content,
    Para,
    ParaMark,
    Run,
    Section,
    Row,
    Cell,
}

/// A footnote or endnote.
struct Note {
    text: Arc<Text>,
    pictures: Vec<Line>,
    /// Changes that left no words in it.
    changes: Vec<usize>,
}

#[derive(Default)]
struct Document {
    styles: Styles,
    lists: Lists,

    /// Finished lines of the text, the table cells and text boxes around the current place.
    sinks: Vec<Vec<Line>>,
    /// The tables around the current place.
    grids: Vec<Grid>,
    /// How many lines there were when the caption of a picture or table was added at their end.
    caption: Option<(usize, usize)>,
    para: Option<Open>,
    /// Paragraphs around the current text box.
    outer: Vec<Option<Open>>,
    /// Start of a paragraph whose end was deleted.
    joined: Option<Open>,
    within: Within,
    run: Props,
    run_style: Props,
    /// For every open field whether its code is being read, not its result.
    fields: Vec<bool>,
    /// For every `AlternateContent` whether one of its versions had something for the book.
    choices: Vec<bool>,
    new_page: bool,
    has_body: bool,
    paras: usize,
    budget: Budget,

    remarks: Remarks,
    comment_ids: HashMap<String, usize>,
    /// Comments by the number of their last paragraph, which their answers name.
    comment_paras: HashMap<String, usize>,
    last_para: Option<String>,
    open_comments: Vec<usize>,
    changes: Changes,
    /// The pile for the comments that are open, and the change it is for, until one of them ends.
    around: Option<(Option<usize>, CommentId)>,
    /// Remarks that wait for the next words, because there are none beside them.
    waiting: Vec<usize>,
    notes: HashMap<(bool, String), Note>,
    images: Vec<Image>,
    image_ids: HashMap<String, Option<usize>>,
    left: usize,
    justified: usize,
    /// The author wrote the sign of the last footnote herself; it follows in the same run.
    own_sign: bool,
    dropped: Dropped,
}

impl Document {
    fn read(&mut self, xml: &str, links: &[Relation], zip: &mut Archive) -> Result<Vec<Line>, Problem> {
        self.image_ids.clear();
        self.sinks = vec![vec![]];
        let mut xml = Xml::new(xml);
        let mut text: Option<String> = None;
        // Separator lines above footnotes have a type, and no number here.
        let mut id = String::new();
        let mut who = Who::default();
        while let Some(event) = xml.event()? {
            match &event {
                Event::Start(e) => {
                    let name = e.local_name();
                    let name = name.as_ref();
                    if self.skips(name) {
                        xml.skip(e)?;
                        continue;
                    }
                    match name {
                        "t" | "delText" => text = Some(String::new()),
                        "footnote" | "endnote" | "comment" => {
                            let line = attr(e, "type").is_some_and(|t| t != "normal");
                            id = attr(e, "id").filter(|_| !line).unwrap_or_default();
                            who = Who::read(e);
                            self.last_para = (name == "comment").then(String::new);
                            self.sinks.push(vec![]);
                        }
                        "blip" => self.image(attr(e, "embed"), links, zip)?,
                        "imagedata" => self.image(attr(e, "id"), links, zip)?,
                        _ => self.start(name, e)?,
                    }
                }
                Event::End(e) => {
                    let name = e.local_name();
                    match name.as_ref() {
                        name @ ("t" | "delText") => {
                            if let Some(t) = text.take()
                                && (name == "t" || self.changes.deleting())
                            {
                                self.push(&t)?;
                            }
                        }
                        "comment" => {
                            let lines = self.close_sink()?;
                            let said: Vec<&str> = lines.iter().map(|l| l.para.text.trim()).collect();
                            let comment = std::mem::take(&mut who).comment(said.join("\n").trim().into());
                            let remark = self.remarks.add(comment);
                            self.comment_ids.insert(std::mem::take(&mut id), remark);
                            let para = self.last_para.take().filter(|p| !p.is_empty());
                            self.comment_paras.extend(para.map(|p| (p, remark)));
                        }
                        name @ ("footnote" | "endnote") => {
                            let lines = self.close_sink()?;
                            self.waiting_elsewhere();
                            let changes = std::mem::take(&mut self.waiting);
                            if !id.is_empty() {
                                self.notes.insert(
                                    (name == "endnote", std::mem::take(&mut id)),
                                    Note { changes, ..note(lines) },
                                );
                            }
                        }
                        name => self.end(name)?,
                    }
                }
                other => {
                    if let Some(t) = &mut text {
                        t.push_str(&characters(other).unwrap_or_default());
                    }
                }
            }
        }
        self.close_sink()
    }

    /// Puts the answers to a comment below it, and marks those that are resolved.
    fn join_answers(&mut self, xml: &str) -> Result<(), Problem> {
        let mut xml = Xml::new(xml);
        let mut question: HashMap<usize, usize> = HashMap::new();
        while let Some(event) = xml.event()? {
            let Event::Start(e) = event else { continue };
            let find = |name| self.comment_paras.get(&attr(&e, name)?).copied();
            let Some(comment) = find("paraId") else { continue };
            let done = attr(&e, "done").is_some_and(|d| d == "1" || d == "true");
            self.remarks.all[comment].resolved = done;
            if let Some(to) = find("paraIdParent") {
                // Questions stand before their answers, so this ends.
                let first = question.get(&to).copied().unwrap_or(to);
                if first < comment {
                    question.insert(comment, first);
                }
            }
        }
        let mut answers: Vec<(usize, usize)> = question.iter().map(|(a, q)| (*a, *q)).collect();
        answers.sort_unstable();
        for (answer, first) in answers {
            let c = std::mem::take(&mut self.remarks.all[answer]);
            let author = c.from.map_or(String::new(), |f| f.author);
            let name = if author.is_empty() { author } else { format!("{author}: ") };
            let all = &mut self.remarks.all[first].text;
            all.push_str(&format!("{}{name}{}", if all.is_empty() { "" } else { "\n" }, c.text));
        }
        for c in self.comment_ids.values_mut() {
            *c = question.get(c).copied().unwrap_or(*c);
        }
        Ok(())
    }

    /// Whether an element with everything in it is left out.
    fn skips(&mut self, name: &str) -> bool {
        match name {
            "Choice" | "Fallback" => self.choices.last() == Some(&true),
            "sdtPr" | "tblPr" | "tblPrEx" => true,
            // The formatting before a tracked change.
            _ if name.ends_with("Change") => {
                self.dropped.formats += 1;
                true
            }
            _ => false,
        }
    }

    fn start(&mut self, name: &str, e: &BytesStart) -> Result<(), Problem> {
        match (self.within, name) {
            // Word uses it for the font of an emoji, too.
            (_, "AlternateContent") => self.choices.push(false),
            (Within::Para, "rPr") => self.within = Within::ParaMark,
            (Within::ParaMark, "del" | "moveFrom" | "ins" | "moveTo") => {
                if let Some(p) = &mut self.para {
                    let adds = matches!(name, "ins" | "moveTo");
                    p.joins_next |= !adds;
                    // A new paragraph that was deleted again was never there.
                    if !adds || p.end.is_none() {
                        p.end = Some(Change { adds, who: Who::read(e) });
                    }
                }
            }
            (Within::Row, _) => {
                if let Some(row) = self.grids.last_mut().and_then(|g| g.rows.last_mut()) {
                    match name {
                        "tblHeader" => row.names = !matches!(attr(e, "val").as_deref(), Some("0" | "false")),
                        "gridBefore" => row.before = count(e),
                        "del" => row.deleted = true,
                        _ => {}
                    }
                }
            }
            (Within::Cell, "gridSpan") => {
                if let Some(cell) = self.cell() {
                    cell.span = count(e);
                }
            }
            (Within::Para, "sectPr") => {
                self.within = Within::Section;
                if let Some(p) = &mut self.para {
                    p.ends_section = true;
                }
            }
            (Within::Section, "type") => {
                if let Some(p) = &mut self.para
                    && attr(e, "val").as_deref() == Some("continuous")
                {
                    p.ends_section = false;
                }
            }
            (Within::Para, "pStyle") => {
                let style = self.styles.get(attr(e, "val").as_deref());
                if let Some(p) = &mut self.para {
                    p.style = style;
                }
            }
            (Within::Para, _) => {
                if let Some(p) = &mut self.para {
                    p.props.read(name, e);
                }
            }
            (Within::Run, "rStyle") => {
                let style = self.styles.get(attr(e, "val").as_deref());
                if style.purpose != Purpose::Hyperlink {
                    self.run_style = style.props;
                }
            }
            (Within::Run, "vanish") => self.dropped.hidden = true,
            (Within::Run, _) => self.run.read(name, e),
            (Within::ParaMark | Within::Section | Within::Cell, _) => {}
            (Within::Content, _) => self.content(name, e)?,
        }
        Ok(())
    }

    fn content(&mut self, name: &str, e: &BytesStart) -> Result<(), Problem> {
        match name {
            "p" => {
                self.end_para()?;
                if self.last_para.is_some() {
                    self.last_para = Some(attr(e, "paraId").unwrap_or_default());
                }
                let start = self.joined.take().unwrap_or_default();
                let style = self.styles.get(None);
                self.para = Some(Open { style, props: Props::default(), joins_next: false, ..start });
            }
            "body" => self.has_body = true,
            "pPr" => self.within = Within::Para,
            "rPr" => self.within = Within::Run,
            "r" => (self.run, self.run_style) = Default::default(),
            "tab" | "ptab" => self.push("\t")?,
            "br" => match attr(e, "type").as_deref() {
                Some("page") if !self.changes.deleting() => self.page_break()?,
                Some("page") => {}
                Some("column") => {}
                _ => self.push("\u{2028}")?,
            },
            "cr" => self.push("\u{2028}")?,
            "noBreakHyphen" => self.push("\u{2011}")?,
            "sym" => {
                let code = attr(e, "char").and_then(|c| u32::from_str_radix(&c, 16).ok());
                let wingdings = attr(e, "font").is_some_and(|f| f == "Wingdings");
                // Word makes the first ones itself out of :) and -->.
                let sign = match code.map(|c| c | 0xF000) {
                    Some(0xF04A) if wingdings => '☺',
                    Some(0xF04C) if wingdings => '☹',
                    Some(0xF0E0) if wingdings => '→',
                    Some(0xF0DF) if wingdings => '←',
                    _ => {
                        self.dropped.symbols += 1;
                        code.map(|c| if c < 0x100 { c | 0xF000 } else { c })
                            .and_then(char::from_u32)
                            .filter(|c| !c.is_control())
                            .unwrap_or('\u{FFFD}')
                    }
                };
                self.push(sign.encode_utf8(&mut [0; 4]))?;
            }
            // An emoji. Without a sign that can be read, the other version of it counts.
            "symEx" => {
                let code = attr(e, "char").and_then(|c| u32::from_str_radix(&c, 16).ok());
                if let Some(sign) = code.and_then(char::from_u32).filter(|c| !c.is_control()) {
                    self.push(sign.encode_utf8(&mut [0; 4]))?;
                }
            }
            "ins" | "moveTo" => self.changes.start(true, e),
            "del" | "moveFrom" => self.changes.start(false, e),
            "fldChar" => match attr(e, "fldCharType").as_deref() {
                Some("begin") => self.fields.push(true),
                Some("separate") => {
                    if let Some(f) = self.fields.last_mut() {
                        *f = false;
                    }
                }
                _ => _ = self.fields.pop(),
            },
            "footnoteReference" | "endnoteReference" => {
                self.found();
                if let Some(id) = attr(e, "id") {
                    self.push_note(&(name == "endnoteReference", id))?;
                    self.own_sign = attr(e, "customMarkFollows").is_some_and(|v| v == "1" || v == "true");
                }
            }
            "commentRangeStart" => {
                self.open_comments.extend(self.comment(e));
                self.around = None;
            }
            "commentRangeEnd" => {
                if let Some(c) = self.comment(e) {
                    self.close_comment(c);
                }
            }
            "commentReference" => {
                if let Some(c) = self.comment(e) {
                    self.close_comment(c);
                    self.beside(c);
                }
            }
            "txbxContent" => {
                self.found();
                self.waiting_elsewhere();
                self.outer.push(self.para.take());
                self.sinks.push(vec![]);
            }
            "tbl" => {
                if self.para.is_none() {
                    self.end_joined()?;
                }
                self.waiting_elsewhere();
                self.outer.push(self.para.take());
                self.grids.push(Grid::default());
            }
            "gridCol" => {
                if let Some(g) = self.grids.last_mut() {
                    g.widths.push(attr(e, "w").and_then(|w| w.parse().ok()).unwrap_or(0));
                }
            }
            "tr" => {
                if let Some(g) = self.grids.last_mut() {
                    g.rows.push(Row::default());
                }
            }
            "tc" => {
                self.waiting_elsewhere();
                if let Some(row) = self.grids.last_mut().and_then(|g| g.rows.last_mut()) {
                    row.cells.push(Cell::default());
                }
                self.sinks.push(vec![]);
            }
            "trPr" => self.within = Within::Row,
            "tcPr" => self.within = Within::Cell,
            "altChunk" => self.dropped.documents += 1,
            "chart" | "relIds" => {
                self.found();
                self.dropped.images += 1;
            }
            _ => {}
        }
        Ok(())
    }

    fn end(&mut self, name: &str) -> Result<(), Problem> {
        match name {
            "ins" | "del" | "moveFrom" | "moveTo" if self.within == Within::Content => self.changes.end(),
            "r" => self.own_sign = false,
            "pPr" | "sectPr" | "rPr" | "trPr" | "tcPr" => {
                self.within = match self.within {
                    Within::ParaMark | Within::Section => Within::Para,
                    _ => Within::Content,
                }
            }
            "p" => self.end_para()?,
            "AlternateContent" => {
                if self.choices.pop() == Some(true) {
                    self.found();
                }
            }
            "txbxContent" => {
                let lines = self.close_sink()?;
                self.para = self.outer.pop().flatten();
                match &mut self.para {
                    Some(p) => p.after.extend(lines),
                    None => self.emit(lines)?,
                }
            }
            "tc" => {
                self.waiting_elsewhere();
                let lines = self.close_sink()?;
                match self.cell() {
                    Some(cell) => cell.lines = lines,
                    None => self.emit(lines)?,
                }
            }
            "tbl" => {
                self.para = self.outer.pop().flatten();
                if let Some(grid) = self.grids.pop() {
                    self.table(grid)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn emit(&mut self, lines: impl IntoIterator<Item = Line>) -> Result<(), Problem> {
        if let Some(sink) = self.sinks.last_mut() {
            let before = sink.len();
            sink.extend(lines);
            self.paras += sink.len() - before;
        }
        if self.paras > MAX_PARAS { Err(Problem::TooBig) } else { Ok(()) }
    }

    /// Ends the text, cell, text box or note around the current place.
    fn close_sink(&mut self) -> Result<Vec<Line>, Problem> {
        self.end_para()?;
        self.end_joined()?;
        Ok(self.sinks.pop().unwrap_or_default())
    }

    fn cell(&mut self) -> Option<&mut Cell> {
        self.grids.last_mut()?.rows.last_mut()?.cells.last_mut()
    }

    fn table(&mut self, grid: Grid) -> Result<(), Problem> {
        // The text of a table in a table is copied once for every table around it.
        let cells = grid.rows.iter().flat_map(|r| &r.cells);
        self.budget.take(cells.map(|c| size(&c.lines)).sum())?;
        self.budget.take(grid.size().saturating_mul(size_of::<Text>() + size_of::<Para>()))?;
        let mut made = grid.lines();
        let depth = self.sinks.len();
        self.dropped.tables += usize::from(made.text);
        self.dropped.notes += made.notes;
        if let Some(first) = made.lines.first_mut()
            && first.para.table.is_some()
            && let Some(sink) = self.sinks.last_mut()
            && self.caption.take() == Some((depth, sink.len()))
            && let Some(caption) = sink.pop()
        {
            // Above a table, and not below a picture.
            first.para.push_from(&caption.para, 0..caption.para.text.len());
            first.new_page |= caption.new_page;
        }
        self.emit(made.lines)
    }

    /// Notes that the version of an `AlternateContent` around the current place says something.
    fn found(&mut self) {
        if let Some(c) = self.choices.last_mut() {
            *c = true;
        }
    }

    fn comment(&self, e: &BytesStart) -> Option<usize> {
        self.comment_ids.get(&attr(e, "id")?).copied()
    }

    fn close_comment(&mut self, c: usize) {
        self.open_comments.retain(|o| *o != c);
        self.around = None;
    }

    fn image(&mut self, id: Option<String>, links: &[Relation], zip: &mut Archive) -> Result<(), Problem> {
        self.found();
        let id = id.unwrap_or_default();
        let known = match self.image_ids.get(&id) {
            Some(n) => *n,
            None => {
                let link = links.iter().find(|r| r.id == id);
                let bytes = link.map_or(Ok(None), |r| zip.read(&r.target))?.unwrap_or_default();
                let mime = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
                    Some("image/png")
                } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
                    Some("image/jpeg")
                } else {
                    None
                };
                let n = mime.zip(link).map(|(mime, link)| {
                    let name = link.target.rsplit('/').next().unwrap_or_default().into();
                    self.images.push(Image { name, mime: mime.into(), bytes: bytes.into() });
                    self.images.len() - 1
                });
                self.image_ids.insert(id, n);
                n
            }
        };
        match known {
            _ if self.changes.deleting() => {}
            Some(n) if self.para.is_some() => {
                let para = Para::of(ParaKind::Image(AssetId(n as u64)), "");
                self.push_picture(Line { para, ..Line::default() });
            }
            _ => self.dropped.images += 1,
        }
        Ok(())
    }

    /// What waits for the next words finds them in another cell, footnote or box, where words that
    /// were deleted here cannot be put back.
    fn waiting_elsewhere(&mut self) {
        // Those before one that is known have been here before.
        _ = self.waiting.iter().rev().all(|r| self.remarks.lose_place(*r));
    }

    fn finish(mut self, mut lines: Vec<Line>) -> Result<Manuscript, Problem> {
        // Left is only worth keeping where the rest is justified.
        if self.left >= self.justified {
            for l in lines.iter_mut().filter(|l| l.para.align == Align::Left) {
                l.para.align = Align::Auto;
            }
        }
        screenplay::only_screenplays(&mut lines);
        self.changes.finish(&mut self.remarks);
        // Remarks at the end, with no words behind them.
        if let Some(last) = lines.iter_mut().rfind(|l| !l.para.text.trim().is_empty()) {
            let word = pieces::last_word(&last.para.text);
            for remark in &self.waiting {
                if let Some(Edit::Deleted(words)) = self.remarks.change(*remark) {
                    let kept = words.strip_suffix('\n').unwrap_or(words);
                    *words = format!("\n{kept}");
                }
            }
            let waiting = self.waiting.iter().map(|r| (word.clone(), On { remark: *r, beside: true }));
            self.remarks.put(&mut last.para, waiting.collect())?;
        }
        let mut out = split::split(lines, &mut self.remarks);
        out.images = self.images;
        self.dropped.changes = self.changes.count() > 0;
        self.dropped.describe(&mut out.notes);
        self.remarks.settle_in(&mut out);
        Ok(out)
    }
}

/// The number in a property such as the columns a cell goes over.
fn count(e: &BytesStart) -> usize {
    attr(e, "val").and_then(|v| v.parse().ok()).unwrap_or(0)
}

/// The words of a footnote. Its pictures go below the paragraph it belongs to.
fn note(lines: Vec<Line>) -> Note {
    let (pictures, words): (Vec<Line>, Vec<Line>) =
        lines.into_iter().partition(|l| matches!(l.para.kind, ParaKind::Image(_)));
    let words = words.into_iter().filter(|l| !l.para.text.trim().is_empty() || l.para.table.is_some());
    let words: Vec<Para> = words.map(|l| pieces::without_notes(pieces::trimmed(l.para))).collect();
    Note { text: Arc::new(Text::from(words).simple()), pictures, changes: vec![] }
}

/// How many bytes a copy of these lines takes.
fn size(lines: &[Line]) -> usize {
    lines.iter().map(|l| size_of::<Line>() + pieces::bytes(&l.para)).sum()
}
