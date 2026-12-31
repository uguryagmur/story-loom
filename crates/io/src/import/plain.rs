use super::split::{self, Line, Role, count};
use super::{Manuscript, encoding, words};
use loom_core::{Format, Para, ParaKind, Style};

/// Bytes of a text file: UTF-8, UTF-16 with a mark, or the Turkish Windows encoding (1254).
pub fn read_text(bytes: &[u8]) -> Manuscript {
    let source = encoding::decode(bytes);
    split::split(unwrap_lines(source_lines(&source)))
}

/// Lines without line ends and control characters; `true` for the first one of a page.
fn source_lines(source: &str) -> Vec<(bool, String)> {
    let source = loom_core::lang::composed(&source.replace("\r\n", "\n"));
    let mut out = vec![];
    for (n, page) in source.split('\u{c}').enumerate() {
        for (i, l) in page.split(['\n', '\r', '\u{b}', '\u{85}', '\u{2028}', '\u{2029}']).enumerate() {
            out.push((n > 0 && i == 0, l.replace(|c: char| c.is_control() && c != '\t', "")));
        }
    }
    out
}

/// Joins the lines of files where an editor broke every paragraph at 60 to 80 characters.
fn unwrap_lines(source: Vec<(bool, String)>) -> Vec<Line> {
    let length = |s: &str| s.chars().count();
    let long = |s: &str| (50..=100).contains(&length(s.trim_end()));
    // Lines with another line right below.
    let inner = || source.windows(2).filter(|w| !w[0].1.trim().is_empty() && !w[1].1.trim().is_empty());
    let (all, full) = (inner().count(), inner().filter(|w| long(&w[0].1)).count());
    let width = source.iter().map(|l| length(l.1.trim_end())).max().unwrap_or(0);
    let wrapped = all > 1 && full * 2 > all && width <= 100;

    let mut out: Vec<Line> = vec![];
    let mut above: Option<usize> = None;
    for (new_page, line) in source {
        let words = line.trim();
        let alone = words::is_ornament(words)
            || words::heading(words).is_some_and(|h| !h.loose)
            || words::numbered(words).is_some_and(|n| n.1.is_empty());
        let next_word = words.split_whitespace().next().map_or(0, length);
        // The next word did not fit above, so the line was broken there by the editor.
        let continues = wrapped
            && !words.is_empty()
            && !alone
            && !line.starts_with([' ', '\t'])
            && above.is_some_and(|len| len + 1 + next_word + 8 > width);
        match out.last_mut() {
            Some(last) if continues => {
                if !(last.para.text.ends_with('-') && words.starts_with(char::is_lowercase)) {
                    last.para.text.push(' ');
                }
                last.para.text.push_str(words);
            }
            _ => out.push(Line { para: Para::plain(words), new_page, ..Line::default() }),
        }
        above = (!words.is_empty() && !alone).then(|| length(line.trim_end()));
    }
    out
}

pub fn read_markdown(source: &str) -> Manuscript {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let lines = source_lines(source);
    let mut reader = Markdown::default();
    let mut rest = lines.as_slice();
    if let Some(end) = front_matter(rest) {
        for (_, l) in &rest[1..end] {
            reader.property(l);
        }
        rest = &rest[end + 1..];
    }
    for (i, (_, line)) in rest.iter().enumerate() {
        reader.line(line, rest.get(i + 1).map_or("", |l| &l.1));
    }
    reader.end_para();

    let mut out = split::split(reader.out);
    if !reader.title.is_empty() {
        out.title = reader.title;
    }
    out.author = reader.author;
    if !reader.properties.is_empty() {
        out.notes.push(format!("Details at the top were left out: {}", reader.properties.join("; ")));
    }
    if reader.pictures > 0 {
        let was = if reader.pictures == 1 { "was" } else { "were" };
        out.notes.push(format!("{} {was} replaced by the description", count(reader.pictures, "picture")));
    }
    out
}

