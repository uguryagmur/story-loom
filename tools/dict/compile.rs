//! Makes the dictionary of a language from a Hunspell one. The forms are not written out one by
//! one, as there are hundreds of millions of them: words that end alike share their endings.

use crate::{automaton::Builder, hunspell::*, letters::*};
use loom_core::Language;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

/// Our own lists for a language.
pub struct Lists<'a> {
    /// Words the source lacks, some with another word whose endings they take.
    pub extra: &'a str,
    /// The same for words that are right, but not worth suggesting.
    pub rare: &'a str,
    /// Wrong words the source has.
    pub reject: &'a str,
    /// The most used words, each with a level.
    pub common: &'a str,
    /// For a source that does not say what compounds are made of: a word is taken for a part of
    /// others when it begins or ends this many in the list.
    pub compounds: Option<(u32, u32)>,
    /// Words that can end any Korean noun, as other nouns can: the received of `고통받다`, a pain
    /// received.
    pub helpers: &'a [&'a str],
}

/// How a word is written decides under which key it is kept; see `crates/spell/src/lexicon.rs`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    Plain,
    Name,
    Mixed,
}

/// Forms that share a prefix, by the end of the word.
struct Endings<'a> {
    /// The letters of the prefix are missing in the forms.
    prefix: Option<&'a Rule>,
    /// Whether the word is complete without any letter more, and the node of all others.
    whole: bool,
    node: u32,
    /// For the few prefixes that have to see the whole form.
    forms: Forms,
}

/// The endings of a word: whether none is one of them, and the node of the others.
type Tail = (bool, u32);
/// Some flags, the end of a word before them, the way it is written, whether it is the word itself.
type Place = (Vec<Flag>, String, Kind, bool);
type Shared<'a> = Rc<Vec<Endings<'a>>>;
type Forms = Vec<(String, Uses)>;

struct Compiler<'a> {
    lang: Language,
    source: &'a Hunspell,
    builder: Builder,
    /// All forms begin with one of these and end with something in the node.
    starts: Vec<(String, bool, u32)>,
    /// What [`Hunspell::reach`] and [`Hunspell::is_simple`] say of some flags.
    reach: HashMap<Vec<Flag>, (usize, bool)>,
    /// By the flags, the end of the word and the way it is written.
    endings: HashMap<(&'a [Flag], String, Kind), Shared<'a>>,
    tails: HashMap<Place, Tail>,
    /// Many ends of words take the same endings.
    shared: HashMap<(Vec<*const Rule>, Place), Tail>,
}

/// `sources` are for one language: the Spanish of Spain and that of America.
pub fn compile(lang: Language, sources: &[Hunspell], lists: &Lists) -> Vec<u8> {
    let mut builder = Builder::default();
    let mut root = 0;
    for source in sources {
        let words;
        (builder, words) = words_of(lang, source, lists.extra, builder);
        root = builder.merge(root, words);
    }
    if !lists.rare.is_empty() {
        for source in sources {
            let source = source.as_rare();
            let mut rare = Compiler::new(lang, &source, builder);
            rare.add_extra(lists.rare);
            let words;
            (builder, words) = rare.finish();
            root = builder.merge(root, words);
        }
    }
    if let Some(often) = lists.compounds {
        let ends;
        (root, ends) = with_compounds(&mut builder, root, often);
        for source in sources {
            let words;
            (builder, words) = words_of(lang, &source.as_ends(&ends), "", builder);
            root = builder.merge(root, words);
        }
    }
    if !lists.helpers.is_empty() {
        let nouns = nouns(&builder, root, sources, &[lists.extra, lists.rare].concat());
        root = with_words(&mut builder, root, nouns.iter().map(|noun| format!("{noun}#b")));
        let helpers = lists.helpers.iter().map(|word| spelled(lang, word).into_iter().collect());
        let helpers = helpers.chain(nouns).collect();
        for source in sources {
            let words;
            (builder, words) = words_of(lang, &source.as_ends(&helpers), "", builder);
            root = builder.merge(root, words);
        }
    }
    let root = with_lists(lang, &mut builder, root, lists);
    builder.finish(root)
}

