//! The marks inside a line of Markdown: emphasis, links, footnotes, tags and escapes.

use super::notes::{self, Notes};
use loom_core::{Format, Para, Style, Text};
use std::sync::Arc;

/// Stretches of a paragraph between the marks for emphasis.
enum Piece {
    Text(String),
    Note(Arc<Text>),
    /// A run of `*`, `_` or `~`: how many are left, whether it can start or end emphasis.
    Mark {
        sign: char,
        left: usize,
        opens: bool,
        closes: bool,
    },
}

/// Reads emphasis, links, footnotes and escapes into `para`. Returns the number of pictures.
pub fn inline(source: &str, para: &mut Para, notes: &mut Notes) -> usize {
    let mut pictures = 0;
    let mut pieces = vec![];
    let mut text = String::new();
    let mut rest = source;
    let mut before = ' ';
    let last_link = if source.contains("](") { source.rfind(')') } else { None };
    // Where links end, counted from the end of the source, and how long the rest of them is.
    let mut addresses: Vec<(usize, usize)> = vec![];
    while let Some(c) = rest.chars().next() {
        let after_c = &rest[c.len_utf8()..];
        let picture = c == '!' && after_c.starts_with('[');
        let used = if let Some(&(at, len)) = addresses.last()
            && at == rest.len()
        {
            addresses.pop();
            len
        } else if let Some((note, len)) = footnote(rest, notes) {
            pieces.push(Piece::Text(std::mem::take(&mut text)));
            pieces.push(Piece::Note(note));
            len
        } else if let Some((label, len)) = last_link
            .filter(|end| source.len() - rest.len() < *end)
            .and_then(|_| link(&rest[usize::from(picture)..]))
        {
            // Only the label is read on; its end is remembered to leave out the address.
            let start = 1 + usize::from(picture);
            pictures += usize::from(picture);
            addresses.push((rest.len() - start - label, len));
            start
        } else if c == '\\' && after_c.starts_with(|c: char| c.is_ascii_punctuation()) {
            text.push_str(&after_c[..1]);
            2
        } else if c == '`'
            && let Some((code, len)) = code(rest)
        {
            text.push_str(code);
            len
        } else if c == '<'
            && let Some((parts, len)) = tag(rest)
        {
            let apart = text.chars().next_back().unwrap_or(before).is_whitespace();
            if parts && !apart && !rest[len..].starts_with(char::is_whitespace) {
                text.push(' ');
            }
            len
        } else if c == '&'
            && let Some((sign, len)) = entity(rest)
        {
            text.push_str(sign);
            len
        } else if matches!(c, '*' | '_' | '~') {
            let left = rest.chars().take_while(|x| *x == c).count();
            let after = rest[left..].chars().next().unwrap_or(' ');
            let (opens, closes) = flanks(c, before, after);
            if c == '~' && left != 2 || !opens && !closes {
                text.push_str(&rest[..left]);
            } else {
                pieces.push(Piece::Text(std::mem::take(&mut text)));
                pieces.push(Piece::Mark { sign: c, left, opens, closes });
            }
            left
        } else {
            text.push(c);
            c.len_utf8()
        };
        before = rest[..used].chars().next_back().unwrap_or(' ');
        rest = &rest[used..];
    }
    pieces.push(Piece::Text(text));
    emphasise(pieces, para);
    pictures
}

/// Whether a run of marks can start and end emphasis, by the characters around it.
fn flanks(sign: char, before: char, after: char) -> (bool, bool) {
    let is_word = |c: char| c.is_alphanumeric();
    let left = !after.is_whitespace() && (is_word(after) || !is_word(before));
    let right = !before.is_whitespace() && (is_word(before) || !is_word(after));
    if sign == '_' {
        // snake_case stays as it is.
        (left && !is_word(before), right && !is_word(after))
    } else {
        (left, right)
    }
}

fn emphasise(mut pieces: Vec<Piece>, para: &mut Para) {
    /// Bounds the search for the start of emphasis in broken text.
    const REACH: usize = 100;
    const STYLES: [Style; 3] = [Style::ITALIC, Style::BOLD, Style::STRIKE];
    // How many more emphases of each kind are open after a piece than before it.
    let mut change = vec![[0i32; 3]; pieces.len() + 1];
    let mut open: Vec<usize> = vec![];
    for i in 0..pieces.len() {
        let Piece::Mark { sign, opens, closes, .. } = pieces[i] else { continue };
        let left_at = |pieces: &[Piece], at: usize| match pieces[at] {
            Piece::Mark { sign: s, left, .. } if s == sign => left,
            _ => 0,
        };
        while closes && left_at(&pieces, i) > 0 {
            let mut near = open.iter().enumerate().rev().take(REACH);
            let Some((start, _)) = near.find(|(_, o)| left_at(&pieces, **o) > 0) else { break };
            let from = open[start];
            let (a, b) = (left_at(&pieces, from), left_at(&pieces, i));
            let width = a.min(b).min(2);
            let style = if sign == '~' { 2 } else { width - 1 };
            change[from + 1][style] += 1;
            change[i][style] -= 1;
            for at in [from, i] {
                if let Piece::Mark { left, .. } = &mut pieces[at] {
                    *left -= width;
                }
            }
            open.truncate(if a == width { start } else { start + 1 });
        }
        if opens && left_at(&pieces, i) > 0 {
            open.push(i);
        }
    }
    let mut depth = [0i32; 3];
    for (piece, change) in pieces.iter().zip(change) {
        let mut format = Format::default();
        for (n, style) in STYLES.into_iter().enumerate() {
            depth[n] += change[n];
            format.style = format.style.with(style, depth[n] > 0);
        }
        match piece {
            Piece::Text(t) => para.push(t, format),
            Piece::Note(note) => para.push_note(note.clone(), format),
            Piece::Mark { sign, left, .. } => para.push(&sign.to_string().repeat(*left), format),
        }
    }
}

