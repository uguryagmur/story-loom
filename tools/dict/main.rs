//! Makes the dictionaries in `crates/spell/data`. How to run it: `tools/dict/README.md`.

mod automaton;
#[allow(dead_code)]
#[path = "../../crates/spell/src/letters.rs"]
mod letters;
mod sha256;
#[allow(dead_code)]
#[path = "../../crates/spell/src/suffix.rs"]
mod suffix;
mod turkish;

use letters::lower_char;
use loom_core::Language;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::{env, fs};

const SOURCES: &[(&str, &str)] = &[
    ("tr_TR.aff", "a04a227b2ee45574000b876a1afa982e3436d49ebb97a7a796ddc5ec0cc8191b"),
    ("tr_TR.dic", "48e5352c5770956b24f355265aef7649b25bcb4d933c0b254ea8b419c241f4bd"),
    ("en_US-large.aff", "9d735348967bd9dd4673b8a0e3ddefd591f296055e13848f8fafaad1879c964d"),
    ("en_US-large.dic", "9bb5338d7cda1eae537086c232918a5d07935a97ae88d52e3d4c373bed7b745b"),
    ("en_GB-large.aff", "b9fb2eef4b64cf39243565579dcedb84747d7986be0a8048f428f60db1fa0f2e"),
    ("en_GB-large.dic", "4a174235eb36947496f495815b2a04019fd45818b035b84a2368bedc45bacf5d"),
];

fn main() {
    let downloads = PathBuf::from(env::args().nth(1).expect("usage: build-dict <folder with the downloads>"));
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/dict");
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let source = |name: &str| {
        let bytes = fs::read(downloads.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let wanted = SOURCES.iter().find(|s| s.0 == name).unwrap().1;
        assert_eq!(sha256::hex(&bytes), wanted, "{name} is not the expected version");
        String::from_utf8(bytes).unwrap()
    };
    let list = |name: &str| fs::read_to_string(here.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));

    std::thread::scope(|scope| {
        scope.spawn(|| {
            let words = turkish(&source("tr_TR.aff"), &source("tr_TR.dic"), &list);
            save(&data.join("tr.dawg"), &words);
        });
        scope.spawn(|| {
            let forms = |name: &str| expand(&source(&format!("{name}.aff")), &source(&format!("{name}.dic")));
            save(&data.join("en.dawg"), &english(forms("en_US-large"), forms("en_GB-large"), &list));
        });
    });
}

fn save(path: &Path, words: &BTreeSet<String>) {
    let bytes = automaton::build(words.iter().map(String::as_str));
    println!("{}: {} entries, {} bytes", path.display(), words.len(), bytes.len());
    fs::write(path, bytes).unwrap();
}

/// The lines of one of our own lists: a word and, after a space, its marks.
fn lines(text: &str) -> impl Iterator<Item = (&str, &str)> {
    let lines = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//"));
    lines.map(|l| l.split_once(' ').unwrap_or((l, "")))
}

/// Removes the words of a list and marks them; `word*` removes everything that starts with it.
fn reject(words: &mut BTreeSet<String>, list: &str) {
    for (word, _) in lines(list) {
        let start = word.trim_end_matches('*');
        if start != word {
            let gone: Vec<String> =
                words.range(start.to_string()..).take_while(|w| w.starts_with(start)).cloned().collect();
            gone.iter().for_each(|w| _ = words.remove(w));
        }
        words.remove(start);
        add_marks(words, start, "!");
    }
}

fn lower(lang: Language, word: &str) -> String {
    word.chars().map(|c| lower_char(lang, c)).collect()
}

fn add_marks(words: &mut BTreeSet<String>, word: &str, marks: &str) {
    words.extend(marks.chars().map(|m| format!("{word}#{m}")));
}

fn add_common(words: &mut BTreeSet<String>, list: &str) {
    for (word, level) in lines(list) {
        if words.contains(word) {
            add_marks(words, word, level);
        }
    }
}

