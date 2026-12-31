//! What a layer of the loom is. A new one is a file in `layers/` and a line in
//! [`super::layers::all`]; the screen does zooming, hovering, selecting and dimming for it.

use super::{axis::Axis, brief::Mark, focus::Focus, line::Line};
use crate::{cx::Cx, theme::Theme};
use eframe::egui::*;
use loom_core::{
    LinkId, NodeId, StoryNoteId,
    story::{Story, ThreadId},
};
use std::ops::Range;

/// Something on the loom that can be pointed at and selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Target {
    /// A book, part, chapter or scene.
    Node(NodeId),
    Thread(ThreadId),
    /// The place where a scene meets a thread that it is not part of. A click adds it.
    Crossing(ThreadId, NodeId),
    Note(StoryNoteId),
    Link(LinkId),
}

pub struct About {
    /// Names it in the settings. Never change it.
    pub id: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    /// One sentence for the tooltip of its switch.
    pub hint: &'static str,
}

/// How much fits next to each other at the current zoom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Detail {
    /// Scenes are thinner than a few points: draw chapters, or lines that go on.
    Far,
    /// Scenes can be told apart.
    Scenes,
    /// There is room for the titles of scenes.
    Titles,
}

/// What a layer needs to draw itself in this frame.
pub struct Stage<'a> {
    pub t: Theme,
    pub story: &'a Story,
    pub axis: &'a Axis,
    pub focus: &'a Focus,
    /// The room of the layer on the axis. Reaches out of `clip` while scrolled.
    pub body: Rect,
    /// The column with the names to the left of it, at the same height.
    pub head: Rect,
    /// The visible part of the canvas. Draw nothing that is outside.
    pub clip: Rect,
    /// The scenes on screen.
    pub shown: Range<usize>,
    pub detail: Detail,
    /// What the mouse is on, in any layer.
    pub hovered: Option<Target>,
    pub selected: Option<Target>,
}

impl Stage<'_> {
    pub fn is_shown(&self, scenes: &Range<usize>) -> bool {
        scenes.start < self.shown.end && self.shown.start < scenes.end
    }
    /// The colour of something that belongs to a scene, weaker if the scene is not in focus.
    pub fn at_scene(&self, color: Color32, scene: usize) -> Color32 {
        self.dimmed(color, self.focus.scene(scene))
    }
    pub fn of_thread(&self, color: Color32, thread: ThreadId) -> Color32 {
        self.dimmed(color, self.focus.thread(thread))
    }
    /// `light` = 1 keeps the colour, 0 gives the background.
    pub fn dimmed(&self, color: Color32, light: f32) -> Color32 {
        if light >= 1.0 { color } else { color.gamma_multiply(light) }
    }
    /// The scenes on screen as coloured areas from left to right. Neighbours of one colour are
    /// joined; of scenes closer together than a point, the one in focus shows.
    pub fn runs(&self, color: impl Fn(usize) -> Color32, mut draw: impl FnMut(Rangef, Color32)) {
        let mut run: Option<(Rangef, Color32)> = None;
        let mut i = self.shown.start;
        while i < self.shown.end {
            let from = self.axis.x(i);
            let (mut best, mut end) = (i, i + 1);
            while end < self.shown.end && self.axis.x(end) - from < 1.0 {
                if self.focus.scene(end) > self.focus.scene(best) {
                    best = end;
                }
                end += 1;
            }
            let (to, c) = (self.axis.x(end), color(best));
            match &mut run {
                Some((x, last)) if *last == c => x.max = to,
                _ => {
                    if let Some((x, c)) = run.replace((Rangef::new(from, to), c)) {
                        draw(x, c);
                    }
                }
            }
            i = end;
        }
        if let Some((x, c)) = run {
            draw(x, c);
        }
    }
    /// Rows of this height that are on screen, counted from the top of the body.
    pub fn rows(&self, height: f32, count: usize) -> Range<usize> {
        let row = |y: f32| (((y - self.body.top()) / height).max(0.0) as usize).min(count);
        row(self.clip.top())..(row(self.clip.bottom()) + 1).min(count)
    }
    /// The row of this height under a point.
    pub fn row_at(&self, height: f32, count: usize, y: f32) -> Option<usize> {
        let row = (y - self.body.top()) / height;
        (row >= 0.0 && row < count as f32).then_some(row as usize)
    }
}

pub trait Layer {
    fn about(&self) -> About;

    /// Works out everything that does not depend on zoom and scrolling. Called when the story
    /// or its order has changed, never in between: this is the place for anything slow.
    fn prepare(&mut self, line: &Line, cx: &Cx);

    /// Of the body, without the strip with the name. With 0 the layer says in `empty` why.
    fn height(&self) -> f32;

    /// What to do to get something here, if there is nothing.
    fn empty(&self) -> &'static str;

    /// What is left of it on one line while it is folded: a mark for every scene.
    fn brief(&self, _story: &Story, _cx: &Cx) -> Vec<Mark> {
        vec![]
    }

    /// The names of its rows in `stage.head`: small widgets, already clipped.
    fn head(&mut self, _ui: &mut Ui, _cx: &mut Cx, _stage: &Stage) {}

    /// What was clicked in the head since the last frame. The screen selects it, or lets go of
    /// it if it is selected already.
    fn picked(&mut self) -> Option<Target> {
        None
    }

    /// Buttons or options at the right end of the strip with the name.
    fn tools(&mut self, _ui: &mut Ui, _cx: &mut Cx) {}

    /// Draws the body. Runs in every frame while something moves: only what is on screen.
    fn paint(&self, painter: &Painter, cx: &Cx, stage: &Stage);

    /// Whether [`Layer::note_on`] makes a new note about some scenes.
    fn takes_notes(&self) -> bool {
        false
    }
    fn note_on(&mut self, _scenes: Range<usize>) {}

    /// What is under a point of the body.
    fn hit(&self, cx: &Cx, stage: &Stage, at: Pos2) -> Option<Target>;

    /// Where something is on the screen, if this layer shows it. For popups and tests.
    fn place(&self, stage: &Stage, target: Target) -> Option<Rect>;

    /// Tells `say` the names of what is large enough to be used, for screen readers.
    fn named(&self, _cx: &Cx, _stage: &Stage, _say: &mut dyn FnMut(Target, Rect, &str)) {}

    /// A click on something of this layer. Returns true if that was all; otherwise the screen
    /// selects it.
    fn click(&mut self, _cx: &mut Cx, _stage: &Stage, _target: Target) -> bool {
        false
    }
    /// Entries for the context menu, above the common ones. `at` is where the click was.
    fn menu(&mut self, _ui: &mut Ui, _cx: &mut Cx, _stage: &Stage, _target: Option<Target>, _at: Pos2) {}

    /// The mouse went down here and starts to move. Returns true to take the drag; otherwise
    /// it moves the canvas.
    fn grab(&mut self, _cx: &Cx, _stage: &Stage, _at: Pos2) -> bool {
        false
    }
    /// The drag it has taken goes on or ends. Change the book once, at the end.
    fn pull(&mut self, _cx: &mut Cx, _stage: &Stage, _to: Pos2, _pull: Pull) {}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pull {
    Going,
    Dropped,
    /// Escape: leave everything as it was.
    Cancelled,
}
