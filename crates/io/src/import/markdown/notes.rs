//! Footnotes of Markdown: `[^1]` in the text, and somewhere `[^1]: The words of the note.`

use super::inline::inline;
use loom_core::{Para, Text};
use std::{collections::HashMap, sync::Arc};

/// How much text footnotes may bring that are used again and again.
const MOST_AGAIN: usize = 1 << 20;

#[derive(Default)]
pub struct Notes {
    /// In the order of the file, with their paragraphs.
    all: Vec<(String, Vec<String>)>,
    made: HashMap<String, Arc<Text>>,
    again: usize,
    /// The text is itself in a footnote, so it has none.
    pub inside: bool,
}

/// The name of a footnote and what follows it: `[^name]…`
pub fn name(s: &str) -> Option<(&str, &str)> {
    let (name, rest) = s.strip_prefix("[^")?.split_once(']')?;
    let is_name = !name.is_empty() && name.len() <= 100 && !name.contains([' ', '\t', '[', '^']);
    is_name.then_some((name, rest))
}

/// The name and the first line of a footnote: `[^name]: words`
fn definition(line: &str) -> Option<(&str, &str)> {
    // Four spaces belong to the footnote above.
    let start = line.trim_start_matches(' ');
    let (name, rest) = name(start).filter(|_| line.len() - start.len() < 4)?;
    Some((name, rest.strip_prefix(':')?.trim()))
}

fn is_indented(line: &str) -> bool {
    line.starts_with("    ") || line.starts_with('\t')
}

impl Notes {
    /// Takes the footnotes out of the lines. One that nothing refers to stays where it is.
    pub fn take(lines: Vec<(bool, String)>) -> (Self, Vec<(bool, String)>) {
        let mut used: Vec<String> = vec![];
        for (_, line) in lines.iter().filter(|l| definition(&l.1).is_none()) {
            used.extend(line.match_indices("[^").filter_map(|(i, _)| Some(name(&line[i..])?.0.to_owned())));
        }
        used.sort_unstable();
        let mut out = Self::default();
        let mut rest: Vec<(bool, String)> = vec![];
        let (mut open, mut blank, mut code) = (false, false, false);
        for (new_page, line) in lines {
            let words = line.trim();
            let is_new = |name: &str| {
                used.binary_search_by(|u| u.as_str().cmp(name)).is_ok() && !out.made.contains_key(name)
            };
            if let Some((name, first)) = definition(&line).filter(|(name, _)| !code && is_new(name)) {
                out.made.insert(name.into(), Arc::default());
                out.all.push((name.into(), vec![first.into()]));
                (open, blank) = (true, false);
                continue;
            }
            if open && words.is_empty() {
                blank = true;
                continue;
            }
            // Below an empty line only what is indented goes on.
            open &= definition(&line).is_none() && (!blank || is_indented(&line));
            if let Some((_, paras)) = out.all.last_mut().filter(|_| open) {
                match paras.last_mut() {
                    Some(last) if !blank && !last.is_empty() => *last += &format!(" {words}"),
                    Some(last) if last.is_empty() => words.clone_into(last),
                    _ => paras.push(words.into()),
                }
                blank = false;
                continue;
            }
            if std::mem::take(&mut blank) && rest.last().is_some_and(|l| !l.1.trim().is_empty()) {
                rest.push((false, String::new()));
            }
            code ^= words.starts_with("```") || words.starts_with("~~~");
            rest.push((new_page, line));
        }
        out.made.clear();
        (out, rest)
    }

    /// The footnote with this name, for a place in the text.
    pub fn get(&mut self, name: &str) -> Option<Arc<Text>> {
        if self.inside {
            return None;
        }
        if let Some(note) = self.made.get(name) {
            self.again += note.paras().iter().map(|p| p.text.len() + 100).sum::<usize>();
            return (self.again < MOST_AGAIN).then(|| note.clone());
        }
        let (_, paras) = self.all.iter().find(|n| n.0 == name)?;
        let note = Arc::new(text(paras));
        self.made.insert(name.into(), note.clone());
        Some(note)
    }

    /// Those that no place in the text got, as they were written.
    pub fn left(&self) -> impl Iterator<Item = String> {
        let left = self.all.iter().filter(|n| !self.made.contains_key(&n.0));
        left.flat_map(|(name, paras)| {
            let first = format!("[^{name}]: {}", paras[0]);
            std::iter::once(first).chain(paras[1..].iter().cloned())
        })
    }
}

/// The words of a footnote with their formats.
pub fn text(paras: &[String]) -> Text {
    let mut inside = Notes { inside: true, ..Notes::default() };
    let made: Vec<Para> = paras
        .iter()
        .map(|source| {
            let mut p = Para::default();
            inline(source, &mut p, &mut inside);
            p
        })
        .collect();
    Text::from(made).simple()
}
