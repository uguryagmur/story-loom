//! Drawing the threads: yarn that is thick where the plot is busy and thin where it rests.

use super::{
    LANE, Plotlines, holds,
    ribbon::{Bead, Ribbon},
};
use crate::{
    cx::Cx,
    i18n::{count, tr},
    theme::{Theme, mix},
    views::loom::{
        card,
        layer::{Detail, Stage, Target},
    },
    widgets,
};
use eframe::egui::*;
use loom_core::{NodeId, story::Thread};
use std::{ops::Range, sync::Arc};

/// Distance of the points along a thread. Three of them make one turn of the yarn.
const STEP: f32 = 3.0;
/// The way on which a thread gets thin beside a knot.
const THINNING: f32 = 26.0;
/// Room that the words about a rest need.
const WORDS: f32 = 130.0;
/// The least room for the number alone.
const FEW_WORDS: f32 = 78.0;
/// Height of a scene with its title.
const TALL: f32 = 20.0;
/// The narrowest tag that still says something.
const TAG: f32 = 56.0;

/// A line of text, cut off with "…" if it does not fit. The cut moves in steps, so that zooming
/// does not lay out every title again in every frame.
pub fn line(p: &Painter, text: RichText, room: f32) -> Arc<Galley> {
    let style = Style::default();
    let mut job = text::LayoutJob::default();
    text.append_to(&mut job, &style, FontSelection::Default, Align::Center);
    job.wrap.max_width = f32::INFINITY;
    let whole = p.layout_job(job.clone());
    if whole.size().x <= room {
        return whole;
    }
    job.wrap = text::TextWrapping::truncate_at_width(((room / 8.0).floor() * 8.0).max(8.0));
    p.layout_job(job)
}

/// The indexes of the scenes on screen and of the next one on either side.
fn around(scenes: &[u32], shown: &Range<usize>) -> Range<usize> {
    let before = |end: usize| scenes.partition_point(|s| (*s as usize) < end);
    before(shown.start).saturating_sub(1)..(before(shown.end) + 1).min(scenes.len())
}

/// The three turns of the yarn: colours of its upper and lower side.
fn twist(t: &Theme, color: Color32) -> [[Color32; 2]; 3] {
    let (light, dark) = if t.dark() { (t.text, t.bg) } else { (t.raised, t.text) };
    let (light, dark) = (mix(color, light, 0.34), mix(color, dark, 0.2));
    [[light, color], [color, light], [dark, dark]]
}

/// How much of the thread is covered with scenes at Far, and how bright they are.
struct Melted {
    first: i64,
    parts: Vec<(f32, f32)>,
}
impl Melted {
    fn new(stage: &Stage, scenes: &[u32], zero: f32, along: Rangef) -> Self {
        let first = ((along.min - zero) / STEP).floor() as i64;
        let mut parts = vec![(0.0_f32, 0.0_f32); (along.span() / STEP) as usize + 2];
        for s in scenes {
            let s = *s as usize;
            let cell = stage.axis.cells(&(s..s + 1));
            let light = stage.focus.scene(s);
            let at = |x: f32| ((x - zero) / STEP).floor() as i64 - first;
            for i in at(cell.min).max(0)..=at(cell.max).min(parts.len() as i64 - 1) {
                let from = zero + (first + i) as f32 * STEP;
                let cover = (cell.max.min(from + STEP) - cell.min.max(from)).max(0.0) / STEP;
                let part = &mut parts[i as usize];
                *part = (part.0 + cover, part.1.max(light));
            }
        }
        Self { first, parts }
    }
    fn at(&self, step: i64) -> (f32, Option<f32>) {
        let part = |i: i64| usize::try_from(i).ok().and_then(|i| self.parts.get(i)).copied();
        let i = step - self.first;
        let [a, b, c] = [i - 1, i, i + 1].map(|i| part(i).unwrap_or_default());
        ((a.0 + 2.0 * b.0 + c.0) / 4.0, (b.0 > 0.0).then_some(b.1))
    }
}

