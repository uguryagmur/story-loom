//! Makes the dictionaries in `crates/spell/data` and `assets/dictionaries`. How to run it:
//! `tools/dict/README.md`.

mod automaton;
mod compile;
mod hunspell;
mod korean;
#[allow(dead_code)]
#[path = "../../crates/spell/src/letters.rs"]
mod letters;
mod sha256;
#[allow(dead_code)]
#[path = "../../crates/spell/src/suffix.rs"]
mod suffix;
mod turkish;

use compile::Lists;
use flate2::{Compression, write::GzEncoder};
use letters::lower_char;
use loom_core::Language;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::{env, fs, thread};

const SOURCES: &[(&str, &str)] = &[
    ("tr_TR.aff", "a04a227b2ee45574000b876a1afa982e3436d49ebb97a7a796ddc5ec0cc8191b"),
    ("tr_TR.dic", "48e5352c5770956b24f355265aef7649b25bcb4d933c0b254ea8b419c241f4bd"),
    ("en_US-large.aff", "9d735348967bd9dd4673b8a0e3ddefd591f296055e13848f8fafaad1879c964d"),
    ("en_US-large.dic", "9bb5338d7cda1eae537086c232918a5d07935a97ae88d52e3d4c373bed7b745b"),
    ("en_GB-large.aff", "b9fb2eef4b64cf39243565579dcedb84747d7986be0a8048f428f60db1fa0f2e"),
    ("en_GB-large.dic", "4a174235eb36947496f495815b2a04019fd45818b035b84a2368bedc45bacf5d"),
];

