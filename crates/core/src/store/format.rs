//! The archive inside a book file, and the checks on what is read from it.

use super::{StoreError, is_safe_uid, new_uid};
use crate::*;
use serde::{Deserialize, Serialize, de::IgnoredAny};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, BufWriter, Cursor, Read, Write},
    sync::Arc,
};
use zeroize::Zeroizing;
use zip::{CompressionMethod, ZipArchive, ZipWriter, result::ZipError, write::SimpleFileOptions};

/// Goes up with every change of the model that an older version would read wrongly or lose.
const FORMAT: u64 = 1;
/// Saving keeps to the same limits, so that every saved book can be opened again.
const MAX_JSON: u64 = 512 << 20;
const MAX_IMAGES: u64 = 2 << 30;
pub const MAX_FILE: u64 = MAX_JSON + MAX_IMAGES + (64 << 20);
/// Deflate cannot pack better than this.
const MAX_RATIO: u64 = 1032;
const MAX_ID: u64 = 1 << 53;

const README: &str = "\
This is a book written with StoryLoom.

book.json holds the whole text and all notes. It can be read with any text editor.
The folder images holds the pictures.

---

Bu, StoryLoom ile yazılmış bir kitaptır.

book.json dosyasında metnin tamamı ve bütün notlar bulunur; her metin düzenleyiciyle okunabilir.
Resimler images klasöründedir.
";

#[derive(Serialize)]
struct Written<'a> {
    format: u64,
    book: &'a Book,
}
#[derive(Deserialize)]
struct Loaded {
    format: u64,
    book: Book,
}
#[derive(Deserialize)]
struct FormatOnly {
    format: u64,
}
#[derive(Deserialize)]
struct UidOnly {
    book: BookUid,
}
#[derive(Deserialize)]
struct BookUid {
    uid: String,
}

/// What `Book` keeps to itself but has to be checked.
#[derive(Deserialize)]
struct Hidden {
    book: HiddenBook,
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct HiddenBook {
    next_id: u64,
    nodes: BTreeMap<NodeId, IgnoredAny>,
}

fn image_name(id: AssetId, asset: &Asset) -> String {
    let ending = if asset.mime == "image/jpeg" { "jpg" } else { "png" };
    format!("images/{}.{ending}", id.0)
}

fn damaged(what: impl Into<String>) -> StoreError {
    StoreError::Damaged(what.into())
}

struct Limited<W> {
    to: W,
    left: u64,
}
impl<W: Write> Write for Limited<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.left = self.left.checked_sub(bytes.len() as u64).ok_or(io::ErrorKind::FileTooLarge)?;
        self.to.write_all(bytes)?;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.to.flush()
    }
}

pub fn encode(book: &Book) -> io::Result<Zeroizing<Vec<u8>>> {
    let mut book = book.clone();
    mend_numbers(&mut book);
    let images: u64 = book.assets.values().map(|a| a.bytes.len() as u64).sum();
    if images > MAX_IMAGES {
        return Err(io::ErrorKind::FileTooLarge.into());
    }
    // Room for a very long novel: a buffer that never moves leaves no text behind in memory.
    let out = Vec::with_capacity(images as usize + (8 << 20));
    let mut zip = ZipWriter::new(Cursor::new(out));
    let packed = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file("README.txt", packed)?;
    zip.write_all(README.as_bytes())?;
    zip.start_file("book.json", packed)?;
    let mut json = BufWriter::with_capacity(1 << 16, Limited { to: &mut zip, left: MAX_JSON });
    serde_json::to_writer_pretty(&mut json, &Written { format: FORMAT, book: &book })?;
    json.flush()?;
    drop(json);
    let stored = packed.compression_method(CompressionMethod::Stored);
    for (id, asset) in &book.assets {
        zip.start_file(image_name(*id, asset), stored)?;
        zip.write_all(&asset.bytes)?;
    }
    Ok(Zeroizing::new(zip.finish()?.into_inner()))
}