/// Number of the line that closes a block of `name: value` lines between two `---`.
fn front_matter(lines: &[(bool, String)]) -> Option<usize> {
    if lines.first()?.1.trim_end() != "---" {
        return None;
    }
    let end = lines.iter().skip(1).position(|l| matches!(l.1.trim_end(), "---" | "..."))? + 1;
    let is_property = |l: &str| {
        let name = l.split_once(':').map_or("", |p| p.0);
        l.starts_with([' ', '-', '#']) || (!name.is_empty() && !name.contains(' '))
    };
    (end > 1 && lines[1..end].iter().all(|l| is_property(&l.1))).then_some(end)
}

#[derive(Default)]
struct Markdown {
    out: Vec<Line>,
    /// Lines of the open paragraph.
    para: String,
    kind: ParaKind,
    /// The line above is empty.
    blank: bool,
    code: bool,
    title: String,
    author: String,
    properties: Vec<String>,
    pictures: usize,
}

impl Markdown {
    fn property(&mut self, line: &str) {
        let (name, value) = line.split_once(':').unwrap_or(("", line));
        let value = value.trim().trim_matches(['"', '\'']);
        match name {
            "title" => self.title = value.into(),
            "author" => self.author = value.into(),
            _ if line.trim().is_empty() => {}
            _ => self.properties.push(line.trim().into()),
        }
    }

    fn line(&mut self, line: &str, next: &str) {
        let fence = |s: &str| s.trim_start().starts_with("```") || s.trim_start().starts_with("~~~");
        if self.code {
            self.code = !fence(line);
            if self.code {
                self.out.push(Line { para: Para::plain(line), ..Line::default() });
            }
            return;
        }
        let mut words = line.trim();
        if words.is_empty() {
            self.end_para();
            // The first empty line only ends the paragraph.
            if self.blank {
                self.out.push(Line::default());
            }
            self.blank = true;
            return;
        }
        self.blank = false;
        if fence(line) {
            self.end_para();
            self.code = true;
            // A name after the fence is a language; anything else is text.
            let info = words.trim_start_matches(['`', '~']);
            if info.contains(char::is_whitespace) || words.ends_with("```") && !info.is_empty() {
                self.code = false;
                self.out.push(Line { para: Para::plain(words), ..Line::default() });
            }
            return;
        }
        // Below a sentence, a line is a break and not the underline of a heading.
        let sentence = self.para.ends_with(['.', '!', '?', '…', ',', '"', '”', '’', '»', '*', '_']);
        if !self.para.is_empty() && is_underline(words) && !(sentence && words.starts_with('-')) {
            let role = Role::Heading(if words.starts_with('=') { 1 } else { 2 });
            let text = std::mem::take(&mut self.para);
            self.push(role, ParaKind::Body, &text);
            return;
        }
        if words::is_ornament(words) {
            self.end_para();
            self.out.push(Line { para: Para::of(ParaKind::SceneBreak, ""), ..Line::default() });
            return;
        }
        let hashes = words.bytes().take_while(|b| *b == b'#').count() as u8;
        if (1..=6).contains(&hashes) && words[usize::from(hashes)..].starts_with([' ', '\t']) {
            self.end_para();
            let text = words.trim_start_matches('#').trim();
            let bare = text.trim_end_matches('#');
            let text = if bare.ends_with(' ') { bare.trim_end() } else { text };
            self.push(Role::Heading(hashes), ParaKind::Body, text);
            return;
        }
        if let Some(rest) = words.strip_prefix('>') {
            if self.kind != ParaKind::Quote {
                self.end_para();
            }
            self.kind = ParaKind::Quote;
            words = rest.trim_start_matches(['>', ' ']);
            if words.is_empty() {
                self.end_para();
                return;
            }
        } else if let Some((kind, rest)) = list_item(words, self.in_numbers()) {
            // A number that only happens to start a line does not begin a list.
            if self.para.is_empty() || self.kind != ParaKind::Body || kind == ParaKind::Bullet {
                self.end_para();
                self.kind = kind;
                words = rest;
            }
        }
        if !self.para.is_empty() {
            self.para.push(' ');
        }
        let hard = line.ends_with("  ") || words.ends_with('\\');
        self.para.push_str(words.strip_suffix('\\').unwrap_or(words));
        if hard && !next.trim().is_empty() {
            let kind = self.kind;
            self.end_para();
            self.kind = kind;
        }
    }

