//! "Tidy up": gives everybody on the chart a good place.
//!
//! People stand on rows. Forces between them find the rough picture; a search with a fixed
//! seed then swaps and shifts people until few lines cross or run through somebody. Where
//! people stood before does not matter, so the same chart always gives the same picture.

use crate::i18n::{msg, tr_in};
use eframe::egui::{Pos2, Vec2, pos2, vec2};
use loom_core::{Book, Language, Relation, RelationKind, SheetId, lang};
use std::collections::BTreeMap;

/// Distance of two people on a row and of two rows. Names and labels fit between them.
pub const COLUMN: f32 = 230.0;
pub const ROW: f32 = 160.0;
/// People may stand between two people of the next row.
const HALF: f32 = COLUMN / 2.0;

/// What a relation means for the places of its two people.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Bond {
    Above,
    Beside,
    Free,
}
/// Two people by index.
type Tie = (usize, usize, Bond);

/// The new place of everybody on the chart.
pub fn places(book: &Book) -> BTreeMap<SheetId, [f32; 2]> {
    let mut people: Vec<_> = book.chart.nodes.iter().map(|n| n.sheet).collect();
    people.sort();
    people.dedup();
    let index = |s: SheetId| people.binary_search(&s).ok();
    let mut relations: Vec<&Relation> = book.chart.relations.iter().collect();
    relations.sort_by_key(|r| r.id);
    let ties: Vec<Tie> = relations
        .into_iter()
        .filter_map(|r| Some((index(r.from)?, index(r.to)?, bond(book.language, r))))
        .filter(|(a, b, _)| a != b)
        .collect();
    let at = arrange(people.len(), &ties);
    people.into_iter().zip(at).map(|(s, p)| (s, [p.x, p.y])).collect()
}

/// Parents and leaders stand above. Sisters, brothers and couples stand side by side.
fn bond(language: Language, r: &Relation) -> Bond {
    match r.kind {
        RelationKind::Command => Bond::Above,
        RelationKind::Family => {
            if same_level(language, &r.label) {
                Bond::Beside
            } else {
                Bond::Above
            }
        }
        _ => Bond::Free,
    }
}

/// Whether a label calls two relatives sisters, twins, a couple …, in English, Turkish or the
/// language of the book.
fn same_level(language: Language, label: &str) -> bool {
    const ENGLISH: &str = msg!(
        "sister sisters brother brothers sibling siblings twin twins cousin cousins wife husband spouse \
         spouses married couple##labels of relatives who stand side by side in a family tree, with \
         spaces between them, all common forms"
    );
    const TURKISH: &str =
        "kardeş kardeşi kardeşler ablası abisi ikizi ikizler kuzen kuzenler eşi karısı evli";
    let label = lang::lower(language, label);
    let own = lang::lower(language, tr_in(language, ENGLISH));
    let english = ENGLISH.split("##").next().unwrap_or_default();
    // The sign that joins consonants in Hindi is no letter, but part of the word.
    let words: Vec<&str> = label.split(|c: char| !c.is_alphabetic() && c != '\u{94d}').collect();
    [english, TURKISH, &own].iter().flat_map(|all| all.split_whitespace()).any(|w| {
        // Japanese and Chinese have no spaces.
        words.contains(&w) || !language.spaced() && label.contains(w)
    })
}

/// Whether tidying puts the first of the two above the second.
pub fn stands_above(language: Language, r: &Relation) -> bool {
    bond(language, r) == Bond::Above
}

