//! Every text the author sees, in the language of the menus. AGENTS.md says how to write them.
//!
//! The English text is the key. `lang/<code>.json` has the translations, `lang/messages.json` all
//! keys; `tests/languages.rs` keeps them complete.

use loom_core::Language;
use serde::Deserialize;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    fmt::Display,
    sync::OnceLock,
};

thread_local! {
    static LANGUAGE: Cell<Language> = const { Cell::new(Language::EnglishUs) };
    /// Words are made for the book, not for the window.
    static WITHIN: Cell<bool> = const { Cell::new(false) };
    static STRETCH: Cell<bool> = const { Cell::new(false) };
}

/// Chooses the language of the menus for this thread. A new thread starts in English.
pub fn set(language: Language) {
    LANGUAGE.set(language);
}
pub fn language() -> Language {
    LANGUAGE.get()
}
/// Runs `say` in another language than that of the menus: for words that go into the book or its
/// files, `within(book.language, || tr!(…))`.
pub fn within<R>(language: Language, say: impl FnOnce() -> R) -> R {
    let before = (LANGUAGE.replace(language), WITHIN.replace(true));
    let said = say();
    LANGUAGE.set(before.0);
    WITHIN.set(before.1);
    said
}
/// The text in the language of a book.
pub fn tr_in(language: Language, text: &'static str) -> &'static str {
    within(language, || tr(text))
}
/// Gives each text 40 % more letters, as other languages have them, to see what does not fit.
/// For this thread, and only in debug builds.
pub fn stretch(on: bool) {
    STRETCH.set(on && cfg!(debug_assertions));
}

/// The text in the language of the menus. What follows `##` only tells the translator which
/// meaning it is: `tr("Open##verb")`. A text that is not written right here needs [`msg!`] where
/// it is.
pub fn tr(text: &'static str) -> &'static str {
    #[cfg(debug_assertions)]
    known(text);
    shown(match table(language()).and_then(|t| t.get(text)) {
        Some(Entry::Text(s)) => s,
        _ => text,
    })
}
/// Without the note for the translator.
fn shown(text: &'static str) -> &'static str {
    let text = text.split_once("##").map_or(text, |(t, _)| t);
    if STRETCH.get() { stretched(text) } else { text }
}

/// A whole sentence with something in it: `tr!("Move “{name}” to the trash", name = title)`.
macro_rules! sentence {
    ($text:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::fill(
            $crate::i18n::tr($text),
            &[$((stringify!($name), &$value as &dyn std::fmt::Display)),+],
        )
    };
}
/// A sentence with a number, which stands for `{n}`:
/// `count!(n, "{n} scene in {place}", "{n} scenes in {place}", place = name)`.
macro_rules! count {
    ($n:expr, $one:literal, $many:literal $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::i18n::counted($n, $one, $many, &[$((stringify!($name), &$value as &dyn std::fmt::Display)),*])
    };
}
/// Marks a text that is shown with `tr(…)` somewhere else, such as one in a table.
macro_rules! msg {
    ($text:literal) => {
        $text
    };
}
pub(crate) use {count, msg, sentence as tr};

#[doc(hidden)]
pub fn fill(text: &str, with: &[(&str, &dyn Display)]) -> String {
    let mut out = String::with_capacity(text.len() + 24);
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        out += before;
        let value = after.split_once('}').and_then(|(name, rest)| {
            with.iter().find(|w| w.0 == name).map(|(_, value)| (value.to_string(), rest))
        });
        match value {
            Some((value, after)) => {
                if apart(&value) {
                    out.extend(["\u{2068}", &value, "\u{2069}"]);
                } else {
                    out += &value;
                }
                rest = after;
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out + rest
}

/// Whether a value needs signs around it that are not seen: without them an English title takes the
/// quotation marks and numbers beside it along in an Arabic sentence.
fn apart(value: &str) -> bool {
    language().rtl()
        && !WITHIN.get()
        && value.chars().any(|c| c.is_alphabetic() && !crate::bidi::is_arabic(c))
}

#[doc(hidden)]
pub fn counted(n: usize, one: &'static str, many: &'static str, with: &[(&str, &dyn Display)]) -> String {
    #[cfg(debug_assertions)]
    known(many);
    let text = match table(language()).and_then(|t| t.get(many)) {
        Some(Entry::Forms(forms)) => forms.get(form(language(), n)).map(String::as_str),
        _ => None,
    };
    let text = text.unwrap_or(if n == 1 { one } else { many });
    let n = number(n);
    let all: Vec<_> = with.iter().copied().chain([("n", &n as &dyn Display)]).collect();
    fill(shown(text), &all)
}

/// The forms a word has after a number, in the order the tables have them (names of the CLDR).
pub fn forms(language: Language) -> &'static [&'static str] {
    use Language::*;
    match language {
        Chinese | Indonesian | Japanese | Korean | Vietnamese => &["other"],
        Polish | Russian | Ukrainian => &["one", "few", "many"],
        Czech | Romanian => &["one", "few", "other"],
        Arabic => &["zero", "one", "two", "few", "many", "other"],
        _ => &["one", "other"],
    }
}
/// Which of the [`forms`] a number takes.
fn form(language: Language, n: usize) -> usize {
    use Language::*;
    let (ten, hundred) = (n % 10, n % 100);
    let few = (2..=4).contains(&ten) && !(12..=14).contains(&hundred);
    match language {
        Chinese | Indonesian | Japanese | Korean | Vietnamese => 0,
        French | Hindi | Portuguese => usize::from(n > 1),
        Polish if n == 1 => 0,
        Polish => 2 - usize::from(few),
        Russian | Ukrainian if ten == 1 && hundred != 11 => 0,
        Russian | Ukrainian => 2 - usize::from(few),
        Czech => [2, 0, 1, 1, 1].get(n).copied().unwrap_or(2),
        Romanian if n == 1 => 0,
        Romanian => 2 - usize::from(n == 0 || (1..=19).contains(&hundred)),
        Arabic => match (n, hundred) {
            (0..=2, _) => n,
            (_, 3..=10) => 3,
            (_, 11..) => 4,
            _ => 5,
        },
        _ => usize::from(n != 1),
    }
}

/// `12,345` as the language of the menus writes it.
pub fn number(n: usize) -> String {
    use Language::*;
    let gap = match language() {
        Czech | Finnish | Norwegian | Polish | Russian | Swedish | Ukrainian => "\u{a0}",
        French => "\u{202f}",
        Dutch | German | Greek | Indonesian | Italian | Portuguese | Romanian | Spanish | Turkish
        | Vietnamese => ".",
        _ => ",",
    };
    // Four digits stay together in Spanish and Polish; Hindi counts in lakhs.
    let whole = n < 10_000 && matches!(language(), Spanish | Polish);
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        let left = digits.len() - i;
        let here =
            if language() == Hindi { left == 3 || left > 3 && left % 2 == 1 } else { left.is_multiple_of(3) };
        if i > 0 && here && !whole {
            out += gap;
        }
        out.push(d);
    }
    out
}
/// `1.5` as the language of the menus writes it.
pub fn decimal(value: f64, places: usize) -> String {
    use Language::*;
    let text = format!("{value:.places$}");
    match language() {
        EnglishUs | EnglishUk | Arabic | Chinese | Hindi | Japanese | Korean => text,
        _ => text.replace('.', ","),
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Entry {
    Text(String),
    Forms(Vec<String>),
}
type Table = HashMap<String, Entry>;

fn read(json: &str) -> Table {
    serde_json::from_str(json).unwrap_or_default()
}

/// Read at the first use; `None` for English.
fn table(language: Language) -> Option<&'static Table> {
    macro_rules! tables {
        ($($name:ident $code:literal)*) => {
            match language {
                Language::EnglishUs | Language::EnglishUk => return None,
                $(Language::$name => {
                    static TABLE: OnceLock<Table> = OnceLock::new();
                    TABLE.get_or_init(|| read(include_str!(concat!("../lang/", $code, ".json"))))
                })*
            }
        };
    }
    Some(tables! {
        Arabic "ar" Chinese "zh" Czech "cs" Dutch "nl" Finnish "fi" French "fr" German "de" Greek "el"
        Hindi "hi" Indonesian "id" Italian "it" Japanese "ja" Korean "ko" Norwegian "nb" Polish "pl"
        Portuguese "pt" Romanian "ro" Russian "ru" Spanish "es" Swedish "sv" Turkish "tr" Ukrainian "uk"
        Vietnamese "vi"
    })
}

/// The same text with every second or third letter doubled, but not those of a `{name}`.
fn stretched(text: &'static str) -> &'static str {
    thread_local!(static MADE: RefCell<HashMap<&'static str, &'static str>> = RefCell::default());
    let make = || {
        let (mut out, mut owed, mut inside) = (String::new(), 0.5, false);
        for c in text.chars() {
            out.push(c);
            inside = (inside || c == '{') && c != '}';
            if c.is_alphabetic() && !inside {
                owed += 0.4;
                if owed >= 1.0 {
                    out.push(c);
                    owed -= 1.0;
                }
            }
        }
        &*out.leak()
    };
    MADE.with_borrow_mut(|made| *made.entry(text).or_insert_with(make))
}

/// Stops a text that no translator would ever see.
#[cfg(debug_assertions)]
#[track_caller]
fn known(text: &str) {
    static ALL: OnceLock<std::collections::HashSet<String>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let list: Vec<Vec<String>> =
            serde_json::from_str(include_str!("../lang/messages.json")).unwrap_or_default();
        list.into_iter().filter_map(|m| m.last().cloned()).collect()
    });
    assert!(
        all.contains(text),
        "“{text}” is not in lang/messages.json. If it comes from a table, write it there as msg!(\"…\"). \
         Then: UPDATE=1 cargo test -p storyloom --test languages"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_go_into_the_sentence() {
        let name = "a {n} b";
        assert_eq!(fill("“{name}”: {n}, {what}", &[("n", &3), ("name", &name)]), "“a {n} b”: 3, {what}");
        assert_eq!(fill("{", &[]), "{");
    }

    #[test]
    fn a_book_speaks_its_own_language() {
        set(Language::German);
        assert_eq!(within(Language::Turkish, || number(1234567)), "1.234.567");
        assert_eq!(tr_in(Language::Turkish, "Hook##start that catches the reader"), "Kanca");
        assert_eq!(tr_in(Language::EnglishUk, "Hook##start that catches the reader"), "Hook");
        assert_eq!(language(), Language::German, "the menus stay as they are");
    }

    #[test]
    #[cfg(debug_assertions)]
    fn stretched_texts_are_longer_and_keep_their_places() {
        stretch(true);
        let long = tr("In the new world");
        assert!(long.chars().count() > "In the new world".len() * 13 / 10, "{long}");
        assert_eq!(fill(stretched("{name} at {n}"), &[("name", &"x"), ("n", &1)]), "x att 1");
        stretch(false);
        assert_eq!(tr("In the new world"), "In the new world");
    }

    #[test]
    fn numbers_choose_their_form() {
        use Language::*;
        let of = |l, numbers: &[usize]| numbers.iter().map(|n| forms(l)[form(l, *n)]).collect::<Vec<_>>();
        assert_eq!(of(Turkish, &[0, 1, 2]), ["other", "one", "other"]);
        assert_eq!(of(French, &[0, 1, 2]), ["one", "one", "other"]);
        assert_eq!(
            of(Russian, &[1, 2, 5, 11, 12, 21, 111]),
            ["one", "few", "many", "many", "many", "one", "many"]
        );
        assert_eq!(of(Polish, &[1, 3, 5, 13, 21, 22]), ["one", "few", "many", "many", "many", "few"]);
        assert_eq!(of(Czech, &[0, 1, 4, 5]), ["other", "one", "few", "other"]);
        assert_eq!(of(Romanian, &[0, 1, 19, 20, 101]), ["few", "one", "few", "other", "few"]);
        assert_eq!(
            of(Arabic, &[0, 1, 2, 3, 11, 100, 103]),
            ["zero", "one", "two", "few", "many", "other", "few"]
        );
        assert_eq!(of(Japanese, &[0, 1, 2]), ["other"; 3]);
        for l in Language::ALL {
            assert!((0..300).all(|n| form(l, n) < forms(l).len()), "{l:?}");
        }
    }

    #[test]
    fn numbers_are_written_as_usual() {
        let written = |l| {
            set(l);
            (number(1234567), number(1234), decimal(1.5, 1))
        };
        let is = |a: &str, b: &str, c: &str| (a.into(), b.into(), c.into());
        assert_eq!(written(Language::Turkish), is("1.234.567", "1.234", "1,5"));
        assert_eq!(written(Language::Hindi), is("12,34,567", "1,234", "1.5"));
        assert_eq!(written(Language::Polish), is("1\u{a0}234\u{a0}567", "1234", "1,5"));
        assert_eq!(written(Language::EnglishUk), is("1,234,567", "1,234", "1.5"));
    }
}
