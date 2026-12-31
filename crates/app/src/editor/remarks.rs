//! Comments of the book, above all those and the changes that an editor made in Word: where they
//! are, and keeping a change or taking it back.

use super::edit;
use loom_core::{Book, Comment, CommentId, Edit, Format, NOTE, NodeId, Part, Pos, Text, TextRef};
use std::{collections::HashMap, ops::Range};

/// A comment and the words it belongs to.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub id: CommentId,
    pub at: TextRef,
    pub range: Range<Pos>,
}

/// The comments of a text in reading order, those in its footnotes and tables where they stand.
pub fn in_text(book: &Book, at: TextRef) -> Vec<Found> {
    let Some(text) = book.text(at) else { return vec![] };
    let mut found: Vec<(Pos, Found)> = vec![];
    collect(book, at, text, None, &mut found);
    if let TextRef::Scene(id) = at {
        for (inner, words) in text.inners() {
            // The words in front of the sign come first.
            let place = text.sign_of(inner).unwrap_or(Pos::new(inner.para, usize::MAX));
            collect(book, TextRef::Inner(id, inner), words, Some(place), &mut found);
        }
    }
    found.sort_by_key(|f| f.0);
    found.into_iter().map(|f| f.1).collect()
}
fn collect(book: &Book, at: TextRef, text: &Text, place: Option<Pos>, out: &mut Vec<(Pos, Found)>) {
    let mut known: HashMap<CommentId, usize> = HashMap::new();
    for (i, p) in text.paras().iter().enumerate() {
        for m in &p.marks {
            let Some(id) = m.format.comment.filter(|c| book.comments.contains_key(c)) else { continue };
            let (start, end) = (Pos::new(i, m.start), Pos::new(i, m.end));
            if let Some(f) = known.get(&id) {
                out[*f].1.range.end = end;
            } else {
                known.insert(id, out.len());
                out.push((place.unwrap_or(start), Found { id, at, range: start..end }));
            }
        }
    }
}

/// What an editor left in the whole book and is still open.
pub fn from_editors(book: &Book) -> Vec<Found> {
    if !book.comments.values().any(is_open) {
        return vec![];
    }
    let all = book.scenes().into_iter().flat_map(|id| in_text(book, TextRef::Scene(id)));
    all.filter(|f| book.comments.get(&f.id).is_some_and(is_open)).collect()
}
fn is_open(c: &Comment) -> bool {
    c.from.is_some() && !c.resolved
}
pub fn is_change(book: &Book, id: CommentId) -> bool {
    book.comments.get(&id).and_then(|c| c.from.as_ref()).is_some_and(|r| r.change.is_some())
}

/// The scene a text belongs to.
pub fn scene_of(at: TextRef) -> Option<NodeId> {
    match at {
        TextRef::Scene(id) | TextRef::Inner(id, _) => Some(id),
        _ => None,
    }
}
/// Puts places of a scene, its footnotes and its tables into the order in which one reads them.
pub fn order(scene: &Text, at: TextRef, pos: Pos) -> (Pos, Option<Part>, Pos) {
    match at {
        TextRef::Inner(_, inner) => {
            let sign = scene.sign_of(inner);
            (sign.unwrap_or(Pos::new(inner.para, usize::MAX)), Some(inner.part), pos)
        }
        _ => (pos, None, Pos::default()),
    }
}
/// The next or previous one of `all` seen from the cursor; after the last comes the first.
pub fn beside<'a>(
    book: &Book,
    all: &'a [Found],
    from: Option<(TextRef, Range<Pos>)>,
    forward: bool,
) -> Option<&'a Found> {
    let scenes: HashMap<NodeId, usize> =
        book.scenes().into_iter().enumerate().map(|(i, id)| (id, i)).collect();
    let rank = |at: TextRef, pos: Pos| {
        let scene = scene_of(at)?;
        Some((scenes.get(&scene)?, order(book.text(TextRef::Scene(scene))?, at, pos)))
    };
    let start = if forward { all.first() } else { all.last() };
    let Some((at, range)) = from.filter(|f| scene_of(f.0).is_some()) else { return start };
    // Where the cursor is counts as visited.
    let own = all.iter().find(|f| f.at == at && f.range.start <= range.start && range.end <= f.range.end);
    let here = rank(at, own.map_or(range.start, |f| f.range.start));
    let found = if forward {
        all.iter().find(|f| rank(f.at, f.range.start) > here)
    } else {
        all.iter().rev().find(|f| rank(f.at, f.range.start) < here)
    };
    found.or(start)
}

