//! Roads, borders and other lines that the author draws by hand. They are as broad on a long way as
//! on a short one: every width here is a part of the width of the map.

use super::{
    edge, ink,
    pen::{Art, Mark, Pen},
};
use crate::{
    i18n::msg,
    theme::Tone,
    views::map::path::{length, piece},
};
use eframe::egui::{Pos2, Rect, Vec2, lerp, pos2};

/// How wide a sample of the collection is on the map.
pub const SAMPLE: f32 = 0.3;
/// More points than this nobody draws on purpose.
const POINTS: usize = 200;
/// No way has more dashes, dots or sleepers.
const SIGNS: f32 = 300.0;
/// The frame around a way is at most so many times as high as it is wide.
const TALL: f32 = 6.0;

/// For `tr`.
pub const NAMES: [&str; 10] = [
    msg!("Road##a line on a map"),
    msg!("Path##a line on a map, for walking"),
    msg!("Stone road##a line on a map"),
    msg!("Railway##a line on a map"),
    msg!("River##a line on a map"),
    msg!("Border##a line on a map, between countries"),
    msg!("Wall##a line on a map, such as the wall of a town"),
    msg!("Sea route##a line on a map"),
    msg!("March##an arrow on a map: the way of an army"),
    msg!("Front line##a line on a map: where two armies face each other"),
];
/// How broad they are.
pub const WIDTHS: [f32; 10] = [0.008, 0.0035, 0.0105, 0.011, 0.01, 0.007, 0.016, 0.005, 0.024, 0.014];

/// A soft line through these points, however unevenly they lie.
pub fn soft(way: &[[f32; 2]]) -> Vec<Pos2> {
    const STEPS: usize = 7;
    let mut points: Vec<Pos2> = way.iter().map(|[x, y]| pos2(*x, *y)).collect();
    points.dedup();
    if points.len() < 3 {
        return points;
    }
    let legs: Vec<(f32, Vec2)> =
        points.windows(2).map(|w| (w[0].distance(w[1]), (w[1] - w[0]).normalized())).collect();
    // The direction at a point is more that of the shorter leg, and a long leg beside a short one is
    // bent only near it: no loops and no bows.
    let facing = |i: usize, far: f32| match (i.checked_sub(1).map(|i| legs[i]), legs.get(i)) {
        (Some((a, into)), Some((b, out))) => (into * *b + *out * a) / (a + b) * far.min(2.0 * a.min(*b)),
        (Some((_, one)), None) | (None, Some(&(_, one))) => one * far,
        (None, None) => Vec2::ZERO,
    };
    let mut out = vec![];
    for (i, (far, _)) in legs.iter().enumerate() {
        let (a, b) = (points[i].to_vec2(), points[i + 1].to_vec2());
        let (from, to) = (facing(i, *far), facing(i + 1, *far));
        for s in 0..STEPS {
            let t = s as f32 / STEPS as f32;
            let (t2, t3) = (t * t, t * t * t);
            let p = a * (2.0 * t3 - 3.0 * t2 + 1.0)
                + from * (t3 - 2.0 * t2 + t)
                + b * (3.0 * t2 - 2.0 * t3)
                + to * (t3 - t2);
            out.push(p.to_pos2());
        }
    }
    out.extend(points.last());
    out
}

pub fn distance(way: &[[f32; 2]], p: Pos2) -> f32 {
    soft(way).windows(2).map(|w| edge::distance(p, w[0], w[1])).fold(f32::INFINITY, f32::min)
}

/// The points of a hand that drew, without those one would not miss. In points of the screen.
pub fn simplified(drawn: &[Pos2]) -> Vec<Pos2> {
    // Lines are thinned to a fifth of a point; a hand is less exact.
    let mut exact = 0.15;
    loop {
        let all: Vec<Pos2> = drawn.iter().map(|p| *p * exact).collect();
        let few = ink::thinned(&all);
        if few.len() <= POINTS {
            return few.into_iter().map(|p| p / exact).collect();
        }
        exact /= 1.5;
    }
}

