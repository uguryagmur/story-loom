//! A paragraph set into lines.

use super::{
    breaks::{Goal, Item, Room, break_lines},
    fonts::{Caps, Face, Fonts, Word},
    hyphen,
};
use loom_core::{Align, Para, Style as Marks};
use std::{ops::Range, rc::Rc};

/// How far the spaces of a line may grow and shrink without being noticed, in em.
const SPACE: (f32, f32) = (0.11, 0.04);
/// The same for the room after every letter.
const LETTER: (f32, f32) = (0.011, 0.005);
/// Wider than this no space gets; the line stays short instead.
const WIDEST_SPACE: f32 = 0.7;
/// Extra room between small capitals, in em.
pub const CAPS_TRACK: f32 = 0.04;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Type {
    pub face: Face,
    pub size: f32,
    /// Extra room after every letter, in em.
    pub track: f32,
}

impl Type {
    pub fn scaled(self, by: f32) -> Self {
        Self { size: self.size * by, ..self }
    }
    pub fn italic(self) -> Self {
        Self { face: Face { italic: true, ..self.face }, ..self }
    }
    pub fn bold(self) -> Self {
        Self { face: Face { bold: true, ..self.face }, ..self }
    }
    pub fn caps(self, caps: Caps, track: f32) -> Self {
        Self { face: Face { caps, ..self.face }, track, ..self }
    }
    fn marked(self, marks: Marks) -> Self {
        let mut t = self;
        t.face.bold |= marks.has(Marks::BOLD);
        t.face.italic ^= marks.has(Marks::ITALIC);
        if marks.has(Marks::SMALL_CAPS) && t.face.caps == Caps::None {
            t = t.caps(Caps::Small, CAPS_TRACK);
        }
        t
    }
}

/// A word in its place on a line.
#[derive(Clone, Debug)]
pub struct Span {
    pub word: Rc<Word>,
    pub kind: Type,
    pub x: f32,
    pub width: f32,
    /// Room after every letter in points.
    pub track: f32,
    marks: Marks,
}

impl Span {
    pub fn underlined(&self) -> bool {
        self.marks.has(Marks::UNDERLINE)
    }
    pub fn struck(&self) -> bool {
        self.marks.has(Marks::STRIKE)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Line {
    pub spans: Vec<Span>,
    /// Ends inside a word.
    pub divided: bool,
}

impl Line {
    /// A single line at its natural width, starting at 0.
    pub fn single(fonts: &Fonts, kind: Type, text: &str) -> Self {
        let room = Room { width: f32::MAX, insets: vec![] };
        let setting = Setting { kind, room, goal: Goal::Ragged, align: Align::Left };
        set(fonts, &Para::plain(text), &setting).into_iter().next().unwrap_or_default()
    }
    pub fn end(&self) -> f32 {
        self.spans.last().map_or(0.0, |s| s.x + s.width)
    }
    pub fn shifted(mut self, by: f32) -> Self {
        for s in &mut self.spans {
            s.x += by;
        }
        self
    }
}

pub struct Setting {
    pub kind: Type,
    pub room: Room,
    pub goal: Goal,
    /// For ragged lines; `Auto` is left.
    pub align: Align,
}

struct Piece {
    word: Rc<Word>,
    kind: Type,
    marks: Marks,
}

struct Setter<'a> {
    fonts: &'a Fonts,
    setting: &'a Setting,
    pieces: Vec<Piece>,
    items: Vec<Item>,
    /// For every box its piece and the bytes in it.
    sources: Vec<(usize, Range<usize>)>,
}

/// Empty text gives no lines.
pub fn set(fonts: &Fonts, para: &Para, setting: &Setting) -> Vec<Line> {
    let mut s = Setter { fonts, setting, pieces: vec![], items: vec![], sources: vec![] };
    s.read(para);
    if s.items.is_empty() {
        return vec![];
    }
    let breaks = break_lines(&s.items, &setting.room, setting.goal);
    let mut start = 0;
    let mut out = Vec::with_capacity(breaks.len());
    for (line, end) in breaks.into_iter().enumerate() {
        out.push(s.line(start..end, line));
        start = end + 1;
    }
    out
}

impl Setter<'_> {
    fn push(&mut self, item: Item, source: (usize, Range<usize>)) {
        self.items.push(item);
        self.sources.push(source);
    }

