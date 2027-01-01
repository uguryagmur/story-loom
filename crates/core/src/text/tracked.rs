//! Changes that are marked instead of made, as an editor leaves them for the author.
//!
//! Words carry their mark in [`Format::change`], the end of a paragraph carries it in
//! [`Para::change`]; for a picture, a table or a break that mark is about the whole paragraph.
//! The last paragraph has no end that could change, so it has a mark only if it is a block, or if it
//! came or goes as a whole behind one: a picture has no end that could be marked instead.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Tracked {
    Added,
    Removed,
}
use Tracked::{Added, Removed};

/// Marked words that belong together and are accepted or rejected together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrackedChange {
    pub range: Range<Pos>,
    pub removed: String,
    pub added: String,
    /// How many pictures, tables and breaks are in it.
    pub blocks: usize,
}

impl Para {
    fn has_changes(&self) -> bool {
        self.change.is_some()
            || self.marks.iter().any(|m| m.format.change.is_some())
            || self.inners().any(|(_, t)| t.has_changes())
    }
    fn mark_all(&mut self, change: Option<Tracked>) {
        self.format_range(0..self.text.len(), |f| f.change = change);
    }
}

/// Every character with its mark.
fn letters(p: &Para) -> Vec<(char, Option<Tracked>)> {
    p.segments().into_iter().flat_map(|(r, f)| p.text[r].chars().map(move |c| (c, f.change))).collect()
}
/// How many bytes two paragraphs share at the start.
fn same_start(a: &Para, b: &Para) -> usize {
    letters(a).iter().zip(&letters(b)).take_while(|(x, y)| x == y).map(|(x, _)| x.0.len_utf8()).sum()
}
/// How many bytes they share at the end.
fn same_end(a: &Para, b: &Para) -> usize {
    let (a, b) = (letters(a), letters(b));
    a.iter().rev().zip(b.iter().rev()).take_while(|(x, y)| x == y).map(|(x, _)| x.0.len_utf8()).sum()
}

impl Text {
    pub fn has_changes(&self) -> bool {
        self.paras.iter().any(|p| p.has_changes())
    }

    /// The changes in the order of the text, without those inside footnotes and tables.
    pub fn changes(&self) -> Vec<TrackedChange> {
        let mut out: Vec<TrackedChange> = vec![];
        let mut add = |range: Range<Pos>, change, words: &str, block: bool| {
            let joins = out
                .last()
                .is_some_and(|c| c.range.end == range.start && !(change == Removed && !c.added.is_empty()));
            if !joins {
                out.push(TrackedChange { range: range.clone(), ..TrackedChange::default() });
            }
            let last = out.last_mut().expect("one was just put there if there was none");
            last.range.end = range.end;
            last.blocks += usize::from(block);
            match change {
                Added => last.added += words,
                Removed => last.removed += words,
            }
        };
        for (i, p) in self.paras.iter().enumerate() {
            // A caption goes and comes with its picture.
            let whole = p.is_block() && p.change.is_some();
            for (seg, format) in p.segments() {
                if let Some(change) = format.change.filter(|_| !whole) {
                    let words = p.text[seg.clone()].replace(NOTE, "");
                    add(Pos::new(i, seg.start)..Pos::new(i, seg.end), change, &words, false);
                }
            }
            if let Some(change) = p.change {
                let len = p.text.len();
                let end = if i + 1 < self.paras.len() { Pos::new(i + 1, 0) } else { Pos::new(i, len) };
                let start = Pos::new(i, if p.is_block() { 0 } else { len });
                add(start..end, change, if p.is_block() { "" } else { "\n" }, p.is_block());
            }
        }
        out
    }

    /// Makes the marked changes (`take`) or takes them back: those in `range`, which comes from
    /// [`Text::changes`], or all, also in footnotes and tables.
    pub fn settle(&mut self, range: Option<&Range<Pos>>, take: bool) {
        self.paras = settled(&self.paras, range, take);
        if self.paras.is_empty() {
            self.paras.push(Arc::default());
        }
        self.mend_changes();
    }
    #[must_use]
    pub fn settled(&self, take: bool) -> Text {
        let mut text = self.clone();
        if text.has_changes() {
            text.settle(None, take);
        }
        text
    }

