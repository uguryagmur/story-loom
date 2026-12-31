//! The books of the series with their parts, chapters and scenes: the ruler for everything
//! below.

use crate::{
    cx::Cx,
    i18n::tr,
    icons, theme, tree,
    views::loom::{
        card,
        layer::{About, Detail, Layer, Stage, Target},
    },
    widgets,
};
use eframe::egui::*;
use loom_core::{
    NodeId, NodeKind, Rgb,
    story::{Story, Stretch},
};
use std::{collections::HashMap, rc::Rc};

const GAP: f32 = 3.0;
/// Height of a scene, and when there is room for its title.
const SCENE: f32 = 26.0;
const TITLED: f32 = 46.0;
/// Chapters narrower than this are drawn as one band with numbers, like a ruler.
const BAND: f32 = 4.0;
/// A name is cut off only if this much of it can be read.
const READABLE: f32 = 58.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    Books,
    Parts,
    Chapters,
    Scenes,
}

struct Bar {
    stretch: Stretch,
    name: String,
    color: Rgb,
    /// How the reader counts it. A book has one only in a series.
    number: Option<usize>,
    /// How much of the goal is written.
    done: Option<f32>,
}

#[derive(Default)]
pub struct Books {
    books: Vec<Bar>,
    parts: Vec<Bar>,
    chapters: Vec<Bar>,
    /// Scenes are wide enough for their titles.
    titled: bool,
}

/// The colour of a book: its own, or the next of the palette.
pub fn color_of(book: &loom_core::Book, volume: NodeId) -> Rgb {
    let nth = book.volumes().iter().position(|v| *v == volume).unwrap_or(0);
    book.get_volume(volume).and_then(|v| v.color).unwrap_or(Rgb::nth(nth + 1))
}

/// The bars on screen.
fn seen<'a>(bars: &'a [Bar], stage: &Stage) -> &'a [Bar] {
    let from = bars.partition_point(|b| b.stretch.scenes.end <= stage.shown.start);
    let to = bars.partition_point(|b| b.stretch.scenes.start < stage.shown.end);
    &bars[from..to.max(from)]
}

/// Brightness of a stretch: full if any of its scenes is in focus. The others stay readable,
/// because the ruler tells where one is.
fn light(stage: &Stage, scenes: &Stretch) -> f32 {
    scenes.scenes.clone().map(|i| stage.focus.scene(i)).fold(0.4, f32::max)
}

impl Books {
    /// The lines from top to bottom with their heights. Books without parts have no line for them.
    fn lines(&self) -> impl Iterator<Item = (Line, f32)> {
        let scene = if self.titled { TITLED } else { SCENE };
        let all = [(Line::Books, 34.0), (Line::Parts, 20.0), (Line::Chapters, 23.0), (Line::Scenes, scene)];
        let parts = !self.parts.is_empty();
        all.into_iter().filter(move |l| parts || l.0 != Line::Parts)
    }
    fn line(&self, stage: &Stage, line: Line) -> Rangef {
        let mut top = stage.body.top();
        for (l, height) in self.lines() {
            if l == line {
                return Rangef::new(top, top + height);
            }
            top += height + GAP;
        }
        Rangef::new(top, top)
    }
    fn rect(&self, stage: &Stage, stretch: &Stretch, line: Line) -> Rect {
        Rect::from_x_y_ranges(stage.axis.cells(&stretch.scenes), self.line(stage, line))
    }

