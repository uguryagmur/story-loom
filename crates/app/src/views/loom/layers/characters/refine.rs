//! Makes a good order better: every thread looks for its best way through all others, and every
//! group for its best place in a column.

use super::{
    columns::{ALONE, Columns},
    order::{Order, cost},
};

/// More rounds change little.
const ROUNDS: usize = 2;

pub fn refine(order: &mut Order, columns: &Columns) {
    let mut before = order.crossed(columns);
    let mut router = Router::default();
    for _ in 0..ROUNDS {
        for c in 0..columns.len() {
            place_groups(order, columns, c);
        }
        for who in 0..columns.people {
            router.route(order, columns, who as u16);
        }
        let now = order.crossed(columns);
        if now >= before {
            break;
        }
        before = now;
    }
}

/// Finds the best way for a thread. Keeps its lists for the next one.
#[derive(Default)]
struct Router {
    /// For every gap of every column the cost up to there, and the gap it comes from.
    ways: Vec<(u32, u16)>,
    row: Vec<u16>,
    open: Vec<usize>,
    /// Of every thread in a row: its place in the row before, and what it costs to cross it.
    costs: Vec<(u16, i32)>,
    /// The same costs by the place in the row before.
    before: Vec<i32>,
}

impl Router {
    /// Finds the way with the fewest crossings for one thread while all others stay. It may go
    /// through every gap that does not part a group, and stays with its own.
    fn route(&mut self, order: &mut Order, columns: &Columns, who: u16) {
        const CLOSED: u32 = u32::MAX;
        let life = columns.life[who as usize].clone();
        let wide = columns.people;
        self.ways.clear();
        self.ways.resize(life.len() * wide, (CLOSED, 0));
        for (i, c) in life.clone().enumerate() {
            self.row.clear();
            self.row.extend(order.of(c).iter().filter(|t| **t != who));
            self.open.clear();
            self.open.extend(open_gaps(columns, c, &self.row, who));
            let (done, best) = self.ways.split_at_mut(i * wide);
            if i == 0 {
                self.open.iter().for_each(|gap| best[*gap].0 = 0);
                continue;
            }
            let places = order.places(c - 1);
            let mine = places[who as usize];
            self.costs.clear();
            self.before.clear();
            self.before.resize(wide, 0);
            for t in &self.row {
                let at = match places[*t as usize] {
                    u16::MAX => {
                        self.costs.push((0, 0));
                        continue;
                    }
                    at => at - u16::from(at > mine),
                };
                let cost = cost(columns, c, who, *t) as i32;
                self.costs.push((at, cost));
                self.before[at as usize] = cost;
            }
            // In the highest gap it has crossed everybody it was below before.
            let mut crossed = 0;
            for (from, (sum, _)) in done[(i - 1) * wide..].iter().enumerate() {
                if *sum != CLOSED {
                    let (mut sum, mut gap) = (*sum as i32 + crossed, 0);
                    for to in &self.open {
                        for (at, cost) in &self.costs[gap..*to] {
                            sum += if (*at as usize) < from { -cost } else { *cost };
                        }
                        gap = *to;
                        if (sum as u32) < best[gap].0 {
                            best[gap] = (sum as u32, from as u16);
                        }
                    }
                }
                crossed += self.before[from];
            }
        }
        let Some(last) = life.len().checked_sub(1) else { return };
        let end = &self.ways[last * wide..];
        let Some(mut gap) = (0..wide).min_by_key(|gap| end[*gap].0) else { return };
        for (i, c) in life.enumerate().rev() {
            self.row.clear();
            self.row.extend(order.of(c).iter().filter(|t| **t != who));
            self.row.insert(gap, who);
            order.set(c, &self.row);
            gap = self.ways[i * wide + gap].1 as usize;
        }
    }
}

/// The gaps in a row in which a thread may lie.
fn open_gaps<'a>(
    columns: &'a Columns,
    c: usize,
    row: &'a [u16],
    who: u16,
) -> impl Iterator<Item = usize> + 'a {
    let group = move |at: Option<&u16>| at.map_or(ALONE, |t| columns.group(c, *t as usize));
    let mine = columns.group(c, who as usize);
    let friends = mine != ALONE && row.iter().any(|t| group(Some(t)) == mine);
    (0..=row.len()).filter(move |gap| {
        let (above, below) = (group(gap.checked_sub(1).and_then(|i| row.get(i))), group(row.get(*gap)));
        if friends { above == mine || below == mine } else { above == ALONE || above != below }
    })
}

/// Moves the groups of a column to where they cross the fewest threads on both sides.
fn place_groups(order: &mut Order, columns: &Columns, c: usize) {
    let mut groups: Vec<u16> = order.of(c).iter().map(|t| columns.group(c, *t as usize)).collect();
    groups.sort_unstable();
    groups.dedup();
    for group in groups.into_iter().filter(|g| *g != ALONE) {
        let row = order.of(c).to_vec();
        let (mine, others): (Vec<u16>, Vec<u16>) =
            row.iter().partition(|t| columns.group(c, **t as usize) == group);
        let now = row.iter().position(|t| *t == mine[0]).unwrap_or(0);
        // What it costs that one of the others is above, compared with below.
        let above = |other: u16| {
            let mut sum = 0;
            for t in &mine {
                for (side, at) in [(c.wrapping_sub(1), c), (c + 1, c + 1)] {
                    if side < columns.len()
                        && let Some(above) = order.above(side, other, *t)
                    {
                        let cost = cost(columns, at, other, *t) as i32;
                        sum += if above { -cost } else { cost };
                    }
                }
            }
            sum
        };
        let (mut sum, mut sums) = (0, vec![0]);
        for t in &others {
            sum += above(*t);
            sums.push(sum);
        }
        let open = open_gaps(columns, c, &others, mine[0]);
        let best = open.min_by_key(|gap| (sums[*gap], gap.abs_diff(now)));
        if let Some(best) = best.filter(|b| sums[*b] < sums[now]) {
            order.set(c, &[&others[..best], &mine[..], &others[best..]].concat());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        super::order::tests::{check, columns},
        *,
    };

    #[test]
    fn a_thread_finds_its_way_around_the_others() {
        let columns = columns(&[&[0, 5], &[0, 5], &[0, 5]], 6);
        let mut order = Order::new(&columns);
        let straight = order.of(0).to_vec();
        order.set(3, &[straight[2], straight[0], straight[1]]);
        assert!(order.crossed(&columns) > 0);
        Router::default().route(&mut order, &columns, straight[2]);
        assert_eq!(order.crossed(&columns), 0);
        assert!((1..6).all(|c| order.of(c) == order.of(0)));
    }

    #[test]
    fn a_group_moves_to_where_it_fits_and_stays_together() {
        let columns = columns(&[&[0, 1, 2], &[0, 1, 2], &[0, 2], &[0, 2]], 3);
        let mut order = Order::new(&columns);
        let row = order.of(1).to_vec();
        assert_eq!(order.crossed(&columns), 0);
        let turned = [&row[2..], &row[..2]].concat();
        order.set(1, &turned);
        assert!(order.crossed(&columns) > 0);
        place_groups(&mut order, &columns, 1);
        check(&columns, &order);
        assert_eq!(order.crossed(&columns), 0);
    }
}
