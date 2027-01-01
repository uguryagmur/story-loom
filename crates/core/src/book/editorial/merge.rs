//! The changes of an editor's copy as marks in the author's text, which may have gone on since.
//!
//! For every changed stretch of the copy we look for the author's paragraphs it was made from,
//! with any of its changes accepted already. It only counts if rejecting all marks gives back
//! exactly what the author has; everything else is told in words.

use super::*;
use crate::{Tracked, text::tracked::settled};
use similar::{Algorithm, DiffOp, DiffTag, capture_diff_slices};

/// Enough for any paragraph an editor leaves; only stops what was made to take forever.
const STEPS: usize = 20_000;

/// How many paragraphs are looked at to find where a remark belongs.
const NEAR: usize = 12;

type Paras = Vec<Arc<Para>>;

/// A change that does not fit any more: the editor's words, and the paragraph to put them at.
pub(super) struct Apart {
    pub para: usize,
    pub words: String,
}

/// To compare paragraphs in order and quickly.
fn keys(paras: &[Arc<Para>]) -> Vec<String> {
    paras.iter().map(|p| serde_json::to_string(&bare(p)).unwrap_or_default()).collect()
}

/// Paragraphs of the copy, each time up to the next end that is not changed.
fn stretches(text: &Text) -> Vec<Paras> {
    let mut out = vec![];
    let mut paras = vec![];
    for p in text.paras() {
        paras.push(p.clone());
        if p.change.is_none() {
            out.push(std::mem::take(&mut paras));
        }
    }
    if !paras.is_empty() {
        out.push(paras);
    }
    out
}

/// A piece of a text in a line, and the number of the change that it belongs to.
struct Piece {
    words: String,
    change: Option<(usize, Tracked)>,
}

fn pieces(paras: &[Arc<Para>], changes: &[TrackedChange]) -> Vec<Piece> {
    let mut out = vec![];
    for (i, p) in paras.iter().enumerate() {
        let (start, end) = (Pos::new(i, 0), Pos::new(i, p.text.len()));
        // The last one that begins there: another may end where it begins.
        let of = |at: Pos| changes.iter().rposition(|c| c.range.start <= at && at <= c.range.end);
        let whole = p.change.filter(|_| p.is_block()).and_then(|c| Some((of(start)?, c)));
        if p.is_block() {
            out.push(Piece { words: format!("\u{2}{:?}", p.kind), change: whole });
        }
        for (seg, format) in p.segments() {
            if whole.is_some_and(|(_, c)| format.change.is_some_and(|own| own != c)) {
                continue; // New words of a picture that is taken out stay in neither case.
            }
            let at = Pos::new(i, seg.start);
            let inside = |c: &TrackedChange| c.range.start <= at && at < c.range.end;
            let own = format.change.and_then(|c| Some((changes.iter().position(inside)?, c)));
            out.push(Piece { words: p.text[seg].into(), change: whole.or(own) });
        }
        let change = whole.or_else(|| p.change.and_then(|c| Some((of(end)?, c))));
        out.push(Piece { words: "\n".into(), change });
    }
    out
}

/// Looks which changes the author has accepted, so that the pieces are what is in `line` now.
struct Search<'a> {
    pieces: &'a [Piece],
    line: &'a str,
    accepted: Vec<Option<bool>>,
    steps: usize,
    /// How much of the line it takes, and what is accepted.
    best: Option<(usize, Vec<bool>)>,
}
impl Search<'_> {
    fn go(&mut self, mut i: usize, mut at: usize) {
        while let Some(piece) = self.pieces.get(i) {
            self.steps += 1;
            if self.steps > STEPS {
                return;
            }
            let there = match piece.change {
                None => true,
                Some((n, change)) => match self.accepted[n] {
                    Some(accepted) => accepted == (change == Tracked::Added),
                    None => {
                        for accepted in [false, true] {
                            self.accepted[n] = Some(accepted);
                            self.go(i, at);
                        }
                        self.accepted[n] = None;
                        return;
                    }
                },
            };
            if there {
                if !self.line[at..].starts_with(&piece.words) {
                    return;
                }
                at += piece.words.len();
            }
            i += 1;
        }
        let accepted: Vec<bool> = self.accepted.iter().map(|a| *a == Some(true)).collect();
        let count = |a: &[bool]| a.iter().filter(|a| **a).count();
        let better =
            |(len, other): &(usize, Vec<bool>)| at > *len || (at == *len && count(&accepted) < count(other));
        if self.best.as_ref().is_none_or(better) {
            self.best = Some((at, accepted));
        }
    }
}

/// A stretch with the author's paragraphs it belongs to.
struct Fit {
    paras: Paras,
    /// How many of the author's paragraphs it takes.
    count: usize,
    /// The author has some of its changes already.
    accepted: bool,
}

/// The author's paragraphs in a line, and where each begins in it.
struct Line {
    words: String,
    starts: Vec<usize>,
}
impl Line {
    fn of(own: &[Arc<Para>]) -> Self {
        let (mut words, mut starts) = (String::new(), vec![0]);
        for p in own {
            words.extend(pieces(std::slice::from_ref(p), &[]).into_iter().map(|p| p.words));
            starts.push(words.len());
        }
        Self { words, starts }
    }
}

