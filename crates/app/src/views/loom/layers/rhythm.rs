//! How long the scenes are, and who tells them.

use crate::{
    cx::Cx,
    i18n::{count, tr},
    icons, tree,
    views::loom::{
        brief::{Ink, Mark},
        card,
        layer::{About, Detail, Layer, Stage, Target},
        line::Line,
    },
    widgets,
};
use eframe::egui::*;
use loom_core::{
    Rgb, SheetId, Status,
    story::{Story, ThreadId},
};
use std::{collections::HashMap, ops::Range};

/// Height of the bars.
const GRAPH: f32 = 72.0;
/// Between the bars and the voices.
const GAP: f32 = 12.0;
/// Height of the line of a voice.
const VOICE: f32 = 19.0;
/// Voices shown before "Show all".
const FEW: usize = 5;
/// Far out, chapters are joined until they are this wide.
const STEP: f32 = 9.0;
/// Fewer scenes without a voice are never too long.
const SHORT: u32 = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum By {
    #[default]
    Teller,
    Status,
    Book,
}
impl By {
    const ALL: [Self; 3] = [Self::Teller, Self::Status, Self::Book];
    /// Names it in the settings. Never change it.
    fn id(self) -> &'static str {
        match self {
            Self::Teller => "teller",
            Self::Status => "status",
            Self::Book => "book",
        }
    }
}

/// Someone who tells scenes.
struct Voice {
    who: SheetId,
    name: String,
    color: Rgb,
    scenes: Vec<u32>,
    /// Where it is missing for too long: the scenes before and after.
    gaps: Vec<(u32, u32)>,
}

/// A chapter, or some neighbouring scenes outside of chapters.
struct Unit {
    scenes: Range<usize>,
    /// Words of all its scenes.
    words: u32,
    /// What most of its scenes have.
    teller: Option<usize>,
    status: Status,
}

#[derive(Default)]
pub struct Rhythm {
    by: By,
    everyone: bool,
    /// The one who tells most first.
    voices: Vec<Voice>,
    /// Of every scene, as an index of `voices`.
    tellers: Vec<Option<usize>>,
    units: Vec<Unit>,
    colors: Vec<Rgb>,
    /// Words of an average scene that has been written.
    mean: f32,
    /// Words of a bar of full height.
    top: f32,
}

impl Rhythm {
    fn shown(&self) -> usize {
        match self.by {
            By::Teller if self.everyone => self.voices.len(),
            By::Teller => self.voices.len().min(FEW),
            _ => 0,
        }
    }
    fn color(&self, stage: &Stage, scene: usize, teller: Option<usize>, status: Status) -> Color32 {
        let t = &stage.t;
        match self.by {
            By::Teller => teller.map_or(t.faint, |v| t.tint(self.voices[v].color)),
            By::Status => widgets::status_color(t, status),
            By::Book => t.tint(self.colors[stage.story.scenes[scene].book]),
        }
    }
    fn graph(stage: &Stage) -> Rangef {
        Rangef::new(stage.body.top(), stage.body.top() + GRAPH)
    }
    fn voice(stage: &Stage, nth: usize) -> Rangef {
        let top = stage.body.top() + GRAPH + GAP + nth as f32 * VOICE;
        Rangef::new(top, top + VOICE)
    }
    /// The top of a bar for so many words.
    fn y(&self, stage: &Stage, words: f32) -> f32 {
        Self::graph(stage).max - (words / self.top).min(1.0) * (GRAPH - 6.0)
    }

