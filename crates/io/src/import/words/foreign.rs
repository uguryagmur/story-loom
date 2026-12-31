//! Headings of the languages in `languages`: "Drittes Kapitel", "Глава третья", "3. luku".

use super::languages::{LANGUAGES, MEASURES, Words};
use super::{Heading, Kind, Number, Token, fold, is_separator, leads, made, tokens};
use loom_core::{Language, lang};
use std::{collections::HashMap, sync::LazyLock};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Noun {
    Part,
    Chapter,
    Scene,
}

/// A word for a part, chapter or scene in the language with this number.
struct Named {
    noun: Noun,
    language: usize,
    /// "Kap. 3", but not "Kap 3".
    dot: bool,
    /// Something else without its accents.
    exact: Option<&'static str>,
}

#[derive(Default)]
struct Index {
    nouns: HashMap<String, Vec<Named>>,
    /// The languages that have this number, its value, and whether it is an ordinal.
    numbers: HashMap<String, Vec<(usize, u32, bool)>>,
    /// Prologue and the like; `true` if a title can follow.
    names: HashMap<String, bool>,
    measures: [HashMap<String, ()>; 2],
}

/// No number or name has more words.
const LONGEST: usize = 5;

static INDEX: LazyLock<Index> = LazyLock::new(|| {
    let mut out = Index::default();
    for (language, words) in LANGUAGES.iter().enumerate() {
        out.add(language, words);
    }
    let measures = |all: &str| all.split_whitespace().map(|w| (fold(w), ())).collect();
    out.measures = MEASURES.map(measures);
    out
});

/// How a number or name is looked up, whatever stands between its words.
fn phrase(words: &str) -> String {
    tokens(words).into_iter().map(|t| t.word).collect::<Vec<_>>().join(" ")
}

impl Index {
    fn add(&mut self, language: usize, words: &'static Words) {
        for (noun, all) in
            [(Noun::Chapter, words.chapter), (Noun::Part, words.part), (Noun::Scene, words.scene)]
        {
            for word in all.split(' ') {
                let bare = word.trim_matches(['=', '.']);
                let named = Named {
                    noun,
                    language,
                    dot: word.ends_with('.'),
                    exact: word.starts_with('=').then_some(bare),
                };
                self.nouns.entry(fold(bare)).or_default().push(named);
            }
        }
        for (names, titled) in [(words.named, true), (words.alone, false)] {
            self.names.extend(names.split('|').filter(|n| !n.is_empty()).map(|n| (phrase(n), titled)));
        }
        let forms = |all: &str| -> Vec<Vec<String>> {
            let form = |word: &str| -> Vec<String> {
                if word.contains('~') {
                    words.endings.split(' ').map(|e| word.replace('~', e)).collect()
                } else {
                    vec![word.to_owned()]
                }
            };
            all.split(',').map(|n| n.trim().split('|').flat_map(form).collect()).collect()
        };
        let [units, tens] = words.numbers.map(forms);
        let [nth, tenth] = words.ordinals.map(forms);
        let mut add = |value: usize, ordinal: bool, word: &str| {
            let all = self.numbers.entry(phrase(word)).or_default();
            if !word.is_empty() && !all.iter().any(|n| n.0 == language) {
                all.push((language, value as u32, ordinal));
            }
        };
        for (all, ordinal) in [(&units, false), (&nth, true)] {
            for (i, forms) in all.iter().enumerate() {
                forms.iter().for_each(|w| add(i + 1, ordinal, w));
            }
        }
        for (all, ordinal) in [(&tens, false), (&tenth, true)] {
            for (i, forms) in all.iter().enumerate() {
                forms.iter().for_each(|w| add(20 + i * 10, ordinal, w));
            }
        }
        // Twenty-one and the like.
        for (small, ordinal) in [(&units, false), (&nth, true)] {
            for (t, ten) in tens.iter().chain(&tenth).enumerate() {
                let round = 20 + (if t < tens.len() { t } else { t - tens.len() }) * 10;
                let big = t >= tens.len();
                for (u, unit) in small.iter().take(9).enumerate() {
                    for (ten, unit) in ten.iter().flat_map(|t| unit.iter().map(move |u| (t, u))) {
                        if let Some(joint) = words.turned {
                            let nth = if joint == "und" || joint == "en" { big } else { ordinal };
                            add(round + u + 1, nth, &format!("{unit}{joint}{ten}"));
                        } else if ordinal || !big {
                            for joint in words.joints {
                                add(round + u + 1, ordinal, &format!("{ten}{joint}{unit}"));
                            }
                        }
                    }
                }
            }
        }
    }
}

