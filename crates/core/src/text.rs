//! Rich text: paragraphs with formatting marks.
//!
//! Every change goes through [`Text::replace`] or [`Text::format`]. Offsets are UTF-8 bytes
//! inside one paragraph. Paragraphs are shared (`Arc`), so cloning a whole book for undo or
//! for saving in the background is cheap.

use crate::{AssetId, CommentId};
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
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Para {
    pub kind: ParaKind,
    pub align: Align,
    pub text: String,
    /// Sorted, not overlapping, never empty, never the default format.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<Mark>,
}

impl Para {
    pub fn plain(text: impl Into<String>) -> Self {
        Self { text: text.into(), ..Self::default() }
    }
    pub fn of(kind: ParaKind, text: impl Into<String>) -> Self {
        Self { kind, text: text.into(), ..Self::default() }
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
                self.push(&other.text[s..e], format);
            }
        }
    }

    pub fn format_range(&mut self, range: Range<usize>, change: impl Fn(&mut Format)) {
        let mut out = Para { kind: self.kind, align: self.align, ..Para::default() };
        for (seg, format) in self.segments() {
            let (s, e) = (seg.start.max(range.start).min(seg.end), seg.end.min(range.end).max(seg.start));
            if s >= e {
                out.push(&self.text[seg], format);
                continue;
            }
            let mut changed = format;
            change(&mut changed);
            out.push(&self.text[seg.start..s], format);
            out.push(&self.text[s..e], changed);
            out.push(&self.text[e..seg.end], format);
        }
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

    /// Breaks and images stand alone and never merge with surrounding text.
    pub fn is_block(&self) -> bool {
        matches!(self.kind, ParaKind::SceneBreak | ParaKind::Image(_))
    }

    pub fn word_count(&self) -> usize {
        if self.is_block() { 0 } else { self.text.unicode_words().count() }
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
    pub fn plain(&self) -> String {
        let lines: Vec<&str> = self.paras.iter().map(|p| p.text.as_str()).collect();
        lines.join("\n")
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
                let mut part = Para::default();
                if !p.is_block() || (a.para < i && 0 < to) {
                    (part.kind, part.align) = (p.kind, p.align);
                }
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
        let mut head = Para { kind: first.kind, align: first.align, ..Para::default() };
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

    /// Panics when an invariant is broken. For tests.
    pub fn check(&self) {
        assert!(!self.paras.is_empty());
        for p in &self.paras {
            assert!(!p.text.contains('\n'), "line break inside a paragraph");
            assert!(p.kind != ParaKind::SceneBreak || p.text.is_empty(), "text in a break");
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
mod tests {
    use super::*;
    use proptest::prelude::*;

    const BOLD: Format = Format { style: Style::BOLD, highlight: None, comment: None };
    fn p(para: usize, byte: usize) -> Pos {
        Pos::new(para, byte)
    }

    #[test]
    fn typing_and_splitting() {
        let mut t = Text::from("Gece çöktü.");
        let end = t.insert(p(0, 4)..p(0, 4), " yavaşça", Format::default());
        assert_eq!(t.plain(), "Gece yavaşça çöktü.");
        let end = t.insert(end..end, "\n", Format::default());
        assert_eq!((t.plain().as_str(), end), ("Gece yavaşça\n çöktü.", p(1, 0)));
        assert_eq!(t.delete(t.prev(end)..end), p(0, "Gece yavaşça".len()));
        assert_eq!(t.plain(), "Gece yavaşça çöktü.");
    }

    #[test]
    fn enter_after_heading_keeps_the_heading() {
        let mut t: Text = vec![Para::of(ParaKind::Heading(1), "Title")].into();
        t.insert(p(0, 5)..p(0, 5), "\n", Format::default());
        assert_eq!(t.para(0).kind, ParaKind::Heading(1));
        assert_eq!(t.paras().len(), 2);
    }

    #[test]
    fn formatting_merges_and_splits() {
        let mut t = Text::from("one two three");
        t.format(p(0, 4)..p(0, 7), |f| f.style = Style::BOLD);
        assert_eq!(t.para(0).marks, [Mark { start: 4, end: 7, format: BOLD }]);
        t.format(p(0, 7)..p(0, 13), |f| f.style = Style::BOLD);
        assert_eq!(t.para(0).marks.len(), 1);
        assert!(t.all_have(p(0, 4)..p(0, 13), Style::BOLD));
        assert!(!t.all_have(p(0, 3)..p(0, 13), Style::BOLD));
        t.format(p(0, 0)..p(0, 13), |f| f.style = Style::default());
        assert!(t.para(0).marks.is_empty());
    }

    #[test]
    fn typing_continues_the_style_but_not_the_comment() {
        let mut t = Text::from("word");
        t.format(p(0, 0)..p(0, 4), |f| {
            f.style = Style::BOLD;
            f.comment = Some(CommentId(1));
        });
        assert_eq!(t.para(0).typing_format(4), BOLD);
        assert_eq!(t.para(0).typing_format(0), Format::default());
    }

    #[test]
    fn blocks_keep_their_own_paragraph() {
        let brk: Text = vec![Para::of(ParaKind::SceneBreak, "")].into();
        let mut t = Text::from("before after");
        let end = t.replace(p(0, 6)..p(0, 6), &brk);
        t.check();
        assert_eq!(t.plain(), "before\n\n after");
        assert_eq!((t.para(1).kind, end), (ParaKind::SceneBreak, p(2, 0)));
        let end = t.insert(p(1, 0)..p(1, 0), "x", Format::default());
        t.check();
        assert_eq!((t.plain().as_str(), end), ("before\n\nx\n after", p(2, 1)));
    }

    #[test]
    fn words_of_a_caption_are_words_and_not_the_picture() {
        let picture = ParaKind::Image(AssetId(7));
        let t: Text = vec![Para::plain("above"), Para::of(picture, "Old house"), Para::plain("below")].into();
        let kinds = |a, b| t.slice(a..b).paras().iter().map(|p| p.kind).collect::<Vec<_>>();
        const BODY: ParaKind = ParaKind::Body;
        assert_eq!(kinds(p(1, 4), p(1, 9)), [BODY]);
        assert_eq!(kinds(p(1, 0), p(1, 3)), [BODY]);
        assert_eq!(kinds(p(1, 4), p(2, 5)), [BODY, BODY], "from the middle of the caption");
        assert_eq!(kinds(p(0, 2), p(1, 0)), [BODY, BODY], "up to the picture");
        assert_eq!(kinds(p(0, 2), p(1, 3)), [BODY, picture]);
        assert_eq!(kinds(p(1, 0), p(1, 9)), [picture]);
    }

    #[test]
    fn words_in_turkish() {
        let t = Text::from("İstanbul'da yağmur, ışık!");
        assert_eq!(t.word_count(), 3);
        let w = t.word_at(p(0, "İstanbul'da ya".len()));
        assert_eq!(t.slice(w).plain(), "yağmur");
        assert_eq!(t.next_word(p(0, 0)), p(0, "İstanbul'da".len()));
        assert_eq!(t.prev_word(p(0, "İstanbul'da".len())), p(0, 0));
    }

    fn any_text() -> impl Strategy<Value = Text> {
        let kind = prop_oneof![
            6 => Just(ParaKind::Body), 1 => Just(ParaKind::Quote), 1 => Just(ParaKind::Heading(2)),
            1 => Just(ParaKind::SceneBreak), 1 => Just(ParaKind::Image(AssetId(1)))
        ];
        let para =
            (kind, "[a-cğİı é👩‍🚀]{0,8}", 0usize..9, 0usize..9, 0u8..4).prop_map(|(kind, s, a, b, st)| {
                let s = if kind == ParaKind::SceneBreak { String::new() } else { s };
                let mut t: Text = vec![Para::of(kind, s)].into();
                t.format(p(0, a)..p(0, b), |f| f.style = Style(st));
                (*t.paras[0]).clone()
            });
        prop::collection::vec(para, 1..5).prop_map(Text::from)
    }

    proptest! {
        #[test]
        fn replace_keeps_all_text_and_invariants(
            t in any_text(), w in any_text(), a in (0usize..5, 0usize..12), b in (0usize..5, 0usize..12)
        ) {
            let (a, b) = t.ordered(p(a.0, a.1)..p(b.0, b.1));
            let squash = |t: &Text| t.plain().replace('\n', "");
            let expect = format!("{}{}{}", squash(&t.slice(t.start()..a)), squash(&w), squash(&t.slice(b..t.end())));
            let mut out = t.clone();
            let end = out.replace(a..b, &w);
            out.check();
            prop_assert_eq!(squash(&out), expect);
            prop_assert_eq!(out.clamp(end), end);
            prop_assert_eq!(squash(&out.slice(out.start()..end)), format!("{}{}", squash(&t.slice(t.start()..a)), squash(&w)));
        }

        #[test]
        fn moving_reaches_both_ends(t in any_text()) {
            let mut pos = t.start();
            for _ in 0..200 { pos = t.next(pos); }
            prop_assert_eq!(pos, t.end());
            for _ in 0..200 { pos = t.prev_word(pos); }
            prop_assert_eq!(pos, t.start());
            for _ in 0..200 { pos = t.next_word(pos); }
            prop_assert_eq!(pos, t.end());
        }

        #[test]
        fn json_round_trip(t in any_text()) {
            let json = serde_json::to_string(&t).unwrap();
            prop_assert_eq!(serde_json::from_str::<Text>(&json).unwrap(), t);
        }
    }
}
