//! Corrections for a misspelled word.

use crate::dawg::Node;
use crate::grammar;
use crate::home::Home;
use crate::letters::{is_apostrophe, is_vowel, letters, lower_char, upper_char};
use crate::lexicon::{Lexicon, MARK, Marks, NAME};
use crate::suffix::{Before, State, fits};
use crate::words::Shape;
use loom_core::Language;

/// Costs: a whole edit is 4, likelier slips are cheaper.
pub type Cost = u8;
pub const EDIT: Cost = 4;
pub const SWAP: Cost = 3;
pub const DOUBLE: Cost = 2;
/// A Turkish letter typed without its dot or tail, a forgotten apostrophe.
pub const SLIP: Cost = 1;
const TOO_FAR: Cost = 100;

pub struct Found {
    /// Small is good.
    pub score: i32,
    pub letters: Vec<char>,
    pub name: bool,
}

impl Home {
    /// Up to `max` corrections, best first, in the letter case of the word.
    pub fn suggest(&self, word: &str, max: usize) -> Vec<String> {
        let raw = letters(word);
        // Nobody writes longer words, and the time grows with the length.
        if raw.len() < 2 || raw.len() > 40 || self.accepts(&raw) {
            return vec![];
        }
        let mut found = vec![];
        if let Some(at) = raw.iter().position(|&c| c == '\'').filter(|_| self.lang == Language::Turkish) {
            let mark = word.chars().find(|&c| is_apostrophe(c)).unwrap_or('\'');
            let (name, ending_typed) = (&raw[..at], &raw[at + 1..]);
            let lower: Vec<char> = ending_typed.iter().map(|&c| lower_char(self.lang, c)).collect();
            let names =
                if self.accepts(name) { vec![name.iter().collect()] } else { self.corrections(name, max) };
            for name in names {
                let stem: Vec<char> = name.chars().map(|c| lower_char(self.lang, c)).collect();
                let ending = noun_ending(&stem, &lower).unwrap_or_else(|| lower.clone());
                let shape = if Shape::of(ending_typed) == Shape::Upper { Shape::Upper } else { Shape::Lower };
                let ending = self.in_case(&Found { score: 0, letters: ending, name: false }, shape);
                found.push(format!("{name}{mark}{ending}"));
            }
        }
        if found.is_empty() {
            found = self.corrections(&raw, max);
        }
        found.retain(|w| w != word);
        found.truncate(max);
        found
    }

    fn corrections(&self, raw: &[char], max: usize) -> Vec<String> {
        if raw.is_empty() {
            return vec![];
        }
        let shape = Shape::of(raw);
        let word: Vec<char> = raw.iter().map(|&c| lower_char(self.lang, c)).collect();
        let mut search = Search::new(&self.own, &word);
        search.visit(self.own.words.root(), false);
        search.limit = search.limit.min(EDIT + SWAP);
        if let Some(names) = self.own.words.step(self.own.words.root(), NAME) {
            search.visit(names.to, true);
        }
        let mut found = search.found;
        found.extend(self.two_words(&word));
        if self.lang == Language::Turkish && shape != Shape::Lower {
            found.extend(self.missing_apostrophe(raw, &word));
        }
        for f in &mut found {
            f.score += i32::from(f.name && shape == Shape::Lower) * 3;
        }
        found.sort_by(|a, b| (a.score, &a.letters).cmp(&(b.score, &b.letters)));
        let mut out: Vec<String> = vec![];
        for f in found {
            let word = self.in_case(&f, shape);
            if !out.contains(&word) {
                out.push(word);
            }
            if out.len() == max {
                break;
            }
        }
        out
    }

    fn in_case(&self, found: &Found, shape: Shape) -> String {
        let upper = |c: &char| upper_char(self.lang, *c);
        match (shape, found.letters.split_first()) {
            (Shape::Upper, _) => found.letters.iter().map(upper).collect(),
            (_, Some((first, rest))) if found.name || shape != Shape::Lower => {
                std::iter::once(upper(first)).chain(rest.iter().copied()).collect()
            }
            _ => found.letters.iter().collect(),
        }
    }

    /// birşey: bir şey.
    fn two_words(&self, word: &[char]) -> Vec<Found> {
        let level = |part: &[char]| {
            let edge = self.own.words.walk(self.own.words.root(), part.iter().copied())?;
            self.own.is_word(edge).then(|| self.own.marks(edge.to).common)
        };
        (1..word.len())
            .filter_map(|at| {
                let (a, b) = word.split_at(at);
                let common = level(a)?.min(level(b)?);
                // Two rare words side by side are chance.
                (common > 0).then(|| Found {
                    score: score(SWAP + 4 - common, common),
                    letters: [a, &[' '], b].concat(),
                    name: false,
                })
            })
            .collect()
    }

