//! Total-fit line breaking after Knuth and Plass: the breaks of a paragraph are chosen together,
//! so that no line is much looser or tighter than the others.

#[derive(Clone, Copy, Debug)]
pub enum Item {
    Box {
        width: f32,
        stretch: f32,
        shrink: f32,
        /// What may stand out into the margin if a line starts or ends here. The first line of
        /// a paragraph starts at its place.
        hang: (f32, f32),
    },
    Space {
        width: f32,
        stretch: f32,
        shrink: f32,
        breaks: bool,
    },
    /// A place inside a word. `width` is what a break adds, the hyphen.
    Cut {
        width: f32,
        hyphen: bool,
        /// Only for words that are wider than a line.
        emergency: bool,
    },
    /// Where the format changes inside a word. A line ends here only if there is no other way, and
    /// so it is with spaces that do not break.
    Seam,
    /// The line ends here in any case.
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    Justify,
    Ragged,
    /// Ragged, and the last line should be as long as the others.
    Balance,
}

/// The room for a paragraph; the first lines may be shorter.
#[derive(Clone, Debug, Default)]
pub struct Room {
    pub width: f32,
    pub insets: Vec<f32>,
}

impl Room {
    pub fn inset(&self, line: usize) -> f32 {
        self.insets.get(line).copied().unwrap_or(0.0)
    }
    pub fn line(&self, line: usize) -> f32 {
        self.width - self.inset(line)
    }
    pub fn narrowest(&self) -> f32 {
        self.insets.iter().fold(self.width, |w, i| w.min(self.width - i))
    }
}

struct Node {
    /// Index of the first item of the next line.
    start: usize,
    line: usize,
    fit: u8,
    hyphen: bool,
    total: f64,
    prev: usize,
}

struct Pass {
    hyphens: bool,
    /// How far a line may be stretched, as a multiple of its stretch.
    tolerance: f32,
    emergency: bool,
    /// Lines end anywhere, and what is wider than a line sticks out. This always finds lines.
    last: bool,
}

/// Worse than any line that is only too loose.
const STICKS_OUT: f64 = 1e24;

/// The items at which the lines end. The last item must be [`Item::End`].
pub fn break_lines(items: &[Item], room: &Room, goal: Goal) -> Vec<usize> {
    let easy = if goal == Goal::Justify { 1.2 } else { f32::INFINITY };
    let passes = [
        Pass { hyphens: false, tolerance: easy, emergency: false, last: false },
        Pass { hyphens: true, tolerance: 2.5, emergency: false, last: false },
        Pass { hyphens: true, tolerance: f32::INFINITY, emergency: true, last: false },
        Pass { hyphens: true, tolerance: f32::INFINITY, emergency: true, last: true },
    ];
    let found = passes.iter().find_map(|pass| run(items, room, goal, pass));
    found.expect("the last pass always finds lines")
}