    fn read(&mut self, para: &Para) {
        let mut space: Option<(Type, bool)> = None;
        for (range, format) in para.segments() {
            let kind = self.setting.kind.marked(format.style);
            let mut rest = &para.text[range];
            while let Some(c) = rest.chars().next() {
                let len = c.len_utf8();
                if matches!(c, '\n' | '\u{b}' | '\u{2028}' | '\u{2029}') {
                    if !self.items.is_empty() {
                        self.push(Item::End, (0, 0..0));
                    }
                    space = None;
                    rest = &rest[len..];
                } else if c.is_whitespace() || c == '\u{200b}' {
                    let breaks = !matches!(c, '\u{a0}' | '\u{202f}' | '\u{2007}');
                    space = Some((kind, breaks && space.is_none_or(|s| s.1)));
                    rest = &rest[len..];
                } else {
                    let end = rest.find(|c: char| c.is_whitespace() || c == '\u{200b}').unwrap_or(rest.len());
                    let fresh = matches!(self.items.last(), None | Some(Item::End));
                    if let Some((kind, breaks)) = space.take().filter(|_| !fresh) {
                        // A lone dash stays with the word before it.
                        let dash = rest[..end].chars().all(hyphen::is_dash);
                        self.space(kind, breaks && !dash);
                    }
                    self.word(&rest[..end], kind, format.style);
                    rest = &rest[end..];
                }
            }
        }
        if !matches!(self.items.last(), None | Some(Item::End)) {
            self.push(Item::End, (0, 0..0));
        }
    }

    fn space(&mut self, kind: Type, breaks: bool) {
        let width = (self.fonts.metrics(kind.face).space + kind.track) * kind.size;
        let (stretch, shrink) = (SPACE.0 * kind.size, SPACE.1 * kind.size);
        self.push(Item::Space { width, stretch, shrink, breaks }, (0, 0..0));
    }

    fn word(&mut self, text: &str, kind: Type, marks: Marks) {
        let (text, mut cuts) = hyphen::divide(text, self.fonts.language());
        let word = self.fonts.word(kind.face, &text);
        if word.glyphs == 0 {
            return;
        }
        if matches!(self.items.last(), Some(Item::Box { .. })) {
            self.push(Item::Seam, (0, 0..0));
        }
        let em = kind.size;
        let hyphen = self.fonts.word(kind.face, "-");
        let hyphen = (hyphen.width - hyphen.hang.1 + kind.track) * em;
        let measure = |cuts: &[hyphen::Cut]| {
            let ends: Vec<usize> = cuts.iter().map(|c| c.byte).chain([text.len()]).collect();
            let mut from = (0, 0.0);
            let mut parts = Vec::with_capacity(ends.len());
            for (&end, x) in ends.iter().zip(word.widths_to(ends.iter().copied())) {
                let signs = text[from.0..end].chars().count() as f32;
                parts.push((from.0..end, (x - from.1 + signs * kind.track) * em, signs * em));
                from = (end, x);
            }
            parts
        };
        let mut parts = measure(&cuts);
        let room = self.setting.room.narrowest();
        let emergency = parts.iter().any(|p| p.1 + hyphen > room);
        if emergency {
            cuts = hyphen::anywhere(&text);
            parts = measure(&cuts);
        }
        let index = self.pieces.len();
        let last = parts.len() - 1;
        for (i, (range, width, signs)) in parts.into_iter().enumerate() {
            let hang =
                (if i == 0 { word.hang.0 * em } else { 0.0 }, if i == last { word.hang.1 * em } else { 0.0 });
            let (stretch, shrink) = (LETTER.0 * signs, LETTER.1 * signs);
            self.push(Item::Box { width, stretch, shrink, hang }, (index, range));
            if let Some(cut) = cuts.get(i) {
                let width = if cut.hyphen { hyphen } else { 0.0 };
                self.push(Item::Cut { width, hyphen: cut.hyphen, emergency }, (0, 0..0));
            }
        }
        self.pieces.push(Piece { word, kind, marks });
    }