/// Takes the mark of a comment off its words.
fn unmark(book: &mut Book, f: &Found) {
    if let Some(text) = book.text_mut(f.at) {
        text.format(f.range.clone(), |m| m.comment = m.comment.filter(|c| *c != f.id));
    }
}
pub fn remove(book: &mut Book, f: &Found) {
    unmark(book, f);
    book.comments.remove(&f.id);
}

/// The change stays. So does what the editor wrote about it.
pub fn keep(book: &mut Book, f: &Found) {
    match book.comments.get_mut(&f.id) {
        Some(c) if !c.text.trim().is_empty() => c.from.iter_mut().for_each(|r| r.change = None),
        _ => remove(book, f),
    }
}
/// Keeps the changes among these and returns how many there were.
pub fn keep_all(book: &mut Book, found: &[Found]) -> usize {
    let changes: Vec<_> = found.iter().filter(|f| is_change(book, f.id)).collect();
    changes.iter().for_each(|f| keep(book, f));
    changes.len()
}

/// The text is again as it was before the change. Returns where that was.
pub fn take_back(book: &mut Book, f: &Found) -> Option<Pos> {
    let comment = book.comments.get(&f.id)?;
    let change = comment.from.as_ref()?.change.clone()?;
    let speaks = !comment.text.trim().is_empty();
    let text = book.text_mut(f.at)?;
    let parts = stretches(text, f);
    let (first, last) = (parts.first()?.clone(), parts.last()?.clone());
    // Like the words beside it, but without the remark.
    let mut format = text.slice(first.clone()).para(0).segments().first().map_or(Format::default(), |s| s.1);
    let mark = format.comment.take();
    let after = match change {
        Edit::Deleted(words) => put(text, last.end..last.end, &words, format),
        Edit::DeletedBefore(words) => put(text, first.start..first.start, &words, format),
        Edit::Inserted => {
            let places = parts.into_iter().rev().map(|part| take_out(text, part));
            let place = places.last()?;
            if !is_marked(book, f.id) {
                book.comments.remove(&f.id);
            }
            return Some(place);
        }
        Edit::Replaced(words) => {
            parts.into_iter().skip(1).rev().for_each(|part| _ = take_out(text, part));
            format.comment = mark.filter(|_| speaks);
            let after = put(text, first, &words, format);
            if !speaks && is_marked(book, f.id) {
                // The rest is in another scene.
                book.comments.get_mut(&f.id)?.from.as_mut()?.change = Some(Edit::Inserted);
                return Some(after);
            }
            after
        }
    };
    if speaks {
        book.comments.get_mut(&f.id)?.from.as_mut()?.change = None;
    } else {
        // What was put in front has moved the marked words.
        let moved = in_text(book, f.at).into_iter().find(|m| m.id == f.id && m.at == f.at);
        remove(book, &moved.unwrap_or(f.clone()));
    }
    Some(after)
}

