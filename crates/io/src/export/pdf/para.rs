//! A paragraph set into lines.

use super::{
    bidi,
    breaks::{Goal, Item, Room, break_lines},
    fonts::{self, Caps, Face, Fonts},
    hyphen,
    line::{Line, Span, Type},
    script::{self, Kind},
    word::Word,
};
use loom_core::{Align, Language, NOTE, Para, Style as Marks};
use std::{ops::Range, rc::Rc};
use unicode_bidi::Level;
use unicode_segmentation::UnicodeSegmentation;

/// How far the spaces of a line may grow and shrink without being noticed, in em.
const SPACE: (f32, f32) = (0.11, 0.04);
/// The same for the room after every letter.
const LETTER: (f32, f32) = (0.011, 0.005);
/// Chinese and Japanese lines have nothing else that could give way.
const FREE_LETTER: (f32, f32) = (0.08, 0.0);
/// Wider than this no space gets; the line stays short instead.
const WIDEST_SPACE: f32 = 0.7;
/// The French room before ; and !, and any other narrow space.
const NARROW: f32 = 0.17;
/// Between Chinese or Japanese and a Latin word or a number: width, and how far it may give way.
const AIR: (f32, f32) = (0.2, 0.08);
/// Size and height of the number of a footnote, in em.
const NOTE_SIZE: f32 = 0.64;
const NOTE_RISE: f32 = 0.36;

pub struct Setting {
    pub kind: Type,
    pub room: Room,
    pub goal: Goal,
    /// For ragged lines. Left is the side where the paragraph starts; `Auto` is the same.
    pub align: Align,
    /// How many footnotes the chapter has before this paragraph.
    pub notes: usize,
    /// Quotation marks do not stand out at the start of a line. Beside a first line without an
    /// indent, where they never do, this would look crooked.
    pub flush: bool,
}

impl Setting {
    pub fn new(kind: Type, width: f32, goal: Goal, align: Align) -> Self {
        Self { kind, room: Room { width, insets: vec![] }, goal, align, notes: 0, flush: false }
    }
}

/// The alignment the author has chosen, as [`Setting::align`]: in Arabic the right side is where
/// a line starts.
pub fn alignment(fonts: &Fonts, para: &Para) -> Align {
    match para.align {
        Align::Left if runs_left(fonts, para) => Align::Right,
        Align::Right if runs_left(fonts, para) => Align::Left,
        align => align,
    }
}
fn runs_left(fonts: &Fonts, para: &Para) -> bool {
    bidi::runs_left(&para.text, fonts.language().rtl())
}

/// The alignment of a title or an entry of the contents: also those in another script start where
/// all others do.
pub fn as_book(fonts: &Fonts, text: &str, align: Align) -> Align {
    let rtl = fonts.language().rtl();
    if align == Align::Left && bidi::runs_left(text, rtl) != rtl { Align::Right } else { align }
}

struct Piece {
    word: Rc<Word>,
    kind: Type,
    marks: Marks,
    script: Kind,
    level: Level,
    /// The number of a footnote.
    note: Option<usize>,
}

impl Piece {
    /// How far the room after a letter may grow and shrink, in em.
    fn give(&self) -> (f32, f32) {
        match self.script {
            _ if self.note.is_some() => (0.0, 0.0),
            Kind::Letters | Kind::Syllables => LETTER,
            Kind::Joined => (0.0, 0.0),
            Kind::Free => FREE_LETTER,
        }
    }
}

/// What an item was made of.
#[derive(Clone)]
enum Source {
    /// A piece and the bytes of it.
    Word(usize, Range<usize>),
    /// `air` is room without a space in the text.
    Space(Gap),
    Nothing,
}

/// Spaces that wait for the next word.
#[derive(Clone, Copy)]
struct Space {
    kind: Type,
    breaks: bool,
    level: Level,
    /// The byte where it starts.
    at: usize,
    sign: char,
}

struct Setter<'a> {
    fonts: &'a Fonts,
    setting: &'a Setting,
    para: &'a Para,
    /// The paragraph starts at the right side.
    left: bool,
    /// There only if something runs from right to left.
    levels: Option<Vec<Level>>,
    /// Some letters may be of another [`Kind`] than `Letters`.
    rare: bool,
    pieces: Vec<Piece>,
    items: Vec<Item>,
    /// One for each item.
    sources: Vec<Source>,
    notes: usize,
}