/// The other languages: the check sums of `<code>.aff` and `<code>.dic`, see `sources.sh`.
#[rustfmt::skip]
const WORLD: &[(&str, &str, &str)] = &[
    ("ar", "cec30b8621001e49618feb05aec1984c5fcfbf7d2ec309901d5cbf66585217a3", "2a3e5367f61c1583734db9d66734f5603e6be5c2d227cf5c5cd7e4ca586e34fe"),
    ("cs", "7ecb20620ecd46ebd9c36f3f33e69dd4eda385cba5b2bb4e6bc396d910e297f7", "d8e8c88c006fdae72dac8c85df11b0c99a773e05a4ab0fcbe92244876668ca74"),
    ("de", "92a065618a3870ad34b7f3a715f9ef8949060e1c52cbe1e0a4f8f99021d7de7e", "98ebd2e9ff49dcac16316acaa47763768b25c378e66e8f6e5843138fe1482843"),
    ("el", "b0ef37afa39404fc3893583c2494dd4a84dba05edef76768654ad888e8676964", "f08daefb302600beb1b345e4fd77f4ecf6617aa080a72efe6ae7eec0ad5b2ac7"),
    ("es", "e73a9bf8e1383f4986a5dc9e2fbed49371c0c61f511c626d15586bd433c1cad9", "6975dddec3d5d2c676069537bc67b4b5f786c65c5d4cf6703a82acf779ac9ec1"),
    ("fi", "027d87effa5c4c629e912d22e052d68fba450bd2849401f5459a3da09b86723d", "7015bf1eba98f52f29428117687e08d657ffc189c13960734ff3083d572c98db"),
    ("fr", "c176610cd5dc4846806a65ddd029f422d87978bf58f224aa44222662a16a2de5", "b78a868e31dd6e373b6c3217969afb898a9acde828a5e7ef97308da42218c88c"),
    ("hi", "3ab96772dc3d1cdbec4141798efb8b7a091b92c9acbeb5dfd3c4998a5c508302", "1e01f962a02638ef73e3f8de3c44bfd854f7059d31c9fa96cff0b73a2840f9d9"),
    ("id", "c625d5b237a489c452cf1f9c666600103e8093667dff89e7030a24217995dc79", "968accd36169e7e28d09b267974196db0a2c28049d7237aa55dcf3f2cc657123"),
    ("it", "951afaa19272f13555b8823e8bcf9ccf78f8fe1a07835bdfb912ab3e4d537c2b", "bae1e3501dcd2a923669592493b3fde6c02aae7c7aab83bf5e5b49077e73dd64"),
    ("ko", "43a984d8f1e2309490b69cfde31832d217a0b31164c67661e293efc096083688", "14117a72811ed6a083ed374ceb728b0846a689da6f4dbfe0a84d3b3bce124e80"),
    ("nb", "b9e828538222b3580d8adb4660d5bae9bc1fbe42e7c21fd3e01970efed96b4f8", "aadaf9ea6b437b4edada54a2084e1c8dc00029addc6dfb4e15637f8e798dacc1"),
    ("nl", "f0233d4f721f4661cf5f4d05ed2739549322bf3b6b66764b55a38257e1e16e6f", "bc28af45307700a9927ad5719184da44dfd7eed4f707b8c1477f6d8a21b586a6"),
    ("pl", "d2f263bf764d16e586d2dab327c6cf1f29d2a0e6f4064a9bdd8db8987b8a2289", "e85533bd3f4dc4d34f59aa34fb7279e29f1d74a73b65b430fb594883bfd8c0af"),
    ("pt", "21d8ad2a769a60e17e2b5ea4ef11d4d593a58b9e2a82d642ef82d6a4c5523865", "a38bfb26b68ece2834e79fe83e48d5792652970ace12db89d1b9674bf9933183"),
    ("ro", "0c83a02f0ac5202c068e60e1aef5ce99e13d7f6c92ae8e68ca8b9e06829edfd1", "c26a9356f598a0ae89e7be650f6bdd9ba70acce66b41d7ab14c0c68639b6ed33"),
    ("ru", "38ce7d4af78e211e9bafe4bf7e3d6a2c420591136cb738ec6648f8fdf6524cd7", "f6047416a0204adbecf3a451b874ec8a97ee37e2cbc714466ef04d8dbcc0d6fc"),
    ("sv", "97fc1a3cd998f62ba48366ac13398b919a17e991cb69115fa60bb861093406b9", "bd44b19cd8c061fb1d2504dc676adc3a68d41a866c99d10c8163fc396049fcad"),
    ("uk", "2219dd15e9802adebc45722c60943b1472640260491af38dd3e43b07e75585e6", "2e5a9e67be63bdb089b3459addb5d71113319d13768e277bcae20f3cc1ad5a93"),
    ("vi", "b58b31ba3cfbf1c5a3730f2cceb8652604180770020f291d2cf6c6fecc9721f4", "21d59c8385d2ac8d708bc5dfe83b62753d7769a8b2c9c38d319ce5c57bfba0c7"),
];
/// The Spanish of America, with its vos and its own words, goes into the same file as that of Spain.
#[rustfmt::skip]
const AMERICA: &[(&str, &str, &str)] = &[
    ("es-AR", "e9a96514295f8664db270d024c345700ccb9410a384eb71aec0fe5f0931d8c70", "4fe3e193425bb3841ee218d36a9fc95d85b8daa8909363bdbba55a2f9f4e3d1d"),
    ("es-MX", "d966cb748e4a688ed75ec84b50c0835ac438e5325ee4fce703a093794f9cba7e", "44ce35af220962c68f97962776639bef271f7d90a85ba924b539a36e33315f82"),
];
/// Nouns the Korean source lacks, one in a line.
const NOUNS: &str = "a4fa3f1fb46621e4931bb8fdf652d24a4dff2179e298b123ae4f085feecb76c8";
/// Korean writes these together with the noun before them.
const HELPERS: &[&str] = &["하다", "되다", "받다", "당하다", "시키다", "드리다", "적", "님"];
const AT_ONCE: usize = 4;

/// These sources do not say what compounds are made of: how many words of the list a part has to
/// begin, and how many to end.
fn compounds(code: &str) -> Option<(u32, u32)> {
    match code {
        "nb" => Some((30, 15)),
        "fi" => Some((20, 5)),
        _ => None,
    }
}