    /// Ankarada: Ankara'da, Parisde: Paris'te.
    fn missing_apostrophe(&self, raw: &[char], word: &[char]) -> Vec<Found> {
        (3..word.len())
            .filter(|&at| self.own.is_name(&raw[..at]) || self.is_other_name(&raw[..at]))
            .filter_map(|at| {
                let ending = noun_ending(&word[..at], &word[at..])?;
                if fits(State::Name, Before::of(&word[..at]), &ending) {
                    return None;
                }
                let letters = word[..at].iter().copied().chain(['\'']).chain(ending).collect();
                Some(Found { score: score(SLIP, 3), letters, name: true })
            })
            .collect()
    }
}

/// The regular ending that differs from this one only by harmony: 'nin to 'nın, 'de to 'te.
fn best_ending(ending: &[char], fits: &dyn Fn(&[char]) -> bool) -> Option<Vec<char>> {
    fn next(ending: &[char], fits: &dyn Fn(&[char]) -> bool, at: usize, out: &mut Vec<char>) -> bool {
        if at == ending.len() {
            return !out.is_empty() && fits(out);
        }
        let own = ending[at];
        let group = ["ae", "ıiuü", "dt", "cç"].into_iter().find(|g| g.contains(own)).unwrap_or("");
        std::iter::once(own).chain(group.chars().filter(|&c| c != own)).any(|c| {
            out.push(c);
            let fine = next(ending, fits, at + 1, out);
            if !fine {
                out.pop();
            }
            fine
        })
    }
    let mut out = vec![];
    (ending.len() <= 8 && next(ending, fits, 0, &mut out)).then_some(out)
}

fn noun_ending(stem: &[char], ending: &[char]) -> Option<Vec<char>> {
    best_ending(ending, &|e| fits(State::Noun, Before::of(stem), e))
}

pub fn score(cost: Cost, common: u8) -> i32 {
    3 * i32::from(cost) - 2 * i32::from(common)
}

/// A part of a compound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Begin,
    Middle,
    End,
}
impl Part {
    pub fn fits(self, marks: Marks) -> bool {
        match self {
            Self::Begin => marks.begins,
            Self::Middle => marks.middle,
            Self::End => marks.ends,
        }
    }
}

/// Walks the dictionary and the table of edit distances together.
pub struct Search<'a> {
    lexicon: &'a Lexicon,
    word: &'a [char],
    pub limit: Cost,
    path: Vec<char>,
    /// One row of the table for each letter of the path, and one before them.
    rows: Vec<Cost>,
    pub found: Vec<Found>,
    /// Only words that can be this part of a compound.
    pub part: Option<Part>,
    /// Turkish or English.
    at_home: bool,
    changes: Vec<(char, Vec<Cost>)>,
}

impl<'a> Search<'a> {
    pub fn new(lexicon: &'a Lexicon, word: &'a [char]) -> Self {
        let mut first: Vec<Cost> = vec![0];
        for i in 0..word.len() {
            first.push(first[i].saturating_add(extra(word, i)).min(TOO_FAR));
        }
        let limit = match word.len() {
            0..=3 => EDIT,
            4..=5 => EDIT + DOUBLE,
            _ => 2 * EDIT,
        };
        let at_home =
            matches!(lexicon.language(), Language::Turkish | Language::EnglishUs | Language::EnglishUk);
        Self {
            lexicon,
            word,
            limit,
            path: vec![],
            rows: first,
            found: vec![],
            part: None,
            at_home,
            changes: vec![],
        }
    }

    pub fn visit(&mut self, node: Node, names: bool) {
        let lexicon = self.lexicon;
        let width = self.word.len() + 1;
        for edge in lexicon.words.edges(node) {
            let letter = lexicon.words.letter(edge);
            if matches!(letter, MARK | NAME) || letter.is_uppercase() {
                continue;
            }
            let closest = self.push(letter);
            if closest <= self.limit {
                let cost = self.rows[self.rows.len() - 1];
                if (edge.word || self.part.is_some()) && cost <= self.limit {
                    self.add(cost, edge.to, names);
                }
                if lexicon.language() == Language::Turkish && !names && self.path.len() > 1 {
                    self.add_with_ending(edge.to);
                }
                if edge.to != crate::dawg::END {
                    self.visit(edge.to, names);
                }
            }
            self.path.pop();
            self.rows.truncate(self.rows.len() - width);
        }
    }

