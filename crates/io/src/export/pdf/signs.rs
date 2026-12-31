//! Signs that no font of the book has, so that the author learns of them before the printer does.

use super::fonts::{Face, Family, Fonts};
use crate::FontFile;
use loom_core::{Book, NOTE, NodeId, NodeKind, Para, ParaKind, Style, Text, TextRef};
use std::collections::BTreeSet;

/// Where in the book a sign stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Spot {
    /// The title page: title, subtitle, series, author or publisher.
    TitlePage,
    /// The title of a part or chapter.
    Heading(NodeId),
    Text(TextRef),
}

/// A sign, such as an emoji or a letter of another script, that is printed as an empty box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unprintable {
    pub sign: String,
    pub spot: Spot,
    /// The last readable word before it in its paragraph. The screen may not have the sign either,
    /// so this is how the author finds it.
    pub after: String,
}

/// Every sign of an exported book that the fonts of the PDF do not have, once for every place,
/// in reading order. What is left out of the export is left out here. `fonts` are the same as for
/// [`pdf`](super::pdf).
pub fn unprintable(book: &Book, volume: NodeId, fonts: &[FontFile]) -> Vec<Unprintable> {
    let mut search = Search { book, files: fonts, fonts: None, found: vec![], seen: BTreeSet::new() };
    let info = &book.volume(volume).info;
    for line in [&info.title, &info.subtitle, &info.series, &info.author, &info.publisher] {
        search.line(line, Spot::TitlePage);
    }
    for page in [TextRef::Copyright, TextRef::Dedication, TextRef::Epigraph] {
        search.text(page(volume));
    }
    let mut skip_below: Option<usize> = None;
    for (depth, id) in book.walk_in(volume) {
        if skip_below.is_some_and(|d| depth > d) {
            continue;
        }
        let node = book.node(id);
        skip_below = node.exclude.then_some(depth);
        match node.kind {
            _ if node.exclude => {}
            NodeKind::Scene => search.text(TextRef::Scene(id)),
            _ => search.line(&node.title, Spot::Heading(id)),
        }
    }
    for page in [TextRef::Acknowledgements, TextRef::AboutAuthor] {
        search.text(page(volume));
    }
    search.found
}

struct Search<'a> {
    book: &'a Book,
    files: &'a [FontFile],
    /// Most books need no look into the fonts at all.
    fonts: Option<Fonts>,
    found: Vec<Unprintable>,
    seen: BTreeSet<(Spot, String)>,
}

impl Search<'_> {
    fn text(&mut self, at: TextRef) {
        if let Some(text) = self.book.text(at) {
            self.paras(text, Spot::Text(at));
        }
    }
    fn paras(&mut self, text: &Text, spot: Spot) {
        for p in text.paras() {
            if p.kind != ParaKind::SceneBreak && !p.text.chars().all(is_common) {
                self.para(p, spot);
            }
            p.notes.iter().for_each(|note| self.paras(note, spot));
            p.table.iter().flat_map(|t| t.rows.iter().flatten()).for_each(|cell| self.paras(cell, spot));
        }
    }
    fn line(&mut self, line: &str, spot: Spot) {
        if !line.chars().all(is_common) {
            self.para(&Para::plain(line), spot);
        }
    }

    fn para(&mut self, p: &Para, spot: Spot) {
        if self.fonts.is_none() {
            self.fonts = Fonts::new(self.book.language, self.files);
        }
        let Some(fonts) = &self.fonts else { return };
        for (range, format) in p.segments() {
            let (bold, italic) = (format.style.has(Style::BOLD), format.style.has(Style::ITALIC));
            let face = Face { bold, italic, ..Face::new(Family::Garamond) };
            // Soft hyphens are taken out before a word is set.
            let words = p.text[range].split(|c: char| c.is_whitespace() || matches!(c, '\u{ad}' | NOTE));
            for word in words.filter(|w| !w.chars().all(is_common)) {
                for sign in fonts.missing(face, word) {
                    if self.seen.insert((spot, sign.clone())) {
                        let before = p.text.split(&sign).next().unwrap_or_default();
                        let readable =
                            |w: &&str| w.contains(char::is_alphanumeric) && w.chars().all(is_common);
                        let after = before.split_whitespace().rev().find(readable).unwrap_or_default();
                        let after = after.trim_matches(|c: char| !c.is_alphanumeric()).into();
                        self.found.push(Unprintable { sign, spot, after });
                    }
                }
            }
        }
    }
}