/// The commented words in one piece, or in several if she has written something between them:
/// that is hers and not part of the change.
fn stretches(text: &Text, f: &Found) -> Vec<Range<Pos>> {
    let mut out: Vec<Range<Pos>> = vec![];
    let (first, last) = (f.range.start.para, f.range.end.para);
    for (i, p) in text.paras().iter().enumerate().take(last + 1).skip(first) {
        for m in p.marks.iter().filter(|m| m.format.comment == Some(f.id)) {
            let (start, end) = (Pos::new(i, m.start), Pos::new(i, m.end));
            // A picture, table or break between them has no words, but may be hers.
            let joined = |from: Pos| {
                let whole = from.para == i || text.paras()[from.para..=i].iter().all(|p| !p.is_block());
                whole && text.slice(from..start).paras().iter().all(|p| p.text.is_empty())
            };
            match out.last_mut() {
                Some(before) if joined(before.end) => before.end = end,
                _ => out.push(start..end),
            }
        }
    }
    out
}
/// Whether words anywhere in the book have this comment. One change may go over several scenes.
pub fn is_marked(book: &Book, id: CommentId) -> bool {
    let has = |t: &Text| t.paras().iter().any(|p| p.marks.iter().any(|m| m.format.comment == Some(id)));
    book.scenes().into_iter().any(|scene| {
        let text = &book.node(scene).text;
        has(text) || text.inners().any(|(_, t)| has(t))
    })
}

