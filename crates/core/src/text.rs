//! Rich text: paragraphs with formatting marks.
//!
//! Every change goes through [`Text::replace`] or [`Text::format`]. Offsets are UTF-8 bytes
//! inside one paragraph. Paragraphs are shared (`Arc`), so cloning a whole book for undo or
//! for saving in the background is cheap.

use crate::{AssetId, CommentId, Table};
use serde::{Deserialize, Serialize};
use std::{ops::Range, sync::Arc};
use unicode_segmentation::UnicodeSegmentation;

/// Character styles, combined as bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Style(pub u8);

impl Style {
    pub const BOLD: Self = Self(1);
    pub const ITALIC: Self = Self(2);
    pub const UNDERLINE: Self = Self(4);
    pub const STRIKE: Self = Self(8);
    pub const SMALL_CAPS: Self = Self(16);

    pub fn has(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
    #[must_use]
    pub fn with(self, other: Self, on: bool) -> Self {
        if on { Self(self.0 | other.0) } else { Self(self.0 & !other.0) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Highlight {
    Yellow,
    Green,
    Blue,
    Pink,
}

/// Everything that can differ between two characters of a paragraph.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Format {
    pub style: Style,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlight: Option<Highlight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<CommentId>,
}

/// A stretch of text whose format is not the default one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    pub start: usize,
    pub end: usize,
    #[serde(flatten)]
    pub format: Format,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Align {
    /// Follows the reading or export style.
    #[default]
    Auto,
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ParaKind {
    #[default]
    Body,
    /// A heading inside a scene, level 1 to 3.
    Heading(u8),
    Quote,
    Bullet,
    Numbered,
    /// A break inside a scene, shown as an ornament. Has no text.
    SceneBreak,
    /// An image. The paragraph text is its caption.
    Image(AssetId),
    /// The table in [`Para::table`]. The paragraph text is its caption.
    Table,
    /// A paragraph of a screenplay.
    Screen(Screen),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Screen {
    /// "INT. LIGHTHOUSE – NIGHT"
    Scene,
    Action,
    /// Who speaks.
    Character,
    /// "(quietly)"
    Parenthetical,
    Dialogue,
    /// "CUT TO:"
    Transition,
}
impl Screen {
    pub const ALL: [Self; 6] =
        [Self::Scene, Self::Action, Self::Character, Self::Parenthetical, Self::Dialogue, Self::Transition];
}

/// Stands in a paragraph where a footnote belongs. Only [`Para::push_note`] puts it there.
pub const NOTE: char = '\u{fffc}';

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Para {
    pub kind: ParaKind,
    pub align: Align,
    pub text: String,
    /// Sorted, not overlapping, never empty, never the default format.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<Mark>,
    /// The footnotes: one for each [`NOTE`] in the text, in the same order. They have no footnotes,
    /// tables, pictures or breaks themselves.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<Arc<Text>>,
    /// There if, and only if, the kind is [`ParaKind::Table`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<Arc<Table>>,
}

impl Para {
    pub fn plain(text: impl Into<String>) -> Self {
        Self { text: text.into(), ..Self::default() }
    }
    pub fn of(kind: ParaKind, text: impl Into<String>) -> Self {
        Self { kind, text: text.into(), ..Self::default() }
    }
    pub fn table(table: Table, caption: impl Into<String>) -> Self {
        Self { table: Some(Arc::new(table)), ..Self::of(ParaKind::Table, caption) }
    }
    /// A paragraph of the same shape without its words. The start of every changed version.
    pub fn like(&self) -> Self {
        Self { kind: self.kind, align: self.align, table: self.table.clone(), ..Self::default() }
    }

    /// The whole paragraph as consecutive stretches of equal format.
    pub fn segments(&self) -> Vec<(Range<usize>, Format)> {
        let mut out = Vec::with_capacity(self.marks.len() * 2 + 1);
        let mut at = 0;
        for m in &self.marks {
            if at < m.start {
                out.push((at..m.start, Format::default()));
            }
            out.push((m.start..m.end, m.format));
            at = m.end;
        }
        if at < self.text.len() {
            out.push((at..self.text.len(), Format::default()));
        }
        out
    }

    /// Appends text with one format, merging it with an equal neighbour.
    pub fn push(&mut self, text: &str, format: Format) {
        if text.contains(NOTE) {
            self.append(&text.replace(NOTE, ""), format);
        } else {
            self.append(text, format);
        }
    }

    /// Appends a footnote.
    pub fn push_note(&mut self, note: Arc<Text>, format: Format) {
        self.append(NOTE.encode_utf8(&mut [0; 4]), format);
        self.notes.push(note);
    }

    /// The footnotes that belong to a part of the text.
    pub fn notes_in(&self, range: Range<usize>) -> &[Arc<Text>] {
        if self.notes.is_empty() {
            return &[];
        }
        let before = |byte: usize| self.text[..byte].matches(NOTE).count().min(self.notes.len());
        &self.notes[before(range.start)..before(range.end)]
    }

    fn append(&mut self, text: &str, format: Format) {
        if text.is_empty() {
            return;
        }
        let start = self.text.len();
        self.text.push_str(text);
        let end = self.text.len();
        if format == Format::default() {
            return;
        }
        match self.marks.last_mut() {
            Some(m) if m.end == start && m.format == format => m.end = end,
            _ => self.marks.push(Mark { start, end, format }),
        }
    }

    /// Appends a part of another paragraph with its formats.
    pub fn push_from(&mut self, other: &Para, range: Range<usize>) {
        for (seg, format) in other.segments() {
            let (s, e) = (seg.start.max(range.start), seg.end.min(range.end));
            if s < e {
                self.append(&other.text[s..e], format);
            }
        }
        if range.start < range.end {
            self.notes.extend_from_slice(other.notes_in(range));
        }
    }

    pub fn format_range(&mut self, range: Range<usize>, change: impl Fn(&mut Format)) {
        let mut out = self.like();
        for (seg, format) in self.segments() {
            let (s, e) = (seg.start.max(range.start).min(seg.end), seg.end.min(range.end).max(seg.start));
            if s >= e {
                out.append(&self.text[seg], format);
                continue;
            }
            let mut changed = format;
            change(&mut changed);
            out.append(&self.text[seg.start..s], format);
            out.append(&self.text[s..e], changed);
            out.append(&self.text[e..seg.end], format);
        }
        out.notes = std::mem::take(&mut self.notes);
        *self = out;
    }

    /// Format of the character before `byte`, which newly typed text continues.
    /// Comments are not continued.
    pub fn typing_format(&self, byte: usize) -> Format {
        let mut f = self
            .marks
            .iter()
            .find(|m| m.start < byte && byte <= m.end)
            .map_or(Format::default(), |m| m.format);
        f.comment = None;
        f
    }

    /// Breaks, images and tables stand alone and never merge with surrounding text.
    pub fn is_block(&self) -> bool {
        matches!(self.kind, ParaKind::SceneBreak | ParaKind::Image(_) | ParaKind::Table)
    }

    /// With the words of its footnotes or its table. A caption does not count.
    pub fn word_count(&self) -> usize {
        let own = if self.is_block() { 0 } else { self.text.unicode_words().count() };
        own + self.inners().map(|(_, t)| t.word_count()).sum::<usize>()
    }

    /// The texts inside this one: its footnotes, or the cells of its table.
    fn inners(&self) -> impl Iterator<Item = (Part, &Text)> {
        let notes = self.notes.iter().enumerate().map(|(n, t)| (Part::Note(n), &**t));
        let rows = self.table.iter().flat_map(|t| t.rows.iter().enumerate());
        let cells = rows.flat_map(|(r, row)| row.iter().enumerate().map(move |(c, t)| (Part::Cell(r, c), t)));
        notes.chain(cells)
    }

    /// The words as lines without formats, for comparing and for other programs: footnotes in
    /// brackets where they belong, tables row by row.
    pub fn readable(&self) -> Vec<String> {
        let mut line = String::with_capacity(self.text.len());
        let mut notes = self.notes.iter();
        for (i, part) in self.text.split(NOTE).enumerate() {
            if i > 0
                && let Some(note) = notes.next()
            {
                line += &format!(" [{}]", note.readable().join(" "));
            }
            line += part;
        }
        let row = |r: &Vec<Text>| r.iter().map(|c| c.readable().join(" ")).collect::<Vec<_>>().join(" | ");
        let mut out = vec![line];
        out.extend(self.table.iter().flat_map(|t| &t.rows).map(row));
        out
    }
}

/// A place in a [`Text`]: paragraph number and byte offset in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Pos {
    pub para: usize,
    pub byte: usize,
}

impl Pos {
    pub const fn new(para: usize, byte: usize) -> Self {
        Self { para, byte }
    }
}

/// Where a text inside a [`Text`] is. It moves when paragraphs before it come or go.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Inner {
    pub para: usize,
    pub part: Part,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Part {
    /// The footnote with this number in its paragraph, from 0.
    Note(usize),
    /// Row and column of a table.
    Cell(usize, usize),
}

/// Rich text. Always has at least one paragraph.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Vec<Arc<Para>>", into = "Vec<Arc<Para>>")]
pub struct Text {
    paras: Vec<Arc<Para>>,
}

impl Default for Text {
    fn default() -> Self {
        Self { paras: vec![Arc::default()] }
    }
}

impl From<Vec<Arc<Para>>> for Text {
    fn from(paras: Vec<Arc<Para>>) -> Self {
        if paras.is_empty() { Self::default() } else { Self { paras } }
    }
}
impl From<Text> for Vec<Arc<Para>> {
    fn from(t: Text) -> Self {
        t.paras
    }
}
impl From<Vec<Para>> for Text {
    fn from(paras: Vec<Para>) -> Self {
        paras.into_iter().map(Arc::new).collect::<Vec<_>>().into()
    }
}
/// One paragraph per line.
impl From<&str> for Text {
    fn from(s: &str) -> Self {
        s.split('\n').map(|l| Para::plain(l.trim_end_matches('\r'))).collect::<Vec<_>>().into()
    }
}

impl Text {
    pub fn paras(&self) -> &[Arc<Para>] {
        &self.paras
    }
    pub fn para(&self, i: usize) -> &Para {
        &self.paras[i]
    }
    pub fn para_mut(&mut self, i: usize) -> &mut Para {
        Arc::make_mut(&mut self.paras[i])
    }
    /// All footnotes and cells, in the order they stand in the text.
    pub fn inners(&self) -> impl Iterator<Item = (Inner, &Text)> {
        let all = self.paras.iter().enumerate();
        all.flat_map(|(para, p)| p.inners().map(move |(part, t)| (Inner { para, part }, t)))
    }
    pub fn inner(&self, at: Inner) -> Option<&Text> {
        let p = self.paras.get(at.para)?;
        match at.part {
            Part::Note(n) => p.notes.get(n).map(|t| &**t),
            Part::Cell(row, column) => p.table.as_ref()?.rows.get(row)?.get(column),
        }
    }
    pub fn inner_mut(&mut self, at: Inner) -> Option<&mut Text> {
        self.inner(at)?;
        let p = self.para_mut(at.para);
        match at.part {
            Part::Note(n) => p.notes.get_mut(n).map(Arc::make_mut),
            Part::Cell(row, column) => Arc::make_mut(p.table.as_mut()?).rows.get_mut(row)?.get_mut(column),
        }
    }
    /// Whether this may stand in a footnote or a cell.
    pub fn is_simple(&self) -> bool {
        self.paras.iter().all(|p| !p.is_block() && p.notes.is_empty())
    }
    /// The words of this text in a shape that may stand in a footnote or a cell.
    #[must_use]
    pub fn simple(&self) -> Text {
        if self.is_simple() {
            return self.clone();
        }
        let lines = |p: &Arc<Para>| match p.is_block() || !p.notes.is_empty() {
            true => p.readable().into_iter().filter(|l| !l.is_empty()).map(Para::plain).collect(),
            false => vec![(**p).clone()],
        };
        self.paras.iter().flat_map(lines).collect::<Vec<_>>().into()
    }
    /// See [`Para::readable`].
    pub fn readable(&self) -> Vec<String> {
        self.paras.iter().flat_map(|p| p.readable()).collect()
    }
    pub fn is_empty(&self) -> bool {
        self.paras.len() == 1 && self.paras[0].text.is_empty() && !self.paras[0].is_block()
    }
    pub fn start(&self) -> Pos {
        Pos::default()
    }
    pub fn end(&self) -> Pos {
        let para = self.paras.len() - 1;
        Pos::new(para, self.paras[para].text.len())
    }
    pub fn word_count(&self) -> usize {
        self.paras.iter().map(|p| p.word_count()).sum()
    }
    pub fn char_count(&self) -> usize {
        self.paras.iter().map(|p| p.text.chars().count()).sum()
    }
    /// The text without formatting, one line per paragraph.
    /// Without the signs of footnotes.
    pub fn plain(&self) -> String {
        let lines: Vec<&str> = self.paras.iter().map(|p| p.text.as_str()).collect();
        let all = lines.join("\n");
        if all.contains(NOTE) { all.replace(NOTE, "") } else { all }
    }

    /// The nearest valid position: inside the text and between two characters.
    pub fn clamp(&self, pos: Pos) -> Pos {
        let para = pos.para.min(self.paras.len() - 1);
        if para < pos.para {
            return self.end();
        }
        let text = &self.paras[para].text;
        let mut byte = pos.byte.min(text.len());
        while !text.is_char_boundary(byte) {
            byte -= 1;
        }
        Pos::new(para, byte)
    }

    fn ordered(&self, range: Range<Pos>) -> (Pos, Pos) {
        let (a, b) = (self.clamp(range.start), self.clamp(range.end));
        if a <= b { (a, b) } else { (b, a) }
    }

    /// A part of the text. Words from a caption are plain words; the picture is only there if the
    /// range goes over it.
    pub fn slice(&self, range: Range<Pos>) -> Text {
        let (a, b) = self.ordered(range);
        let mut out = Vec::with_capacity(b.para - a.para + 1);
        for (i, p) in self.paras.iter().enumerate().take(b.para + 1).skip(a.para) {
            let from = if i == a.para { a.byte } else { 0 };
            let to = if i == b.para { b.byte } else { p.text.len() };
            if from == 0 && to == p.text.len() {
                out.push(p.clone());
            } else {
                let whole = !p.is_block() || (a.para < i && 0 < to);
                let mut part = if whole { p.like() } else { Para::default() };
                part.push_from(p, from..to);
                out.push(Arc::new(part));
            }
        }
        Text { paras: out }
    }

    /// Replaces a range and returns the position after the inserted text.
    ///
    /// One inserted text paragraph flows into the paragraph at the cursor; several split it.
    /// Images and breaks always keep a paragraph of their own.
    pub fn replace(&mut self, range: Range<Pos>, with: &Text) -> Pos {
        let (a, b) = self.ordered(range);
        let (first, last) = (self.paras[a.para].clone(), self.paras[b.para].clone());
        let mut head = first.like();
        head.push_from(&first, 0..a.byte);
        let tail = b.byte..last.text.len();

        let mut out: Vec<Para> = vec![head];
        // An untouched empty paragraph takes the shape of what is put into it.
        let mut fresh = first.text.is_empty() && !first.is_block() && a == b;
        for (i, p) in with.paras.iter().enumerate() {
            let cur = out.last_mut().expect("out starts with the head");
            let flows = i == 0 && !p.is_block() && !cur.is_block();
            if flows {
                if (fresh || (a.byte == 0 && with.paras.len() > 1)) && !p.text.is_empty() {
                    (cur.kind, cur.align) = (p.kind, p.align);
                }
                cur.push_from(p, 0..p.text.len());
            } else if fresh && i == 0 {
                *cur = (**p).clone();
            } else if i == 0 && p.text.is_empty() && !p.is_block() {
                // Nothing to insert next to a block.
            } else {
                out.push((**p).clone());
            }
            fresh = false;
        }

        let cur = out.last().expect("out starts with the head");
        let mut end = Pos::new(a.para + out.len() - 1, cur.text.len());
        let split = with.paras.len() > 1;
        if cur.is_block() && !(last.is_block() && a.para == b.para && !split && out.len() == 1) {
            // Text after a block goes into its own paragraph.
            if !tail.is_empty() || split || out.len() > 1 {
                let kind = if last.is_block() { ParaKind::Body } else { last.kind };
                let mut p = Para { kind, align: last.align, ..Para::default() };
                p.push_from(&last, tail);
                out.push(p);
                end = Pos::new(a.para + out.len() - 1, 0);
            }
        } else {
            let cur = out.last_mut().expect("out starts with the head");
            if split && cur.text.is_empty() && !last.is_block() {
                (cur.kind, cur.align) = (last.kind, last.align);
            }
            cur.push_from(&last, tail);
        }
        self.paras.splice(a.para..=b.para, out.into_iter().map(Arc::new));
        end
    }

    /// Inserts plain text in one format; line breaks start new paragraphs.
    pub fn insert(&mut self, range: Range<Pos>, s: &str, format: Format) -> Pos {
        let paras: Vec<Para> = s
            .split('\n')
            .map(|l| {
                let mut p = Para::default();
                p.push(l.trim_end_matches('\r'), format);
                p
            })
            .collect();
        self.replace(range, &paras.into())
    }

    pub fn delete(&mut self, range: Range<Pos>) -> Pos {
        self.replace(range, &Text::default())
    }

    pub fn format(&mut self, range: Range<Pos>, change: impl Fn(&mut Format)) {
        let (a, b) = self.ordered(range);
        for i in a.para..=b.para {
            let len = self.paras[i].text.len();
            let from = if i == a.para { a.byte } else { 0 };
            let to = if i == b.para { b.byte } else { len };
            if from < to {
                self.para_mut(i).format_range(from..to, &change);
            }
        }
    }

    /// Whether every character of the range has the style.
    pub fn all_have(&self, range: Range<Pos>, style: Style) -> bool {
        let part = self.slice(range);
        let mut any = false;
        for p in &part.paras {
            for (_, f) in p.segments() {
                any = true;
                if !f.style.has(style) {
                    return false;
                }
            }
        }
        any
    }

    // --- moving through the text -------------------------------------------------------

    pub fn next(&self, pos: Pos) -> Pos {
        let pos = self.clamp(pos);
        match self.paras[pos.para].text[pos.byte..].graphemes(true).next() {
            Some(g) => Pos::new(pos.para, pos.byte + g.len()),
            None if pos.para + 1 < self.paras.len() => Pos::new(pos.para + 1, 0),
            None => pos,
        }
    }
    pub fn prev(&self, pos: Pos) -> Pos {
        let pos = self.clamp(pos);
        match self.paras[pos.para].text[..pos.byte].graphemes(true).next_back() {
            Some(g) => Pos::new(pos.para, pos.byte - g.len()),
            None if pos.para > 0 => Pos::new(pos.para - 1, self.paras[pos.para - 1].text.len()),
            None => pos,
        }
    }
    /// End of the current or next word.
    pub fn next_word(&self, pos: Pos) -> Pos {
        let pos = self.clamp(pos);
        let text = &self.paras[pos.para].text;
        if pos.byte == text.len() {
            return self.next(pos);
        }
        let end = text.unicode_word_indices().map(|(i, w)| i + w.len()).find(|&e| e > pos.byte);
        Pos::new(pos.para, end.unwrap_or(text.len()))
    }
    /// Start of the current or previous word.
    pub fn prev_word(&self, pos: Pos) -> Pos {
        let pos = self.clamp(pos);
        if pos.byte == 0 {
            return self.prev(pos);
        }
        let text = &self.paras[pos.para].text;
        let start = text.unicode_word_indices().map(|(i, _)| i).take_while(|&i| i < pos.byte).last();
        Pos::new(pos.para, start.unwrap_or(0))
    }
    /// The word around a position, or an empty range.
    pub fn word_at(&self, pos: Pos) -> Range<Pos> {
        let pos = self.clamp(pos);
        let text = &self.paras[pos.para].text;
        let word = text.unicode_word_indices().find(|(i, w)| *i <= pos.byte && pos.byte <= i + w.len());
        let (s, e) = word.map_or((pos.byte, pos.byte), |(i, w)| (i, i + w.len()));
        Pos::new(pos.para, s)..Pos::new(pos.para, e)
    }

    /// The footnote at a place: the one right after it.
    pub fn note_at(&self, pos: Pos) -> Option<Inner> {
        let p = self.paras.get(pos.para)?;
        p.text.get(pos.byte..)?.starts_with(NOTE).then_some(())?;
        let n = p.text[..pos.byte].matches(NOTE).count();
        Some(Inner { para: pos.para, part: Part::Note(n) })
    }
    /// Where the sign of a footnote stands.
    pub fn sign_of(&self, note: Inner) -> Option<Pos> {
        let Part::Note(n) = note.part else { return None };
        let (byte, _) = self.paras.get(note.para)?.text.match_indices(NOTE).nth(n)?;
        Some(Pos::new(note.para, byte))
    }

    /// Panics when an invariant is broken. For tests.
    pub fn check(&self) {
        assert!(!self.paras.is_empty());
        for p in &self.paras {
            assert!(!p.text.contains('\n'), "line break inside a paragraph");
            assert!(p.kind != ParaKind::SceneBreak || p.text.is_empty(), "text in a break");
            assert_eq!(p.text.matches(NOTE).count(), p.notes.len(), "footnotes and their signs");
            assert_eq!(p.kind == ParaKind::Table, p.table.is_some(), "a table where none belongs");
            if let Some(t) = &p.table {
                assert!(!t.rows.is_empty() && t.columns() > 0, "an empty table");
                assert!(t.rows.iter().all(|r| r.len() == t.columns()), "rows of different length");
            }
            for (_, inner) in p.inners() {
                assert!(inner.is_simple(), "a footnote or cell with more than words");
                inner.check();
            }
            let mut at = 0;
            for m in &p.marks {
                assert!(at <= m.start && m.start < m.end && m.end <= p.text.len(), "bad mark");
                assert!(m.format != Format::default(), "useless mark");
                assert!(p.text.is_char_boundary(m.start) && p.text.is_char_boundary(m.end));
                at = m.end;
            }
        }
    }
}

#[cfg(test)]
mod tests;
