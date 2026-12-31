//! Find and replace in rich text.

mod search;

use crate::{Book, Format, Inner, Language, NodeId, Para, Part, Pos, Text, TextRef};
pub(crate) use search::Search;
use std::ops::Range;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    pub text: String,
    pub match_case: bool,
    pub whole_word: bool,
}

/// All matches in order, not overlapping. A match lies inside one paragraph and may have the signs
/// of footnotes in it. Footnotes and tables are texts of their own: see [`find_in_scene`].
pub fn find(text: &Text, query: &Query, lang: Language) -> Vec<Range<Pos>> {
    let search = Search::new(query, lang);
    text.paras().iter().enumerate().flat_map(|(i, p)| places(&search, i, &p.text)).collect()
}

fn places(search: &Search, para: usize, text: &str) -> impl Iterator<Item = Range<Pos>> {
    search.all(text).into_iter().map(move |m| Pos::new(para, m.start)..Pos::new(para, m.end))
}

/// All matches in a scene, its footnotes and its tables, in the order in which one reads them: a
/// footnote where its sign stands, the cells of a table after its caption.
pub fn find_in_scene(book: &Book, scene: NodeId, query: &Query) -> Vec<(TextRef, Range<Pos>)> {
    let Some(node) = book.get(scene) else { return vec![] };
    let search = Search::new(query, book.language);
    let mut out = vec![];
    for (para, p) in node.text.paras().iter().enumerate() {
        let mut own = places(&search, para, &p.text).peekable();
        for (part, text) in p.inners() {
            let inner = Inner { para, part };
            if let Part::Note(_) = part {
                let sign = node.text.sign_of(inner);
                while let Some(m) = own.next_if(|m| sign.is_none_or(|s| m.start < s)) {
                    out.push((TextRef::Scene(scene), m));
                }
            } else {
                out.extend(own.by_ref().map(|m| (TextRef::Scene(scene), m)));
            }
            let lines = text.paras().iter().enumerate();
            let found = lines.flat_map(|(i, p)| places(&search, i, &p.text));
            out.extend(found.map(|m| (TextRef::Inner(scene, inner), m)));
        }
        out.extend(own.map(|m| (TextRef::Scene(scene), m)));
    }
    out
}

/// Words that a list is searched for while one types them, without regard to case. They know which
/// letters are the same better than comparing in lower case. Make them once for the whole list.
pub struct Words(Option<Search>);

impl Words {
    pub fn new(words: &str, lang: Language) -> Self {
        let text = words.trim().to_owned();
        Self((!text.is_empty()).then(|| Search::new(&Query { text, ..Query::default() }, lang)))
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_none()
    }
    /// No words are in every text.
    pub fn are_in(&self, text: &str) -> bool {
        self.0.as_ref().is_none_or(|search| search.is_in(text))
    }
}

/// Whether one text contains some words; for a list see [`Words`].
pub fn contains(text: &str, words: &str, lang: Language) -> bool {
    Words::new(words, lang).are_in(text)
}

/// Replaces every match in the given scenes, their footnotes and tables, and returns how many
/// there were. The new text takes the format of the first replaced character, and its comment if all
/// of them have it. It stays inside the paragraph: line breaks in it become spaces.
pub fn replace_all(book: &mut Book, scenes: &[NodeId], query: &Query, with: &str) -> usize {
    let search = Search::new(query, book.language);
    let with = in_line(with);
    let mut count = 0;
    for id in scenes {
        let Some(node) = book.get(*id) else { continue };
        if let Some(text) = text_with(&node.text, &search, &with, &mut count) {
            book.node_mut(*id).text = text;
        }
    }
    count
}