    fn bars(&self, p: &Painter, stage: &Stage) {
        let (t, foot) = (&stage.t, Self::graph(stage).max);
        for i in stage.shown.clone() {
            let s = &stage.story.scenes[i];
            let gap = (stage.axis.scale * 0.12).clamp(0.5, 3.0);
            let x = stage.axis.cells(&(i..i + 1)).shrink(gap);
            let color = self.color(stage, i, self.tellers[i], s.status);
            if s.words == 0 {
                // Not written yet: a mark on the ground.
                let mark = Rect::from_x_y_ranges(x, foot - 2.0..=foot);
                p.rect_filled(mark, 1.0, stage.at_scene(color.gamma_multiply(0.5), i));
                continue;
            }
            let rect = Rect::from_x_y_ranges(x, self.y(stage, s.words as f32).min(foot - 2.0)..=foot);
            let on = [stage.hovered, stage.selected].contains(&Some(Target::Node(s.id)));
            let fill = if on { color } else { color.gamma_multiply(0.78) };
            let round = (x.span() / 3.0).min(4.0) as u8;
            let radius = CornerRadius { nw: round, ne: round, sw: 0, se: 0 };
            p.rect_filled(rect, radius, stage.at_scene(fill, i));
            if s.words as f32 > self.top * 1.02 {
                // Longer than there is room: the bar is broken.
                let y = rect.top() + 7.0;
                p.line_segment([pos2(x.min, y + 1.5), pos2(x.max, y - 1.5)], Stroke::new(2.0, t.bg));
            }
            if stage.detail == Detail::Titles && rect.height() > 20.0 {
                let ink = stage.at_scene(if t.dark() { t.bg } else { t.raised }, i);
                let at = pos2(rect.center().x, foot - 10.0);
                let words = widgets::number(s.words as usize);
                p.text(at, Align2::CENTER_CENTER, words, FontId::proportional(11.0), ink);
            }
        }
    }

    /// A smooth line through the average length of the scenes of every chapter.
    fn area(&self, p: &Painter, stage: &Stage) {
        // As many chapters together as it takes, always the same ones while scrolling.
        let mean = stage.axis.len() as f32 / self.units.len().max(1) as f32 * stage.axis.scale;
        let size = (STEP / mean).ceil().max(1.0) as usize;
        let mut hills = vec![];
        for (nth, units) in self.units.chunks(size).enumerate() {
            let scenes = units[0].scenes.start..units[units.len() - 1].scenes.end;
            let near = nth > 0 && scenes.start > stage.shown.end + (scenes.len() * 2);
            if near {
                break;
            }
            if scenes.end + scenes.len() * 2 < stage.shown.start {
                continue;
            }
            let words: u32 = units.iter().map(|u| u.words).sum();
            let light = scenes.clone().map(|i| stage.focus.scene(i)).sum::<f32>() / scenes.len() as f32;
            let unit = &units[units.len() / 2];
            let color = self.color(stage, unit.scenes.start, unit.teller, unit.status);
            let x = stage.axis.cells(&scenes);
            hills.push((x, self.y(stage, words as f32 / scenes.len() as f32), stage.dimmed(color, light)));
        }
        let (Some(first), Some(last)) = (hills.first(), hills.last()) else { return };
        let (from, to) = (first.0.min.max(stage.clip.left()), last.0.max.min(stage.clip.right()));
        let height = |at: usize, x: f32| {
            let (own, y) = (hills[at].0.center(), hills[at].1);
            let other = if x < own { at.checked_sub(1) } else { Some(at + 1) };
            let Some(other) = other.and_then(|o| hills.get(o)) else { return y };
            let way = ((x - own) / (other.0.center() - own)).clamp(0.0, 1.0);
            y + (other.1 - y) * way * way * (3.0 - 2.0 * way)
        };
        let foot = Self::graph(stage).max;
        let (mut shape, mut ridge) = (Mesh::default(), vec![]);
        let (mut at, mut x) = (0, from);
        while x < to {
            while at + 1 < hills.len() && hills[at].0.max <= x {
                at += 1;
            }
            // A new colour starts exactly where its chapter does.
            let end = (x + 2.0).min(to).min(hills[at].0.max.max(x + 0.25));
            let (left, right, color) = (height(at, x), height(at, end), hills[at].2);
            let n = shape.vertices.len() as u32;
            for (x, y, color) in [
                (x, left, color.gamma_multiply(0.72)),
                (end, right, color.gamma_multiply(0.72)),
                (x, foot, color.gamma_multiply(0.3)),
                (end, foot, color.gamma_multiply(0.3)),
            ] {
                shape.colored_vertex(pos2(x, y), color);
            }
            shape.add_triangle(n, n + 1, n + 2);
            shape.add_triangle(n + 1, n + 2, n + 3);
            ridge.push(pos2(x, left));
            x = end;
        }
        p.add(shape);
        p.add(Shape::line(ridge, Stroke::new(1.25, stage.t.muted)));
    }

