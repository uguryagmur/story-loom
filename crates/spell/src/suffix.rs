//! Regular Turkish endings.
//!
//! The word list holds millions of forms and still misses many regular ones. This table knows in
//! which order endings follow each other; vowel harmony and consonants follow from the letters
//! before. In the patterns `A` is a/e, `I` ı/i/u/ü, `D` d/t, `C` c/ç, `K` k or, before a vowel, ğ;
//! `+` puts the next letter only after a vowel, `-` only after a consonant.

use crate::letters::is_vowel;

/// What may follow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// A proper name: only endings that are written without an apostrophe.
    Name,
    Noun,
    /// Nouns made with lı, sız, cı, cık.
    Derived,
    Base,
    Plural,
    /// After "my, your, our".
    Owned,
    /// After "his, her, its".
    OwnedThird,
    Locative,
    Ki,
    /// Can carry "is, was, if".
    Predicate,
    Person,
    Third,
    Past,
    Tense,
    Condition,
    Is,
    /// A verb with the aorist in -ar.
    VerbAr,
    /// A verb with the aorist in -ır.
    VerbIr,
    Negative,
    Wish,
    Order,
    End,
}
use State::*;

type Arc = (&'static str, State);

const DERIVE: &[Arc] = &[
    ("lI", Derived),
    ("sIz", Derived),
    ("CI", Derived),
    ("lIK", Derived),
    ("CA", Predicate),
    ("lAş", VerbIr),
    ("lAştIr", VerbIr),
];
const SMALL: &[Arc] = &[("CIK", Derived), ("CAğIz", Derived)];
const PLURAL: &[Arc] = &[("lAr", Plural)];
const OWNER: &[Arc] =
    &[("-Im", Owned), ("-In", Owned), ("-ImIz", Owned), ("-InIz", Owned), ("+sI", OwnedThird)];
const CASE: &[Arc] = &[
    ("+yI", End),
    ("+yA", Predicate),
    ("DA", Locative),
    ("DAn", Predicate),
    ("+nIn", Locative),
    ("+ylA", Predicate),
];
const CASE_THIRD: &[Arc] = &[
    ("nI", End),
    ("nA", Predicate),
    ("nDA", Locative),
    ("nDAn", Predicate),
    ("nIn", Locative),
    ("ylA", Predicate),
    ("ncA", Predicate),
];
const PREDICATE: &[Arc] = &[
    ("+yIm", Person),
    ("sIn", Person),
    ("+yIz", Person),
    ("sInIz", Person),
    ("lAr", Third),
    ("+yDI", Past),
    ("+ymIş", Tense),
    ("+ysA", Condition),
    ("DIr", Is),
    ("+yken", End),
    ("CAsInA", End),
];
const TENSE: &[Arc] = &[
    ("Im", Person),
    ("sIn", Person),
    ("Iz", Person),
    ("sInIz", Person),
    ("lAr", Third),
    ("DI", Past),
    ("mIş", Tense),
    ("sA", Condition),
    ("DIr", Is),
    ("ken", End),
    ("CAsInA", End),
];
const THIRD: &[Arc] = &[("DI", End), ("mIş", End), ("sA", End), ("DIr", End), ("ken", End)];
const WHO: &[Arc] = &[("m", End), ("n", End), ("k", End), ("nIz", End), ("lAr", End)];
const PAST: &[Arc] = &[
    ("m", Third),
    ("n", Third),
    ("k", Third),
    ("nIz", Third),
    ("lAr", Third),
    ("ysA", Condition),
    ("ydI", End),
];
const WERE: &[Arc] = &[("yDI", Past), ("ymIş", Tense)];
const LIKE: &[Arc] = &[("CA", Predicate)];
const KI: &[Arc] = &[("ki", Ki)];
const SURELY: &[Arc] = &[("DIr", End)];
const THEY: &[Arc] = &[("lAr", End)];
const AORIST_AR: &[Arc] = &[("Ar", Tense), ("-Iyor", Tense)];
const AORIST_IR: &[Arc] = &[("-Ir", Tense), ("-Iyor", Tense)];
const VERB: &[Arc] = &[
    ("DI", Past),
    ("mIş", Tense),
    ("mIş", Base),
    ("+yAcAK", Base),
    ("sA", Condition),
    ("mAlI", Predicate),
    ("mAktA", Predicate),
    ("+yA", Wish),
    ("sIn", Order),
    ("+yIn", End),
    ("+yInIz", End),
    ("DIK", Base),
    ("+yAn", Base),
    ("mA", Base),
    ("mAk", Predicate),
    ("mAktAn", Predicate),
    ("mAklA", Predicate),
    ("+yIş", Base),
    ("+yIcI", Base),
    ("+yIp", End),
    ("+yArAk", End),
    ("+yIncA", End),
    ("DIkçA", End),
    ("mAdAn", End),
    ("+yAlI", End),
    ("mAksIzIn", End),
];
const POSITIVE: &[Arc] = &[
    ("mA", Negative),
    ("+yAmA", Negative),
    ("mIyor", Tense),
    ("+yAmIyor", Tense),
    ("+yAbIl", VerbIr),
    ("+yIver", VerbIr),
];
const NEGATIVE: &[Arc] = &[("z", Tense), ("m", End), ("yIz", End), ("yAbIl", VerbIr)];
const WISH: &[Arc] = &[("yIm", End), ("sIn", End), ("lIm", End), ("sInIz", End), ("lAr", End), ("yDI", Past)];

impl State {
    fn arcs(self) -> &'static [&'static [Arc]] {
        match self {
            Name => &[DERIVE, PLURAL],
            Noun => &[DERIVE, SMALL, PLURAL, OWNER, CASE, PREDICATE],
            Derived => &[DERIVE, PLURAL, OWNER, CASE, PREDICATE],
            Base => &[PLURAL, OWNER, CASE, PREDICATE, LIKE],
            Plural => &[OWNER, CASE, PREDICATE, LIKE],
            Owned => &[PLURAL, CASE, PREDICATE, LIKE],
            OwnedThird => &[CASE_THIRD, PREDICATE],
            Locative => &[KI, PREDICATE],
            Ki => &[PLURAL, CASE_THIRD, PREDICATE],
            Predicate => &[PREDICATE],
            Person => &[SURELY],
            Third => &[THIRD],
            Past => &[PAST],
            Tense => &[TENSE],
            Condition => &[WHO, WERE],
            Is | Order => &[THEY],
            VerbAr => &[VERB, POSITIVE, AORIST_AR],
            VerbIr => &[VERB, POSITIVE, AORIST_IR],
            Negative => &[VERB, NEGATIVE],
            Wish => &[WISH],
            End => &[],
        }
    }
}