fn with_words(builder: &mut Builder, root: u32, words: impl Iterator<Item = String>) -> u32 {
    let words: BTreeSet<String> = words.collect();
    let words = builder.words(words.iter().map(String::as_str));
    builder.merge(root, words)
}

/// The Korean words of two syllables or more that can be an object.
fn nouns(builder: &Builder, root: u32, sources: &[Hunspell], extra: &str) -> BTreeSet<String> {
    let particles = ["을", "를"].map(|p| spelled(Language::Korean, p).into_iter().collect::<String>());
    let ours =
        lines(extra).filter_map(|l| l.split_once(' ')).map(|(word, _)| spelled(Language::Korean, word));
    let theirs = sources.iter().flat_map(Hunspell::entries).map(|(word, _)| word.clone());
    theirs
        .chain(ours.map(String::from_iter))
        .filter(|word| word.chars().filter(|c| matches!(c, '\u{1100}'..='\u{1112}')).count() > 1)
        .filter(|word| particles.iter().any(|p| builder.has(root, &format!("{word}{p}"))))
        .collect()
}

fn words_of(lang: Language, source: &Hunspell, extra: &str, builder: Builder) -> (Builder, u32) {
    let mut all = Compiler::new(lang, source, builder);
    let better = all.add_extra(extra);
    for (word, flags) in source.entries() {
        if better.contains(word) {
            continue;
        }
        // BELGIË is forbidden in capitals only; the keys here cannot say that.
        if kind(word) == Kind::Mixed && source.is_forbidden(flags) {
            continue;
        }
        if is_word(lang, word) {
            all.add(word, flags);
        }
        if let Some(word) = older_tone(lang, word) {
            all.add(&word, flags);
        }
    }
    for rule in source.compounds() {
        all.add_compounds(rule);
    }
    all.finish()
}

fn lines(list: &str) -> impl Iterator<Item = &str> {
    list.lines().filter(|l| !l.is_empty() && !l.starts_with("//"))
}

fn is_word(lang: Language, word: &str) -> bool {
    word.chars().all(|c| is_own(lang, c) || matches!(c, '\'' | '-'))
}

fn kind(word: &str) -> Kind {
    let mut letters = word.chars().filter(|c| c.is_alphabetic());
    match (letters.next().is_some_and(char::is_uppercase), letters.any(char::is_uppercase)) {
        (false, false) => Kind::Plain,
        (true, false) => Kind::Name,
        _ => Kind::Mixed,
    }
}

fn key(lang: Language, start: &str, kind: Kind) -> String {
    let name = if kind == Kind::Plain { "" } else { "^" };
    name.chars().chain(start.chars().map(|c| lower_char(lang, c))).collect()
}

/// Vietnamese has two ways to place the sign of the tone: hoà in the list, but also hòa.
fn older_tone(lang: Language, word: &str) -> Option<String> {
    if lang != Language::Vietnamese || word.starts_with("qu") {
        return None;
    }
    let pairs = ["oà òa", "oá óa", "oả ỏa", "oã õa", "oạ ọa", "oè òe", "oé óe", "oẻ ỏe", "oẽ õe", "oẹ ọe"];
    let more = ["uỳ ùy", "uý úy", "uỷ ủy", "uỹ ũy", "uỵ ụy"];
    pairs
        .iter()
        .chain(&more)
        .filter_map(|p| p.split_once(' '))
        .find_map(|(new, old)| Some(format!("{}{old}", word.strip_suffix(new)?)))
}

/// The word without its last letters, and those.
fn split(word: &str, letters: usize) -> (&str, &str) {
    let from = word.chars().count().saturating_sub(letters);
    word.split_at(word.char_indices().nth(from).map_or(word.len(), |(at, _)| at))
}

impl<'a> Compiler<'a> {
    fn new(lang: Language, source: &'a Hunspell, builder: Builder) -> Self {
        Self {
            lang,
            source,
            builder,
            starts: vec![],
            reach: HashMap::new(),
            endings: HashMap::new(),
            tails: HashMap::new(),
            shared: HashMap::new(),
        }
    }

