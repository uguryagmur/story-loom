//! Who is with whom, column by column. A column is one scene when seen from near, and more
//! scenes of one book, whole chapters if possible, when seen from far.

use loom_core::story::{Story, Stretch};
use std::ops::Range;

/// In no group.
pub const ALONE: u16 = u16::MAX;
/// So many columns before the first appearance are kept free for the name.
const LEAD: usize = 5;
/// Who comes back after no more than this many columns has not really been away.
const SHORT: usize = 4;

/// Who is in every scene, by position in the list of shown characters.
#[derive(Default, PartialEq)]
pub struct Casts {
    ends: Vec<usize>,
    who: Vec<u16>,
}

impl Casts {
    /// `threads` holds the scenes of everybody, in order.
    pub fn new(threads: &[&[u32]], scenes: usize) -> Self {
        let mut ends = vec![0; scenes + 1];
        threads.iter().copied().flatten().for_each(|s| ends[*s as usize + 1] += 1);
        (0..scenes).for_each(|i| ends[i + 1] += ends[i]);
        let (mut next, mut who) = (ends.clone(), vec![0; ends[scenes]]);
        for (t, list) in threads.iter().enumerate() {
            for s in *list {
                who[next[*s as usize]] = t as u16;
                next[*s as usize] += 1;
            }
        }
        Self { ends, who }
    }
    pub fn of(&self, scene: usize) -> &[u16] {
        &self.who[self.ends[scene]..self.ends[scene + 1]]
    }
}

/// Ranges of about `size` scenes that end where chapters and books end.
pub fn bins(story: &Story, size: usize) -> Vec<Range<usize>> {
    let ends =
        |list: &[Stretch]| list.iter().flat_map(|s| [s.scenes.start, s.scenes.end]).collect::<Vec<_>>();
    let books = ends(&story.books);
    let mut cuts = [&books[..], &ends(&story.chapters)[..], &[0, story.scenes.len()]].concat();
    cuts.sort_unstable();
    cuts.dedup();
    let mut out: Vec<Range<usize>> = vec![];
    for pair in cuts.windows(2) {
        let (from, long) = (pair[0], pair[1] - pair[0]);
        let last = out.last_mut().filter(|l| pair[1] - l.start <= size + size / 4);
        if let Some(last) = last.filter(|_| books.binary_search(&from).is_err()) {
            last.end = pair[1];
            continue;
        }
        let parts = ((long as f32 / size as f32).round() as usize).max(1);
        out.extend((0..parts).map(|i| from + long * i / parts..from + long * (i + 1) / parts));
    }
    out
}

/// What somebody does in a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// For a long time, or no longer there at all.
    Away,
    /// Back soon.
    Short,
    There,
    /// There, and in the column before or after as well.
    Stays,
    /// Not there yet: here is the name.
    Named,
}

/// The columns with everybody's part in them. Lists with one entry for every character in
/// every column are read through [`Columns::cell`].
pub struct Columns {
    pub scenes: Vec<Range<usize>>,
    /// How many characters there are.
    pub people: usize,
    /// The group somebody belongs to in a column, or [`ALONE`].
    pub group: Vec<u16>,
    /// The part of the scenes somebody is in; 0 while away for a short time, -1 for a long one.
    pub part: Vec<f32>,
    pub state: Vec<State>,
    /// The columns in which somebody is there: from the first to the last appearance.
    pub seen: Vec<Range<usize>>,
    /// The same with the room for the name.
    pub life: Vec<Range<usize>>,
}