/// "Chapter One Day" counts days, and "Part 2 Years Later" years.
pub fn is_measure(word: &str, value: u32) -> bool {
    INDEX.measures[usize::from(value != 1)].contains_key(word)
}

/// The words at the start of `t` as one phrase, the longest one first.
fn phrases<'a>(line: &'a str, t: &'a [Token]) -> impl Iterator<Item = (usize, String)> + 'a {
    let joined = |w: &[Token]| {
        let gap = &line[w[0].at.end..w[1].at.start];
        matches!(gap, " " | "\u{a0}" | "-" | "\u{2010}" | "\u{2011}" | "'" | "’")
    };
    let longest = 1 + t.windows(2).take(LONGEST - 1).take_while(|w| joined(w)).count();
    (1..=longest.min(t.len())).rev().map(|n| {
        let words: Vec<&str> = t[..n].iter().map(|t| t.word.as_str()).collect();
        (n, words.join(" "))
    })
}

/// What makes an ordinal of digits: 3º, 1er, 3-я, 3:e.
fn is_suffix(word: &str) -> bool {
    const SUFFIXES: &str =
        "º ª ° o a er re ere e eme ste de ος ο η α я и ая ыи ое а е га ша ті th st nd rd वा वां ा";
    static ALL: LazyLock<Vec<String>> = LazyLock::new(|| SUFFIXES.split(' ').map(fold).collect());
    ALL.iter().any(|s| s == word)
}

fn number(line: &str, t: &[Token], known: impl Fn(usize) -> bool) -> Option<Number> {
    let first = t.first()?;
    let digits = first.word.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 {
        let value = first.word[..digits].parse().ok().filter(|_| digits <= 3)?;
        let rest = &first.word[digits..];
        if !rest.is_empty() {
            return is_suffix(rest).then_some(Number { value, ordinal: true, used: 1 });
        }
        let suffix = t.get(1).is_some_and(|s| {
            let gap = &line[first.at.end..s.at.start];
            let sign = matches!(s.word.as_str(), "º" | "ª" | "o" | "a") && gap == ".";
            is_suffix(&s.word) && matches!(gap, "-" | "\u{2011}" | ":" | "'" | "’") || sign
        });
        let dot = line[first.at.end..].starts_with('.');
        return Some(Number { value, ordinal: dot || suffix, used: 1 + usize::from(suffix) });
    }
    for (used, words) in phrases(line, t) {
        let found = INDEX.numbers.get(&words).and_then(|all| all.iter().find(|n| known(n.0)));
        if let Some((_, value, ordinal)) = found {
            return Some(Number { value: *value, ordinal: *ordinal, used });
        }
    }
    let dot = line[first.at.end..].starts_with('.');
    if let Some(value) = super::roman(&first.word) {
        return Some(Number { value, ordinal: dot, used: 1 });
    }
    // "Chapitre Ier"
    let written = &line[first.at.clone()];
    let sign = written.find(char::is_lowercase).filter(|i| is_suffix(&fold(&written[*i..])))?;
    Some(Number { value: super::roman(&fold(&written[..sign]))?, ordinal: true, used: 1 })
}

/// The languages in which this word names a part, chapter or scene.
fn nouns<'a>(line: &'a str, t: &'a Token) -> impl Iterator<Item = &'static Named> + 'a {
    let written = &line[t.at.clone()];
    let same = |exact: &str| {
        let lower = |s| lang::lower(Language::EnglishUs, &lang::composed(s));
        lower(exact) == lower(written)
    };
    let fits = move |n: &&Named| (!n.dot || line[t.at.end..].starts_with('.')) && n.exact.is_none_or(same);
    INDEX.nouns.get(&t.word).into_iter().flatten().filter(fits)
}

