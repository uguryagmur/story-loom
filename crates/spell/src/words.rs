//! Finds the words of a paragraph that are worth checking.

use crate::letters::is_apostrophe;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Lower,
    Title,
    Upper,
    Mixed,
}

impl Shape {
    pub fn of(word: &[char]) -> Self {
        let mut letters = word.iter().filter(|c| c.is_alphabetic());
        let first = letters.next().is_some_and(|c| c.is_uppercase());
        let (mut upper, mut lower) = (0, 0);
        for c in letters {
            if c.is_uppercase() {
                upper += 1;
            } else {
                lower += 1;
            }
        }
        match (first, upper, lower) {
            (false, 0, _) => Self::Lower,
            (true, 0, _) => Self::Title,
            (true, _, 0) => Self::Upper,
            _ => Self::Mixed,
        }
    }
}

pub fn is_hyphen(c: char) -> bool {
    matches!(c, '-' | '\u{2010}' | '\u{2011}')
}

/// The words of a text; words joined by hyphens are in one group.
pub fn groups(text: &str) -> Vec<Vec<Range<usize>>> {
    let mut out = vec![];
    let start = text.as_ptr() as usize;
    for chunk in text.split_whitespace() {
        if !is_link(chunk) {
            split(chunk, chunk.as_ptr() as usize - start, &mut out);
        }
    }
    out
}

fn split(chunk: &str, offset: usize, out: &mut Vec<Vec<Range<usize>>>) {
    let mut group: Vec<Range<usize>> = vec![];
    let mut chars = chunk.char_indices().peekable();
    while let Some((from, c)) = chars.next() {
        if !c.is_alphanumeric() {
            continue;
        }
        let mut to = from + c.len_utf8();
        while let Some(&(at, c)) = chars.peek() {
            let after = at + c.len_utf8();
            let inside = c.is_alphanumeric()
                || is_invisible(c)
                || is_apostrophe(c) && chunk[after..].starts_with(char::is_alphanumeric);
            if !inside {
                break;
            }
            to = after;
            chars.next();
        }
        let joined = group.last().is_some_and(|last| {
            let mut between = chunk[last.end - offset..from].chars();
            between.next().is_some_and(is_hyphen) && between.next().is_none()
        });
        if !joined && !group.is_empty() {
            out.push(std::mem::take(&mut group));
        }
        group.push(offset + from..offset + to);
    }
    if !group.is_empty() {
        out.push(group);
    }
}

/// Accents kept apart from their letter, soft hyphens, joiners, the signs of Arabic and Hindi that
/// are no letters.
fn is_invisible(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{ad}' | '\u{200b}'..='\u{200d}' | '\u{2060}')
        || matches!(c, '\u{610}'..='\u{61a}' | '\u{64b}'..='\u{65f}' | '\u{6d6}'..='\u{6ed}')
        || matches!(c, '\u{93c}' | '\u{94d}' | '\u{951}'..='\u{954}')
}

fn is_link(chunk: &str) -> bool {
    let chunk = chunk.trim_matches(|c: char| !c.is_alphanumeric() && c != '@' && c != '#');
    if chunk.starts_with(['@', '#']) || chunk.contains("://") {
        return true;
    }
    if chunk.get(..4).is_some_and(|s| s.eq_ignore_ascii_case("www.")) {
        return true;
    }
    if let Some((name, host)) = chunk.split_once('@') {
        return !name.is_empty() && host.contains('.');
    }
    let host = chunk.split(['/', '?', '\'', '’']).next().unwrap_or(chunk);
    host.rsplit_once('.').is_some_and(|(name, end)| {
        !name.is_empty() && matches!(end, "com" | "net" | "org" | "edu" | "gov" | "tr" | "io" | "uk")
    })
}

/// "Hayııır", "sooo": three or more equal letters are meant to be. Gives the word with one
/// and with two letters instead.
pub fn without_drawl(word: &[char]) -> Vec<Vec<char>> {
    let same = |a: char, b: char| a == b || a.to_lowercase().eq(b.to_lowercase());
    if !word.windows(3).any(|w| same(w[0], w[1]) && same(w[1], w[2])) {
        return vec![];
    }
    [1, 2]
        .map(|keep| {
            word.chunk_by(|&a, &b| same(a, b))
                .flat_map(|run| if run.len() > 2 { &run[..keep] } else { run })
                .copied()
                .collect()
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(text: &str) -> Vec<Vec<&str>> {
        groups(text).into_iter().map(|g| g.into_iter().map(|r| &text[r]).collect()).collect()
    }

    #[test]
    fn words_and_groups() {
        assert_eq!(
            all("“Ela’nın 'evi' — well-known… geldi.Sonra"),
            [vec!["Ela’nın"], vec!["evi"], vec!["well", "known"], vec!["geldi"], vec!["Sonra"]]
        );
    }

    #[test]
    fn links() {
        for link in ["www.a.com", "(http://a.b/c)", "a@b.co", "site.com.tr/x", "#tag", "@name,", "a.org."] {
            assert!(all(link).is_empty(), "{link}");
        }
        assert_eq!(all("a. b @ c").len(), 3);
    }

    #[test]
    fn drawl() {
        let word: Vec<char> = "Aaaşkııım".chars().collect();
        let short: Vec<String> = without_drawl(&word).into_iter().map(String::from_iter).collect();
        assert_eq!(short, ["Aşkım", "Aaşkıım"]);
        assert!(without_drawl(&['a', 'a']).is_empty());
    }
}