fn main() {
    let mut arguments = env::args().skip(1);
    let usage = "usage: build-dict <folder with the downloads> [<code of a language> …]";
    let downloads = PathBuf::from(arguments.next().expect(usage));
    let only: Vec<String> = arguments.collect();
    if only.is_empty() {
        at_home(&downloads);
    }
    let wanted = |code: &str| only.is_empty() || only.iter().any(|o| o == code);
    let todo: Vec<_> = WORLD.iter().filter(|(code, ..)| wanted(code)).collect();
    let todo = Mutex::new(todo.into_iter());
    thread::scope(|scope| {
        for _ in 0..AT_ONCE {
            scope.spawn(|| {
                loop {
                    let next = todo.lock().unwrap().next();
                    let Some(&(code, aff, dic)) = next else { break };
                    abroad(&downloads, code, [("aff", aff), ("dic", dic)]);
                }
            });
        }
    });
}

fn verified(downloads: &Path, code: &str, end: &str, sum: &str) -> String {
    let name = format!("{code}.{end}");
    let bytes = fs::read(downloads.join(&name)).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(sha256::hex(&bytes), sum, "{name} is not the expected version");
    String::from_utf8(bytes).unwrap()
}

/// Makes the file of a language that is not Turkish or English.
fn abroad(downloads: &Path, code: &str, files: [(&str, &str); 2]) {
    let language = Language::ALL.into_iter().find(|l| l.code() == code).expect("a language of ours");
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/dict");
    let [aff, dic] = files.map(|(end, sum)| verified(downloads, code, end, sum));
    let list = |kind: &str| fs::read_to_string(here.join(format!("{code}-{kind}.txt"))).unwrap_or_default();
    let clean = |word: &str| letters::spelled(language, word).into_iter().collect();
    let mut sources = vec![hunspell::Hunspell::new(&aff, &dic, &clean)];
    if language == Language::Spanish {
        sources.extend(AMERICA.iter().map(|(code, aff, dic)| {
            let [aff, dic] =
                [("aff", aff), ("dic", dic)].map(|(end, sum)| verified(downloads, code, end, sum));
            hunspell::Hunspell::new(&aff, &dic, &clean)
        }));
    }
    let (mut extra, reject, common) = (list("extra"), list("reject"), list("common"));
    let (mut rare, mut helpers): (String, &[&str]) = (String::new(), &[]);
    if language == Language::Korean {
        helpers = HELPERS;
        let nouns = verified(downloads, "ko-nouns", "txt", NOUNS);
        let more;
        [rare, more] = korean::nouns(&nouns, sources[0].entries(), &reject, &common);
        extra += &more;
        // 가려던 is missing where 가려는 is not.
        sources[0].vary(&clean("려는"), &clean("려던"));
    }
    let compounds = compounds(code);
    let lists = Lists { extra: &extra, rare: &rare, reject: &reject, common: &common, compounds, helpers };
    let bytes = compile::compile(language, &sources, &lists);
    let mut file = GzEncoder::new(vec![], Compression::best());
    file.write_all(&bytes).unwrap();
    let packed = file.finish().unwrap();
    let path = here.join(format!("../../assets/dictionaries/{code}.dawg.gz"));
    println!("{code}: {} bytes, {} packed", bytes.len(), packed.len());
    fs::write(path, packed).unwrap();
}

fn at_home(downloads: &Path) {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/dict");
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let source = |name: &str| {
        let bytes = fs::read(downloads.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let wanted = SOURCES.iter().find(|s| s.0 == name).unwrap().1;
        assert_eq!(sha256::hex(&bytes), wanted, "{name} is not the expected version");
        String::from_utf8(bytes).unwrap()
    };
    let list = |name: &str| fs::read_to_string(here.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));

    thread::scope(|scope| {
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