    fn book(&self, p: &Painter, stage: &Stage, bar: &Bar) {
        let t = &stage.t;
        let full = self.rect(stage, &bar.stretch, Line::Books);
        let gap = if full.width() > 6.0 { 1.0 } else { 0.0 };
        let rect = full.shrink2(vec2(gap, 0.0));
        let target = Some(Target::Node(bar.stretch.id));
        let light = light(stage, &bar.stretch);
        let mut fill = theme::mix(t.wash(bar.color), t.tint(bar.color), if t.dark() { 0.48 } else { 0.8 });
        if stage.hovered == target {
            fill = theme::mix(fill, t.tint(bar.color), 0.35);
        }
        let radius = (rect.width() / 3.0).min(9.0);
        p.rect_filled(rect, radius, stage.dimmed(fill, light));
        if stage.selected == target {
            p.rect_stroke(rect, radius, Stroke::new(2.0, t.accent), StrokeKind::Inside);
        }
        let ink = stage.dimmed(if t.dark() { t.text } else { t.raised }, light);
        // The name stays in sight while the bar reaches out of the window.
        let seen = rect.intersect(stage.clip);
        let rise = if bar.done.is_some() && seen.width() > 40.0 { 2.0 } else { 0.0 };
        let y = rect.center().y - rise;
        if let Some(number) = bar.number.filter(|_| seen.width() < 30.0) {
            // Too short for a name: the number tells which book this stretch is from.
            if seen.width() >= 8.0 {
                card::numeral(p, pos2(seen.center().x, y), number, 12.5, ink);
            }
            return;
        }
        // A smaller name, or one without the number before it, is better than half a name.
        let (plain, signed) = (11.0, if bar.number.is_some() { 32.0 } else { 11.0 });
        let fits = |(size, left): (f32, f32)| {
            let name = card::line(p, widgets::title(&bar.name, size, ink), seen.width() - left - 9.0);
            (left, name)
        };
        let mut tries = [(14.5, signed), (12.5, signed), (12.5, plain)].into_iter().map(fits);
        let (left, name) = tries.find(|(_, name)| !name.elided).unwrap_or_else(|| fits((12.5, signed)));
        if let Some(number) = bar.number.filter(|_| left == signed) {
            let at = pos2(seen.left() + 17.0, y);
            p.circle_stroke(at, 8.5, Stroke::new(1.0, ink.gamma_multiply(0.7)));
            card::numeral(p, at, number, 11.5, ink);
        }
        if !name.elided || seen.width() - left > READABLE * 0.7 {
            p.galley(pos2(seen.left() + left, y - name.size().y / 2.0), name, ink);
        }
        if let Some(done) = bar.done.filter(|_| seen.width() > 40.0) {
            let line = Rect::from_min_max(
                pos2(rect.left() + 10.0, rect.bottom() - 5.0),
                rect.right_bottom() - vec2(10.0, 3.0),
            );
            p.rect_filled(line, 1.0, stage.dimmed(Color32::from_white_alpha(56), light));
            let gold = stage.dimmed(theme::BRAND_GOLD, light);
            p.rect_filled(line.with_max_x(line.left() + line.width() * done), 1.0, gold);
        }
    }

    /// Parts and chapters: with their name if it fits, otherwise with their number. Chapters
    /// that are too narrow for that become a band with a number now and then.
    fn row(&self, p: &Painter, stage: &Stage, bars: &[Bar], line: Line) {
        let (t, y) = (&stage.t, self.line(stage, line));
        let bars = seen(bars, stage);
        let scenes: usize = bars.iter().map(|b| b.stretch.scenes.len()).sum();
        let mean = scenes as f32 / bars.len().max(1) as f32 * stage.axis.scale;
        let every = [1, 2, 5, 10, 20, 50, 100].into_iter().find(|n| *n as f32 * mean >= 24.0).unwrap_or(200);
        let mut band: Option<(Rangef, Color32)> = None;
        let mut signs = vec![];
        for bar in bars {
            let cell = stage.axis.cells(&bar.stretch.scenes);
            let light = light(stage, &bar.stretch);
            let ink = stage.dimmed(t.tint(bar.color), light);
            let wash = if line == Line::Parts {
                theme::mix(t.bg, t.tint(bar.color), if t.dark() { 0.34 } else { 0.3 })
            } else {
                t.wash(bar.color)
            };
            if cell.span() < BAND {
                let fill = stage.dimmed(wash, light);
                match &mut band {
                    Some((x, c)) if *c == fill && cell.min - x.max < 0.5 => x.max = cell.max,
                    _ => {
                        if let Some((x, c)) = band.replace((cell, fill)) {
                            p.rect_filled(Rect::from_x_y_ranges(x, y), 0.0, c);
                        }
                    }
                }
                if let Some(n) = bar.number.filter(|n| n.is_multiple_of(every)) {
                    signs.push((cell, n, ink));
                }
                continue;
            }
            let rect = Rect::from_x_y_ranges(cell, y).shrink2(vec2(0.75, 0.0));
            let target = Some(Target::Node(bar.stretch.id));
            let radius = (rect.width() / 3.0).min(5.0);
            let fill = if stage.hovered == target { theme::mix(wash, t.tint(bar.color), 0.2) } else { wash };
            p.rect_filled(rect, radius, stage.dimmed(fill, light));
            if stage.selected == target {
                p.rect_stroke(rect, radius, Stroke::new(2.0, t.accent), StrokeKind::Inside);
            }
            let seen = rect.intersect(stage.clip).shrink2(vec2(7.0, 0.0));
            if seen.width() > 16.0 {
                let name = widgets::text(&bar.name, 11.5, 550.0, ink);
                let name = card::line(p, name, seen.width());
                if !name.elided || seen.width() > READABLE {
                    p.galley(pos2(seen.left(), y.center() - name.size().y / 2.0), name, ink);
                    continue;
                }
            }
            if let Some(n) = bar.number.filter(|n| n.is_multiple_of(every) && rect.width() > 9.0) {
                let at = pos2(rect.center().x, y.center());
                p.text(at, Align2::CENTER_CENTER, n, FontId::proportional(11.0), ink);
            }
        }
        if let Some((x, c)) = band {
            p.rect_filled(Rect::from_x_y_ranges(x, y), 0.0, c);
        }
        for (cell, n, ink) in signs {
            p.vline(cell.center(), y.max - 5.0..=y.max, Stroke::new(1.0, ink));
            let at = pos2(cell.center(), y.min + 9.0);
            p.text(at, Align2::CENTER_CENTER, n, FontId::proportional(10.0), ink);
        }
    }