/// Middle, size and points of a piece that lies on these spots of the map. `high` is the height of
/// the map, its width being 1.
pub fn laid(spots: &[[f32; 2]], high: f32) -> ([f32; 2], f32, Vec<[f32; 2]>) {
    let all = spots.iter().fold(Rect::NOTHING, |r, [x, y]| r | Rect::from_pos(pos2(*x, y * high)));
    let middle = all.center();
    let size = all.width().max(all.height() / TALL).max(0.01);
    let way = spots.iter().map(|[x, y]| [(x - middle.x) / size, (y * high - middle.y) / size]);
    ([middle.x, middle.y / high], size, way.collect())
}

/// The way of a sample: a gentle wave, each a little different.
pub fn wave(n: usize) -> Vec<[f32; 2]> {
    let high = 0.13 + 0.012 * (n % 4) as f32;
    let point = |i: usize| {
        let x = i as f32 / 8.0;
        [x - 0.5, high * (x * std::f32::consts::TAU * 1.1 + n as f32 * 0.35).sin()]
    };
    (0..=8).map(point).collect()
}
pub fn sample(n: usize) -> Art {
    let mut pen = Pen::new(71, n);
    for mark in marks(n, &wave(n), SAMPLE) {
        match mark {
            Mark::Area { edge, color, .. } => pen.area(&edge, color),
            Mark::Line { way, width, color, .. } => pen.line(&way, width, color),
        }
    }
    pen.done()
}

/// A way on a map, `size` being its width as a part of the map.
pub fn art(n: usize, way: &[[f32; 2]], size: f32) -> Art {
    let far = soft(way).iter().fold(0.0_f32, |far, p| far.max(p.y.abs()));
    Art { high: far * 2.0 + WIDTHS[n] / size, part: 1.0, marks: marks(n, way, size) }
}

fn marks(n: usize, way: &[[f32; 2]], size: f32) -> Vec<Mark> {
    let line = soft(way);
    let mut w = Way { all: length(&line), line, size, marks: vec![] };
    match n {
        0 => {
            w.whole(0.008, Tone::DarkEarth);
            w.whole(0.005, Tone::Sand);
        }
        1 => w.dashes(0.0032, Tone::DarkEarth, 0.009, 0.006),
        2 => {
            w.whole(0.0105, Tone::Ink);
            w.whole(0.008, Tone::Rock);
            w.across(0.008, 0.008, 0.0011, Tone::DarkRock);
            w.push(w.line.clone(), 0.0011, Tone::DarkRock);
        }
        3 => {
            w.across(0.009, 0.011, 0.0022, Tone::Wood);
            w.whole(0.0034, Tone::Iron);
        }
        4 => {
            w.growing(0.0025, 0.01, Tone::Deep);
            w.growing(0.0012, 0.0074, Tone::Sea);
        }
        5 => {
            w.dashes(0.0045, Tone::Purple, 0.016, 0.014);
            w.dots(0.0026, Tone::Purple, 0.03, 0.023);
        }
        6 => {
            w.whole(0.01, Tone::Ink);
            w.whole(0.0072, Tone::Wall);
            w.towers(0.035, 0.008);
        }
        7 => w.dots(0.0025, Tone::Ink, 0.012, 0.0),
        8 => w.arrow(),
        _ => {
            w.whole(0.004, Tone::Roof);
            w.teeth(0.02, 0.01, Tone::Roof);
        }
    }
    w.marks
}

