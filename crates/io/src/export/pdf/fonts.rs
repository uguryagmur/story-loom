//! The fonts of the book, and words turned into glyphs.

use super::hyphen;
use harfrust::{Buffer, BufferFlags, Direction, Feature, Script, ShapeOptions, ShapePlan, ShaperFont, Tag};
use krilla::text::GlyphId;
use loom_core::Language;
use std::{cell::RefCell, collections::HashMap, ops::Range, rc::Rc};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    Garamond,
    Literata,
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
}

impl Face {
    pub const fn new(family: Family) -> Self {
        Self { family, bold: false, italic: false, caps: Caps::None }
    }
    fn index(self) -> usize {
        (self.family as usize) * 4 + usize::from(self.bold) * 2 + usize::from(self.italic)
    }
    fn other_family(self) -> Self {
        let family = match self.family {
            Family::Garamond => Family::Literata,
            Family::Literata => Family::Garamond,
        };
        Self { family, ..self }
    }
}

/// A glyph with its measures in em.
#[derive(Clone, Debug)]
pub struct Glyph {
    pub id: u32,
    /// The bytes of the word it stands for.
    pub text: Range<u32>,
    pub advance: f32,
    pub dx: f32,
    pub dy: f32,
}

impl krilla::text::Glyph for Glyph {
    fn glyph_id(&self) -> GlyphId {
        GlyphId::new(self.id)
    }
    fn text_range(&self) -> Range<usize> {
        self.text.start as usize..self.text.end as usize
    }
    fn x_advance(&self, size: f32) -> f32 {
        self.advance * size
    }
    fn x_offset(&self, size: f32) -> f32 {
        self.dx * size
    }
    fn y_offset(&self, size: f32) -> f32 {
        self.dy * size
    }
    fn y_advance(&self, _: f32) -> f32 {
        0.0
    }
    fn location(&self) -> Option<krilla::surface::Location> {
        None
    }
}

/// Glyphs of one font.
#[derive(Clone, Debug)]
pub struct Run {
    /// `None` when no font has the character; an empty box is drawn instead.
    pub face: Option<Face>,
    pub glyphs: Vec<Glyph>,
}

/// Letters without a space between them, all in one style. Measures are in em.
#[derive(Clone, Debug, Default)]
pub struct Word {
    pub text: String,
    pub runs: Vec<Run>,
    pub width: f32,
    pub glyphs: usize,
    /// How far the first and last sign may stand out into the margin.
    pub hang: (f32, f32),
}

impl Word {
    /// The signs no font has, drawn as empty boxes.
    pub fn boxes(&self) -> Vec<&str> {
        let missing = self.runs.iter().filter(|r| r.face.is_none()).flat_map(|r| &r.glyphs);
        missing.map(|g| &self.text[g.text.start as usize..g.text.end as usize]).collect()
    }
    /// The width of the text before each of the given bytes, which must be in order. Ligatures
    /// count in proportion.
    pub fn widths_to(&self, bytes: impl Iterator<Item = usize>) -> Vec<f32> {
        let mut glyphs = self.runs.iter().flat_map(|r| &r.glyphs).peekable();
        let mut x = 0.0;
        bytes
            .map(|byte| {
                while let Some(g) = glyphs.next_if(|g| g.text.end as usize <= byte) {
                    x += g.advance;
                }
                let part = glyphs.peek().map_or(0.0, |g| {
                    let (start, end) = (g.text.start as usize, g.text.end as usize);
                    g.advance * byte.saturating_sub(start) as f32 / (end - start).max(1) as f32
                });
                x + part
            })
            .collect()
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
}

pub struct Fonts {
    language: Language,
    tag: Option<harfrust::Language>,
    loaded: Vec<Loaded>,
    plans: RefCell<HashMap<Face, Rc<Plan>>>,
    words: RefCell<HashMap<Face, HashMap<String, Rc<Word>>>>,
    buffer: RefCell<Buffer>,
}

const BOX_WIDTH: f32 = 0.6;
const FILES: [&[u8]; 4] = [
    include_bytes!("../../../../../assets/fonts/EBGaramond.ttf"),
    include_bytes!("../../../../../assets/fonts/EBGaramond-Italic.ttf"),
    include_bytes!("../../../../../assets/fonts/Literata.ttf"),
    include_bytes!("../../../../../assets/fonts/Literata-Italic.ttf"),
];

impl Fonts {
    /// `None` only if the fonts built into the program are damaged.
    pub fn new(language: Language) -> Option<Self> {
        let mut loaded = vec![];
        for (family, cap_height) in [(0, 0.65), (2, 0.701)] {
            for weight in [400.0, 700.0] {
                for italic in 0..2 {
                    let data = FILES[family + italic];
                    let shape = harfrust::Font::new(data, 0)?
                        .instance_builder()
                        .variations([(Tag::new(b"wght"), weight)])
                        .build();
                    let axis = krilla::text::Tag::new(b"wght");
                    let pdf = krilla::text::Font::new_variable(data.into(), 0, &[(axis, weight)])?;
                    let space_glyph = shape.charmap().map_unicode(' ')?;
                    let space = ShaperFont::new(&shape).glyph_h_advance(space_glyph) as f32;
                    let metrics = Metrics {
                        cap_height,
                        space: space / f32::from(shape.units_per_em()),
                        space_glyph: space_glyph.to_u32(),
                    };
                    loaded.push(Loaded { pdf, shape, metrics });
                }
            }
        }
        let tag = if language == Language::Turkish { "tr" } else { "en" };
        Some(Self {
            language,
            tag: harfrust::Language::new(tag),
            loaded,
            plans: RefCell::default(),
            words: RefCell::default(),
            buffer: RefCell::new(Buffer::new()),
        })
    }