/// The text with every match replaced; `None` if it stays as it is.
fn text_with(text: &Text, search: &Search, with: &str, count: &mut usize) -> Option<Text> {
    let mut out = None;
    for (i, p) in text.paras().iter().enumerate() {
        if let Some(p) = para_with(p, search, with, count) {
            *out.get_or_insert_with(|| text.clone()).para_mut(i) = p;
        }
    }
    out
}
fn para_with(p: &Para, search: &Search, with: &str, count: &mut usize) -> Option<Para> {
    let matches = search.all(&p.text);
    *count += matches.len();
    let mut out = matches.iter().any(|m| p.text[m.clone()] != *with).then(|| replaced(p, &matches, with));
    for (part, text) in p.inners() {
        if let Some(new) = text_with(text, search, with, count)
            && let Some(old) = out.get_or_insert_with(|| p.clone()).inner_mut(part)
        {
            *old = new;
        }
    }
    out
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
            let mut format = mark.map_or(Format::default(), |k| k.format);
            // Otherwise words beside an editor's change would become part of it and go with it.
            let segments = p.segments().into_iter().filter(|(r, _)| r.start < m.end && m.start < r.end);
            if !segments.map(|s| s.1.comment).all(|c| c == format.comment) {
                format.comment = None;
            }
            out.push(with, format);
            p.notes_in(m.clone()).iter().for_each(|n| out.push_note(n.clone(), format));
        }
        at = m.end;
    }
    out.push_from(p, at..p.text.len());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::{AssetId, CommentId, NodeKind, ParaKind, Style, Table, lang::lower_char};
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
    fn footnotes_do_not_get_in_the_way_and_stay() {
        let mut p = Para::plain("the salt");
        p.push_note(Arc::new("Sea salt.".into()), Format::default());
        p.push(" road", Format::default());
        let mut t: Text = vec![p].into();
        let query = Query { text: "salt road".into(), ..Query::default() };
        let found = find(&t, &query, Language::EnglishUs);
        assert_eq!(found.len(), 1);
        replace_one(&mut t, &found[0], "old way");
        t.check();
        assert_eq!(t.readable(), ["the old way [Sea salt.]"]);
    }

    /// "Salt¹ and² salt", a table with two cells, and a last line. Every part has salt in it.
    fn with_inner() -> Text {
        let mut p = Para::plain("Salt");
        p.push_note(Arc::new("Sea salt.\nRock salt.".into()), Format::default());
        p.push(" and", Format::default());
        p.push_note(Arc::new("Not salted".into()), Format::default());
        p.push(" salt", Format::default());
        let mut table = Table::new(2, 1);
        (table.rows[0][0], table.rows[1][0]) = ("No".into(), "SALT".into());
        vec![p, Para::table(table, "Salt trade"), Para::plain("salt")].into()
    }

    #[test]
    fn a_scene_is_searched_as_one_reads_it() {
        let (b, id) = book_with(with_inner(), EnglishUs);
        let found = find_in_scene(&b, id, &query("salt"));
        let inner = |para, part| TextRef::Inner(id, Inner { para, part });
        let scene = TextRef::Scene(id);
        let places: Vec<_> = found.iter().map(|(at, m)| (*at, m.start.para)).collect();
        let (first, second) = (inner(0, Part::Note(0)), inner(0, Part::Note(1)));
        let cell = inner(1, Part::Cell(1, 0));
        let expect =
            [(scene, 0), (first, 0), (first, 1), (second, 0), (scene, 0), (scene, 1), (cell, 0), (scene, 2)];
        assert_eq!(places, expect);
        for (at, m) in found {
            assert_eq!(b.text(at).unwrap().slice(m).plain().to_lowercase(), "salt");
        }
        // A match that goes over the sign of a footnote comes before the footnote.
        let over: Vec<_> = find_in_scene(&b, id, &query("t and")).into_iter().map(|f| f.0).collect();
        assert_eq!(over, [scene]);
        assert!(find_in_scene(&b, NodeId(99), &query("salt")).is_empty());
    }

    #[test]
    fn footnotes_and_tables_are_replaced_too() {
        let (mut b, id) = book_with(with_inner(), EnglishUs);
        assert_eq!(replace_all(&mut b, &[id], &query("salt"), "sand"), 8);
        b.check();
        let expect =
            ["sand [Sea sand. Rock sand.] and [Not sanded] sand", "sand trade", "No", "sand", "sand"];
        assert_eq!(b.node(id).text.readable(), expect);
        // What is only in a cell changes nothing else.
        let before = b.node(id).text.clone();
        assert_eq!(replace_all(&mut b, &[id], &query("no"), "Yes"), 2);
        let after = &b.node(id).text;
        assert_eq!(after.readable()[2], "Yes");
        assert!(Arc::ptr_eq(&before.paras()[2], &after.paras()[2]));
    }

    #[test]
    fn words_in_lists() {
        assert!(contains("Der Straßenbau", " strasse ", Language::German));
        assert!(contains("anything", "  ", EnglishUs) && !contains("Isparta", "ıs", EnglishUs));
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
    fn words_beside_a_comment_do_not_become_part_of_it() {
        // “yeni ” came from an editor, “ev” is hers.
        let start = || {
            let mut t = Text::from("yeni ev, yeni at");
            t.format(Pos::new(0, 0)..Pos::new(0, 5), |f| {
                (f.comment, f.style) = (Some(CommentId(9)), Style::BOLD);
            });
            t
        };
        let marks =
            |t: &Text| t.para(0).marks.iter().map(|m| (m.start..m.end, m.format.comment)).collect::<Vec<_>>();
        let (mut b, id) = book_with(start(), Turkish);
        replace_all(&mut b, &[id], &query("yeni ev"), "eski oda");
        assert_eq!(b.node(id).text.plain(), "eski oda, yeni at");
        assert_eq!(marks(&b.node(id).text), [(0..8, None)], "the style stays");
        let mut one = start();
        replace_one(&mut one, &(Pos::new(0, 2)..Pos::new(0, 7)), "x");
        assert_eq!(marks(&one), [(0..2, Some(CommentId(9))), (2..3, None)]);
        // Inside of a comment the new words belong to it, whatever their style is.
        let mut all = start();
        all.format(Pos::new(0, 2)..Pos::new(0, 4), |f| f.style = Style::ITALIC);
        replace_one(&mut all, &(Pos::new(0, 0)..Pos::new(0, 4)), "eski");
        assert_eq!(marks(&all), [(0..5, Some(CommentId(9)))]);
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

    #[test]
    fn lists_are_searched_without_regard_to_spelling() {
        for (words, text, language) in [
            ("strasse", "Lange Straße", Language::German),
            (" IŞIK ", "Eski ışık", Turkish),
            ("ışık", "ESKİ IŞIK", Turkish),
            ("", "anything", EnglishUs),
        ] {
            assert!(Words::new(words, language).are_in(text), "{words} in {text}");
        }
        assert!(!Words::new("strasse", Language::German).are_in("Platz"));
        assert!(Words::new("  ", Turkish).is_empty());
    }

    #[test]
    #[ignore = "timing: tools/test.py --speed"]
    fn speed_of_searching_a_list() {
        let names: Vec<String> = (0..3000).map(|n| format!("{n}. Şule kıyıda bekliyor")).collect();
        let start = Instant::now();
        let words = Words::new("bekliyor", Turkish);
        assert_eq!(names.iter().filter(|n| words.are_in(n)).count(), 3000);
        let took = start.elapsed();
        println!("{} names in {took:?}", names.len());
        assert!(took.as_millis() < 4);
    }
}