    /// The scenes that a voice tells, and dots with a number where it is missing for too long.
    fn course(&self, p: &Painter, stage: &Stage, nth: usize) {
        let (t, voice, y) = (&stage.t, &self.voices[nth], Self::voice(stage, nth));
        let id = ThreadId::Character(voice.who);
        let color = t.tint(voice.color);
        let mut shape = Mesh::default();
        let shown = |s: u32| (s as usize) < stage.shown.end && stage.shown.start <= s as usize;
        if let (Some(first), Some(last)) = (voice.scenes.first(), voice.scenes.last()) {
            let x = Rangef::new(stage.axis.middle(*first as usize), stage.axis.middle(*last as usize));
            let x = x.min.max(stage.clip.left())..=x.max.min(stage.clip.right());
            let faint = stage.of_thread(color.gamma_multiply(0.28), id);
            shape.add_colored_rect(Rect::from_x_y_ranges(x, y.center() - 0.5..=y.center() + 0.5), faint);
        }
        let mut last = f32::MIN;
        for s in voice.scenes.iter().filter(|s| shown(**s)) {
            let mut x = stage.axis.cells(&(*s as usize..*s as usize + 1));
            x = if x.span() < 2.0 {
                Rangef::point(x.center()).expand(1.0)
            } else {
                x.shrink(x.span() * 0.06)
            };
            if x.max - last < 0.75 {
                continue; // on top of the one before
            }
            last = x.max;
            let bar = Rect::from_x_y_ranges(x, y.shrink(5.0));
            let ink = stage.at_scene(stage.of_thread(color, id), *s as usize);
            shape.add_colored_rect(bar, ink);
        }
        p.add(shape);
        for (from, to) in &voice.gaps {
            let x = Rangef::new(stage.axis.x(*from as usize + 1), stage.axis.x(*to as usize)).shrink(3.0);
            let x = Rangef::new(x.min.max(stage.clip.left()), x.max.min(stage.clip.right()));
            if x.span() < 18.0 {
                continue;
            }
            let ink = stage.of_thread(t.danger, id);
            let away = (to - from - 1) as usize;
            let mut label = card::line(p, widgets::text(widgets::number(away), 10.5, 600.0, ink), 60.0);
            let long = count!(away, "{n} scene without##this narrator", "{n} scenes without##this narrator");
            if x.span() > 170.0 {
                label = card::line(p, widgets::text(long, 10.5, 600.0, ink), 160.0);
            }
            let room = Rect::from_center_size(pos2(x.center(), y.center()), label.size() + vec2(8.0, 0.0));
            // The line of the voice stops where it is missing.
            let hole = Rect::from_x_y_ranges(x, y.center() - 1.5..=y.center() + 1.5);
            p.rect_filled(hole, 0.0, t.bg);
            let mut dots = Mesh::default();
            let mut at = x.min + 1.0;
            while at < x.max {
                if !room.x_range().contains(at) {
                    dots.add_colored_rect(
                        Rect::from_center_size(pos2(at, y.center()), Vec2::splat(1.8)),
                        ink,
                    );
                }
                at += 5.0;
            }
            p.add(dots);
            p.galley(room.center() - label.size() / 2.0, label, ink);
        }
    }
}

/// Pauses that stand out: at least [`SHORT`] scenes, and three times what is usual for it.
fn gaps(scenes: &[u32]) -> Vec<(u32, u32)> {
    let pairs = || scenes.windows(2).map(|w| (w[0], w[1]));
    let mut usual: Vec<u32> = pairs().map(|(a, b)| b - a).collect();
    usual.sort_unstable();
    let usual = usual.get(usual.len() / 2).copied().unwrap_or(0);
    pairs().filter(|(a, b)| b - a > SHORT.max(usual * 3)).collect()
}

/// What occurs most often; the first of several.
fn most<T: PartialEq + Copy>(all: impl Iterator<Item = T>) -> Option<T> {
    let mut found: Vec<(T, usize)> = vec![];
    for one in all {
        match found.iter_mut().find(|f| f.0 == one) {
            Some(f) => f.1 += 1,
            None => found.push((one, 1)),
        }
    }
    found.iter().rev().max_by_key(|f| f.1).map(|f| f.0)
}

impl Layer for Rhythm {
    fn about(&self) -> About {
        About {
            id: "rhythm",
            icon: icons::ACTIVITY,
            name: tr("Rhythm"),
            hint: tr("How long the scenes are, and who tells them"),
        }
    }