    /// The last paragraph has no end to add or remove, unless it stands behind a picture.
    pub(crate) fn mend_changes(&mut self) {
        let last = self.paras.len() - 1;
        let change = self.paras[last].change;
        if change.is_none() || self.paras[last].is_block() {
            return;
        }
        let before = self.paras.iter().rev().find(|p| p.is_block() || p.change.is_none());
        if !before.is_some_and(|p| p.is_block()) {
            self.para_mut(last).change = None;
        }
    }

    /// `self` with what makes it `new` as marked changes. `cursor` is where the cursor is in
    /// `new`; gives the place where it belongs now. `forward`: words were deleted after the cursor.
    pub fn track(&self, new: &Text, cursor: Pos, forward: bool) -> (Text, Pos) {
        let (old, now) = (&self.paras, &new.paras);
        let marked = |p: &Para| p.segments().into_iter().filter(|s| s.1.change.is_some()).collect::<Vec<_>>();
        let alike = |a: &Para, b: &Para| {
            (&a.text, a.kind, a.change) == (&b.text, b.kind, b.change) && marked(a) == marked(b)
        };
        if old.len() == now.len() && old.iter().zip(now).all(|(a, b)| alike(a, b)) {
            return (new.clone(), new.clamp(cursor)); // Something inside a footnote or table.
        }
        let before = old.iter().zip(now).take_while(|(a, b)| a == b).count();
        let rest = old.len().min(now.len()) - before;
        let after = old.iter().rev().zip(now.iter().rev()).take(rest).take_while(|(a, b)| a == b).count();
        let (gone, come) = (&old[before..old.len() - after], &now[before..now.len() - after]);
        let mut out = self.clone();
        if let (Some(g), Some(c)) = (gone.first(), come.first())
            && g.is_block()
            && (g.kind, g.align, g.change) == (c.kind, c.align, c.change)
        {
            // The same picture or table with another caption: only those words are changed.
            let (p, byte) = track_caption(g, c, if cursor.para == before { cursor.byte } else { 0 }, forward);
            out.paras[before] = Arc::new(p);
            if gone.len() == 1 && come.len() == 1 {
                let cursor = if cursor.para == before { Pos::new(before, byte) } else { cursor };
                let cursor = out.clamp(cursor);
                return (out, cursor);
            }
            let mut rest = new.clone();
            rest.paras[before] = out.paras[before].clone();
            return out.track(&rest, cursor, forward);
        }
        let block =
            |paras: &[Arc<Para>]| [paras.first(), paras.last()].into_iter().flatten().any(|p| p.is_block());
        if !gone.is_empty() && !come.is_empty() && (block(gone) || block(come)) {
            // A picture, table or break goes or comes as a whole: first the old ones, then the new.
            let mut both = self.clone();
            both.paras.splice(before + gone.len()..before + gone.len(), come.iter().cloned());
            let (both, _) = self.track(&both, cursor, false);
            let mut less = both.clone();
            less.paras.drain(before..before + gone.len());
            return both.track(&less, cursor, forward);
        }
        if gone.is_empty() {
            let mut paras: Vec<Para> = come.iter().map(|p| (**p).clone()).collect();
            for p in &mut paras {
                p.mark_all(Some(Added));
                p.change = Some(Added);
            }
            let end = before.checked_sub(1).map(|i| out.para(i));
            let words = come.last().is_some_and(|p| !p.is_block());
            if after == 0 && words && end.is_some_and(|p| !p.is_block() && p.change.is_none()) {
                out.para_mut(before - 1).change = Some(Added);
                if let Some(last) = paras.last_mut().filter(|p| !p.is_block()) {
                    last.change = None;
                }
            }
            out.paras.splice(before..before, paras.into_iter().map(Arc::new));
            out.mend_changes();
            let cursor = out.clamp(cursor);
            return (out, cursor);
        }
        if come.is_empty() {
            let end = before + gone.len();
            return out.track_whole(before, end, forward);
        }
        let (first, last) = (&gone[0], &gone[gone.len() - 1]);
        let (new_first, new_last) = (&come[0], &come[come.len() - 1]);
        let mut tail = 0;
        // Only the end of the last paragraph differs: the change goes up to the next one.
        let over = after > 0 && last.change != new_last.change;
        if !over {
            tail = same_end(last, new_last);
            let here = before + come.len() - 1;
            if cursor.para == here && cursor.byte <= new_last.text.len() {
                tail = tail.min(new_last.text.len() - cursor.byte);
            }
            while !new_last.text.is_char_boundary(new_last.text.len() - tail) {
                tail -= 1;
            }
        }
        let mut head = same_start(first, new_first);
        // In a single paragraph the two ends must not overlap.
        let most = |paras: &[Arc<Para>], p: &Para| match paras.len() {
            1 => p.text.len() - tail,
            _ => p.text.len(),
        };
        head = head.min(most(gone, first)).min(most(come, new_first));
        while !first.text.is_char_boundary(head) || !new_first.text.is_char_boundary(head) {
            head -= 1;
        }
        let from = Pos::new(before, head);
        let end_of = |paras: &[Arc<Para>], p: &Para| match over {
            true => Pos::new(before + paras.len(), 0),
            false => Pos::new(before + paras.len() - 1, p.text.len() - tail),
        };
        let to = end_of(gone, last);
        let put = new.slice(from..end_of(come, new_last));
        let (start, end) = out.track_delete(from..to);
        if put.is_empty() {
            return (out, if forward { end } else { start });
        }
        let mut put: Vec<Para> = put.paras.iter().map(|p| (**p).clone()).collect();
        let count = put.len();
        for (i, p) in put.iter_mut().enumerate() {
            p.mark_all(Some(Added));
            p.change = (i + 1 < count || p.is_block()).then_some(Added);
        }
        let (kind, align, block) =
            (out.para(end.para).kind, out.para(end.para).align, out.para(end.para).is_block());
        let cursor = out.replace(end..end, &put.into());
        if !block && !out.para(cursor.para).is_block() {
            // The rest of a heading stays one, or taking the new words back would not bring it back.
            let p = out.para_mut(cursor.para);
            (p.kind, p.align) = (kind, align);
        }
        out.mend_changes();
        (out, cursor)
    }

