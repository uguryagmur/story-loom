//! Which thread lies above which in every column: groups side by side, few crossings.

use super::{
    columns::{ALONE, Columns, State},
    refine::refine,
};
use std::ops::Range;

const NONE: u16 = u16::MAX;
const WAYS: usize = 3;
const CROWD: usize = 100_000;
/// So much work, in steps of [`refine`], takes a few milliseconds.
const WORK: usize = 600_000;

/// The threads of every column from top to bottom.
#[derive(Clone, PartialEq, Debug)]
pub struct Order {
    people: usize,
    lists: Vec<u16>,
    long: Vec<usize>,
    /// The place of everybody in every column, or [`NONE`].
    places: Vec<u16>,
}

impl Order {
    /// Goes back and forth, each time starting with where the last way ended, and keeps the
    /// best. Then everything that crosses for nothing is taken out.
    pub fn new(columns: &Columns) -> Self {
        let mut best = Self::sweep(columns, true, None);
        // One way is enough for a crowd.
        if columns.group.len() <= CROWD {
            let mut crossed = best.crossed(columns);
            let mut last = best.clone();
            for way in 1..WAYS {
                last = Self::sweep(columns, way % 2 == 0, Some(&last));
                let now = last.crossed(columns);
                if now < crossed {
                    (best, crossed) = (last.clone(), now);
                }
            }
        }
        best.untangle(columns);
        // Only seen from near there is more to do, and there one sees a small part of it.
        if columns.group.len() * columns.people.pow(2) < WORK {
            refine(&mut best, columns);
        }
        best
    }

    pub fn of(&self, column: usize) -> &[u16] {
        &self.lists[column * self.people..][..self.long[column]]
    }
    pub fn places(&self, column: usize) -> &[u16] {
        &self.places[column * self.people..][..self.people]
    }
    /// Gives a column another order of the same threads.
    pub fn set(&mut self, column: usize, row: &[u16]) {
        self.lists[column * self.people..][..row.len()].copy_from_slice(row);
        let places = &mut self.places[column * self.people..][..self.people];
        for (at, t) in row.iter().enumerate() {
            places[*t as usize] = at as u16;
        }
    }

    /// Every column takes the order of the one before and only brings groups together.
    fn sweep(columns: &Columns, forward: bool, last: Option<&Self>) -> Self {
        let (n, people) = (columns.len(), columns.people);
        let cells = n * people;
        let mut out = Self { people, lists: vec![0; cells], long: vec![0; n], places: vec![NONE; cells] };
        let (mut starts, mut ends) = (vec![vec![]; n], vec![false; n]);
        for (t, life) in columns.life.iter().enumerate().filter(|l| !l.1.is_empty()) {
            starts[if forward { life.start } else { life.end - 1 }].push(t as u16);
            // One column after the last, if there is one.
            let end = if forward { life.end } else { life.start.wrapping_sub(1) };
            ends.get_mut(end).into_iter().for_each(|end| *end = true);
        }
        let mut row: Vec<u16> = match last {
            Some(last) => last.of(if forward { 0 } else { n.saturating_sub(1) }).to_vec(),
            None => vec![],
        };
        let mut gather = Gather::new(people);
        for i in 0..n {
            let c = if forward { i } else { n - 1 - i };
            if ends[c] {
                row.retain(|t| columns.lives(c, *t as usize));
            }
            for t in &starts[c] {
                if !row.contains(t) {
                    let at = beside_friends(columns, &row, *t, forward);
                    row.insert(at, *t);
                }
            }
            let ahead = if forward { c + 1 } else { c.wrapping_sub(1) };
            let ahead = last.filter(|_| ahead < n).map(|l| l.places(ahead));
            gather.gather(columns, c, &mut row, ahead);
            out.long[c] = row.len();
            out.set(c, &row);
        }
        out
    }

    /// Every crossing counts, and more if somebody who is there crosses.
    pub fn crossed(&self, columns: &Columns) -> u32 {
        self.count(|c, a, b| cost(columns, c, a, b))
    }
    /// The sum of `value` for all pairs that cross between neighbouring columns.
    fn count(&self, value: impl Fn(usize, u16, u16) -> u32) -> u32 {
        let (mut sum, mut seen) = (0, vec![]);
        for c in 1..self.long.len() {
            let places = self.places(c);
            seen.clear();
            for t in &self.of(c - 1)[self.changed(c)[0].clone()] {
                let place = places[*t as usize];
                if place != NONE {
                    let at = seen.iter().rposition(|(p, _)| *p < place).map_or(0, |i| i + 1);
                    sum += seen[at..].iter().map(|(_, other)| value(c, *t, *other)).sum::<u32>();
                    seen.insert(at, (place, *t));
                }
            }
        }
        sum
    }