    fn finish(self) -> (Builder, u32) {
        let Compiler { mut builder, mut starts, .. } = self;
        starts.sort_unstable();
        starts.dedup();
        let root = builder.join(starts.iter().map(|(s, whole, node)| (s.as_str(), *whole, *node)));
        (builder, root)
    }

    /// The words of our list that bend like another one. Returned, as they are better than those
    /// of the source.
    fn add_extra(&mut self, extra: &str) -> HashSet<String> {
        let spelled = |word: &str| spelled(self.lang, word).into_iter().collect::<String>();
        let extra = lines(extra).filter_map(|l| l.split_once(' '));
        let extra: Vec<_> = extra.map(|(word, like)| (spelled(word), spelled(like))).collect();
        let models: HashSet<&str> = extra.iter().map(|(_, like)| like.as_str()).collect();
        let source = self.source;
        let models: Vec<_> = source.entries().iter().filter(|(w, _)| models.contains(w.as_str())).collect();
        for (word, like) in &extra {
            for (_, flags) in models.iter().filter(|(other, _)| other == like) {
                self.add_like(word, like, flags);
            }
        }
        extra.into_iter().map(|(word, _)| word).collect()
    }

    fn add(&mut self, word: &str, flags: &'a [Flag]) {
        let kind = kind(word);
        let (reach, simple) = self.reach(flags);
        let (start, end) = split(word, reach);
        if simple {
            let (whole, node) = self.tail(end, flags, kind, true);
            return self.start(start.into(), whole, node, kind);
        }
        let place = (flags, end.to_owned(), kind);
        let endings = match self.endings.get(&place) {
            Some(known) => known.clone(),
            None => {
                let new = Rc::new(self.with_prefixes(end, flags, kind));
                self.endings.insert(place, new.clone());
                new
            }
        };
        for e in endings.iter() {
            match e.prefix {
                None => self.start(start.into(), e.whole, e.node, kind),
                Some(rule) if rule.only_looks_at(start.chars().count()) => {
                    if let Some(start) = rule.prefix(start) {
                        self.start(start, e.whole, e.node, kind);
                    }
                }
                Some(rule) => {
                    let full = e.forms.iter().filter_map(|(form, uses)| {
                        rule.prefix(&format!("{start}{form}")).map(|form| (form, *uses))
                    });
                    let (whole, node) = node(self.lang, &mut self.builder, full, kind);
                    self.start(String::new(), whole, node, kind);
                }
            }
        }
    }

    /// A word with the endings of another one, which has no prefixes.
    fn add_like(&mut self, word: &str, like: &str, flags: &'a [Flag]) {
        let alike = word.chars().rev().zip(like.chars().rev()).take_while(|(a, b)| a == b).count();
        let (_, end) = split(like, self.reach(flags).0);
        let (own, same) = split(end, alike);
        let (whole, node) = self.tail(end, flags, Kind::Plain, true);
        let after = if own.is_empty() { Some((whole, node)) } else { self.builder.after(node, own) };
        let (whole, node) = after.unwrap_or_else(|| panic!("{word} cannot bend like {like}"));
        let start = word.strip_suffix(same).expect("both end alike");
        self.start(start.into(), whole, node, kind(word));
    }

    /// The words a rule allows to be written together: numbers, a verb and its helper.
    fn add_compounds(&mut self, rule: &[(Flag, Repeat)]) {
        // What can follow, from the end of the rule to its beginning.
        let mut after: Tail = (true, 0);
        for &(flag, repeat) in rule.iter().rev() {
            let once = self.part(flag, after);
            after = match repeat {
                Repeat::Once => (false, once),
                Repeat::Maybe => (after.0, self.builder.merge(once, after.1)),
                Repeat::Often => {
                    // Twice is enough for what somebody writes in words.
                    let more = (after.0, self.builder.merge(once, after.1));
                    let twice = self.part(flag, more);
                    (after.0, self.builder.merge(twice, more.1))
                }
            };
        }
        self.starts.push((String::new(), false, after.1));
    }