fn parse(line: &str, t: &[Token]) -> Option<(Noun, Heading)> {
    let first = t.first().filter(|f| leads(line, f))?;
    let done = |noun: Noun, n: &Number, start: usize, end: usize| {
        let kind = if noun == Noun::Part { Kind::Part } else { Kind::Chapter };
        Some((noun, made(line, kind, Some((n, &t[start].word)), t[end].at.end)?))
    };
    let named: Vec<&Named> = nouns(line, first).collect();
    if let Some(noun) = named.first().map(|n| n.noun)
        && let Some(n) = number(line, &t[1..], |l| named.iter().any(|n| n.language == l))
    {
        let gap = &line[first.at.end..t[1].at.start];
        let near = gap.chars().count() <= 4
            && !gap.is_empty()
            && gap.chars().all(|c| c.is_whitespace() || is_separator(c) || matches!(c, '#' | '№'));
        return if near { done(noun, &n, 1, n.used) } else { None };
    }
    // The number comes first: "Drittes Kapitel", "3. Kapitel", "3-я глава".
    for used in (1..=LONGEST.min(t.len().saturating_sub(1))).rev() {
        let named: Vec<&Named> = nouns(line, &t[used]).collect();
        let Some(noun) = named.first().map(|n| n.noun) else { continue };
        let n = number(line, &t[..used], |l| named.iter().any(|n| n.language == l));
        if let Some(n) = n.filter(|n| n.ordinal && n.used == used) {
            return done(noun, &n, 0, used);
        }
    }
    None
}

/// A line that names a part or chapter, or is a name such as "Prólogo" or "Nachwort".
pub fn heading(line: &str, t: &[Token]) -> Option<Heading> {
    if let Some((noun, h)) = parse(line, t) {
        return (noun != Noun::Scene).then_some(h);
    }
    t.first().filter(|f| leads(line, f))?;
    let (used, titled) =
        phrases(line, t).find_map(|(n, words)| INDEX.names.get(&words).map(|titled| (n, *titled)))?;
    if !titled && used < t.len() {
        return None;
    }
    let h = made(line, Kind::Named, None, t[used - 1].at.end)?;
    // "Danke" can be a sentence of its own, so it has to look like a heading.
    Some(Heading { title: super::squeeze(line), loose: h.loose || !titled, ..h })
}

/// "Szene 3" and "Сцена вторая: Дом" on a line of their own.
pub fn is_scene(line: &str) -> bool {
    line.len() <= 600
        && parse(line, &tokens(line)).is_some_and(|(noun, h)| noun == Noun::Scene && !h.loose && !h.comma)
}

/// The number that is the whole line, spelled out: "Drei", "Глава" is none.
pub fn spelled(line: &str) -> Option<u32> {
    let t = tokens(line);
    let first = t.first().filter(|f| leads(line, f) && t.len() <= LONGEST)?;
    let starts = line[first.at.clone()].chars().next()?;
    let (used, words) = phrases(line, &t).next()?;
    let ends = line[t[t.len() - 1].at.end..].chars().all(|c| c.is_whitespace() || is_separator(c));
    let found = INDEX.numbers.get(&words).filter(|_| used == t.len() && ends && !starts.is_lowercase())?;
    found.first().map(|n| n.1)
}

#[cfg(test)]
mod tests {
    use super::super::heading;
    use super::*;