    fn prepare(&mut self, line: &Line, cx: &Cx) {
        let story = &line.story;
        self.by = By::ALL.into_iter().find(|by| by.id() == cx.prefs.loom.rhythm).unwrap_or_default();
        self.everyone = cx.prefs.loom.all.contains(self.about().id);
        let mut told: HashMap<SheetId, Vec<u32>> = HashMap::new();
        for (i, node) in line.nodes.iter().enumerate() {
            if let Some(who) = node.pov.filter(|p| cx.book.sheets.contains_key(p)) {
                told.entry(who).or_default().push(i as u32);
            }
        }
        self.voices = told
            .into_iter()
            .map(|(who, scenes)| {
                let sheet = &cx.book.sheets[&who];
                Voice { who, name: card::named(&sheet.name), color: sheet.color, gaps: gaps(&scenes), scenes }
            })
            .collect();
        self.voices.sort_by_key(|v| (std::cmp::Reverse(v.scenes.len()), v.who));
        self.tellers = vec![None; story.scenes.len()];
        for (nth, voice) in self.voices.iter().enumerate() {
            voice.scenes.iter().for_each(|s| self.tellers[*s as usize] = Some(nth));
        }
        self.units.clear();
        let mut at = 0;
        while at < story.scenes.len() {
            let next = story.chapters.partition_point(|c| c.scenes.end <= at);
            let scenes = match story.chapters.get(next) {
                Some(c) if c.scenes.contains(&at) => at..c.scenes.end,
                Some(c) => at..c.scenes.start.min(at + SHORT as usize),
                None => at..story.scenes.len().min(at + SHORT as usize),
            };
            let inside = &story.scenes[scenes.clone()];
            at = scenes.end;
            self.units.push(Unit {
                words: inside.iter().map(|s| s.words).sum(),
                teller: most(self.tellers[scenes.clone()].iter().copied()).flatten(),
                status: most(inside.iter().map(|s| s.status)).unwrap_or_default(),
                scenes,
            });
        }
        self.colors = cx.book.volumes().iter().map(|v| tree::color_of(cx.book, *v)).collect();
        let written = || story.scenes.iter().map(|s| s.words as f32).filter(|w| *w > 0.0);
        self.mean = written().sum::<f32>() / written().count().max(1) as f32;
        // One very long scene must not press all others to the ground, and scenes that are all
        // alike must not fill the whole height.
        self.top = written().fold(0.0, f32::max).clamp(self.mean * 1.6, self.mean * 3.0).max(1.0);
    }