    fn line(&self, range: Range<usize>, number: usize) -> Line {
        let divided = matches!(self.items.get(range.end), Some(Item::Cut { hyphen: true, .. }));
        let last = matches!(self.items.get(range.end), None | Some(Item::End));

        // Parts of one word that stay together are joined again, then every word is measured anew.
        let mut parts: Vec<(usize, Range<usize>, Option<f32>)> = vec![];
        for i in range {
            match &self.items[i] {
                Item::Box { .. } => {
                    let (piece, bytes) = self.sources[i].clone();
                    match parts.last_mut() {
                        Some(p) if p.0 == piece => p.1.end = bytes.end,
                        _ => parts.push((piece, bytes, None)),
                    }
                }
                Item::Space { width, .. } => {
                    if let Some(p) = parts.last_mut() {
                        p.2 = Some(*width);
                    }
                }
                _ => {}
            }
        }
        let count = parts.len();
        let words: Vec<Rc<Word>> = parts
            .iter()
            .enumerate()
            .map(|(i, (piece, bytes, _))| {
                let p = &self.pieces[*piece];
                let hyphen = divided && i + 1 == count;
                if !hyphen && *bytes == (0..p.word.text.len()) {
                    return p.word.clone();
                }
                let mut text = p.word.text[bytes.clone()].to_string();
                if hyphen {
                    text.push('-');
                }
                self.fonts.word(p.kind.face, &text)
            })
            .collect();

        let justify = self.setting.goal == Goal::Justify;
        let size = |i: usize| self.pieces[parts[i].0].kind.size;
        let hang = match count {
            0 => (0.0, 0.0),
            n if justify || self.setting.align != Align::Center => {
                (if number > 0 { words[0].hang.0 * size(0) } else { 0.0 }, words[n - 1].hang.1 * size(n - 1))
            }
            _ => (0.0, 0.0),
        };
        let mut natural = -hang.0 - hang.1;
        let (mut spaces, mut letters) = (0.0, 0.0);
        for (i, (p, w)) in parts.iter().zip(&words).enumerate() {
            let kind = self.pieces[p.0].kind;
            natural += (w.width + w.glyphs as f32 * kind.track) * kind.size + p.2.unwrap_or(0.0);
            letters += w.glyphs as f32 * size(i);
            spaces += if p.2.is_some() { size(i) } else { 0.0 };
        }

        // What every space and every letter gets in addition, in em.
        let room = self.setting.room.line(number);
        let spare = room - natural;
        let (mut space, mut letter) = (0.0, 0.0);
        if spare < 0.0 && justify {
            let ratio = (spare / (spaces * SPACE.1 + letters * LETTER.1).max(0.001)).max(-1.5);
            (space, letter) = (ratio * SPACE.1, ratio * LETTER.1);
        } else if justify && !last {
            let ratio = (spare / (spaces * SPACE.0 + letters * LETTER.0).max(0.001)).min(1.0);
            letter = ratio * LETTER.0;
            space = if spaces > 0.0 { (spare - letters * letter) / spaces } else { 0.0 };
            if space > WIDEST_SPACE {
                (space, letter) = (SPACE.0, 0.0);
            }
        }

        let mut x = self.setting.room.inset(number) - hang.0;
        if !justify {
            x += match self.setting.align {
                Align::Center => spare / 2.0,
                Align::Right => spare,
                Align::Auto | Align::Left => 0.0,
            };
        }
        let mut spans = Vec::with_capacity(count);
        for ((piece, _, gap), word) in parts.into_iter().zip(words) {
            let p = &self.pieces[piece];
            let track = (p.kind.track + letter) * p.kind.size;
            let width = word.width * p.kind.size + word.glyphs as f32 * track;
            spans.push(Span { word, kind: p.kind, x, width, track, marks: p.marks });
            x += width + gap.map_or(0.0, |g| g + space * p.kind.size);
        }
        Line { spans, divided }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::fonts::Family, *};
    use loom_core::{Format, Language};

