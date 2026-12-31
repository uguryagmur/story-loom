//! Comments and tracked changes while a file is read.
//!
//! A letter in a book has one comment, but in a Word file there can be many on the same words. So
//! until the whole file is read, the comment of a format is the number of a pile of them.
//! [`Remarks::settle`] shows the most precise one of every pile and gives it the words of those
//! that would be seen nowhere.

use super::{Manuscript, Notice, archive::Budget, each_comment, notice::Problem};
use loom_core::{Comment, CommentId, Edit, Mark, Para, Text};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    ops::Range,
};

/// A remark on some words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct On {
    pub remark: usize,
    /// It belongs beside these words and only stands here if it has none of its own.
    pub beside: bool,
}

#[derive(Default)]
pub struct Remarks {
    pub all: Vec<Comment>,
    piles: Vec<Vec<On>>,
    /// Those that are not where their change is, each with the new words that stood there.
    moved: BTreeMap<usize, String>,
    budget: Budget,
}

impl Remarks {
    pub fn add(&mut self, comment: Comment) -> usize {
        self.all.push(comment);
        self.all.len() - 1
    }

    /// A new pile, for the comment of a format.
    pub fn pile(&mut self, on: Vec<On>) -> Result<CommentId, Problem> {
        self.budget.take(size_of::<Vec<On>>() + on.len() * size_of::<On>())?;
        self.piles.push(on);
        Ok(CommentId(self.piles.len() as u64 - 1))
    }

    /// What was changed, for a tracked change.
    pub fn change(&mut self, remark: usize) -> Option<&mut Edit> {
        self.all.get_mut(remark)?.from.as_mut()?.change.as_mut()
    }
    /// The remark goes to other words, on which its change cannot be taken back. Returns whether
    /// this is new.
    pub fn lose_place(&mut self, remark: usize) -> bool {
        self.moved.insert(remark, String::new()).is_none()
    }
    /// Everything on the words of a paragraph that will not be in the text, such as a title.
    pub fn taken_from(&mut self, p: &Para) -> Vec<On> {
        for (range, format) in p.segments() {
            for on in format.comment.map_or(vec![], |pile| self.of(pile).to_vec()) {
                if self.change(on.remark).is_some() {
                    let words = if on.beside { "" } else { &p.text[range.clone()] };
                    *self.moved.entry(on.remark).or_default() += words;
                }
            }
        }
        self.on(p)
    }

    /// Everything on the words of a paragraph.
    fn on(&self, p: &Para) -> Vec<On> {
        let piles: HashSet<CommentId> = p.marks.iter().filter_map(|m| m.format.comment).collect();
        let all: HashSet<On> = piles.into_iter().flat_map(|id| self.of(id)).copied().collect();
        let mut all: Vec<On> = all.into_iter().collect();
        all.sort_unstable_by_key(|on| on.remark);
        all
    }

    fn of(&self, pile: CommentId) -> &[On] {
        self.piles.get(pile.0 as usize).map_or(&[], Vec::as_slice)
    }

    /// Puts more remarks on parts of a paragraph.
    pub fn put(&mut self, p: &mut Para, mut new: Vec<(Range<usize>, On)>) -> Result<(), Problem> {
        new.retain(|(r, _)| r.start < r.end);
        new.sort_by_key(|(r, _)| r.start);
        let mut cuts: Vec<usize> = new.iter().flat_map(|(r, _)| [r.start, r.end]).collect();
        cuts.sort_unstable();
        cuts.dedup();
        if cuts.is_empty() {
            return Ok(());
        }
        let mut marks: Vec<Mark> = vec![];
        let mut new = new.into_iter().peekable();
        let mut here: Vec<(Range<usize>, On)> = vec![];
        let mut cuts = cuts.into_iter().peekable();
        for (seg, format) in p.segments() {
            let mut at = seg.start;
            while at < seg.end {
                while cuts.next_if(|c| *c <= at).is_some() {}
                let end = cuts.peek().map_or(seg.end, |c| seg.end.min(*c));
                here.retain(|(r, _)| r.end > at);
                while let Some(one) = new.next_if(|(r, _)| r.start <= at) {
                    here.push(one);
                }
                let mut format = format;
                if !here.is_empty() {
                    let mut pile = format.comment.map_or(vec![], |old| self.of(old).to_vec());
                    pile.extend(here.iter().map(|(_, on)| *on));
                    format.comment = Some(self.pile(pile)?);
                }
                match marks.last_mut() {
                    Some(m) if m.end == at && m.format == format => m.end = end,
                    _ if format == Default::default() => {}
                    _ => marks.push(Mark { start: at, end, format }),
                }
                at = end;
            }
        }
        p.marks = marks;
        Ok(())
    }