/// The footnote of `[^name]` or `^[words]`, and how long this is.
fn footnote(s: &str, notes: &mut Notes) -> Option<(Arc<Text>, usize)> {
    if let Some((name, rest)) = notes::name(s) {
        return Some((notes.get(name)?, s.len() - rest.len()));
    }
    let words = s.strip_prefix("^[").filter(|w| !notes.inside && w.contains(']'))?;
    let end = closing(words).filter(|end| *end > 0)?;
    Some((Arc::new(notes::text(&[words[..end].to_owned()])), end + 3))
}

/// Where the bracket ends that was opened before `s`.
fn closing(s: &str) -> Option<usize> {
    let mut depth = 1;
    let close = s.char_indices().take(1000).find(|(_, c)| {
        depth += i32::from(*c == '[') - i32::from(*c == ']');
        depth == 0
    })?;
    Some(close.0)
}

/// Lengths of `label` and `](address)` if `s` starts with a link. An address has no spaces, except
/// before a title in quotation marks; anything else are words in brackets.
fn link(s: &str) -> Option<(usize, usize)> {
    let label = s.strip_prefix('[')?;
    let close = closing(label)?;
    let address = label[close..].strip_prefix("](")?;
    let end = address.char_indices().take(2000).find(|(_, c)| *c == ')')?.0;
    let first = address[..end].trim();
    let rest = match first.strip_prefix('<') {
        Some(inner) => inner.split_once('>')?.1,
        None => first.split_once(char::is_whitespace).map_or("", |a| a.1),
    };
    let is_address = rest.is_empty() || rest.trim_start().starts_with(['"', '\'']);
    is_address.then_some((close, end + 3))
}
/// Text between backticks and the length with them.
fn code(s: &str) -> Option<(&str, usize)> {
    let ticks = s.bytes().take_while(|b| *b == b'`').count();
    let end = s[ticks..].find(&s[..ticks]).filter(|e| *e > 0)?;
    Some((&s[ticks..ticks + end], end + 2 * ticks))
}
/// Length of an HTML tag for formatting, and whether it parts two words. Its text stays.
fn tag(s: &str) -> Option<(bool, usize)> {
    let end = s.char_indices().take(100).find(|(_, c)| *c == '>')?.0;
    let inner = s[1..end].trim_matches('/');
    let (name, settings) = inner.split_once([' ', '/']).unwrap_or((inner, ""));
    // "<I think so>" are words of the author.
    if !settings.trim().is_empty() && !settings.contains('=') {
        return None;
    }
    let name = name.to_ascii_lowercase();
    let known =
        ["b", "i", "u", "em", "strong", "s", "del", "ins", "sub", "sup", "span", "br", "p", "div", "center"];
    let parts = matches!(name.as_str(), "br" | "p" | "div");
    known.contains(&name.as_str()).then_some((parts, end + 1))
}
fn entity(s: &str) -> Option<(&'static str, usize)> {
    [("&nbsp;", "\u{a0}"), ("&amp;", "&"), ("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\"")]
        .into_iter()
        .find_map(|(name, sign)| s.starts_with(name).then_some((sign, name.len())))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Text with `b(..)`, `i(..)` and `s(..)` around formatted stretches.
    fn marked(source: &str) -> String {
        let mut p = Para::default();
        inline(source, &mut p, &mut Notes::default());
        let mut out = String::new();
        for (r, f) in p.segments() {
            let mut t = p.text[r].to_owned();
            for (style, name) in [(Style::ITALIC, "i"), (Style::BOLD, "b"), (Style::STRIKE, "s")] {
                if f.style.has(style) {
                    t = format!("{name}({t})");
                }
            }
            out += &t;
        }
        out
    }

    #[test]
    fn emphasis() {
        for (source, want) in [
            ("a *b* c", "a i(b) c"),
            ("**bold** and __çok__", "b(bold) and b(çok)"),
            ("***both***", "b(i(both))"),
            ("*a **b** c*", "i(a )b(i(b))i( c)"),
            ("**a *b***", "b(a )b(i(b))"),
            ("~~gone~~ ~5", "s(gone) ~5"),
            ("snake_case_word 2 * 3 * 4", "snake_case_word 2 * 3 * 4"),
            ("*open and **closed**", "*open and b(closed)"),
            ("\\*not\\* `*code*`", "*not* *code*"),
            ("“*Işık*,” dedi", "“i(Işık),” dedi"),
            ("_a_’s", "i(a)’s"),
            ("a [*link* text](http://x.y) b", "a i(link) text b"),
            ("[![alt](a.png)](b)", "alt"),
            ("<b>x</b> 1 < 2 &amp; <3", "x 1 < 2 & <3"),
            ("[note] (see)", "[note] (see)"),
        ] {
            assert_eq!(marked(source), want, "{source}");
        }
    }

    #[test]
    fn tags_and_links_take_no_words_with_them() {
        for (source, want) in [
            ("He said<br>nothing", "He said nothing"),
            ("one<br/> two <br />three", "one two three"),
            ("<p>one</p><p>two</p>", "one two"),
            ("<div align=\"center\">one</div>two", "one two"),
            ("un<b>believ</b>able", "unbelievable"),
            ("<I think she knows> he said", "<I think she knows> he said"),
            ("<b and c>", "<b and c>"),
            ("[He sat](and said no more) x", "[He sat](and said no more) x"),
            ("[a](x.y \"title\") [b](<x y>)", "a b"),
        ] {
            let mut p = Para::default();
            inline(source, &mut p, &mut Notes::default());
            assert_eq!(p.text.trim(), want, "{source}");
        }
    }
}