    /// Marks a range as removed. What was only added goes at once. Gives where the range is now.
    fn track_delete(&mut self, range: Range<Pos>) -> (Pos, Pos) {
        let (a, b) = self.ordered(range);
        let mut out: Vec<Para> = vec![];
        let mut joins = false;
        let mut end = a;
        for i in a.para..=b.para {
            let p = &self.paras[i];
            let from = if i == a.para { a.byte } else { 0 };
            let to = if i == b.para { b.byte } else { p.text.len() };
            let whole = p.is_block() && from == 0 && i < b.para;
            if whole && p.change == Some(Added) {
                continue;
            }
            let mut q = p.like();
            q.push_from(p, 0..from);
            for (seg, format) in p.segments() {
                let part = seg.start.max(from)..seg.end.min(to);
                if part.start < part.end && format.change != Some(Added) {
                    let at = q.text.len();
                    q.push_from(p, part);
                    q.format_range(at..q.text.len(), |f| f.change = Some(Removed));
                }
            }
            let here = q.text.len();
            q.push_from(p, to..p.text.len());
            let mut joins_next = false;
            if i < b.para && !p.is_block() && p.change == Some(Added) && q.text.is_empty() {
                // A new paragraph before a picture goes with its end: there is nothing to join.
                if self.paras[i + 1].is_block() && !joins {
                    continue;
                }
            }
            if i < b.para && (whole || !p.is_block()) {
                let next_is_block = self.paras[i + 1].is_block();
                joins_next = p.change == Some(Added) && !next_is_block;
                if p.change != Some(Added) {
                    q.change = Some(Removed);
                }
            }
            match out.last_mut().filter(|_| joins && !q.is_block()) {
                Some(last) => {
                    let at = last.text.len();
                    // The kind is that of the words that were there before.
                    if last.segments().iter().all(|(_, f)| f.change == Some(Added)) {
                        (last.kind, last.align) = (q.kind, q.align);
                    }
                    last.push_from(&q, 0..q.text.len());
                    last.change = q.change;
                    end = Pos::new(a.para + out.len() - 1, at + here);
                }
                None => {
                    out.push(q);
                    end = Pos::new(a.para + out.len() - 1, here);
                }
            }
            joins = joins_next;
        }
        self.paras.splice(a.para..=b.para, out.into_iter().map(Arc::new));
        if self.paras.is_empty() {
            self.paras.push(Arc::default());
        }
        self.mend_changes();
        (self.clamp(a), self.clamp(end))
    }

