//! Words in their places on a line.

use super::{
    breaks::Goal,
    fonts::{Caps, Face, Fonts},
    para::{self, Setting},
    word::Word,
};
use loom_core::{Align, Para, Style as Marks};
use std::rc::Rc;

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
    pub fn marked(self, marks: Marks) -> Self {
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
    /// Above the base line, for the numbers of footnotes.
    pub rise: f32,
    /// There is a space between the span before it and this one.
    pub spaced: bool,
    pub marks: Marks,
}

impl Span {
    pub fn underlined(&self) -> bool {
        self.marks.has(Marks::UNDERLINE)
    }
    pub fn struck(&self) -> bool {
        self.marks.has(Marks::STRIKE)
    }
}

/// The spans stand in the order of their places, which are counted from the side where the book
/// starts to read: in an Arabic book from the right.
#[derive(Clone, Debug, Default)]
pub struct Line {
    pub spans: Vec<Span>,
    /// Ends inside a word.
    pub divided: bool,
    /// The numbers of the footnotes with their signs on this line.
    pub notes: Vec<usize>,
    /// Read from right to left.
    pub left: bool,
}

impl Line {
    /// A single line at its natural width, starting at 0.
    pub fn single(fonts: &Fonts, kind: Type, text: &str) -> Self {
        let setting = Setting::new(kind, f32::MAX, Goal::Ragged, Align::Left);
        para::set(fonts, &Para::plain(text), &setting).into_iter().next().unwrap_or_default()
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
    /// The same line with its places counted from the other side.
    pub fn turned(mut self, width: f32) -> Self {
        for s in &mut self.spans {
            s.x = width - s.x - s.width;
        }
        let spaced: Vec<bool> = self.spans.iter().skip(1).rev().map(|s| s.spaced).collect();
        self.spans.reverse();
        for (s, spaced) in self.spans.iter_mut().zip([false].into_iter().chain(spaced)) {
            s.spaced = spaced;
        }
        self
    }
}
