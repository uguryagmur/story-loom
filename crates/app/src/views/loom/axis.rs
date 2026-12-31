//! Where scenes are from left to right: zoom, scrolling and the way to the screen and back.

use eframe::egui::*;
use loom_core::story::Story;
use std::{ops::Range, rc::Rc};

const LEAST: f32 = 0.001;
const MOST: f32 = 420.0;
/// Free space before the first and after the last scene.
const MARGIN: f32 = 14.0;

/// Width of an average scene in points and scroll position, and where they glide to.
#[derive(Clone, Copy, Debug, Default)]
pub struct Camera {
    pub scale: f32,
    pub offset: f32,
    goal: Option<(f32, f32)>,
}
impl Camera {
    pub fn glide_to(&mut self, (scale, offset): (f32, f32)) {
        self.goal = Some((scale, offset));
    }
    pub fn jump_to(&mut self, (scale, offset): (f32, f32)) {
        *self = Self { scale, offset, goal: None };
    }
    /// Changes the goal, or the place if it stands still.
    pub fn shift_to(&mut self, to: (f32, f32)) {
        if self.goal.is_some() { self.glide_to(to) } else { self.jump_to(to) }
    }
    /// Moves towards the goal. Returns whether there is more to go.
    pub fn step(&mut self, dt: f32) -> bool {
        let Some((scale, offset)) = self.goal else { return false };
        let part = 1.0 - (-dt.min(0.05) * 14.0).exp();
        // The left edge and the scale move together, so that zooming looks straight.
        self.scale *= (scale / self.scale).powf(part);
        self.offset += (offset - self.offset) * part;
        if (self.scale / scale - 1.0).abs() < 0.002 && (self.offset - offset).abs() < 0.5 {
            self.jump_to((scale, offset));
        }
        self.goal.is_some()
    }
    /// Where it is, or will be once it has arrived.
    pub fn ahead(&self) -> (f32, f32) {
        self.goal.unwrap_or((self.scale, self.offset))
    }
}

/// The left edges of all scenes and the end of the last one, in widths of an average scene.
pub type Edges = Rc<[f32]>;

/// With `by_length` = 1, a scene takes as much room as it has words; short and empty ones keep
/// enough to be seen. With 0 all are equal; anything between is on the way.
pub fn edges(story: &Story, by_length: f32) -> Edges {
    let n = story.scenes.len();
    let words: u32 = story.scenes.iter().map(|s| s.words).sum();
    let mean = words as f32 / n.max(1) as f32;
    let long = |words: u32| if mean > 0.0 { 0.3 + 0.7 * words as f32 / mean } else { 1.0 };
    let size = |words: u32| lerp(1.0..=long(words), by_length);
    let mut out = Vec::with_capacity(n + 1);
    let mut x = 0.0;
    out.push(x);
    for s in &story.scenes {
        x += size(s.words);
        out.push(x);
    }
    out.into()
}

/// The axis in one frame.
#[derive(Clone, Debug)]
pub struct Axis {
    edges: Edges,
    pub scale: f32,
    pub offset: f32,
    /// The part of the screen it runs through.
    pub area: Rangef,
}

