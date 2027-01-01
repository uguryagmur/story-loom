//! New characters and places in the text, and what it says about them.

use super::{
    deeds::{Deed, deed, is_inside},
    known::{Names, Sure},
    lists::{self, Lists},
    words::{Word, sentence, words},
};
use crate::{
    Book, Language, Node, NodeId, Para, ParaKind, Relation, RelationKind, SheetId, SheetKind, Span, lang,
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    sync::Arc,
};

/// How often a name must be there before it is worth a question.
const LEAST: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum About {
    Age,
    Occupation,
}

/// Something the text says about somebody, with the sentence that says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    pub about: About,
    pub value: String,
    pub says: String,
    pub scene: NodeId,
}

/// `of` has this relative: "sister" is the word of the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kin {
    pub name: String,
    pub word: String,
    pub says: String,
}

/// A character or place the text knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The sheet that is there already, whose empty fields can be filled.
    pub sheet: Option<SheetId>,
    pub kind: SheetKind,
    pub name: String,
    pub times: usize,
    /// A sentence that shows why this is a person or a place.
    pub says: String,
    pub facts: Vec<Fact>,
    pub kin: Vec<Kin>,
}

#[derive(Default)]
struct Candidate {
    times: usize,
    /// At least once its capital can only be that of a name.
    clear: bool,
    person: usize,
    /// Of these, the times that no thing could be meant, even if the name is a word as well.
    surely: usize,
    place: usize,
    says: String,
}

/// The texts of all scenes, word by word.
fn paragraphs(book: &Book) -> impl Iterator<Item = (NodeId, &Arc<Para>)> {
    let all =
        book.scenes().into_iter().flat_map(|id| book.node(id).text.paras().iter().map(move |p| (id, p)));
    all.filter(|(_, p)| !p.is_block() && !matches!(p.kind, ParaKind::Heading(_)))
}

/// What the text has to say that is not in the sheets yet, the most frequent first. Facts are only
/// found in English and Turkish.
pub fn suggest(book: &Book) -> Vec<Found> {
    let Some(lists) = lists::of(book.language) else { return vec![] };
    let language = book.language;
    let known = Names::new(book);
    let seen = Seen::of(book, lists);
    let mut found: BTreeMap<Vec<String>, Candidate> = BTreeMap::new();
    for (_, p) in paragraphs(book) {
        let words = words(&p.text, language, Some(lists));
        let taken: BTreeSet<usize> = known.hits(&words).iter().flat_map(|h| h.from..h.to).collect();
        for run in runs(&words, language, lists, &seen) {
            if run.clone().any(|i| taken.contains(&i)) {
                continue;
            }
            let (from, to) = (run.start, run.end);
            let mut name: Vec<String> = vec![];
            for (n, w) in words[run].iter().enumerate() {
                match name.last_mut().filter(|_| n > 0 && w.gap == "-") {
                    Some(last) => *last += &format!("-{}", w.stem),
                    None => name.push(w.stem.to_owned()),
                }
            }
            // "Mr Mercer" and "Mrs Mercer" are two people, and neither need be Will Mercer.
            let title = from.checked_sub(1).map(|i| &words[i]).filter(|w| w.is(language, lists.married));
            if let Some(title) = title.filter(|_| to - from == 1) {
                name.insert(0, format!("{}{}", title.stem, words[from].gap.trim_end()));
            }
            let c = found.entry(name.clone()).or_default();
            // The first word of a sentence has its capital anyway.
            let clear = !words[from].first || to - from > 1 || !words[to - 1].tail.is_empty();
            c.times += 1;
            c.clear |= clear;
            let title = |i: usize, list| words.get(i).is_some_and(|w: &Word| w.is(language, list));
            let titled = (from > 0
                && words[from].gap.trim_matches(['.', ' ']).is_empty()
                && title(from - 1, lists.titles))
                || (words.get(to).is_some_and(|w| w.gap == " " && w.capital())
                    && title(to, lists.titles_after));
            // "his brother Kerem", "the fisherman Kerem"
            let said = from > 0
                && words[from].gap == " "
                && !words[from - 1].capital()
                && (title(from - 1, lists.family) || title(from - 1, lists.jobs));
            let deed = deed(&words, from, to, language, lists);
            let surely = titled || said || matches!(deed, Some(Deed::Speaks | Deed::Acts));
            let person = surely || deed.is_some();
            let called =
                lists.places.contains(&lang::lower(language, name.last().map_or("", |n| n)).as_str());
            let place = is_inside(&words, from, to, language, lists) || (called && name.len() > 1);
            c.person += usize::from(person);
            c.surely += usize::from(surely);
            c.place += usize::from(place);
            if c.says.is_empty() && (person || place) {
                c.says = quoted(&p.text, &words, from);
            }
        }
    }
    join(&mut found, language, lists);
    let mut out = vec![];
    for (name, c) in found {
        let common = name.len() == 1
            && (c.surely < 3 || seen.capital.get(&name[0]).is_none_or(|n| *n < 2))
            && seen.small.get(&lang::lower(language, &name[0])).copied().unwrap_or(0) * 4 > c.times;
        let kind = match (c.person, c.place) {
            (p, l) if p >= 2 && p >= 3 * l => SheetKind::Character,
            (p, l) if l >= 2 && l >= 3 * p => SheetKind::Place,
            _ => continue,
        };
        if c.times >= LEAST && c.clear && !common {
            let (facts, kin) = (vec![], vec![]);
            out.push(Found {
                sheet: None,
                kind,
                name: name.join(" "),
                times: c.times,
                says: c.says,
                facts,
                kin,
            });
        }
    }
    add_facts(book, lists, &mut out);
    out.retain(|f| f.sheet.is_none() || !f.facts.is_empty() || !f.kin.is_empty());
    out.sort_by(|a, b| {
        (a.sheet.is_some(), b.times).cmp(&(b.sheet.is_some(), a.times)).then(a.name.cmp(&b.name))
    });
    out
}

