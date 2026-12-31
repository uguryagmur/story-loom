//! `*italic*`, `**bold**`, `***both***` and `_underlined_` in a line.

use loom_core::{Format, Para, ParaKind, Style};

/// A paragraph of these words. Signs without a partner, and those after `\`, stay.
pub fn emphasised(kind: ParaKind, words: &str) -> Para {
    const SIGNS: [(&str, &[Style]); 4] = [
        ("***", &[Style::BOLD, Style::ITALIC]),
        ("**", &[Style::BOLD]),
        ("*", &[Style::ITALIC]),
        ("_", &[Style::UNDERLINE]),
    ];
    let mut para = Para::of(kind, "");
    let mut format = Format::default();
    let mut open = [false; 4];
    let mut rest = words;
    let mut before = ' ';
    // The last sign of each kind, so that one without a partner is not looked for again.
    let last = SIGNS.map(|(sign, _)| words.rfind(sign).unwrap_or(0));
    while let Some(c) = rest.chars().next() {
        let at = words.len() - rest.len();
        if c == '\\' && rest[1..].starts_with(['*', '_', '\\']) {
            para.push(&rest[1..2], format);
            (before, rest) = ('\\', &rest[2..]);
            continue;
        }
        let sign = SIGNS.iter().enumerate().find(|(n, (sign, _))| {
            let after = rest.strip_prefix(sign).and_then(|r| r.chars().next()).unwrap_or(' ');
            // The lines in "a_b_c" are part of a name.
            let inside = c == '_' && before.is_alphanumeric() && after.is_alphanumeric();
            rest.starts_with(sign)
                && !inside
                && if open[*n] { !before.is_whitespace() } else { !after.is_whitespace() && last[*n] > at }
        });
        let used = match sign {
            Some((n, (sign, styles))) => {
                open[n] = !open[n];
                for style in *styles {
                    format.style = format.style.with(*style, open[n]);
                }
                sign.len()
            }
            None => {
                para.push(&rest[..c.len_utf8()], format);
                c.len_utf8()
            }
        };
        before = c;
        rest = &rest[used..];
    }
    para
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_become_formats() {
        let shown = |words: &str| {
            let p = emphasised(ParaKind::Body, words);
            let part = |(r, f): (std::ops::Range<usize>, Format)| {
                let names = [(Style::BOLD, "b"), (Style::ITALIC, "i"), (Style::UNDERLINE, "u")];
                let names: String = names.iter().filter(|(s, _)| f.style.has(*s)).map(|n| n.1).collect();
                if names.is_empty() { p.text[r].to_owned() } else { format!("{names}({})", &p.text[r]) }
            };
            p.segments().into_iter().map(part).collect::<String>()
        };
        for (words, want) in [
            ("a *b* c", "a i(b) c"),
            ("**Işık** ve ***ses***", "b(Işık) ve bi(ses)"),
            ("_a *b*_", "u(a )iu(b)"),
            ("2 * 3 * 4, *open", "2 * 3 * 4, *open"),
            ("\\*a\\* 5_", "*a* 5_"),
            ("a_b_c _d_e_ _f_’s", "a_b_c u(d_e) u(f)’s"),
        ] {
            assert_eq!(shown(words), want);
        }
    }
}