impl Axis {
    /// Scale and offset are kept within what there is.
    pub fn new(edges: Edges, area: Rangef, (scale, offset): (f32, f32)) -> Self {
        let mut a = Self { edges, scale, offset: 0.0, area };
        a.scale = scale.clamp(a.fit().min(MOST), MOST);
        a.offset = a.keep(offset);
        a
    }
    /// The same line seen with another camera.
    pub fn moved(&self, camera: (f32, f32)) -> Self {
        Self::new(self.edges.clone(), self.area, camera)
    }
    /// How many scenes there are.
    pub fn len(&self) -> usize {
        self.edges.len() - 1
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn total(&self) -> f32 {
        *self.edges.last().expect("has at least one edge")
    }
    fn keep(&self, offset: f32) -> f32 {
        let most = self.total() * self.scale + 2.0 * MARGIN - self.area.span();
        offset.clamp(0.0, most.max(0.0))
    }

    /// The left edge of a scene; `len()` gives the end of the last one.
    pub fn x(&self, scene: usize) -> f32 {
        self.area.min + MARGIN - self.offset + self.edges[scene.min(self.len())] * self.scale
    }
    pub fn middle(&self, scene: usize) -> f32 {
        (self.x(scene) + self.x(scene + 1)) / 2.0
    }
    pub fn cells(&self, scenes: &Range<usize>) -> Rangef {
        Rangef::new(self.x(scenes.start), self.x(scenes.end))
    }
    /// The scene under a point.
    pub fn at(&self, x: f32) -> Option<usize> {
        let at = (x - self.area.min - MARGIN + self.offset) / self.scale;
        let next = self.edges.partition_point(|e| *e <= at);
        (next > 0 && next <= self.len()).then(|| next - 1)
    }
    /// The scene under a point, or the first or last one beside the line.
    pub fn nearest(&self, x: f32) -> usize {
        self.at(x).unwrap_or(if x < self.x(0) { 0 } else { self.len().saturating_sub(1) })
    }
    /// The scenes on screen.
    pub fn shown(&self) -> Range<usize> {
        if self.is_empty() {
            return 0..0;
        }
        self.nearest(self.area.min)..self.nearest(self.area.max) + 1
    }

    /// The scale at which everything is on screen.
    fn fit(&self) -> f32 {
        ((self.area.span() - 2.0 * MARGIN).max(1.0) / self.total().max(1.0)).max(LEAST)
    }
    /// The camera that shows everything.
    pub fn all(&self) -> (f32, f32) {
        (self.fit().min(MOST), 0.0)
    }
    /// Whether a camera shows everything.
    pub fn is_whole(&self, camera: (f32, f32)) -> bool {
        camera.0 <= self.fit().min(MOST) * 1.001
    }
    /// Whether the scenes have the same places on both lines.
    pub fn same_line(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.edges, &other.edges)
    }
    /// The part of the line on screen; the whole line runs from 0 to 1.
    pub fn window(&self) -> Rangef {
        let at = |x: f32| (x - self.x(0)) / (self.total() * self.scale);
        Rangef::new(at(self.area.min).max(0.0), at(self.area.max).min(1.0))
    }
    /// The camera that shows a part of the line, given like [`Axis::window`].
    pub fn framed(&self, window: Rangef) -> (f32, f32) {
        let room = |at: f32| if at <= 0.0 || at >= 1.0 { MARGIN } else { 0.0 };
        let span = self.area.span() - room(window.min) - room(window.max);
        let scale = span / (window.span() * self.total()).max(0.01);
        let left = MARGIN - room(window.min);
        let to = self.moved((scale, 0.0));
        (to.scale, to.keep(window.min * self.total() * to.scale + left))
    }
    /// The camera that fills the screen with some scenes.
    pub fn close_up(&self, scenes: &Range<usize>) -> (f32, f32) {
        let (from, to) = (self.edges[scenes.start.min(self.len())], self.edges[scenes.end.min(self.len())]);
        let scale = (self.area.span() - 2.0 * MARGIN) / (to - from).max(0.1);
        let to = self.moved((scale, from * scale));
        (to.scale, to.offset)
    }
    /// The camera after zooming around a point that stays where it is.
    pub fn zoomed(&self, factor: f32, around: f32) -> (f32, f32) {
        let new = self.moved((self.scale * factor, 0.0));
        let at = around - self.area.min - MARGIN;
        (new.scale, new.keep((self.offset + at) * new.scale / self.scale - at))
    }
    /// The offset that brings a scene on screen, moving no more than needed.
    pub fn reveal(&self, scene: usize) -> f32 {
        let cell = self.cells(&(scene..scene + 1));
        let margin = (self.area.span() * 0.12).min(90.0);
        let left = (self.area.min + margin - cell.min).max(0.0);
        let right = (cell.max - self.area.max + margin).max(0.0);
        self.keep(if left > 0.0 { self.offset - left } else { self.offset + right })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn axis(n: usize, camera: (f32, f32)) -> Axis {
        let edges: Vec<f32> = (0..=n).map(|i| i as f32).collect();
        Axis::new(edges.into(), Rangef::new(200.0, 1200.0), camera)
    }

    #[test]
    fn everything_fits_and_nothing_is_smaller() {
        for n in [1, 8, 3000, 20_000] {
            let a = axis(n, axis(n, (1.0, 0.0)).all());
            assert!(a.x(n) <= a.area.max + 0.5, "{n} scenes");
            assert_eq!(a.shown(), 0..n);
            assert!(axis(n, (0.0, 0.0)).scale >= a.scale - 1e-6, "{n} scenes");
        }
        assert_eq!(axis(0, (1.0, 0.0)).shown(), 0..0);
    }

    #[test]
    fn a_point_stays_in_place_while_zooming() {
        let a = axis(3000, (20.0, 9000.0));
        let scene = a.at(700.0).unwrap();
        let b = axis(3000, a.zoomed(3.0, 700.0));
        assert_eq!((b.at(700.0), b.scale), (Some(scene), 60.0));
        assert_eq!(a.zoomed(0.0001, 700.0), a.all());
    }

    #[test]
    fn from_scenes_to_the_screen_and_back() {
        let a = axis(50, (40.0, 300.0));
        for i in 0..50 {
            assert_eq!(a.at(a.middle(i)), Some(i));
        }
        assert_eq!((a.at(a.x(0) - 1.0), a.at(a.x(50) + 1.0)), (None, None));
        assert_eq!((a.nearest(-1e6), a.nearest(1e6)), (0, 49));
        assert_eq!(a.shown(), a.nearest(200.0)..a.nearest(1200.0) + 1);
    }

    #[test]
    fn a_scene_is_brought_on_screen() {
        let a = axis(300, (50.0, 0.0));
        assert_eq!(a.reveal(3), 0.0);
        for i in [100, 299] {
            let b = axis(300, (50.0, a.reveal(i)));
            assert!(b.area.min <= b.x(i) && b.x(i + 1) <= b.area.max);
            assert_eq!(b.reveal(i), b.offset);
        }
        let close = axis(300, a.close_up(&(100..110)));
        assert!((close.x(100) - close.area.min - MARGIN).abs() < 0.5);
        assert!((close.area.max - MARGIN - close.x(110)).abs() < 0.5);
    }

    #[test]
    fn a_part_of_the_line_becomes_the_window() {
        let a = axis(300, (50.0, 4000.0));
        let same = a.framed(a.window());
        assert!((same.0 - 50.0).abs() < 0.01 && (same.1 - 4000.0).abs() < 1.0, "{same:?}");
        let b = axis(300, a.framed(Rangef::new(0.0, 0.5)));
        assert!((b.x(150) - b.area.max).abs() < 0.5 && b.offset == 0.0);
        let c = axis(300, a.framed(Rangef::new(0.25, 0.5)));
        assert!((c.window().min - 0.25).abs() < 1e-3 && (c.window().max - 0.5).abs() < 1e-3);
        assert!(a.is_whole(a.framed(Rangef::new(0.0, 1.0))) && !a.is_whole((50.0, 0.0)));
    }

    #[test]
    fn long_scenes_take_more_room() {
        let scene = |words| loom_core::story::Stitch {
            id: loom_core::NodeId(words as u64),
            book: 0,
            words,
            status: Default::default(),
        };
        let mut s = Story::default();
        s.scenes = vec![scene(0), scene(3000)];
        let e = edges(&s, 1.0);
        assert!(e[1] >= 0.25 && e[2] - e[1] > 4.0 * e[1]);
        assert_eq!(edges(&s, 0.0)[..], [0.0, 1.0, 2.0]);
        assert!(edges(&s, 0.5)[1] > e[1] && edges(&s, 0.5)[1] < 1.0, "glides");
        s.scenes[1].words = 0;
        assert_eq!(edges(&s, 1.0)[..], [0.0, 1.0, 2.0], "nothing written yet");
    }

    #[test]
    fn the_camera_arrives() {
        let mut c = Camera::default();
        c.jump_to((2.0, 0.0));
        c.glide_to((80.0, 5000.0));
        let steps = (0..200).take_while(|_| c.step(1.0 / 60.0)).count();
        assert!(steps < 60 && (c.scale, c.offset) == (80.0, 5000.0));
    }
}
