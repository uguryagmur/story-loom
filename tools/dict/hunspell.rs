//! Reads a Hunspell dictionary and gives all its forms.

use std::collections::{HashMap, HashSet};

/// A flag in one of the ways of writing them: a letter, two letters or a number.
pub type Flag = u32;

/// A prefix or an ending.
#[derive(Clone, Default)]
pub struct Rule {
    crosses: bool,
    strip: String,
    pub add: String,
    condition: Vec<(bool, Vec<char>)>,
    /// What the form can do next.
    flags: Vec<Flag>,
}

/// The flags with a meaning of their own.
#[derive(Clone, Default)]
struct Special {
    forbidden: Option<Flag>,
    needs_affix: Option<Flag>,
    circumfix: Option<Flag>,
    taboo: Option<Flag>,
    only_inside: Option<Flag>,
    permit: Option<Flag>,
    any: Option<Flag>,
    begin: Option<Flag>,
    middle: Option<Flag>,
    end: Option<Flag>,
}

#[derive(Clone, Default)]
pub struct Hunspell {
    kind: Kind,
    aliases: Vec<Vec<Flag>>,
    ignore: Vec<char>,
    prefixes: HashMap<Flag, Vec<Rule>>,
    suffixes: HashMap<Flag, Vec<Rule>>,
    special: Special,
    entries: Vec<(String, Vec<Flag>)>,
    compounds: Vec<Vec<(Flag, Repeat)>>,
}

/// How often a part of a compound rule can come.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Repeat {
    Once,
    Maybe,
    Often,
}

#[derive(Clone, Copy, Default)]
enum Kind {
    #[default]
    Letter,
    Long,
    Number,
}

/// What a form may be used for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Uses {
    pub alone: bool,
    pub begin: bool,
    pub middle: bool,
    pub end: bool,
    pub taboo: bool,
    pub forbidden: bool,
}

impl Rule {
    fn fits(&self, word: &[char]) -> bool {
        let end = |letters: usize| word.len().checked_sub(letters).map(|from| &word[from..]);
        end(self.condition.len())
            .is_some_and(|end| end.iter().zip(&self.condition).all(|(c, (not, set))| set.contains(c) != *not))
            && end(self.strip.chars().count()).is_some_and(|end| self.strip.chars().eq(end.iter().copied()))
    }
    fn suffix(&self, word: &str) -> Option<String> {
        let letters: Vec<char> = word.chars().collect();
        let stem = word.strip_suffix(self.strip.as_str()).filter(|_| self.fits(&letters))?;
        Some(format!("{stem}{}", self.add))
    }
    pub fn strips(&self) -> usize {
        self.strip.chars().count()
    }
    /// Whether the letters it looks at and takes away are all in the first `letters` of a word.
    pub fn only_looks_at(&self, letters: usize) -> bool {
        self.strip.chars().count().max(self.condition.len()) <= letters
    }
    pub fn prefix(&self, word: &str) -> Option<String> {
        let stem = word.strip_prefix(self.strip.as_str())?;
        let mut letters = word.chars();
        let fits =
            self.condition.iter().all(|(not, set)| letters.next().is_some_and(|c| set.contains(&c) != *not));
        fits.then(|| format!("{}{stem}", self.add))
    }
}

fn condition(text: &str) -> Vec<(bool, Vec<char>)> {
    let mut out = vec![];
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        out.push(match c {
            '.' => (true, vec![]),
            '[' => {
                let set: Vec<char> = chars.by_ref().take_while(|&c| c != ']').collect();
                match set.split_first() {
                    Some(('^', rest)) => (true, rest.to_vec()),
                    _ => (false, set),
                }
            }
            _ => (false, vec![c]),
        });
    }
    // `.` alone asks for nothing, not even for a letter.
    if text == "." { vec![] } else { out }
}