/// Letters and signs of Western languages and Turkish, which all fonts of the book have.
fn is_common(c: char) -> bool {
    matches!(c, ' '..='~' | '\u{a0}'..='\u{17e}' | '–' | '—' | '‘' | '’' | '‚' | '“' | '”' | '„' | '…' | '•' | '\t')
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{Format, Language, Pos, Table};

    fn found(b: &Book) -> Vec<(String, Spot)> {
        unprintable(b, b.first(), &[]).into_iter().map(|u| (u.sign, u.spot)).collect()
    }

    #[test]
    fn common_signs_are_in_every_font() {
        let fonts = Fonts::new(Language::Turkish, &[]).unwrap();
        let all: Vec<char> =
            ('\0'..='\u{ffff}').filter(|c| is_common(*c) && !c.is_whitespace() && *c != '\u{ad}').collect();
        assert!(all.len() > 300);
        for family in [Family::Garamond, Family::Literata] {
            for (bold, italic) in [(false, false), (false, true), (true, false), (true, true)] {
                let face = Face { bold, italic, ..Face::new(family) };
                let missing: String =
                    all.iter().filter(|c| !fonts.word(face, &c.to_string()).boxes().is_empty()).collect();
                assert_eq!(missing, "", "{face:?}");
            }
        }
    }

    #[test]
    fn signs_are_found_where_they_are_printed() {
        let mut b = Book::new("Gece 🌙", "Şule Çağlayan", Language::Turkish);
        let v = b.first();
        let (chapter, scene) = (b.children(v)[0], b.scenes()[0]);
        b.node_mut(chapter).title = "漢 Âşık".into();
        b.node_mut(scene).title = "never printed 🙂".into();
        b.node_mut(scene).notes = "🙂".into();
        b.node_mut(scene).text =
            "“Iğdır’da — îmâ”… 🙂 👩‍👩‍👧’yle 🙂\nСнег ve φῶς, ⁂ ₺ non\u{2011}stop so\u{ad}ft\u{a0}o\u{308}"
                .into();
        let hidden = b.add_node(chapter, 1, NodeKind::Scene, "").unwrap();
        b.node_mut(hidden).text = "漢".into();
        b.node_mut(hidden).exclude = true;
        b.volume_mut(v).matter.epigraph = "書 कथा ॐ".into();
        let scene = Spot::Text(TextRef::Scene(scene));
        assert_eq!(
            found(&b),
            [
                ("🌙".into(), Spot::TitlePage),
                ("書".into(), Spot::Text(TextRef::Epigraph(v))),
                ("漢".into(), Spot::Heading(chapter)),
                ("🙂".into(), scene),
                ("👩‍👩‍👧".into(), scene),
            ]
        );
    }

    #[test]
    fn a_sign_is_told_by_the_word_before_it() {
        let mut b = Book::new("", "", Language::Turkish);
        let scene = b.scenes()[0];
        b.node_mut(scene).text = "Önce\n漢 “Şimdi…” 🙂 書".into();
        let after: Vec<_> = unprintable(&b, b.first(), &[]).into_iter().map(|u| u.after).collect();
        assert_eq!(after, ["", "Şimdi", "Şimdi"]);
    }

    #[test]
    fn footnotes_and_tables_are_searched_too() {
        let mut b = Book::new("", "", Language::EnglishUs);
        let scene = b.scenes()[0];
        let mut para = Para::plain("Word");
        para.push_note(Text::from("In a note 漢").into(), Format::default());
        let mut table = Table::new(1, 2);
        table.rows[0][1] = "In a cell 書".into();
        b.node_mut(scene).text = vec![para, Para::table(table, "")].into();
        let after: Vec<_> = unprintable(&b, b.first(), &[]).into_iter().map(|u| (u.sign, u.after)).collect();
        assert_eq!(after, [("漢".into(), "note".into()), ("書".into(), "cell".into())]);
    }

    #[test]
    fn an_italic_sign_is_looked_up_in_the_italic_fonts() {
        let mut b = Book::new("", "", Language::EnglishUk);
        let scene = b.scenes()[0];
        let text = &mut b.node_mut(scene).text;
        *text = "one 漢 two".into();
        text.format(Pos::new(0, 2)..Pos::new(0, 9), |f: &mut Format| f.style = Style::ITALIC);
        assert_eq!(found(&b), [("漢".into(), Spot::Text(TextRef::Scene(scene)))]);
        assert!(found(&Book::new("Plain", "Name", Language::EnglishUs)).is_empty());
    }
}
