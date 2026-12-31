//! How high every thread lies in every column: apart from its neighbours, and in a straight
//! line for as long as possible.

use super::{
    columns::{ALONE, Columns, State},
    order::Order,
};

/// The least distance of threads in points.
struct Distances {
    /// Side by side in a scene.
    together: f32,
    /// On their own.
    apart: f32,
    /// Both long away.
    away: f32,
    /// One of them is about to start, with its name.
    name: f32,
}
const ROOMY: Distances = Distances { together: 13.0, apart: 21.0, away: 13.0, name: 21.0 };
const CLOSE: Distances = Distances { together: 10.0, apart: 11.0, away: 5.0, name: 14.0 };
/// So many characters have a lot of room.
const FEW: usize = 24;
/// Up to so many characters times columns there is time to straighten all threads.
const SMALL: usize = 10_000;
fn distances(columns: &Columns) -> &'static Distances {
    if columns.people > FEW { &CLOSE } else { &ROOMY }
}
/// Room above the first and below the last thread.
pub const EDGE: f32 = 12.0;
/// Room to give way without pushing everybody else.
const SLACK: f32 = 1.12;

/// What a thread does in a column, and its group.
type Part = (State, u16);

fn together(above: Part, below: Part) -> bool {
    below.1 != ALONE && above.1 == below.1
}
impl Distances {
    fn between(&self, above: Part, below: Part) -> f32 {
        match (above.0, below.0) {
            _ if together(above, below) => self.together,
            (State::Named, _) | (_, State::Named) => self.name,
            (State::Away, State::Away) => self.away,
            _ => self.apart,
        }
    }
}

/// Who is in one scene after the other goes straight on, others come to them, and those who are
/// long away make room. A name lies straight before its thread.
fn weight(state: State) -> f32 {
    match state {
        State::Away => 0.03,
        State::Short => 0.3,
        State::There => 1.0,
        State::Stays => 10.0,
        State::Named => 4.0,
    }
}

/// The height that the fullest column needs.
pub fn needed(columns: &Columns, order: &Order) -> f32 {
    let distances = distances(columns);
    let need = |c: usize| {
        let mut parts = columns.along(c, order.of(c));
        let Some(mut above) = parts.next() else { return 0.0 };
        parts.fold(0.0, |sum, part| sum + distances.between(std::mem::replace(&mut above, part), part))
    };
    (0..columns.len()).map(need).fold(0.0, f32::max) * SLACK
}

/// The height of everybody in every column, from 0 to `most`; `NAN` where there is no thread.
pub fn heights(columns: &Columns, order: &Order, most: f32) -> Vec<f32> {
    let mut out = follow(columns, order, most, true);
    // Seen from near one does not notice that a thread could be straighter far away.
    if out.len() <= SMALL {
        let mut other = follow(columns, order, most, false);
        for y in [&mut out, &mut other] {
            (0..4).for_each(|way| straighten(columns, order, most, way % 2 == 1, y));
        }
        if travel(columns, &other) < travel(columns, &out) {
            return other;
        }
    }
    if columns.people > FEW {
        lift(columns, order, &mut out);
    }
    out
}

/// A crowd sinks to the bottom while new threads come in from above. Brings it up again,
/// slowly, so that nobody jumps.
fn lift(columns: &Columns, order: &Order, y: &mut [f32]) {
    const NEAR: usize = 3;
    let n = columns.len();
    let near = |c: usize| c.saturating_sub(NEAR)..(c + NEAR + 1).min(n);
    let top = |c: usize| order.of(c).first().map_or(0.0, |t| y[columns.cell(c, *t as usize)]);
    let tops: Vec<f32> = (0..n).map(top).collect();
    let free: Vec<f32> = (0..n).map(|c| tops[near(c)].iter().copied().fold(f32::MAX, f32::min)).collect();
    for (c, row) in y.chunks_exact_mut(columns.people).enumerate() {
        let free = free[near(c)].iter().sum::<f32>() / near(c).len() as f32;
        row.iter_mut().for_each(|y| *y -= free);
    }
}

/// How far everybody goes up and down altogether; those who are there count most.
fn travel(columns: &Columns, y: &[f32]) -> f32 {
    let steps = y.iter().zip(&y[columns.people..]).zip(&columns.state[columns.people..]);
    let known = steps.filter(|((a, b), _)| !a.is_nan() && !b.is_nan());
    known.map(|((a, b), state)| (b - a).abs() * if *state == State::Away { 0.15 } else { 1.0 }).sum()
}