struct Way {
    line: Vec<Pos2>,
    all: f32,
    size: f32,
    marks: Vec<Mark>,
}
impl Way {
    fn push(&mut self, way: Vec<Pos2>, width: f32, color: Tone) {
        if way.len() > 1 {
            self.marks.push(Mark::Line { way, width: width / self.size, color, closed: false });
        }
    }
    fn disc(&mut self, at: Pos2, r: f32, color: Tone) {
        let corner = |i: usize| at + Vec2::angled(i as f32 / 12.0 * std::f32::consts::TAU) * (r / self.size);
        let edge = (0..12).map(corner).collect();
        self.marks.push(Mark::Area { edge, color, covered: false });
    }
    /// The whole way with round ends.
    fn whole(&mut self, width: f32, color: Tone) {
        self.push(self.line.clone(), width, color);
        for at in [self.line.first().copied(), self.line.last().copied()].into_iter().flatten() {
            self.disc(at, width / 2.0, color);
        }
    }
    /// The part of the way up to `until` that gets wider and wider.
    fn swelling(&mut self, from: f32, to: f32, until: f32, color: Tone) {
        const PARTS: usize = 16;
        for i in 0..PARTS {
            let [a, b] = [i, i + 1].map(|i| i as f32 / PARTS as f32);
            let width = lerp(from..=to, (a + b) / 2.0);
            let end = (b * until + width / self.size * 0.2).min(until);
            self.push(piece(&self.line, a * until, end), width, color);
        }
    }
    /// A river from its spring to its mouth.
    fn growing(&mut self, from: f32, to: f32, color: Tone) {
        self.swelling(from, to, self.all, color);
        for (at, width) in [(self.line.first().copied(), from), (self.line.last().copied(), to)] {
            if let Some(at) = at {
                self.disc(at, width / 2.0, color);
            }
        }
    }
    /// Where something stands on the way, and where the way goes there.
    fn steps(&self, every: f32, first: f32) -> Vec<(Pos2, Vec2)> {
        if !self.all.is_finite() {
            return vec![];
        }
        let every = (every / self.size).max(self.all / SIGNS);
        let (mut next, mut done) = (first / self.size, 0.0);
        let mut out = vec![];
        for w in self.line.windows(2) {
            let step = w[0].distance(w[1]);
            let way = (w[1] - w[0]).normalized();
            while next <= done + step {
                out.push((w[0] + way * (next - done), way));
                next += every;
            }
            done += step;
        }
        out
    }
    fn dashes(&mut self, width: f32, color: Tone, on: f32, off: f32) {
        let every = ((on + off) / self.size).max(self.all / SIGNS);
        let dash = every * on / (on + off);
        let mut from = 0.0;
        while from < self.all {
            self.push(piece(&self.line, from, (from + dash).min(self.all)), width, color);
            from += every;
        }
    }
    fn dots(&mut self, r: f32, color: Tone, every: f32, first: f32) {
        for (at, _) in self.steps(every, first) {
            self.disc(at, r, color);
        }
    }
    /// Short lines across the way.
    fn across(&mut self, every: f32, long: f32, width: f32, color: Tone) {
        for (at, way) in self.steps(every, every / 2.0) {
            let side = way.rot90() * (long / self.size / 2.0);
            self.push(vec![at - side, at + side], width, color);
        }
    }
    fn towers(&mut self, every: f32, r: f32) {
        let mut all: Vec<Pos2> = self.steps(every, 0.0).into_iter().map(|s| s.0).collect();
        if let Some(end) = self.line.last() {
            // None beside the one at the end.
            all.retain(|p| p.distance(*end) > every / self.size * 0.6);
            all.push(*end);
        }
        for at in all {
            self.disc(at, r, Tone::Ink);
            self.disc(at, r * 0.78, Tone::Wall);
            self.disc(at, r * 0.36, Tone::DarkRock);
        }
    }
    /// The teeth point to the enemy.
    fn teeth(&mut self, every: f32, high: f32, color: Tone) {
        for (at, way) in self.steps(every, every / 2.0) {
            let (along, up) = (way * (high * 0.6 / self.size), way.rot90() * (high / self.size));
            self.marks.push(Mark::Area {
                edge: vec![at - along, at + along, at - up],
                color,
                covered: false,
            });
        }
    }
    fn arrow(&mut self) {
        const RIM: f32 = 0.0028;
        // A short way is mostly head.
        let head = (0.045 / self.size).min(self.all * 0.55);
        let by = head * self.size / 0.045;
        let (thin, broad, until) = (0.006 * by, 0.0145 * by, self.all - head * 0.9);
        let Some((tip, base)) =
            self.line.last().copied().zip(piece(&self.line, 0.0, self.all - head).last().copied())
        else {
            return;
        };
        self.swelling(thin + RIM, broad + RIM, until, Tone::Ink);
        let side = (tip - base).rot90() * 0.42;
        let edge = vec![base + side, tip, base - side];
        self.marks.push(Mark::Area { edge: edge.clone(), color: Tone::Lava, covered: true });
        let rim = RIM / 2.0 / self.size;
        self.marks.push(Mark::Line { way: edge, width: rim, color: Tone::Ink, closed: true });
        self.swelling(thin, broad, until, Tone::Lava);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_is_as_broad_on_a_large_piece_as_on_a_small_one() {
        for size in [0.1, 0.4] {
            let art = art(0, &wave(0), size);
            let Mark::Line { width, .. } = &art.marks[0] else { panic!("a road starts with its rim") };
            assert!((width * size - 0.008).abs() < 1e-6);
        }
    }

    #[test]
    fn a_long_leg_beside_a_short_one_makes_no_loop() {
        let line = soft(&[[0.0, 0.0], [1.0, 0.0], [1.02, 0.02], [1.02, 1.0]]);
        assert!(line.iter().all(|p| p.x > -0.01 && p.x < 1.06 && p.y > -0.03), "{line:?}");
        assert!((length(&line) - 2.0).abs() < 0.1);
    }

    #[test]
    fn a_shaking_hand_leaves_few_points_near_the_line() {
        let hand: Vec<Pos2> =
            (0..5000).map(|i| pos2(i as f32 * 0.1, (i as f32 * 0.02).sin() * 40.0)).collect();
        let few = simplified(&hand);
        assert!(few.len() > 20 && few.len() <= POINTS, "{}", few.len());
        let near = |p: &Pos2| few.windows(2).map(|w| edge::distance(*p, w[0], w[1])).fold(f32::MAX, f32::min);
        assert!(hand.iter().all(|p| near(p) < 5.0));
        assert_eq!(few.first(), hand.first());
    }

    #[test]
    fn what_was_drawn_lies_where_it_was_drawn() {
        for spots in [vec![[0.2, 0.3], [0.5, 0.9], [0.4, 0.1]], vec![[0.5, 0.1], [0.5, 0.9]]] {
            let (pos, size, way) = laid(&spots, 0.7);
            for (spot, [x, y]) in spots.iter().zip(way) {
                assert!((pos[0] + x * size - spot[0]).abs() < 1e-5);
                assert!((pos[1] * 0.7 + y * size - spot[1] * 0.7).abs() < 1e-5);
            }
            assert!(art(0, &laid(&spots, 0.7).2, size).high < TALL + 1.0);
        }
    }

    #[test]
    fn the_gaps_of_a_border_are_hit_too() {
        let way = wave(7);
        for p in soft(&way) {
            assert!(distance(&way, p) < 1e-3);
        }
        assert!(distance(&way, pos2(0.0, 0.4)) > 0.1);
    }

    #[test]
    fn nonsense_from_a_file_is_drawn_without_a_panic() {
        for way in [
            vec![],
            vec![[0.0; 2]],
            vec![[0.0; 2]; 5],
            vec![[-1e9, 1e9], [1e9, 0.0]],
            vec![[0.0; 2], [1e20, 0.0]],
        ] {
            for n in 0..NAMES.len() {
                assert!(art(n, &way, 1e-3).marks.len() < 1000);
            }
        }
    }
}
