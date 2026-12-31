//! Comments and tracked changes while a file is read.
//!
//! A letter in a book has one comment, but in a Word file there can be many on the same words. So
//! until the whole file is read, the comment of a format is the number of a pile of them.
//! [`Remarks::settle`] shows the most precise one of every pile and gives it the words of those
//! that would be seen nowhere.

use super::{archive::Budget, each_comment};
use crate::IoError;
use loom_core::{Comment, CommentId, Edit, Mark, Para, Remark, Text};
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
    budget: Budget,
}

impl Remarks {
    pub fn add(&mut self, comment: Comment) -> usize {
        self.all.push(comment);
        self.all.len() - 1
    }

    /// A new pile, for the comment of a format.
    pub fn pile(&mut self, on: Vec<On>) -> Result<CommentId, IoError> {
        self.budget.take(size_of::<Vec<On>>() + on.len() * size_of::<On>())?;
        self.piles.push(on);
        Ok(CommentId(self.piles.len() as u64 - 1))
    }

    /// Everything on the words of a paragraph.
    pub fn on(&self, p: &Para) -> Vec<On> {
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
    pub fn put(&mut self, p: &mut Para, mut new: Vec<(Range<usize>, On)>) -> Result<(), IoError> {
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

    /// Changes piles to comments in all texts. Returns the comments, by their new numbers, and the
    /// words of those that have no place in the texts.
    pub fn settle(self, texts: &mut [&mut Text]) -> (Vec<Comment>, Vec<String>) {
        let (piles, letters) = used(texts);
        let mut own = vec![false; self.all.len()];
        for on in piles.iter().flat_map(|p| self.of(*p)).filter(|on| !on.beside) {
            own[on.remark] = true;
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

        let mut groups: BTreeMap<usize, Vec<Comment>> = BTreeMap::new();
        let mut lost = vec![];
        for (comment, host) in self.all.into_iter().zip(hosts) {
            match host {
                Some(h) => groups.entry(h).or_default().push(comment),
                None => lost.extend(Some(all_words(&comment)).filter(|w| !w.is_empty())),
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

/// What a remark says, with the words that were deleted.
fn all_words(c: &Comment) -> String {
    let Some(Remark { change: Some(Edit::Deleted(words)), .. }) = &c.from else { return c.text.clone() };
    if c.text.is_empty() { words.clone() } else { format!("{}\n{words}", c.text) }
}

/// Several remarks on the same words as one. "−" and "+" are for changes of others than the
/// author of the comment, so that no word needs a translation.
fn joined(mut group: Vec<Comment>) -> Comment {
    if group.len() == 1 {
        return group.remove(0);
    }
    let change = |c: &Comment| c.from.as_ref().and_then(|f| f.change.clone());
    let author = |c: &Comment| c.from.as_ref().map_or(String::new(), |f| f.author.clone());
    let deletes = |c: &&Comment| matches!(change(c), Some(Edit::Deleted(_)));
    let first = group.iter().find(deletes).or_else(|| group.iter().find(|c| change(c).is_some()));
    let first = first.unwrap_or(&group[0]);
    let (main, edit) = (author(first), change(first));
    let mut said = first.from.is_none() || edit.is_none();
    let mut lines: Vec<String> = vec![];
    for c in &group {
        let who = author(c);
        let name = if who.is_empty() || who == main { String::new() } else { format!("{who}: ") };
        if !c.text.is_empty() {
            lines.push(format!("{name}{}", c.text));
        }
        match change(c) {
            // The one that is shown as a change.
            Some(e) if !said && Some(&e) == edit.as_ref() && who == main => said = true,
            Some(Edit::Deleted(words)) => lines.push(format!("{name}− {words}")),
            Some(Edit::Inserted) if !name.is_empty() => lines.push(format!("{name}+")),
            _ => {}
        }
    }
    Comment {
        text: lines.join("\n"),
        created: first.created.clone(),
        resolved: group.iter().all(|c| c.resolved),
        from: first.from.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