    /// Gives a manuscript its comments, and says which of them have no place in it.
    pub fn settle_in(self, m: &mut Manuscript) {
        let mut scenes: Vec<&mut Text> = m.chapters.iter_mut().flat_map(|c| &mut c.scenes).collect();
        let (comments, lost) = self.settle(&mut scenes);
        m.comments = comments;
        m.notes.extend(lost.into_iter().map(Notice::LostComment));
    }

    /// Changes piles to comments in all texts. Returns the comments, by their new numbers, and the
    /// words of those that have no place in the texts.
    fn settle(mut self, texts: &mut [&mut Text]) -> (Vec<Comment>, Vec<String>) {
        let (piles, letters) = used(texts);
        let mut own = vec![false; self.all.len()];
        for on in piles.iter().flat_map(|p| self.of(*p)).filter(|on| !on.beside) {
            own[on.remark] = true;
        }
        for (remark, new) in std::mem::take(&mut self.moved).into_iter().filter(|(r, _)| !own[*r]) {
            say_change(&mut self.all[remark], &new);
        }
        let here = |pile: CommentId| -> Vec<usize> {
            let real = self.of(pile).iter().filter(|on| !on.beside || !own[on.remark]);
            let mut all: Vec<usize> = real.map(|on| on.remark).collect();
            all.sort_unstable();
            all.dedup();
            all
        };
        let mut covers = vec![0; self.all.len()];
        for pile in &piles {
            here(*pile).into_iter().for_each(|r| covers[r] += letters[pile]);
        }
        let mut shown: HashMap<CommentId, usize> = HashMap::new();
        let mut hosts: Vec<Option<usize>> = vec![None; self.all.len()];
        for pile in &piles {
            // The one on the fewest words says most about them.
            if let Some(top) = here(*pile).into_iter().min_by_key(|r| (covers[*r], *r)) {
                shown.insert(*pile, top);
                hosts[top] = Some(top);
            }
        }
        for pile in &piles {
            for r in here(*pile) {
                hosts[r] = hosts[r].or(shown.get(pile).copied());
            }
        }

        // Whether a change can be taken back where its comment stands: all these words are new, or
        // the deleted ones stood right at their end or start.
        let mut stands: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut belongs: Vec<Option<(usize, usize)>> = vec![None; self.all.len()];
        for (at, pile) in piles.iter().enumerate() {
            stands.entry(shown.get(pile).copied().unwrap_or(usize::MAX)).or_default().push(at);
            for r in here(*pile) {
                belongs[r] = Some((belongs[r].map_or(at, |b| b.0), at));
            }
        }
        let safe = |r: usize, host: usize| -> bool {
            let (Some(at), Some((first, last))) = (stands.get(&host), belongs[r]) else { return false };
            match self.all[r].from.as_ref().and_then(|f| f.change.as_ref()) {
                None => false,
                Some(Edit::Deleted(_)) => at.last() == Some(&last),
                Some(Edit::DeletedBefore(_)) => at.first() == Some(&first),
                Some(Edit::Inserted | Edit::Replaced(_)) => {
                    let whole = at.first() == Some(&first) && at.last() == Some(&last);
                    (r == host || whole)
                        && at.iter().all(|p| self.of(piles[*p]).iter().any(|on| on.remark == r))
                }
            }
        };
        let safe: Vec<bool> = hosts.iter().enumerate().map(|(r, h)| h.is_some_and(|h| safe(r, h))).collect();

        let mut groups: BTreeMap<usize, Vec<(Comment, bool)>> = BTreeMap::new();
        let mut lost = vec![];
        for ((mut comment, host), safe) in self.all.into_iter().zip(hosts).zip(safe) {
            match host {
                Some(h) => groups.entry(h).or_default().push((comment, safe)),
                None => {
                    say_change(&mut comment, "");
                    lost.extend(Some(comment.text).filter(|w| !w.is_empty()));
                }
            }
        }
        let numbers: HashMap<usize, u64> = groups.keys().copied().zip(0..).collect();
        for text in texts {
            each_comment(text, &|pile| shown.get(&pile).map(|r| CommentId(numbers[r])));
        }
        (groups.into_values().map(joined).collect(), lost)
    }
}