    /// Whether the paragraph above is an item of a numbered list.
    fn in_numbers(&self) -> bool {
        if !self.para.is_empty() {
            return self.kind == ParaKind::Numbered;
        }
        let last = self.out.iter().rfind(|l| !l.para.text.is_empty() || l.para.is_block());
        last.is_some_and(|l| l.para.kind == ParaKind::Numbered)
    }

    fn end_para(&mut self) {
        let text = std::mem::take(&mut self.para);
        let kind = std::mem::take(&mut self.kind);
        if !text.is_empty() {
            self.push(Role::Text, kind, &text);
        }
    }

    fn push(&mut self, role: Role, kind: ParaKind, text: &str) {
        let mut para = Para::of(kind, "");
        self.pictures += inline(text, &mut para);
        self.out.push(Line { para, role, ..Line::default() });
    }
}

/// The line below a heading: `===` or `---`.
fn is_underline(s: &str) -> bool {
    s.len() > 1 && (s.bytes().all(|b| b == b'=') || s.bytes().all(|b| b == b'-'))
}

/// The kind of a list and the text after its sign. `goes_on`: the item above has a number.
fn list_item(s: &str, goes_on: bool) -> Option<(ParaKind, &str)> {
    if let Some(rest) = s.strip_prefix(['-', '*', '+']) {
        return rest.starts_with([' ', '\t']).then(|| (ParaKind::Bullet, rest.trim_start()));
    }
    let digits = s.bytes().take_while(u8::is_ascii_digit).count();
    let rest = s[digits..].strip_prefix(['.', ')'])?;
    // "3. Bölüm" is a heading, a lone "3." a number, and "1984. yılında" a sentence.
    let is_item = (1..=9).contains(&digits)
        && rest.starts_with([' ', '\t'])
        && (goes_on || &s[..digits] == "1")
        && words::heading(s).is_none();
    is_item.then(|| (ParaKind::Numbered, rest.trim_start()))
}

/// Stretches of a paragraph between the marks for emphasis.
enum Piece {
    Text(String),
    /// A run of `*`, `_` or `~`: how many are left, whether it can start or end emphasis.
    Mark {
        sign: char,
        left: usize,
        opens: bool,
        closes: bool,
    },
}

/// Reads emphasis, links and escapes into `para`. Returns the number of pictures.
fn inline(source: &str, para: &mut Para) -> usize {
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
            Piece::Mark { sign, left, .. } => para.push(&sign.to_string().repeat(*left), format),
        }
    }
}