/// How the words of the book are written.
#[derive(Default)]
struct Seen {
    /// Without a capital, and how often.
    small: HashMap<String, usize>,
    /// With one where no sentence begins, and how often.
    capital: HashMap<String, usize>,
    /// With one, and without another such word before it.
    alone: HashSet<String>,
}

impl Seen {
    fn of(book: &Book, lists: &Lists) -> Self {
        let mut out = Self::default();
        for (_, p) in paragraphs(book) {
            let mut joined = false;
            for w in words(&p.text, book.language, Some(lists)) {
                if !w.capital() {
                    match out.small.get_mut(w.stem) {
                        Some(n) => *n += 1,
                        None => _ = out.small.insert(w.stem.to_owned(), 1),
                    }
                    joined = false;
                    continue;
                }
                if !w.first {
                    match out.capital.get_mut(w.stem) {
                        Some(n) => *n += 1,
                        None => _ = out.capital.insert(w.stem.to_owned(), 1),
                    }
                }
                if !(joined && w.gap == " ") && !out.alone.contains(w.stem) {
                    out.alone.insert(w.stem.to_owned());
                }
                joined = w.tail.is_empty();
            }
        }
        out
    }
    /// Whether the first word of a sentence only has its capital from there, and `next` is the name.
    fn only_begins(&self, language: Language, first: &str, next: &str) -> bool {
        // "Hope Calloway" keeps her name in a book with some hope in it.
        let small = self.small.get(&lang::lower(language, first)).copied().unwrap_or(0);
        let capital = self.capital.get(first).copied().unwrap_or(0);
        small > 8 * capital || (capital == 0 && self.alone.contains(next))
    }
}