    /// Adds the row for one more letter and gives its smallest cost.
    fn push(&mut self, letter: char) -> Cost {
        let width = self.word.len() + 1;
        let above = self.rows.len() - width;
        let last = self.path.last().copied();
        let missing = match last {
            _ if letter == '\'' => SLIP,
            Some(last) if last == letter => DOUBLE,
            // klavuz, traş, geliyorm
            Some(last) if self.at_home && !is_vowel(last) && matches!(letter, 'ı' | 'i' | 'u' | 'ü') => {
                SWAP
            }
            _ => EDIT,
        };
        let changes = self.changes(letter);
        let mut left = self.rows[above].saturating_add(missing).min(TOO_FAR);
        let mut closest = left;
        self.rows.push(left);
        for j in 1..width {
            let typed = self.word[j - 1];
            let mut cost = (self.rows[above + j - 1] + self.changes[changes].1[j - 1])
                .min(self.rows[above + j] + missing)
                .min(left + extra(self.word, j - 1));
            if j > 1 && letter == self.word[j - 2] && last == Some(typed) && letter != typed {
                cost = cost.min(self.rows[above - width + j - 2] + SWAP);
            }
            left = cost.min(TOO_FAR);
            closest = closest.min(left);
            self.rows.push(left);
        }
        self.path.push(letter);
        closest
    }

    /// Where the costs of this letter instead of each one of the word are.
    fn changes(&mut self, letter: char) -> usize {
        if let Some(at) = self.changes.iter().position(|(c, _)| *c == letter) {
            return at;
        }
        let lang = self.lexicon.language();
        let cost = |&typed: &char| {
            if self.at_home { change(letter, typed) } else { grammar::change(lang, letter, typed) }
        };
        self.changes.push((letter, self.word.iter().map(cost).collect()));
        self.changes.len() - 1
    }

    fn add(&mut self, cost: Cost, node: Node, name: bool) {
        let marks = self.lexicon.marks(node);
        let fits = self.part.is_none_or(|part| part.fits(marks));
        if marks.taboo || !self.lexicon.allows(marks) || !fits {
            return;
        }
        // Much worse than the best is of no use; this also keeps the search short.
        self.limit = self.limit.min(cost + EDIT);
        let first = i32::from(self.path[0] != self.word[0]);
        self.found.push(Found { score: score(cost, marks.common) + first, letters: self.path.clone(), name });
    }

    /// A wrong stem with a right ending the list does not have.
    fn add_with_ending(&mut self, node: Node) {
        let marks = self.lexicon.marks(node);
        if !marks.is_stem() {
            return;
        }
        let row = self.rows.len() - self.word.len() - 1;
        // internetde: internette
        if self.word.starts_with(&self.path) && SLIP < self.limit {
            let ending = &self.word[self.path.len()..];
            if let Some(ending) = best_ending(ending, &|e| marks.take(&self.path, e, false)) {
                self.found.push(Found {
                    score: score(SLIP, 2),
                    letters: [&self.path[..], &ending].concat(),
                    name: false,
                });
            }
        }
        for j in 1..self.word.len() {
            let cost = self.rows[row + j] + 1;
            if cost <= self.limit && marks.take(&self.path, &self.word[j..], false) {
                let letters = [&self.path, &self.word[j..]].concat();
                self.found.push(Found { score: score(cost, 0), letters, name: false });
            }
        }
    }
}

/// The cost of a letter the author typed too much.
fn extra(word: &[char], i: usize) -> Cost {
    if i > 0 && word[i] == word[i - 1] { DOUBLE } else { EDIT }
}

/// The same for Turkish and English.
fn change(a: char, b: char) -> Cost {
    if a == b {
        return 0;
    }
    match (a.min(b), a.max(b)) {
        ('i', 'ı') | ('s', 'ş') | ('c', 'ç') | ('g', 'ğ') | ('o', 'ö') | ('u', 'ü') => SLIP,
        ('a', 'â') | ('i', 'î') | ('u', 'û') | ('e', 'é') => SLIP,
        ('b', 'p') | ('d', 't') | ('s', 'z') | ('k', 'ğ') => DOUBLE,
        _ if is_vowel(a) && is_vowel(b) => SWAP,
        _ => EDIT,
    }
}