    fn scenes(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        let (t, y) = (&stage.t, self.line(stage, Line::Scenes));
        for i in stage.shown.clone() {
            let s = &stage.story.scenes[i];
            let gap = (stage.axis.scale * 0.07).min(1.5);
            let rect = Rect::from_x_y_ranges(stage.axis.cells(&(i..i + 1)), y).shrink2(vec2(gap, 0.0));
            let target = Some(Target::Node(s.id));
            let radius = (rect.width() / 4.0).min(6.0);
            let (hovered, selected) = (stage.hovered == target, stage.selected == target);
            let fill = if selected { theme::mix(t.raised, t.selection, 0.6) } else { t.raised };
            p.rect_filled(rect, radius, stage.at_scene(fill, i));
            let foot = Rect::from_x_y_ranges(
                rect.x_range().shrink((rect.width() * 0.12).min(6.0)),
                rect.bottom() - 5.0..=rect.bottom() - 2.5,
            );
            p.rect_filled(foot, 1.2, stage.at_scene(widgets::status_color(t, s.status), i));
            let edge = match (selected, hovered) {
                (true, _) => Stroke::new(2.0, t.accent),
                (_, true) => Stroke::new(1.0, t.accent),
                _ => Stroke::new(1.0, stage.at_scene(t.line, i)),
            };
            p.rect_stroke(rect, radius, edge, StrokeKind::Inside);
            let seen = rect.intersect(stage.clip).shrink2(vec2(8.0, 0.0));
            if self.titled && seen.width() > 24.0 {
                let n = cx.book.node(s.id);
                let empty = n.title.trim().is_empty();
                let ink = stage.at_scene(if empty { t.muted } else { t.text }, i);
                let title = if empty { tr("Untitled scene") } else { &n.title };
                let title = card::lines(p, widgets::text(title, 11.5, 550.0, ink), seen.width(), 2);
                p.with_clip_rect(stage.clip.intersect(rect)).galley(
                    pos2(seen.left(), rect.top() + 6.0),
                    title,
                    ink,
                );
            }
        }
    }

    /// Too many to tell apart: one strip that shows how far along they are.
    fn strip(&self, p: &Painter, stage: &Stage) {
        let y = self.line(stage, Line::Scenes);
        let row = Rangef::new(y.min + 5.0, y.max - 9.0);
        let mut shape = Mesh::default();
        let status = |i: usize| widgets::status_color(&stage.t, stage.story.scenes[i].status);
        stage.runs(
            |i| stage.at_scene(status(i), i),
            |x, c| shape.add_colored_rect(Rect::from_x_y_ranges(x, row), c),
        );
        p.add(shape);
        if let Some(Target::Node(id)) = stage.selected
            && let Some(at) = stage.story.position(id)
        {
            let mark = Rect::from_center_size(pos2(stage.axis.middle(at), row.center()), vec2(5.0, 20.0));
            p.rect(mark, 2.5, stage.t.accent, Stroke::new(1.0, stage.t.bg), StrokeKind::Outside);
        }
    }
}

