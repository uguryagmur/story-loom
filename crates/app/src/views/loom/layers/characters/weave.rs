//! The threads of the weave as they are on screen: which columns fit the zoom, and where a
//! thread is at any point.

use super::{
    columns::{ALONE, Casts, Columns, bins},
    heights::{EDGE, heights, needed},
    order::Order,
    ribbon::ease,
};
use crate::views::loom::layer::Stage;
use eframe::egui::*;
use loom_core::story::Story;
use std::{cell::Cell, ops::Range, rc::Rc};

/// Scenes per column, from near to far.
const SIZES: [usize; 4] = [1, 4, 16, 64];
/// A column is at least this wide; otherwise the next size is used.
const LEAST: f32 = 15.0;
/// Seconds in which the threads glide from one size to the next.
const GLIDE: f32 = 0.22;
/// Between the points of a thread meanwhile.
const STEP: f32 = 7.0;

/// A level that needs less height than others is spread by up to this.
const WIDER: f32 = 1.5;
/// Closer than this, a thread goes straight on.
const FLAT: f32 = 0.5;

pub struct Level {
    pub columns: Columns,
    y: Vec<f32>,
    /// Where everybody goes up or down.
    bends: Vec<Vec<Bend>>,
    size: usize,
    /// The height it needs, and how much it is spread beyond that.
    need: f32,
    wider: f32,
}

impl Level {
    fn new(story: &Story, casts: &Casts, people: usize, size: usize) -> Self {
        let columns = Columns::new(bins(story, size), casts, people);
        let order = Order::new(&columns);
        let need = needed(&columns, &order);
        let y = heights(&columns, &order, need);
        Self { bends: bends(&columns, &y), columns, y, size, need, wider: 1.0 }
    }
    fn spread(&mut self, most: f32) {
        let wider = (most / self.need.max(1.0)).min(WIDER);
        let by = wider / std::mem::replace(&mut self.wider, wider);
        if by != 1.0 {
            self.y.iter_mut().for_each(|y| *y *= by);
            self.bends.iter_mut().flatten().for_each(|b| (b.from, b.to) = (b.from * by, b.to * by));
        }
    }
}

/// A thread changes its height between a column and the next.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bend {
    after: usize,
    /// It can begin in this column and end in that one: not sooner than the last scene before
    /// it, and not later than the next one.
    free: (usize, usize),
    from: f32,
    to: f32,
}

/// Columns in which a thread keeps its height.
#[derive(Clone, Copy)]
struct Run {
    start: usize,
    y: f32,
    /// The first and the last one with a scene.
    there: Option<(usize, usize)>,
}

/// The bends of everybody.
fn bends(columns: &Columns, y: &[f32]) -> Vec<Vec<Bend>> {
    let people = columns.people;
    let mut runs: Vec<Vec<Run>> = vec![vec![]; people];
    let mut flat = vec![f32::NAN; people];
    for (c, row) in y.chunks_exact(people.max(1)).enumerate() {
        let cells = row.iter().zip(&mut flat).zip(columns.groups(c)).enumerate();
        for (who, ((y, flat), group)) in cells {
            let stays = (*y - *flat).abs() <= FLAT;
            if stays && *group == ALONE || !columns.seen[who].contains(&c) {
                continue;
            }
            if !stays {
                *flat = *y;
                runs[who].push(Run { start: c, y: *y, there: None });
            }
            if let Some(run) = runs[who].last_mut().filter(|_| *group != ALONE) {
                run.there = Some((run.there.map_or(c, |t| t.0), c));
            }
        }
    }
    let bends = |(who, runs): (usize, Vec<Run>)| {
        let end = |i: usize| runs.get(i + 1).map_or(columns.seen[who].end, |r| r.start);
        let middle = |i: usize| (runs[i].start + end(i) - 1) / 2;
        let bend = |(i, pair): (usize, &[Run])| {
            let (a, b) = (pair[0], pair[1]);
            let free = (a.there.map_or(middle(i), |t| t.1), b.there.map_or(middle(i + 1), |t| t.0));
            Bend { after: b.start - 1, free, from: a.y, to: b.y }
        };
        runs.windows(2).enumerate().map(bend).collect()
    };
    runs.into_iter().enumerate().map(bends).collect()
}