    const BODY: Type = Type { face: Face::new(Family::Garamond), size: 11.0, track: 0.0 };
    const TURKISH: &str = "Gece yarısına doğru İstanbul'daki eski konağın penceresinden bakan Ayşe, \
        karanlığın içinde kıpırdayan gölgeyi fark etti; yüreği ağzına geldi. “Kim var orada?” diye \
        fısıldadı, ama sesi rüzgârın uğultusunda kayboldu. Merdivenlerden aşağıya inerken \
        parmaklarının titrediğini hissediyordu — çocukluğundan beri böylesine korkmamıştı.";

    fn setting(width: f32, goal: Goal, align: Align) -> Setting {
        Setting { kind: BODY, room: Room { width, insets: vec![14.0] }, goal, align }
    }
    /// The words again, with hyphens at line ends taken out.
    fn read(lines: &[Line]) -> String {
        let mut out = String::new();
        for l in lines {
            let mut end = None;
            for s in &l.spans {
                if end.is_some_and(|e| s.x - e > 0.5) {
                    out.push(' ');
                }
                out.push_str(&s.word.text);
                end = Some(s.x + s.width);
            }
            if l.divided {
                out.pop();
            } else if !out.ends_with(['—', '\'']) || l.spans.len() < 2 {
                out.push(' ');
            }
        }
        out.trim_end().into()
    }

    #[test]
    fn no_word_is_lost_and_no_line_is_too_wide() {
        let fonts = Fonts::new(Language::Turkish).unwrap();
        let para = Para::plain(TURKISH);
        let squeeze = |s: &str| s.replace(char::is_whitespace, "");
        for width in [40.0, 75.0, 120.0, 200.0, 303.0, 500.0] {
            for goal in [Goal::Justify, Goal::Ragged] {
                let lines = set(&fonts, &para, &setting(width, goal, Align::Left));
                assert_eq!(squeeze(&read(&lines)), squeeze(TURKISH), "{width}");
                for l in &lines {
                    let hang = l.spans.last().unwrap().word.hang.1 * BODY.size;
                    assert!(l.end() - hang <= width + 0.3, "{} in {width}", l.end() - hang);
                }
            }
        }
    }

    #[test]
    fn justified_lines_end_at_the_margin() {
        let fonts = Fonts::new(Language::Turkish).unwrap();
        let lines = set(&fonts, &Para::plain(TURKISH), &setting(303.0, Goal::Justify, Align::Auto));
        for l in &lines[..lines.len() - 1] {
            let hang = l.spans.last().unwrap().word.hang.1 * BODY.size;
            assert!((l.end() - hang - 303.0).abs() < 0.2, "{}", l.end() - hang);
        }
        assert!((lines[0].spans[0].x - 14.0).abs() < 0.01);
    }

