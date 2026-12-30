//! One open book: the book itself, its undo history and its file.

use crate::{cx::Nav, images::Images};
use loom_core::{Book, Counts, History, store::Saver};
use loom_spell::Speller;
use std::path::PathBuf;

pub struct Session {
    pub book: Book,
    pub history: History,
    pub revision: u64,
    pub saved: u64,
    pub counts: Counts,
    pub images: Images,
    pub speller: Speller,
    pub nav: Nav,
    /// `None` only in tests and screenshots.
    pub saver: Option<Saver>,
    pub path: Option<PathBuf>,
}

impl Session {
    pub fn new(book: Book, path: Option<PathBuf>, saver: Option<Saver>) -> Self {
        let nav = Nav { node: book.scenes().first().copied(), ..Nav::default() };
        Self {
            speller: Speller::new(book.language),
            book,
            history: History::default(),
            revision: 0,
            saved: 0,
            counts: Counts::default(),
            images: Images::default(),
            nav,
            saver,
            path,
        }
    }
    pub fn unsaved(&self) -> bool {
        self.revision != self.saved
    }
}