/// The first place from which on `own[range]` is the stretch. `more`: and not nothing.
fn find(
    stretch: &[Arc<Para>],
    own: &[Arc<Para>],
    line: &Line,
    range: Range<usize>,
    more: bool,
) -> Option<(usize, Fit)> {
    let changes = Text::from(stretch.to_vec()).changes();
    let pieces = pieces(stretch, &changes);
    let end = line.starts[range.end];
    let last = if more { range.end } else { range.start + 1 };
    (range.start..last).find_map(|i| {
        let words = &line.words[line.starts[i]..end];
        let fit = fit(stretch, &changes, &pieces, words, &own[i..range.end], own)?;
        (!more || fit.count > 0).then_some((i, fit))
    })
}

/// The stretch at the start of `own`, which is a part of `scene` and has these words.
fn fit(
    stretch: &[Arc<Para>],
    changes: &[TrackedChange],
    pieces: &[Piece],
    line: &str,
    own: &[Arc<Para>],
    scene: &[Arc<Para>],
) -> Option<Fit> {
    let mut search = Search { pieces, line, accepted: vec![None; changes.len()], steps: 0, best: None };
    search.go(0, 0);
    let (len, accepted) = search.best?;
    let count = line[..len].matches('\n').count();
    let mut paras = stretch.to_vec();
    // From the back, so that the places of the others stay.
    for (change, _) in changes.iter().zip(&accepted).rev().filter(|(_, a)| **a) {
        paras = settled(&paras, Some(&change.range), true);
    }
    let paras = dress(&paras, &own[..count], scene)?;
    Some(Fit { paras, count, accepted: accepted.contains(&true) })
}

/// The editor's paragraphs with the author's formats, comments and footnotes on all words that
/// were there. `None` if rejecting the changes would not give exactly `own`.
fn dress(paras: &[Arc<Para>], own: &[Arc<Para>], scene: &[Arc<Para>]) -> Option<Paras> {
    let (mut k, mut at) = (0, 0);
    let mut out = vec![];
    for p in paras {
        if p.is_block() && p.change == Some(Tracked::Added) {
            // Only breaks, and what was taken out here and put back: other pictures would come
            // from outside the book.
            if p.kind == ParaKind::SceneBreak || scene.iter().any(|o| o.kind == p.kind) {
                let mut q = bare(p);
                q.format_range(0..q.text.len(), |f| f.change = p.change);
                q.change = p.change;
                out.push(Arc::new(q));
            }
            continue;
        }
        if p.is_block() && at > 0 {
            (k, at) = (k + 1, 0);
        }
        let mut q = match p.is_block() {
            true => own.get(k)?.like(),
            false => Para { kind: p.kind, align: p.align, ..Para::default() },
        };
        let mut old_notes = vec![];
        for (seg, format) in p.segments() {
            if format.change == Some(Tracked::Added) {
                let change = format.change;
                q.push(&p.text[seg], Format { style: format.style, change, ..Format::default() });
                continue;
            }
            let (own, from, to) = (own.get(k)?, q.text.len(), at + seg.len());
            if own.text.get(at..to) != Some(&p.text[seg.clone()]) {
                return None;
            }
            old_notes.extend_from_slice(p.notes_in(seg));
            q.push_from(own, at..to);
            q.format_range(from..q.text.len(), |f| f.change = format.change);
            at = to;
        }
        for (note, changed) in q.notes.iter_mut().zip(old_notes) {
            if changed.has_changes() {
                *note = Arc::new(inside(&changed, note)?);
            }
        }
        for (part, changed) in p.inners() {
            if matches!(part, Part::Cell(..)) && changed.has_changes() {
                let cell = q.inner_mut(part)?;
                *cell = inside(changed, cell)?;
            }
        }
        q.change = p.change;
        out.push(Arc::new(q));
        if p.change != Some(Tracked::Added) {
            (k, at) = (k + 1, 0);
        }
    }
    (settled(&out, None, false) == own).then_some(out)
}
/// The same for a footnote or a cell.
fn inside(changed: &Text, own: &Text) -> Option<Text> {
    let (own, line) = (own.paras(), Line::of(own.paras()));
    let (_, fit) = find(changed.paras(), own, &line, 0..own.len(), false)?;
    (fit.count == own.len()).then(|| fit.paras.into())
}

/// Whether one of them was probably made from the other.
fn alike(a: &Para, b: &Para) -> bool {
    fn share<T: std::hash::Hash + Eq + Ord>(a: &[T], b: &[T]) -> f32 {
        let same = |op: &DiffOp| if op.tag() == DiffTag::Equal { op.old_range().len() } else { 0 };
        let same: usize = capture_diff_slices(Algorithm::Myers, a, b).iter().map(same).sum();
        2.0 * same as f32 / (a.len() + b.len()) as f32
    }
    if a.is_block() || b.is_block() {
        return a.kind == b.kind;
    }
    if a.text.trim().is_empty() || b.text.trim().is_empty() {
        return false;
    }
    let (short, long) = (a.text.len().min(b.text.len()), a.text.len().max(b.text.len()));
    if short * 3 < long {
        return false;
    }
    let words = |p: &Para| p.text.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
    // Chinese and Japanese have no spaces to find words by.
    if long < 300 || words(a).len() * 20 < long {
        share(&a.text.chars().collect::<Vec<_>>(), &b.text.chars().collect::<Vec<_>>()) >= 0.6
    } else {
        share(&words(a), &words(b)) >= 0.5
    }
}

