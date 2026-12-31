//! The plots as threads through all books: a lane for each, with a knot in every scene that
//! belongs to it. `paint` draws them, `names` is the column on the left with everything about
//! the plotline itself, and this file ties scenes in and takes them out.

mod names;
pub(super) mod paint;
pub(super) mod ribbon;

use crate::{
    cx::Cx,
    i18n::tr,
    icons,
    views::loom::{
        brief::Mark,
        layer::{About, Detail, Layer, Pull, Stage, Target},
        line::Line,
    },
    widgets,
};
use eframe::egui::*;
use loom_core::{
    NodeId, PlotlineId,
    story::{Story, Thread, ThreadId},
};
use std::{cell::RefCell, cmp::Reverse, rc::Rc};

const LANE: f32 = 25.0;
/// Room for the invitation while there is no plotline.
const EMPTY: f32 = 44.0;
/// So many lanes are shown at first.
const FIRST: usize = 6;

#[derive(Default)]
pub struct Plotlines {
    story: Rc<Story>,
    /// The plotlines that have a lane, from top to bottom.
    lanes: Vec<(PlotlineId, usize)>,
    /// Whether every plotline has a lane, not only the largest ones.
    all: bool,
    /// Has a lane in any case: the one that was selected or made last.
    kept: Option<PlotlineId>,
    /// A plot that is away for so many scenes rests for long.
    long: usize,
    naming: Option<names::Naming>,
    /// Waits for the answer whether it may be deleted.
    asking: Option<PlotlineId>,
    tying: Option<Tying>,
    /// Where it says that a plot rests, as it was drawn last.
    words: RefCell<Vec<(Rect, ThreadId)>>,
    picked: Option<Target>,
}

/// The scenes passed while dragging along a lane.
struct Tying {
    line: PlotlineId,
    from: usize,
    to: usize,
}

/// How many scenes make a long rest: about an eighth of a book.
fn long_rest(story: &Story) -> usize {
    let books = story.scenes.iter().map(|s| s.book).collect::<std::collections::BTreeSet<_>>().len();
    (story.scenes.len() / books.max(1) / 8).max(5)
}

impl Plotlines {
    fn choose(&mut self) {
        let lines = &self.story.plotlines;
        let mut chosen: Vec<usize> = (0..lines.len()).collect();
        let kept = self.kept.map(ThreadId::Plotline);
        if !self.all && chosen.len() > FIRST {
            chosen.sort_by_key(|i| Reverse(lines[*i].scenes.len()));
            let rest = chosen.split_off(FIRST);
            chosen.extend(rest.into_iter().filter(|i| Some(lines[*i].id) == kept));
            chosen.sort_unstable();
        }
        let lane = |i: usize| match lines[i].id {
            ThreadId::Plotline(id) => Some((id, i)),
            _ => None,
        };
        self.lanes = chosen.into_iter().filter_map(lane).collect();
    }
    fn keep(&mut self, line: PlotlineId) {
        if self.kept != Some(line) {
            self.kept = Some(line);
            self.choose();
        }
    }

    // --- where things are ------------------------------------------------------------------

    /// A new plotline gets its name in a row above the others, next to the button.
    fn above(&self) -> usize {
        usize::from(self.naming.as_ref().is_some_and(|n| n.line.is_none()))
    }
    /// The middle of a lane from top to bottom.
    fn middle(&self, stage: &Stage, lane: usize) -> f32 {
        stage.body.top() + LANE * ((lane + self.above()) as f32 + 0.5)
    }
    /// The lanes on screen: which one, whose, and its thread.
    fn shown<'a>(&self, stage: &Stage<'a>) -> Vec<(usize, PlotlineId, &'a Thread)> {
        let above = self.above();
        let rows = stage.rows(LANE, self.lanes.len() + above);
        let lanes = rows.start.saturating_sub(above)..rows.end.saturating_sub(above);
        let thread = |i: usize| {
            let (id, nth) = *self.lanes.get(i)?;
            Some((i, id, stage.story.plotlines.get(nth)?))
        };
        lanes.filter_map(thread).collect()
    }
    fn lane_at<'a>(&self, stage: &Stage<'a>, y: f32) -> Option<(usize, PlotlineId, &'a Thread)> {
        self.shown(stage).into_iter().find(|(i, ..)| (self.middle(stage, *i) - y).abs() <= LANE / 2.0)
    }
    /// The scene whose knot is under a point, or would be if there was one.
    fn knot_at(stage: &Stage, thread: &Thread, middle: f32, at: Pos2) -> Option<usize> {
        let scene = stage.axis.at(at.x).filter(|_| stage.detail > Detail::Far)?;
        if (at.y - middle).abs() > 13.0 {
            return None;
        }
        let away = |s: usize| (at.x - stage.axis.middle(s)).abs();
        if stage.detail == Detail::Titles {
            // A tag may reach into the cells beside it.
            let mut near = (scene.saturating_sub(1)..scene + 2).filter(|s| holds(thread, *s));
            if let Some(tag) = near.find(|s| away(*s) <= paint::tag_width(stage, thread, *s) / 2.0) {
                return Some(tag);
            }
        }
        let cell = stage.axis.cells(&(scene..scene + 1)).span();
        let reach = match stage.detail {
            Detail::Titles => (cell / 2.0 - 5.0).clamp(8.0, 60.0),
            _ if cell < 32.0 => cell,
            _ => 14.0,
        };
        (away(scene) <= reach).then_some(scene)
    }
}

