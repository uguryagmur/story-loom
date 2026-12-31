//! Finds noun and verb stems in the Turkish word list by the forms the list has of them.

use crate::letters::is_vowel;
use crate::suffix::{Before, State, fits};
use std::collections::HashSet;

/// Writes one ending after a stem; the letters mean the same as in `suffix.rs`.
fn join(stem: &str, pattern: &str, front: bool) -> String {
    let mut out: Vec<char> = stem.chars().collect();
    let mut pattern = pattern.chars();
    while let Some(mut p) = pattern.next() {
        let after_vowel = out.last().is_some_and(|&c| is_vowel(c));
        if p == '+' || p == '-' {
            let next = pattern.next().unwrap();
            if after_vowel != (p == '+') {
                continue;
            }
            p = next;
        }
        let before = Before::of(&out);
        let before = if front { before.front() } else { before };
        let hard = out.last().is_some_and(|c| "çfhkpsşt".contains(*c));
        out.push(match p {
            'A' => before.wide(),
            'I' => before.narrow(),
            'D' if hard => 't',
            'D' => 'd',
            _ => p,
        });
    }
    out.into_iter().collect()
}

pub fn soften(stem: &str) -> Option<String> {
    let last = stem.chars().next_back()?;
    let soft = match last {
        'p' => 'b',
        'ç' => 'c',
        't' => 'd',
        'k' => 'ğ',
        _ => return None,
    };
    Some(format!("{}{soft}", &stem[..stem.len() - last.len_utf8()]))
}

/// Whether a stem without marks can stand alone: it has no endings at all, or most of them are
/// regular ones. Not if it is the soft form of another stem (kitab).
pub fn is_word(stem: &str, endings: &[&str], is_stem: impl Fn(&str) -> bool) -> bool {
    let letters: Vec<char> = stem.chars().collect();
    let hard = letters.split_last().and_then(|(last, rest)| {
        let hard = match last {
            'b' => 'p',
            'c' => 'ç',
            'd' => 't',
            'ğ' => 'k',
            _ => return None,
        };
        Some(rest.iter().chain([&hard]).collect::<String>())
    });
    let before = Before::of(&letters);
    let regular = |ending: &&&str| {
        let ending: Vec<char> = ending.chars().collect();
        fits(State::Noun, before, &ending) || fits(State::Noun, before.front(), &ending)
    };
    endings.is_empty()
        || !hard.is_some_and(|hard| is_stem(&hard))
            && endings.iter().filter(regular).count() * 3 > endings.len() * 2
}

pub struct Forms<'a>(pub &'a HashSet<&'a str>);

impl Forms<'_> {
    fn count(&self, stem: &str, endings: &[&str], front: bool) -> usize {
        endings.iter().filter(|e| self.0.contains(join(stem, e, front).as_str())).count()
    }

    /// The marks of a noun, or nothing if the list does not treat the word as one.
    pub fn noun(&self, stem: &str) -> String {
        const FIRM: &[&str] = &["lAr", "lArI", "lArIn", "lArdA", "DA", "DAn"];
        const OPEN: &[&str] = &["+yI", "+yA", "+nIn", "-Im"];
        let [dark, bright] = [false, true].map(|front| self.count(stem, FIRM, front));
        let front = bright > dark;
        if dark.max(bright) < 5 {
            return String::new();
        }
        let keeps = self.count(stem, OPEN, front) >= 3;
        let softens = soften(stem).is_some_and(|soft| self.count(&soft, OPEN, front) >= 3);
        marks(&[("n", true), ("f", front), ("v", keeps), ("s", softens)])
    }

    pub fn verb(&self, stem: &str) -> String {
        const FIRM: &[&str] = &["mAk", "DI", "mIş", "mAdI", "mAlI", "sA", "mAsI"];
        const OPEN: &[&str] = &["+yAn", "+yIp", "+yAcAk", "+yArAk"];
        if self.count(stem, FIRM, false) < 6 {
            return String::new();
        }
        let keeps = self.count(stem, OPEN, false) >= 3;
        let soft = soften(stem).filter(|soft| self.count(soft, OPEN, false) >= 3);
        let form = soft.as_deref().unwrap_or(stem);
        let wide = self.count(form, &["Ar", "ArIm", "ArsIn", "ArlAr", "ArsA"], false);
        let narrow = self.count(form, &["-Ir", "-IrIm", "-IrsIn", "-IrlAr", "-IrsA"], false);
        let aorist = if wide > narrow { "a" } else { "r" };
        marks(&[(aorist, true), ("w", keeps), ("g", soft.is_some())])
    }
}

fn marks(all: &[(&str, bool)]) -> String {
    all.iter().filter(|m| m.1).map(|m| m.0).collect()
}