    #[test]
    fn chapters_of_all_languages() {
        for (line, number, title) in [
            ("Kapitel 3", 3, ""),
            ("Drittes Kapitel: Das Meer", 3, "Das Meer"),
            ("Kapitel Einundzwanzig", 21, ""),
            ("KAPITEL DREISSIG", 30, ""),
            ("Zweiundzwanzigstes Kapitel", 22, ""),
            ("Kap. 4 – Heim", 4, "Heim"),
            ("Chapitre premier", 1, ""),
            ("Chapitre Ier", 1, ""),
            ("CHAPITRE XIX. La mer", 19, "La mer"),
            ("Vingt et unième chapitre", 21, ""),
            ("1er chapitre", 1, ""),
            ("Capítulo tres", 3, ""),
            ("CAPITULO TREINTA Y DOS", 32, ""),
            ("Tercer capítulo", 3, ""),
            ("3.º capítulo", 3, ""),
            ("Capítulo Décimo Primeiro", 11, ""),
            ("Capítulo vinte e um", 21, ""),
            ("Capitolo ventuno", 21, ""),
            ("Capitolo Terzo - Il mare", 3, "Il mare"),
            ("Capitolul al treilea", 3, ""),
            ("Capitolul douăzeci și doi", 22, ""),
            ("Hoofdstuk drieëntwintig", 23, ""),
            ("Eerste hoofdstuk", 1, ""),
            ("Tjugoförsta kapitlet", 21, ""),
            ("3:e kapitlet", 3, ""),
            ("Kapittel åtte", 8, ""),
            ("3. luku", 3, ""),
            ("Luku kaksikymmentäkolme", 23, ""),
            ("Kahdestoista luku", 12, ""),
            ("Rozdział trzeci", 3, ""),
            ("Rozdział dwudziesty pierwszy", 21, ""),
            ("Kapitola první", 1, ""),
            ("Třetí kapitola: Moře", 3, "Moře"),
            ("Bab 12", 12, ""),
            ("Bab Dua Puluh Satu", 21, ""),
            ("Bab Ketiga", 3, ""),
            ("Chương thứ ba", 3, ""),
            ("CHƯƠNG HAI MƯƠI MỐT", 21, ""),
            ("Κεφάλαιο Τρίτο", 3, ""),
            ("ΚΕΦΑΛΑΙΟ 3: Η ΘΑΛΑΣΣΑ", 3, "Η ΘΑΛΑΣΣΑ"),
            ("Глава третья", 3, ""),
            ("ГЛАВА ДВАДЦАТЬ ПЕРВАЯ. Море", 21, "Море"),
            ("3-я глава", 3, ""),
            ("Розділ п’ятий", 5, ""),
            ("Перший розділ", 1, ""),
            ("الفصل الثالث", 3, ""),
            ("الفصل الحادي والعشرون", 21, ""),
            ("الفصل الثاني عشر: البحر", 12, "البحر"),
            ("الفَصْل ٣", 3, ""),
            ("अध्याय ३", 3, ""),
            ("पहला अध्याय", 1, ""),
            ("अध्याय बारह", 12, ""),
            ("첫 번째 장", 1, ""),
        ] {
            let h = heading(line).unwrap_or_else(|| panic!("{line}"));
            let found = (h.kind, h.number, h.title.as_str(), h.loose);
            assert_eq!(found, (Kind::Chapter, Some(number), title, false), "{line}");
        }
    }

    #[test]
    fn parts_names_and_scenes() {
        for line in [
            "Zweiter Teil",
            "Deuxième partie",
            "Segunda parte",
            "Parte II",
            "Partea a doua",
            "Tweede deel",
            "Del 2",
            "Andre del",
            "Toinen osa",
            "Część druga",
            "Část druhá",
            "2. díl",
            "Bagian Kedua",
            "Phần thứ hai",
            "Μέρος δεύτερο",
            "Часть вторая",
            "Частина друга",
            "الجزء الثاني",
            "भाग दो",
            "파트 2",
        ] {
            let h = heading(line).unwrap_or_else(|| panic!("{line}"));
            assert_eq!((h.kind, h.number, h.loose), (Kind::Part, Some(2), false), "{line}");
        }
        for (line, loose) in [
            ("Épilogue", false),
            ("PRÓLOGO: 1943", false),
            ("Пролог", false),
            ("Επίλογος", false),
            ("에필로그", false),
            ("Nachwort", true),
            ("Note de l’auteur", true),
            ("شكر وتقدير", true),
            ("Lời cảm ơn", true),
            ("Подяки", true),
        ] {
            let h = heading(line).unwrap_or_else(|| panic!("{line}"));
            assert_eq!((h.kind, h.title.as_str(), h.loose), (Kind::Named, line, loose), "{line}");
        }
        for line in ["Szene 3", "Сцена вторая: Дом", "المشهد الأول", "Escena I"] {
            assert!(is_scene(line) && heading(line).is_none(), "{line}");
        }
        for line in ["Scene 3", "Sahne 3", "Szene", "Kapitel 3"] {
            assert!(!is_scene(line), "{line}");
        }
        assert_eq!(
            [spelled("Drei"), spelled("Двадцать два"), spelled("drei"), spelled("Drei Leute")],
            [Some(3), Some(22), None, None]
        );
    }

    #[test]
    fn sentences_are_no_headings() {
        for line in [
            "Cast 3",
            "Kap 3 tane",
            "Das dritte Kapitel war lang.",
            "Drei Kapitel las er.",
            "Phan 3",
            "Dil 3",
            "Kapitelweise 3",
            "Глава семьи сказала нет.",
            "Nachwort zur Lage",
            "Partir 3",
            "«Глава 3», — сказал он.",
        ] {
            assert_eq!(heading(line), None, "{line}");
        }
    }

    /// Two languages must not read the same number differently: `spelled` does not know which it is.
    #[test]
    fn numbers_mean_the_same_everywhere() {
        for (word, all) in &INDEX.numbers {
            assert!(all.iter().all(|n| n.1 == all[0].1), "{word}: {all:?}");
        }
    }
}