/// From column to column everybody stays as high as before, and only makes room where
/// something changes.
fn follow(columns: &Columns, order: &Order, most: f32, forward: bool) -> Vec<f32> {
    let (n, people, distances) = (columns.len(), columns.people, distances(columns));
    let mut out = vec![f32::NAN; n * people];
    let mut before = vec![f32::NAN; people];
    let (mut wishes, mut settle) = (vec![], Settle::default());
    for i in 0..n {
        let c = if forward { i } else { n - 1 - i };
        let here = &mut out[c * people..][..people];
        here.copy_from_slice(&before);
        let (row, places) = (order.of(c), order.places(c));
        let mut changed = match (i, forward) {
            (0, _) => 0..row.len(),
            (_, true) => order.changed(c)[1].clone(),
            (_, false) => order.changed(c + 1)[0].clone(),
        };
        if i > 0 {
            let last = if forward { c - 1 } else { c + 1 };
            let states = columns.states(c).iter().zip(columns.states(last));
            let groups = columns.groups(c).iter().zip(columns.groups(last));
            for (t, _) in states.zip(groups).enumerate().filter(|(_, (s, g))| s.0 != s.1 || g.0 != g.1) {
                if !columns.lives(c, t) {
                    here[t] = f32::NAN;
                    continue;
                }
                let at = places[t] as usize;
                let empty = changed.is_empty();
                changed.start = if empty { at } else { changed.start.min(at) };
                changed.end = if empty { at + 1 } else { changed.end.max(at + 1) };
            }
        }
        if changed.is_empty() {
            before.copy_from_slice(here);
            continue;
        }
        let (states, groups) = (columns.states(c), columns.groups(c));
        let part = |i: usize| (states[row[i] as usize], groups[row[i] as usize]);
        let gap = |i: usize| distances.between(part(i - 1), part(i));
        let tied = |i: usize| together(part(i - 1), part(i));
        let (mut from, mut to) = (changed.start.saturating_sub(1), (changed.end + 1).min(row.len()));
        loop {
            while from > 0 && tied(from) {
                from -= 1;
            }
            while to < row.len() && tied(to) {
                to += 1;
            }
            wishes.clear();
            for i in from..to {
                let gap = if i > 0 { gap(i) } else { 0.0 };
                let at = match here[row[i] as usize] {
                    y if y.is_nan() => wishes.last().map_or(y, |w: &Wish| w.at + gap),
                    y => y,
                };
                let weight = weight(part(i).0);
                wishes.push(Wish { at, gap, weight, tied: i > from && tied(i) });
            }
            come_in(&mut wishes, if people > FEW { 0.0 } else { most });
            settle.settle(&wishes, most);
            // Pushes those outside as well: once more with them.
            let y = |i: usize| here[row[i] as usize];
            let above = from > 0 && settle.out[0] - y(from - 1) < gap(from) - 0.01;
            let below = to < row.len() && y(to) - settle.out[to - from - 1] < gap(to) - 0.01;
            if !above && !below {
                break;
            }
            let more = (to - from).max(4);
            from = if above { from.saturating_sub(more) } else { from };
            to = if below { (to + more).min(row.len()) } else { to };
        }
        for (t, y) in row[from..to].iter().zip(&settle.out) {
            here[*t as usize] = *y;
        }
        before.copy_from_slice(here);
    }
    out
}

/// Goes through all columns once and brings everybody closer to the height before and after.
fn straighten(columns: &Columns, order: &Order, most: f32, forward: bool, out: &mut [f32]) {
    let (n, people, distances) = (columns.len(), columns.people, distances(columns));
    let (mut wishes, mut settle) = (vec![], Settle::default());
    for i in 0..n {
        let c = if forward { i } else { n - 1 - i };
        let row = order.of(c);
        wishes.clear();
        let mut above: Option<Part> = None;
        for (at, part) in row.iter().map(|t| c * people + *t as usize).zip(columns.along(c, row)) {
            let near = |there: bool, at: usize| there.then(|| out[at]).filter(|y| !y.is_nan());
            let before = near(c > 0, at.wrapping_sub(people));
            let after = near(c + 1 < n, at + people);
            let wish = match (before, after) {
                (_, Some(after)) if part.0 == State::Named => after,
                // In the middle of its neighbours and itself it moves least.
                (Some(a), Some(b)) => out[at].max(a.min(b)).min(a.max(b)),
                (one, other) => one.or(other).unwrap_or(out[at]),
            };
            wishes.push(Wish {
                at: wish,
                gap: above.map_or(0.0, |above| distances.between(above, part)),
                weight: weight(part.0),
                tied: above.is_some_and(|above| together(above, part)),
            });
            above = Some(part);
        }
        settle.settle(&wishes, most);
        for (t, y) in row.iter().zip(&settle.out) {
            out[c * people + *t as usize] = *y;
        }
    }
}

/// Whoever is new above all others wants to be close to them, and in the middle if there is
/// nobody yet.
fn come_in(wishes: &mut [Wish], most: f32) {
    let new = wishes.iter().take_while(|w| w.at.is_nan()).count();
    let long = |list: &[Wish]| list.iter().skip(1).map(|w| w.gap).sum::<f32>();
    let mut at = match wishes.get(new) {
        Some(next) => next.at - long(&wishes[..=new]),
        None => ((most - long(wishes)) / 2.0).max(0.0),
    };
    for (i, w) in wishes[..new].iter_mut().enumerate() {
        at += if i > 0 { w.gap } else { 0.0 };
        w.at = at;
    }
}

/// Where something wants to be.
#[derive(Clone, Copy, Debug)]
pub struct Wish {
    pub at: f32,
    /// The least distance to the one before it.
    pub gap: f32,
    /// The heavier it is, the less it gives way.
    pub weight: f32,
    /// Stays at exactly this distance.
    pub tied: bool,
}