impl Plotlines {
    /// 0 while the plot goes on, 1 where it is away for long.
    fn looseness(&self, away: usize) -> f32 {
        let long = self.long as f32;
        ((away as f32 - 0.35 * long) / (0.85 * long)).clamp(0.0, 1.0)
    }

    pub(super) fn draw(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        let lanes = self.shown(stage);
        let mut yarn = Ribbon::new(p);
        for (lane, _, thread) in &lanes {
            let y = self.middle(stage, *lane);
            let on = |target: Option<Target>| match target {
                Some(Target::Thread(id) | Target::Crossing(id, _)) => id == thread.id,
                _ => false,
            };
            if on(stage.hovered) {
                let row = Rect::from_x_y_ranges(stage.clip.x_range(), Rangef::point(y).expand(LANE / 2.0));
                p.rect_filled(row.shrink2(vec2(0.0, 3.0)), 0.0, stage.t.hover.gamma_multiply(0.6));
            }
            self.yarn(&mut yarn, stage, thread, y, on(stage.hovered) || on(stage.selected));
            self.loose_end(&mut yarn, stage, thread, y);
        }
        yarn.paint(p);
        self.words.borrow_mut().clear();
        for (lane, line, thread) in &lanes {
            let y = self.middle(stage, *lane);
            self.rests(p, stage, thread, y);
            if stage.detail > Detail::Far {
                self.knots(p, cx, stage, thread, y);
            }
            if let Some(tying) = self.tying.as_ref().filter(|t| t.line == *line) {
                passed(p, stage, thread, tying.from..tying.to, y);
            }
        }
    }

    /// The thread from the first to the last scene.
    fn yarn(&self, out: &mut Ribbon, stage: &Stage, thread: &Thread, y: f32, strong: bool) {
        let scenes = &thread.scenes[around(&thread.scenes, &stage.shown)];
        let (Some(first), Some(last)) = (scenes.first(), scenes.last()) else { return };
        let (axis, far) = (stage.axis, stage.detail == Detail::Far);
        let own = stage.focus.thread(thread.id);
        let knots: Vec<(f32, f32)> = scenes
            .iter()
            .map(|s| (axis.middle(*s as usize), stage.focus.scene(*s as usize).min(own)))
            .collect();
        // Far away even a single scene leaves a mark.
        let least = if far { 2.0 } else { 0.0 };
        let view = stage.clip.x_range().expand(12.0);
        let start = (axis.middle(*first as usize) - least).max(view.min);
        let end = (axis.middle(*last as usize) + least).min(view.max);
        if start >= end {
            return;
        }
        // The turns of the yarn hang on the story and not on the window.
        let zero = axis.x(0);
        let melted = far.then(|| Melted::new(stage, scenes, zero, Rangef::new(start, end)));
        let color = stage.t.tint(thread.color);
        let turns = twist(&stage.t, color);
        let mut step = ((start - zero) / STEP).floor() as i64;
        let (mut x, mut j) = (start, 0);
        let mut beads = Vec::with_capacity(((end - start) / STEP) as usize + 3);
        loop {
            while j + 2 < knots.len() && knots[j + 1].0 <= x {
                j += 1;
            }
            let (from, to) = (knots[j], knots.get(j + 1).copied().unwrap_or(knots[j]));
            let long = to.0 - from.0;
            let part = if long > 0.0 { ((x - from.0) / long).clamp(0.0, 1.0) } else { 0.0 };
            let inside = (part.min(1.0 - part) * long / THINNING).min(1.0);
            let inside = inside * inside * (3.0 - 2.0 * inside);
            let away = scenes.get(j + 1).map_or(0, |next| next - scenes[j]) as usize;
            let loose = self.looseness(away.saturating_sub(1)) * inside;

            let mut width = lerp(if far { 1.8..=0.9 } else { 3.2..=1.1 }, loose);
            let mut light = lerp(from.1..=to.1, part);
            if let Some(melted) = &melted {
                let (cover, bright) = melted.at(step);
                // Even a few scenes among many others have to show.
                width += 6.5 * cover.min(1.0).sqrt();
                light = bright.map_or(light, |b| b.min(own));
            }
            if strong {
                width *= 1.25;
            }
            let sag = (long * 0.06).min(5.0) * 4.0 * part * (1.0 - part);
            let wave = 1.1 * inside * ((x - zero) / 34.0).sin();
            let weak = light * lerp(1.0..=0.5, loose);
            let turn = turns[step.rem_euclid(3) as usize];
            let colors = if weak < 1.0 { turn.map(|c| c.gamma_multiply(weak)) } else { turn };
            beads.push(Bead { at: pos2(x, y + sag + wave), width, colors });
            if x >= end {
                break;
            }
            step += 1;
            x = (zero + step as f32 * STEP).clamp(x, end);
        }
        if strong {
            let glow = [color.gamma_multiply(0.16 * own); 2];
            let glow: Vec<_> =
                beads.iter().map(|b| Bead { width: b.width + 9.0, colors: glow, ..*b }).collect();
            out.add(&glow);
        }
        out.add(&beads);
    }