fn turkish(aff: &str, dic: &str, list: &dyn Fn(&str) -> String) -> BTreeSet<String> {
    // Every rule is `SFX number 0 ending .`
    let endings: HashMap<&str, &str> = aff
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>())
        .filter(|l| l.len() == 5 && l[0] == "SFX")
        .map(|l| {
            assert_eq!((l[2], l[4]), ("0", "."));
            (l[1], l[3])
        })
        .collect();
    let mut words = BTreeSet::new();
    let mut stems: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for line in dic.lines().skip(1) {
        let (stem, numbers) = line.split_once('/').unwrap_or((line, ""));
        let numbers = numbers.split(',').map(str::trim).filter(|n| !n.is_empty());
        let mine: Vec<&str> = numbers.map(|n| endings[n]).collect();
        words.extend(mine.iter().map(|ending| format!("{stem}{ending}")));
        stems.insert(stem, mine);
    }
    stems.retain(|stem, _| !words.contains(*stem));
    words.extend(stems.keys().map(|stem| stem.to_string()));
    // An old spelling: gelmeyecek has been right for decades.
    words.retain(|w| !["mıyacak", "miyecek", "mıyacağ", "miyeceğ"].iter().any(|old| w.contains(old)));
    reject(&mut words, &list("tr-reject.txt"));

    let mut marks: BTreeMap<String, String> = BTreeMap::new();
    let all: HashSet<&str> = words.iter().map(String::as_str).collect();
    let forms = turkish::Forms(&all);
    for word in &words {
        let plural = ["lar", "ler"].iter().find_map(|e| word.strip_suffix(e));
        if let Some(stem) = plural.filter(|s| s.chars().count() > 1) {
            marks.entry(stem.into()).or_default().push_str(&forms.noun(stem));
        }
        let infinitive = ["mak", "mek"].iter().find_map(|e| word.strip_suffix(e));
        if let Some(stem) = infinitive.filter(|s| s.chars().count() > 1) {
            marks.entry(stem.into()).or_default().push_str(&forms.verb(stem));
        }
    }
    drop(all);

    // Many "stems" are only the shared beginning of some forms: hayatl/arı,ı,ık.
    let common = list("tr-common.txt");
    let common_words: HashSet<&str> = lines(&common).map(|l| l.0).collect();
    let before = words.len();
    for (stem, endings) in stems {
        let is_stem = |word: &str| marks.get(word).is_some_and(|m| !m.is_empty());
        if !is_stem(stem) && !common_words.contains(stem) && !turkish::is_word(stem, &endings, is_stem) {
            words.remove(stem);
        }
    }
    println!("Turkish: {} beginnings dropped", before - words.len());

    let extra = list("tr-extra.txt");
    for (word, own) in lines(&extra) {
        // `-`: only with endings, like köpekbalık in köpekbalıkları.
        if !own.contains('-') {
            words.insert(entry(word));
        }
        marks.insert(entry(word), complete(own.trim_end_matches('-')));
    }
    for (name, own) in lines(&list("tr-names.txt")) {
        words.insert(entry(name));
        marks.entry(entry(name)).or_insert_with(|| complete(own));
    }
    let (nouns, verbs): (Vec<_>, Vec<_>) =
        marks.values().filter(|m| !m.is_empty()).partition(|m| m.contains('n'));
    println!("Turkish: {} noun and {} verb stems", nouns.len(), verbs.len());
    for (word, marks) in marks {
        add_marks(&mut words, &word, &marks);
    }
    add_common(&mut words, &common);
    words
}

/// A Turkish word of our lists as the program looks for it.
fn entry(word: &str) -> String {
    let name = if word.starts_with(char::is_uppercase) { "^" } else { "" };
    format!("{name}{}", lower(Language::Turkish, word))
}

/// Our lists only say `n`, `a` or `r` if the stem keeps its last letter.
fn complete(marks: &str) -> String {
    let mut marks = marks.to_string();
    if marks.contains('n') && !marks.contains('s') {
        marks.push('v');
    }
    if marks.contains(['a', 'r']) && !marks.contains('g') {
        marks.push('w');
    }
    marks
}

