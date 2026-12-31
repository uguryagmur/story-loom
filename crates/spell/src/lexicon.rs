//! The dictionary of one language and what it says about words.
//!
//! Besides plain words in lower case the automaton holds
//! - `^name`: words that need a capital, in lower case, and mixed ones like `McDonald` as they are;
//! - `word#x`: marks of a word, see [`Marks`].

use crate::dawg::{Dawg, Edge, Node};
use crate::letters::{fold, is_vowel, lower_char};
use crate::suffix::{Before, State, fits};
use crate::words::Shape;
use loom_core::Language;

pub struct Lexicon {
    lang: Language,
    pub words: Dawg,
}

/// What the dictionary knows about a word besides its spelling. `tools/dict` finds the stems.
#[derive(Clone, Copy, Default)]
pub struct Marks {
    /// `n`: a Turkish noun that takes regular endings.
    noun: bool,
    /// `f`: its endings have bright vowels against the rule (saat, saatler).
    front: bool,
    /// `v`: keeps its last letter before a vowel.
    keeps: bool,
    /// `s`: its last letter softens before a vowel (kitap, kitabı).
    softens: bool,
    /// `r` with an aorist in -ır, `a` in -ar: a Turkish verb stem.
    verb: Option<State>,
    /// `w`: a verb that keeps its last letter; `g`: one that softens it (git, gidiyor).
    verb_keeps: bool,
    verb_softens: bool,
    /// `u`: only American, `k`: only British spelling.
    american: bool,
    british: bool,
    /// `!`: a common misspelling, even if the endings (simdi: sim + di) or the parts would fit.
    pub never: bool,
    /// `x`: a word not to be suggested.
    pub taboo: bool,
    /// `1` to `4`: how common the word is.
    pub common: u8,
    /// `b`, `m`, `e`: the word can begin a compound, stand in the middle or end it.
    pub begins: bool,
    pub middle: bool,
    pub ends: bool,
}

impl Marks {
    /// Whether the rest of a word is a chain of regular endings of this stem.
    pub fn take(&self, stem: &[char], rest: &[char], softened: bool) -> bool {
        let vowel = rest.first().is_some_and(|&c| is_vowel(c));
        let form = |keeps: bool, softens: bool| if softened { softens && vowel } else { keeps || !vowel };
        let before = Before::of(stem);
        let noun = self.noun && form(self.keeps, self.softens) && {
            fits(State::Noun, if self.front { before.front() } else { before }, rest)
        };
        noun || self
            .verb
            .is_some_and(|state| form(self.verb_keeps, self.verb_softens) && fits(state, before, rest))
    }

    pub fn is_stem(&self) -> bool {
        self.noun || self.verb.is_some()
    }
}

pub const NAME: char = '^';
pub const MARK: char = '#';

/// The letter a softened one stands for.
fn hard(c: char) -> Option<char> {
    Some(match c {
        'b' => 'p',
        'c' => 'ç',
        'd' => 't',
        'ğ' => 'k',
        _ => return None,
    })
}