/// A change in words. What was there stands before the arrow if something only went, because
/// nobody could see that in what is left.
fn told(were: &[Arc<Para>], stretch: &[Arc<Para>]) -> String {
    let line = |p: &Arc<Para>| match p.kind {
        ParaKind::SceneBreak => vec!["***".into()],
        _ => p.readable(),
    };
    let words = |paras: &[Arc<Para>]| {
        let all = paras.iter().flat_map(line).collect::<Vec<_>>().join("\n");
        if all.trim().is_empty() { "–".into() } else { all.trim().to_owned() }
    };
    let only_goes = |t: &Text| t.changes().iter().any(|c| c.added.is_empty() || c.blocks > 0);
    let taken = settled(stretch, None, true);
    let stretch = Text::from(stretch.to_vec());
    match only_goes(&stretch) || stretch.inners().any(|(_, t)| only_goes(t)) {
        true => format!("{} → {}", words(were), words(&taken)),
        false => words(&taken),
    }
}

/// The author's text with the changes of the copy as marks.
pub(super) fn merge(own: &Text, copy: &Text) -> (Text, Vec<Apart>) {
    let own = own.paras();
    let stretches: Vec<(Paras, Paras)> =
        stretches(copy).into_iter().map(|s| (settled(&s, None, false), s)).collect();
    let were: Paras = stretches.iter().flat_map(|(were, _)| were.iter().cloned()).collect();
    let mut place: Vec<Option<usize>> = vec![None; were.len()];
    for op in capture_diff_slices(Algorithm::Myers, &keys(&were), &keys(own)) {
        if op.tag() == DiffTag::Equal {
            for (i, j) in op.old_range().zip(op.new_range()) {
                place[i] = Some(j);
            }
        }
    }
    let line = Line::of(own);
    let mut out: Paras = vec![];
    let mut apart = vec![];
    // Up to `copied` the author's paragraphs are in `out`, up to `low` they belong to something.
    let (mut base, mut copied, mut low) = (0, 0, 0);
    for (were, stretch) in &stretches {
        let here = base..base + were.len();
        base = here.end;
        if !Text::from(stretch.clone()).has_changes() {
            low = place[here].iter().flatten().fold(low, |low, p| low.max(p + 1));
            continue;
        }
        let high = place[here.end..].iter().flatten().find(|p| **p >= low).map_or(own.len(), |p| *p);
        // If nothing is there, all of it may be gone already.
        let mut found = find(stretch, own, &line, low..high, true).filter(|_| !were.is_empty());
        if found.is_none() {
            found = find(stretch, own, &line, low..high, false);
        }
        // Accepted, or has the author changed what the editor took out? Then it is still there.
        // Where paragraphs are gone, whatever stands in their place may be what has become of them.
        if let Some((i, f)) = &found
            && f.accepted
        {
            let taken = *i..i + f.count;
            let before = if f.count == 0 { low..high } else { low..*i };
            let gone = || were.iter().filter(|w| !own[taken.clone()].iter().any(|o| alike(o, w)));
            if own[before].iter().any(|o| f.count < were.len() || gone().any(|w| alike(o, w))) {
                found = None;
            }
        }
        if let Some((i, f)) = found {
            out.extend_from_slice(&own[copied..i]);
            out.extend(f.paras);
            (copied, low) = (i + f.count, i + f.count);
            continue;
        }
        let words = told(were, stretch);
        let near = (low..high.min(low + NEAR)).find(|i| were.iter().any(|w| alike(&own[*i], w)));
        apart.push(Apart { para: near.unwrap_or(low) - copied + out.len(), words });
        // That paragraph is the author's version of this stretch, not of the next one.
        low = near.map_or(low, |i| i + 1);
    }
    out.extend_from_slice(&own[copied..]);
    // A last paragraph that came behind a picture, which the author has taken out since.
    let run = out.iter().rev().take_while(|p| !p.is_block() && p.change == Some(Tracked::Added)).count();
    if run > 0
        && let Some(before) = out.len().checked_sub(run + 1).filter(|i| !out[*i].is_block())
        && out[before].change.is_none()
    {
        Arc::make_mut(&mut out[before]).change = Some(Tracked::Added);
        if let Some(last) = out.last_mut() {
            Arc::make_mut(last).change = None;
        }
    }
    let mut text = Text::from(out);
    text.mend_changes();
    if text.settled(false).paras() != own {
        // Never at the price of her words.
        let changed = stretches.iter().filter(|(_, s)| Text::from(s.clone()).has_changes());
        let apart = changed.map(|(were, s)| Apart { para: 0, words: told(were, s) }).collect();
        return (own.to_vec().into(), apart);
    }
    (text, apart)
}
