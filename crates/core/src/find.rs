//! Find and replace in rich text.

use crate::lang::lower_char;
use crate::{Book, Format, Language, NOTE, NodeId, Para, Pos, Text};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    pub text: String,
    pub match_case: bool,
    pub whole_word: bool,
}

/// All matches in order, not overlapping. A match lies inside one paragraph and may have the signs
/// of footnotes in it.
pub fn find(text: &Text, query: &Query, lang: Language) -> Vec<Range<Pos>> {
    let search = Search::new(query, lang);
    let in_para =
        |(i, p): (usize, _)| search.all(p).into_iter().map(move |m| Pos::new(i, m.start)..Pos::new(i, m.end));
    text.paras().iter().map(|p| p.text.as_str()).enumerate().flat_map(in_para).collect()
}

/// Whether a text contains some words, without regard to case.
pub(crate) fn contains(text: &str, words: &str, lang: Language) -> bool {
    let query = Query { text: words.into(), ..Query::default() };
    Search::new(&query, lang).next(text, 0).is_some()
}

/// Replaces every match in the given scenes and returns how many there were.
/// The new text takes the format of the first replaced character. It stays inside the
/// paragraph: line breaks in it become spaces.
pub fn replace_all(book: &mut Book, scenes: &[NodeId], query: &Query, with: &str) -> usize {
    let search = Search::new(query, book.language);
    let with = in_line(with);
    let mut count = 0;
    for id in scenes {
        let Some(node) = book.get(*id) else { continue };
        let mut changed = vec![];
        for (i, p) in node.text.paras().iter().enumerate() {
            let matches = search.all(&p.text);
            count += matches.len();
            if matches.iter().any(|m| p.text[m.clone()] != with) {
                changed.push((i, replaced(p, &matches, &with)));
            }
        }
        if !changed.is_empty() {
            let text = &mut book.node_mut(*id).text;
            for (i, p) in changed {
                *text.para_mut(i) = p;
            }
        }
    }
    count
}

/// Replaces one match like [`replace_all`] and returns the position after the new text.
pub fn replace_one(text: &mut Text, found: &Range<Pos>, with: &str) -> Pos {
    let (para, with) = (found.start.para, in_line(with));
    let bytes = found.start.byte..found.end.byte;
    let new = replaced(text.para(para), std::slice::from_ref(&bytes), &with);
    *text.para_mut(para) = new;
    Pos::new(para, found.start.byte + with.len())
}

fn in_line(with: &str) -> String {
    with.replace("\r\n", " ").replace(['\n', '\r'], " ")
}

fn replaced(p: &Para, matches: &[Range<usize>], with: &str) -> Para {
    let mut out = p.like();
    let mut at = 0;
    for m in matches {
        out.push_from(p, at..m.start);
        if p.text[m.clone()] == *with {
            // Nothing to replace, so every letter keeps its own style.
            out.push_from(p, m.clone());
        } else {
            let mark = p.marks.iter().find(|k| k.start <= m.start && m.start < k.end);
            let format = mark.map_or(Format::default(), |k| k.format);
            out.push(with, format);
            p.notes_in(m.clone()).iter().for_each(|n| out.push_note(n.clone(), format));
        }
        at = m.end;
    }
    out.push_from(p, at..p.text.len());
    out
}

struct Search {
    /// The wanted text as [`Search::same`] writes it.
    chars: Vec<char>,
    match_case: bool,
    whole_word: bool,
    lang: Language,
}

impl Search {
    fn new(query: &Query, lang: Language) -> Self {
        let mut s = Self { chars: vec![], match_case: query.match_case, whole_word: query.whole_word, lang };
        s.chars = query.text.chars().map(|c| s.same(c)).collect();
        s
    }

