//! Draws the weave: pale threads at the back, then those who are there, then the knots that
//! hold them together in a scene.

use super::{
    Characters, light,
    ribbon::{Point, ribbon},
    weave::{Lines, Spot},
};
use crate::{
    theme::{self, Theme},
    views::loom::layer::{Stage, Target},
    widgets,
};
use eframe::egui::*;
use loom_core::story::Thread;

/// Height of a name.
pub const NAME: f32 = 16.0;

/// Shared by all threads in this frame.
struct Pen<'a> {
    lines: &'a Lines<'a>,
    stage: &'a Stage<'a>,
    columns: Vec<f32>,
    first: usize,
}

impl Pen<'_> {
    /// The brightness of a thread in a column.
    fn light(&self, thread: &Thread) -> impl Fn(usize) -> f32 {
        let selected = self.stage.selected == Some(Target::Thread(thread.id));
        let most = self.stage.focus.thread(thread.id);
        move |column| if selected { 1.0 } else { self.columns[column - self.first].min(most) }
    }
    fn point(&self, x: f32, spot: Spot, light: f32, color: Color32, lifted: bool) -> Point {
        let there = if lifted { 0.35 + 0.65 * spot.there } else { spot.there };
        let width = lerp(1.3..=4.2, there) + if lifted { 1.4 } else { 0.0 };
        let halo = if there > 0.0 { self.stage.t.bg.gamma_multiply(light) } else { Color32::TRANSPARENT };
        let color = color.gamma_multiply(lerp(0.4..=1.0, there.sqrt()) * light);
        Point { at: pos2(x, spot.y), width, color, halo }
    }
    /// The way of a thread through the window.
    fn way(&self, who: usize, thread: &Thread, window: Rangef, lifted: bool) -> Vec<Point> {
        let lines = self.lines;
        let color = self.stage.t.tint(thread.color);
        let light = self.light(thread);
        let xs = lines.points(who, window, |c| light(c) != light(c + 1));
        let Some(first) = xs.first() else { return vec![] };
        let mut walk = lines.walk(who, *first);
        let (mut c, last) = (self.first, self.first + self.columns.len() - 1);
        // Most points look like the one before them.
        let mut before: Option<(f32, f32, Point)> = None;
        let points = xs.iter().map(|x| {
            while c < last && lines.middle(c + 1) <= *x {
                c += 1;
            }
            let (a, b) = (light(c), light((c + 1).min(last)));
            let shine = if a == b {
                a
            } else {
                let (from, to) = (lines.middle(c), lines.middle(c + 1));
                lerp(a..=b, ((x - from) / (to - from).max(1.0)).clamp(0.0, 1.0))
            };
            let spot = walk.to(*x);
            let point = match before {
                Some((there, light, p)) if (there, light) == (spot.there, shine) => {
                    Point { at: pos2(*x, spot.y), ..p }
                }
                _ => self.point(*x, spot, shine, color, lifted),
            };
            before = Some((spot.there, shine, point));
            point
        });
        points.collect()
    }
}

/// Splits a way into the parts on which a thread is away and those on which it is there.
fn draw(points: &[Point], pale: &mut Mesh, strong: &mut Mesh, clip: Rangef, soft: f32) {
    let away = |p: &[Point]| p.iter().all(|p| p.halo == Color32::TRANSPARENT);
    let mut from = 0;
    for i in 1..points.len() {
        let last = i + 1 == points.len();
        if last || away(&points[i - 1..=i]) != away(&points[i..=i + 1]) {
            let run = &points[from..=i];
            from = i;
            let high = run.iter().map(|p| p.at.y).fold(f32::MAX, f32::min);
            let low = run.iter().map(|p| p.at.y).fold(f32::MIN, f32::max);
            if low > clip.min - 4.0 && high < clip.max + 4.0 {
                ribbon(if away(run) { pale } else { strong }, run, soft);
            }
        }
    }
}

impl Characters {
    pub(super) fn paint_weave(&self, p: &Painter, stage: &Stage) {
        self.weave.glide(p.ctx(), stage.axis.scale);
        let Some(lines) = self.weave.at(stage) else { return };
        let shown = lines.shown();
        let brightest = |c: usize| {
            let scenes = lines.level.columns.scenes[c].clone();
            scenes.map(|i| stage.focus.scene(i)).fold(0.0, f32::max)
        };
        let columns = shown.clone().map(brightest).collect();
        let pen = Pen { lines: &lines, stage, columns, first: shown.start };
        let soft = 1.0 / p.pixels_per_point();
        let (mut pale, mut strong) = (Mesh::default(), Mesh::default());
        let raised = |who: &usize| self.lifted(stage, *who);
        let window = stage.clip.x_range().expand(8.0);
        let high = stage.clip.y_range().expand(8.0);
        let on_screen = |who: &usize| {
            lines.ends(*who).intersects(stage.clip.x_range())
                && lines.height_in(*who, window).intersects(high)
        };
        let people = (0..self.shown.len()).filter(on_screen);
        let (top, others): (Vec<_>, Vec<_>) = people.partition(raised);
        for (list, lifted) in [(&others, false), (&top, true)] {
            for who in list {
                let way = pen.way(*who, self.person(*who), window, lifted);
                draw(&way, &mut pale, &mut strong, stage.clip.y_range(), soft);
            }
        }
        for mesh in [pale, strong].into_iter().filter(|m| !m.is_empty()) {
            p.add(Shape::mesh(mesh));
        }
        if lines.scenes() {
            let part = 1.0 - lines.far.map_or(0.0, |f| f.1);
            shown.for_each(|c| self.knots(p, &pen, c, part));
        }
        self.names(p, &lines, stage);
    }

