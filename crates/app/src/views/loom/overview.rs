//! Finding one's way along the line: scrolling, zooming, bringing things on screen, and the
//! strip at the bottom that shows the whole line with the part that is in the window.

use super::{LoomView, axis::Axis, card, layer::Target};
use crate::tree;
use crate::{cx::Cx, i18n::tr, theme, widgets};
use eframe::egui::*;
use loom_core::{Rgb, story::Story};
use std::{ops::Range, rc::Rc};

/// Half the width of the zone in which an edge of the window can be taken.
const REACH: f32 = 7.0;

/// How densely written the line is, from 0 to 1 for every point of the strip.
pub struct Skyline {
    story: Rc<Story>,
    /// Width of the strip, and how far the scenes are drawn by their length.
    size: (f32, f32),
    heights: Vec<f32>,
}

/// What the mouse holds on the strip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grip {
    /// The window, by a point given as its distance from the left edge of the screen in
    /// widths of the strip.
    Window(f32),
    Left,
    Right,
}

impl LoomView {
    // --- moving along the line -------------------------------------------------------------

    /// Wheel and trackpad: two fingers move, pinching or Cmd with the wheel zooms.
    pub(super) fn look(&mut self, ui: &Ui, cx: &Cx, canvas: &Response, axis: &Axis) {
        if !self.placed {
            self.placed = true;
            self.camera.jump_to(axis.all());
            return;
        }
        if !canvas.contains_pointer() || cx.nav.focus {
            return;
        }
        let (scroll, zoom) = ui.input(|i| (i.smooth_scroll_delta(), i.zoom_delta()));
        if zoom != 1.0
            && let Some(p) = ui.input(|i| i.pointer.hover_pos())
        {
            self.camera.jump_to(axis.zoomed(zoom, p.x.max(axis.area.min)));
        } else if scroll != Vec2::ZERO {
            if scroll.x != 0.0 {
                self.camera.jump_to((self.camera.scale, self.camera.offset - scroll.x));
            }
            self.down -= scroll.y;
        }
    }

    /// For the buttons and keys: zooms around the selected scene or the middle.
    pub(super) fn zoom(&mut self, factor: f32) {
        let Some(axis) = &self.axis else { return };
        let axis = axis.moved(self.camera.ahead());
        let on_screen = |x: &f32| axis.area.contains(*x);
        let around = self.selected_scene().map(|s| axis.middle(s)).filter(on_screen);
        self.camera.glide_to(axis.zoomed(factor, around.unwrap_or(axis.area.center())));
    }
    pub(super) fn show_all(&mut self) {
        if let Some(axis) = &self.axis {
            self.camera.glide_to(axis.all());
        }
    }
    fn selected_scene(&self) -> Option<usize> {
        match (self.selected, &self.story) {
            (Some(Target::Node(id)), Some((_, story))) => story.position(id),
            _ => None,
        }
    }

    /// Fills the window with a book, part or chapter, or with the scenes of anything else.
    pub(super) fn close_up(&mut self, cx: &Cx, target: Target) {
        let range = self.story.as_ref().and_then(|(_, story)| range_of(cx, story, target));
        if let Some(range) = range {
            self.close_up_on(&range);
        }
    }
    pub(super) fn close_up_on(&mut self, scenes: &Range<usize>) {
        if let Some(axis) = &self.axis {
            self.camera.glide_to(axis.close_up(scenes));
        }
    }
    /// Selects something and brings it on screen.
    pub(super) fn go(&mut self, cx: &mut Cx, axis: &Axis, story: &Story, target: Target) {
        self.select(cx, Some(target));
        if let Some(range) = range_of(cx, story, target) {
            self.bring(axis, &range);
        }
    }
    /// Moves no more than needed, and zooms only if there is not enough room.
    fn bring(&mut self, axis: &Axis, scenes: &Range<usize>) {
        let ahead = axis.moved(self.camera.ahead());
        if ahead.cells(scenes).span() > ahead.area.span() * 0.9 {
            return self.camera.glide_to(ahead.close_up(scenes));
        }
        let end = ahead.moved((ahead.scale, ahead.reveal(scenes.end.saturating_sub(1))));
        self.camera.glide_to((end.scale, end.reveal(scenes.start)));
    }