fn arrange(count: usize, ties: &[Tie]) -> Vec<Pos2> {
    let mut out = vec![Pos2::ZERO; count];
    let mut groups = groups(count, ties);
    // The biggest circle of people first, people without any tie together at the end.
    groups.sort_by_key(|g| (std::cmp::Reverse(g.len()), g[0]));
    let alone: Vec<usize> = groups.iter().filter(|g| g.len() == 1).map(|g| g[0]).collect();
    groups.retain(|g| g.len() > 1);
    let mut blocks: Vec<Vec<(usize, Pos2)>> = groups
        .iter()
        .map(|g| {
            let inner = |i: usize| g.binary_search(&i).ok();
            let ties: Vec<Tie> = ties.iter().filter_map(|t| Some((inner(t.0)?, inner(t.1)?, t.2))).collect();
            g.iter().copied().zip(circle(g.len(), &ties)).collect()
        })
        .collect();
    let columns = ((alone.len() as f32 * 1.8).sqrt().ceil() as usize).max(1);
    let grid =
        |(n, i): (usize, &usize)| (*i, pos2((n % columns) as f32 * COLUMN, (n / columns) as f32 * ROW));
    blocks.push(alone.iter().enumerate().map(grid).collect());
    blocks.retain(|b| !b.is_empty());
    for (i, p) in pack(blocks) {
        out[i] = p;
    }
    let (min, max) = bounds(&out);
    let middle = (min.to_vec2() + max.to_vec2()) / 2.0;
    out.iter_mut().for_each(|p| *p -= middle);
    out
}

/// People who are tied together, directly or through others. Each group is sorted.
fn groups(count: usize, ties: &[Tie]) -> Vec<Vec<usize>> {
    let mut group: Vec<usize> = (0..count).collect();
    for (a, b, _) in ties {
        let (a, b) = (group[*a], group[*b]);
        group.iter_mut().filter(|g| **g == a.max(b)).for_each(|g| *g = a.min(b));
    }
    let mut out: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, g) in group.into_iter().enumerate() {
        out.entry(g).or_default().push(i);
    }
    out.into_values().collect()
}

fn bounds(points: &[Pos2]) -> (Pos2, Pos2) {
    let min = points.iter().copied().reduce(|a, b| a.min(b)).unwrap_or_default();
    let max = points.iter().copied().reduce(|a, b| a.max(b)).unwrap_or_default();
    (min, max)
}

/// Sets blocks of people beside and below each other, so that they fill a window well.
fn pack(blocks: Vec<Vec<(usize, Pos2)>>) -> Vec<(usize, Pos2)> {
    let sizes: Vec<(Pos2, Vec2)> = blocks
        .iter()
        .map(|b| {
            let (min, max) = bounds(&b.iter().map(|p| p.1).collect::<Vec<_>>());
            (min, max - min + vec2(COLUMN, ROW))
        })
        .collect();
    // Where the blocks go when a line of them has this much room, and how big all of it is.
    let lines = |room: f32| {
        let (mut corners, mut at, mut height, mut width) = (vec![], Vec2::ZERO, 0.0f32, 0.0f32);
        for (_, size) in &sizes {
            if at.x > 0.0 && at.x + size.x > room {
                at = vec2(0.0, at.y + height);
                height = 0.0;
            }
            corners.push(at);
            at.x += size.x;
            height = height.max(size.y);
            width = width.max(at.x);
        }
        (corners, width.max((at.y + height) * 1.8))
    };
    let all: f32 = sizes.iter().map(|s| s.1.x).sum();
    let rooms = (1..=(all / HALF).ceil() as usize).map(|n| n as f32 * HALF);
    let best = rooms.map(lines).min_by(|a, b| a.1.total_cmp(&b.1));
    let corners = best.map(|b| b.0).unwrap_or_default();
    let moved = blocks.into_iter().zip(&sizes).zip(corners);
    moved
        .flat_map(|((b, (min, _)), at)| b.into_iter().map(move |(i, p)| (i, p - min.to_vec2() + at)))
        .collect()
}

/// Places for people who are all tied together.
fn circle(count: usize, ties: &[Tie]) -> Vec<Pos2> {
    let start = seats(&forces(count, ties));
    let search = |seed: u64| {
        let mut s = Search { at: start.clone(), ties, random: Random(0x9E37_79B9 * seed) };
        s.run();
        let all: Vec<usize> = (0..count).collect();
        (s.cost(&all), s.at)
    };
    // Side by side, so that a big chart is ready in a moment.
    let found: Vec<(f32, Vec<Cell>)> = std::thread::scope(|scope| {
        let tries = [1, 2, 3].map(|seed| scope.spawn(move || search(seed)));
        tries.into_iter().filter_map(|t| t.join().ok()).collect()
    });
    let best = found.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map_or(start, |b| b.1);
    best.into_iter().map(Cell::pos).collect()
}