/// Words with capitals that stand together and may be a name.
fn runs(words: &[Word], language: Language, lists: &Lists, seen: &Seen) -> Vec<std::ops::Range<usize>> {
    let is_name = |w: &Word| {
        let letters = w.stem.chars().count();
        // "NATO" and headings in capitals are no names.
        let shouted = letters > 1 && w.stem.chars().all(char::is_uppercase);
        w.capital()
            && letters > 1
            && !shouted
            && !w.is(language, lists.never)
            && !w.is(language, lists.titles)
            && !w.is(language, lists.titles_after)
    };
    let mut out = vec![];
    let mut i = 0;
    while i < words.len() {
        if !is_name(&words[i]) {
            i += 1;
            continue;
        }
        let mut to = i + 1;
        while to < words.len()
            && words[to - 1].tail.is_empty()
            && matches!(words[to].gap, " " | "-")
            && is_name(&words[to])
        {
            to += 1;
        }
        // "Then Elif": the first word of a sentence has its capital anyway.
        let extra = words[i].first
            && to - i > 1
            && words[i + 1].gap == " "
            && seen.only_begins(language, words[i].stem, words[i + 1].stem);
        out.push(i + usize::from(extra)..to);
        i = to;
    }
    out
}

/// "Elif" belongs to "Elif Yılmaz" if there is only one of them. "Mr Mercer" may be Will Mercer or
/// his father: nobody is made of him then.
fn join(found: &mut BTreeMap<Vec<String>, Candidate>, language: Language, lists: &Lists) {
    let titled = |n: &Vec<String>| {
        n.len() > 1 && lists.married.contains(&lang::lower(language, n[0].trim_end_matches('.')).as_str())
    };
    let full: HashSet<String> =
        found.keys().filter(|n| n.len() > 1 && !titled(n)).filter_map(|n| n.last().cloned()).collect();
    found.retain(|n, _| !titled(n) || n.last().is_none_or(|family| !full.contains(family)));
    let all: Vec<Vec<String>> = found.keys().cloned().collect();
    let longer: Vec<&Vec<String>> = all.iter().filter(|n| n.len() > 1).collect();
    for name in all.iter().filter(|n| n.len() == 1) {
        let mut owners = longer.iter().filter(|l| l.first() == name.first() || l.last() == name.first());
        if let (Some(owner), None) = (owners.next(), owners.next())
            && let Some(c) = found.remove(name)
            && let Some(to) = found.get_mut(*owner)
        {
            to.times += c.times;
            to.clear |= c.clear;
            to.person += c.person;
            to.surely += c.surely;
            to.place += c.place;
            if to.says.is_empty() {
                to.says = c.says;
            }
        }
    }
}

fn quoted(text: &str, words: &[Word], i: usize) -> String {
    const MOST: usize = 160;
    let s = text[sentence(text, words, i)].trim();
    match s.char_indices().nth(MOST) {
        Some((end, _)) => format!("{}…", s[..end].trim_end()),
        None => s.to_owned(),
    }
}