struct Rule<'a> {
    prefix: bool,
    crosses: bool,
    strip: &'a str,
    add: &'a str,
    /// One set of letters for each place; `true` for `[^...]`.
    condition: Vec<(bool, Vec<char>)>,
}

impl Rule<'_> {
    fn apply(&self, word: &str) -> Option<String> {
        let letters: Vec<char> = word.chars().collect();
        let n = self.condition.len();
        let part = if self.prefix { letters.get(..n)? } else { &letters[letters.len().checked_sub(n)?..] };
        if !part.iter().zip(&self.condition).all(|(c, (not, set))| set.contains(c) != *not) {
            return None;
        }
        Some(if self.prefix {
            format!("{}{}", self.add, word.strip_prefix(self.strip)?)
        } else {
            format!("{}{}", word.strip_suffix(self.strip)?, self.add)
        })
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
    out
}

/// All forms of a Hunspell dictionary with letters as flags, and whether a word is taboo.
fn expand(aff: &str, dic: &str) -> BTreeMap<String, bool> {
    let mut words = BTreeMap::new();
    let mut rules: HashMap<char, Vec<Rule>> = HashMap::new();
    let mut crosses = false;
    for line in aff.lines() {
        let part: Vec<&str> = line.split_whitespace().collect();
        match part[..] {
            ["PFX" | "SFX", _, yes @ ("Y" | "N"), _] => crosses = yes == "Y",
            [kind @ ("PFX" | "SFX"), flag, strip, add, when, ..] => {
                let zero = |s| if s == "0" { "" } else { s };
                let rule = Rule {
                    prefix: kind == "PFX",
                    crosses,
                    strip: zero(strip),
                    add: zero(add),
                    condition: condition(when),
                };
                rules.entry(flag.chars().next().unwrap()).or_default().push(rule);
            }
            _ => {}
        }
    }
    for line in dic.lines().skip(1) {
        let (word, flags) = line.trim().split_once('/').unwrap_or((line.trim(), ""));
        if word.is_empty() || word.contains(|c: char| c.is_ascii_digit()) || flags.contains('c') {
            continue;
        }
        let mine = || flags.chars().filter_map(|f| rules.get(&f)).flatten();
        let mut forms = vec![word.to_string()];
        for rule in mine() {
            let Some(form) = rule.apply(word) else { continue };
            if rule.prefix && rule.crosses {
                let both = mine().filter(|r| !r.prefix && r.crosses);
                forms.extend(both.filter_map(|r| r.apply(word)).filter_map(|w| rule.apply(&w)));
            }
            forms.push(form);
        }
        for form in forms {
            *words.entry(form).or_default() |= flags.contains('!');
        }
    }
    words
}

fn english(
    american: BTreeMap<String, bool>,
    british: BTreeMap<String, bool>,
    list: &dyn Fn(&str) -> String,
) -> BTreeSet<String> {
    let mut all: BTreeMap<String, String> = BTreeMap::new();
    for (list, other, only) in [(&american, &british, "u"), (&british, &american, "k")] {
        for (word, &taboo) in list {
            let only = if other.contains_key(word) { "" } else { only };
            let taboo = if taboo { "x" } else { "" };
            all.insert(word.clone(), format!("{only}{taboo}"));
        }
    }
    all.extend(lines(&list("en-extra.txt")).map(|(word, marks)| (word.into(), marks.into())));
    // The program takes 's off itself.
    all.retain(|word, _| word == "let's" || word.strip_suffix("'s").is_none_or(str::is_empty));
    for (word, _) in lines(&list("en-reject.txt")) {
        all.remove(word);
    }
    let mut words = BTreeSet::new();
    for (word, marks) in all {
        let mut add = |word: &str| {
            words.insert(word.to_string());
            add_marks(&mut words, word, &marks);
        };
        if word.chars().any(char::is_uppercase) {
            add(&format!("^{}", lower(Language::EnglishUs, &word)));
        }
        if !word.starts_with(char::is_uppercase) || word.chars().skip(1).any(char::is_uppercase) {
            add(&word);
        }
    }
    add_common(&mut words, &list("en-common.txt"));
    words
}