    fn brief(&self, story: &Story, _: &Cx) -> Vec<Mark> {
        let ink = |scene: usize| match self.by {
            By::Teller => self.tellers[scene].map_or(Ink::Quiet, |v| Ink::Of(self.voices[v].color)),
            By::Status => Ink::Status(story.scenes[scene].status),
            By::Book => Ink::Of(self.colors[story.scenes[scene].book]),
        };
        let high = |words: u32| (words as f32 / self.top).min(1.0);
        story.scenes.iter().enumerate().map(|(i, s)| Mark { ink: ink(i), high: high(s.words) }).collect()
    }
    fn height(&self) -> f32 {
        match (self.mean > 0.0 || !self.voices.is_empty(), self.shown()) {
            (false, _) => 0.0,
            (_, 0) => GRAPH,
            (_, voices) => GRAPH + GAP + voices as f32 * VOICE,
        }
    }
    fn empty(&self) -> &'static str {
        tr("The rhythm of the story shows once there are words.")
    }

    fn head(&mut self, ui: &mut Ui, cx: &mut Cx, stage: &Stage) {
        let (t, left) = (&stage.t, stage.head.left() + 16.0);
        if self.mean > 0.0 {
            let y = self.y(stage, self.mean);
            let words = widgets::number(self.mean.round() as usize);
            let room = stage.head.width() - 30.0;
            let line = widgets::line(ui, widgets::text(words, 12.5, 600.0, t.accent), room);
            let right = stage.head.right() - 8.0;
            let from = right - line.size().x;
            widgets::paint_line(ui, from, y, line);
            let what = match cx.book.language.counts_characters() {
                true => tr("average characters##length of the scenes"),
                false => tr("average words"),
            };
            let what = WidgetText::from(widgets::text(what, 12.0, 450.0, t.muted));
            let what = what.into_galley(ui, Some(TextWrapMode::Wrap), from - left - 6.0, TextStyle::Body);
            widgets::paint_line(ui, left, y, what);
        }
        for (nth, voice) in self.voices.iter().enumerate().take(self.shown()) {
            let y = Self::voice(stage, nth);
            if y.max < stage.clip.top() || y.min > stage.clip.bottom() {
                continue;
            }
            let id = ThreadId::Character(voice.who);
            let on = [stage.hovered, stage.selected].contains(&Some(Target::Thread(id)));
            // Names stay readable, because one may want to click the next.
            let light = stage.focus.thread(id).max(0.55);
            let ink = stage.dimmed(if on { t.text } else { t.muted }, light);
            let dot = pos2(left + 4.0, y.center());
            ui.painter().circle_filled(dot, 3.5, stage.dimmed(t.tint(voice.color), light));
            let name = widgets::text(&voice.name, 12.0, if on { 600.0 } else { 450.0 }, ink);
            let line = widgets::line(ui, name, stage.head.right() - left - 22.0);
            widgets::paint_line(ui, left + 14.0, y.center(), line);
        }
    }

    fn tools(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        if self.height() == 0.0 {
            return;
        }
        // From right to left, like the strip.
        let kinds = [
            (By::Book, "", tr("Book")),
            (By::Status, "", tr("Status##of a scene")),
            (By::Teller, "", tr("Who tells it")),
        ];
        if widgets::segmented(ui, &t, &mut self.by, &kinds) {
            cx.prefs.loom.rhythm = self.by.id().to_owned();
        }
        if self.by == By::Teller && self.voices.len() > FEW {
            let label = if self.everyone {
                tr("Show fewer").to_owned()
            } else {
                tr!("Show all {n}", n = self.voices.len())
            };
            if widgets::quiet(ui, &t, "", &label).clicked() {
                self.everyone = !self.everyone;
                cx.prefs.loom.set_all(self.about().id, self.everyone);
            }
        }
    }

    fn paint(&self, p: &Painter, _: &Cx, stage: &Stage) {
        let graph = Self::graph(stage);
        if graph.max >= stage.clip.top() {
            if stage.detail >= Detail::Scenes {
                self.bars(p, stage)
            } else {
                self.area(p, stage)
            }
            let x = Rangef::new(
                stage.axis.x(0).max(stage.clip.left()),
                stage.axis.x(stage.axis.len()).min(stage.clip.right()),
            );
            p.hline(x, graph.max, Stroke::new(1.0, stage.t.line));
            if self.mean > 0.0 {
                p.hline(x, self.y(stage, self.mean), Stroke::new(1.0, stage.t.accent.gamma_multiply(0.7)));
            }
        }
        for nth in 0..self.shown() {
            let y = Self::voice(stage, nth);
            if y.max >= stage.clip.top() && y.min <= stage.clip.bottom() {
                self.course(p, stage, nth);
            }
        }
    }

    fn hit(&self, _: &Cx, stage: &Stage, at: Pos2) -> Option<Target> {
        let scene = stage.axis.at(at.x).filter(|_| self.height() > 0.0)?;
        if Self::graph(stage).contains(at.y) {
            let chapter = Story::around(&stage.story.chapters, scene).filter(|_| stage.detail == Detail::Far);
            return Some(Target::Node(chapter.map_or(stage.story.scenes[scene].id, |c| c.id)));
        }
        let nth = (0..self.shown()).find(|n| Self::voice(stage, *n).contains(at.y))?;
        Some(Target::Thread(ThreadId::Character(self.voices[nth].who)))
    }

    fn place(&self, stage: &Stage, target: Target) -> Option<Rect> {
        let Target::Thread(ThreadId::Character(who)) = target else { return None };
        let nth = self.voices.iter().take(self.shown()).position(|v| v.who == who)?;
        let rect = Rect::from_x_y_ranges(stage.body.x_range(), Self::voice(stage, nth));
        Some(rect).filter(|r| stage.clip.contains(r.center()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pause_is_long_compared_with_the_others() {
        assert_eq!(gaps(&[]), []);
        assert_eq!(gaps(&[3]), []);
        assert_eq!(gaps(&[0, 2, 3, 5, 30, 31]), [(5, 30)]);
        assert_eq!(gaps(&[0, 7, 14]), [], "nobody misses someone for seven scenes");
        assert_eq!(gaps(&[0, 20, 40, 60, 90]), [], "comes back rarely, but always");
        assert_eq!(gaps(&[0, 20, 40, 60, 160]), [(60, 160)]);
    }

    #[test]
    fn the_most_frequent_wins() {
        assert_eq!(most([1, 2, 2, 3].into_iter()), Some(2));
        assert_eq!(most([1, 2].into_iter()), Some(1), "the first of equals");
        assert_eq!(most(std::iter::empty::<u8>()), None);
    }
}