    /// Marks whole paragraphs as removed.
    fn track_whole(mut self, from: usize, to: usize, forward: bool) -> (Text, Pos) {
        let last = self.paras.len() - 1;
        let (start, end) = if to <= last {
            self.track_delete(Pos::new(from, 0)..Pos::new(to, 0))
        } else if from > 0 && !self.para(from - 1).is_block() && !self.para(last).is_block() {
            // The end of the one before goes, the last one has none.
            let before = self.para(from - 1).text.len();
            self.track_delete(Pos::new(from - 1, before)..self.end())
        } else {
            let range = self.track_delete(Pos::new(from, 0)..Pos::new(last, 0));
            let last = self.paras.len() - 1;
            if self.para(last).is_block() && self.para(last).change == Some(Added) && last > 0 {
                self.paras.pop();
                self.mend_changes();
            } else if self.para(last).is_block() {
                self.para_mut(last).change = Some(Removed);
            } else {
                let end = self.end();
                self.track_delete(Pos::new(last, 0)..end);
                let last = self.paras.len() - 1;
                let p = self.para(last);
                if p.change == Some(Added) && p.text.is_empty() && last > 0 {
                    self.paras.pop();
                } else if p.change.is_none() {
                    self.para_mut(last).change = Some(Removed);
                    self.mend_changes();
                }
            }
            range
        };
        let cursor = self.clamp(if forward { end } else { start });
        (self, cursor)
    }
}

/// A picture or a table whose caption goes from `old` to `new`, and where the cursor is in it.
fn track_caption(old: &Para, new: &Para, cursor: usize, forward: bool) -> (Para, usize) {
    let words =
        |p: &Para| Text::from(vec![Para { kind: ParaKind::Body, table: None, change: None, ..p.clone() }]);
    let (caption, cursor) = words(old).track(&words(new), Pos::new(0, cursor), forward);
    let p = Para { kind: new.kind, table: new.table.clone(), change: new.change, ..caption.para(0).clone() };
    (p, cursor.byte)
}