impl Hunspell {
    /// `clean` brings a word into the letters the program compares.
    pub fn new(aff: &str, dic: &str, clean: &dyn Fn(&str) -> String) -> Self {
        let mut all = Self::default();
        let mut crosses = false;
        for line in aff.lines() {
            let part: Vec<&str> = line.trim_start_matches('\u{feff}').split_whitespace().collect();
            let mut special = |slot: fn(&mut Special) -> &mut Option<Flag>| {
                let flag = all.flags(part.get(1).copied().unwrap_or("")).first().copied();
                *slot(&mut all.special) = flag;
            };
            match part[..] {
                ["FLAG", "long", ..] => all.kind = Kind::Long,
                ["FLAG", "num", ..] => all.kind = Kind::Number,
                ["IGNORE", letters, ..] => all.ignore = letters.chars().collect(),
                ["AF", flags, ..] => {
                    let flags = all.flags(flags);
                    all.aliases.push(flags);
                }
                ["FORBIDDENWORD", ..] => special(|s| &mut s.forbidden),
                ["NEEDAFFIX" | "PSEUDOROOT", ..] => special(|s| &mut s.needs_affix),
                ["CIRCUMFIX", ..] => special(|s| &mut s.circumfix),
                ["NOSUGGEST", ..] => special(|s| &mut s.taboo),
                ["COMPOUNDRULE", rule, ..] if rule.parse::<u32>().is_err() || !crosses => {
                    let rule = all.compound_rule(rule);
                    all.compounds.push(rule);
                }
                ["ONLYINCOMPOUND", ..] => special(|s| &mut s.only_inside),
                ["COMPOUNDPERMITFLAG", ..] => special(|s| &mut s.permit),
                ["COMPOUNDFLAG", ..] => special(|s| &mut s.any),
                ["COMPOUNDBEGIN", ..] => special(|s| &mut s.begin),
                ["COMPOUNDMIDDLE", ..] => special(|s| &mut s.middle),
                ["COMPOUNDEND", ..] => special(|s| &mut s.end),
                ["PFX" | "SFX", _, yes @ ("Y" | "N"), count, ..] if count.parse::<u32>().is_ok() => {
                    crosses = yes == "Y";
                }
                [kind @ ("PFX" | "SFX"), flag, strip, add, ref rest @ ..] => {
                    let (add, flags) = add.split_once('/').unwrap_or((add, ""));
                    // The program takes l’ and dell’ off itself.
                    if kind == "PFX" && clean(add).ends_with('\'') {
                        continue;
                    }
                    let rule = Rule {
                        crosses,
                        strip: if strip == "0" { String::new() } else { all.plain(&clean(strip)) },
                        add: if add == "0" { String::new() } else { all.plain(&clean(add)) },
                        condition: condition(rest.first().filter(|w| !w.starts_with('#')).unwrap_or(&".")),
                        flags: all.aliased(flags),
                    };
                    let flag = all.flags(flag)[0];
                    let rules = if kind == "PFX" { &mut all.prefixes } else { &mut all.suffixes };
                    rules.entry(flag).or_default().push(rule);
                }
                _ => {}
            }
        }
        // The first alias is their number.
        for line in dic.lines().skip(1) {
            let line = line.split('\t').next().unwrap_or("").trim();
            // A slash that belongs to the word has a backslash before it.
            let (word, flags) = line.split_once('/').unwrap_or((line, ""));
            let word = word.split("  ").next().unwrap_or("");
            let flags = flags.split_whitespace().next().unwrap_or("");
            if !word.is_empty() && !word.ends_with('\\') {
                let entry = (all.plain(&clean(word)), all.aliased(flags));
                all.entries.push(entry);
            }
        }
        all
    }

    /// Lets every ending that closes with `old` close with `new`, too.
    pub fn vary(&mut self, old: &str, new: &str) {
        for rules in self.suffixes.values_mut() {
            let more = rules.iter().filter_map(|rule| {
                let add = format!("{}{new}", rule.add.strip_suffix(old)?);
                Some(Rule { add, ..rule.clone() })
            });
            let more: Vec<_> = more.collect();
            rules.extend(more);
        }
    }

    fn plain(&self, word: &str) -> String {
        word.chars().filter(|c| !self.ignore.contains(c)).collect()
    }