pub fn decode(bytes: &[u8]) -> Result<Book, StoreError> {
    let mut zip =
        ZipArchive::new(Cursor::new(bytes)).map_err(|_| damaged("its list of contents cannot be read"))?;
    let possible = bytes.len() as u64 * MAX_RATIO;
    let json = unpack(&mut zip, "book.json", MAX_JSON.min(possible))?.ok_or(StoreError::NotABook)?;
    let mut book = match serde_json::from_slice::<Loaded>(&json) {
        Ok(loaded) if loaded.format <= FORMAT => loaded.book,
        Ok(_) => return Err(StoreError::TooNew),
        Err(e) => {
            let newer = serde_json::from_slice::<FormatOnly>(&json).is_ok_and(|f| f.format > FORMAT);
            return Err(if newer { StoreError::TooNew } else { damaged(format!("book.json: {e}")) });
        }
    };
    let hidden =
        serde_json::from_slice::<Hidden>(&json).map_err(|e| damaged(format!("book.json: {e}")))?.book;
    let highest = highest_id(&book, &hidden);
    if highest > MAX_ID {
        return Err(damaged("its numbering is broken"));
    }
    if hidden.next_id <= highest || hidden.next_id > MAX_ID {
        book = with_next_id(&json, highest + 1)?;
    }
    drop(json);
    validate(&book, hidden.nodes.len()).map_err(StoreError::Damaged)?;

    if !is_safe_uid(&book.uid) {
        book.uid = new_uid();
    }
    mend_numbers(&mut book);
    mend_texts(&mut book, hidden.nodes.keys());

    book.drop_unused_pictures();
    let mut left = MAX_IMAGES.min(possible);
    for (id, asset) in &mut book.assets {
        let image = unpack(&mut zip, &image_name(*id, asset), left)?;
        let image = image.ok_or_else(|| damaged(format!("the picture “{}” is missing", asset.name)))?;
        left -= image.len() as u64;
        asset.bytes = image.as_slice().into();
    }
    Ok(book)
}

/// The uid alone, much quicker than the whole book.
pub fn uid(bytes: &[u8]) -> Result<String, StoreError> {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).map_err(|_| StoreError::NotABook)?;
    let limit = MAX_JSON.min(bytes.len() as u64 * MAX_RATIO);
    let json = unpack(&mut zip, "book.json", limit)?.ok_or(StoreError::NotABook)?;
    let found = serde_json::from_slice::<UidOnly>(&json).map_err(|e| damaged(format!("book.json: {e}")))?;
    Ok(found.book.uid)
}

/// `None` if the archive has no such file.
fn unpack(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    name: &str,
    limit: u64,
) -> Result<Option<Zeroizing<Vec<u8>>>, StoreError> {
    let file = match zip.by_name(name) {
        Ok(file) => file,
        Err(ZipError::FileNotFound) => return Ok(None),
        Err(_) => return Err(damaged(format!("{name} cannot be read"))),
    };
    let mut out = Zeroizing::new(Vec::with_capacity(file.size().min(limit) as usize));
    let read = file.take(limit + 1).read_to_end(&mut out);
    match read {
        Ok(n) if n as u64 <= limit => Ok(Some(out)),
        Ok(_) => Err(damaged(format!("{name} is too big"))),
        Err(_) => Err(damaged(format!("{name} cannot be read"))),
    }
}

fn highest_id(book: &Book, hidden: &HiddenBook) -> u64 {
    let pieces = book.maps.iter().flat_map(|m| m.pieces.iter().map(|p| p.id.0));
    let maps = book.maps.iter().flat_map(|m| m.pins.iter().map(|p| p.id.0).chain([m.id.0]));
    (hidden.nodes.keys().map(|i| i.0))
        .chain(book.sheets.keys().map(|i| i.0))
        .chain(book.plotlines.keys().map(|i| i.0))
        .chain(book.labels.keys().map(|i| i.0))
        .chain(book.filters.iter().map(|f| f.id.0))
        .chain(book.links.iter().map(|l| l.id.0))
        .chain(book.chart.relations.iter().map(|r| r.id.0))
        .chain(maps)
        .chain(pieces)
        .chain(book.notes.keys().map(|i| i.0))
        .chain(book.comments.keys().map(|i| i.0))
        .chain(book.snapshots.iter().map(|s| s.id.0))
        .chain(book.assets.keys().map(|i| i.0))
        .max()
        .unwrap_or(0)
}

/// Reads the book again with another `next_id`, which only `Book` itself can change.
fn with_next_id(json: &[u8], next_id: u64) -> Result<Book, StoreError> {
    let broken = |e: serde_json::Error| damaged(format!("book.json: {e}"));
    let mut value: serde_json::Value = serde_json::from_slice(json).map_err(broken)?;
    value["book"]["next_id"] = next_id.into();
    Ok(serde_json::from_value::<Loaded>(value).map_err(broken)?.book)
}

