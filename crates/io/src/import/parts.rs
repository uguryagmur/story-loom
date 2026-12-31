//! The parts inside a Word or Excel file and how they refer to each other.

use super::archive::Archive;
use super::notice::{Problem, damaged};
use super::{encoding, styles::attr, words::fold};
use loom_core::{NOTE, lang};
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};

/// The XML of one part. If it ends in the middle it is damaged and not just short.
pub struct Xml<'a> {
    reader: Reader<&'a [u8]>,
    /// Elements without their end so far.
    open: usize,
}

impl<'a> Xml<'a> {
    pub fn new(xml: &'a str) -> Self {
        let mut reader = Reader::from_str(xml);
        reader.config_mut().expand_empty_elements = true;
        Self { reader, open: 0 }
    }

    /// What comes next, or nothing at the end. Empty elements have a start and an end, too.
    pub fn event(&mut self) -> Result<Option<Event<'a>>, Problem> {
        let event = self.reader.read_event().map_err(damaged)?;
        match event {
            Event::Start(_) => self.open += 1,
            Event::End(_) => self.open = self.open.saturating_sub(1),
            Event::Eof if self.open > 0 => return Err(Problem::Damaged),
            Event::Eof => return Ok(None),
            _ => {}
        }
        Ok(Some(event))
    }

    /// Leaves out the rest of an element that has just started.
    pub fn skip(&mut self, start: &BytesStart) -> Result<(), Problem> {
        self.reader.read_to_end(start.name()).map_err(damaged)?;
        self.open = self.open.saturating_sub(1);
        Ok(())
    }
}

pub fn text(zip: &mut Archive, name: &str) -> Result<Option<String>, Problem> {
    Ok(zip.read(name)?.map(|b| match encoding::utf16(&b) {
        Some(s) => s,
        None => String::from_utf8(b).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()),
    }))
}

/// A link from one part of the file to another.
pub struct Relation {
    pub id: String,
    pub kind: String,
    /// Full name inside the zip file.
    pub target: String,
}

pub fn relations(zip: &mut Archive, part: &str) -> Result<Vec<Relation>, Problem> {
    let (folder, file) = part.rsplit_once('/').unwrap_or(("", part));
    let slash = if folder.is_empty() { "" } else { "/" };
    let Some(xml) = text(zip, &format!("{folder}{slash}_rels/{file}.rels"))? else { return Ok(vec![]) };
    let mut xml = Xml::new(&xml);
    let mut out = vec![];
    while let Some(event) = xml.event()? {
        let Event::Start(e) = event else { continue };
        let (Some(id), Some(kind), Some(target)) = (attr(&e, "Id"), attr(&e, "Type"), attr(&e, "Target"))
        else {
            continue;
        };
        if attr(&e, "TargetMode").as_deref() == Some("External") {
            continue;
        }
        let mut path: Vec<&str> = if target.starts_with('/') { vec![] } else { folder.split('/').collect() };
        for step in target.split('/') {
            match step {
                ".." => _ = path.pop(),
                "." | "" => {}
                s => path.push(s),
            }
        }
        path.retain(|s| !s.is_empty());
        let kind = kind.rsplit('/').next().unwrap_or_default().to_owned();
        out.push(Relation { id, kind, target: path.join("/") });
    }
    Ok(out)
}

/// Title and author from the document properties.
pub fn properties(xml: &str) -> Result<(String, String), Problem> {
    let (mut title, mut author, mut field) = (String::new(), String::new(), String::new());
    let mut xml = Xml::new(xml);
    while let Some(event) = xml.event()? {
        if let Some(s) = characters(&event) {
            match field.as_str() {
                "title" => title.push_str(&s),
                "creator" => author.push_str(&s),
                _ => {}
            }
        }
        match event {
            Event::Start(e) => field = e.local_name().as_ref().to_owned(),
            Event::End(_) => field.clear(),
            _ => {}
        }
    }
    // Names that Office fills in by itself.
    let filler =
        ["user", "windows user", "microsoft office user", "windows kullanicisi", "kullanici", "admin"];
    if filler.contains(&fold(author.trim()).as_str()) {
        author.clear();
    }
    Ok((title.trim().into(), author.trim().into()))
}

/// The words of a header or footer, unless it only has the number of the page.
pub fn words(xml: &str) -> Result<Option<String>, Problem> {
    let (mut xml, mut in_text, mut out) = (Xml::new(xml), false, String::new());
    while let Some(event) = xml.event()? {
        if in_text && let Some(s) = characters(&event) {
            out += &s;
        }
        match event {
            Event::Start(e) => in_text = e.local_name().as_ref() == "t",
            Event::Empty(e) if matches!(e.local_name().as_ref(), "tab" | "br") => out.push(' '),
            Event::End(e) => {
                in_text = false;
                if e.local_name().as_ref() == "p" {
                    out.push(' ');
                }
            }
            _ => {}
        }
    }
    let out = super::words::squeeze(&out);
    Ok(out.contains(char::is_alphabetic).then_some(out))
}

/// The text in an event, with `&amp;` and the like resolved and without signs of footnotes.
pub fn characters(event: &Event) -> Option<String> {
    let words = |s: &str| lang::composed(s).replace(NOTE, "");
    Some(match event {
        Event::Text(t) => words(&t.xml10_content()),
        Event::CData(t) => words(&t.xml10_content()),
        Event::GeneralRef(r) => match r.resolve_char_ref() {
            Ok(Some(c)) => words(c.encode_utf8(&mut [0; 4])),
            _ => match &**r {
                "amp" => "&".into(),
                "lt" => "<".into(),
                "gt" => ">".into(),
                "quot" => "\"".into(),
                "apos" => "'".into(),
                other => format!("&{other};"),
            },
        },
        _ => return None,
    })
}
