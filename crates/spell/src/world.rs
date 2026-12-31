//! Spell checking of the languages whose dictionary is a file. All of them work alike; what is
//! special to one is in [`crate::grammar`].

use crate::dawg::Node;
use crate::home::{LONGEST, SHORT_CAPITALS, is_roman};
use crate::letters::{fold, is_apostrophe, is_own, lower_char, spelled, upper_char, written};
use crate::lexicon::Lexicon;
use crate::suggest::{Cost, EDIT, Found, Part, SWAP, Search, score};
use crate::words::{self, Shape};
use crate::{forms, grammar};
use flate2::read::GzDecoder;
use loom_core::{Language, Script};
use std::io::Read;
use std::ops::Range;

/// No dictionary is larger; a damaged file could ask for more.
const LARGEST: u64 = 32 << 20;
/// The dot below a letter of Hindi.
const DOT: char = '\u{93c}';
/// So short a name with an ending could be anything.
const SHORTEST_NAME: usize = 3;
/// Compounds of more parts are rather mistakes.
const MOST_PARTS: usize = 4;
/// A made-up compound is less likely than a word of the list.
const MENDED: Cost = 4;

pub struct World {
    lang: Language,
    own: Lexicon,
    /// Lends its proper names.
    english: Lexicon,
}

impl World {
    pub fn read(lang: Language, file: &[u8]) -> Option<Self> {
        let mut data = vec![];
        // The end of the file has a check sum, which is compared here.
        GzDecoder::new(file).take(LARGEST).read_to_end(&mut data).ok()?;
        Some(Self { lang, own: Lexicon::read(lang, data)?, english: Lexicon::new(Language::EnglishUs) })
    }

    pub fn memory(&self) -> usize {
        self.own.words.size()
    }

    fn lower(&self, raw: &[char]) -> Vec<char> {
        let mut out: Vec<char> = raw.iter().map(|&c| lower_char(self.lang, c)).collect();
        // ΝΙΚΟΣ, Νίκος
        if let Some(last @ 'σ') = out.last_mut().filter(|_| self.lang == Language::Greek) {
            *last = 'ς';
        }
        out
    }

    pub fn misspelled(&self, text: &str, known: &dyn Fn(&str) -> bool) -> Vec<Range<usize>> {
        let mut out = vec![];
        for group in words::groups(text) {
            let from = out.len();
            for (i, range) in group.iter().enumerate() {
                let next = group.get(i + 1).map(|r| &text[r.clone()]);
                if next.is_some_and(|next| self.stutters(&text[range.clone()], next)) {
                    continue;
                }
                out.extend(self.wrong_part(text, range, (i > 0, next.is_some()), known));
            }
            if out.len() > from
                && let [first, .., last] = &group[..]
            {
                let whole = &text[first.start..last.end];
                let raw: Vec<char> = spelled(self.lang, whole)
                    .into_iter()
                    .map(|c| if words::is_hyphen(c) { '-' } else { c })
                    .collect();
                let joined: Vec<char> = raw.iter().copied().filter(|&c| c != '-').collect();
                if self.accepts(&raw) || self.accepts(&joined) || known(whole) {
                    out.truncate(from);
                }
            }
        }
        out
    }

    /// "Wa-was".
    fn stutters(&self, part: &str, next: &str) -> bool {
        let lower = |s: &str| self.lower(&spelled(self.lang, s));
        let part = lower(part);
        part.len() <= 3 && lower(next).starts_with(&part)
    }