/// Ties pull, people push each other away, and ranks pull to their level.
fn forces(count: usize, ties: &[Tie]) -> Vec<Pos2> {
    const ROUNDS: usize = 250;
    let mut at: Vec<Pos2> = (0..count)
        .map(|i| {
            let (angle, r) = (i as f32 * 2.4, (i as f32 + 0.5).sqrt() * COLUMN * 0.6);
            pos2(angle.cos() * r * 1.4, angle.sin() * r)
        })
        .collect();
    for round in 0..ROUNDS {
        let mut push = vec![Vec2::ZERO; count];
        for a in 0..count {
            for b in 0..a {
                let d = at[a] - at[b];
                let f = d * (COLUMN * COLUMN / d.length_sq().max(100.0));
                push[a] += f;
                push[b] -= f;
            }
        }
        for (a, b, bond) in ties {
            let d = at[*b] - at[*a];
            let mut f = d * (d.length() / COLUMN);
            match bond {
                Bond::Above => f.y = (d.y - ROW) * 3.0,
                Bond::Beside => f.y = d.y * 3.0,
                Bond::Free => {}
            }
            push[*a] += f;
            push[*b] -= f;
        }
        let step = COLUMN * 0.5 * (1.0 - round as f32 / ROUNDS as f32);
        for (p, f) in at.iter_mut().zip(push) {
            *p += f * 0.1 * (step / (f.length() * 0.1).max(step));
        }
    }
    at
}

/// A place on the rows; columns are half as wide as a person needs.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Cell {
    row: i32,
    half: i32,
}
impl Cell {
    fn pos(self) -> Pos2 {
        pos2(self.half as f32 * HALF, self.row as f32 * ROW)
    }
    fn clashes(self, other: Cell) -> bool {
        self.row == other.row && (self.half - other.half).abs() < 2
    }
}

/// The nearest free cell for everybody.
fn seats(rough: &[Pos2]) -> Vec<Cell> {
    let mut out: Vec<Cell> = vec![];
    for p in rough {
        let near = Cell { row: (p.y / ROW).round() as i32, half: (p.x / HALF).round() as i32 };
        let free = (0..).find_map(|ring: i32| {
            let cells = (-ring..=ring).flat_map(|r| (-ring..=ring).map(move |h| (r, h)));
            cells
                .filter(|(r, h)| r.abs().max(h.abs()) == ring)
                .map(|(r, h)| Cell { row: near.row + r, half: near.half + h })
                .find(|c| out.iter().all(|o| !c.clashes(*o)))
        });
        out.extend(free);
    }
    out
}

/// xorshift: the same numbers every time.
struct Random(u64);
impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 33) as usize) % n.max(1)
    }
    /// From `-n` to `n`.
    fn around(&mut self, n: i32) -> i32 {
        self.below(2 * n as usize + 1) as i32 - n
    }
}