    /// The words with a flag, each with what can follow; only the last one has endings.
    fn part(&mut self, flag: Flag, after: Tail) -> u32 {
        let source = self.source;
        let mut all = vec![];
        for (word, flags) in source.entries().iter().filter(|(_, flags)| flags.contains(&flag)) {
            if !is_word(self.lang, word) || kind(word) != Kind::Plain {
                continue;
            }
            if after.0 {
                let flags = source.inside(flags);
                let (start, end) = split(word, self.reach(&flags).0);
                let (whole, node) = self.tail(end, &flags, Kind::Plain, true);
                all.push((start, whole, node));
            }
            all.push((word, false, after.1));
        }
        all.sort_unstable();
        self.builder.join(all.into_iter())
    }

    fn start(&mut self, start: String, whole: bool, node: u32, kind: Kind) {
        if kind != Kind::Plain {
            self.starts.push((key(self.lang, &start, kind), whole, node));
        }
        // McDonald also as it is.
        if kind != Kind::Name {
            self.starts.push((start, whole, node));
        }
    }

    fn reach(&mut self, flags: &[Flag]) -> (usize, bool) {
        if let Some(&known) = self.reach.get(flags) {
            return known;
        }
        let new = (self.source.reach(flags), self.source.is_simple(flags));
        self.reach.insert(flags.into(), new);
        new
    }

    /// All endings of a word without prefixes; of a `first` ending also the word itself and the
    /// endings that follow.
    fn tail(&mut self, word: &str, flags: &[Flag], kind: Kind, first: bool) -> Tail {
        let place = (flags.to_vec(), word.to_owned(), kind, first);
        if let Some(&known) = self.tails.get(&place) {
            return known;
        }
        let source = self.source;
        let fitting = source.fitting(word, flags);
        let (start, end) = split(word, fitting.iter().map(|r| r.strips()).max().unwrap_or(0));
        let rules = fitting.iter().map(|r| std::ptr::from_ref(*r)).collect();
        let place_of_rules = (rules, (flags.to_vec(), end.to_owned(), kind, first));
        let (whole, node) = match self.shared.get(&place_of_rules) {
            Some(&known) => known,
            None => {
                let mut forms = source.simple(end, &fitting, flags);
                if !first {
                    forms.remove(0);
                }
                let new = node(self.lang, &mut self.builder, forms.into_iter(), kind);
                self.shared.insert(place_of_rules, new);
                new
            }
        };
        let mut all = vec![(low(self.lang, start, kind), whole, node)];
        if first {
            for (form, flags) in source.chains(word, &fitting, flags) {
                let (start, end) = split(&form, self.reach(&flags).0);
                let (whole, node) = self.tail(end, &flags, kind, false);
                all.push((low(self.lang, start, kind), whole, node));
            }
        }
        all.sort_unstable();
        let whole = all.iter().any(|(start, whole, _)| *whole && start.is_empty());
        let node = self.builder.join(all.iter().map(|(start, whole, node)| (start.as_str(), *whole, *node)));
        self.tails.insert(place, (whole, node));
        (whole, node)
    }

    fn with_prefixes(&mut self, end: &str, flags: &[Flag], kind: Kind) -> Vec<Endings<'a>> {
        let mut all: BTreeMap<usize, (Option<&Rule>, Forms)> = BTreeMap::new();
        for (prefix, form, uses) in self.source.forms(end, flags) {
            let place = prefix.map_or(0, |r| std::ptr::from_ref(r) as usize);
            all.entry(place).or_insert_with(|| (prefix, vec![])).1.push((form, uses));
        }
        all.into_values()
            .map(|(prefix, forms)| {
                let (whole, node) = node(self.lang, &mut self.builder, forms.iter().cloned(), kind);
                Endings { prefix, whole, node, forms: if prefix.is_some() { forms } else { vec![] } }
            })
            .collect()
    }
}

fn low(lang: Language, text: &str, kind: Kind) -> String {
    match kind {
        Kind::Plain => text.into(),
        _ => text.chars().map(|c| lower_char(lang, c)).collect(),
    }
}