    /// Scenes between the last one of a plot and the end of the story, if they are many.
    fn dropped(&self, stage: &Stage, thread: &Thread) -> Option<(usize, usize)> {
        let last = *thread.scenes.last()? as usize;
        let after = stage.story.scenes.len() - 1 - last;
        (after >= self.long).then_some((last, after))
    }

    /// A plot that stops long before the story does ends in loose fibres.
    fn loose_end(&self, out: &mut Ribbon, stage: &Stage, thread: &Thread, y: f32) {
        let Some((last, _)) = self.dropped(stage, thread) else { return };
        let from = stage.axis.middle(last);
        if !stage.clip.x_range().expand(100.0).contains(from) {
            return;
        }
        let from =
            from + if stage.detail == Detail::Titles { tag_width(stage, thread, last) / 2.0 } else { 0.0 };
        let color = stage.of_thread(stage.t.tint(thread.color), thread.id);
        for (side, long) in [(-0.7, 17.0), (0.4, 22.0), (1.3, 15.0)] {
            let bead = |i: i32| {
                let v = i as f32 / 6.0;
                let at = pos2(from + long * v, y + v * v * (6.0 * side + 2.5));
                Bead { at, width: lerp(1.9..=0.7, v), colors: [color.gamma_multiply(1.0 - 0.75 * v); 2] }
            };
            out.add(&(0..=6).map(bead).collect::<Vec<_>>());
        }
    }

    /// Says how long a plot is away, where there is room.
    fn rests(&self, p: &Painter, stage: &Stage, thread: &Thread, y: f32) {
        let view = stage.clip.x_range();
        let say = |text: String, room: Rangef, middle: bool| {
            let on = stage.hovered == Some(Target::Thread(thread.id));
            let color = if on { stage.t.text } else { stage.t.muted };
            let color = stage.of_thread(color, thread.id);
            let words = line(p, widgets::text(text, 11.0, 450.0, color), room.span());
            let x = if middle { room.center() - words.size().x / 2.0 } else { room.min };
            let at = pos2(x, y - 14.0);
            let rect = Rect::from_min_size(at, words.size());
            self.words.borrow_mut().push((rect.expand2(vec2(3.0, 0.0)), thread.id));
            p.galley(at, words, color);
        };
        let near = &thread.scenes[around(&thread.scenes, &stage.shown)];
        for pair in near.windows(2) {
            let (from, to) = (pair[0] as usize, pair[1] as usize);
            let away = to - from - 1;
            let room = Rangef::new(stage.axis.x(from + 1).max(view.min), stage.axis.x(to).min(view.max));
            // In little room only what is really long says so.
            let least = if room.span() > WORDS { self.long } else { 2 * self.long };
            if away < least || room.span() <= FEW_WORDS {
                continue;
            }
            let full = count!(away, "rests for {n} scene", "rests for {n} scenes");
            let wide = card::line(p, widgets::text(&full, 11.0, 450.0, stage.t.muted), f32::INFINITY);
            let short = || tr!("rests for {n}##so many scenes, in little room", n = widgets::number(away));
            let text = if wide.size().x <= room.span() { full } else { short() };
            let wide = card::line(p, widgets::text(&text, 11.0, 450.0, stage.t.muted), f32::INFINITY);
            if wide.size().x <= room.span() {
                say(text, room, true);
            }
        }
        if let Some((last, after)) = self.dropped(stage, thread) {
            let room = Rangef::new(stage.axis.x(last + 1).max(view.min) + 14.0, view.max);
            if room.span() > WORDS + 60.0 && stage.shown.contains(&last) {
                say(
                    count!(after, "not seen in the last {n} scene", "not seen in the last {n} scenes"),
                    room,
                    false,
                );
            }
        }
    }