/// Reads the text once more with all names, old and new.
fn add_facts(book: &Book, lists: &Lists, found: &mut Vec<Found>) {
    let language = book.language;
    let mut with = book.clone();
    let mut names: BTreeMap<SheetId, usize> = BTreeMap::new();
    for (i, f) in found.iter().enumerate() {
        names.insert(with.add_sheet(f.kind, &f.name), i);
    }
    for (id, s) in book.sheets.iter().filter(|(_, s)| s.kind == SheetKind::Character) {
        names.insert(*id, found.len());
        let (facts, kin) = (vec![], vec![]);
        found.push(Found {
            sheet: Some(*id),
            kind: s.kind,
            name: s.name.clone(),
            times: 0,
            says: String::new(),
            facts,
            kin,
        });
    }
    let known = Names::new(&with);
    // Two different ages are two times of a life, or a mistake: neither is certain.
    let mut facts: BTreeMap<(usize, About), Vec<Fact>> = BTreeMap::new();
    for (scene, p) in paragraphs(book) {
        let words = words(&p.text, language, Some(lists));
        let hits = known.hits(&words);
        let people: Vec<_> =
            hits.iter().filter(|h| known.kind(h.sheet) == Some(SheetKind::Character)).collect();
        for h in &people {
            let Some(&i) = names.get(&h.sheet) else { continue };
            if words[h.from].spoken {
                continue;
            }
            let says = || quoted(&p.text, &words, h.from);
            if let Some(age) = age(&words, h.from, h.to, language, lists) {
                let fact = Fact { about: About::Age, value: age.to_string(), says: says(), scene };
                facts.entry((i, About::Age)).or_default().push(fact);
            }
            if let Some(value) = job(&words, h.from, h.to, language, lists) {
                facts.entry((i, About::Occupation)).or_default().push(Fact {
                    about: About::Occupation,
                    value,
                    says: says(),
                    scene,
                });
            }
        }
        for pair in people.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let last = &words[a.to - 1];
            let owns = match language {
                Language::Turkish => {
                    matches!(last.tail, "in" | "ın" | "un" | "ün" | "nin" | "nın" | "nun" | "nün")
                }
                _ => last.tail == "s",
            };
            let word = &words[a.to..b.from];
            let told = owns && a.sheet != b.sheet && !words[a.from].spoken && words[b.from].gap == " ";
            if let ([w], true) = (word, told)
                && w.gap == " "
                && w.is(language, lists.family)
                && let (Some(&i), Some(&j)) = (names.get(&a.sheet), names.get(&b.sheet))
                && !found[i].kin.iter().any(|k| k.name == found[j].name)
            {
                let kin = Kin {
                    name: found[j].name.clone(),
                    word: w.stem.into(),
                    says: quoted(&p.text, &words, a.from),
                };
                found[i].kin.push(kin);
            }
        }
    }
    for ((i, _), mut all) in facts {
        if all.iter().all(|f| f.value == all[0].value) {
            found[i].facts.push(all.swap_remove(0));
        }
    }
}

/// The number the words begin with, and how many of them it takes.
fn number(words: &[Word], language: Language, lists: &Lists) -> Option<(u32, usize)> {
    let first = words.first()?;
    if let Ok(n) = first.stem.parse::<u32>() {
        return (1..=120).contains(&n).then_some((n, 1));
    }
    let place = |w: &Word, list: &[&str]| {
        let w = lang::lower(language, w.stem);
        list.iter().position(|l| *l == w).map(|i| i as u32)
    };
    let base = if language == Language::Turkish { 10 } else { 20 };
    if let Some(tens) = place(first, lists.tens) {
        let n = base + tens * 10;
        let one = words.get(1).filter(|w| matches!(w.gap, " " | "-")).and_then(|w| place(w, lists.ones));
        return Some(one.filter(|o| *o < 9).map_or((n, 1), |o| (n + o + 1, 2)));
    }
    place(first, lists.ones).map(|o| (o + 1, 1))
}

/// "Elif was thirty-four years old", "thirty-four-year-old Elif", "Elif, 34,";
/// "Elif otuz dört yaşındaydı", "otuz dört yaşındaki Elif".
fn age(words: &[Word], from: usize, to: usize, language: Language, lists: &Lists) -> Option<u32> {
    let here = words[from].sentence;
    let rest = &words[to..];
    let same = |w: &&Word| w.sentence == here && !w.spoken;
    let word = |w: Option<&Word>, list: &[&str]| w.filter(same).is_some_and(|w| w.is(language, list));
    let bare = words[to - 1].tail.is_empty();
    let start = words.iter().position(|w| w.sentence == here)?;
    if language == Language::Turkish {
        if bare
            && let Some((n, len)) = number(rest, language, lists)
            && word(rest.get(len), &["yaşındaydı", "yaşında", "yaşındadır"])
        {
            return Some(n);
        }
        return ending_at(words, start, from, &["yaşındaki"], language, lists);
    }
    if bare
        && word(rest.first(), &["was", "is"])
        && let Some((n, len)) = number(&rest[1..], language, lists)
        && word(rest.get(len + 1), &["years"])
        && word(rest.get(len + 2), &["old"])
    {
        return Some(n);
    }
    if bare
        && let Some(w) = rest.first()
        && w.gap == ", "
        && let Ok(n) = w.stem.parse::<u32>()
        && (1..=120).contains(&n)
        && rest.get(1).is_some_and(|w| w.gap == ", ")
    {
        return Some(n);
    }
    let old = from >= start + 3 && words[from].gap == " " && word(words.get(from - 1), &["old"]);
    if old { ending_at(words, start, from - 1, &["year"], language, lists) } else { None }
}