/// Only words can come back; a sign without its footnote would be nothing.
fn put(text: &mut Text, place: Range<Pos>, words: &str, format: Format) -> Pos {
    let words = words.replace(NOTE, "");
    match text.para(place.start.para).is_block() {
        true => edit::insert(text, place, &words, format),
        false => text.insert(place, &words, format),
    }
}
/// Takes words out, and the paragraphs if they were all that is in them.
fn take_out(text: &mut Text, range: Range<Pos>) -> Pos {
    let (first, last) = (range.start.para, range.end.para);
    let block = text.para(first).is_block();
    let whole = range.start.byte == 0
        && range.end.byte == text.para(last).text.len()
        && last - first + 1 < text.paras().len()
        && !(block && first == last);
    if !whole {
        return if block { edit::delete(text, range) } else { text.delete(range) };
    }
    let rest = text.paras().iter().enumerate().filter(|(i, _)| !(first..=last).contains(i));
    *text = rest.map(|(_, p)| p.clone()).collect::<Vec<_>>().into();
    text.clamp(Pos::new(first, 0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{AssetId, Inner, Language, Para, ParaKind, Remark, Table};
    use std::sync::Arc;

    struct Desk {
        book: Book,
        at: TextRef,
    }
    impl Desk {
        fn new(text: Text) -> Self {
            let mut book = Book::new("", "", Language::Turkish);
            let id = book.scenes()[0];
            book.node_mut(id).text = text;
            Self { book, at: TextRef::Scene(id) }
        }
        fn mark(&mut self, at: TextRef, words: &str, note: &str, change: Option<Edit>) -> CommentId {
            let id = self.book.new_id();
            let from = Some(Remark { author: "Şule".into(), change });
            self.book.comments.insert(id, Comment { text: note.into(), from, ..Comment::default() });
            let text = self.book.text_mut(at).unwrap();
            let (para, byte) =
                text.paras().iter().enumerate().find_map(|(i, p)| Some((i, p.text.find(words)?))).unwrap();
            text.format(Pos::new(para, byte)..Pos::new(para, byte + words.len()), |f| f.comment = Some(id));
            id
        }
        fn plain(&self) -> String {
            self.book.check();
            self.book.text(self.at).unwrap().plain()
        }
        fn back(&mut self, id: CommentId) {
            let found = in_text(&self.book, self.at).into_iter().find(|f| f.id == id).unwrap();
            take_back(&mut self.book, &found).unwrap();
        }
    }

    #[test]
    fn every_kind_of_change_is_taken_back() {
        let mut d = Desk::new("Işık çok yavaş söndü.\nGece çöktü.".into());
        let at = d.at;
        let new = d.mark(at, "çok ", "", Some(Edit::Inserted));
        let gone = d.mark(at, "söndü", "", Some(Edit::Deleted(" birden".into())));
        let first = d.mark(at, "Gece", "", Some(Edit::DeletedBefore("Sonra ".into())));
        let other = d.mark(at, "çöktü", "Daha sert.", Some(Edit::Replaced("indi".into())));
        for id in [new, gone, first, other] {
            d.back(id);
        }
        assert_eq!(d.plain(), "Işık yavaş söndü birden.\nSonra Gece indi.");
        // What the editor wrote about it stays, on the words that are there now.
        assert_eq!(d.book.comments.len(), 1);
        let left = in_text(&d.book, at);
        assert_eq!((left.len(), left[0].id), (1, other));
        assert_eq!(d.book.text(at).unwrap().slice(left[0].range.clone()).plain(), "indi");
    }

    #[test]
    fn a_paragraph_that_was_put_in_goes_away_whole() {
        let mut d = Desk::new("Bir\nİki\nÜç".into());
        let at = d.at;
        let id = d.mark(at, "İki", "", Some(Edit::Inserted));
        d.back(id);
        assert_eq!((d.plain().as_str(), d.book.comments.len()), ("Bir\nÜç", 0));
    }

    #[test]
    fn what_she_wrote_into_a_change_is_not_taken_back() {
        let mut d = Desk::new("Işık çok ama çok yavaş söndü.".into());
        let at = d.at;
        let new = d.mark(at, "çok ama çok ", "", Some(Edit::Inserted));
        // Her words stand between those of the editor.
        let mine = "Işık çok ".len();
        d.book.text_mut(at).unwrap().format(Pos::new(0, mine)..Pos::new(0, mine + "ama ".len()), |f| {
            f.comment = None;
        });
        d.back(new);
        assert_eq!((d.plain().as_str(), d.book.comments.len()), ("Işık ama yavaş söndü.", 0));

        let mut d = Desk::new("Işık usul ah usul söndü.".into());
        let at = d.at;
        let new = d.mark(at, "usul ah usul", "", Some(Edit::Replaced("yavaş".into())));
        let mine = "Işık usul".len();
        d.book.text_mut(at).unwrap().format(Pos::new(0, mine)..Pos::new(0, mine + 3), |f| f.comment = None);
        d.back(new);
        assert_eq!((d.plain().as_str(), d.book.comments.len()), ("Işık yavaş ah söndü.", 0));
    }

    #[test]
    fn what_she_put_into_a_change_stays_when_it_is_taken_back() {
        let hers = || {
            let mut table = Table::new(1, 1);
            table.rows[0][0] = "onun".into();
            [
                Para::table(table, ""),
                Para::of(ParaKind::Image(AssetId(7)), ""),
                Para::of(ParaKind::SceneBreak, ""),
            ]
        };
        let around = |inner: Vec<Para>| {
            let mut all = vec![Para::plain("Önce"), Para::plain("yeni bir")];
            all.extend(inner);
            all.extend([Para::plain("yeni iki"), Para::plain("Son")]);
            Text::from(all)
        };
        let back = |inner: Vec<Para>| {
            let mut d = Desk::new(around(inner));
            let at = d.at;
            let id = d.mark(at, "yeni bir", "", Some(Edit::Inserted));
            let text = d.book.text_mut(at).unwrap();
            let last = text.paras().len() - 2;
            text.format(Pos::new(last, 0)..Pos::new(last, 8), |f| f.comment = Some(id));
            d.back(id);
            d.plain();
            assert!(d.book.comments.is_empty());
            d.book.text(at).unwrap().paras().iter().map(|p| (**p).clone()).collect::<Vec<_>>()
        };
        for one in hers() {
            assert_eq!(back(vec![one.clone()]), [Para::plain("Önce"), one, Para::plain("Son")]);
        }
        // An empty line of the editor goes with the rest.
        assert_eq!(back(vec![Para::default()]), [Para::plain("Önce"), Para::plain("Son")]);
        // Words of the editor in her caption go, but not her table.
        let mut table = hers()[0].clone();
        table.push("yeni ad", Format::default());
        let mut d = Desk::new(vec![Para::plain("yeni"), table, Para::plain("Son")].into());
        let at = d.at;
        let id = d.mark(at, "yeni", "", Some(Edit::Inserted));
        d.book.text_mut(at).unwrap().format(Pos::new(1, 0)..Pos::new(1, 7), |f| f.comment = Some(id));
        d.back(id);
        assert_eq!(d.book.text(at).unwrap().readable(), ["", "onun", "Son"]);
    }

    #[test]
    fn a_change_over_two_scenes_is_taken_back_in_each() {
        let mut d = Desk::new("Bir\nyeni".into());
        let (at, one) = (d.at, scene_of(d.at).unwrap());
        let two = d.book.add_node(d.book.parent(one).unwrap(), 9, loom_core::NodeKind::Scene, "").unwrap();
        d.book.node_mut(two).text = "yeni\nÜç".into();
        let id = d.mark(at, "yeni", "", Some(Edit::Inserted));
        d.book.node_mut(two).text.format(Pos::new(0, 0)..Pos::new(0, 4), |f| f.comment = Some(id));
        d.back(id);
        assert_eq!((d.plain().as_str(), d.book.comments.len()), ("Bir", 1));
        d.at = TextRef::Scene(two);
        d.back(id);
        assert_eq!((d.plain().as_str(), d.book.comments.len()), ("Üç", 0));
    }

    #[test]
    fn changes_in_the_caption_of_a_table_leave_it_whole() {
        let mut d = Desk::new(vec![Para::plain("Bir"), Para::table(Table::new(1, 2), "yeni Defter")].into());
        let at = d.at;
        let new = d.mark(at, "yeni ", "", Some(Edit::Inserted));
        let gone = d.mark(at, "Defter", "", Some(Edit::Deleted("ler".into())));
        d.back(new);
        d.back(gone);
        assert_eq!(d.plain(), "Bir\nDefterler");
        let all = d.mark(at, "Defterler", "", Some(Edit::Inserted));
        d.back(all);
        assert!(d.book.text(at).unwrap().para(1).table.is_some(), "only the words were new");
    }

    #[test]
    fn keeping_all_leaves_what_was_said() {
        let mut d = Desk::new("Işık söndü. Gece çöktü.".into());
        let at = d.at;
        d.mark(at, "Işık", "", Some(Edit::Inserted));
        d.mark(at, "Gece", "Neden?", Some(Edit::Deleted(" yarısı".into())));
        d.mark(at, "çöktü", "Güzel.", None);
        let all = from_editors(&d.book);
        assert_eq!(all.len(), 3);
        assert_eq!(keep_all(&mut d.book, &all), 2);
        assert_eq!((d.plain().as_str(), d.book.comments.len()), ("Işık söndü. Gece çöktü.", 2));
        assert!(!d.book.comments.keys().any(|id| is_change(&d.book, *id)));
    }

    #[test]
    fn they_come_in_reading_order_through_footnotes_and_cells() {
        let mut p = Para::plain("önce ");
        p.push_note(Arc::new("dipnot".into()), Format::default());
        p.push(" sonra", Format::default());
        let mut table = Table::new(1, 2);
        table.rows[0][1] = "hücre".into();
        let mut d = Desk::new(vec![p, Para::table(table, "")].into());
        let (at, id) = (d.at, scene_of(d.at).unwrap());
        let inner = |para, part| TextRef::Inner(id, Inner { para, part });
        let ids = [
            d.mark(at, "önce", "", None),
            d.mark(inner(0, Part::Note(0)), "dipnot", "", Some(Edit::Inserted)),
            d.mark(at, "sonra", "", None),
            d.mark(inner(1, Part::Cell(0, 1)), "hücre", "", None),
        ];
        let all = from_editors(&d.book);
        assert_eq!(all.iter().map(|f| f.id).collect::<Vec<_>>(), ids);
        // Round and round, from wherever the cursor is.
        let mut from = None;
        for n in 0..9 {
            let next = beside(&d.book, &all, from, true).unwrap();
            assert_eq!(next.id, ids[n % 4]);
            from = Some((next.at, next.range.clone()));
        }
        for n in [3, 2, 1, 0, 3] {
            let next = beside(&d.book, &all, from.take(), false).unwrap();
            assert_eq!(next.id, ids[n]);
            from = Some((next.at, next.range.clone()));
        }
    }
}