fn holds(thread: &Thread, scene: usize) -> bool {
    thread.scenes.binary_search(&(scene as u32)).is_ok()
}

/// Ties scenes into a plotline that are not part of it yet.
fn tie(cx: &mut Cx, line: PlotlineId, scenes: &[NodeId]) {
    let new: Vec<_> = scenes.iter().filter(|s| !cx.book.node(**s).plotlines.contains(&line)).collect();
    if !new.is_empty() {
        cx.edit("add to plotline", |b| {
            new.into_iter().for_each(|s| _ = b.node_mut(*s).plotlines.insert(line));
        });
    }
}

impl Layer for Plotlines {
    fn about(&self) -> About {
        About {
            id: "plotlines",
            icon: icons::ROUTE,
            name: tr("Plotlines"),
            hint: tr("The plots as threads through all books"),
        }
    }
    fn prepare(&mut self, line: &Line, cx: &Cx) {
        self.story = line.story.clone();
        self.all = cx.prefs.loom.all.contains(self.about().id);
        self.long = long_rest(&self.story);
        self.tying = None;
        self.choose();
    }
    fn brief(&self, story: &Story, _: &Cx) -> Vec<Mark> {
        Mark::crowd(story.scenes.len(), story.plotlines.iter().map(|t| &t.scenes[..]))
    }
    fn height(&self) -> f32 {
        match self.lanes.len() + self.above() {
            0 => EMPTY,
            rows => rows as f32 * LANE,
        }
    }
    fn empty(&self) -> &'static str {
        tr("Plotlines tie scenes together that belong to the same plot.")
    }
    fn head(&mut self, ui: &mut Ui, cx: &mut Cx, stage: &Stage) {
        self.names(ui, cx, stage);
    }
    fn picked(&mut self) -> Option<Target> {
        self.picked.take()
    }
    fn tools(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        // Without any plotline the button is below, beside the invitation.
        if !self.lanes.is_empty() && widgets::quiet(ui, &t, icons::PLUS, tr("New plotline")).clicked() {
            self.name_new();
        }
        let count = self.story.plotlines.len();
        if count > FIRST {
            let (icon, label) = if self.all {
                (icons::CHEVRON_UP, tr("Show fewer").to_owned())
            } else {
                (icons::CHEVRON_DOWN, format!("{} {count}", tr("Show all")))
            };
            if widgets::quiet(ui, &t, icon, &label).clicked() {
                self.all = !self.all;
                cx.prefs.loom.set_all(self.about().id, self.all);
                self.choose();
            }
        }
    }

    fn paint(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        self.draw(p, cx, stage);
    }

    fn hit(&self, _: &Cx, stage: &Stage, at: Pos2) -> Option<Target> {
        if let Some((_, id)) = self.words.borrow().iter().find(|(r, _)| r.contains(at)) {
            return Some(Target::Thread(*id));
        }
        let (lane, line, thread) = self.lane_at(stage, at.y)?;
        if let Some(scene) = Self::knot_at(stage, thread, self.middle(stage, lane), at) {
            let id = stage.story.scenes[scene].id;
            let there = holds(thread, scene);
            return Some(if there {
                Target::Node(id)
            } else {
                Target::Crossing(ThreadId::Plotline(line), id)
            });
        }
        let (first, last) = (*thread.scenes.first()? as usize, *thread.scenes.last()? as usize);
        let along = stage.axis.cells(&(first..last + 1)).expand(4.0);
        along.contains(at.x).then_some(Target::Thread(thread.id))
    }

    fn place(&self, stage: &Stage, target: Target) -> Option<Rect> {
        let (id, across) = match target {
            Target::Thread(id) => (id, stage.clip.x_range()),
            Target::Crossing(id, scene) => {
                let at = stage.story.position(scene)?;
                (id, stage.axis.cells(&(at..at + 1)))
            }
            _ => return None,
        };
        let lane = self.lanes.iter().position(|(line, _)| ThreadId::Plotline(*line) == id)?;
        Some(Rect::from_x_y_ranges(across, Rangef::point(self.middle(stage, lane)).expand(LANE / 2.0)))
    }

    fn click(&mut self, cx: &mut Cx, _: &Stage, target: Target) -> bool {
        let Target::Crossing(ThreadId::Plotline(line), scene) = target else { return false };
        tie(cx, line, &[scene]);
        true
    }

    fn menu(&mut self, ui: &mut Ui, cx: &mut Cx, stage: &Stage, target: Option<Target>, at: Pos2) {
        let t = cx.theme;
        let Some((_, line, thread)) = self.lane_at(stage, at.y) else {
            if widgets::menu_item(ui, &t, icons::PLUS, tr("New plotline"), None).clicked() {
                self.name_new();
            }
            return;
        };
        let name = names::name_of(thread);
        match target {
            Some(Target::Node(scene)) => {
                let label = format!("{} “{name}”", tr("Take out of"));
                if widgets::menu_item(ui, &t, icons::UNLINK, &label, None).clicked() {
                    cx.edit("take out of plotline", |b| b.node_mut(scene).plotlines.remove(&line));
                }
            }
            Some(Target::Crossing(_, scene)) => {
                let label = format!("{} “{name}”", tr("Add to"));
                if widgets::menu_item(ui, &t, icons::PLUS, &label, None).clicked() {
                    tie(cx, line, &[scene]);
                }
            }
            _ => self.about_line(ui, cx, line, thread),
        }
        widgets::menu_line(ui, &t);
    }

    fn grab(&mut self, _: &Cx, stage: &Stage, at: Pos2) -> bool {
        let knot = self.lane_at(stage, at.y).and_then(|(lane, line, thread)| {
            let scene = Self::knot_at(stage, thread, self.middle(stage, lane), at)?;
            holds(thread, scene).then_some(Tying { line, from: scene, to: scene })
        });
        self.tying = knot;
        self.tying.is_some()
    }
    fn pull(&mut self, cx: &mut Cx, stage: &Stage, to: Pos2, pull: Pull) {
        let Some(tying) = &mut self.tying else { return };
        if pull != Pull::Cancelled {
            tying.to = stage.axis.nearest(to.x.clamp(stage.clip.left(), stage.clip.right()));
        }
        if pull == Pull::Going {
            return;
        }
        if let Some(Tying { line, from, to }) = self.tying.take().filter(|_| pull == Pull::Dropped) {
            let passed = &stage.story.scenes[from.min(to)..=from.max(to)];
            tie(cx, line, &passed.iter().map(|s| s.id).collect::<Vec<_>>());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use loom_core::{Counts, moment::Order};

    fn layer(book: &loom_core::Book) -> Plotlines {
        let story = Rc::new(Story::new(book, Order::Reading, &mut Counts::default(), |_| true));
        let mut l = Plotlines { long: long_rest(&story), story, ..Plotlines::default() };
        l.choose();
        l
    }

    #[test]
    fn the_largest_plots_come_first_and_the_selected_one_stays() {
        let mut b = sample::huge(1);
        let small: PlotlineId = b.new_id();
        b.plotlines.insert(small, loom_core::Named { name: "Küçük".into(), ..Default::default() });
        let mut l = layer(&b);
        assert_eq!(l.lanes.len(), FIRST);
        assert!(l.lanes.is_sorted_by_key(|lane| lane.1), "in the order of the author");
        assert!(l.lanes.iter().all(|lane| lane.0 != small));
        l.keep(small);
        assert_eq!((l.lanes.len(), l.lanes.last().unwrap().0), (FIRST + 1, small));
        l.all = true;
        l.choose();
        assert_eq!(l.lanes.len(), 21);
        assert_eq!(layer(&sample::series()).lanes.len(), 6, "a few are all there");
    }

    #[test]
    fn a_long_rest_depends_on_the_size_of_the_books() {
        assert_eq!(layer(&sample::book()).long, 5);
        assert_eq!(layer(&sample::series()).long, 5);
        assert_eq!(layer(&sample::huge(2)).long, 75);
        assert_eq!(long_rest(&Story::default()), 5);
    }
}
