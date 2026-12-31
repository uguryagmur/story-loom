//! Offline spell checking.
//!
//! Turkish and English have dictionaries and rules of their own in the program ([`home`]). Those
//! of other languages come from files beside the program, which `tools/dict` makes of Hunspell
//! dictionaries ([`world`]).

mod dawg;
mod files;
mod forms;
mod grammar;
mod home;
mod letters;
mod lexicon;
mod suffix;
mod suggest;
mod words;
mod world;

pub use files::survey;
use home::Home;
use loom_core::Language;
use std::ops::Range;
use world::World;

pub struct Speller {
    lang: Language,
    dictionary: Dictionary,
}

enum Dictionary {
    Home(Box<Home>),
    World(Box<World>),
    /// There is none, or not yet: every word counts as right.
    None,
    /// Its file is missing or damaged. Every word counts as right, too.
    Broken,
}

/// Where the dictionary of a language is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// In the program: [`Speller::new`] has it at once.
    Program,
    /// In a file of this name, for [`Speller::read`].
    File(String),
    /// There is none that is free and good enough. Japanese and Chinese have none by nature.
    Nowhere,
}

pub fn place(lang: Language) -> Place {
    match lang {
        Language::Turkish | Language::EnglishUs | Language::EnglishUk => Place::Program,
        Language::Japanese | Language::Chinese => Place::Nowhere,
        _ => Place::File(format!("{}.dawg.gz", lang.code())),
    }
}

impl Speller {
    /// Without the dictionary if that is in a file; then all words count as right.
    pub fn new(lang: Language) -> Self {
        let dictionary = match place(lang) {
            Place::Program => Dictionary::Home(Box::new(Home::new(lang))),
            _ => Dictionary::None,
        };
        Self { lang, dictionary }
    }

    /// Unpacks the file of the language; takes some hundredths of a second. With a damaged one
    /// it marks nothing, see [`Speller::is_broken`].
    pub fn read(lang: Language, file: &[u8]) -> Self {
        let world = World::read(lang, file).map(|world| Dictionary::World(Box::new(world)));
        Self { lang, dictionary: world.unwrap_or(Dictionary::Broken) }
    }

    pub fn language(&self) -> Language {
        self.lang
    }

    /// Whether it has a dictionary and can find mistakes.
    pub fn is_ready(&self) -> bool {
        matches!(self.dictionary, Dictionary::Home(_) | Dictionary::World(_))
    }

    /// Whether there should be a dictionary, but its file is missing or damaged.
    pub fn is_broken(&self) -> bool {
        matches!(self.dictionary, Dictionary::Broken)
    }

    /// Bytes the dictionary takes in memory. Those in the program are not counted.
    pub fn memory(&self) -> usize {
        match &self.dictionary {
            Dictionary::World(world) => world.memory(),
            _ => 0,
        }
    }

    /// Whether a single word is spelled correctly.
    pub fn check(&self, word: &str) -> bool {
        self.misspelled(word, &|_| false).is_empty()
    }

    /// Byte ranges of the misspelled words of a paragraph. `known` accepts extra words
    /// (the book's dictionary and character names) in any upper or lower case.
    pub fn misspelled(&self, text: &str, known: &dyn Fn(&str) -> bool) -> Vec<Range<usize>> {
        match &self.dictionary {
            Dictionary::Home(home) => home.misspelled(text, known),
            Dictionary::World(world) => world.misspelled(text, known),
            Dictionary::None | Dictionary::Broken => vec![],
        }
    }

    /// Up to `max` corrections, best first, in the letter case of the word.
    pub fn suggest(&self, word: &str, max: usize) -> Vec<String> {
        match &self.dictionary {
            Dictionary::Home(home) => home.suggest(word, max),
            Dictionary::World(world) => world.suggest(word, max),
            Dictionary::None | Dictionary::Broken => vec![],
        }
    }
}
