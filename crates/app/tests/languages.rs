//! Every text of the interface is in every language, with its placeholders and all its forms.
//!
//! `UPDATE=1 cargo test -p storyloom --test languages` collects the texts from the source into
//! `lang/messages.json` and takes those out of the translations that nothing uses any more.

use loom_core::Language;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
use storyloom::i18n;

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("lang")
}

/// The Rust string that starts at the quotation mark, and what follows it.
fn literal(source: &str) -> Option<(String, &str)> {
    let mut chars = source.strip_prefix('"')?.char_indices();
    let mut out = String::new();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, &source[i + 2..])),
            '\\' => match chars.next()?.1 {
                'n' => out.push('\n'),
                'u' => {
                    let hex: String = chars.by_ref().map(|c| c.1).skip(1).take_while(|c| *c != '}').collect();
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                '\n' => {
                    let rest = chars.as_str();
                    let gap = rest.len() - rest.trim_start().len();
                    chars = chars.as_str()[gap..].char_indices();
                }
                c => out.push(c),
            },
            c => out.push(c),
        }
    }
    None
}

/// `[text]`, or `[one, many]` for a text with a number, in the order of the source.
fn collect(source: &str, out: &mut BTreeSet<Vec<String>>) {
    // Texts in tests are not shown to anybody.
    let source = source.split("#[cfg(test)]\nmod tests {").next().unwrap_or_default();
    for (call, texts) in
        [("tr(", 1), ("tr!(", 1), ("msg!(", 1), ("edit(", 1), ("edit_run(", 1), ("count!(", 2)]
    {
        for (at, _) in source.match_indices(call) {
            if source[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                continue;
            }
            let mut rest = source[at + call.len()..].trim_start();
            rest = rest.strip_prefix("cx, ").unwrap_or(rest);
            if texts == 2 {
                rest = &rest[rest.find('"').unwrap_or(rest.len())..];
            }
            let mut found = vec![];
            while found.len() < texts
                && let Some((text, after)) = literal(rest)
            {
                found.push(text);
                rest = after.trim_start().trim_start_matches(',').trim_start();
            }
            if found.len() == texts {
                out.insert(found);
            }
        }
    }
}

fn messages() -> BTreeSet<Vec<String>> {
    fn walk(dir: &Path, out: &mut BTreeSet<Vec<String>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("i18n.rs") {
                collect(&fs::read_to_string(&path).unwrap().replace("\r\n", "\n"), out);
            }
        }
    }
    let mut out = BTreeSet::new();
    walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut out);
    out
}

fn write(file: &Path, value: &impl serde::Serialize) {
    fs::write(file, serde_json::to_string_pretty(value).unwrap() + "\n").unwrap();
}

/// The `{names}` in a text.
fn places(text: &str) -> BTreeSet<&str> {
    text.split('{').skip(1).filter_map(|p| p.split_once('}')).map(|p| p.0).collect()
}

fn translations(l: Language) -> BTreeMap<String, Value> {
    let file = folder().join(format!("{}.json", l.code()));
    serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap_or_else(|e| panic!("{file:?}: {e}"))
}

#[test]
fn the_list_of_messages_is_up_to_date() {
    let (file, now) = (folder().join("messages.json"), messages());
    let old: BTreeSet<Vec<String>> =
        fs::read_to_string(&file).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    if now == old {
        return;
    }
    assert!(
        std::env::var_os("UPDATE").is_some(),
        "New: {:#?}\nGone: {:#?}\nRun: UPDATE=1 cargo test -p storyloom --test languages",
        now.difference(&old).collect::<Vec<_>>(),
        old.difference(&now).collect::<Vec<_>>()
    );
    write(&file, &now);
    let keys: BTreeSet<&String> = now.iter().filter_map(|m| m.last()).collect();
    for l in Language::ALL.into_iter().filter(|l| l.code() != "en") {
        let mut all = translations(l);
        all.retain(|k, _| keys.contains(k));
        write(&folder().join(format!("{}.json", l.code())), &all);
    }
}

#[test]
#[ignore = "until the translations are in"]
fn every_text_is_in_every_language() {
    let messages = messages();
    let mut wrong = vec![];
    for l in Language::ALL.into_iter().filter(|l| l.code() != "en") {
        let all = translations(l);
        for m in &messages {
            let key = m.last().unwrap();
            let plain = |s: &str| s.split("##").next().unwrap_or_default().to_owned();
            let mut say = |what: &str| wrong.push(format!("{}  {what}: {key}", l.code()));
            let found: Vec<&str> = match (all.get(key), m.len()) {
                (None, _) => {
                    say("missing");
                    continue;
                }
                (Some(Value::String(s)), 1) => vec![s],
                (Some(Value::Array(a)), 2) if a.len() == i18n::forms(l).len() => {
                    a.iter().filter_map(Value::as_str).collect()
                }
                _ => {
                    say("wrong forms");
                    continue;
                }
            };
            for text in found {
                // "One scene" may leave the number out.
                let (mut has, mut wants) = (places(text), places(key));
                if m.len() == 2 {
                    has.remove("n");
                    wants.remove("n");
                }
                if has != wants {
                    say("other placeholders");
                }
                if text.trim().is_empty() || text.contains("##") {
                    say("empty, or with the note for the translator");
                }
                let ends = |s: &str| (s.ends_with('…'), s.starts_with(' '), s.ends_with(' '));
                if ends(text) != ends(&plain(key)) {
                    say("other ending");
                }
            }
        }
    }
    let n = wrong.len();
    wrong.truncate(60);
    assert!(n == 0, "{n} texts:\n{}", wrong.join("\n"));
}