    pub fn language(&self) -> Language {
        self.language
    }
    pub fn metrics(&self, face: Face) -> &Metrics {
        &self.loaded[face.index()].metrics
    }
    pub fn pdf_font(&self, face: Face) -> krilla::text::Font {
        self.loaded[face.index()].pdf.clone()
    }

    pub fn word(&self, face: Face, text: &str) -> Rc<Word> {
        if let Some(w) = self.words.borrow().get(&face).and_then(|m| m.get(text)) {
            return w.clone();
        }
        let word = Rc::new(self.build(face, text));
        self.words.borrow_mut().entry(face).or_default().insert(text.into(), word.clone());
        word
    }

    fn build(&self, mut face: Face, text: &str) -> Word {
        // The small 1 of the fonts looks like the Roman number I.
        if !text.contains(char::is_alphabetic) {
            face.caps = Caps::None;
        }
        let mut runs = vec![];
        let glyphs = self.shape(face, text, 0);
        if glyphs.iter().all(|g| g.id != 0) {
            runs.push(Run { face: Some(face), glyphs });
        } else {
            for (range, face) in self.split_by_font(face, text) {
                let start = range.start;
                let glyphs = match face {
                    Some(f) => self.shape(f, &text[range], start),
                    None => text[range]
                        .grapheme_indices(true)
                        .map(|(at, g)| Glyph {
                            id: 0,
                            text: (start + at) as u32..(start + at + g.len()) as u32,
                            advance: BOX_WIDTH,
                            dx: 0.0,
                            dy: 0.0,
                        })
                        .collect(),
                };
                runs.push(Run { face, glyphs });
            }
        }
        let all = || runs.iter().flat_map(|r| &r.glyphs);
        let advance = |g: Option<&Glyph>| g.map_or(0.0, |g| g.advance);
        let first = text.chars().next().map_or(0.0, hang_before) * advance(all().next());
        let last = text.chars().next_back().map_or(0.0, hang_after) * advance(all().last());
        let (width, count) = (all().map(|g| g.advance).sum(), all().count());
        Word { text: text.into(), width, glyphs: count, hang: (first, last), runs }
    }

    /// Stretches of text with the first font that has their characters.
    fn split_by_font(&self, face: Face, text: &str) -> Vec<(Range<usize>, Option<Face>)> {
        let mut out: Vec<(Range<usize>, Option<Face>)> = vec![];
        for (at, g) in text.grapheme_indices(true) {
            let mut visible = g.chars().filter(|c| !is_invisible(*c)).peekable();
            if visible.peek().is_none() {
                continue;
            }
            let has = |f: &Face| {
                let map = self.loaded[f.index()].shape.charmap();
                g.chars().filter(|c| !is_invisible(*c)).all(|c| map.map_unicode(c).is_some())
            };
            let found = [face, face.other_family()].into_iter().find(has);
            match out.last_mut() {
                Some((range, f)) if *f == found && range.end == at => range.end += g.len(),
                _ => out.push((at..at + g.len(), found)),
            }
        }
        out
    }