    /// One form for all characters that count as equal.
    fn same(&self, c: char) -> char {
        match c {
            '‘' | '’' | '‚' | '‛' | 'ʼ' => '\'',
            '“' | '”' | '„' | '‟' | '«' | '»' => '"',
            _ if self.match_case => c,
            _ => lower_char(self.lang, c),
        }
    }

    fn next(&self, text: &str, from: usize) -> Option<Range<usize>> {
        let first = *self.chars.first()?;
        text[from..].char_indices().find_map(|(i, c)| {
            if self.same(c) != first {
                return None;
            }
            let start = from + i;
            let mut end = start;
            let mut rest = text[start..].char_indices().filter(|(_, c)| *c != NOTE);
            for want in &self.chars {
                let (at, c) = rest.next().filter(|(_, c)| self.same(*c) == *want)?;
                end = start + at + c.len_utf8();
            }
            Some(start..end)
        })
    }

    fn all(&self, text: &str) -> Vec<Range<usize>> {
        let mut out = vec![];
        let mut limits = None;
        let mut from = 0;
        while let Some(m) = self.next(text, from) {
            if self.whole_word {
                let limits = limits.get_or_insert_with(|| word_limits(text));
                if !self.is_word(text, &m, limits) {
                    from = m.start + text[m.start..].chars().next().map_or(1, char::len_utf8);
                    continue;
                }
            }
            from = m.end;
            out.push(m);
        }
        out
    }

    fn is_word(&self, text: &str, m: &Range<usize>, limits: &[usize]) -> bool {
        // Turkish puts endings on names after an apostrophe: İstanbul'da.
        let ending = || {
            self.lang == Language::Turkish
                && text[m.end..].chars().next().is_some_and(|c| self.same(c) == '\'')
        };
        let limit = |at| limits.binary_search(&at).is_ok();
        limit(m.start) && (limit(m.end) || ending())
    }
}