    fn flags(&self, text: &str) -> Vec<Flag> {
        match self.kind {
            Kind::Letter => text.chars().map(u32::from).collect(),
            Kind::Long => {
                let letters: Vec<char> = text.chars().collect();
                letters.chunks(2).map(|c| c.iter().fold(0, |sum, &c| sum << 16 | u32::from(c))).collect()
            }
            Kind::Number => text.split(',').filter_map(|n| n.parse().ok()).collect(),
        }
    }
    /// `(26)?(25)?(12)*` or, with letters as flags, `4?5*Y`.
    fn compound_rule(&self, text: &str) -> Vec<(Flag, Repeat)> {
        let mut out: Vec<(Flag, Repeat)> = vec![];
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            match (c, out.last_mut()) {
                ('*', Some(last)) => last.1 = Repeat::Often,
                ('?', Some(last)) => last.1 = Repeat::Maybe,
                ('(', _) => {
                    let flag: String = chars.by_ref().take_while(|&c| c != ')').collect();
                    out.extend(self.flags(&flag).first().map(|&f| (f, Repeat::Once)));
                }
                _ => out.push((u32::from(c), Repeat::Once)),
            }
        }
        out
    }
    fn aliased(&self, text: &str) -> Vec<Flag> {
        match text.parse::<usize>() {
            Ok(n) if !self.aliases.is_empty() => self.aliases.get(n).cloned().unwrap_or_default(),
            _ => self.flags(text),
        }
    }

    /// The words of the list with their flags.
    pub fn entries(&self) -> &[(String, Vec<Flag>)] {
        &self.entries
    }

    /// Which words can stand in a row, by their flags.
    pub fn compounds(&self) -> &[Vec<(Flag, Repeat)>] {
        &self.compounds
    }

    /// The flags of a word inside of a compound.
    pub fn inside(&self, flags: &[Flag]) -> Vec<Flag> {
        flags.iter().copied().filter(|&f| Some(f) != self.special.only_inside).collect()
    }

    /// How many letters at the end of a word its endings look at or change.
    pub fn reach(&self, flags: &[Flag]) -> usize {
        let prefixes = self.prefixes_of(flags).into_iter().flat_map(|r| self.suffixes_of(&r.flags));
        let first = self.suffixes_of(flags).into_iter().chain(prefixes);
        let need = |r: &Rule| r.condition.len().max(r.strip.chars().count());
        let all = first.map(|r| {
            let more = self.suffixes_of(&r.flags).into_iter().map(need).max().unwrap_or(0);
            need(r).max(r.strip.chars().count() + more.saturating_sub(r.add.chars().count()))
        });
        all.max().unwrap_or(0)
    }

    fn prefixes_of(&self, flags: &[Flag]) -> Vec<&Rule> {
        flags.iter().filter_map(|f| self.prefixes.get(f)).flatten().collect()
    }
    fn suffixes_of(&self, flags: &[Flag]) -> Vec<&Rule> {
        flags.iter().filter_map(|f| self.suffixes.get(f)).flatten().collect()
    }

    /// What a form can be used for, None if it is not finished.
    fn uses(&self, flags: &[Flag], prefix: Option<&Rule>, last: Option<&Rule>) -> Option<Uses> {
        let s = &self.special;
        let has = |list: &[Flag], flag: Option<Flag>| flag.is_some_and(|f| list.contains(&f));
        let affixes = || prefix.into_iter().chain(last);
        let unfinished = match (prefix, last) {
            (None, None) => has(flags, s.needs_affix),
            (Some(_), Some(_)) => false,
            _ => affixes().any(|r| has(&r.flags, s.needs_affix)),
        };
        let round = |r: Option<&Rule>| r.is_some_and(|r| has(&r.flags, s.circumfix));
        if unfinished || round(prefix) != round(last) {
            return None;
        }
        if self.is_forbidden(flags) {
            return Some(Uses { forbidden: true, ..Uses::default() });
        }
        let can = |flag| has(flags, flag) || affixes().any(|r| has(&r.flags, flag));
        let open = |r: Option<&Rule>| r.is_none_or(|r| has(&r.flags, s.permit));
        let any = can(s.any);
        Some(Uses {
            alone: !can(s.only_inside),
            begin: (any || can(s.begin)) && open(last),
            middle: (any || can(s.middle)) && open(last) && open(prefix),
            end: (any || can(s.end)) && open(prefix),
            taboo: has(flags, s.taboo),
            forbidden: false,
        })
    }

    /// The entries that are among `words`, all their forms marked as ends of compounds.
    pub fn as_ends(&self, words: &HashSet<String>) -> Self {
        const END: Flag = Flag::MAX;
        let mut out = self.clone();
        out.special.end = Some(END);
        out.entries.retain(|(word, _)| words.contains(word));
        out.entries.iter_mut().for_each(|(_, flags)| flags.push(END));
        out
    }

    /// The same, but no form is to be suggested.
    pub fn as_rare(&self) -> Self {
        const RARE: Flag = Flag::MAX;
        let mut out = self.clone();
        out.special.taboo = Some(RARE);
        out.entries.iter_mut().for_each(|(_, flags)| flags.push(RARE));
        out
    }

    pub fn is_forbidden(&self, flags: &[Flag]) -> bool {
        self.special.forbidden.is_some_and(|f| flags.contains(&f))
    }

    /// Whether there are no prefixes, so that [`Hunspell::simple`] and [`Hunspell::chains`] give
    /// all forms. Some languages have too many of them for [`Hunspell::forms`].
    pub fn is_simple(&self, flags: &[Flag]) -> bool {
        self.prefixes_of(flags).is_empty()
            && self.suffixes_of(flags).iter().all(|r| self.prefixes_of(&r.flags).is_empty())
    }

    /// The endings that fit a word.
    pub fn fitting(&self, word: &str, flags: &[Flag]) -> Vec<&Rule> {
        let end: Vec<char> = word.chars().collect();
        self.suffixes_of(flags).into_iter().filter(|r| r.fits(&end)).collect()
    }

    /// The word and its forms with one ending. Of the word only the letters are needed that the
    /// endings take away.
    pub fn simple(&self, word: &str, fitting: &[&Rule], flags: &[Flag]) -> Vec<(String, Uses)> {
        let own = self.uses(flags, None, None).map(|uses| (word.to_owned(), uses));
        let forms = fitting.iter().filter_map(|rule| {
            let stem = word.strip_suffix(rule.strip.as_str())?;
            Some((format!("{stem}{}", rule.add), self.uses(flags, None, Some(rule))?))
        });
        own.into_iter().chain(forms).collect()
    }

    /// The forms that can take a second ending, with the flags for it.
    pub fn chains(&self, word: &str, fitting: &[&Rule], flags: &[Flag]) -> Vec<(String, Vec<Flag>)> {
        let s = &self.special;
        let own = [s.only_inside, s.taboo, s.any, s.begin, s.middle, s.end];
        let own: Vec<Flag> = flags.iter().filter(|f| own.contains(&Some(**f))).copied().collect();
        let of_first = [s.any, s.begin, s.middle, s.end, s.needs_affix, s.only_inside];
        let chains = fitting.iter().filter(|r| r.flags.iter().any(|f| self.suffixes.contains_key(f)));
        let next = chains.filter_map(|rule| {
            let stem = word.strip_suffix(rule.strip.as_str())?;
            let more = rule.flags.iter().filter(|f| !of_first.contains(&Some(**f)));
            Some((format!("{stem}{}", rule.add), own.iter().chain(more).copied().collect()))
        });
        next.collect()
    }

    /// All forms of a word, or of the end of one that is as long as [`Hunspell::reach`]. Those
    /// that need a prefix come with it, but without its letters.
    pub fn forms(&self, word: &str, flags: &[Flag]) -> Vec<(Option<&Rule>, String, Uses)> {
        // Each form without a prefix and the rules it is made with.
        let mut stems: Vec<(String, Vec<&Rule>)> = vec![(word.into(), vec![])];
        for first in self.suffixes_of(flags) {
            let Some(form) = first.suffix(word) else { continue };
            for second in self.suffixes_of(&first.flags) {
                stems.extend(second.suffix(&form).map(|form| (form, vec![first, second])));
            }
            stems.push((form, vec![first]));
        }
        let mut out = vec![];
        let own = self.prefixes_of(flags);
        for (form, with) in &stems {
            let last = with.last().copied();
            out.extend(self.uses(flags, None, last).map(|uses| (None, form.clone(), uses)));
            if with.iter().any(|r| !r.crosses) {
                continue;
            }
            let more = with.iter().flat_map(|r| self.prefixes_of(&r.flags));
            for rule in own.iter().copied().chain(more).filter(|r| with.is_empty() || r.crosses) {
                if with.is_empty() {
                    for suffix in self.suffixes_of(&rule.flags) {
                        let full = suffix.suffix(form).zip(self.uses(flags, Some(rule), Some(suffix)));
                        out.extend(full.map(|(form, uses)| (Some(rule), form, uses)));
                    }
                }
                out.extend(self.uses(flags, Some(rule), last).map(|uses| (Some(rule), form.clone(), uses)));
            }
        }
        out
    }
}