/// Empty text gives no lines.
pub fn set(fonts: &Fonts, para: &Para, setting: &Setting) -> Vec<Line> {
    let left = runs_left(fonts, para);
    let rare = para.text.bytes().any(script::is_rare) || script::main_script(fonts.language()).is_some();
    let mut s = Setter {
        fonts,
        setting,
        para,
        left,
        levels: if rare { bidi::levels(&para.text, left) } else { None },
        rare,
        pieces: vec![],
        items: vec![],
        sources: vec![],
        notes: setting.notes,
    };
    s.read();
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

fn is_gap(c: char) -> bool {
    c.is_whitespace() || c == '\u{200b}'
}

impl Setter<'_> {
    fn push(&mut self, item: Item, source: Source) {
        self.items.push(item);
        self.sources.push(source);
    }
    fn level(&self, byte: usize) -> Level {
        self.levels.as_ref().and_then(|l| l.get(byte)).copied().unwrap_or(Level::ltr())
    }
    fn is_fresh(&self) -> bool {
        matches!(self.items.last(), None | Some(Item::End))
    }

    fn read(&mut self) {
        let mut space: Option<Space> = None;
        let para = self.para;
        for (range, format) in para.segments() {
            let kind = self.setting.kind.marked(format.style);
            let mut at = range.start;
            while let Some(c) = para.text[at..range.end].chars().next() {
                let len = c.len_utf8();
                if matches!(c, '\n' | '\u{b}' | '\u{2028}' | '\u{2029}') {
                    if !self.items.is_empty() {
                        self.push(Item::End, Source::Nothing);
                    }
                    space = None;
                    at += len;
                } else if is_gap(c) {
                    let breaks = !matches!(c, '\u{a0}' | '\u{202f}' | '\u{2007}');
                    let new = Space { kind, breaks, level: self.level(at), at, sign: c };
                    space = Some(match space {
                        Some(old) => {
                            Space { breaks: breaks && old.breaks, at: old.at, level: old.level, ..new }
                        }
                        None => new,
                    });
                    at += len;
                } else {
                    let end = para.text[at..range.end].find(is_gap).map_or(range.end, |n| at + n);
                    let fresh = self.is_fresh();
                    if let Some(space) = space.take().filter(|_| !fresh) {
                        self.space(space, at..end);
                    }
                    self.word(at..end, kind, format.style);
                    at = end;
                }
            }
        }
        if !self.is_fresh() {
            self.push(Item::End, Source::Nothing);
        }
    }

    /// The space before the word at `next`.
    fn space(&mut self, space: Space, next: Range<usize>) {
        let Space { kind, level, .. } = space;
        let next = &self.para.text[next];
        let before = &self.para.text[..space.at];
        let language = self.fonts.language();
        // A lone dash stays with the word before it.
        let mut breaks =
            space.breaks && !next.chars().all(hyphen::is_dash) && !hyphen::clings(before, language);
        let mut narrow = space.sign == '\u{202f}';
        if language == Language::French {
            narrow |= next.starts_with([';', '!', '?']);
            breaks &= !narrow && !next.starts_with([':', '»']) && !before.ends_with('«');
        }
        let (width, gives) = match space.sign {
            _ if narrow => (NARROW, 0.0),
            '\u{3000}' => (1.0, 0.0),
            _ => (self.fonts.space(kind.face) + kind.track, 1.0),
        };
        let em = kind.size;
        let (stretch, shrink) = (SPACE.0 * em * gives, SPACE.1 * em * gives);
        let gap = Gap { width: width * em, gives: em * gives, level, air: false };
        self.push(Item::Space { width: gap.width, stretch, shrink, breaks }, Source::Space(gap));
    }

    /// Text without spaces, cut where the script or the direction changes, and at footnotes.
    fn word(&mut self, range: Range<usize>, kind: Type, marks: Marks) {
        let text = &self.para.text;
        if !self.rare && !text[range.clone()].contains(NOTE) {
            return self.piece(range, kind, marks, Kind::Letters);
        }
        let mut parts: Vec<(Range<usize>, Option<Kind>)> = vec![];
        let mut last =
            text[range.clone()].chars().find_map(script::script_of).map_or(Kind::Letters, script::kind_of);
        if last == Kind::Free {
            last = Kind::Letters;
        }
        for (n, g) in text[range.clone()].grapheme_indices(true) {
            let at = range.start + n;
            let part = if g.starts_with(NOTE) {
                None
            } else {
                last = self.kind_at(at, last);
                Some(last)
            };
            match parts.last_mut() {
                Some((r, k)) if *k == part && k.is_some() && self.level(r.start) == self.level(at) => {
                    r.end += g.len();
                }
                _ => parts.push((at..at + g.len(), part)),
            }
        }
        for (range, part) in parts {
            match part {
                Some(script) => self.piece(range, kind, marks, script),
                None => self.note(kind, self.level(range.start)),
            }
        }
    }

    /// Signs of no script go with the letters before them.
    fn kind_at(&self, at: usize, last: Kind) -> Kind {
        let text = &self.para.text;
        let Some(c) = text[at..].chars().next() else { return last };
        let kind = match script::script_of(c) {
            Some(s) => script::kind_of(s),
            None if script::is_wide_there(c) && !self.fonts.language().spaced() => {
                // Not the apostrophe of a Latin word.
                let latin =
                    |c: char| script::script_of(c).is_some_and(|s| script::kind_of(s) == Kind::Letters);
                let inside = text[..at].ends_with(latin) && text[at + c.len_utf8()..].starts_with(latin);
                if inside { Kind::Letters } else { Kind::Free }
            }
            None if last == Kind::Free => Kind::Letters,
            None => last,
        };
        // Korean lines end at spaces only, also between Chinese characters.
        if kind == Kind::Free && self.fonts.language() == Language::Korean { Kind::Syllables } else { kind }
    }

    /// The raised number of a footnote, which never leaves the word before it.
    fn note(&mut self, kind: Type, level: Level) {
        self.notes += 1;
        if !self.is_fresh() && !matches!(self.items.last(), Some(Item::Space { .. })) {
            self.push(Item::Seam, Source::Nothing);
        }
        let face = Face { caps: Caps::None, italic: false, ..kind.face };
        let kind = Type { face, size: kind.size * NOTE_SIZE, track: 0.0 };
        let word = self.fonts.word(face, &self.notes.to_string());
        let (width, bytes) = (word.width * kind.size, 0..word.text.len());
        let item = Item::Box { width, stretch: 0.0, shrink: 0.0, hang: (0.0, 0.0) };
        self.push(item, Source::Word(self.pieces.len(), bytes));
        let (marks, script, note) = (Marks::default(), Kind::Letters, Some(self.notes));
        self.pieces.push(Piece { word, kind, marks, script, level, note });
    }

    /// Letters of one kind and direction.
    fn piece(&mut self, range: Range<usize>, mut kind: Type, marks: Marks, script: Kind) {
        let source = &self.para.text;
        let language = self.fonts.language();
        let level = self.level(range.start);
        kind.face.left = level.is_rtl();
        let (mut text, mut cuts) = match script {
            Kind::Letters | Kind::Joined => hyphen::divide(&source[range.clone()], language),
            Kind::Syllables | Kind::Free => (source[range.clone()].replace('\u{ad}', ""), vec![]),
        };
        if script == Kind::Joined {
            kind.track = 0.0;
            // Letters stay joined where the format changes inside a word.
            let first = text.chars().next().unwrap_or_default();
            if script::joins(&source[..range.start], first) {
                text.insert(0, '\u{200d}');
            }
            if source[range.end..].chars().next().is_some_and(|c| script::joins(&text, c)) {
                text.push('\u{200d}');
            }
        }
        let word = self.fonts.word(kind.face, &text);
        if word.glyphs == 0 {
            return;
        }
        if script == Kind::Free {
            let places = text.char_indices().zip(text.chars().skip(1));
            let places = places.filter(|((_, a), b)| script::may_part(*a, *b));
            cuts =
                places.map(|((at, a), _)| hyphen::Cut { byte: at + a.len_utf8(), hyphen: false }).collect();
        }
        self.join(range.start, kind, script, level);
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
        // Only words with hyphens need room for one.
        let added = if cuts.iter().all(|c| !c.hyphen) && self.rare { 0.0 } else { hyphen };
        let emergency = parts.iter().any(|p| p.1 + added > room);
        if emergency {
            cuts = hyphen::anywhere(&text);
            parts = measure(&cuts);
        }
        let index = self.pieces.len();
        let last = parts.len() - 1;
        let forward = level.is_rtl() == self.left;
        let piece = Piece { word: word.clone(), kind, marks, script, level, note: None };
        let give = piece.give();
        self.pieces.push(piece);
        for (i, (range, width, signs)) in parts.into_iter().enumerate() {
            let hang = match script {
                Kind::Free => free_hang(&text, &range, &word, em),
                _ if !forward => (0.0, 0.0),
                _ => (
                    if i == 0 && !self.setting.flush { word.hang.0 * em } else { 0.0 },
                    if i == last { word.hang.1 * em } else { 0.0 },
                ),
            };
            let (stretch, shrink) = (give.0 * signs, give.1 * signs);
            self.push(Item::Box { width, stretch, shrink, hang }, Source::Word(index, range));
            if let Some(cut) = cuts.get(i) {
                let width = if cut.hyphen { hyphen } else { 0.0 };
                self.push(Item::Cut { width, hyphen: cut.hyphen, emergency }, Source::Nothing);
            }
        }
    }

    /// What stands between the piece before and the one that starts at a byte, if there is no space.
    fn join(&mut self, at: usize, kind: Type, script: Kind, level: Level) {
        if !matches!(self.items.last(), Some(Item::Box { .. })) {
            return;
        }
        let before = self.para.text[..at].trim_end_matches(NOTE).chars().next_back();
        let next = self.para.text[at..].chars().next();
        let neighbour = self.pieces.iter().rev().find(|p| p.note.is_none());
        let free = script == Kind::Free || neighbour.is_some_and(|p| p.script == Kind::Free);
        let (Some(a), Some(b), true) = (before, next, free) else {
            return self.push(Item::Seam, Source::Nothing);
        };
        let breaks = script::may_part(a, b);
        if script::wants_air(a, b) {
            let (width, give) = (AIR.0 * kind.size, AIR.1 * kind.size);
            let item = Item::Space { width, stretch: give, shrink: give, breaks };
            self.push(item, Source::Space(Gap { width, gives: give / SPACE.0, level, air: true }));
        } else if breaks {
            self.push(Item::Cut { width: 0.0, hyphen: false, emergency: false }, Source::Nothing);
        } else {
            self.push(Item::Seam, Source::Nothing);
        }
    }

    fn line(&self, range: Range<usize>, number: usize) -> Line {
        let divided = matches!(self.items.get(range.end), Some(Item::Cut { hyphen: true, .. }));
        let last = matches!(self.items.get(range.end), None | Some(Item::End));

        // Parts of one word that stay together are joined again, then every word is measured anew.
        let mut parts: Vec<Part> = vec![];
        for i in range {
            match &self.sources[i] {
                Source::Word(piece, bytes) => match parts.last_mut() {
                    Some(p) if p.piece == *piece => p.bytes.end = bytes.end,
                    _ => parts.push(Part { piece: *piece, bytes: bytes.clone(), gap: None }),
                },
                Source::Space(gap) => {
                    if let Some(p) = parts.last_mut() {
                        p.gap = Some(*gap);
                    }
                }
                Source::Nothing => {}
            }
        }
        if let Some(p) = parts.last_mut() {
            p.gap = None;
        }
        let count = parts.len();
        let words: Vec<Rc<Word>> = parts
            .iter()
            .enumerate()
            .map(|(i, part)| {
                let p = &self.pieces[part.piece];
                let hyphen = divided && i + 1 == count;
                if !hyphen && part.bytes == (0..p.word.text.len()) {
                    return p.word.clone();
                }
                let mut text = p.word.text[part.bytes.clone()].to_string();
                if hyphen {
                    text.push('-');
                }
                self.fonts.word(p.kind.face, &text)
            })
            .collect();

        let justify = self.setting.goal == Goal::Justify;
        let piece = |i: usize| &self.pieces[parts[i].piece];
        // Only what stands at the edge can stand out.
        let edge = |i: usize| if piece(i).level.is_rtl() == self.left { piece(i).kind.size } else { 0.0 };
        let flush = self.setting.flush && count > 0 && piece(0).script != Kind::Free;
        let hang = match count {
            0 => (0.0, 0.0),
            n if justify || self.setting.align != Align::Center => (
                if number > 0 && !flush { words[0].hang.0 * edge(0) } else { 0.0 },
                words[n - 1].hang.1 * edge(n - 1),
            ),
            _ => (0.0, 0.0),
        };
        let mut natural = -hang.0 - hang.1;
        // Together, how much the spaces and the letters can give way.
        let (mut spaces, mut letters, mut squeezed) = (0.0, 0.0, 0.0);
        let mut free = false;
        // The room after the last character of a Chinese line would show.
        let signs = |i: usize, w: &Word| {
            w.glyphs.saturating_sub(usize::from(piece(i).script == Kind::Free && i + 1 == count))
        };
        for (i, (part, w)) in parts.iter().zip(&words).enumerate() {
            let kind = piece(i).kind;
            natural +=
                (w.width + w.glyphs as f32 * kind.track) * kind.size + part.gap.map_or(0.0, |g| g.width);
            let give = piece(i).give();
            let signs = signs(i, w);
            letters += signs as f32 * kind.size * (give.0 / LETTER.0);
            squeezed += signs as f32 * kind.size * (give.1 / LETTER.1);
            spaces += part.gap.map_or(0.0, |g| g.gives);
            free |= piece(i).script == Kind::Free;
        }

        // What every space and every letter gets in addition, in em.
        let room = self.setting.room.line(number);
        let spare = room - natural;
        let (mut space, mut letter) = (0.0, 0.0);
        if spare < 0.0 && justify {
            let ratio = (spare / (spaces * SPACE.1 + squeezed * LETTER.1).max(0.001)).max(-1.5);
            (space, letter) = (ratio * SPACE.1, ratio * LETTER.1);
        } else if justify && !last {
            let ratio = spare / (spaces * SPACE.0 + letters * LETTER.0).max(0.001);
            if free {
                // Characters move apart as far as they must.
                let ratio = if ratio > WIDEST_SPACE / FREE_LETTER.0 { 1.0 } else { ratio };
                (space, letter) = (ratio * SPACE.0, ratio * LETTER.0);
            } else {
                letter = ratio.min(1.0) * LETTER.0;
                space = if spaces > 0.0 { (spare - letters * letter) / spaces } else { 0.0 };
                if space > WIDEST_SPACE {
                    (space, letter) = (SPACE.0, 0.0);
                }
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
        let mut spaced = false;
        for (i, is_gap) in self.places(&parts) {
            let p = piece(i);
            if is_gap {
                let gap = parts[i].gap.map_or((0.0, true), |g| (g.width + space * g.gives, g.air));
                x += gap.0;
                spaced = !gap.1;
                continue;
            }
            let word = &words[i];
            let give = if spare < 0.0 { p.give().1 / LETTER.1 } else { p.give().0 / LETTER.0 };
            let track = (p.kind.track + letter * give) * p.kind.size;
            let width = word.width * p.kind.size + signs(i, word) as f32 * track;
            let rise = if p.note.is_some() { p.kind.size / NOTE_SIZE * NOTE_RISE } else { 0.0 };
            spans.push(Span {
                word: word.clone(),
                kind: p.kind,
                x,
                width,
                track,
                rise,
                spaced,
                marks: p.marks,
            });
            x += width;
            spaced = false;
        }
        let notes = parts.iter().filter_map(|p| self.pieces[p.piece].note).collect();
        let line = Line { spans, divided, notes, left: self.left };
        if self.left == self.fonts.language().rtl() {
            return line;
        }
        let width = if self.setting.room.width < f32::MAX { self.setting.room.width } else { line.end() };
        line.turned(width)
    }

    /// The parts of a line and the gaps after them (`true`) as they follow each other on paper.
    fn places(&self, parts: &[Part]) -> Vec<(usize, bool)> {
        let mut out = Vec::with_capacity(parts.len() * 2);
        for (i, p) in parts.iter().enumerate() {
            out.push((i, false));
            if p.gap.is_some() {
                out.push((i, true));
            }
        }
        if self.levels.is_none() {
            return out;
        }
        let level = |(i, is_gap): &(usize, bool)| match parts[*i].gap {
            Some(gap) if *is_gap => gap.level,
            _ => self.pieces[parts[*i].piece].level,
        };
        let levels: Vec<Level> = out.iter().map(level).collect();
        bidi::order(&levels, self.left).into_iter().map(|i| out[i]).collect()
    }
}

/// A piece on a line, or what is left of it there.
struct Part {
    piece: usize,
    bytes: Range<usize>,
    /// The space after it.
    gap: Option<Gap>,
}

#[derive(Clone, Copy)]
struct Gap {
    width: f32,
    /// How much of the room to spare it takes, compared to others. In points.
    gives: f32,
    level: Level,
    air: bool,
}

/// Brackets and full stops have an empty half, which stands out into the margin.
fn free_hang(text: &str, part: &Range<usize>, word: &Word, em: f32) -> (f32, f32) {
    if word.runs.iter().any(|r| r.face.is_none()) {
        return (0.0, 0.0);
    }
    let first = text[part.clone()].chars().next().map_or(0.0, fonts::hang_before);
    let end = text[part.clone()].chars().next_back();
    let next = text[part.end..].chars().next();
    // Between two signs the empty half is gone already.
    let squeezed = end.zip(next).is_some_and(|(a, b)| script::squeezes(a, b));
    let last = if squeezed { 0.0 } else { end.map_or(0.0, fonts::hang_after) };
    (first * em, last * em)
}

#[cfg(test)]
mod tests;
