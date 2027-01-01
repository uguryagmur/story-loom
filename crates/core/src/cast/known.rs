//! Which of the characters and places that have a sheet are in a scene.

use super::{
    deeds::{Deed, deed, happens_in},
    lists::{self, Lists},
    words::{Word, words},
};
use crate::{Book, Language, Node, ParaKind, SheetId, SheetKind, Text, lang};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// How sure it is that somebody is in a scene, and that a place is where it happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sure {
    /// The name stands there. She may only be thought of.
    Named,
    /// She does something in it, or the scene is there and nowhere else.
    Certain,
}

/// The words of a name, and whose it is if it belongs to only one.
type Written = (Vec<String>, Option<SheetId>);

/// How a character is addressed.
#[derive(Default)]
struct Called {
    /// "mrs" of "Mrs Dunmore".
    title: Option<String>,
    /// "Dunmore" of "Mark Dunmore", a name for the whole family.
    family: Option<String>,
}

/// The names of all sheets, ready to be looked for.
pub struct Names {
    language: Language,
    /// By their first word, the longest first. `None` for a name that two sheets share.
    by_word: HashMap<String, Vec<Written>>,
    /// The first words of all names, as they are written when they are no names.
    small: HashSet<String>,
    kinds: BTreeMap<SheetId, SheetKind>,
    /// "mrs", "Dunmore"
    titled: HashMap<(String, String), Option<SheetId>>,
    called: BTreeMap<SheetId, Called>,
}

/// A name in a paragraph, as a range of its words.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub sheet: SheetId,
    pub from: usize,
    pub to: usize,
}

/// Capitals tell a name from a word in most languages. In German every noun has one, and in some
/// scripts there are none.
fn has_telling_capitals(language: Language) -> bool {
    use Language::*;
    !matches!(language, German | Arabic | Chinese | Hindi | Japanese | Korean)
}

impl Names {
    pub fn new(book: &Book) -> Self {
        let lists = lists::of(book.language);
        let mut all: BTreeMap<Vec<String>, Option<SheetId>> = BTreeMap::new();
        let mut short: BTreeMap<Vec<String>, Option<SheetId>> = BTreeMap::new();
        let mut kinds = BTreeMap::new();
        let mut called = BTreeMap::new();
        let mut titled: HashMap<_, Option<SheetId>> = HashMap::new();
        fn add(to: &mut BTreeMap<Vec<String>, Option<SheetId>>, name: Vec<String>, id: SheetId) {
            to.entry(name).and_modify(|e| *e = e.filter(|old| *old == id)).or_insert(Some(id));
        }
        for (id, sheet) in book.sheets.iter().filter(|(_, s)| s.kind != SheetKind::Note) {
            kinds.insert(*id, sheet.kind);
            for name in [&sheet.name].into_iter().chain(&sheet.aliases) {
                let parts = split(name, book.language, lists);
                if let (Some(title), [family]) = (married(name, book.language, lists), &parts[..]) {
                    let whose = titled.entry((title, family.clone())).or_insert(Some(*id));
                    *whose = whose.filter(|old| old == id);
                    add(&mut short, parts, *id);
                } else if parts.iter().map(|p| p.chars().count()).sum::<usize>() >= 2 {
                    add(&mut all, parts, *id);
                }
            }
            let parts = split(&sheet.name, book.language, lists);
            let family = parts.last().filter(|_| parts.len() > 1).cloned();
            called.insert(*id, Called { title: married(&sheet.name, book.language, lists), family });
            if sheet.kind == SheetKind::Character && parts.len() > 1 {
                for part in [parts.first(), parts.last()].into_iter().flatten() {
                    let capital = part.chars().next().is_some_and(char::is_uppercase);
                    if capital && part.chars().count() >= 2 {
                        add(&mut short, vec![part.clone()], *id);
                    }
                }
            }
        }
        // "Elif" alone is the sheet of that name before it is the first name of another.
        for (name, id) in short {
            all.entry(name).or_insert(id);
        }
        let mut by_word: HashMap<String, Vec<_>> = HashMap::new();
        for (name, id) in all {
            by_word.entry(name[0].clone()).or_default().push((name, id));
        }
        by_word.values_mut().for_each(|v| v.sort_by_key(|(n, _)| std::cmp::Reverse(n.len())));
        let small = by_word.keys().map(|w| lang::lower(book.language, w)).collect();
        Self { language: book.language, by_word, small, kinds, titled, called }
    }