#[derive(Default)]
pub struct Weave {
    story: Rc<Story>,
    casts: Casts,
    people: usize,
    /// From near to far. After a change the one on screen is woven at once, and the others
    /// follow, one in every frame.
    levels: Vec<Option<Level>>,
    /// Woven in this frame: that is enough work for one.
    fresh: bool,
    /// What the highest level needs.
    most: f32,
    /// The level on screen; between two of them while the threads glide.
    seen: Cell<f32>,
}

impl Weave {
    /// Weaves what has changed. `threads` holds the scenes of everybody who is shown.
    pub fn follow(&mut self, story: &Rc<Story>, threads: &[&[u32]]) {
        let scenes = story.scenes.len();
        let casts = Casts::new(threads, scenes);
        let old = std::mem::replace(&mut self.story, story.clone());
        let same = (&old.books, &old.chapters) == (&story.books, &story.chapters);
        if same && self.casts == casts && self.people == threads.len() {
            return;
        }
        let first = self.levels.is_empty();
        self.fresh = true;
        let fits = |size: &usize| *size == 1 || scenes / size >= 8;
        let count = if threads.is_empty() { 0 } else { SIZES.into_iter().filter(fits).count() };
        (self.casts, self.people) = (casts, threads.len());
        self.levels = (0..count).map(|_| None).collect();
        if first {
            self.most = 0.0;
        }
        let seen = self.seen.get().min(count.saturating_sub(1) as f32);
        self.seen.set(seen);
        for level in 0..count {
            if first || (seen.floor()..=seen.ceil()).contains(&(level as f32)) {
                self.weave(level);
            }
        }
    }
    /// Weaves one of the levels that still wait. Returns whether there was one.
    pub fn go_on(&mut self) -> bool {
        let next = self.levels.iter().position(Option::is_none);
        if let Some(level) = next.filter(|_| !std::mem::take(&mut self.fresh)) {
            self.weave(level);
        }
        next.is_some()
    }
    fn weave(&mut self, level: usize) {
        self.levels[level] = Some(Level::new(&self.story, &self.casts, self.people, SIZES[level]));
        // The same height at every zoom, so that nothing below it moves. As long as some wait,
        // they will need what they needed before.
        let known = self.levels.iter().flatten().map(|l| l.need).fold(0.0, f32::max);
        let done = self.levels.iter().all(Option::is_some);
        self.most = if done { known } else { known.max(self.most) };
        self.levels.iter_mut().flatten().for_each(|l| l.spread(self.most));
    }
    pub fn height(&self) -> f32 {
        if self.levels.is_empty() { 0.0 } else { self.most + 2.0 * EDGE }
    }

    /// Goes on towards the level that fits the zoom.
    pub fn glide(&self, ctx: &Context, scale: f32) {
        if self.levels.iter().any(Option::is_none) {
            return;
        }
        let fits = |l: &Level| scale * l.size as f32 >= LEAST;
        let level = self.levels.iter().flatten().position(fits);
        let level = level.unwrap_or(self.levels.len().saturating_sub(1));
        self.seen.set(ctx.animate_value_with_time(Id::unique("weave-level"), level as f32, GLIDE));
    }
    pub fn at<'a>(&'a self, stage: &'a Stage<'a>) -> Option<Lines<'a>> {
        let seen = self.seen.get();
        let level = |at: usize| self.levels.get(at).and_then(Option::as_ref);
        let far = level(seen as usize + 1).map(|l| (l, seen.fract()));
        let level = level(seen as usize).or(self.levels.iter().flatten().next_back())?;
        Some(Lines { stage, level, far: far.filter(|f| f.1 > 0.0) })
    }
}