    fn knots(&self, p: &Painter, cx: &Cx, stage: &Stage, thread: &Thread, y: f32) {
        let (t, color) = (&stage.t, stage.t.tint(thread.color));
        let own = stage.focus.thread(thread.id);
        let mut shapes = vec![];
        for s in &thread.scenes[around(&thread.scenes, &stage.shown)] {
            let scene = *s as usize;
            if !stage.shown.contains(&scene) {
                continue;
            }
            let id = stage.story.scenes[scene].id;
            let light = stage.focus.scene(scene).min(own);
            let target = Some(Target::Node(id));
            let (hovered, selected) = (stage.hovered == target, stage.selected == target);
            let at = pos2(stage.axis.middle(scene), y);
            let room = tag_width(stage, thread, scene);
            if stage.detail == Detail::Titles && room > TAG {
                let edge = if selected { t.accent } else { color };
                let edge =
                    Stroke::new(if hovered || selected { 2.0 } else { 1.0 }, stage.dimmed(edge, light));
                // The thread does not shine through where the scene is dimmed.
                let fill = mix(t.bg, t.wash(thread.color), light);
                let place = Rect::from_center_size(at, vec2(room, TALL));
                tag(p, place, title(cx, id), stage.dimmed(t.text, light), fill, edge, true);
                continue;
            }
            let size = knot_size(stage, scene) + if hovered || selected { 1.5 } else { 0.0 };
            if size > 2.6 {
                shapes.push(Shape::circle_filled(at, size + 1.3, t.bg));
            }
            shapes.push(Shape::circle_filled(at, size, stage.dimmed(color, light)));
            if size > 3.6 {
                let shine = at - vec2(size, size) * 0.24;
                shapes.push(Shape::circle_filled(
                    shine,
                    size * 0.34,
                    stage.dimmed(shine_of(t, color), light),
                ));
            }
            if selected {
                shapes.push(Shape::circle_stroke(at, size + 2.5, Stroke::new(1.5, t.accent)));
            }
        }
        p.extend(shapes);
        if let Some(Target::Crossing(line, id)) = stage.hovered
            && line == thread.id
            && let Some(scene) = stage.story.position(id)
        {
            let room = cell_width(stage, scene) - 8.0;
            if stage.detail == Detail::Titles && room > TAG {
                let place = Rect::from_center_size(pos2(stage.axis.middle(scene), y), vec2(room, TALL));
                tag(p, place, title(cx, id), t.muted, t.bg, Stroke::new(1.5, color), false);
            } else {
                hollow(p, stage, scene, y, color);
            }
        }
    }
}