    /// `joined`: whether there is a hyphen and another word before and after it.
    fn wrong_part(
        &self,
        text: &str,
        range: &Range<usize>,
        joined: (bool, bool),
        known: &dyn Fn(&str) -> bool,
    ) -> Option<Range<usize>> {
        let word = &text[range.clone()];
        let raw = spelled(self.lang, word);
        let is_letter = |c: &char| *c == '\'' || is_own(self.lang, *c);
        if raw.len() < 2 || !raw.iter().all(is_letter) || self.accepts(&raw) || known(word) {
            return None;
        }
        // L’Elaya, d’accord: only the rest can be wrong.
        if let Some(at) = self.after_elision(word) {
            return self.wrong_part(text, &(range.start + at..range.end), joined, known);
        }
        let before = text[..range.start].chars().next_back();
        let after = text[range.end..].chars().next();
        // po’, or a line of dialogue that breaks off in an apostrophe.
        if after.is_some_and(is_apostrophe) && self.accepts(&[&raw[..], &['\'']].concat()) {
            return None;
        }
        let lower = self.lower(&raw);
        if self.is_shortened(&lower, before, after) || forms::is_sound(self.lang, &lower) {
            return None;
        }
        // Haupt- und Nebensatz, Nord-Süd
        let begins = joined.1 || after.is_some_and(words::is_hyphen);
        let ends = joined.0 || before.is_some_and(words::is_hyphen);
        if begins && self.is_part(&lower, Part::Begin) || ends && self.is_part(&lower, Part::End) {
            return None;
        }
        if Shape::of(&raw) == Shape::Upper && (raw.len() <= SHORT_CAPITALS || is_roman(&raw)) {
            return None;
        }
        if words::without_drawl(&raw).iter().any(|raw| self.accepts(raw)) {
            return None;
        }
        (raw.len() > LONGEST || !self.known_with_ending(&lower, known)).then(|| range.clone())
    }

    /// Whether the characters around a word say that a part of it is missing.
    fn is_shortened(&self, lower: &[char], before: Option<char>, after: Option<char>) -> bool {
        let is_any = |list: &[&str]| list.iter().any(|w| w.chars().eq(lower.iter().copied()));
        let (starts, ends) = forms::left_out(self.lang);
        after == Some('.') && is_any(forms::abbreviations(self.lang))
            || before.is_some_and(is_apostrophe)
                && starts.iter().any(|s| self.own.contains(s.chars().chain(lower.iter().copied())))
            || after.is_some_and(is_apostrophe)
                && ends.iter().any(|e| self.own.contains(lower.iter().copied().chain(e.chars())))
    }

    /// Where the word begins that follows an elision: the h of l’homme.
    fn after_elision(&self, word: &str) -> Option<usize> {
        let (at, mark) = word.char_indices().find(|&(_, c)| is_apostrophe(c))?;
        let short: String = self.lower(&spelled(self.lang, &word[..at])).into_iter().collect();
        grammar::elisions(self.lang).contains(&short.as_str()).then_some(at + mark.len_utf8())
    }

    fn accepts(&self, raw: &[char]) -> bool {
        if self.lang == Language::Dutch
            && let ['I', 'J', rest @ ..] = raw
            && rest.iter().any(|c| c.is_lowercase())
        {
            // IJsberg has one capital, though it looks like two.
            return self.own.is_name(raw) || self.accepts(&[&['I', 'j'], rest].concat());
        }
        self.own.accepts_as_written(raw, &self.lower(raw))
            || self.lang.script() == Script::Latin && self.english.is_name(raw)
            || Shape::of(raw) == Shape::Upper && self.accepts_capitals(&self.lower(raw))
            || self.is_compound(raw)
            || self.has_free_ending(raw)
            || self.lang == Language::Hindi && self.accepts_without_dot(raw)
            || self.is_formed(raw)
    }

    /// Forms by the rules of one language that its list does not have.
    fn is_formed(&self, raw: &[char]) -> bool {
        let lower = self.lower(raw);
        let is_word = |word: &[char]| self.own.contains(word.iter().copied());
        let shortest = forms::shortest_stem(self.lang);
        // Toms Auto
        let of_name = || match raw {
            [name @ .., 's'] => name.len() >= SHORTEST_NAME && self.english.is_name(name),
            _ => false,
        };
        self.with_endings(&lower, forms::derived(self.lang), 1, &|stem| {
            stem.len() >= shortest && is_word(stem)
        }) || self.before_pronouns(&lower, 2)
            || match self.lang {
                // Geht’s, ich’s; rübergehen is short for herübergehen.
                Language::German => {
                    lower.strip_suffix(&['\'', 's']).is_some_and(is_word)
                        || lower.starts_with(&['r']) && is_word(&[&['h', 'e'], &lower[..]].concat())
                        || of_name()
                }
                Language::Dutch | Language::Swedish | Language::Norwegian => of_name(),
                // Most lists and most people write е for ё.
                Language::Russian => {
                    let plain = lower.iter().map(|&c| if c == 'ё' { 'е' } else { c });
                    lower.contains(&'ё') && self.own.contains(plain)
                }
                _ => false,
            }
    }