    pub fn is_empty(&self) -> bool {
        self.by_word.is_empty()
    }
    pub fn kind(&self, id: SheetId) -> Option<SheetKind> {
        self.kinds.get(&id).copied()
    }

    /// The names in a paragraph. A name inside a longer one that nobody knows is left out:
    /// "Deniz Kaya" need not be Deniz.
    pub fn hits(&self, words: &[Word]) -> Vec<Hit> {
        let lists = lists::of(self.language);
        let mut out = vec![];
        let mut i = 0;
        while i < words.len() {
            let Some((len, sheet)) = self.at(words, i) else {
                i += 1;
                continue;
            };
            let to = i + len;
            let title =
                i.checked_sub(1).map(|t| lang::lower(self.language, words[t].stem)).filter(|_| len == 1);
            let of_title = title.and_then(|t| self.titled.get(&(t, words[i].stem.to_owned())));
            let sheet = of_title.copied().unwrap_or(sheet);
            let titled = |w: &Word| {
                lists.is_some_and(|l| w.is(self.language, l.titles) || w.is(self.language, l.titles_after))
            };
            let joined = |w: &Word, gap: &str| matches!(gap, " " | "-") && w.capital() && !titled(w);
            let more = has_telling_capitals(self.language)
                && ((i > 0
                    && !words[i - 1].first
                    && joined(&words[i - 1], words[i].gap)
                    && words[i - 1].tail.is_empty()
                    && words[i - 1].stem != "I")
                    || (words[to - 1].tail.is_empty()
                        && words.get(to).is_some_and(|w| joined(w, w.gap) && w.stem != "I")));
            let other = |id: SheetId| lists.is_some_and(|l| self.is_relative(words, i, len, id, l));
            if let Some(sheet) = sheet.filter(|id| !more && !other(*id)) {
                out.push(Hit { sheet, from: i, to });
            }
            i = to;
        }
        out
    }

    /// "Mr Calloway" need not be Hope Calloway, and "Mrs Dunmore" is not Mr Dunmore.
    fn is_relative(&self, words: &[Word], i: usize, len: usize, id: SheetId, lists: &Lists) -> bool {
        let title = i.checked_sub(1).map(|t| &words[t]).filter(|w| w.is(self.language, lists.married));
        let (Some(title), Some(called), 1) = (title, self.called.get(&id), len) else { return false };
        match &called.title {
            Some(own) => *own != lang::lower(self.language, title.stem),
            None => called.family.as_deref() == Some(words[i].stem),
        }
    }

    fn at(&self, words: &[Word], i: usize) -> Option<(usize, Option<SheetId>)> {
        let names = self.by_word.get(words[i].stem)?;
        let fits = |name: &Vec<String>| {
            words.len() >= i + name.len()
                && name.iter().zip(&words[i..]).enumerate().all(|(n, (part, w))| {
                    let inner = n + 1 < name.len();
                    part == w.stem
                        && (!inner || w.tail.is_empty())
                        && (n == 0 || w.gap.trim().is_empty() || matches!(w.gap, ". " | "-"))
                })
        };
        names.iter().find(|(name, _)| fits(name)).map(|(name, id)| (name.len(), *id))
    }