    fn plan(&self, face: Face) -> Rc<Plan> {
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
            if self.language == Language::Turkish {
                // The dot of i must stay visible after f.
                features.push(Feature::new(Tag::new(b"liga"), 0, ..));
            }
            let font = &self.loaded[face.index()].shape;
            let latin = Some(Script::LATIN);
            let tag = self.tag(face);
            let plan = ShapePlan::new(font, Direction::LeftToRight, latin, tag.as_ref(), &features);
            Rc::new((features, plan))
        };
        self.plans.borrow_mut().entry(face).or_insert_with(make).clone()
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
        self.shape(Face { caps: Caps::All, ..face }, "İ", 0).first().map(|g| g.id)
    }

    fn shape(&self, face: Face, text: &str, offset: usize) -> Vec<Glyph> {
        let dotted = if text.contains('i') { self.dotted(face) } else { None };
        let plan = self.plan(face);
        let font = &self.loaded[face.index()].shape;
        let em = f32::from(font.units_per_em());
        let mut buffer = self.buffer.borrow_mut();
        buffer.reset();
        buffer.push_str(text);
        buffer.set_direction(Direction::LeftToRight);
        let latin = Some(Script::LATIN);
        buffer.set_script(latin);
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
            let next = infos[i..].iter().map(|n| n.cluster as usize).find(|c| *c > start);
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

/// Joiners, variation selectors and control characters: nothing to print.
fn is_invisible(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{2069}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{e0000}'..='\u{e01ef}')
}

fn hang_before(c: char) -> f32 {
    match c {
        '“' | '‘' | '"' | '\'' | '«' | '‹' | '„' => 0.5,
        _ => 0.0,
    }
}
fn hang_after(c: char) -> f32 {
    match c {
        '.' | ',' | '”' | '’' | '"' | '\'' => 0.6,
        c if hyphen::is_dash(c) && c < '–' => 0.5,
        ':' | ';' | '»' | '›' => 0.3,
        '–' | '—' | '…' | '!' | '?' => 0.15,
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
            let en = Fonts::new(Language::EnglishUs).unwrap();
            assert_eq!(en.word(face, "fikir").glyphs, 4);
            let tr = Fonts::new(Language::Turkish).unwrap();
            for word in ["fikir", "afişi", "kafile", "ofis"] {
                assert_eq!(tr.word(face, word).glyphs, word.chars().count(), "{word}");
            }
        }
    }

    #[test]
    fn every_turkish_letter_has_a_glyph_in_every_style() {
        let fonts = Fonts::new(Language::Turkish).unwrap();
        for family in [Family::Garamond, Family::Literata] {
            for (bold, italic) in [(false, false), (false, true), (true, false), (true, true)] {
                for caps in [Caps::None, Caps::Small, Caps::All] {
                    let face = Face { family, bold, italic, caps };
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
        let fonts = Fonts::new(Language::Turkish).unwrap();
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
        let fonts = Fonts::new(Language::EnglishUs).unwrap();
        let face = Face { caps: Caps::All, ..PLAIN };
        assert_eq!(fonts.word(face, "1:").runs[0].glyphs[0].id, fonts.word(PLAIN, "1:").runs[0].glyphs[0].id);
    }

    #[test]
    fn unknown_characters_become_one_box_each() {
        let fonts = Fonts::new(Language::EnglishUs).unwrap();
        let w = fonts.word(PLAIN, "a👩‍👩‍👧👍🏽b\u{200d}");
        let faces: Vec<_> = w.runs.iter().map(|r| (r.face.is_some(), r.glyphs.len())).collect();
        assert_eq!(faces, [(true, 1), (false, 2), (true, 1)]);
        assert!(fonts.word(PLAIN, "\u{200d}\u{fe0f}").runs.iter().all(|r| r.glyphs.is_empty()));
        assert_eq!(fonts.word(PLAIN, "⁂").runs[0].face.unwrap().family, Family::Literata);
    }

    #[test]
    fn a_part_of_a_word_has_a_part_of_its_width() {
        let fonts = Fonts::new(Language::EnglishUs).unwrap();
        let w = fonts.word(PLAIN, "office");
        let x = w.widths_to([0, 2, 3, 4, 6].into_iter());
        assert_eq!(x[0], 0.0);
        assert!((x[4] - w.width).abs() < 1e-5);
        assert!(x.is_sorted_by(|a, b| a < b));
    }
}