/// The conditions of [`Book::check`] that cannot be mended, without its panics.
fn validate(book: &Book, nodes: usize) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    let mut scenes = BTreeSet::new();
    let top = |ids: &[NodeId], live| ids.iter().map(|id| (*id, None, live)).collect::<Vec<_>>();
    if book.volumes().is_empty() {
        return Err("there is no book in it".into());
    }
    let mut todo = [top(book.volumes(), true), top(book.trash(), false)].concat();
    while let Some((id, parent, live)) = todo.pop() {
        let node = book.get(id).ok_or("a chapter or scene is missing")?;
        if parent.is_some_and(|p| node.kind <= p) {
            return Err("a chapter or scene is at the wrong level".into());
        }
        if parent.is_none() && live && node.kind != NodeKind::Volume {
            return Err("a chapter or scene is outside the book".into());
        }
        if (node.kind == NodeKind::Volume) != book.get_volume(id).is_some() {
            return Err("the details of a book are missing".into());
        }
        if !seen.insert(id) {
            return Err("a chapter or scene is in the book twice".into());
        }
        if live && node.kind == NodeKind::Scene {
            scenes.insert(id);
        }
        todo.extend(node.children.iter().map(|c| (*c, Some(node.kind), live)));
    }
    if seen.len() != nodes {
        return Err("a chapter or scene has lost its place".into());
    }
    let story = book.story_order();
    if story.len() != scenes.len() || !story.iter().all(|s| scenes.remove(s)) {
        return Err("the order of the story does not fit the scenes".into());
    }
    Ok(())
}

/// JSON has no infinity: a single one would make the whole file unreadable.
fn mend_numbers(book: &mut Book) {
    let mend = |n: &mut f32| {
        if !n.is_finite() {
            *n = 0.0;
        }
    };
    if book.chart.nodes.iter().any(|n| !n.pos.iter().all(|p| p.is_finite())) {
        Arc::make_mut(&mut book.chart).nodes.iter_mut().flat_map(|n| &mut n.pos).for_each(mend);
    }
    book.maps.iter_mut().flat_map(|m| &mut m.pins).flat_map(|p| &mut p.pos).for_each(mend);
    for p in book.maps.iter_mut().flat_map(|m| &mut m.pieces) {
        p.pos.iter_mut().chain([&mut p.size, &mut p.turn]).chain(p.way.iter_mut().flatten()).for_each(mend);
    }
    book.structure.iter_mut().flat_map(|s| &mut s.beats).for_each(|b| mend(&mut b.at));
}

fn mend_texts<'a>(book: &mut Book, nodes: impl Iterator<Item = &'a NodeId>) {
    for id in nodes {
        let node = book.node_mut(*id);
        mend_text(&mut node.text);
        mend_text(&mut node.notes);
    }
    book.sheets.values_mut().for_each(|s| mend_text(&mut Arc::make_mut(s).notes));
    for snapshot in &mut book.snapshots {
        Arc::make_mut(snapshot).scenes.iter_mut().for_each(|(_, _, text)| mend_text(text));
    }
    let volumes = [book.volumes(), book.trash()].concat();
    for v in volumes.into_iter().filter(|v| book.get_volume(*v).is_some()).collect::<Vec<_>>() {
        mend_matter(&mut book.volume_mut(v).matter);
    }
}

fn mend_matter(m: &mut Matter) {
    for text in
        [&mut m.copyright, &mut m.dedication, &mut m.epigraph, &mut m.acknowledgements, &mut m.about_author]
    {
        mend_text(text);
    }
}

/// Brings a text into the shape [`Text::check`] asks for and keeps every word.
fn mend_text(text: &mut Text) {
    for i in 0..text.paras().len() {
        let p = text.para_mut(i);
        if p.text.contains('\n') {
            p.text = p.text.replace('\n', " ");
        }
        p.marks.sort_by_key(|m| m.start);
        let mut at = 0;
        p.marks.retain_mut(|m| {
            m.start = p.text.floor_char_boundary(m.start).max(at);
            m.end = p.text.floor_char_boundary(m.end);
            let keep = m.start < m.end && m.format != Format::default();
            if keep {
                at = m.end;
            }
            keep
        });
        mend_inner(p);
        match &mut p.kind {
            ParaKind::SceneBreak if !p.text.is_empty() => p.kind = ParaKind::Body,
            ParaKind::Heading(level) => *level = (*level).clamp(1, 3),
            _ => {}
        }
    }
    text.mend_changes();
}

