//! A word list as a minimal automaton that is read in place.
//!
//! The file starts with `b"LDW1"`, the number of labels, the labels (u32 each, little endian)
//! and the address of the first node (u32). A node is a list of edges. An edge is one byte
//! (bits 0-4 label, 5 last edge of the node, 6 a word ends here, 7 the target follows directly),
//! then the label if it is above 30 (bits hold 31), then the address of the target in 1 to 4
//! bytes unless bit 7 is set. Address 0 is the end. `tools/dict` writes these files.
//!
//! What is read behind the end of the file is an empty node, so that a wrong file finds no words
//! and does no harm.

use std::borrow::Cow;

pub struct Dawg {
    data: Cow<'static, [u8]>,
    labels: usize,
    ascii: [u8; 128],
}

/// A place in the automaton; `END` has no edges.
pub type Node = u32;
pub const END: Node = 0;
const NO_LABEL: u8 = u8::MAX;
const HEAD: usize = 5;
/// The bit of the last edge of a node.
const LAST: u8 = 32;

#[derive(Clone, Copy)]
pub struct Edge {
    label: u8,
    /// A word ends with this letter.
    pub word: bool,
    pub to: Node,
}

pub struct Edges<'a> {
    dawg: &'a Dawg,
    at: usize,
}

impl Dawg {
    /// None if this is no such file.
    pub fn new(data: impl Into<Cow<'static, [u8]>>) -> Option<Self> {
        let data = data.into();
        let labels = *data.strip_prefix(b"LDW1")?.first()? as usize;
        let mut dawg = Self { data, labels, ascii: [NO_LABEL; 128] };
        for i in 0..dawg.labels {
            let letter = dawg.letter_at(i) as usize;
            if let Some(slot) = dawg.ascii.get_mut(letter) {
                *slot = i as u8;
            }
        }
        Some(dawg)
    }

    pub fn size(&self) -> usize {
        self.data.len()
    }

    fn byte(&self, at: usize) -> u8 {
        self.data.get(at).copied().unwrap_or(LAST)
    }
    fn u32_at(&self, at: usize) -> u32 {
        u32::from_le_bytes([0, 1, 2, 3].map(|i| self.byte(at + i)))
    }

    fn letter_at(&self, label: usize) -> u32 {
        self.u32_at(HEAD + 4 * label)
    }

    pub fn root(&self) -> Node {
        self.u32_at(HEAD + 4 * self.labels)
    }

    fn label(&self, c: char) -> u8 {
        match self.ascii.get(c as usize) {
            Some(&label) => label,
            None => (0..self.labels).find(|&i| self.letter_at(i) == c as u32).map_or(NO_LABEL, |i| i as u8),
        }
    }

    pub fn letter(&self, edge: Edge) -> char {
        char::from_u32(self.letter_at(edge.label as usize)).unwrap_or('\0')
    }

    pub fn edges(&self, node: Node) -> Edges<'_> {
        Edges { dawg: self, at: node as usize }
    }

    pub fn step(&self, node: Node, c: char) -> Option<Edge> {
        let label = self.label(c);
        self.edges(node).find(|e| e.label == label)
    }

    /// Follows the letters from a node; the last edge tells whether a word ends there.
    pub fn walk(&self, node: Node, letters: impl IntoIterator<Item = char>) -> Option<Edge> {
        let mut edge = None;
        let mut at = node;
        for c in letters {
            let next = self.step(at, c)?;
            at = next.to;
            edge = Some(next);
        }
        edge
    }
}

impl Iterator for Edges<'_> {
    type Item = Edge;

    fn next(&mut self) -> Option<Edge> {
        if self.at == END as usize {
            return None;
        }
        let mut next = || {
            let byte = self.dawg.byte(self.at);
            self.at += 1;
            byte
        };
        let head = next();
        let mut label = head & 31;
        if label == 31 {
            label = next();
        }
        let to = if head & 128 != 0 {
            self.at
        } else {
            let (first, more) = match next() {
                first @ 0..0x80 => (first, 0),
                first @ 0x80..0xa0 => (first - 0x80, 1),
                0xff => (0, 3),
                first => (first - 0xa0, 2),
            };
            (0..more).fold(first as usize, |to, _| to << 8 | next() as usize)
        };
        if head & LAST != 0 {
            self.at = END as usize;
        }
        Some(Edge { label, word: head & 64 != 0, to: to as Node })
    }
}