    /// Where the rows before and of a column differ: nothing crosses above and below that.
    pub fn changed(&self, c: usize) -> [Range<usize>; 2] {
        let (a, b) = (self.of(c - 1), self.of(c));
        let top = a.iter().zip(b).take_while(|(a, b)| a == b).count();
        let (rest, other) = (&a[top..], &b[top..]);
        let bottom = rest.iter().rev().zip(other.iter().rev()).take_while(|(a, b)| a == b).count();
        [top..a.len() - bottom, top..b.len() - bottom]
    }

    /// Two that cross and meet again as neighbours without need stay as they were.
    fn untangle(&mut self, columns: &Columns) {
        for c in 1..self.long.len() {
            let [before, here] = self.changed(c);
            for i in here.start + 1..here.end {
                let (a, b) = (self.of(c)[i - 1], self.of(c)[i]);
                if self.above(c - 1, b, a) == Some(true) {
                    self.uncross(columns, c, a, b, true);
                }
            }
            for i in before.start + 1..before.end {
                let (a, b) = (self.of(c - 1)[i - 1], self.of(c - 1)[i]);
                if self.above(c, b, a) == Some(true) {
                    self.uncross(columns, c - 1, a, b, false);
                }
            }
        }
    }
    /// Whether `a` is above `b`, if both are there.
    pub fn above(&self, column: usize, a: u16, b: u16) -> Option<bool> {
        let [a, b] = [a, b].map(|t| self.places(column)[t as usize]);
        (a != NONE && b != NONE).then_some(a < b)
    }
    /// Swaps two neighbours from a column on until they cross again or one of them ends.
    fn uncross(&mut self, columns: &Columns, from: usize, a: u16, b: u16, forward: bool) {
        let [x, y] = [a, b].map(usize::from);
        let (mut c, mut run) = (from, vec![]);
        loop {
            if self.above(c, a, b) != Some(true) {
                break;
            }
            let places = self.places(c);
            if places[x] + 1 != places[y] || columns.group(c, x) != columns.group(c, y) {
                return;
            }
            run.push(c);
            c = if forward { c + 1 } else { c.wrapping_sub(1) };
            if c >= columns.len() {
                break;
            }
        }
        for c in run {
            let (row, at) = (c * self.people, self.places(c)[x] as usize);
            self.lists.swap(row + at, row + at + 1);
            self.places.swap(row + x, row + y);
        }
    }
}

/// How much it disturbs if two threads cross just before a column: pale ones the least.
pub fn cost(columns: &Columns, c: usize, a: u16, b: u16) -> u32 {
    let clear = |t: u16| u32::from(columns.state[columns.cell(c, t as usize)] != State::Away);
    1 + 2 * (clear(a) + clear(b))
}

/// Where somebody new comes in: below those met first, or at the bottom.
fn beside_friends(columns: &Columns, row: &[u16], t: u16, forward: bool) -> usize {
    let t = t as usize;
    let seen = &columns.seen[t];
    let c = if forward { seen.start } else { seen.end - 1 };
    let group = columns.group(c, t);
    let friends: Vec<_> = (0..row.len()).filter(|i| columns.group(c, row[*i] as usize) == group).collect();
    friends.get(friends.len() / 2).map_or(row.len(), |i| i + 1)
}

/// Brings the members of every group to the one in their middle: that crosses the fewest of
/// the threads between them.
struct Gather {
    members: Vec<Vec<u16>>,
    groups: Vec<u16>,
    old: Vec<u16>,
}

impl Gather {
    fn new(people: usize) -> Self {
        Self { members: vec![vec![]; people], groups: vec![], old: vec![] }
    }
    fn gather(&mut self, columns: &Columns, c: usize, row: &mut [u16], ahead: Option<&[u16]>) {
        let group = columns.groups(c);
        // From the first to the last member of any group; outside of that nothing moves.
        let mut span = 0..0;
        for (at, t) in row.iter().enumerate() {
            let g = group[*t as usize];
            if g != ALONE {
                if self.members[g as usize].is_empty() {
                    self.groups.push(g);
                }
                self.members[g as usize].push(*t);
                span = if span.is_empty() { at } else { span.start }..at + 1;
            }
        }
        // Who was there just before, or is right after, stays; others come from far.
        let weight = |t: u16| {
            let there = |c: usize| {
                c < columns.len() && !matches!(columns.states(c)[t as usize], State::Away | State::Named)
            };
            1 + 3 * (usize::from(there(c.wrapping_sub(1))) + usize::from(there(c + 1)))
        };
        if self.groups.iter().any(|g| self.members[*g as usize].len() > 1) {
            self.old.clear();
            self.old.extend(&row[span.clone()]);
            let mut next = span.start;
            for t in &self.old {
                let g = group[*t as usize];
                let one = [*t];
                let list = match self.members.get(g as usize) {
                    None => &one[..],
                    Some(members) if *t == middle(members, &self.old, ahead, weight) => members,
                    Some(_) => continue,
                };
                row[next..next + list.len()].copy_from_slice(list);
                next += list.len();
            }
        }
        self.groups.drain(..).for_each(|g| self.members[g as usize].clear());
    }
}