/// See [`Text::settle`]. Without the promise that something is left.
pub(crate) fn settled(paras: &[Arc<Para>], range: Option<&Range<Pos>>, take: bool) -> Vec<Arc<Para>> {
    let goes = if take { Removed } else { Added };
    let mut out: Vec<Arc<Para>> = vec![];
    let mut joins = false;
    for (i, p) in paras.iter().enumerate() {
        if !joins && !p.has_changes() {
            out.push(p.clone());
            continue;
        }
        let end = Pos::new(i, p.text.len());
        let last = i + 1 == paras.len();
        let end_is_in = range.is_none_or(|r| {
            r.start <= end && (r.end.para > i || (last && p.change.is_some() && r.end == end))
        });
        if p.is_block() && end_is_in && p.change == Some(goes) {
            continue;
        }
        let mut q = p.like();
        for (seg, format) in p.segments() {
            let is_in =
                range.is_none_or(|r| r.start <= Pos::new(i, seg.start) && Pos::new(i, seg.end) <= r.end);
            if format.change.is_some() && is_in {
                if format.change == Some(goes) {
                    continue;
                }
                let at = q.text.len();
                q.push_from(p, seg);
                q.format_range(at..q.text.len(), |f| f.change = None);
            } else {
                q.push_from(p, seg);
            }
        }
        if range.is_none() {
            let parts: Vec<_> = q.inners().filter(|(_, t)| t.has_changes()).map(|(part, _)| part).collect();
            for part in parts {
                if let Some(text) = q.inner_mut(part) {
                    text.settle(None, take);
                }
            }
        }
        if end_is_in {
            q.change = None;
        }
        if joins && q.is_block() && out.last().is_some_and(|p| p.text.is_empty()) {
            // Neither its words nor its end are left, and a picture cannot join it.
            out.pop();
        }
        match out.last_mut().filter(|_| joins && !q.is_block()) {
            Some(before) => {
                let before = Arc::make_mut(before);
                if before.text.is_empty() {
                    (before.kind, before.align) = (q.kind, q.align);
                }
                before.push_from(&q, 0..q.text.len());
                before.change = q.change;
            }
            None => out.push(Arc::new(q)),
        }
        joins = end_is_in && p.change == Some(goes) && !p.is_block();
    }
    if joins && out.last().is_some_and(|p| p.text.is_empty()) {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// "a[-b-][+c+]", with ¶ for the end of a paragraph that has a mark.
    fn show(t: &Text) -> String {
        let sign = |change, s: &str| match change {
            None => s.to_string(),
            Some(Added) => format!("[+{s}+]"),
            Some(Removed) => format!("[-{s}-]"),
        };
        let para = |p: &Arc<Para>| {
            let words: String = p.segments().into_iter().map(|(r, f)| sign(f.change, &p.text[r])).collect();
            let block = if p.is_block() { "***" } else { "" };
            words + block + &p.change.map_or(String::new(), |c| sign(Some(c), "¶"))
        };
        t.paras.iter().map(para).collect::<Vec<_>>().join("|")
    }
    fn step(t: &Text, range: Range<Pos>, s: &str) -> (Text, Pos) {
        let mut new = t.clone();
        let cursor = new.insert(range, s, Format::default());
        t.track(&new, cursor, false)
    }
    fn at(para: usize, byte: usize) -> Pos {
        Pos::new(para, byte)
    }

    #[test]
    fn words_are_struck_out_and_put_behind() {
        let old = Text::from("The old house");
        let (t, cursor) = step(&old, at(0, 4)..at(0, 7), "new");
        assert_eq!((show(&t).as_str(), cursor), ("The [-old-][+new+] house", at(0, 10)));
        let (t, cursor) = step(&t, at(0, 9)..at(0, 10), "");
        assert_eq!((show(&t).as_str(), cursor), ("The [-old-][+ne+] house", at(0, 9)));
        let changes = t.changes();
        assert_eq!(changes.len(), 1);
        assert_eq!((changes[0].removed.as_str(), changes[0].added.as_str()), ("old", "ne"));
        assert_eq!(t.settled(false), old);
        assert_eq!(t.settled(true).plain(), "The ne house");
    }

    #[test]
    fn the_cursor_walks_over_what_is_struck_out() {
        let old = Text::from("şal");
        let mut t = old.clone();
        let mut cursor = at(0, 4);
        for _ in 0..3 {
            let from = t.prev(cursor);
            (t, cursor) = step(&t, from..cursor, "");
        }
        assert_eq!((show(&t).as_str(), cursor), ("[-şal-]", at(0, 0)));
        let mut new = old.clone();
        new.delete(at(0, 0)..at(0, 2));
        assert_eq!(old.track(&new, at(0, 0), true).1, at(0, 2));
    }

    #[test]
    fn paragraphs_are_split_and_joined() {
        let old = Text::from("one two\nthree");
        let (split, _) = step(&old, at(0, 3)..at(0, 4), "\n");
        assert_eq!(show(&split), "one[- -][+¶+]|two|three");
        assert_eq!(split.settled(true).plain(), "one\ntwo\nthree");
        assert_eq!(split.settled(false), old);
        let (joined, _) = step(&old, at(0, 7)..at(1, 0), "");
        assert_eq!(show(&joined), "one two[-¶-]|three");
        assert_eq!(joined.settled(true).plain(), "one twothree");
        assert_eq!(joined.settled(false), old);
    }

    #[test]
    fn a_break_comes_and_a_picture_goes() {
        let old: Text =
            vec![Para::plain("a"), Para::of(ParaKind::Image(AssetId(1)), "cap"), Para::plain("b")].into();
        let mut new = old.clone();
        new.paras.remove(1);
        new.paras.insert(1, Arc::new(Para::of(ParaKind::SceneBreak, "")));
        let (t, _) = old.track(&new, at(2, 0), false);
        t.check();
        assert_eq!(t.settled(false), old);
        assert_eq!(t.settled(true), new);
    }

    #[test]
    fn a_caption_is_changed_and_its_picture_stays() {
        let picture = |s: &str| Para::of(ParaKind::Image(AssetId(1)), s);
        let old: Text = vec![Para::plain("a"), picture("The old house"), Para::plain("b")].into();
        let new: Text = vec![Para::plain("a"), picture("The new house"), Para::plain("b")].into();
        let (t, cursor) = old.track(&new, at(1, 7), false);
        t.check();
        assert_eq!(cursor, at(1, 10));
        assert_eq!((t.changes().len(), t.changes()[0].blocks), (1, 0));
        assert_eq!((t.settled(false), t.settled(true)), (old.clone(), new));
        // With a new paragraph behind it in the same step.
        let new: Text =
            vec![Para::plain("a"), picture("The"), Para::plain("old house"), Para::plain("b")].into();
        let (t, _) = old.track(&new, at(2, 0), false);
        assert_eq!((t.settled(false), t.settled(true)), (old, new));
    }

    #[test]
    fn a_paragraph_before_a_picture_comes_and_goes() {
        let picture = || Para::of(ParaKind::Image(AssetId(1)), "cap");
        let old: Text = vec![Para::plain("a"), picture()].into();
        let (bare, _) = step(&old, at(0, 1)..at(0, 1), "\n");
        assert_eq!((bare.settled(false), bare.settled(true).paras().len()), (old.clone(), 3));
        let (t, _) = step(&bare, at(1, 0)..at(1, 0), "x");
        assert_eq!((show(&t).as_str(), t.settled(false)), ("a|[+x+][+¶+]|cap***", old.clone()));
        // She takes it out again.
        let mut new = t.clone();
        new.paras.remove(1);
        assert_eq!(t.track(&new, at(1, 0), false).0, old);
        // And one that was there.
        let old = t.settled(true);
        let mut new = old.clone();
        new.paras.remove(1);
        let (t, _) = old.track(&new, at(1, 0), false);
        assert_eq!((t.settled(false), t.settled(true)), (old, new));
    }

    #[test]
    fn a_paragraph_behind_the_last_picture_comes_and_goes() {
        let picture = || Para::of(ParaKind::Image(AssetId(1)), "cap");
        let old: Text = vec![Para::plain("a"), picture()].into();
        let new: Text = vec![Para::plain("a"), picture(), Para::plain("x"), Para::plain("y")].into();
        let (t, _) = old.track(&new, at(3, 1), false);
        assert_eq!((t.changes().len(), t.settled(false), t.settled(true)), (1, old.clone(), new.clone()));
        let mut one = t.clone();
        one.settle(Some(&t.changes()[0].range), false);
        assert_eq!(one, old);
        assert_eq!(t.track(&old, at(1, 3), false).0, old);
        let (t, _) = new.track(&old, at(1, 3), false);
        assert_eq!((t.settled(false), t.settled(true)), (new, old));
    }

    #[test]
    fn one_change_is_settled_and_the_others_stay() {
        let old = Text::from("one two three");
        let (t, _) = step(&old, at(0, 0)..at(0, 3), "1");
        let (t, _) = step(&t, t.end()..t.end(), "!");
        let changes = t.changes();
        assert_eq!(changes.len(), 2);
        let mut first = t.clone();
        first.settle(Some(&changes[0].range), true);
        assert_eq!(show(&first), "1 two three[+!+]");
        let mut second = t;
        second.settle(Some(&changes[1].range), false);
        assert_eq!(show(&second), "[-one-][+1+] two three");
    }

    proptest! {
        /// Whatever an editor types: rejecting gives the old text, accepting the new one.
        #[test]
        fn nothing_is_lost(
            start in "[abş \n]{0,14}",
            edits in prop::collection::vec((0_usize..40, 0_usize..6, "[xyı\n]{0,3}", any::<bool>()), 1..12),
        ) {
            let old = Text::from(start.as_str());
            let (mut tracked, mut wanted) = (old.clone(), old.clone());
            for (from, len, s, forward) in edits {
                let mut a = tracked.start();
                for _ in 0..from { a = tracked.next(a); }
                let mut b = a;
                for _ in 0..len { b = tracked.next(b); }
                let mut new = tracked.clone();
                let cursor = new.insert(a..b, &s, Format::default());
                let (next, cursor) = tracked.track(&new, cursor, forward);
                next.check();
                prop_assert_eq!(next.clamp(cursor), cursor);
                prop_assert_eq!(next.settled(false).plain(), old.plain());
                // What is visible as text that stays must be what a plain editor would have.
                wanted = new.settled(true);
                prop_assert_eq!(next.settled(true).plain(), wanted.plain());
                tracked = next;
            }
            let mut one_by_one = tracked.clone();
            while let Some(change) = one_by_one.changes().first() {
                let before = one_by_one.changes().len();
                one_by_one.settle(Some(&change.range), true);
                prop_assert!(one_by_one.changes().len() < before);
            }
            prop_assert_eq!(one_by_one.plain(), wanted.plain());
        }
    }
}
