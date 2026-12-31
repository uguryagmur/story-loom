//! Comments on cells. Excel keeps them in parts of their own, and those of a conversation twice:
//! once for older versions, with an explanation in place of the author.

use super::super::archive::{Archive, Budget};
use super::super::{
    notice::{Office, Problem},
    parts::{Xml, characters, relations, text},
    styles::attr,
};
use super::CELL;
use quick_xml::events::Event;
use std::collections::{BTreeMap, HashMap};

/// Texts by row and column, both counted from 0.
pub type Comments = BTreeMap<(u32, u32), String>;

/// The comments of every worksheet that has some, by its name.
pub fn read(bytes: &[u8], budget: &mut Budget) -> Result<HashMap<String, Comments>, Problem> {
    let mut zip = Archive::open(bytes, Office::Excel)?;
    let mut out = HashMap::new();
    let start = relations(&mut zip, "")?;
    let Some(book) = start.iter().find(|r| r.kind == "officeDocument") else { return Ok(out) };
    let links = relations(&mut zip, &book.target)?;
    let Some(xml) = text(&mut zip, &book.target)? else { return Ok(out) };
    let mut xml = Xml::new(&xml);
    while let Some(event) = xml.event()? {
        let Event::Start(e) = event else { continue };
        let (true, Some(name), Some(id)) =
            (e.local_name().as_ref() == "sheet", attr(&e, "name"), attr(&e, "id"))
        else {
            continue;
        };
        let Some(sheet) = links.iter().find(|r| r.id == id) else { continue };
        let parts = relations(&mut zip, &sheet.target)?;
        let mut comments = Comments::new();
        for kind in ["comments", "threadedComment"] {
            let mut of_kind = Comments::new();
            for part in parts.iter().filter(|r| r.kind == kind) {
                if let Some(xml) = text(&mut zip, &part.target)? {
                    parse(&xml, &mut of_kind, budget)?;
                }
            }
            comments.extend(of_kind);
        }
        if !comments.is_empty() {
            out.insert(name, comments);
        }
    }
    Ok(out)
}

/// Reads both kinds of parts. Several comments on one cell are the lines of a conversation.
fn parse(xml: &str, out: &mut Comments, budget: &mut Budget) -> Result<(), Problem> {
    let mut authors: Vec<String> = vec![];
    let mut open: Option<((u32, u32), Option<usize>, String)> = None;
    let mut inside = String::new();
    let mut xml = Xml::new(xml);
    while let Some(event) = xml.event()? {
        if let Some(s) = characters(&event) {
            match (inside.as_str(), &mut open, authors.last_mut()) {
                // `t` in the parts for older versions, `text` in the others.
                ("t" | "text", Some((.., text)), _) => text.push_str(&s),
                ("author", None, Some(author)) => author.push_str(&s),
                _ => {}
            }
        }
        match event {
            Event::Start(e) => {
                inside = e.local_name().as_ref().to_owned();
                match inside.as_str() {
                    "author" => authors.push(String::new()),
                    "comment" | "threadedComment" => {
                        let author = attr(&e, "authorId").and_then(|id| id.parse().ok());
                        open = attr(&e, "ref").and_then(|r| place(&r)).map(|at| (at, author, String::new()));
                    }
                    _ => {}
                }
            }
            Event::End(e) => {
                inside.clear();
                if !matches!(e.local_name().as_ref(), "comment" | "threadedComment") {
                    continue;
                }
                let Some((at, author, text)) = open.take() else { continue };
                let text = text.replace("_x000D_", "").replace("\r\n", "\n");
                // Excel starts a comment with the name of who wrote it.
                let author = author.and_then(|a| authors.get(a)).filter(|a| !a.is_empty());
                let own = author.and_then(|a| text.trim_start().strip_prefix(a.as_str())?.strip_prefix(':'));
                let text = own.unwrap_or(&text).trim();
                if text.is_empty() {
                    continue;
                }
                budget.take(CELL + text.len())?;
                let all = out.entry(at).or_default();
                if !all.is_empty() {
                    all.push('\n');
                }
                all.push_str(text);
            }
            _ => {}
        }
    }
    Ok(())
}

/// Row and column of "B12".
fn place(cell: &str) -> Option<(u32, u32)> {
    let digits = cell.find(|c: char| c.is_ascii_digit())?;
    let (letters, row) = cell.split_at(digits);
    if !(1..=3).contains(&letters.len()) || !letters.bytes().all(|b| b.is_ascii_uppercase()) {
        return None;
    }
    let column = letters.bytes().fold(0, |n, b| n * 26 + u32::from(b - b'A') + 1);
    Some((row.parse::<u32>().ok()?.checked_sub(1)?, column - 1))
}

#[cfg(test)]
mod tests {
    use super::place;

    #[test]
    fn places_of_cells() {
        assert_eq!(["A1", "B12", "AA3"].map(place), [Some((0, 0)), Some((11, 1)), Some((2, 26))]);
        assert_eq!(["", "A", "12", "A0", "ABCD1", "a1", "Ä1", "A99999999999"].map(place), [None; 8]);
    }
}