impl Columns {
    pub fn new(scenes: Vec<Range<usize>>, casts: &Casts, people: usize) -> Self {
        let cells = scenes.len() * people;
        let (mut group, mut part) = (vec![ALONE; cells], vec![-1.0_f32; cells]);
        let mut state = vec![State::Away; cells];
        let mut seen = vec![0..0; people];
        for (c, range) in scenes.iter().enumerate() {
            let row = c * people;
            for scene in range.clone() {
                join(&mut group[row..][..people], casts.of(scene));
                for t in casts.of(scene).iter().map(|t| *t as usize) {
                    let share = part[row + t].max(0.0);
                    part[row + t] = share + 1.0 / range.len() as f32;
                    if share > 0.0 {
                        continue; // Not the first time in this column.
                    }
                    let last: Range<usize> = seen[t].clone();
                    seen[t] = last.start..c + 1;
                    state[row + t] = State::There;
                    if last.end == 0 {
                        seen[t].start = c;
                        let lead = c.saturating_sub(LEAD)..c;
                        lead.for_each(|c| state[c * people + t] = State::Named);
                    } else if last.end == c {
                        state[row + t] = State::Stays;
                        state[row - people + t] = State::Stays;
                    } else if c - last.end <= SHORT {
                        for away in (last.end..c).map(|c| c * people + t) {
                            (part[away], state[away]) = (0.0, State::Short);
                        }
                    }
                }
            }
        }
        let life = seen.iter().map(|s| s.start.saturating_sub(LEAD)..s.end).collect();
        Self { scenes, people, group, part, state, seen, life }
    }
    pub fn len(&self) -> usize {
        self.scenes.len()
    }
    pub fn cell(&self, column: usize, who: usize) -> usize {
        column * self.people + who
    }
    pub fn group(&self, column: usize, who: usize) -> u16 {
        self.group[self.cell(column, who)]
    }
    pub fn groups(&self, column: usize) -> &[u16] {
        &self.group[column * self.people..][..self.people]
    }
    pub fn states(&self, column: usize) -> &[State] {
        &self.state[column * self.people..][..self.people]
    }
    /// What everybody in a row does in a column, and the group they are in.
    pub fn along<'a>(&'a self, column: usize, row: &'a [u16]) -> impl Iterator<Item = (State, u16)> + 'a {
        let (states, groups) = (self.states(column), self.groups(column));
        row.iter().map(move |t| (states[*t as usize], groups[*t as usize]))
    }
    pub fn lives(&self, column: usize, who: usize) -> bool {
        self.life[who].contains(&column)
    }
}

/// Puts those who meet into one group, together with everybody they were in a group with. A
/// group has the number of its first member.
fn join(groups: &mut [u16], cast: &[u16]) {
    let Some(first) = cast.iter().map(|t| groups[*t as usize].min(*t)).min() else { return };
    for t in cast {
        match std::mem::replace(&mut groups[*t as usize], first) {
            ALONE => {}
            old if old == first => {}
            old => groups.iter_mut().filter(|g| **g == old).for_each(|g| *g = first),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use loom_core::{Counts, moment::Order};

    #[test]
    fn columns_keep_books_and_chapters_whole() {
        let b = sample::series();
        for order in [Order::Reading, Order::Story] {
            let story = Story::new(&b, order, &mut Counts::default(), |_| true);
            for size in [1, 3, 8, 20] {
                let bins = bins(&story, size);
                assert_eq!((bins[0].start, bins.last().unwrap().end), (0, 55));
                assert!(bins.windows(2).all(|b| b[0].end == b[1].start));
                assert!(bins.iter().all(|b| !b.is_empty() && b.len() <= size + size / 2));
                let one_book = |b: &Range<usize>| {
                    story.scenes[b.clone()].iter().all(|s| s.book == story.scenes[b.start].book)
                };
                assert!(bins.iter().all(one_book));
            }
            assert_eq!(bins(&story, 1).len(), 55);
        }
        let story = Story::new(&b, Order::Reading, &mut Counts::default(), |_| true);
        let chapters: Vec<_> = story.chapters.iter().map(|c| c.scenes.clone()).collect();
        assert_eq!(bins(&story, 3), chapters);
    }

    #[test]
    fn who_meets_is_in_one_group() {
        let threads: [&[u32]; 5] = [&[0, 2], &[0], &[1, 2], &[1], &[3]];
        let casts = Casts::new(&threads, 4);
        assert_eq!((casts.of(2), casts.of(3)), (&[0, 2][..], &[4][..]));
        let c = Columns::new(vec![0..2, 2..3, 3..4], &casts, 5);
        assert_eq!(c.group[..5], [0, 0, 2, 2, ALONE], "two meetings in one column");
        assert_eq!(c.part[..5], [0.5, 0.5, 0.5, 0.5, -1.0]);
        let c = Columns::new(vec![0..3, 3..4], &casts, 5);
        assert_eq!(c.group[..5], [0, 0, 0, 0, ALONE], "0 and 2 know everybody");
        assert_eq!((c.seen[4].clone(), c.life[4].clone()), (1..2, 0..2));
    }

    #[test]
    fn a_short_absence_is_none() {
        let casts = Casts::new(&[&[0, 5, 11]], 12);
        let c = Columns::new((0..12).map(|i| i..i + 1).collect(), &casts, 1);
        assert_eq!(c.part[..7], [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, -1.0]);
    }
}