/// The member that the others come to: half of their weight is above it, half below. Of two in
/// the middle, the one that leaves the threads between them on the side where they are needed
/// next.
fn middle(members: &[u16], row: &[u16], ahead: Option<&[u16]>, weight: impl Fn(u16) -> usize) -> u16 {
    let all: usize = members.iter().map(|t| weight(*t)).sum();
    let (mut at, mut above) = (0, weight(members[0]));
    while above * 2 < all {
        at += 1;
        above += weight(members[at]);
    }
    let high = members[at];
    if above * 2 > all {
        return high;
    }
    let low = members[at + 1];
    let Some(ahead) = ahead else { return high };
    let place = |t: &u16| ahead[*t as usize];
    let level = members.iter().map(place).filter(|p| *p != NONE).min().unwrap_or(0);
    let between = row.iter().skip_while(|t| **t != high).skip(1).take_while(|t| **t != low);
    let up = between.filter(|t| place(t) != NONE).fold(0, |up, t| up + if place(t) < level { 1 } else { -1 });
    if up > 0 { low } else { high }
}

#[cfg(test)]
pub mod tests {
    use super::{super::columns::Casts, *};

    pub fn columns(threads: &[&[u32]], scenes: usize) -> Columns {
        Columns::new((0..scenes).map(|i| i..i + 1).collect(), &Casts::new(threads, scenes), threads.len())
    }
    fn crossings_of(order: &Order) -> u32 {
        order.count(|_, _, _| 1)
    }
    /// Whoever is in a scene lies side by side with the others, and everybody is there once.
    pub fn check(columns: &Columns, order: &Order) {
        for c in 0..columns.len() {
            let row = order.of(c);
            let mut sorted = row.to_vec();
            sorted.sort_unstable();
            let alive: Vec<_> =
                (0..columns.people as u16).filter(|t| columns.lives(c, *t as usize)).collect();
            assert_eq!(sorted, alive, "column {c}");
            let groups: Vec<_> = row.iter().map(|t| columns.group(c, *t as usize)).collect();
            for g in groups.iter().filter(|g| **g != ALONE) {
                let first = groups.iter().position(|x| x == g).unwrap();
                let last = groups.iter().rposition(|x| x == g).unwrap();
                assert!(groups[first..=last].iter().all(|x| x == g), "column {c}: {groups:?}");
            }
        }
    }

    #[test]
    fn known_examples_cross_as_little_as_possible() {
        let crossings = |threads: &[&[u32]], n| {
            let columns = columns(threads, n);
            let order = Order::new(&columns);
            check(&columns, &order);
            crossings_of(&order)
        };
        // Two pairs that never mix, given in the worst order.
        assert_eq!(crossings(&[&[0, 2, 4], &[1, 3, 5], &[0, 2, 4], &[1, 3, 5]], 6), 0);
        // The middle one goes back and forth between two others.
        assert_eq!(crossings(&[&[0, 2, 4], &[0, 1, 2, 3, 4], &[1, 3]], 5), 0);
        // Three that meet in pairs: the first has to leave the middle, over one of the others.
        assert_eq!(crossings(&[&[0, 1, 3], &[0, 2, 3], &[1, 2, 3]], 4), 1);
    }

    #[test]
    fn crossings_are_counted() {
        let columns = columns(&[&[0, 1], &[0, 1], &[0, 1]], 2);
        let mut order = Order::new(&columns);
        assert_eq!(crossings_of(&order), 0);
        order.lists[3..].reverse();
        order.places[3..].reverse();
        assert_eq!(crossings_of(&order), 3);
    }

    #[test]
    fn crossing_twice_for_nothing_is_taken_out() {
        let columns = columns(&[&[0, 5], &[0, 5]], 6);
        let mut order = Order::new(&columns);
        for c in 2..4 {
            order.lists[c * 2..][..2].reverse();
            order.places[c * 2..][..2].reverse();
        }
        assert_eq!(crossings_of(&order), 2);
        order.untangle(&columns);
        assert_eq!(crossings_of(&order), 0);
        check(&columns, &order);
    }
}