/// The piles in the texts in their order, and on how many letters each of them is.
fn used(texts: &[&mut Text]) -> (Vec<CommentId>, HashMap<CommentId, usize>) {
    let mut order = vec![];
    let mut letters: HashMap<CommentId, usize> = HashMap::new();
    let mut read = |t: &Text| {
        for m in t.paras().iter().flat_map(|p| &p.marks) {
            let Some(pile) = m.format.comment else { continue };
            *letters.entry(pile).or_insert_with(|| {
                order.push(pile);
                0
            }) += m.end - m.start;
        }
    };
    for text in texts {
        read(text);
        text.inners().for_each(|(_, t)| read(t));
    }
    (order, letters)
}

/// A change as words: "−" is for old and "+" for new ones, so that nothing needs a translation.
fn words_of(change: &Edit, new: &str) -> Vec<String> {
    let line = |sign: &str, words: &str| {
        let words = words.trim();
        if words.is_empty() { format!("{sign} ¶") } else { format!("{sign} {words}") }
    };
    let added = || if new.trim().is_empty() { "+".into() } else { line("+", new) };
    match change {
        Edit::Inserted => vec![added()],
        Edit::Deleted(old) | Edit::DeletedBefore(old) => vec![line("−", old)],
        Edit::Replaced(old) => vec![line("−", old), added()],
    }
}

/// Puts the change of a remark into its text, for places where it cannot be taken back.
fn say_change(c: &mut Comment, new: &str) {
    if let Some(change) = c.from.as_mut().and_then(|f| f.change.take()) {
        let text = std::mem::take(&mut c.text);
        let lines = Some(text).filter(|t| !t.is_empty()).into_iter().chain(words_of(&change, new));
        c.text = lines.collect::<Vec<_>>().join("\n");
    }
}