    /// The capsules around those who are in a scene, with a dot for everybody.
    fn knots(&self, p: &Painter, pen: &Pen, column: usize, part: f32) {
        let (stage, lines, t) = (pen.stage, pen.lines, &pen.stage.t);
        let scene = lines.level.columns.scenes[column].start;
        let node = Some(Target::Node(stage.story.scenes[scene].id));
        let marked = stage.hovered == node || stage.selected == node;
        let half = (stage.axis.cells(&(scene..scene + 1)).span() * 0.2).clamp(3.6, 6.0);
        let x = lines.middle(column);
        for (group, y) in lines.groups(column) {
            let light = pen.columns[column - pen.first] * part;
            let rect = Rect::from_x_y_ranges(Rangef::point(x).expand(half), y.expand(half + 0.6));
            if !rect.intersects(stage.clip) {
                continue;
            }
            let line = if marked { t.accent } else { theme::mix(t.bg, t.text, 0.62) };
            let line = Stroke::new(if marked { 2.0 } else { 1.2 }, stage.dimmed(line, light));
            p.rect(rect, half, stage.dimmed(t.raised, light), line, StrokeKind::Middle);
            for who in (0..self.shown.len()).filter(|w| lines.level.columns.group(column, *w) == group) {
                let person = self.person(who);
                let at = pos2(x, lines.spot(column, who).y);
                let color = t.tint(person.color).gamma_multiply(pen.light(person)(column) * part);
                if self.tellers[scene] == Some(person.id) {
                    p.circle_filled(at, half - 0.6, color);
                    p.circle_filled(at, half * 0.36, stage.dimmed(t.raised, light));
                } else {
                    p.circle_filled(at, half * 0.52, color);
                }
            }
        }
    }

    /// The names at the start of the threads, where there is room for them.
    fn names(&self, p: &Painter, lines: &Lines, stage: &Stage) {
        let mut labels = self.labels.borrow_mut();
        labels.clear();
        for who in 0..self.shown.len() {
            let start = lines.ends(who).min;
            if !stage.clip.x_range().contains(start) {
                continue;
            }
            let person = self.person(who);
            let light = light(stage, person.id, self.first(who));
            let color = stage.t.tint(person.color).gamma_multiply(light);
            let y = lines.along(who, start).y;
            let Some(rect) = self.name_at_start(p, lines, stage, who) else {
                // The name is in the head: a fine line leads to it.
                let line = Stroke::new(1.0, color.gamma_multiply(0.55));
                p.hline(stage.clip.left()..=start, y, line);
                continue;
            };
            if labels.iter().any(|(r, _)| r.intersects(rect.shrink2(vec2(0.0, 4.0)))) {
                continue;
            }
            let back = stage.t.bg.gamma_multiply(0.94);
            p.rect_filled(rect.shrink2(vec2(0.0, 1.0)), 4.0, back);
            let line = p.layout_job(self.name(&stage.t, who, self.lifted(stage, who), color));
            p.galley(pos2(rect.left() + 4.0, y - line.size().y / 2.0), line, color);
            labels.push((rect, who));
        }
    }
    pub(super) fn name(&self, t: &Theme, who: usize, strong: bool, color: Color32) -> text::LayoutJob {
        let color = if strong { theme::mix(color, t.text, 0.3) } else { color };
        let text = widgets::text(&self.person(who).name, 12.0, if strong { 700.0 } else { 600.0 }, color);
        let mut job = text::LayoutJob::default();
        text.append_to(&mut job, &Style::default(), FontSelection::Default, Align::Center);
        job.wrap = text::TextWrapping::truncate_at_width(130.0);
        job
    }
    /// The place of a name left of the start of its thread, if that is on screen.
    pub(super) fn name_at_start(
        &self,
        p: &Painter,
        lines: &Lines,
        stage: &Stage,
        who: usize,
    ) -> Option<Rect> {
        let start = lines.ends(who).min;
        let wide = p.layout_job(self.name(&stage.t, who, false, stage.t.text)).size().x + 8.0;
        let y = Rangef::point(lines.along(who, start).y).expand(NAME / 2.0);
        let rect = Rect::from_x_y_ranges(start - wide - 2.0..=start - 2.0, y);
        let free = lines.free_from(who).max(stage.clip.left());
        (rect.left() >= free && start <= stage.clip.right()).then_some(rect)
    }
}