impl Lexicon {
    pub fn new(lang: Language) -> Self {
        let data: &'static [u8] = match lang {
            Language::Turkish => include_bytes!("../data/tr.dawg"),
            _ => include_bytes!("../data/en.dawg"),
        };
        Self { lang, words: Dawg::new(data).expect("a dictionary of ours") }
    }

    /// The dictionary of any other language, from its unpacked file.
    pub fn read(lang: Language, data: Vec<u8>) -> Option<Self> {
        Some(Self { lang, words: Dawg::new(data)? })
    }

    pub fn contains(&self, word: impl IntoIterator<Item = char>) -> bool {
        self.words.walk(self.words.root(), word).is_some_and(|edge| self.is_word(edge))
    }

    /// Whether a word of this language ends with the edge.
    pub fn is_word(&self, edge: Edge) -> bool {
        edge.word && (self.lang == Language::Turkish || self.allows(self.marks(edge.to)))
    }

    pub fn allows(&self, marks: Marks) -> bool {
        match self.lang {
            Language::EnglishUs => !marks.british,
            Language::EnglishUk => !marks.american,
            _ => !marks.never,
        }
    }

    pub fn language(&self) -> Language {
        self.lang
    }

    /// The marks of the word that ends at this node.
    pub fn marks(&self, node: Node) -> Marks {
        let mut marks = Marks::default();
        let Some(edge) = self.words.step(node, MARK) else { return marks };
        for edge in self.words.edges(edge.to) {
            match self.words.letter(edge) {
                'n' => marks.noun = true,
                'f' => marks.front = true,
                'v' => marks.keeps = true,
                's' => marks.softens = true,
                'r' => marks.verb = Some(State::VerbIr),
                'a' => marks.verb = Some(State::VerbAr),
                'w' => marks.verb_keeps = true,
                'g' => marks.verb_softens = true,
                'u' => marks.american = true,
                'k' => marks.british = true,
                '!' => marks.never = true,
                'x' => marks.taboo = true,
                'b' => marks.begins = true,
                'm' => marks.middle = true,
                'e' => marks.ends = true,
                c => marks.common = c.to_digit(10).unwrap_or(0) as u8,
            }
        }
        marks
    }

    /// Checks a word without an apostrophe ending, in the case the author wrote it.
    pub fn accepts(&self, raw: &[char]) -> bool {
        let shape = Shape::of(raw);
        if shape == Shape::Mixed {
            return self.contains(raw.iter().copied());
        }
        let lower: Vec<char> = raw.iter().map(|&c| lower_char(self.lang, c)).collect();
        if self.accepts_lower(&lower)
            || shape != Shape::Lower && (self.is_name(raw) || self.name_with_ending(raw, self.lang))
        {
            return true;
        }
        let plain: Vec<char> = lower.iter().map(|&c| fold(self.lang, c)).collect();
        plain != lower && self.accepts_lower(&plain)
    }

    pub fn accepts_lower(&self, word: &[char]) -> bool {
        self.contains(word.iter().copied()) || self.lang == Language::Turkish && self.is_regular(word)
    }

    /// Whether the word is a known stem with regular Turkish endings.
    fn is_regular(&self, word: &[char]) -> bool {
        let mut node = self.words.root();
        if self.words.walk(node, word.iter().copied()).is_some_and(|edge| self.marks(edge.to).never) {
            return false;
        }
        for (i, &c) in word.iter().enumerate() {
            if i >= 2 && self.marks(node).take(&word[..i], &word[i..], false) {
                return true;
            }
            let rest = &word[i + 1..];
            if i >= 1 && !rest.is_empty() {
                let changed = hard(c).or_else(|| {
                    // başla, başlıyor
                    let before = Before::of(&word[..i]);
                    (rest.starts_with(&['y', 'o', 'r']) && c == before.narrow()).then(|| before.wide())
                });
                if let Some(changed) = changed
                    && let Some(edge) = self.words.step(node, changed)
                {
                    let marks = self.marks(edge.to);
                    let fits = if is_vowel(changed) {
                        marks.verb.is_some() && fits(State::Tense, Before::new('o', 'r'), &rest[3..])
                    } else {
                        marks.take(&word[..=i], rest, true)
                    };
                    if fits {
                        return true;
                    }
                }
            }
            match self.words.step(node, c) {
                Some(edge) => node = edge.to,
                None => return false,
            }
        }
        false
    }

    /// Where the words begin that need a capital.
    pub fn names(&self) -> Option<Node> {
        self.words.step(self.words.root(), NAME).map(|edge| edge.to)
    }

    /// Checks a word of a language with a dictionary file. `lower` is the same in lower case.
    pub fn accepts_as_written(&self, raw: &[char], lower: &[char]) -> bool {
        match Shape::of(raw) {
            Shape::Mixed => self.contains(raw.iter().copied()),
            Shape::Lower => self.contains(lower.iter().copied()),
            _ => {
                self.contains(lower.iter().copied())
                    || self.name_edge(lower.iter().copied()).is_some_and(|e| self.is_word(e))
            }
        }
    }

    fn name_edge(&self, name: impl Iterator<Item = char>) -> Option<Edge> {
        self.words.walk(self.words.root(), std::iter::once(NAME).chain(name))
    }

    pub fn is_name(&self, raw: &[char]) -> bool {
        let lower = raw.iter().map(|&c| lower_char(self.lang, c));
        match Shape::of(raw) {
            Shape::Lower => false,
            Shape::Mixed => self.contains(raw.iter().copied()),
            _ => self.name_edge(lower).is_some_and(|e| self.is_word(e)),
        }
    }

    /// Bostonlu, Ahmetler: a name with one of the endings that take no apostrophe.
    pub fn name_with_ending(&self, raw: &[char], writing: Language) -> bool {
        if writing != Language::Turkish || Shape::of(raw) == Shape::Lower {
            return false;
        }
        let written: Vec<char> = raw.iter().map(|&c| lower_char(writing, c)).collect();
        let mut node = match self.words.step(self.words.root(), NAME) {
            Some(edge) => edge.to,
            None => return false,
        };
        for (i, &c) in raw.iter().enumerate() {
            let Some(edge) = self.words.step(node, lower_char(self.lang, c)) else { return false };
            let (stem, rest) = written.split_at(i + 1);
            if edge.word && i >= 2 && !rest.is_empty() {
                // Languages and peoples are written like nouns: Almancada, Japonum.
                let state = if self.marks(edge.to).noun { State::Noun } else { State::Name };
                if fits(state, Before::of(stem), rest) {
                    return true;
                }
            }
            node = edge.to;
        }
        false
    }

    /// The ending after an apostrophe. Foreign names, those the Turkish list does not have, are spoken in ways their letters do not
    /// show (Shakespeare'in, George'un), so any harmony will do for them.
    pub fn ending_fits_name(&self, name: &[char], ending: &[char], foreign: bool) -> bool {
        if ending.is_empty() {
            return false;
        }
        let name: Vec<char> = name.iter().map(|&c| lower_char(self.lang, c)).collect();
        let before = Before::of(&name);
        if fits(State::Noun, before, ending) {
            return true;
        }
        if !foreign && self.accepts_lower(&name) {
            // Kemal'e, Rıfat'i, Faruk'un: only these letters can turn the vowels bright.
            return name.last().is_some_and(|c| matches!(c, 'l' | 't' | 'k'))
                && fits(State::Noun, before.front(), ending);
        }
        ['a', 'e', 'o', 'ö'].into_iter().any(|vowel| {
            [vowel, 'n', 't'].into_iter().any(|last| fits(State::Noun, Before::new(vowel, last), ending))
        })
    }

    /// A name or word of the author with regular Turkish endings: Elaya, Magdacığım.
    pub fn known_with_ending(&self, word: &str, known: &dyn Fn(&str) -> bool) -> bool {
        let lower = |s: &str| -> Vec<char> {
            crate::letters::letters(s).into_iter().map(|c| lower_char(self.lang, c)).collect()
        };
        word.char_indices().skip(2).any(|(at, _)| {
            let (stem, rest) = word.split_at(at);
            let (before, rest) = (Before::of(&lower(stem)), lower(rest));
            if !fits(State::Noun, before, &rest) && !fits(State::Noun, before.front(), &rest) {
                return false;
            }
            let hardened = || {
                let last = stem.chars().next_back().filter(|_| rest.first().is_some_and(|&c| is_vowel(c)))?;
                let stem = &stem[..stem.len() - last.len_utf8()];
                Some(known(&format!("{stem}{}", hard(lower_char(self.lang, last))?)))
            };
            known(stem) || hardened().unwrap_or(false)
        })
    }
}