struct Search<'a> {
    at: Vec<Cell>,
    ties: &'a [Tie],
    random: Random,
}
impl Search<'_> {
    fn run(&mut self) {
        let count = self.at.len();
        let rounds = (count * 600).min(20_000);
        for round in 0..rounds {
            let left = 1.0 - round as f32 / rounds as f32;
            let heat = 6.0 * left * left + 0.01;
            let Some(moves) = self.propose(left) else { continue };
            let who: Vec<usize> = moves.iter().map(|m| m.0).collect();
            let before = self.cost(&who);
            let old: Vec<Cell> = who.iter().map(|i| self.at[*i]).collect();
            moves.iter().for_each(|(i, c)| self.at[*i] = *c);
            let worse = self.cost(&who) - before;
            let chance = self.random.below(10_000) as f32 / 10_000.0;
            if worse > 0.0 && chance >= (-worse / heat).exp() {
                who.iter().zip(old).for_each(|(i, c)| self.at[*i] = c);
            }
        }
    }

    /// Somebody changes places, moves closer to the others, or shifts with those who are
    /// tied to nobody else.
    fn propose(&mut self, left: f32) -> Option<Vec<(usize, Cell)>> {
        let i = self.random.below(self.at.len());
        let reach = 1 + (left * 4.0) as i32;
        let free = |s: &Self, who: &[usize], c: Cell| {
            s.at.iter().enumerate().all(|(o, at)| who.contains(&o) || !c.clashes(*at))
        };
        match self.random.below(10) {
            0..3 => {
                let j = self.random.below(self.at.len());
                (i != j).then(|| vec![(i, self.at[j]), (j, self.at[i])])
            }
            3..5 => {
                let mut who = vec![i];
                for j in self.friends(i) {
                    if !who.contains(&j) && self.friends(j).all(|f| f == i) {
                        who.push(j);
                    }
                }
                let (row, half) = (self.random.around(1), self.random.around(reach));
                let to = |c: Cell| Cell { row: c.row + row, half: c.half + half };
                let moves: Vec<_> = who.iter().map(|w| (*w, to(self.at[*w]))).collect();
                moves.iter().all(|m| free(self, &who, m.1)).then_some(moves)
            }
            pick => {
                let near = if pick < 8 {
                    let friends: Vec<Cell> = self.friends(i).map(|f| self.at[f]).collect();
                    let n = friends.len().max(1) as i32;
                    Cell {
                        row: friends.iter().map(|c| c.row).sum::<i32>() / n,
                        half: friends.iter().map(|c| c.half).sum::<i32>() / n,
                    }
                } else {
                    self.at[i]
                };
                let c = Cell {
                    row: near.row + self.random.around(reach.min(2)),
                    half: near.half + self.random.around(reach),
                };
                free(self, &[i], c).then(|| vec![(i, c)])
            }
        }
    }
    fn friends(&self, i: usize) -> impl Iterator<Item = usize> {
        self.ties.iter().filter_map(move |(a, b, _)| match i {
            _ if *a == i => Some(*b),
            _ if *b == i => Some(*a),
            _ => None,
        })
    }

    /// Prefers a picture as wide as a window over a tall one.
    fn spread(&self) -> f32 {
        let n = self.at.len() as f32;
        let bend = |v: fn(&Cell) -> f32| {
            let middle = self.at.iter().map(v).sum::<f32>() / n;
            self.at.iter().map(|c| (v(c) - middle).powi(2)).sum::<f32>()
        };
        bend(|c| c.row as f32) + 0.02 * bend(|c| c.half as f32)
    }

    /// How bad everything is that has to do with these people.
    fn cost(&self, who: &[usize]) -> f32 {
        let line = |t: &Tie| (self.at[t.0].pos(), self.at[t.1].pos());
        let touched = |t: &Tie| who.contains(&t.0) || who.contains(&t.1);
        let mut cost = self.spread();
        for (n, tie) in self.ties.iter().enumerate() {
            let (a, b) = line(tie);
            let through = |i: usize| i != tie.0 && i != tie.1 && near_line(self.at[i].pos(), a, b);
            if !touched(tie) {
                cost += 5.0 * who.iter().filter(|i| through(**i)).count() as f32;
                continue;
            }
            let length = vec2(b.x - a.x, (b.y - a.y) * 1.25).length() / COLUMN;
            cost += length + 0.2 * length * length;
            let down = (self.at[tie.1].row - self.at[tie.0].row) as f32;
            cost += match tie.2 {
                Bond::Above if down < 1.0 => 25.0 * (1.0 - down),
                Bond::Above => 2.0 * (down - 1.0),
                Bond::Beside => 15.0 * down.abs(),
                Bond::Free => 0.0,
            };
            cost += 5.0 * (0..self.at.len()).filter(|i| through(*i)).count() as f32;
            for (m, other) in self.ties.iter().enumerate() {
                if m == n || (m < n && touched(other)) {
                    continue;
                }
                let (c, d) = line(other);
                if crosses(a, b, c, d) {
                    cost += 2.5;
                } else if nearly_one(a, b, c, d) {
                    cost += 2.0;
                }
                let apart = (a.to_vec2() + b.to_vec2() - c.to_vec2() - d.to_vec2()) / 2.0;
                if apart.x.abs() < 130.0 && apart.y.abs() < 36.0 {
                    cost += 1.5; // their labels are in each other's way
                }
            }
        }
        cost
    }
}