/// The number before the words `last` that stand right before `to`.
fn ending_at(
    words: &[Word],
    start: usize,
    to: usize,
    last: &[&str],
    language: Language,
    lists: &Lists,
) -> Option<u32> {
    let unit = to.checked_sub(1).filter(|i| *i > start && words[*i].is(language, last))?;
    // The longest number that ends there: "thirty-four", not "four".
    (start.max(unit.saturating_sub(2))..unit).find_map(|i| {
        let (n, len) = number(&words[i..], language, lists)?;
        (i + len == unit).then_some(n)
    })
}

/// "Elif was a teacher", "Elif, a teacher,", "the teacher Elif"; "öğretmen Elif", "Elif öğretmendi".
fn job(words: &[Word], from: usize, to: usize, language: Language, lists: &Lists) -> Option<String> {
    let here = words[from].sentence;
    let same = |w: &&Word| w.sentence == here && !w.spoken;
    let get = |i: usize| words.get(i).filter(same);
    let known = |w: &Word| w.is(language, lists.jobs).then(|| lang::lower(language, w.stem));
    let bare = words[to - 1].tail.is_empty();
    let before = from.checked_sub(1).and_then(get).filter(|_| words[from].gap == " ");
    if language == Language::Turkish {
        if bare
            && let Some(w) = get(to).filter(|w| w.gap == " ")
            && get(to + 1).is_none()
        {
            let word = lang::lower(language, w.stem);
            let fits = |job: &&&str| {
                word.strip_prefix(**job).is_some_and(|e| {
                    matches!(
                        e,
                        "dı" | "di" | "du" | "dü" | "tı" | "ti" | "tu" | "tü" | "ydı" | "ydi" | "ydu" | "ydü"
                    )
                })
            };
            return lists.jobs.iter().find(fits).map(|j| (*j).to_owned());
        }
        // "Öğretmen Işıl güldü", but not "Öğretmen Işıl’a güldü".
        return before.filter(|w| !w.capital() || (w.first && bare)).and_then(known);
    }
    if let Some(job) = before.filter(|w| !w.capital()).and_then(known) {
        let the = from.checked_sub(2).and_then(get).is_some_and(|w| w.is(language, &["the"]));
        return the.then_some(job);
    }
    let link = get(to).filter(|_| bare)?;
    let article = match link.is(language, &["was", "is"]) && link.gap == " " {
        true => to + 1,
        false if link.gap == ", " => to,
        false => return None,
    };
    get(article).filter(|w| w.is(language, &["a", "an"]))?;
    let job = get(article + 1).and_then(known)?;
    // "a teacher of hers", "a doctor’s wife"
    let ends = words.get(article + 2).is_none_or(|w| w.sentence != here || w.gap.starts_with([',', ';']));
    (ends && words[article + 1].tail.is_empty()).then_some(job)
}

/// What an author has accepted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Done {
    pub characters: usize,
    pub places: usize,
    pub facts: usize,
    pub scenes: usize,
}