    /// Paragraphs of random words, spaces, dashes and formats at random widths.
    #[test]
    fn every_sign_of_any_paragraph_is_in_its_lines_once() {
        const WORDS: [&str; 16] = [
            "a",
            "ve",
            "İstanbul'da",
            "“Kim",
            "orada?”",
            "yes,",
            "extraordinary",
            "çocukluğundan",
            "—",
            "–",
            "well-known",
            "1943",
            "https://ornek.com/yol",
            "Muvaffakiyetsizleştiricileştiriveremeyebileceklerimizdenmişsinizcesine",
            "so\u{ad}fa",
            "👩‍🚀",
        ];
        const SPACES: [&str; 8] = [" ", " ", " ", "\u{a0}", "\u{202f}", "", "\u{2028}", "\t"];
        let signs = |s: &str| -> String {
            s.chars().filter(|c| !c.is_whitespace() && !matches!(c, '-' | '\u{ad}')).collect()
        };
        let mut seed = 1u64;
        let mut random = |below: usize| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as usize % below
        };
        for language in [Language::Turkish, Language::EnglishUs] {
            let fonts = Fonts::new(language).unwrap();
            for round in 0..3000 {
                let mut para = Para::default();
                // Some paragraphs have no place at all where a line may end.
                let spaces = if round % 3 == 0 { &SPACES[3..6] } else { &SPACES[..] };
                for _ in 0..=random(24) {
                    let style = if random(4) == 0 { Marks(random(32) as u8) } else { Marks::default() };
                    para.push(WORDS[random(WORDS.len())], Format { style, ..Format::default() });
                    para.push(spaces[random(spaces.len())], Format::default());
                }
                let width = 30.0 + random(3000) as f32 / 10.0;
                let goal = [Goal::Justify, Goal::Ragged, Goal::Balance][random(3)];
                let lines = set(&fonts, &para, &setting(width, goal, Align::Left));
                let got: String = lines.iter().flat_map(|l| &l.spans).map(|s| s.word.text.as_str()).collect();
                assert_eq!(signs(&got), signs(&para.text), "{width} {goal:?} {:?}", para.text);
                for l in &lines {
                    let hang = l.spans.last().map_or(0.0, |s| s.word.hang.1 * BODY.size);
                    let wide = l.end() - hang - width;
                    // Letters that are kerned or joined count in proportion until the line is set.
                    assert!(wide < 1.0, "{wide} too wide in {width} {goal:?}: {:?}", para.text);
                }
            }
        }
    }

    #[test]
    fn a_word_longer_than_the_line_is_divided() {
        let fonts = Fonts::new(Language::EnglishUs).unwrap();
        let text = format!("So {} there.", "a".repeat(300));
        for goal in [Goal::Justify, Goal::Ragged, Goal::Balance] {
            let lines = set(&fonts, &Para::plain(&text), &setting(120.0, goal, Align::Left));
            assert!(lines.iter().all(|l| l.end() < 124.0), "{goal:?}");
            assert_eq!(read(&lines).matches('a').count(), 300);
        }
    }

    #[test]
    fn a_letter_wider_than_the_line_does_no_harm() {
        let fonts = Fonts::new(Language::EnglishUs).unwrap();
        let lines = set(&fonts, &Para::plain("Wide words"), &setting(4.0, Goal::Justify, Align::Auto));
        assert_eq!(read(&lines).replace(' ', ""), "Widewords");
    }

    #[test]
    fn spaces_and_line_breaks() {
        let fonts = Fonts::new(Language::EnglishUs).unwrap();
        let at = |text: &str| set(&fonts, &Para::plain(text), &setting(300.0, Goal::Justify, Align::Auto));
        assert_eq!(read(&at("  two \t  words ")), "two words");
        assert_eq!(at("one\ntwo\n").len(), 2);
        assert!(at("").is_empty() && at(" \n ").is_empty());
        assert!(at("\u{200d}").is_empty());
    }

    #[test]
    fn formats_change_the_face_and_not_the_place() {
        let fonts = Fonts::new(Language::EnglishUs).unwrap();
        let mut para = Para::plain("un");
        para.push(
            "believ",
            Format { style: Marks::ITALIC.with(Marks::UNDERLINE, true), ..Format::default() },
        );
        para.push("able", Format { style: Marks::BOLD, ..Format::default() });
        let lines = set(&fonts, &para, &setting(300.0, Goal::Justify, Align::Auto));
        let spans = &lines[0].spans;
        assert_eq!(spans.len(), 3);
        assert!(spans[1].kind.face.italic && spans[1].underlined() && spans[2].kind.face.bold);
        assert!((spans[0].x + spans[0].width - spans[1].x).abs() < 0.01);
    }

    #[test]
    fn right_and_centre() {
        let fonts = Fonts::new(Language::EnglishUs).unwrap();
        let mut s = setting(300.0, Goal::Ragged, Align::Right);
        s.room.insets.clear();
        let right = set(&fonts, &Para::plain("Yours"), &s);
        assert!((right[0].end() - 300.0).abs() < 0.01);
        s.align = Align::Center;
        let l = &set(&fonts, &Para::plain("Yours"), &s)[0];
        assert!((l.end() + l.spans[0].x - 300.0).abs() < 0.01);
    }
}