/// Whether a line runs through the portrait or the name of somebody at `p`.
fn near_line(p: Pos2, a: Pos2, b: Pos2) -> bool {
    let (p, d) = (p + vec2(0.0, 8.0), b - a);
    let t = ((p - a).dot(d) / d.length_sq().max(1.0)).clamp(0.0, 1.0);
    (p - (a + d * t)).length_sq() < 46.0 * 46.0
}

/// Whether two lines cross; meeting at an end does not count.
fn crosses(a: Pos2, b: Pos2, c: Pos2, d: Pos2) -> bool {
    let side = |p: Pos2, q: Pos2, r: Pos2| (q - p).rot90().dot(r - p);
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

/// Whether two lines leave the same person in almost the same direction.
fn nearly_one(a: Pos2, b: Pos2, c: Pos2, d: Pos2) -> bool {
    let (from, to, other) = match () {
        _ if a == c => (a, b, d),
        _ if a == d => (a, b, c),
        _ if b == c => (b, a, d),
        _ if b == d => (b, a, c),
        _ => return false,
    };
    to != other && (to - from).normalized().dot((other - from).normalized()) > 0.95
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Families of three levels with some friends and rivals between them.
    fn many(count: usize) -> Vec<Tie> {
        let mut random = Random(count as u64 + 7);
        let mut ties = vec![];
        for i in 1..count {
            match i % 5 {
                0 => {}
                4 => ties.push((random.below(i), i, Bond::Free)),
                _ => ties.push(((i / 5) * 5, i, Bond::Above)),
            }
            if i % 3 == 0 {
                ties.push((random.below(i), i, Bond::Free));
            }
        }
        ties
    }

    #[test]
    fn nobody_overlaps_and_the_result_is_always_the_same() {
        let check = |count: usize| {
            let ties = many(count);
            let at = arrange(count, &ties);
            assert_eq!(at, arrange(count, &ties));
            for a in 0..count {
                for b in 0..a {
                    let d = at[a] - at[b];
                    let apart = d.x.abs() > COLUMN - 1.0 || d.y.abs() > ROW - 1.0;
                    assert!(apart, "{count} people: {a} and {b} are {d:?} apart");
                }
            }
        };
        std::thread::scope(|s| {
            for count in [0, 1, 2, 5, 12, 25, 60] {
                s.spawn(move || check(count));
            }
        });
    }

    #[test]
    fn parents_and_leaders_stand_above_and_couples_side_by_side() {
        use Bond::*;
        let ties = [(0, 1, Beside), (0, 2, Above), (1, 2, Above), (0, 3, Above), (3, 4, Above), (4, 5, Free)];
        let at = arrange(6, &ties);
        for (a, b, bond) in ties {
            match bond {
                Above => assert!(at[a].y < at[b].y, "{a} above {b}: {at:?}"),
                Beside => assert_eq!(at[a].y, at[b].y),
                Free => {}
            }
        }
        // A circle of command cannot be right, but it must not hang.
        assert_eq!(arrange(3, &[(0, 1, Above), (1, 2, Above), (2, 0, Above)]).len(), 3);
    }

    #[test]
    fn labels_tell_who_stands_side_by_side() {
        let family = |label: &str| Relation {
            id: loom_core::RelationId(1),
            from: SheetId(1),
            to: SheetId(2),
            kind: RelationKind::Family,
            label: label.into(),
            span: Default::default(),
        };
        for (label, wanted) in [
            ("Twin sisters", Bond::Beside),
            ("KARDEŞ", Bond::Beside),
            ("eşi", Bond::Beside),
            ("father", Bond::Above),
            ("", Bond::Above),
        ] {
            assert_eq!(bond(Language::Turkish, &family(label)), wanted, "{label}");
        }
    }
}