/// Footnotes and their signs, a table and its cells. The marks are in order already.
fn mend_inner(p: &mut Para) {
    let signs = p.text.matches(NOTE).count();
    if signs > p.notes.len() {
        // A sign without its footnote goes.
        let mut old = std::mem::take(p);
        let mut notes = std::mem::take(&mut old.notes).into_iter();
        *p = old.like();
        for (range, format) in old.segments() {
            for (i, part) in old.text[range].split(NOTE).enumerate() {
                if i > 0
                    && let Some(note) = notes.next()
                {
                    p.push_note(note, format);
                }
                p.push(part, format);
            }
        }
    }
    // A footnote without its sign goes to the end of the paragraph.
    for note in p.notes.split_off(signs.min(p.notes.len())) {
        p.push_note(note, Format::default());
    }
    p.notes.iter_mut().for_each(|n| mend_simple(Arc::make_mut(n)));
    if let Some(t) = &mut p.table {
        let t = Arc::make_mut(t);
        t.mend();
        t.rows.iter_mut().flatten().for_each(mend_simple);
        p.kind = ParaKind::Table;
    } else if p.kind == ParaKind::Table {
        p.kind = ParaKind::Body;
    }
}
fn mend_simple(text: &mut Text) {
    mend_text(text);
    if !text.is_simple() {
        *text = text.simple();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footnotes_and_tables_of_a_damaged_file_are_mended() {
        let note = |s: &str| Arc::new(Text::from(s));
        let bold = Format { style: Style::BOLD, ..Format::default() };
        let mark = Mark { start: 0, end: 9, format: bold };
        let nested = Text::from(vec![Para::table(Table::new(1, 1), "inside")]);
        let mut few =
            Para { marks: vec![mark], notes: vec![note("one")], ..Para::plain("a\u{fffc}b\u{fffc}c") };
        few.align = Align::Right;
        let many = Para { notes: vec![note("x"), note("y")], ..Para::plain("word") };
        let mut table = Table::new(2, 2);
        table.rows[1].pop();
        table.rows[0][0] = nested;
        let lost = Para { kind: ParaKind::Body, ..Para::table(table, "caption") };
        let none = Para::of(ParaKind::Table, "no table");
        let mut t: Text = vec![few, many, lost, none].into();
        mend_text(&mut t);
        t.check();
        assert_eq!(
            t.readable(),
            ["a [one]bc", "word [x] [y]", "caption", "inside |  | ", " | ", "no table"]
                .map(|l| l.replace(" |  | ", " | "))
        );
        assert_eq!((t.para(0).align, t.para(0).marks[0].end), (Align::Right, t.para(0).text.len()));
    }

    #[test]
    fn unpacking_stops_at_the_limit() {
        let mut zip = ZipWriter::new(Cursor::new(vec![]));
        zip.start_file("book.json", SimpleFileOptions::default()).unwrap();
        zip.write_all(&vec![b' '; 5 << 20]).unwrap();
        let honest = zip.finish().unwrap().into_inner();
        // The same with a list of contents that claims a small size.
        let mut lying = honest.clone();
        let size = (5u32 << 20).to_le_bytes();
        while let Some(at) = lying.windows(4).position(|w| w == size) {
            lying[at..at + 4].copy_from_slice(&9u32.to_le_bytes());
        }
        assert_ne!(honest, lying);
        for (bytes, limit, fits) in
            [(&honest, 5 << 20, true), (&honest, (5 << 20) - 1, false), (&lying, 1000, false)]
        {
            let mut zip = ZipArchive::new(Cursor::new(bytes.as_slice())).unwrap();
            assert_eq!(unpack(&mut zip, "book.json", limit).is_ok(), fits);
        }
    }

    #[test]
    fn writing_stops_at_the_limit() {
        let mut to = Limited { to: vec![], left: 5 };
        to.write_all(b"12345").unwrap();
        assert!(to.write_all(b"6").is_err());
        assert_eq!(to.to, b"12345");
    }
}