/// Lengths of `label` and `](address)` if `s` starts with a link. An address has no spaces, except
/// before a title in quotation marks; anything else are words in brackets.
fn link(s: &str) -> Option<(usize, usize)> {
    let label = s.strip_prefix('[')?;
    let mut depth = 1;
    let close = label.char_indices().take(1000).find(|(_, c)| {
        depth += i32::from(*c == '[') - i32::from(*c == ']');
        depth == 0
    })?;
    let close = close.0;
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

    fn plain(m: &Manuscript) -> Vec<Vec<String>> {
        m.chapters.iter().map(|c| c.scenes.iter().map(|s| s.plain()).collect()).collect()
    }
    /// Text with `b(..)`, `i(..)` and `s(..)` around formatted stretches.
    fn marked(source: &str) -> String {
        let mut p = Para::default();
        inline(source, &mut p);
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
            inline(source, &mut p);
            assert_eq!(p.text.trim(), want, "{source}");
        }
    }

    #[test]
    fn a_number_that_starts_a_sentence_stays() {
        let m = read_markdown("1984. yılında geldi.\n\n3. gün gitti.\n\n1. Su\n2. Ekmek\n\n3. Tuz\n\nSon.");
        assert_eq!(plain(&m), [["1984. yılında geldi.\n3. gün gitti.\nSu\nEkmek\nTuz\nSon."]]);
    }

    #[test]
    fn hostile_markdown_is_quick() {
        for piece in ["*a ", "*a_ ", "[", "[a](", "**a*b", "x`", "![", "<b"] {
            let source = piece.repeat(50_000);
            assert!(!read_markdown(&source).chapters.is_empty());
        }
    }

    #[test]
    fn markdown_book() {
        let m = read_markdown(
            "---\ntitle: \"Tuz Yolu\"\nauthor: Defne\ntags: x\n---\n# Chapter 1: Sea\nOne *line*\nand more.\n\n---\n\n> Quote\n> goes on\n\n- a\n- b\n1. c\n\n### Inside\n![Map](m.png)\n\nSky\n===\nRoses,  \nviolets.\n",
        );
        assert_eq!((m.title.as_str(), m.author.as_str()), ("Tuz Yolu", "Defne"));
        assert_eq!(m.chapters.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["Sea", "Sky"]);
        assert_eq!(
            plain(&m),
            [vec!["One line and more.", "Quote goes on\na\nb\nc\nInside\nMap"], vec!["Roses,\nviolets."]]
        );
        let kinds: Vec<_> = m.chapters[0].scenes[1].paras().iter().map(|p| p.kind).collect();
        use ParaKind::*;
        assert_eq!(kinds, [Quote, Bullet, Bullet, Numbered, Heading(2), Body]);
        assert_eq!(
            m.notes,
            ["Details at the top were left out: tags: x", "1 picture was replaced by the description"]
        );
    }

    #[test]
    fn every_word_of_code_and_quotes_arrives() {
        let source = "a\n```text\n# no heading\n  two  words\n```\nb\n``` not code ```\n> one\n>\n> two\n\n~~~\nopen to the end";
        assert_eq!(
            plain(&read_markdown(source)),
            [["a\n# no heading\ntwo  words\nb\n``` not code ```\none\ntwo\nopen to the end"]]
        );
    }

    #[test]
    fn a_line_below_a_sentence_is_a_break() {
        assert_eq!(
            plain(&read_markdown("He left.\n---\nShe came.\n\n***\nEnd.")),
            [["He left.", "She came.", "End."]]
        );
        assert_eq!(read_markdown("# Salt\n\n## One\na\n\n## The Sea\nb").title, "Salt");
        assert!(read_markdown("").chapters.is_empty());
        assert_eq!(plain(&read_markdown("---\nHe left: gone.\n---\nx")), [["He left: gone.", "x"]]);
    }

    #[test]
    fn wrapped_text_is_joined() {
        let text = "Bölüm 1\n\nElif sabah erkenden kalktı ve denize baktı; dalgalar kıyıya usulca\nvuruyor, martılar uzakta bağırıyordu. Annesi hâlâ uyuyordu, evin içi\nsessizdi.\n\n   “Gidiyorum,” dedi kendi kendine, sonra kapıyı yavaşça açtı ve taş\nmerdivenlerden indi.\n   “Dur!”\n\n* * *\n\nRoses are red\nviolets are blue\n";
        assert_eq!(
            plain(&read_text(text.as_bytes())),
            [[
                "Elif sabah erkenden kalktı ve denize baktı; dalgalar kıyıya usulca vuruyor, martılar uzakta bağırıyordu. Annesi hâlâ uyuyordu, evin içi sessizdi.\n“Gidiyorum,” dedi kendi kendine, sonra kapıyı yavaşça açtı ve taş merdivenlerden indi.\n“Dur!”",
                "Roses are red\nviolets are blue"
            ]]
        );
    }

    #[test]
    fn plain_lines_stay_paragraphs() {
        let m = read_text("Chapter 1\r\nOne.\r\nTwo.\r\n\r\n\r\nThree.\u{c}Chapter 2\r\nFour.".as_bytes());
        assert_eq!(plain(&m), [vec!["One.\nTwo.", "Three."], vec!["Four."]]);
        assert!(read_text(b"").chapters.is_empty());
        // As a Mac writes some texts: every accent as a character of its own.
        let apart = read_text("Bo\u{308}lu\u{308}m 1\n\nKıs\u{327} geldi.".as_bytes());
        assert_eq!(plain(&apart), plain(&read_text("Bölüm 1\n\nKış geldi.".as_bytes())));
        assert!(!read_text(&[0, 1, 2, 0xFF, 0xD8, 200, 13, 10]).chapters.is_empty());
    }
}