    /// Diciéndole, dárselo, vámonos: the accent keeps its place when the word grows.
    fn before_pronouns(&self, word: &[char], left: usize) -> bool {
        left > 0
            && forms::pronouns(self.lang).iter().any(|pronoun| {
                let pronoun: Vec<char> = pronoun.chars().collect();
                let Some(verb) = word.strip_suffix(&pronoun[..]).filter(|verb| verb.len() > 2) else {
                    return false;
                };
                let plain: Vec<char> = verb.iter().map(|&c| fold(self.lang, c)).collect();
                let is_open = plain != verb || verb.ends_with(&['r']);
                let is_word = |word: &[char]| self.own.contains(word.iter().copied());
                is_open && (is_word(&plain) || is_word(verb) || is_word(&[&plain[..], &['s']].concat()))
                    || self.before_pronouns(verb, left - 1)
            })
    }

    fn has_free_ending(&self, raw: &[char]) -> bool {
        grammar::free_endings(self.lang).iter().any(|ending| {
            let ending = spelled(self.lang, ending);
            raw.strip_suffix(&ending[..])
                .is_some_and(|stem| stem.len() > 1 && self.own.accepts_as_written(stem, &self.lower(stem)))
        })
    }

    /// ज़िला, जिला: the dot of a Persian sound can be left out, and the list often does.
    fn accepts_without_dot(&self, raw: &[char]) -> bool {
        let plain = |i: usize| raw[i] == DOT && i > 0 && matches!(raw[i - 1], 'क' | 'ख' | 'ग' | 'ज' | 'फ');
        let without: Vec<char> = (0..raw.len()).filter(|&i| !plain(i)).map(|i| raw[i]).collect();
        without.len() < raw.len() && self.own.accepts_as_written(&without, &without)
    }

    /// ΣΠΙΤΙ, ECOLE, STRASSE: capitals often come without their accents.
    fn accepts_capitals(&self, lower: &[char]) -> bool {
        fn walk(own: &Lexicon, node: Node, rest: &[char]) -> bool {
            let Some((&first, more)) = rest.split_first() else { return false };
            let sharp = more.first() == Some(&'s');
            own.words.edges(node).any(|edge| {
                let letter = own.words.letter(edge);
                let rest = match letter {
                    'ß' if first == 's' && sharp => &more[1..],
                    _ if letter == first || grammar::base(letter) == first => more,
                    _ => return false,
                };
                if rest.is_empty() { own.is_word(edge) } else { walk(own, edge.to, rest) }
            })
        }
        let roots = [Some(self.own.words.root()), self.own.names()];
        matches!(self.lang, Language::Greek | Language::French | Language::German)
            && lower.len() <= LONGEST
            && roots.into_iter().flatten().any(|root| walk(&self.own, root, lower))
    }

    fn is_part(&self, lower: &[char], part: Part) -> bool {
        [Some(self.own.words.root()), self.own.names()].into_iter().flatten().any(|root| {
            let edge = self.own.words.walk(root, lower.iter().copied());
            edge.is_some_and(|e| part.fits(self.own.marks(e.to)))
        })
    }

    fn is_compound(&self, raw: &[char]) -> bool {
        let Some(shortest) = grammar::shortest_part(self.lang) else { return false };
        if raw.len() < 2 * shortest || raw.len() > LONGEST || Shape::of(raw) == Shape::Mixed {
            return false;
        }
        let lower = self.lower(raw);
        // A word of the list that is wrong stays wrong. The Dutch list has griekenland for the
        // missing capital.
        let capital = Shape::of(raw) != Shape::Lower;
        let small = (!capital || self.lang != Language::Dutch).then(|| self.own.words.root());
        let names = self.own.names().filter(|_| capital);
        let whole = |root| self.own.words.walk(root, lower.iter().copied());
        if [small, names].into_iter().flatten().filter_map(whole).any(|edge| self.own.marks(edge.to).never) {
            return false;
        }
        let mut failed = vec![[false; MOST_PARTS]; lower.len()];
        self.goes_on(&lower, 0, 0, shortest, capital, &mut failed)
    }