/// The radius of a knot: smaller where scenes are close to each other.
fn knot_size(stage: &Stage, scene: usize) -> f32 {
    (cell_width(stage, scene) * 0.34).clamp(2.1, 5.0)
}
fn cell_width(stage: &Stage, scene: usize) -> f32 {
    stage.axis.cells(&(scene..scene + 1)).span()
}
/// How wide the tag of a scene may get: beyond its cell if the scenes beside it have none.
pub(super) fn tag_width(stage: &Stage, thread: &Thread, scene: usize) -> f32 {
    let beside = [scene.checked_sub(1), Some(scene + 1)].into_iter().flatten();
    let free = |s: usize| if holds(thread, s) { 0.0 } else { cell_width(stage, s) * 0.5 };
    cell_width(stage, scene) - 8.0 + beside.map(free).fold(f32::INFINITY, f32::min)
}
fn title<'a>(cx: &'a Cx, scene: NodeId) -> &'a str {
    let title = cx.book.node(scene).title.trim();
    if title.is_empty() { tr("Untitled scene") } else { title }
}
fn shine_of(t: &Theme, color: Color32) -> Color32 {
    mix(color, if t.dark() { t.text } else { t.raised }, 0.6)
}

fn hollow(p: &Painter, stage: &Stage, scene: usize, y: f32, color: Color32) {
    let (at, size) = (pos2(stage.axis.middle(scene), y), knot_size(stage, scene).max(4.0));
    p.circle(at, size, stage.t.bg, Stroke::new(1.6, color));
}

/// A knot with the title of its scene, no wider than `place`. The dot of a scene that could be
/// here is hollow.
fn tag(p: &Painter, place: Rect, title: &str, ink: Color32, fill: Color32, edge: Stroke, tied: bool) {
    let words = line(p, widgets::text(title, 11.5, 500.0, ink), place.width() - 26.0);
    let rect = Rect::from_center_size(place.center(), vec2(words.size().x + 26.0, place.height()));
    let dot = pos2(rect.left() + 11.0, rect.center().y);
    p.rect_filled(rect, TALL / 2.0, fill);
    if tied {
        p.circle_filled(dot, 3.2, edge.color);
    } else {
        p.circle_stroke(dot, 2.8, Stroke::new(1.3, edge.color));
    }
    p.rect_stroke(rect, TALL / 2.0, edge, StrokeKind::Inside);
    p.galley(pos2(rect.left() + 18.0, dot.y - words.size().y / 2.0), words, ink);
}

/// What a drag along the lane would tie in.
fn passed(p: &Painter, stage: &Stage, thread: &Thread, way: Range<usize>, y: f32) {
    let color = stage.t.tint(thread.color);
    let (from, to) = (way.start.min(way.end), way.start.max(way.end));
    let along = Rangef::new(stage.axis.middle(from), stage.axis.middle(to)).expand(9.0);
    let band = Rect::from_x_y_ranges(along, Rangef::point(y).expand(9.0));
    p.rect_filled(band, 9.0, color.gamma_multiply(0.25));
    p.rect_stroke(band, 9.0, Stroke::new(1.0, color.gamma_multiply(0.7)), StrokeKind::Inside);
    for scene in from.max(stage.shown.start)..(to + 1).min(stage.shown.end) {
        if !holds(thread, scene) {
            hollow(p, stage, scene, y, color);
        }
    }
    p.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_thread_goes_on_beyond_the_window() {
        let scenes = [2, 5, 6, 20, 40];
        assert_eq!(around(&scenes, &(5..10)), 0..4);
        assert_eq!(around(&scenes, &(8..12)), 2..4, "only passes through");
        assert_eq!(around(&scenes, &(0..50)), 0..5);
        assert_eq!(around(&scenes, &(41..50)), 4..5);
        assert_eq!(around(&[], &(0..50)), 0..0);
    }

    #[test]
    fn long_rests_are_loose() {
        let l = Plotlines { long: 20, ..Plotlines::default() };
        assert_eq!((l.looseness(0), l.looseness(6)), (0.0, 0.0));
        assert!((0.5..1.0).contains(&l.looseness(20)));
        assert_eq!(l.looseness(200), 1.0);
    }
}
