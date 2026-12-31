//! The books of the series with their chapters and scenes: the ruler for everything below.

use crate::{
    cx::Cx,
    i18n::tr,
    icons, theme, tree,
    views::loom::layer::{About, Detail, Layer, Stage, Target},
    widgets,
};
use eframe::egui::*;
use loom_core::{
    NodeId, Rgb,
    story::{Story, Stretch},
};
use std::rc::Rc;

const BOOK: f32 = 34.0;
const CHAPTER: f32 = 24.0;
const SCENE: f32 = 26.0;
const GAP: f32 = 3.0;

struct Bar {
    stretch: Stretch,
    name: String,
    color: Rgb,
    /// How much of the goal is written.
    done: Option<f32>,
}

#[derive(Default)]
pub struct Books {
    books: Vec<Bar>,
    chapters: Vec<Bar>,
}

/// The colour of a book: its own, or the next of the palette.
pub fn color_of(book: &loom_core::Book, volume: NodeId) -> Rgb {
    let nth = book.volumes().iter().position(|v| *v == volume).unwrap_or(0);
    book.get_volume(volume).and_then(|v| v.color).unwrap_or(Rgb::nth(nth + 1))
}

impl Books {
    fn row(stage: &Stage, row: usize) -> Rangef {
        let tops = [0.0, BOOK + GAP, BOOK + CHAPTER + 2.0 * GAP];
        let top = stage.body.top() + tops[row];
        Rangef::new(top, top + [BOOK, CHAPTER, SCENE][row])
    }
    fn rect(stage: &Stage, stretch: &Stretch, row: usize) -> Rect {
        Rect::from_x_y_ranges(stage.axis.cells(&stretch.scenes), Self::row(stage, row))
    }

    fn bar(&self, p: &Painter, stage: &Stage, bar: &Bar, row: usize) {
        let gap = if row == 0 { 1.5 } else { 0.75 };
        let rect = Self::rect(stage, &bar.stretch, row).shrink2(vec2(gap, 0.0));
        if rect.width() < 0.5 {
            return;
        }
        let t = &stage.t;
        let target = Some(Target::Node(bar.stretch.id));
        let light = bar.stretch.scenes.clone().map(|i| stage.focus.scene(i)).fold(0.0, f32::max);
        let strong = if row == 0 { 1.0 } else { 0.0 };
        let mut fill =
            theme::mix(t.wash(bar.color), t.tint(bar.color), strong * if t.dark() { 0.3 } else { 0.72 });
        if stage.hovered == target {
            fill = theme::mix(fill, t.tint(bar.color), 0.2);
        }
        let radius = (rect.width() / 3.0).min(if row == 0 { 9.0 } else { 5.0 });
        p.rect_filled(rect, radius, stage.dimmed(fill, light));
        if let Some(done) = bar.done.filter(|_| rect.width() > 40.0) {
            let line = Rect::from_min_max(
                pos2(rect.left() + 9.0, rect.bottom() - 5.0),
                rect.right_bottom() - vec2(9.0, 3.0),
            );
            p.rect_filled(line, 1.0, Color32::from_white_alpha(50));
            p.rect_filled(line.with_max_x(line.left() + line.width() * done), 1.0, theme::BRAND_GOLD);
        }
        if stage.selected == target {
            p.rect_stroke(rect, radius, Stroke::new(2.0, t.accent), StrokeKind::Inside);
        }
        // The name stays in sight while the bar reaches out of the window.
        let seen = rect.intersect(stage.clip).shrink2(vec2(10.0, 0.0));
        if seen.width() > 22.0 {
            let on_book = if t.dark() { t.text } else { t.raised };
            let name = if row == 0 {
                widgets::title(&bar.name, 14.5, stage.dimmed(on_book, light))
            } else {
                widgets::text(&bar.name, 11.5, 500.0, stage.dimmed(t.tint(bar.color), light))
            };
            let line = p.layout_job(one_line(name, seen.width()));
            let at = pos2(
                seen.left(),
                rect.center().y - line.size().y / 2.0 - if bar.done.is_some() { 2.0 } else { 0.0 },
            );
            p.galley(at, line, t.text);
        }
    }

    fn scenes(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        let (t, row) = (&stage.t, Self::row(stage, 2));
        for i in stage.shown.clone() {
            let s = &stage.story.scenes[i];
            let gap = (stage.axis.scale * 0.08).min(1.5);
            let rect = Rect::from_x_y_ranges(stage.axis.cells(&(i..i + 1)), row).shrink2(vec2(gap, 0.0));
            let target = Some(Target::Node(s.id));
            let fill = if stage.hovered == target { t.hover } else { t.raised };
            p.rect_filled(rect, 5.0, stage.at_scene(fill, i));
            let foot = rect.with_min_y(rect.bottom() - 3.0);
            p.rect_filled(foot, 1.5, stage.at_scene(widgets::status_color(t, s.status), i));
            let stroke =
                if stage.selected == target { Stroke::new(2.0, t.accent) } else { Stroke::new(1.0, t.line) };
            p.rect_stroke(rect, 5.0, stroke, StrokeKind::Inside);
            if stage.detail == Detail::Titles {
                let n = cx.book.node(s.id);
                let title = if n.title.trim().is_empty() { tr("Untitled scene") } else { &n.title };
                let color = stage.at_scene(t.text, i);
                let line =
                    p.layout_job(one_line(widgets::text(title, 11.5, 500.0, color), rect.width() - 12.0));
                p.galley(pos2(rect.left() + 6.0, rect.center().y - line.size().y / 2.0 - 1.0), line, color);
            }
        }
    }
}