fn run(items: &[Item], room: &Room, goal: Goal, pass: &Pass) -> Option<Vec<usize>> {
    // Sums of width, stretch and shrink before each item.
    let mut sums = Vec::with_capacity(items.len() + 1);
    let mut sum = [0.0f64; 3];
    sums.push(sum);
    for item in items {
        if let Item::Box { width, stretch, shrink, .. } | Item::Space { width, stretch, shrink, .. } = item {
            for (s, v) in sum.iter_mut().zip([width, stretch, shrink]) {
                *s += f64::from(*v);
            }
        }
        sums.push(sum);
    }

    let mut nodes = vec![Node { start: 0, line: 0, fit: 1, hyphen: false, total: 0.0, prev: usize::MAX }];
    let mut active = vec![0usize];
    let mut found: Vec<Node> = vec![];
    for (at, item) in items.iter().enumerate() {
        let (added, hyphen, cost) = match *item {
            Item::Space { breaks: true, .. } | Item::End => (0.0, false, 0.0),
            Item::Space { .. } | Item::Seam if pass.last => (0.0, false, 10_000.0),
            Item::Cut { emergency: true, width, hyphen } if pass.emergency => (width, hyphen, 300.0),
            Item::Cut { emergency: false, width, hyphen } if !hyphen || pass.hyphens => {
                (width, hyphen, if hyphen { 50.0 } else { 0.0 })
            }
            _ => continue,
        };
        let forced = matches!(item, Item::End);
        let hang_end = match at.checked_sub(1).map(|i| items[i]) {
            Some(Item::Box { hang, .. }) if added == 0.0 => hang.1,
            _ => 0.0,
        };
        // The start of the shortest line that is too wide.
        let mut too_wide = None;
        active.retain(|&a| {
            let from = &nodes[a];
            let start = from.start.min(at);
            let hang_start = match items[start] {
                Item::Box { hang, .. } if start > 0 => hang.0,
                _ => 0.0,
            };
            let part = |k: usize| (sums[at][k] - sums[start][k]) as f32;
            let bare = part(0) - hang_start;
            let width = bare + added - hang_end;
            let full = room.line(from.line);
            let spare = full - width;
            let tight = if goal == Goal::Justify { part(2) } else { 0.0 };
            if spare + tight < -0.01 {
                too_wide = Some(a);
                // Later breaks only make the line longer, apart from hyphens and hanging signs.
                return bare - part(2) <= full * 1.05 + 0.01 && !forced;
            }
            let last = forced && at + 1 == items.len();
            let mut fit = 1;
            let badness = if goal != Goal::Justify {
                let empty = if forced && goal == Goal::Ragged { 0.0 } else { spare / full.max(1.0) };
                f64::from(empty * empty) * 1000.0
            } else {
                let ratio = match spare {
                    s if s < 0.0 => s / tight.max(0.001),
                    _ if forced => 0.0,
                    s => s / part(1).max(0.001),
                };
                if ratio > pass.tolerance {
                    return true;
                }
                fit = if ratio < -0.5 { 0 } else { 1 + u8::from(ratio > 0.5) + u8::from(ratio > 1.0) };
                100.0 * f64::from(ratio.abs().min(1000.0)).powi(3)
            };
            let mut total = from.total + (1.0 + badness).powi(2) + cost * cost;
            if hyphen && from.hyphen {
                total += 5000.0;
            }
            if from.fit.abs_diff(fit) > 1 {
                total += 3000.0;
            }
            if last && from.line > 0 {
                // A last line of one syllable looks lost, and so does a hyphen above it.
                if width < full * 0.1 {
                    total += 8000.0;
                }
                if from.hyphen {
                    total += 3000.0;
                }
            }
            let line = from.line + 1;
            let same = |n: &Node| n.fit == fit && (n.line == line || n.line.min(line) >= room.insets.len());
            let node = Node { start: at + 1, line, fit, hyphen, total, prev: a };
            match found.iter_mut().find(|n| same(n)) {
                Some(n) if n.total > total => *n = node,
                Some(_) => {}
                None => found.push(node),
            }
            !forced
        });
        if active.is_empty() && found.is_empty() && !pass.last {
            return None;
        }
        // Only a sign that is wider than the whole line gets here.
        if let Some(a) = too_wide.filter(|_| pass.last && found.is_empty()) {
            let line = nodes[a].line + 1;
            let total = nodes[a].total + STICKS_OUT;
            found.push(Node { start: at + 1, line, fit: 1, hyphen, total, prev: a });
        }
        for node in found.drain(..) {
            active.push(nodes.len());
            nodes.push(node);
        }
    }

    let end = active.into_iter().filter(|&a| nodes[a].start == items.len());
    let mut a = end.min_by(|&a, &b| nodes[a].total.total_cmp(&nodes[b].total))?;
    let mut out = vec![];
    while a != 0 {
        out.push(nodes[a].start - 1);
        a = nodes[a].prev;
    }
    out.reverse();
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Letters are 1 wide; `·` is a place for a hyphen.
    fn items(text: &str) -> Vec<Item> {
        let mut out = vec![];
        for (i, word) in text.split(' ').enumerate() {
            if i > 0 {
                out.push(Item::Space { width: 1.0, stretch: 0.5, shrink: 0.3, breaks: true });
            }
            for (k, part) in word.split('·').enumerate() {
                if k > 0 {
                    out.push(Item::Cut { width: 1.0, hyphen: true, emergency: false });
                }
                let width = part.len() as f32;
                out.push(Item::Box { width, stretch: 0.0, shrink: 0.0, hang: (0.0, 0.0) });
            }
        }
        out.push(Item::End);
        out
    }
    fn room(width: f32) -> Room {
        Room { width, insets: vec![] }
    }
    /// Natural width of each line.
    fn widths(items: &[Item], breaks: &[usize]) -> Vec<f32> {
        let mut start = 0;
        let mut out = vec![];
        for &b in breaks {
            let mut w: f32 = items[start..b]
                .iter()
                .map(|i| match i {
                    Item::Box { width, .. } | Item::Space { width, .. } => *width,
                    _ => 0.0,
                })
                .sum();
            if let Item::Cut { width, .. } = items[b] {
                w += width;
            }
            out.push(w);
            start = b + 1;
        }
        out
    }

    #[test]
    fn looks_ahead_instead_of_filling_each_line() {
        // First fit would give 6, 2, 5: a hole in the second line.
        let items = items("aaa bb cc ddddd");
        assert_eq!(widths(&items, &break_lines(&items, &room(6.0), Goal::Balance)), [3.0, 5.0, 5.0]);
    }

    #[test]
    fn hyphens_only_when_needed() {
        let easy = items("aaaa bbbb cc·cc dddd");
        assert_eq!(break_lines(&easy, &room(9.0), Goal::Justify).len(), 2);
        assert!(
            break_lines(&easy, &room(9.0), Goal::Justify)
                .iter()
                .all(|b| !matches!(easy[*b], Item::Cut { .. }))
        );
        let hard = items("aaaaaa bbbbbb·bbbbbb cc");
        let breaks = break_lines(&hard, &room(14.0), Goal::Justify);
        assert!(matches!(hard[breaks[0]], Item::Cut { .. }));
    }

    #[test]
    fn no_line_is_too_full_for_any_width() {
        let text = "a bbb ccccc·dd ee fffff·ggg·hh i jjjjjjj kk lll mmmm·nn oo ppp q".repeat(9);
        let items = items(&text);
        for width in 9..60 {
            for goal in [Goal::Justify, Goal::Ragged, Goal::Balance] {
                let breaks = break_lines(&items, &room(width as f32), goal);
                assert_eq!(breaks.last(), Some(&(items.len() - 1)));
                assert!(breaks.is_sorted());
                for w in widths(&items, &breaks) {
                    let shrink = if goal == Goal::Justify { 0.3 * w / 2.0 } else { 0.0 };
                    assert!(w - shrink <= width as f32 + 0.02, "{w} in {width}");
                }
            }
        }
    }

    #[test]
    fn the_first_lines_can_be_shorter() {
        let items = items(&"aa ".repeat(30));
        let room = Room { width: 20.0, insets: vec![12.0, 12.0] };
        let w = widths(&items, &break_lines(&items, &room, Goal::Ragged));
        assert!(w[0] <= 8.0 && w[1] <= 8.0 && w[2] > 14.0, "{w:?}");
    }

    #[test]
    fn impossible_lines_still_end() {
        let items = items("aaaaaaaaaaaa b cccccccccccc");
        for goal in [Goal::Justify, Goal::Ragged, Goal::Balance] {
            let breaks = break_lines(&items, &room(5.0), goal);
            assert_eq!(breaks.last(), Some(&(items.len() - 1)), "{goal:?}");
        }
        assert_eq!(break_lines(&[Item::End], &room(5.0), Goal::Justify), [0]);
        assert_eq!(break_lines(&[Item::End], &room(-5.0), Goal::Justify).len(), 1);
    }

    #[test]
    fn a_line_that_is_a_little_too_wide_is_no_loss() {
        for more in 0..20 {
            for goal in [Goal::Justify, Goal::Ragged, Goal::Balance] {
                let width = 70.0 + more as f32 * 0.5;
                let mut all = items("a");
                all[0] = Item::Box { width, stretch: 0.0, shrink: 0.0, hang: (0.0, 0.0) };
                assert_eq!(break_lines(&all, &room(70.0), goal), [1], "{width} {goal:?}");
            }
        }
    }

    #[test]
    fn words_that_belong_together_part_before_they_leave_the_page() {
        let glue = Item::Space { width: 1.0, stretch: 0.5, shrink: 0.3, breaks: false };
        let glued = |text: &str| -> Vec<Item> {
            items(text).into_iter().map(|i| if matches!(i, Item::Space { .. }) { glue } else { i }).collect()
        };
        let long = glued("aaaa bbbb cccc dddd eeee");
        for goal in [Goal::Justify, Goal::Ragged, Goal::Balance] {
            assert!(widths(&long, &break_lines(&long, &room(9.0), goal)).iter().all(|w| *w <= 9.0));
        }
        // Not as long as there is another way.
        let mut short = items("aaaa bbbb cccc");
        short[3] = glue;
        assert_eq!(break_lines(&short, &room(9.5), Goal::Ragged), [1, 5]);
    }

    #[test]
    fn a_forced_end_starts_a_new_line() {
        let mut all = items("aa bb");
        all.extend(items("cc"));
        assert_eq!(break_lines(&all, &room(50.0), Goal::Justify).len(), 2);
    }
}