    /// Who and what a text names, and how sure it is that they are in it.
    pub fn read(&self, text: &Text) -> BTreeMap<SheetId, Sure> {
        #[derive(Default)]
        struct Seen {
            told: usize,
            /// In a place where the capital can only be that of a name.
            clear: bool,
            speaks: bool,
            /// The paragraphs in which she does something. All in one may be a memory.
            acts: BTreeSet<usize>,
            /// Done by somebody who can be seen, not only heard on the phone.
            seen: BTreeSet<usize>,
            /// The paragraphs that happen there.
            inside: BTreeSet<usize>,
        }
        let lists = lists::of(self.language);
        let mut seen: BTreeMap<SheetId, Seen> = BTreeMap::new();
        if self.is_empty() {
            return BTreeMap::new();
        }
        let paras = text.paras().iter().filter(|p| !p.is_block() && !matches!(p.kind, ParaKind::Heading(_)));
        let read: Vec<Vec<Word>> = paras.map(|p| words(&p.text, self.language, lists)).collect();
        let turkish = self.language == Language::Turkish;
        let narrated = || read.iter().flatten().filter(|w| !w.spoken);
        let phone = lists.is_some_and(|l| {
            narrated().any(|w| {
                let word = lang::lower(self.language, w.stem);
                // "Telefonlarına cevap vermiyordu" is no call.
                l.phone.iter().any(|p| word.starts_with(p) && !word.starts_with(&format!("{p}lar")))
            })
        });
        // "Deniz" in a scene with a "deniz" may be the sea at the start of a sentence.
        let small: HashSet<&str> = read
            .iter()
            .flatten()
            .filter(|w| !w.capital() && self.small.contains(w.stem))
            .map(|w| w.stem)
            .collect();
        for (nr, words) in read.iter().enumerate() {
            for hit in self.hits(words) {
                let (first, last) = (&words[hit.from], &words[hit.to - 1]);
                if first.spoken {
                    continue;
                }
                let s = seen.entry(hit.sheet).or_default();
                s.told += 1;
                s.clear |= !first.first || !last.tail.is_empty() || hit.to - hit.from > 1;
                let Some(lists) = lists else { continue };
                let is_word = || {
                    let word = lang::lower(self.language, first.stem);
                    let titled = words.get(hit.to).is_some_and(|w| w.is(self.language, lists.titles_after));
                    hit.to - hit.from == 1
                        && !titled
                        && (small.contains(word.as_str()) || lists.ordinary.contains(&word.as_str()))
                };
                let deed = deed(words, hit.from, hit.to, self.language, lists);
                s.clear |= deed.is_some() && !is_word();
                match deed {
                    Some(Deed::Speaks) => s.speaks = true,
                    Some(Deed::Acts) => {
                        s.acts.insert(nr);
                        s.seen.insert(nr);
                    }
                    Some(Deed::Vague) if !is_word() => {
                        s.acts.insert(nr);
                        // In Turkish only the word makes it vague; in English the verb is unknown.
                        if turkish {
                            s.seen.insert(nr);
                        }
                    }
                    _ => {}
                }
                if happens_in(words, hit.from, hit.to, self.language, lists) {
                    s.inside.insert(nr);
                }
            }
        }
        // "Deniz maviydi": in Turkish the sea can do what a Deniz does.
        seen.retain(|_, s| s.clear || ((!s.acts.is_empty() || s.speaks) && s.told > 1 && !turkish));
        let places = seen.keys().filter(|id| self.kinds[id] == SheetKind::Place).count();
        let there = |s: &Seen| s.told > 1 && (s.speaks || s.acts.len() > 1) && (s.seen.len() > 1 || !phone);
        // A scene says where it is when it begins, or keeps saying so.
        let here = |s: &Seen| s.inside.contains(&0) || s.inside.len() > 1;
        let sure = |id: &SheetId, s: &Seen| match self.kinds[id] {
            SheetKind::Character if there(s) => Sure::Certain,
            SheetKind::Place if here(s) && places == 1 => Sure::Certain,
            _ => Sure::Named,
        };
        seen.iter().map(|(id, s)| (*id, sure(id, s))).collect()
    }

    /// Puts in who is certainly in a scene and where it is, unless the author has chosen a place or
    /// the program has done it before. Returns whether anything was missing.
    pub fn fill(&self, n: &mut Node) -> bool {
        let found = self.missing(n);
        for id in &found {
            n.filled.insert(*id);
            match self.kinds[id] {
                SheetKind::Place => n.place = Some(*id),
                _ => _ = n.characters.insert(*id),
            }
        }
        !found.is_empty()
    }
    pub fn missing(&self, n: &Node) -> Vec<SheetId> {
        let open = |id: &SheetId| match self.kinds[id] {
            SheetKind::Place => n.place.is_none(),
            _ => !n.characters.contains(id) && n.pov != Some(*id),
        };
        let found = self.read(&n.text.settled(false)).into_iter().filter(|(_, sure)| *sure == Sure::Certain);
        found.map(|f| f.0).filter(|id| !n.filled.contains(id) && open(id)).collect()
    }
}

/// The title of a name that its whole family shares: "mrs" of "Mrs Dunmore".
fn married(name: &str, language: Language, lists: Option<&Lists>) -> Option<String> {
    let words = words(name, language, lists);
    let first = words.first().filter(|w| lists.is_some_and(|l| w.is(language, l.married)))?;
    Some(lang::lower(language, first.stem))
}

/// The words of a name, without a title before it.
pub fn split(name: &str, language: Language, lists: Option<&Lists>) -> Vec<String> {
    let name = lang::composed(name);
    let words = words(&name, language, lists);
    let titles = words.iter().take_while(|w| lists.is_some_and(|l| w.is(language, l.titles))).count();
    let skip = if titles < words.len() { titles } else { 0 };
    words[skip..].iter().map(|w| w.stem.to_owned()).collect()
}