fn one_line(text: RichText, width: f32) -> text::LayoutJob {
    let style = Style::default();
    let mut job = text::LayoutJob::default();
    text.append_to(&mut job, &style, FontSelection::Default, Align::Center);
    job.wrap = text::TextWrapping::truncate_at_width(width.max(1.0));
    job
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
        let titles = tree::titles(cx.book);
        let bar = |stretch: &Stretch| {
            let volume = cx.book.volume_of(stretch.id);
            let name = titles.get(&stretch.id).map(|t| t.name.clone()).unwrap_or_default();
            Bar { stretch: stretch.clone(), name, color: color_of(cx.book, volume), done: None }
        };
        self.books = story.books.iter().map(bar).collect();
        self.chapters = story.chapters.iter().map(bar).collect();
        for bar in &mut self.books {
            let id = bar.stretch.id;
            // Of all its stretches the longest shows the goal.
            let stretches = || story.books.iter().filter(|b| b.id == id).map(|b| b.scenes.clone());
            let longest = stretches().max_by_key(ExactSizeIterator::len);
            if longest.as_ref() == Some(&bar.stretch.scenes) {
                let written: u32 = stretches().flatten().map(|i| story.scenes[i].words).sum();
                let goal = cx.book.node(id).word_goal.filter(|g| *g > 0);
                bar.done = goal.map(|g| (written as f32 / g as f32).min(1.0));
            }
            if bar.name.is_empty() {
                bar.name = cx.book.name().into();
            }
        }
    }
    fn height(&self) -> f32 {
        if self.books.is_empty() { 0.0 } else { BOOK + CHAPTER + SCENE + 2.0 * GAP }
    }
    fn empty(&self) -> &'static str {
        tr("Add a scene to see your story here.")
    }

    fn head(&mut self, ui: &mut Ui, _: &mut Cx, stage: &Stage) {
        for (row, name) in [tr("Books"), tr("Chapters"), tr("Scenes")].into_iter().enumerate() {
            let y = Self::row(stage, row).center();
            let font = FontId::proportional(12.0);
            ui.painter().text(
                pos2(stage.head.left() + 16.0, y),
                Align2::LEFT_CENTER,
                name,
                font,
                stage.t.muted,
            );
        }
    }

    fn paint(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        for (row, bars) in [&self.books, &self.chapters].into_iter().enumerate() {
            for bar in bars.iter().filter(|b| stage.is_shown(&b.stretch.scenes)) {
                self.bar(p, stage, bar, row);
            }
        }
        if stage.detail >= Detail::Scenes {
            return self.scenes(p, cx, stage);
        }
        // Too many to tell apart: one strip that shows how far along they are.
        let row = Self::row(stage, 2).shrink(7.0);
        let mut run: Option<(f32, Color32)> = None;
        for i in stage.shown.clone() {
            let color = stage.at_scene(widgets::status_color(&stage.t, stage.story.scenes[i].status), i);
            match run {
                Some((_, c)) if c == color => {}
                _ => {
                    if let Some((from, c)) = run {
                        p.rect_filled(Rect::from_x_y_ranges(from..=stage.axis.x(i), row), 0.0, c);
                    }
                    run = Some((stage.axis.x(i), color));
                }
            }
        }
        if let Some((from, c)) = run {
            p.rect_filled(Rect::from_x_y_ranges(from..=stage.axis.x(stage.shown.end), row), 0.0, c);
        }
    }

    fn hit(&self, _: &Cx, stage: &Stage, at: Pos2) -> Option<Target> {
        let row = (0..3).find(|r| Self::row(stage, *r).contains(at.y))?;
        let scene = stage.axis.at(at.x)?;
        let id = match row {
            0 => Story::around(&stage.story.books, scene)?.id,
            1 => Story::around(&stage.story.chapters, scene)?.id,
            _ => stage.story.scenes[scene].id,
        };
        Some(Target::Node(id))
    }

    fn place(&self, stage: &Stage, target: Target) -> Option<Rect> {
        let Target::Node(id) = target else { return None };
        if let Some(i) = stage.story.position(id) {
            return Some(Self::rect(stage, &Stretch { id, scenes: i..i + 1 }, 2));
        }
        let rows = [&self.books, &self.chapters].into_iter().enumerate();
        let mut bars = rows.flat_map(|(row, bars)| bars.iter().map(move |b| (row, b)));
        bars.find(|(_, b)| b.stretch.id == id).map(|(row, b)| Self::rect(stage, &b.stretch, row))
    }
}