/// Makes the sheets, fills their empty fields and puts them into the scenes where they certainly
/// are; with `named`, characters also into those that only name them. `fields` gives the empty
/// fields of a new sheet, `field` the name of one of them in the language of the book.
pub fn accept(
    book: &mut Book,
    found: &[Found],
    named: bool,
    fields: impl Fn(SheetKind) -> Vec<crate::Field>,
    field: impl Fn(About) -> String,
) -> Done {
    let mut done = Done::default();
    let mut ids = BTreeMap::new();
    for f in found {
        let id = f.sheet.filter(|id| book.sheets.contains_key(id)).unwrap_or_else(|| {
            let count = if f.kind == SheetKind::Place { &mut done.places } else { &mut done.characters };
            *count += 1;
            let id = book.add_sheet(f.kind, &f.name);
            if let Some(s) = book.sheet_mut(id) {
                s.fields = fields(f.kind);
            }
            id
        });
        ids.insert(f.name.clone(), id);
        for fact in &f.facts {
            let name = field(fact.about);
            let Some(sheet) = book.sheet_mut(id) else { continue };
            match sheet.fields.iter_mut().find(|f| f.name == name) {
                Some(f) if !f.value.trim().is_empty() => continue,
                Some(f) => f.value.clone_from(&fact.value),
                None => sheet.fields.push(crate::Field { name, value: fact.value.clone() }),
            }
            done.facts += 1;
        }
    }
    for (f, kin) in found.iter().flat_map(|f| f.kin.iter().map(move |k| (f, k))) {
        let other = ids.get(&kin.name).copied().or_else(|| {
            let mut same = book.sheets.iter().filter(|(_, s)| s.name == kin.name);
            same.next().map(|s| *s.0)
        });
        if let Some(other) = other {
            done.facts += usize::from(relate(book, ids[&f.name], other, &kin.word));
        }
    }
    done.scenes = fill_all(book, named);
    done
}

/// Draws a line on the chart of characters, unless there is one between the two.
fn relate(book: &mut Book, from: SheetId, to: SheetId, word: &str) -> bool {
    let known = |r: &Relation| (r.from == from && r.to == to) || (r.from == to && r.to == from);
    if book.chart.relations.iter().any(known) {
        return false;
    }
    let id = book.new_id();
    let chart = Arc::make_mut(&mut book.chart);
    for sheet in [from, to] {
        if chart.nodes.iter().all(|n| n.sheet != sheet) {
            // Around the ones that are there, each further out than the last.
            let n = chart.nodes.len() as f32;
            let (angle, far) = (n * 2.4, 90.0 * (n + 1.0).sqrt());
            let pos = [far * 1.4 * angle.cos(), far * angle.sin()];
            chart.nodes.push(crate::ChartNode { sheet, pos, span: Span::default() });
        }
    }
    chart.relations.push(Relation {
        id,
        from,
        to,
        kind: RelationKind::Family,
        label: word.into(),
        span: Span::default(),
    });
    true
}

/// Puts everybody into the scenes they are in. Returns how many scenes know more now.
pub fn fill_all(book: &mut Book, named: bool) -> usize {
    let names = Names::new(book);
    let scenes = book.scenes();
    let all: &Book = book;
    let (names, each) = (&names, scenes.len().div_ceil(8).max(50));
    // A long series takes too long for the click that starts this, if one scene waits for the other.
    let filled: Vec<(NodeId, Node)> = std::thread::scope(|s| {
        let fill = |id: &NodeId| filled(names, all.node(*id), named).map(|n| (*id, n));
        let parts: Vec<_> = scenes
            .chunks(each)
            .map(|part| s.spawn(move || part.iter().filter_map(fill).collect::<Vec<_>>()))
            .collect();
        parts.into_iter().flat_map(|p| p.join().expect("reading names does not panic")).collect()
    });
    let count = filled.len();
    for (id, n) in filled {
        *book.node_mut(id) = n;
    }
    count
}

/// The scene with everybody who was missing, if anybody was.
fn filled(names: &Names, before: &Node, named: bool) -> Option<Node> {
    let mut n = before.clone();
    let mut more = names.fill(&mut n);
    if named {
        for (sheet, _) in names.read(&n.text.settled(false)).into_iter().filter(|(_, s)| *s == Sure::Named) {
            let person = names.kind(sheet) == Some(SheetKind::Character) && n.pov != Some(sheet);
            if person && n.filled.insert(sheet) {
                more |= n.characters.insert(sheet);
            }
        }
    }
    more.then_some(n)
}