/// The letters before an ending, as far as they decide its form.
#[derive(Clone, Copy, Debug)]
pub struct Before {
    vowel: char,
    last: char,
}

impl Before {
    pub fn new(vowel: char, last: char) -> Self {
        Self { vowel, last }
    }

    pub fn of(stem: &[char]) -> Self {
        let vowel = stem.iter().rev().copied().find(|&c| is_vowel(c));
        Self { vowel: vowel.unwrap_or('e'), last: stem.last().copied().unwrap_or('e') }
    }

    /// Saat, kalp, Kemal: a dark last vowel with bright endings.
    pub fn front(mut self) -> Self {
        self.vowel = match self.vowel {
            'a' | 'ı' | 'â' => 'e',
            'o' | 'u' | 'û' => 'ü',
            v => v,
        };
        self
    }

    pub fn wide(self) -> char {
        match self.vowel {
            'a' | 'ı' | 'o' | 'u' | 'â' | 'û' => 'a',
            _ => 'e',
        }
    }

    pub fn narrow(self) -> char {
        match self.vowel {
            'a' | 'ı' | 'â' => 'ı',
            'o' | 'u' | 'û' => 'u',
            'ö' | 'ü' => 'ü',
            _ => 'i',
        }
    }

    fn hard(self) -> bool {
        matches!(self.last, 'ç' | 'f' | 'h' | 'k' | 'p' | 's' | 'ş' | 't')
    }

    fn push(&mut self, c: char) {
        self.last = c;
        if is_vowel(c) {
            self.vowel = c;
        }
    }
}

/// Reads one ending from the start of `rest`; gives the number of letters and what is now before.
fn read(pattern: &str, mut before: Before, rest: &[char]) -> Option<(usize, Before)> {
    let mut at = 0;
    let mut pattern = pattern.chars();
    while let Some(mut p) = pattern.next() {
        if p == '+' || p == '-' {
            let next = pattern.next()?;
            if is_vowel(before.last) != (p == '+') {
                continue;
            }
            p = next;
        }
        let c = *rest.get(at)?;
        let wanted = match p {
            'A' => before.wide(),
            'I' => before.narrow(),
            'D' if before.hard() => 't',
            'D' => 'd',
            'C' if before.hard() => 'ç',
            'C' => 'c',
            'K' if rest.get(at + 1).is_some_and(|&n| is_vowel(n)) => 'ğ',
            'K' => 'k',
            _ => p,
        };
        if c != wanted {
            return None;
        }
        before.push(c);
        at += 1;
    }
    Some((at, before))
}

/// Whether `rest` is a chain of regular endings after a word in the given state.
pub fn fits(state: State, before: Before, rest: &[char]) -> bool {
    if rest.is_empty() {
        return true;
    }
    state.arcs().iter().copied().flatten().any(|&(pattern, next)| {
        read(pattern, before, rest).is_some_and(|(n, before)| fits(next, before, &rest[n..]))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(state: State, stem: &str, ending: &str) -> bool {
        let [stem, ending] = [stem, ending].map(|s| s.chars().collect::<Vec<_>>());
        fits(state, Before::of(&stem), &ending)
    }

    #[test]
    fn nouns() {
        for (stem, ending) in [
            ("ev", "lerimizdekilerdenmiş"),
            ("araba", "sındaymış"),
            ("gözlük", "çülüğün"),
            ("okul", "daydık"),
            ("göl", "ümüzünkü"),
        ] {
            assert_eq!(ok(Noun, stem, ending), ending != "ümüzünkü", "{stem}{ending}");
        }
        for (stem, ending) in [("ev", "lar"), ("araba", "ı"), ("okul", "ta"), ("ağaç", "da"), ("ev", "delik")]
        {
            assert!(!ok(Noun, stem, ending), "{stem}{ending}");
        }
    }

    #[test]
    fn verbs() {
        for ending in
            ["iyordu", "medikçe", "emeyeceğimizden", "ebilseydiniz", "sinler", "mezmişçesine", "irsek"]
        {
            assert!(ok(VerbIr, "gel", ending), "gel{ending}");
        }
        assert!(ok(VerbAr, "yaz", "armış"));
        for ending in ["ıyor", "miyecek", "dim mi", "yorum"] {
            assert!(!ok(VerbIr, "gel", ending), "gel{ending}");
        }
    }

    #[test]
    fn names() {
        assert!(ok(Name, "boston", "lular"));
        assert!(!ok(Name, "boston", "da"));
    }
}