    /// When the line or its room changes: the whole line stays whole, and the selected scene
    /// does not disappear behind the panel. `new` is the axis with the camera as it will be.
    pub(super) fn keep_in_sight(&mut self, cx: &Cx, story: &Story, new: &Axis) {
        let at = self.selected_scene();
        if let Some(old) = &self.axis {
            let whole = old.is_whole(self.camera.ahead());
            let was = old.moved(self.camera.ahead());
            let hides = |at: &usize| {
                was.area.contains(was.middle((*at).min(was.len()))) && new.x(at + 1) > new.area.max
            };
            if whole && !new.same_line(old) {
                self.camera.glide_to(new.all());
            } else if whole && new.area != old.area {
                self.camera.shift_to(new.all());
            } else if new.area.max < old.area.max
                && let Some(at) = at.filter(hides)
            {
                self.camera.shift_to((new.scale, new.reveal(at)));
            }
        }
        if std::mem::take(&mut self.reveal)
            && let Some(range) = self.selected.and_then(|target| range_of(cx, story, target))
        {
            self.bring(new, &range);
        }
    }

    // --- the strip -------------------------------------------------------------------------

    pub(super) fn overview(&mut self, ui: &mut Ui, cx: &mut Cx, story: &Rc<Story>, rect: Rect) {
        let t = cx.theme;
        let r = ui.interact(rect, ui.make_persistent_id("overview"), Sense::click_and_drag());
        r.widget_info(|| WidgetInfo::labeled(Role::ScrollBar, true, tr("Overview")));
        let Some(axis) = self.axis.clone().filter(|a| a.len() == story.scenes.len() && !a.is_empty()) else {
            return;
        };
        let focus = self.focus(ui.ctx(), cx, story);
        let end = axis.x(axis.len()) - axis.x(0);
        let to = |x: f32| rect.left() + (x - axis.x(0)) / end * rect.width();
        let p = ui.painter().with_clip_rect(rect);
        let color: Vec<Rgb> = cx.book.volumes().iter().map(|v| tree::color_of(cx.book, *v)).collect();
        for (i, book) in story.books.iter().enumerate() {
            let cells = axis.cells(&book.scenes);
            let bar = Rect::from_x_y_ranges(to(cells.min)..=to(cells.max), rect.y_range());
            let nth = story.scenes[book.scenes.start].book;
            let gap = if bar.width() > 6.0 { 1.0 } else { 0.0 };
            p.rect_filled(bar.shrink2(vec2(gap, 0.0)), (bar.width() / 3.0).min(5.0), t.wash(color[nth]));
            // Its name once, on the longest stretch.
            let mut same = story.books.iter().enumerate().filter(|b| b.1.id == book.id);
            let longest = same.clone().map(|b| b.1.scenes.len()).max();
            if same.find(|b| Some(b.1.scenes.len()) == longest).map(|b| b.0) == Some(i) && bar.width() > 34.0
            {
                let name = widgets::text(cx.book.title_of(book.id), 10.5, 600.0, t.tint(color[nth]));
                let name = card::line(&p, name, bar.width() - 16.0);
                p.galley(bar.min + vec2(8.0, 3.0), name, t.text);
            }
        }

        // The words as a silhouette, bright where the scenes are in focus.
        self.draw_skyline(story, &axis, rect.width());
        let heights = self.skyline.as_ref().map_or(&[][..], |s| &s.heights);
        let mark = match self.selected {
            Some(Target::Thread(id)) => story.thread(id).map(|thread| t.tint(thread.color)),
            _ => None,
        };
        let some = focus.count().is_some();
        let mut shape = Mesh::default();
        for (c, height) in heights.iter().enumerate() {
            let x = rect.left() + c as f32;
            let at = |x: f32| axis.nearest(axis.x(0) + (x - rect.left()) / rect.width() * end);
            let (first, last) = (at(x), at(x + 1.0));
            let ink = t.tint(color[story.scenes[first].book]);
            let mut high = height * (rect.height() - 17.0);
            let ink = if !some {
                ink.gamma_multiply(0.62)
            } else if (first..=last).any(|i| focus.has(i)) {
                high = high.max(rect.height() * 0.4);
                mark.unwrap_or(ink.gamma_multiply(0.85))
            } else {
                ink.gamma_multiply(0.24)
            };
            let column = pos2(x, rect.bottom() - 1.0 - high)..=pos2(x + 1.0, rect.bottom() - 1.0);
            shape.add_colored_rect(Rect::from_min_max(*column.start(), *column.end()), ink);
        }
        p.add(shape);

        let part = axis.window();
        let window = Rect::from_x_y_ranges(
            rect.left() + part.min * rect.width()..=rect.left() + part.max * rect.width(),
            rect.y_range(),
        );
        for side in [rect.with_max_x(window.left()), rect.with_min_x(window.right())] {
            p.rect_filled(side, 0.0, t.panel.gamma_multiply(0.58));
        }
        p.rect_stroke(window, 5.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
        let over = self.grip.or(r.hover_pos().map(|p| grip_at(p.x, window, rect)));
        for (side, x) in [(Grip::Left, window.left() + 4.0), (Grip::Right, window.right() - 4.0)] {
            let size = vec2(if over == Some(side) { 7.0 } else { 5.0 }, 18.0);
            let handle = Rect::from_center_size(pos2(x, rect.center().y), size);
            p.rect_filled(handle, 2.5, t.accent);
            p.vline(x, handle.shrink(5.0).y_range(), Stroke::new(1.0, theme::mix(t.accent, t.raised, 0.7)));
        }

        self.drag_overview(ui, &r, &axis, window);
        r.on_hover_cursor(match over {
            Some(Grip::Left | Grip::Right) => CursorIcon::ResizeHorizontal,
            _ if self.grip.is_some() => CursorIcon::Grabbing,
            _ => CursorIcon::Grab,
        });
    }

    fn drag_overview(&mut self, ui: &Ui, r: &Response, axis: &Axis, window: Rect) {
        let rect = r.rect;
        let end = axis.x(axis.len()) - axis.x(0);
        let share = |x: f32| (x - rect.left()) / rect.width();
        // The camera with a point of the line at the left edge of the canvas.
        let from = |left: f32| (axis.scale, axis.offset + left * end - (axis.area.min - axis.x(0)));
        if r.drag_started() {
            let x = ui.input(|i| i.pointer.press_origin()).unwrap_or_default().x;
            self.grip = Some(match grip_at(x, window, rect) {
                Grip::Window(_) if !window.x_range().contains(x) => {
                    Grip::Window(window.width() / rect.width() / 2.0)
                }
                grip => grip,
            });
        }
        if let (Some(grip), Some(at)) = (self.grip, r.interact_pointer_pos()) {
            let (part, at) = (axis.window(), share(at.x).clamp(0.0, 1.0));
            self.camera.jump_to(match grip {
                Grip::Window(hold) => from(at - hold),
                Grip::Left => axis.framed(Rangef::new(at.min(part.max - 1e-4), part.max)),
                Grip::Right => axis.framed(Rangef::new(part.min, at.max(part.min + 1e-4))),
            });
            ui.ctx().request_repaint();
        } else if let Some(at) = r.interact_pointer_pos().filter(|_| r.clicked()) {
            let to = axis.moved(from(share(at.x) - axis.window().span() / 2.0));
            self.camera.glide_to((to.scale, to.offset));
            ui.ctx().request_repaint();
        }
        if !r.dragged() {
            self.grip = None;
        }
    }

    fn draw_skyline(&mut self, story: &Rc<Story>, axis: &Axis, width: f32) {
        let end = axis.x(axis.len()) - axis.x(0);
        // Where a scene in the middle begins tells whether they are drawn by their length.
        let size = (width, (axis.x(axis.len() / 2) - axis.x(0)) / end);
        let same = |s: &Skyline| Rc::ptr_eq(&s.story, story) && (s.size.1 - size.1).abs() < 1e-3;
        if self.skyline.as_ref().is_some_and(|s| same(s) && s.size.0 == width) {
            return;
        }
        let edges: Vec<f32> = (0..=axis.len()).map(|i| (axis.x(i) - axis.x(0)) / end).collect();
        let words: Vec<u32> = story.scenes.iter().map(|s| s.words).collect();
        self.skyline =
            Some(Skyline { story: story.clone(), size, heights: skyline(&words, &edges, width as usize) });
    }
}

fn grip_at(x: f32, window: Rect, strip: Rect) -> Grip {
    let (left, right) = ((x - window.left()).abs(), (x - window.right()).abs());
    if left.min(right) > REACH {
        Grip::Window((x - window.left()) / strip.width())
    } else if left < right {
        Grip::Left
    } else {
        Grip::Right
    }
}

/// The scenes of a book, part, chapter or note, from the first to the last.
fn range_of(cx: &Cx, story: &Story, target: Target) -> Option<Range<usize>> {
    match target {
        Target::Node(id) => {
            let lists = [&story.books, &story.parts, &story.chapters];
            let mut mine = lists.into_iter().flatten().filter(|s| s.id == id).map(|s| s.scenes.clone());
            let first = mine.next().or(story.position(id).map(|i| i..i + 1))?;
            Some(first.start..mine.next_back().map_or(first.end, |l| l.end))
        }
        Target::Thread(id) => {
            let scenes = &story.thread(id)?.scenes;
            Some(*scenes.first()? as usize..*scenes.last()? as usize + 1)
        }
        Target::Note(id) => story.covered(&cx.book.notes.get(&id)?.span),
        Target::Link(id) => {
            let link = cx.book.links.iter().find(|l| l.id == id)?;
            let (a, b) = (story.position(link.from)?, story.position(link.to)?);
            Some(a.min(b)..a.max(b) + 1)
        }
        Target::Crossing(_, scene) => story.position(scene).map(|i| i..i + 1),
    }
}

/// One height per column, smoothed so that it reads as a silhouette. `edges` go from 0 to 1.
fn skyline(words: &[u32], edges: &[f32], columns: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; columns];
    for (i, words) in words.iter().enumerate() {
        let (from, to) = (edges[i] * columns as f32, edges[i + 1] * columns as f32);
        for (c, high) in out.iter_mut().enumerate().take(to.ceil() as usize).skip(from as usize) {
            let share = (to.min(c as f32 + 1.0) - from.max(c as f32)).max(0.0);
            *high += *words as f32 * share;
        }
    }
    let reach = (columns / words.len().max(1) / 3).clamp(2, 9);
    for _ in 0..2 {
        let mut sums = vec![0.0; columns + 1];
        (0..columns).for_each(|c| sums[c + 1] = sums[c] + out[c]);
        for (c, high) in out.iter_mut().enumerate() {
            let (from, to) = (c.saturating_sub(reach), (c + reach + 1).min(columns));
            *high = (sums[to] - sums[from]) / (to - from) as f32;
        }
    }
    let top = out.iter().copied().fold(0.0, f32::max);
    if top > 0.0 {
        out.iter_mut().for_each(|h| *h /= top);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_silhouette_follows_the_words() {
        let edges = |n: usize| (0..=n).map(|i| i as f32 / n as f32).collect::<Vec<_>>();
        let s = skyline(&[0, 0, 0, 900, 0, 0, 0, 300, 0, 0], &edges(10), 200);
        assert_eq!(s.len(), 200);
        assert!(s[70] > 0.95 && (0.25..0.4).contains(&s[150]) && s[5] == 0.0, "{} {}", s[70], s[150]);
        let many = skyline(&[100; 3000], &edges(3000), 1000);
        assert!(many.iter().all(|h| (0.98..=1.0).contains(h)), "even, however many share a column");
        assert!(skyline(&[0, 0], &edges(2), 50).iter().all(|h| *h == 0.0), "nothing written yet");
    }

    #[test]
    fn the_edges_of_the_window_can_be_taken() {
        let strip = Rect::from_min_size(Pos2::ZERO, vec2(1000.0, 40.0));
        let window = Rect::from_min_max(pos2(200.0, 0.0), pos2(400.0, 40.0));
        assert_eq!(grip_at(203.0, window, strip), Grip::Left);
        assert_eq!(grip_at(395.0, window, strip), Grip::Right);
        assert_eq!(grip_at(300.0, window, strip), Grip::Window(0.1));
        let tiny = window.with_max_x(204.0);
        assert_eq!((grip_at(199.0, tiny, strip), grip_at(205.0, tiny, strip)), (Grip::Left, Grip::Right));
    }
}