impl Layer for Books {
    fn about(&self) -> About {
        About {
            id: "books",
            icon: icons::BOOK_OPEN,
            name: tr("Books"),
            hint: tr("The books of the series with their chapters and scenes"),
        }
    }
    fn prepare(&mut self, story: &Rc<Story>, cx: &Cx) {
        let numbers: HashMap<NodeId, Option<usize>> = tree::rows(cx.book)
            .iter()
            .filter(|r| r.kind != NodeKind::Scene)
            .map(|r| (r.id, r.number))
            .collect();
        let colors: Vec<Rgb> = cx.book.volumes().iter().map(|v| color_of(cx.book, *v)).collect();
        let bar = |stretch: &Stretch| {
            let number = numbers.get(&stretch.id).copied().flatten();
            let color = colors[story.scenes[stretch.scenes.start].book];
            let name = tree::name(cx.book, stretch.id, number);
            Bar { stretch: stretch.clone(), name, color, number, done: None }
        };
        let bars = |list: &[Stretch]| list.iter().map(bar).collect::<Vec<_>>();
        (self.books, self.parts, self.chapters) =
            (bars(&story.books), bars(&story.parts), bars(&story.chapters));
        for bar in &mut self.books {
            let id = bar.stretch.id;
            bar.number = cx.book.is_series().then(|| card::book_index(cx.book, id) + 1);
            // Of all its stretches the longest shows the goal.
            let stretches = || story.books.iter().filter(|b| b.id == id).map(|b| b.scenes.clone());
            let longest = stretches().max_by_key(ExactSizeIterator::len);
            if longest.as_ref() == Some(&bar.stretch.scenes) {
                let written: u32 = stretches().flatten().map(|i| story.scenes[i].words).sum();
                let goal = cx.book.node(id).word_goal.filter(|g| *g > 0);
                bar.done = goal.map(|g| (written as f32 / g as f32).min(1.0));
            }
        }
    }
    fn height(&self) -> f32 {
        if self.books.is_empty() { 0.0 } else { self.lines().map(|l| l.1 + GAP).sum::<f32>() - GAP }
    }
    fn empty(&self) -> &'static str {
        tr("Add a scene to see your story here.")
    }

    fn head(&mut self, ui: &mut Ui, _: &mut Cx, stage: &Stage) {
        self.titled = stage.detail == Detail::Titles;
        for (line, _) in self.lines() {
            let name = match line {
                Line::Books if self.books.iter().any(|b| b.number.is_some()) => tr("Books"),
                Line::Books => tr("Book"),
                Line::Parts => tr("Parts"),
                Line::Chapters => tr("Chapters"),
                Line::Scenes => tr("Scenes"),
            };
            let at = pos2(stage.head.left() + 16.0, self.line(stage, line).center());
            let font = FontId::proportional(12.0);
            ui.painter().text(at, Align2::LEFT_CENTER, name, font, stage.t.muted);
        }
    }

    fn paint(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        seen(&self.books, stage).iter().for_each(|bar| self.book(p, stage, bar));
        self.row(p, stage, &self.parts, Line::Parts);
        self.row(p, stage, &self.chapters, Line::Chapters);
        if stage.detail >= Detail::Scenes { self.scenes(p, cx, stage) } else { self.strip(p, stage) }
    }

    fn hit(&self, _: &Cx, stage: &Stage, at: Pos2) -> Option<Target> {
        let line = self.lines().map(|l| l.0).find(|l| self.line(stage, *l).contains(at.y))?;
        let scene = stage.axis.at(at.x)?;
        let story = stage.story;
        let id = match line {
            Line::Books => Story::around(&story.books, scene)?.id,
            Line::Parts => Story::around(&story.parts, scene)?.id,
            Line::Chapters => Story::around(&story.chapters, scene)?.id,
            Line::Scenes => story.scenes[scene].id,
        };
        Some(Target::Node(id))
    }

    fn place(&self, stage: &Stage, target: Target) -> Option<Rect> {
        let Target::Node(id) = target else { return None };
        if let Some(i) = stage.story.position(id) {
            return Some(self.rect(stage, &Stretch { id, scenes: i..i + 1 }, Line::Scenes));
        }
        let lines =
            [(&self.books, Line::Books), (&self.parts, Line::Parts), (&self.chapters, Line::Chapters)];
        lines.into_iter().find_map(|(bars, line)| {
            // Of several stretches the longest: there is the name.
            let mine = bars.iter().filter(|b| b.stretch.id == id);
            mine.max_by_key(|b| b.stretch.scenes.len()).map(|b| self.rect(stage, &b.stretch, line))
        })
    }

    fn named(&self, cx: &Cx, stage: &Stage, say: &mut dyn FnMut(Target, Rect, &str)) {
        let lines =
            [(&self.books, Line::Books), (&self.parts, Line::Parts), (&self.chapters, Line::Chapters)];
        for (bars, line) in lines {
            for bar in seen(bars, stage) {
                let rect = self.rect(stage, &bar.stretch, line);
                if rect.width() > 14.0 {
                    say(Target::Node(bar.stretch.id), rect, &bar.name);
                }
            }
        }
        if stage.detail >= Detail::Scenes {
            for i in stage.shown.clone() {
                let id = stage.story.scenes[i].id;
                let title = &cx.book.node(id).title;
                let title = if title.trim().is_empty() { tr("Untitled scene") } else { title };
                say(
                    Target::Node(id),
                    self.rect(stage, &Stretch { id, scenes: i..i + 1 }, Line::Scenes),
                    title,
                );
            }
        }
    }
}