/// Several remarks on the same words as one, each with whether its change can be taken back there.
/// The first that can is the change of the whole.
fn joined(mut group: Vec<(Comment, bool)>) -> Comment {
    let change = |c: &Comment| c.from.as_ref().and_then(|f| f.change.clone());
    let author = |c: &Comment| c.from.as_ref().map_or(String::new(), |f| f.author.clone());
    let chosen = group.iter().position(|(_, safe)| *safe);
    if group.len() == 1 {
        let (mut one, _) = group.remove(0);
        if chosen.is_none() {
            say_change(&mut one, "");
        }
        return one;
    }
    let first = &group[chosen.unwrap_or(0)].0;
    let main = author(first);
    let mut lines: Vec<String> = vec![];
    for (i, (c, _)) in group.iter().enumerate() {
        let who = author(c);
        let name = if who.is_empty() || who == main { String::new() } else { format!("{who}: ") };
        if !c.text.is_empty() {
            lines.push(format!("{name}{}", c.text));
        }
        match change(c) {
            Some(e) if chosen != Some(i) => {
                lines.extend(words_of(&e, "").into_iter().map(|w| format!("{name}{w}")));
            }
            _ => {}
        }
    }
    let mut from = first.from.clone();
    if chosen.is_none()
        && let Some(from) = &mut from
    {
        from.change = None;
    }
    Comment {
        text: lines.join("\n"),
        created: first.created.clone(),
        resolved: group.iter().all(|c| c.0.resolved),
        from,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::Remark;

    fn by(author: &str, text: &str, change: Option<Edit>) -> Comment {
        let from = Some(Remark { author: author.into(), change });
        Comment { text: text.into(), from, ..Comment::default() }
    }
    fn deleted(words: &str) -> Option<Edit> {
        Some(Edit::Deleted(words.into()))
    }
    /// The commented stretches with the number of their comment.
    fn marked(t: &Text) -> Vec<(&str, u64)> {
        let marks = t.paras().iter().flat_map(|p| p.marks.iter().map(|m| (&p.text[m.start..m.end], m)));
        marks.map(|(s, m)| (s, m.format.comment.unwrap().0)).collect()
    }
    fn settle(
        comments: Vec<Comment>,
        on: &[(Range<usize>, usize, bool)],
    ) -> (Text, Vec<Comment>, Vec<String>) {
        let mut r = Remarks { all: comments, ..Remarks::default() };
        let mut p = Para::plain("one two three");
        for (range, remark, beside) in on {
            r.put(&mut p, vec![(range.clone(), On { remark: *remark, beside: *beside })]).unwrap();
        }
        let mut text = Text::from(vec![p]);
        let (comments, lost) = r.settle(&mut [&mut text]);
        text.check();
        (text, comments, lost)
    }

    #[test]
    fn the_most_precise_one_is_shown_and_the_other_stays_around_it() {
        let all = vec![by("A", "wide", None), by("B", "", Some(Edit::Inserted)), by("A", "gone", None)];
        let (t, c, lost) = settle(all, &[(0..13, 0, false), (4..7, 1, false)]);
        assert_eq!(marked(&t), [("one ", 0), ("two", 1), (" three", 0)]);
        assert_eq!((c[0].text.as_str(), c[1].text.as_str()), ("wide", ""));
        assert_eq!(lost, ["gone"]);
    }

    #[test]
    fn a_place_only_counts_without_words() {
        let all = vec![by("A", "x", None), by("A", "y", None)];
        let (t, _, _) = settle(all, &[(0..7, 0, false), (4..7, 0, true), (8..13, 1, true)]);
        assert_eq!(marked(&t), [("one two", 0), ("three", 1)]);
    }

    #[test]
    fn a_change_that_cannot_be_taken_back_is_only_told() {
        // Every new word has a comment of its own, so the change has no place left.
        let new = |old: &str| by("Ann", "", Some(Edit::Replaced(old.into())));
        let all = || vec![new("old"), by("B", "x", None), by("B", "y", None)];
        let (_, c, _) = settle(all(), &[(0..7, 0, false), (0..4, 1, false), (4..7, 2, false)]);
        assert_eq!((c.len(), c[0].text.as_str()), (2, "− old\n+\nB: x"));
        assert_eq!(c[0].from.as_ref().unwrap().change, None);
        // The words right before the gap are not the last ones of the comment.
        let all = vec![by("Ann", "", deleted("gone")), by("B", "x", None), by("B", "y", None)];
        let (_, c, _) = settle(all, &[(0..7, 0, true), (0..3, 1, false), (3..7, 2, false), (3..7, 1, false)]);
        assert!(c.iter().all(|c| c.from.as_ref().unwrap().change.is_none()), "{c:?}");
    }

    #[test]
    fn remarks_on_the_same_words_become_one() {
        let one = |all: Vec<Comment>| {
            let on: Vec<_> = (0..all.len()).map(|i| (0..3, i, false)).collect();
            let (_, mut c, lost) = settle(all, &on);
            assert_eq!((c.len(), lost.len()), (1, 0));
            let c = c.remove(0);
            let from = c.from.unwrap();
            (c.text, from.author, from.change)
        };
        let a = |t: &str| by("A", t, None);
        assert_eq!(one(vec![a("x"), a("y")]), ("x\ny".into(), "A".into(), None));
        assert_eq!(one(vec![a("x"), by("B", "y", None)]), ("x\nB: y".into(), "A".into(), None));
        assert_eq!(one(vec![a("x"), by("A", "", deleted("old"))]), ("x".into(), "A".into(), deleted("old")));
        assert_eq!(one(vec![by("B", "", Some(Edit::Replaced("old".into()))), a("x")]).0, "A: x");
        let both = one(vec![a("x"), by("B", "", Some(Edit::Inserted))]);
        assert_eq!(both, ("A: x".into(), "B".into(), Some(Edit::Inserted)));
        let two = one(vec![
            by("A", "", deleted("a")),
            by("B", "", deleted("b")),
            by("C", "", Some(Edit::Inserted)),
        ]);
        assert_eq!(two, ("B: − b\nC: +".into(), "A".into(), deleted("a")));
    }
}