/// The node with these endings, and whether nothing at all is among them.
fn node(
    lang: Language,
    builder: &mut Builder,
    forms: impl Iterator<Item = (String, Uses)>,
    kind: Kind,
) -> Tail {
    let mut words = BTreeSet::new();
    for (form, mut uses) in forms {
        if !is_word(lang, &form) {
            continue;
        }
        // “Haupt-” in “Haupt- und Nebensatz” begins a compound, “-satz” ends one.
        let mut form = form.as_str();
        if let Some(short) = form.strip_suffix('-') {
            (form, uses) = (short, Uses { begin: true, ..Uses::default() });
        }
        let form = low(lang, form, kind);
        let marks = [
            (uses.begin, 'b'),
            (uses.middle, 'm'),
            (uses.end, 'e'),
            (uses.taboo, 'x'),
            (uses.forbidden, '!'),
        ];
        words.extend(marks.iter().filter(|m| m.0).map(|m| format!("{form}#{}", m.1)));
        if uses.alone {
            words.insert(form);
        }
    }
    let whole = words.remove("");
    (whole, builder.words(words.iter().map(String::as_str)))
}

/// Marks the words that begin or end others: `skole` and `gård` for `skolegård`. The ends are also
/// returned, for the marks of their other forms.
fn with_compounds(builder: &mut Builder, root: u32, (begins, ends): (u32, u32)) -> (u32, HashSet<String>) {
    const SHORTEST: usize = 3;
    let mut all = HashSet::new();
    builder.each(root, &mut |word| {
        if word.chars().all(char::is_alphabetic) {
            all.insert(word.to_owned());
        }
    });
    let (mut first, mut last) = (HashMap::<&str, u32>::new(), HashMap::<&str, u32>::new());
    for word in &all {
        let letters = word.chars().count();
        for (at, _) in word.char_indices().skip(SHORTEST).take((letters + 1).saturating_sub(2 * SHORTEST)) {
            let (a, b) = word.split_at(at);
            // arbeid-s-plass
            let is_word = all.contains(a) || a.strip_suffix('s').is_some_and(|a| all.contains(a));
            if is_word && all.contains(b) {
                *first.entry(a).or_default() += 1;
                *last.entry(b).or_default() += 1;
            }
        }
    }
    let often = |counts: HashMap<&str, u32>, least: u32| -> HashSet<String> {
        counts.into_iter().filter(|c| c.1 >= least).map(|c| c.0.to_owned()).collect()
    };
    let (first, last) = (often(first, begins), often(last, ends));
    let marks: BTreeSet<String> =
        first.iter().map(|w| format!("{w}#b")).chain(last.iter().map(|w| format!("{w}#e"))).collect();
    let marks = builder.words(marks.iter().map(String::as_str));
    (builder.merge(root, marks), last)
}

fn with_lists(lang: Language, builder: &mut Builder, root: u32, lists: &Lists) -> u32 {
    let mut words = BTreeSet::new();
    for word in lines(lists.extra) {
        let word = word.split(' ').next().unwrap_or(word);
        let word: String = spelled(lang, word).into_iter().collect();
        let kind = kind(&word);
        words.insert(key(lang, &word, kind));
        if kind == Kind::Mixed {
            words.insert(word);
        }
    }
    for word in lines(lists.reject) {
        words.insert(format!("{}#!", spelled(lang, word).into_iter().collect::<String>()));
    }
    let extra = builder.words(words.iter().map(String::as_str));
    let root = builder.merge(root, extra);
    let mut marks = BTreeSet::new();
    for (word, level) in lines(lists.common).filter_map(|l| l.split_once(' ')) {
        let word: String = spelled(lang, word).into_iter().collect();
        if let Some(word) = [word.clone(), format!("^{word}")].into_iter().find(|w| builder.has(root, w)) {
            marks.insert(format!("{word}#{level}"));
        }
    }
    let marks = builder.words(marks.iter().map(String::as_str));
    builder.merge(root, marks)
}