    /// Whether the letters from `at` are parts of a compound that has `parts` already.
    fn goes_on(
        &self,
        word: &[char],
        at: usize,
        parts: usize,
        shortest: usize,
        capital: bool,
        failed: &mut Vec<[bool; MOST_PARTS]>,
    ) -> bool {
        if parts == MOST_PARTS || at >= word.len() || failed[at][parts] {
            return false;
        }
        let names = self.own.names().filter(|_| parts == 0 && capital);
        for root in [Some(self.own.words.root()), names].into_iter().flatten() {
            let mut node = root;
            for (i, &c) in word.iter().enumerate().skip(at) {
                let Some(edge) = self.own.words.step(node, c) else { break };
                node = edge.to;
                let next = i + 1;
                if next - at < shortest {
                    continue;
                }
                let marks = self.own.marks(node);
                if next == word.len() {
                    if parts > 0 && marks.ends {
                        return true;
                    }
                    break;
                }
                if !(if parts == 0 { Part::Begin } else { Part::Middle }).fits(marks) {
                    continue;
                }
                let clash = grammar::vowels_clash(self.lang, c, word[next]);
                let double = word[i - 1] == c && grammar::drops_third_letter(self.lang);
                if !clash && self.goes_on(word, next, parts + 1, shortest, capital, failed)
                    || double && self.goes_on(word, i, parts + 1, shortest, capital, failed)
                {
                    return true;
                }
            }
        }
        failed[at][parts] = true;
        false
    }

    /// A name or word of the author with an ending, or a little word before it.
    fn known_with_ending(&self, lower: &[char], known: &dyn Fn(&str) -> bool) -> bool {
        let is_known = |stem: &[char]| {
            let stem = written(self.lang, stem.iter().copied());
            known(&stem)
        };
        let stem = |stem: &[char]| {
            self.with_endings(stem, grammar::endings(self.lang), grammar::chain(self.lang), &is_known)
        };
        stem(lower)
            || grammar::prefixes(self.lang).iter().any(|prefix| {
                let prefix: Vec<char> = prefix.chars().collect();
                lower
                    .strip_prefix(&prefix[..])
                    .is_some_and(|rest| rest.len() > 1 && (is_known(rest) || stem(rest)))
            })
    }

    fn with_endings(
        &self,
        word: &[char],
        endings: &[(&str, &[&str])],
        left: usize,
        known: &dyn Fn(&[char]) -> bool,
    ) -> bool {
        left > 0
            && endings.iter().any(|(ending, before)| {
                let ending = spelled(self.lang, ending);
                let Some(stem) = word.strip_suffix(&ending[..]).filter(|stem| stem.len() > 1) else {
                    return false;
                };
                before.iter().any(|last| {
                    let stem: Vec<char> = stem.iter().copied().chain(last.chars()).collect();
                    known(&stem) || self.with_endings(&stem, endings, left - 1, known)
                })
            })
    }

    pub fn suggest(&self, word: &str, max: usize) -> Vec<String> {
        // l’homne: l’homme
        if let Some(at) = self.after_elision(word) {
            let (short, rest) = word.split_at(at);
            let all = self.suggest(rest, max);
            if !all.is_empty() {
                return all.into_iter().map(|right| format!("{short}{right}")).collect();
            }
        }
        let raw = spelled(self.lang, word);
        let longest = if self.lang.script() == Script::Hangul { 60 } else { 40 };
        if raw.len() < 2 || raw.len() > longest || self.accepts(&raw) {
            return vec![];
        }
        let lower = self.lower(&raw);
        let shape = Shape::of(&raw);
        let mut search = Search::new(&self.own, &lower);
        search.visit(self.own.words.root(), false);
        search.limit = search.limit.min(EDIT + SWAP);
        if let Some(names) = self.own.names() {
            search.visit(names, true);
        }
        let mut found = search.found;
        found.extend(self.two_words(&lower));
        if found.iter().all(|f| f.score > 3 * i32::from(EDIT)) {
            found.extend(self.mended_compounds(&lower));
        }
        for f in &mut found {
            f.score += i32::from(f.name && shape == Shape::Lower) * 3;
        }
        found.extend(self.known_mistake(&lower));
        found.sort_by(|a, b| (a.score, &a.letters).cmp(&(b.score, &b.letters)));
        let mut out: Vec<String> = vec![];
        for f in found {
            let right = self.in_case(&f, shape);
            if right != word && !out.contains(&right) {
                out.push(right);
            }
            if out.len() == max {
                break;
            }
        }
        out
    }

