//! The fonts of the book, and words turned into glyphs.

use super::{
    hyphen,
    script::{self, Kind},
    word::{Glyph, Run, Word},
};
use crate::FontFile;
use harfrust::{Buffer, BufferFlags, Direction, Feature, Script, ShapeOptions, ShapePlan, ShaperFont, Tag};
use loom_core::{Language, lang};
use std::{
    cell::{OnceCell, RefCell},
    collections::HashMap,
    ops::Range,
    rc::Rc,
};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    Garamond,
    Literata,
    Naskh,
    Devanagari,
    /// A font of the computer, by its number in the list the program was given.
    System(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Caps {
    None,
    /// Small letters become small capitals.
    Small,
    /// Capitals become small capitals as well.
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Face {
    pub family: Family,
    pub bold: bool,
    pub italic: bool,
    pub caps: Caps,
    /// Set from right to left.
    pub left: bool,
}

impl Face {
    pub const fn new(family: Family) -> Self {
        Self { family, bold: false, italic: false, caps: Caps::None, left: false }
    }
    fn index(self) -> usize {
        let family = match self.family {
            Family::Garamond => 0,
            Family::Literata => 1,
            Family::Naskh => 2,
            Family::Devanagari => 3,
            Family::System(n) => 4 + usize::from(n),
        };
        family * 4 + usize::from(self.bold) * 2 + usize::from(self.italic)
    }
    fn has_italics(self) -> bool {
        matches!(self.family, Family::Garamond | Family::Literata)
    }
    /// The same style in another family. Only Latin, Greek and Cyrillic letters have italics and
    /// small capitals.
    fn with(self, family: Family) -> Self {
        let other = Self { family, ..self };
        if other.has_italics() { other } else { Self { italic: false, caps: Caps::None, ..other } }
    }
    fn other_family(self) -> Self {
        let family = if self.family == Family::Garamond { Family::Literata } else { Family::Garamond };
        Self { family, ..self }
    }
}

pub struct Metrics {
    pub cap_height: f32,
    pub space: f32,
    pub space_glyph: u32,
}

type Plan = (Vec<Feature>, ShapePlan);

struct Loaded {
    pdf: krilla::text::Font,
    shape: harfrust::Font,
    metrics: Metrics,
    /// Bold, but the font has only one weight: the letters are drawn with an outline.
    outlined: bool,
}

impl Loaded {
    fn new(data: &'static [u8], index: u32, bold: bool, cap_height: f32) -> Option<Self> {
        let font = harfrust::Font::new(data, index)?;
        let varies = font.axes().iter().any(|a| a.tag() == Tag::new(b"wght"));
        let weight = if bold { 700.0 } else { 400.0 };
        let shape = font.instance_builder().variations([(Tag::new(b"wght"), weight)]).build();
        let axis = (krilla::text::Tag::new(b"wght"), weight);
        let axes = if varies { &[axis][..] } else { &[] };
        let pdf = krilla::text::Font::new_variable(data.into(), index, axes)?;
        let space_glyph = shape.charmap().map_unicode(' ')?;
        let space = ShaperFont::new(&shape).glyph_h_advance(space_glyph) as f32;
        let metrics = Metrics {
            cap_height,
            space: space / f32::from(shape.units_per_em()),
            space_glyph: space_glyph.to_u32(),
        };
        Some(Self { pdf, shape, metrics, outlined: bold && !varies })
    }
}

pub struct Fonts {
    language: Language,
    tag: Option<harfrust::Language>,
    files: Vec<FontFile>,
    /// The fonts of the computer, the best first: for the language of the book, and for kana and
    /// Korean anywhere.
    chosen: [Vec<Family>; 3],
    /// Garamond and Literata.
    latin: Vec<Loaded>,
    /// All others, read when a letter needs them.
    others: Vec<OnceCell<Option<Loaded>>>,
    plans: RefCell<HashMap<(Face, Script), Rc<Plan>>>,
    words: RefCell<HashMap<Face, HashMap<String, Rc<Word>>>>,
    buffer: RefCell<Buffer>,
}

const BOX_WIDTH: f32 = 0.6;
/// Capitals this size stand in for small capitals a font does not have.
const MADE_CAPS: f32 = 0.68;
const LATIN: [&[u8]; 4] = [
    include_bytes!("../../../../../assets/fonts/EBGaramond.ttf"),
    include_bytes!("../../../../../assets/fonts/EBGaramond-Italic.ttf"),
    include_bytes!("../../../../../assets/fonts/Literata.ttf"),
    include_bytes!("../../../../../assets/fonts/Literata-Italic.ttf"),
];
const NASKH: &[u8] = include_bytes!("../../../../../assets/fonts/NotoNaskhArabic.ttf");
const DEVANAGARI: &[u8] = include_bytes!("../../../../../assets/fonts/NotoSerifDevanagari.ttf");

impl Fonts {
    /// `None` only if the fonts built into the program are damaged.
    pub fn new(language: Language, files: &[FontFile]) -> Option<Self> {
        let mut latin = vec![];
        for (family, cap_height) in [(0, 0.65), (2, 0.701)] {
            for bold in [false, true] {
                for italic in 0..2 {
                    latin.push(Loaded::new(LATIN[family + italic], 0, bold, cap_height)?);
                }
            }
        }
        // More than a few fonts are of no use, and their numbers must fit into a byte.
        let files: Vec<FontFile> = files.iter().take(64).copied().collect();
        let best = |script: loom_core::Script| {
            let mut order: Vec<usize> = (0..files.len()).collect();
            order.sort_by_key(|&i| (files[i].script != script, !files[i].serif));
            order.into_iter().map(|i| Family::System(i as u8)).collect()
        };
        let chosen = [language.script(), loom_core::Script::Japanese, loom_core::Script::Hangul].map(best);
        let tag = if language == Language::Chinese { "zh-Hans" } else { language.code() };
        Some(Self {
            language,
            tag: harfrust::Language::new(tag),
            others: (0..(2 + files.len()) * 4).map(|_| OnceCell::new()).collect(),
            files,
            chosen,
            latin,
            plans: RefCell::default(),
            words: RefCell::default(),
            buffer: RefCell::new(Buffer::new()),
        })
    }

    pub fn language(&self) -> Language {
        self.language
    }
    /// `None` if a font of the computer is damaged.
    fn loaded(&self, face: Face) -> Option<&Loaded> {
        let at = face.index();
        if at < self.latin.len() {
            return Some(&self.latin[at]);
        }
        let load = || match face.family {
            Family::Naskh => Loaded::new(NASKH, 0, face.bold, 0.7),
            Family::Devanagari => Loaded::new(DEVANAGARI, 0, face.bold, 0.7),
            Family::System(n) => {
                let file = self.files.get(usize::from(n))?;
                Loaded::new(file.bytes, file.index, face.bold, 0.7)
            }
            Family::Garamond | Family::Literata => None,
        };
        self.others.get(at - self.latin.len())?.get_or_init(load).as_ref()
    }
    /// For a face that is in a [`Run`], and so is known to work.
    fn sure(&self, face: Face) -> &Loaded {
        self.loaded(face).unwrap_or(&self.latin[0])
    }
    pub fn metrics(&self, face: Face) -> &Metrics {
        &self.sure(face).metrics
    }
    pub fn pdf_font(&self, face: Face) -> krilla::text::Font {
        self.sure(face).pdf.clone()
    }
    pub fn is_outlined(&self, face: Face) -> bool {
        self.sure(face).outlined
    }
    /// Room between two words, in em.
    pub fn space(&self, face: Face) -> f32 {
        let family = match self.language {
            Language::Arabic => Family::Naskh,
            Language::Hindi => Family::Devanagari,
            _ => return self.metrics(face).space,
        };
        self.metrics(face.with(family)).space
    }
    /// The same number of points looks larger in some scripts than in others.
    pub fn scale(&self, family: Family) -> f32 {
        let wide = matches!(script::main_script(self.language), Some(Script::HAN | Script::HANGUL));
        match family {
            Family::System(_) if !wide => 0.9,
            Family::Garamond if wide => 1.12,
            Family::Garamond if self.language.rtl() || self.language == Language::Hindi => 1.05,
            _ => 1.0,
        }
    }

    pub fn word(&self, face: Face, text: &str) -> Rc<Word> {
        if let Some(w) = self.words.borrow().get(&face).and_then(|m| m.get(text)) {
            return w.clone();
        }
        let word = Rc::new(self.build(face, text));
        self.words.borrow_mut().entry(face).or_default().insert(text.into(), word.clone());
        word
    }

    /// The signs of a word that no font has.
    pub fn missing(&self, face: Face, word: &str) -> Vec<String> {
        // A look into the fonts is enough for nearly every word.
        if self.split_by_font(face, word).iter().all(|part| part.1.is_some()) {
            return vec![];
        }
        self.word(face, word).boxes().into_iter().map(Into::into).collect()
    }

    fn build(&self, mut face: Face, text: &str) -> Word {
        // The small 1 of the fonts looks like the Roman number I.
        if !text.contains(char::is_alphabetic) {
            face.caps = Caps::None;
        }
        let mut runs = vec![];
        // Greek letters start at the byte 0xCD; signs, and letters of Vietnamese, with these two.
        let latin = !face.left
            && self.scale(face.family) == 1.0
            && script::main_script(self.language).is_none()
            && text.bytes().all(|b| b < 0xcd || matches!(b, 0xe1 | 0xe2));
        let whole = latin.then(|| self.runs(face, Script::LATIN, text, 0));
        match whole.filter(|runs| runs.iter().flat_map(|r| &r.glyphs).all(|g| g.id != 0)) {
            Some(whole) => runs = whole,
            None => {
                for (range, face, script) in self.split_by_font(face, text) {
                    let start = range.start;
                    match face {
                        Some(f) => runs.append(&mut self.runs(f, script, &text[range], start)),
                        None => runs.push(empty_boxes(&text[range], start)),
                    }
                }
                if face.left {
                    runs.reverse();
                }
            }
        }
        let all = || runs.iter().flat_map(|r| &r.glyphs);
        let (mut first, mut last) = (all().next(), all().last());
        if face.left {
            (first, last) = (last, first);
        }
        let advance = |g: Option<&Glyph>| g.map_or(0.0, |g| g.advance);
        let first = text.chars().next().map_or(0.0, hang_before) * advance(first);
        let last = text.chars().next_back().map_or(0.0, hang_after) * advance(last);
        let (width, count) = (all().map(|g| g.advance).sum(), all().count());
        Word { text: text.into(), width, glyphs: count, hang: (first, last), left: face.left, runs }
    }

    /// Stretches of text with the first font that has their characters, and their script.
    fn split_by_font(&self, face: Face, text: &str) -> Vec<(Range<usize>, Option<Face>, Script)> {
        let mut out: Vec<(Range<usize>, Option<Face>, Script)> = vec![];
        let kana = text.contains(script::is_kana);
        // Signs of no script look like the letters beside them.
        let first = text.chars().find_map(script::script_of);
        let mut near = first.or(script::main_script(self.language)).unwrap_or(Script::LATIN);
        for (at, g) in text.grapheme_indices(true) {
            let mut visible = g.chars().filter(|c| !is_invisible(*c)).peekable();
            let Some(&c) = visible.peek() else { continue };
            near = script::script_of(c).unwrap_or(near);
            let [mut latin, mut far, mut wide]: [&[Family]; 3] = [&[], &[], &[]];
            let own = [face.family, face.other_family().family];
            match near {
                Script::ARABIC => far = &[Family::Naskh],
                Script::DEVANAGARI => far = &[Family::Devanagari],
                Script::HANGUL => wide = &self.chosen[2],
                Script::HAN if kana && self.language != Language::Chinese => wide = &self.chosen[1],
                Script::HAN => wide = &self.chosen[0],
                _ => {}
            }
            if c.is_ascii() || (near == Script::HANGUL && script::script_of(c).is_none()) {
                // Numbers and brackets are finer in the font of the book than in an Asian one.
                latin = if wide.is_empty() { &[] } else { &own };
            }
            let rest = [Family::Naskh, Family::Devanagari];
            let order = latin.iter().chain(far).chain(wide).chain(&own).chain(&rest).chain(&self.chosen[0]);
            let has = |f: &Face| {
                let Some(font) = self.loaded(*f) else { return false };
                let map = font.shape.charmap();
                g.chars().filter(|c| !is_invisible(*c)).all(|c| map.map_unicode(c).is_some())
            };
            // Some letters are not in a font, but it has all their parts, as for the Greek ῶ.
            let made =
                |f: &Face| f.has_italics() && self.shape(*f, near, g, 0).iter().all(|glyph| glyph.id != 0);
            let faces = order.map(|family| face.with(*family));
            let found = faces.clone().find(has).or_else(|| faces.clone().find(made));
            match out.last_mut() {
                Some((range, f, s)) if *f == found && *s == near && range.end == at => range.end += g.len(),
                _ => out.push((at..at + g.len(), found, near)),
            }
        }
        out
    }

    fn plan(&self, face: Face, script: Script) -> Rc<Plan> {
        let make = || {
            let mut tags: Vec<&[u8; 4]> = vec![];
            if face.caps != Caps::None {
                tags.push(b"smcp");
            }
            if face.caps == Caps::All {
                tags.push(b"c2sc");
            }
            let mut features: Vec<Feature> =
                tags.into_iter().map(|t| Feature::new(Tag::new(t), 1, ..)).collect();
            if self.language == Language::Turkish && face.has_italics() {
                // The dot of i must stay visible after f.
                features.push(Feature::new(Tag::new(b"liga"), 0, ..));
            }
            let font = &self.sure(face).shape;
            let tag = self.tag(face);
            let plan = ShapePlan::new(font, direction(face), Some(script), tag.as_ref(), &features);
            Rc::new((features, plan))
        };
        self.plans.borrow_mut().entry((face, script)).or_insert_with(make).clone()
    }

    fn tag(&self, face: Face) -> Option<harfrust::Language> {
        // The fonts have no small capital for the Turkish form of i; see `dotted`.
        self.tag.clone().filter(|_| !(self.language == Language::Turkish && face.caps != Caps::None))
    }

    /// The small capital İ, which stands for i in Turkish small capitals.
    fn dotted(&self, face: Face) -> Option<u32> {
        if self.language != Language::Turkish || face.caps == Caps::None {
            return None;
        }
        self.shape(Face { caps: Caps::All, ..face }, Script::LATIN, "İ", 0).first().map(|g| g.id)
    }

    /// Text of one script in a font that has it.
    fn runs(&self, face: Face, script: Script, text: &str, offset: usize) -> Vec<Run> {
        let scale = self.scale(face.family);
        let mut glyphs = self.shape(face, script, text, offset);
        if face.caps != Caps::None && self.lacks_capitals(face, &glyphs, text, offset) {
            return self.made_capitals(face, script, text, offset);
        }
        if script::kind_of(script) == Kind::Free {
            squeeze(&mut glyphs, text, offset);
        }
        if scale != 1.0 {
            scale_all(&mut glyphs, scale);
        }
        vec![Run { face: Some(face), scale, glyphs }]
    }

    /// Whether a small letter has stayed one: Garamond has small capitals only for some letters.
    fn lacks_capitals(&self, face: Face, glyphs: &[Glyph], text: &str, offset: usize) -> bool {
        let map = self.sure(face).shape.charmap();
        glyphs.iter().any(|g| {
            let mut signs = text[g.text.start as usize - offset..g.text.end as usize - offset].chars();
            signs
                .next()
                .is_some_and(|c| c.is_lowercase() && map.map_unicode(c).is_some_and(|id| id.to_u32() == g.id))
        })
    }

    /// Small capitals made of large ones.
    fn made_capitals(&self, face: Face, script: Script, text: &str, offset: usize) -> Vec<Run> {
        let plain = Face { caps: Caps::None, ..face };
        let small = |c: char| {
            c.is_lowercase()
                || (face.caps == Caps::All && c.is_alphabetic())
                || ('\u{300}'..='\u{36f}').contains(&c)
        };
        let mut out = vec![];
        let mut start = 0;
        while let Some(c) = text[start..].chars().next() {
            let kind = small(c);
            let end = text[start..].find(|c| small(c) != kind).map_or(text.len(), |n| start + n);
            // Every byte of the capitals with the letter it was made of.
            let (mut capitals, mut from) = (String::new(), vec![]);
            for (at, c) in text[start..end].char_indices() {
                let sign = c.encode_utf8(&mut [0; 4]).to_string();
                capitals += &if kind { lang::upper(self.language, &sign) } else { sign };
                from.resize(capitals.len(), at..at + c.len_utf8());
            }
            let mut glyphs = self.shape(plain, script, &capitals, 0);
            for g in &mut glyphs {
                let letters = &from[g.text.start as usize..g.text.end as usize];
                let base = offset + start;
                let (first, last) = (letters.first(), letters.last());
                g.text =
                    (base + first.map_or(0, |r| r.start)) as u32..(base + last.map_or(0, |r| r.end)) as u32;
            }
            let scale = self.scale(face.family) * if kind { MADE_CAPS } else { 1.0 };
            scale_all(&mut glyphs, scale);
            out.push(Run { face: Some(plain), scale, glyphs });
            start = end;
        }
        out
    }

    fn shape(&self, face: Face, script: Script, text: &str, offset: usize) -> Vec<Glyph> {
        let dotted = if text.contains('i') { self.dotted(face) } else { None };
        let plan = self.plan(face, script);
        let font = &self.sure(face).shape;
        let em = f32::from(font.units_per_em());
        let mut buffer = self.buffer.borrow_mut();
        buffer.reset();
        buffer.push_str(text);
        buffer.set_direction(direction(face));
        buffer.set_script(Some(script));
        buffer.set_language(self.tag(face));
        buffer.set_flags(BufferFlags::REMOVE_DEFAULT_IGNORABLES);
        let options = ShapeOptions::new().plan(Some(&plan.1)).features(&plan.0);
        if harfrust::shape(&ShaperFont::new(font), &mut buffer, options).is_err() {
            return vec![];
        }
        let infos = buffer.glyph_infos();
        let mut out: Vec<Glyph> = Vec::with_capacity(infos.len());
        for (i, (info, pos)) in infos.iter().zip(buffer.glyph_positions()).enumerate() {
            let start = info.cluster as usize;
            let after = |n: &harfrust::GlyphInfo| Some(n.cluster as usize).filter(|c| *c > start);
            let next = if face.left {
                infos[..i].iter().rev().find_map(after)
            } else {
                infos[i..].iter().find_map(after)
            };
            let end = next.unwrap_or(text.len());
            if text[start..end].chars().all(is_invisible) {
                continue;
            }
            out.push(Glyph {
                id: dotted.filter(|_| &text[start..end] == "i").unwrap_or(info.glyph_id),
                text: (offset + start) as u32..(offset + end) as u32,
                advance: pos.x_advance as f32 / em,
                dx: pos.x_offset as f32 / em,
                dy: pos.y_offset as f32 / em,
            });
        }
        out
    }
}

fn direction(face: Face) -> Direction {
    if face.left { Direction::RightToLeft } else { Direction::LeftToRight }
}

fn scale_all(glyphs: &mut [Glyph], by: f32) {
    for g in glyphs {
        (g.advance, g.dx, g.dy) = (g.advance * by, g.dx * by, g.dy * by);
    }
}

/// Two full-width signs beside each other, as in 。」, have one empty half too many.
fn squeeze(glyphs: &mut [Glyph], text: &str, offset: usize) {
    for i in 1..glyphs.len() {
        let sign = |g: &Glyph| text[g.text.start as usize - offset..].chars().next();
        let (Some(a), Some(b)) = (sign(&glyphs[i - 1]), sign(&glyphs[i])) else { continue };
        if script::squeezes(a, b) && glyphs[i - 1].advance > 0.9 {
            glyphs[i - 1].advance -= 0.5;
        }
    }
}

/// One for every sign that no font has.
fn empty_boxes(text: &str, offset: usize) -> Run {
    let glyphs = text.grapheme_indices(true).map(|(at, g)| Glyph {
        id: 0,
        text: (offset + at) as u32..(offset + at + g.len()) as u32,
        advance: BOX_WIDTH,
        dx: 0.0,
        dy: 0.0,
    });
    Run { face: None, scale: 1.0, glyphs: glyphs.collect() }
}

/// Joiners, variation selectors and control characters: nothing to print.
fn is_invisible(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{2069}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{e0000}'..='\u{e01ef}')
}

pub fn hang_before(c: char) -> f32 {
    match c {
        '“' | '‘' | '"' | '\'' | '«' | '‹' | '„' => 0.5,
        c if script::opens(c) => 0.5,
        _ => 0.0,
    }
}
pub fn hang_after(c: char) -> f32 {
    match c {
        '.' | ',' | '”' | '’' | '"' | '\'' => 0.6,
        c if hyphen::is_dash(c) && c < '–' => 0.5,
        ':' | ';' | '»' | '›' | '،' | '؛' => 0.3,
        '–' | '—' | '…' | '!' | '?' => 0.15,
        c if script::closes(c) => 0.5,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: Face = Face::new(Family::Garamond);

    #[test]
    fn fi_is_a_ligature_in_english_only() {
        for face in [PLAIN, PLAIN.other_family(), Face { italic: true, ..PLAIN }] {
            let en = Fonts::new(Language::EnglishUs, &[]).unwrap();
            assert_eq!(en.word(face, "fikir").glyphs, 4);
            let tr = Fonts::new(Language::Turkish, &[]).unwrap();
            for word in ["fikir", "afişi", "kafile", "ofis"] {
                assert_eq!(tr.word(face, word).glyphs, word.chars().count(), "{word}");
            }
        }
    }

    #[test]
    fn every_turkish_letter_has_a_glyph_in_every_style() {
        let fonts = Fonts::new(Language::Turkish, &[]).unwrap();
        for family in [Family::Garamond, Family::Literata] {
            for (bold, italic) in [(false, false), (false, true), (true, false), (true, true)] {
                for caps in [Caps::None, Caps::Small, Caps::All] {
                    let face = Face { bold, italic, caps, ..Face::new(family) };
                    let w = fonts
                        .word(face, "ABCÇDEFGĞHIİJKLMNOÖPRSŞTUÜVYZabcçdefgğhıijklmnoöprsştuüvyzâîû“”‘’—…₺");
                    assert_eq!(w.runs.len(), 1);
                    assert_eq!(w.runs[0].face, Some(face));
                }
            }
        }
    }

    #[test]
    fn small_capitals_keep_the_dot_of_i() {
        let fonts = Fonts::new(Language::Turkish, &[]).unwrap();
        for family in [Family::Garamond, Family::Literata] {
            let face = Face { caps: Caps::Small, ..Face::new(family) };
            let id = |s: &str| fonts.word(face, s).runs[0].glyphs[0].id;
            let plain = |s: &str| fonts.word(Face::new(family), s).runs[0].glyphs[0].id;
            assert_ne!(id("i"), id("ı"));
            assert_ne!(id("i"), plain("i"));
            let word = |s: &str| fonts.word(face, s).width;
            assert!((word("i") - word("ı")).abs() < 0.02);
        }
    }

    #[test]
    fn numbers_stay_large_among_small_capitals() {
        let fonts = Fonts::new(Language::EnglishUs, &[]).unwrap();
        let face = Face { caps: Caps::All, ..PLAIN };
        assert_eq!(fonts.word(face, "1:").runs[0].glyphs[0].id, fonts.word(PLAIN, "1:").runs[0].glyphs[0].id);
    }

    #[test]
    fn unknown_characters_become_one_box_each() {
        let fonts = Fonts::new(Language::EnglishUs, &[]).unwrap();
        let w = fonts.word(PLAIN, "a👩‍👩‍👧👍🏽b\u{200d}");
        let faces: Vec<_> = w.runs.iter().map(|r| (r.face.is_some(), r.glyphs.len())).collect();
        assert_eq!(faces, [(true, 1), (false, 2), (true, 1)]);
        assert!(fonts.word(PLAIN, "\u{200d}\u{fe0f}").runs.iter().all(|r| r.glyphs.is_empty()));
        assert_eq!(fonts.word(PLAIN, "⁂").runs[0].face.unwrap().family, Family::Literata);
    }

    #[test]
    fn a_part_of_a_word_has_a_part_of_its_width() {
        let fonts = Fonts::new(Language::EnglishUs, &[]).unwrap();
        let w = fonts.word(PLAIN, "office");
        let x = w.widths_to([0, 2, 3, 4, 6].into_iter());
        assert_eq!(x[0], 0.0);
        assert!((x[4] - w.width).abs() < 1e-5);
        assert!(x.is_sorted_by(|a, b| a < b));
    }
}