#[cfg(test)]
impl PartialEq for Weave {
    fn eq(&self, other: &Self) -> bool {
        let same = |(a, b): (&Option<Level>, &Option<Level>)| {
            let (Some(a), Some(b)) = (a, b) else { return false };
            a.columns.scenes == b.columns.scenes
                && a.y.iter().zip(&b.y).all(|(a, b)| a.is_nan() && b.is_nan() || (a - b).abs() < 0.01)
        };
        self.levels.len() == other.levels.len() && self.levels.iter().zip(&other.levels).all(same)
    }
}

/// Where a thread is at some point: its height on the screen, and from 0, long away, to 1,
/// there all the time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub y: f32,
    pub there: f32,
}

/// A thread followed from left to right, which is quicker than looking for every point.
pub struct Walk<'a> {
    near: Steps<'a>,
    far: Option<(Steps<'a>, f32)>,
}

impl Walk<'_> {
    /// Goes on to a point that is not left of the last one.
    pub fn to(&mut self, x: f32) -> Spot {
        let near = self.near.to(x);
        let Some((far, part)) = &mut self.far else { return near };
        let far = far.to(x);
        Spot { y: lerp(near.y..=far.y, *part), there: lerp(near.there..=far.there, *part) }
    }
}

/// The way of a thread in one level.
struct Steps<'a> {
    lines: &'a Lines<'a>,
    level: &'a Level,
    who: usize,
    /// Its height before the first bend.
    start: f32,
    /// How many bends have begun, the curve of the last of them and of the next one.
    begun: usize,
    curve: Rangef,
    next: Rangef,
    /// The last column whose middle was passed, and the middle of the next one.
    column: usize,
    middle: f32,
    /// How much it is there in this column and in the next, and where that changes.
    there: (f32, f32),
    change: Rangef,
}

impl<'a> Steps<'a> {
    fn new(lines: &'a Lines<'a>, level: &'a Level, who: usize, x: f32) -> Self {
        let bends = &level.bends[who];
        let first = level.columns.cell(level.columns.seen[who].start, who);
        let begun = bends.partition_point(|b| lines.curve(level, b).min <= x);
        let scene = lines.stage.axis.nearest(x);
        let column = level.columns.scenes.partition_point(|s| s.end <= scene);
        let mut steps = Self {
            lines,
            level,
            who,
            start: bends.first().map_or(level.y[first], |b| b.from),
            begun,
            curve: begun.checked_sub(1).map_or(Rangef::NOTHING, |i| lines.curve(level, &bends[i])),
            next: Rangef::NOTHING,
            column: 0,
            middle: 0.0,
            there: (0.0, 0.0),
            change: Rangef::NOTHING,
        };
        steps.next = steps.curve_of(begun);
        steps.enter(if x < lines.middle_of(level, column) { column.saturating_sub(1) } else { column });
        steps
    }
    fn curve_of(&self, bend: usize) -> Rangef {
        let bend = self.level.bends[self.who].get(bend);
        bend.map_or(Rangef::point(f32::INFINITY), |b| self.lines.curve(self.level, b))
    }
    fn enter(&mut self, column: usize) {
        let (columns, seen) = (&self.level.columns, &self.level.columns.seen[self.who]);
        self.column = column;
        self.middle = match column + 1 {
            next if next < columns.len() => self.lines.middle_of(self.level, next),
            _ => f32::INFINITY,
        };
        let c = column.clamp(seen.start, seen.end - 1);
        let there = |c| self.lines.spot_of(self.level, c, self.who).there;
        self.there = (there(c), there((c + 1).min(seen.end - 1)));
        self.change = self.lines.change(self.level, c);
    }
    fn to(&mut self, x: f32) -> Spot {
        while self.next.min <= x {
            self.curve = self.next;
            self.begun += 1;
            self.next = self.curve_of(self.begun);
        }
        while self.middle <= x {
            self.enter(self.column + 1);
        }
        let y = match self.begun.checked_sub(1).map(|i| &self.level.bends[self.who][i]) {
            Some(b) => {
                let part = ((x - self.curve.min) / self.curve.span()).min(1.0);
                lerp(b.from..=b.to, ease(part))
            }
            None => self.start,
        };
        let part = ((x - self.change.min) / self.change.span()).clamp(0.0, 1.0);
        Spot { y: self.lines.stage.body.top() + EDGE + y, there: lerp(self.there.0..=self.there.1, part) }
    }
}