fn word_limits(text: &str) -> Vec<usize> {
    text.split_word_bound_indices().map(|(i, _)| i).chain([text.len()]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footnotes_do_not_get_in_the_way_and_stay() {
        let mut p = Para::plain("the salt");
        p.push_note(std::sync::Arc::new("Sea salt.".into()), Format::default());
        p.push(" road", Format::default());
        let mut t: Text = vec![p].into();
        let query = Query { text: "salt road".into(), ..Query::default() };
        let found = find(&t, &query, Language::EnglishUs);
        assert_eq!(found.len(), 1);
        replace_one(&mut t, &found[0], "old way");
        t.check();
        assert_eq!(t.readable(), ["the old way [Sea salt.]"]);
    }
    use crate::{AssetId, NodeKind, ParaKind, Style};
    use Language::{EnglishUs, Turkish};
    use proptest::prelude::*;
    use std::{sync::Arc, time::Instant};

    fn query(text: &str) -> Query {
        Query { text: text.into(), ..Query::default() }
    }
    fn word(text: &str) -> Query {
        Query { whole_word: true, ..query(text) }
    }
    fn found(text: &str, q: &Query, lang: Language) -> Vec<String> {
        let t = Text::from(text);
        find(&t, q, lang).into_iter().map(|r| t.slice(r).plain()).collect()
    }
    fn book_with(text: Text, lang: Language) -> (Book, NodeId) {
        let mut b = Book::new("", "", lang);
        let id = b.scenes()[0];
        b.node_mut(id).text = text;
        (b, id)
    }

    #[test]
    fn case_follows_the_language() {
        assert_eq!(found("ısparta Isparta isparta", &query("ISPARTA"), Turkish), ["ısparta", "Isparta"]);
        assert_eq!(found("izmir İZMİR IZMIR", &query("İzmir"), Turkish), ["izmir", "İZMİR"]);
        assert_eq!(found("Isle isle ısle", &query("ISLE"), EnglishUs), ["Isle", "isle"]);
        assert_eq!(found("İzmir", &query("izmir"), EnglishUs), ["İzmir"]);
        let exact = Query { match_case: true, ..query("Can") };
        assert_eq!(found("can Can CAN", &exact, Turkish), ["Can"]);
    }

    #[test]
    fn positions_hold_when_lower_case_is_shorter() {
        let t = Text::from("İİİ kış\n\nİyi KIŞ 👩‍🚀 kış");
        let at = |para, s: &str, len| Pos::new(para, s.len())..Pos::new(para, s.len() + len);
        let expect = [at(0, "İİİ ", 5), at(2, "İyi ", 4), at(2, "İyi KIŞ 👩‍🚀 ", 5)];
        assert_eq!(find(&t, &query("kış"), Turkish), expect);
    }

    #[test]
    fn quotes_are_equal() {
        assert_eq!(found("“Dur!” dedi. \"Dur!\"", &query("\"dur!\""), Turkish), ["“Dur!”", "\"Dur!\""]);
        assert_eq!(found("Ali’nin Ali'nin", &query("ali‘nin"), Turkish), ["Ali’nin", "Ali'nin"]);
    }

    #[test]
    fn whole_words() {
        assert_eq!(found("kar karlı akar Kar.", &word("kar"), Turkish), ["kar", "Kar"]);
        assert_eq!(found("İstanbul'da İstanbul’un İstanbullu", &word("istanbul"), Turkish).len(), 2);
        assert_eq!(found("İstanbul'da o da var", &word("da"), Turkish), ["da"]);
        assert_eq!(found("don't don", &word("don"), EnglishUs), ["don"]);
        assert_eq!(found("anan ana", &word("ana"), Turkish), ["ana"]);
    }

    #[test]
    fn nothing_to_find() {
        assert!(found("abc", &query(""), Turkish).is_empty());
        assert!(found("abc", &word(""), Turkish).is_empty());
        assert!(found("", &query("a"), Turkish).is_empty());
        assert!(found("a\nb", &query("a\nb"), Turkish).is_empty());
        assert_eq!(found("aaaaa", &query("aa"), Turkish).len(), 2);
    }

    #[test]
    fn replacing_takes_the_format_of_the_first_character() {
        let mut t = Text::from("Ali geldi. ALİ gitti.");
        t.format(Pos::new(0, 1)..Pos::new(0, 5), |f| f.style = Style::ITALIC);
        t.format(Pos::new(0, 11)..Pos::new(0, 12), |f| f.style = Style::BOLD);
        let (mut b, id) = book_with(t, Turkish);
        assert_eq!(replace_all(&mut b, &[id], &query("ali"), "Can\n"), 2);
        let p = b.node(id).text.para(0);
        assert_eq!(p.text, "Can  geldi. Can  gitti.");
        let styles: Vec<_> = p.marks.iter().map(|m| (m.start..m.end, m.format.style)).collect();
        assert_eq!(styles, [(4..6, Style::ITALIC), (12..16, Style::BOLD)]);
        b.check();
    }

    #[test]
    fn captions_stay_with_their_image() {
        let kind = ParaKind::Image(AssetId(7));
        let (mut b, id) = book_with(vec![Para::of(kind, "Old house")].into(), EnglishUs);
        assert_eq!(replace_all(&mut b, &[id], &query("old"), "New"), 1);
        assert_eq!(b.node(id).text, vec![Para::of(kind, "New house")].into());
    }

    #[test]
    fn only_changed_scenes_are_touched() {
        let (mut b, first) = book_with(Text::from("Deniz\nkum"), Turkish);
        let second = b.add_node(b.first(), 1, NodeKind::Scene, "").unwrap();
        b.node_mut(second).text = "Güneş".into();
        let before = b.clone();
        let same = |b: &Book, id| Arc::ptr_eq(b.get(id).unwrap(), before.get(id).unwrap());

        assert_eq!(replace_all(&mut b, &[first, second, NodeId(99)], &query("Deniz"), "Deniz"), 1);
        assert!(same(&b, first) && same(&b, second));
        assert_eq!(replace_all(&mut b, &[first, second], &query("deniz"), "Göl"), 1);
        assert!(!same(&b, first) && same(&b, second));
        assert!(Arc::ptr_eq(&b.node(first).text.paras()[1], &before.node(first).text.paras()[1]));
    }

    fn formatted(p: &Para) -> Vec<(char, Format)> {
        p.segments().into_iter().flat_map(|(r, f)| p.text[r].chars().map(move |c| (c, f))).collect()
    }

    proptest! {
        #[test]
        fn find_and_replace_agree_with_a_plain_search(
            paras in prop::collection::vec(("[aıiIİşŞ' ]{0,14}", 0usize..14, 0usize..14, 0u8..4), 1..4),
            wanted in "[aıiIİş']{0,3}", with in "[iİ👩]{0,3}", match_case: bool, turkish: bool,
        ) {
            let lang = if turkish { Turkish } else { EnglishUs };
            let mut t: Text = paras.iter().map(|p| Para::plain(p.0.clone())).collect::<Vec<_>>().into();
            for (i, (_, a, b, style)) in paras.iter().enumerate() {
                t.format(Pos::new(i, *a)..Pos::new(i, *b), |f| f.style = Style(*style));
            }
            let low = |c: char| if match_case { c } else { lower_char(lang, c) };
            let want: Vec<char> = wanted.chars().map(low).collect();

            let mut expect = vec![];
            let mut count = 0;
            for p in t.paras() {
                let (old, mut new, mut i) = (formatted(p), vec![], 0);
                while i < old.len() {
                    let here = old[i..].iter().map(|c| low(c.0)).take(want.len());
                    if !want.is_empty() && here.eq(want.iter().copied()) {
                        let found = &old[i..i + want.len()];
                        if found.iter().map(|c| c.0).eq(with.chars()) {
                            new.extend(found);
                        } else {
                            new.extend(with.chars().map(|c| (c, old[i].1)));
                        }
                        (i, count) = (i + want.len(), count + 1);
                    } else {
                        new.push(old[i]);
                        i += 1;
                    }
                }
                expect.push(new);
            }

            let q = Query { match_case, ..query(&wanted) };
            prop_assert_eq!(find(&t, &q, lang).len(), count);
            let (mut b, id) = book_with(t, lang);
            prop_assert_eq!(replace_all(&mut b, &[id], &q, &with), count);
            b.check();
            let got: Vec<_> = b.node(id).text.paras().iter().map(|p| formatted(p)).collect();
            prop_assert_eq!(got, expect);
        }
    }

    #[test]
    fn what_is_the_same_already_keeps_its_style() {
        let mut t: Text = "salt and Salt".into();
        t.format(Pos::new(0, 2)..Pos::new(0, 4), |f| f.style = Style(1));
        let (mut b, id) = book_with(t.clone(), EnglishUs);
        assert_eq!(replace_all(&mut b, &[id], &query("salt"), "salt"), 2);
        let new = &b.node(id).text;
        assert_eq!(new.paras()[0].text, "salt and salt");
        assert_eq!(formatted(&new.paras()[0])[..4], formatted(&t.paras()[0])[..4]);
    }

    #[test]
    #[ignore = "timing: tools/test.py --speed"]
    fn speed_of_searching() {
        let line = "Işık, İstanbul'un üstünde ağır ağır sönerken Şule kıyıda bekliyordu. ".repeat(10);
        let t: Text = vec![Para::plain(line); 1700].into();
        assert!(t.word_count() >= 150_000);
        for q in [query("ışık"), query("yok böyle"), word("istanbul"), word("a")] {
            let start = Instant::now();
            let n = find(&t, &q, Turkish).len();
            let took = start.elapsed();
            println!("{:?} whole_word={}: {n} matches in {took:?}", q.text, q.whole_word);
            assert!(took.as_millis() < 50);
        }
    }
}