    fn in_case(&self, found: &Found, shape: Shape) -> String {
        let upper = |c: &char| upper_char(self.lang, *c);
        let letters: Vec<char> = match (shape, found.letters.split_first()) {
            (Shape::Upper, _) => found.letters.iter().map(upper).collect(),
            (_, Some(('i', ['j', rest @ ..]))) if self.lang == Language::Dutch && shape != Shape::Lower => {
                [&['I', 'J'], rest].concat()
            }
            (_, Some((first, rest))) if found.name || shape != Shape::Lower => {
                std::iter::once(upper(first)).chain(rest.iter().copied()).collect()
            }
            _ => found.letters.clone(),
        };
        written(self.lang, letters)
    }

    /// What a common mistake stands for, before all others.
    fn known_mistake(&self, word: &[char]) -> Option<Found> {
        let right =
            match forms::mistakes(self.lang).iter().find(|(wrong, _)| spelled(self.lang, wrong) == word) {
                Some((_, right)) => spelled(self.lang, right),
                // Few keyboards have the letter of cœur.
                None if self.lang == Language::French => {
                    let right: Vec<char> =
                        word.iter().collect::<String>().replace("oe", "œ").chars().collect();
                    Some(right).filter(|right| self.own.contains(right.iter().copied()))?
                }
                None => return None,
            };
        Some(Found { score: i32::MIN, letters: right, name: false })
    }

    /// garnicht: gar nicht.
    fn two_words(&self, word: &[char]) -> Vec<Found> {
        let level = |part: &[char]| {
            let edge = self.own.words.walk(self.own.words.root(), part.iter().copied())?;
            self.own.is_word(edge).then(|| self.own.marks(edge.to).common)
        };
        let pairs = (1..word.len()).filter_map(|at| {
            let (a, b) = word.split_at(at);
            let common = level(a)?.min(level(b)?);
            // Two rare words side by side are chance.
            (common > 1).then(|| Found {
                score: score(SWAP + 4 - common, common),
                letters: [a, &[' '], b].concat(),
                name: false,
            })
        });
        pairs.collect()
    }

    /// Compounds that are not in the list, with one part put right.
    fn mended_compounds(&self, word: &[char]) -> Vec<Found> {
        let Some(shortest) = grammar::shortest_part(self.lang) else { return vec![] };
        let least = shortest.max(3);
        let places = least..word.len().saturating_sub(least - 1);
        // The longest parts that are right leave the least to look for.
        let starts = places.clone().rev().filter(|&at| self.is_part(&word[..at], Part::Begin)).take(2);
        let ends = places.clone().filter(|&at| self.is_part(&word[at..], Part::End)).take(2);
        let (starts, ends): (Vec<usize>, Vec<usize>) = (starts.collect(), ends.collect());
        let last = starts.iter().map(|&at| (at..word.len(), Part::End));
        let first = ends.iter().map(|&at| (0..at, Part::Begin));
        let between = starts.iter().flat_map(|&a| ends.iter().map(move |&b| (a..b, Part::Middle)));
        let mut found = vec![];
        for (wrong, part) in last.chain(first).chain(between.filter(|(wrong, _)| wrong.len() >= shortest)) {
            let mut search = Search::new(&self.own, &word[wrong.clone()]);
            search.limit = EDIT;
            search.part = Some(part);
            search.visit(self.own.words.root(), false);
            found.extend(search.found.into_iter().map(|f| Found {
                score: f.score + i32::from(MENDED),
                letters: [&word[..wrong.start], &f.letters, &word[wrong.end..]].concat(),
                name: self.lang == Language::German,
            }));
        }
        found
    }
}