/// Puts things below each other as close as possible to where they want to be.
#[derive(Default)]
pub struct Settle {
    pub out: Vec<f32>,
    blocks: Vec<Block>,
}

/// Neighbours that push each other or are tied: the sums of wishes and weights.
#[derive(Clone, Copy)]
struct Block {
    sum: f32,
    weight: f32,
    count: usize,
}
impl Block {
    fn with(self, other: Self) -> Self {
        Self {
            sum: self.sum + other.sum,
            weight: self.weight + other.weight,
            count: self.count + other.count,
        }
    }
    fn at(&self) -> f32 {
        self.sum / self.weight
    }
    fn is_below(&self, other: &Self) -> bool {
        self.sum * other.weight > other.sum * self.weight
    }
}

impl Settle {
    /// All stay within `most`; if there is not enough room, they come closer.
    pub fn settle(&mut self, wishes: &[Wish], most: f32) {
        self.out.clear();
        self.blocks.clear();
        let long: f32 = wishes.iter().skip(1).map(|w| w.gap).sum();
        let tight = if long > most { most / long } else { 1.0 };
        let mut offset = 0.0;
        for (i, w) in wishes.iter().enumerate() {
            offset += if i > 0 { w.gap * tight } else { 0.0 };
            self.out.push(offset);
            let mut block = Block { sum: (w.at - offset) * w.weight, weight: w.weight, count: 1 };
            if w.tied
                && let Some(last) = self.blocks.pop()
            {
                block = last.with(block);
            }
            self.blocks.push(block);
            // The next one may still pull at this block.
            if !wishes.get(i + 1).is_some_and(|w| w.tied) {
                while let [.., a, b] = self.blocks[..]
                    && a.is_below(&b)
                {
                    self.blocks.truncate(self.blocks.len() - 2);
                    self.blocks.push(a.with(b));
                }
            }
        }
        let mut at = 0;
        for block in &self.blocks {
            let y = block.at().clamp(0.0, (most - offset).max(0.0));
            for _ in 0..block.count {
                self.out[at] += y;
                at += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::order::tests::columns, *};

    #[test]
    fn things_stay_where_they_want_if_there_is_room() {
        let mut s = Settle::default();
        let mut settle = |list: &[(f32, f32)], gap, tied| {
            let wish = |(at, weight): &(f32, f32)| Wish { at: *at, gap, weight: *weight, tied };
            s.settle(&list.iter().map(wish).collect::<Vec<_>>(), 100.0);
            s.out.clone()
        };
        assert_eq!(settle(&[(5.0, 1.0), (30.0, 1.0), (80.0, 1.0)], 10.0, false), [5.0, 30.0, 80.0]);
        assert_eq!(settle(&[(50.0, 1.0), (50.0, 1.0)], 10.0, false), [45.0, 55.0]);
        assert_eq!(settle(&[(50.0, 3.0), (50.0, 1.0)], 10.0, false), [47.5, 57.5], "the heavy one stays");
        assert_eq!(settle(&[(20.0, 1.0), (60.0, 1.0)], 10.0, true), [35.0, 45.0], "tied");
        assert_eq!(settle(&[(99.0, 1.0), (99.0, 1.0), (0.0, 1.0)], 10.0, false), [56.0, 66.0, 76.0]);
        assert_eq!(settle(&[(0.0, 1.0); 3], 80.0, false), [0.0, 50.0, 100.0], "closer without room");
    }

    #[test]
    fn who_meets_lies_side_by_side_and_nobody_in_one_place() {
        let columns = columns(&[&[0, 4, 9], &[1, 3], &[0, 5, 9], &[2, 3, 7], &[2, 4, 5]], 10);
        let order = Order::new(&columns);
        let most = needed(&columns, &order);
        let y = heights(&columns, &order, most);
        for c in 0..columns.len() {
            for pair in order.of(c).windows(2) {
                let [a, b] = [pair[0], pair[1]].map(usize::from);
                let gap = y[columns.cell(c, b)] - y[columns.cell(c, a)];
                assert!(gap >= ROOMY.away - 0.01, "column {c}: {gap}");
                if columns.group(c, a) != ALONE && columns.group(c, a) == columns.group(c, b) {
                    assert!((gap - ROOMY.together).abs() < 0.01, "column {c}: {gap}");
                }
            }
        }
        assert!(y.iter().all(|y| y.is_nan() || (-0.01..=most + 0.01).contains(y)));
    }

    #[test]
    fn a_thread_nobody_disturbs_is_a_straight_line() {
        let all: Vec<u32> = (0..12).collect();
        let columns = columns(&[&all, &[0, 3, 6, 9], &[1, 11]], 12);
        let order = Order::new(&columns);
        let y = heights(&columns, &order, needed(&columns, &order) + 40.0);
        let first: Vec<_> = (0..12).map(|c| y[columns.cell(c, 0)]).collect();
        let moved: f32 = first.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
        assert!(moved < 20.0, "{first:?}");
        assert!(y[columns.cell(11, 1)].is_nan(), "nothing after the last appearance");
    }
}