pub struct Lines<'a> {
    stage: &'a Stage<'a>,
    pub level: &'a Level,
    /// The next level and how much of it is seen already.
    pub far: Option<(&'a Level, f32)>,
}

impl Lines<'_> {
    /// Whether every column is one scene.
    pub fn scenes(&self) -> bool {
        self.level.size == 1
    }
    pub fn middle(&self, column: usize) -> f32 {
        self.middle_of(self.level, column)
    }
    fn middle_of(&self, level: &Level, column: usize) -> f32 {
        self.stage.axis.cells(&level.columns.scenes[column]).center()
    }
    /// Half of the way that threads go straight in a column.
    fn straight(&self, level: &Level, column: usize) -> f32 {
        (self.stage.axis.cells(&level.columns.scenes[column]).span() * 0.24).clamp(3.0, 60.0)
    }
    /// The columns on screen, with those that threads come from and go to.
    pub fn shown(&self) -> Range<usize> {
        let scenes = &self.level.columns.scenes;
        let first = scenes.partition_point(|s| s.end <= self.stage.shown.start);
        let last = scenes.partition_point(|s| s.start < self.stage.shown.end);
        first.saturating_sub(1)..(last + 1).min(scenes.len())
    }
    pub fn spot(&self, column: usize, who: usize) -> Spot {
        self.spot_of(self.level, column, who)
    }
    fn spot_of(&self, level: &Level, column: usize, who: usize) -> Spot {
        let cell = level.columns.cell(column, who);
        let there = match level.columns.part[cell] {
            part if part < 0.0 => 0.0,
            0.0 => 0.5,
            part => 0.6 + 0.4 * part.min(1.0).sqrt(),
        };
        Spot { y: self.stage.body.top() + EDGE + level.y[cell], there }
    }
    /// From where to where a thread runs.
    pub fn ends(&self, who: usize) -> Rangef {
        let seen = &self.level.columns.seen[who];
        if seen.is_empty() {
            return Rangef::NOTHING;
        }
        let (first, last) = (seen.start, seen.end - 1);
        let reach = |c| self.straight(self.level, c).max(6.0);
        Rangef::new(self.middle(first) - reach(first), self.middle(last) + reach(last))
    }
    /// From where on there is room for the name before a thread starts.
    pub fn free_from(&self, who: usize) -> f32 {
        self.stage.axis.x(self.level.columns.scenes[self.level.columns.life[who].start].start)
    }
    /// From where to where a curve goes.
    fn curve(&self, level: &Level, bend: &Bend) -> Rangef {
        let middle = |c: usize| self.middle_of(level, c);
        let (a, b) = bend.free;
        let from = middle(a) + self.straight(level, a);
        let to = (middle(b) - self.straight(level, b)).max(from + 1.0);
        let half = ((bend.to - bend.from).abs() * 0.9).max(12.0).min((to - from) / 2.0);
        let at = (middle(bend.after) + middle(bend.after + 1)) / 2.0;
        Rangef::point(at.min(to - half).max(from + half)).expand(half)
    }
    /// Where a thread is at a point of its way, also in the space before its start.
    pub fn along(&self, who: usize, x: f32) -> Spot {
        self.walk(who, x).to(x)
    }
    /// Follows a thread from a point on to the right.
    pub fn walk(&self, who: usize, x: f32) -> Walk<'_> {
        Walk {
            near: Steps::new(self, self.level, who, x),
            far: self.far.map(|(level, part)| (Steps::new(self, level, who, x), part)),
        }
    }
    /// The highest and the lowest place of a thread in a window.
    pub fn height_in(&self, who: usize, window: Rangef) -> Rangef {
        let way = self.ends(who).intersection(window);
        let top = self.stage.body.top() + EDGE;
        let mut out = Rangef::NOTHING;
        for level in [Some(self.level), self.far.map(|f| f.0)].into_iter().flatten() {
            let mut steps = Steps::new(self, level, who, way.min);
            let mut include = |y: f32| out = Rangef::new(out.min.min(y), out.max.max(y));
            include(steps.to(way.min).y);
            let coming = level.bends[who][steps.begun..].iter();
            // The bend it is in goes on to its end.
            include(top + steps.begun.checked_sub(1).map_or(steps.start, |i| level.bends[who][i].to));
            coming.take_while(|b| self.curve(level, b).min <= way.max).for_each(|b| include(top + b.to));
        }
        out
    }
    /// Where threads grow thinner or thicker between a column and the next.
    fn change(&self, level: &Level, column: usize) -> Rangef {
        let next = (column + 1).min(level.columns.len() - 1);
        let from = self.middle_of(level, column) + self.straight(level, column);
        let to = self.middle_of(level, next) - self.straight(level, next);
        Rangef::new(from, to.clamp(from + 1.0, from + 90.0))
    }
    /// The points between which a thread runs evenly: where it bends or changes its width, and
    /// a regular net while it glides from one level to the next.
    pub fn points(&self, who: usize, window: Rangef, uneven: impl Fn(usize) -> bool) -> Vec<f32> {
        let (level, ends) = (self.level, self.ends(who));
        let way = ends.intersection(window);
        if way.span() <= 0.0 {
            return vec![];
        }
        let mut out = vec![way.min, way.max];
        if self.far.is_some() {
            let steps = (way.span() / STEP) as usize;
            out.extend((1..steps).map(|i| way.min + i as f32 * STEP));
        } else {
            let seen = &level.columns.seen[who];
            let shown = self.shown();
            for c in shown.start.max(seen.start)..(shown.end - 1).min(seen.end - 1) {
                let part = |c| level.columns.part[level.columns.cell(c, who)];
                if part(c) != part(c + 1) || uneven(c) {
                    let change = self.change(level, c);
                    out.extend([change.min, change.max]);
                }
            }
            let bends = &level.bends[who];
            let first = bends.partition_point(|b| self.curve(level, b).max < window.min);
            for b in &bends[first..] {
                let curve = self.curve(level, b);
                if curve.min > window.max {
                    break;
                }
                let steps = ((b.to - b.from).abs() / 8.0).clamp(4.0, 12.0) as usize;
                out.extend((0..=steps).map(|i| lerp(curve.min..=curve.max, i as f32 / steps as f32)));
            }
        }
        out.retain(|x| way.contains(*x));
        out.sort_by(f32::total_cmp);
        out.dedup_by(|a, b| *a - *b < 0.05);
        out
    }
    /// The groups of a column, each with its highest and lowest thread.
    pub fn groups(&self, column: usize) -> impl Iterator<Item = (u16, Rangef)> {
        let columns = &self.level.columns;
        let mut out: Vec<(u16, Rangef)> = vec![];
        for who in 0..columns.people {
            let group = columns.group(column, who);
            if group != ALONE {
                let y = self.spot(column, who).y;
                match out.iter_mut().find(|g| g.0 == group) {
                    Some(g) => g.1 = Rangef::new(g.1.min.min(y), g.1.max.max(y)),
                    None => out.push((group, Rangef::point(y))),
                }
            }
        }
        out.into_iter()
    }
}
