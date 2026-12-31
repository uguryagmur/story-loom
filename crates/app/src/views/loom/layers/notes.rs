//! General and important notes on the stretch of the story they are about.

mod pack;
mod paint;
mod scene_list;
mod window;

use crate::{
    cx::Cx,
    i18n::{count, msg, tr},
    icons,
    views::loom::{
        brief::{Ink, Mark},
        layer::{About, Layer, Pull, Stage, Target},
        line::Line,
    },
    widgets,
};
use eframe::egui::*;
use loom_core::{NodeId, StoryNoteId, story::Story};
use pack::{Packed, Part};
use std::ops::Range;
use window::Window;

const ROW: f32 = 24.0;
/// Free space below the rows, where a double-click always finds room for a new note.
const FOOT: f32 = 8.0;
const CROWD: f32 = 22.0;

struct Drag {
    note: StoryNoteId,
    part: Part,
    /// The end or scene below the mouse when it went down.
    start: usize,
    old: Range<usize>,
    open: [bool; 2],
    new: Range<usize>,
}

#[derive(Default)]
pub struct Notes {
    packed: Packed,
    only_important: bool,
    /// How many there are: important and other ones.
    count: [usize; 2],
    selected: Option<StoryNoteId>,
    window: Option<Window>,
    /// A new note is wanted: about these scenes, or about what is at hand.
    wanted: Option<Option<Range<usize>>>,
    /// The switch in the tools was used; the notes have to be laid out again.
    stale: bool,
    drag: Option<Drag>,
}

/// The nearest gap between two scenes.
fn gap_at(stage: &Stage, x: f32) -> usize {
    let scene = stage.axis.nearest(x);
    scene + usize::from(x > stage.axis.middle(scene))
}
/// Where `part` of a note would be with the mouse at `x`.
fn held(stage: &Stage, part: Part, x: f32) -> usize {
    if part == Part::Whole { stage.axis.nearest(x) } else { gap_at(stage, x) }
}

impl Notes {
    fn arrange(&mut self, story: &Story, cx: &Cx) {
        let edited = self.window.as_ref().and_then(|w| w.note);
        let draft = self.window.as_ref().filter(|w| w.note.is_none()).map(|w| (None, &w.draft));
        let shown = cx.book.notes.iter().filter(|(id, n)| {
            !self.only_important || n.important || [edited, self.selected].contains(&Some(**id))
        });
        self.packed = pack::pack(story, draft.into_iter().chain(shown.map(|(id, n)| (Some(*id), n))));
        let important = cx.book.notes.values().filter(|n| n.important).count();
        self.count = [important, cx.book.notes.len() - important];
    }

    fn open(&mut self, note: StoryNoteId, near: Option<usize>) {
        self.window = Some(Window::new(Some(note), near));
    }
    fn open_new(&mut self, cx: &Cx, stage: &Stage, scenes: Range<usize>) {
        let mut window = Window::new(None, Some(scenes.start));
        let scene = |at: usize| stage.story.scenes.get(at).map(|s| s.id);
        window.draft.span.from = scene(scenes.start);
        window.draft.span.until = scene(scenes.end - 1);
        window.draft.color = cx.book.notes.values().next_back().map_or(loom_core::Rgb::nth(3), |n| n.color);
        self.window = Some(window);
        self.arrange(stage.story, cx);
    }
    /// What a new note is about if she did not point at a scene: what is selected, or else
    /// the scene in the middle of the window.
    fn at_hand(stage: &Stage) -> Range<usize> {
        let of = |id: NodeId| {
            let lists = [&stage.story.books, &stage.story.parts, &stage.story.chapters];
            let stretch = lists.into_iter().flatten().find(|s| s.id == id).map(|s| s.scenes.clone());
            stretch.or(stage.story.position(id).map(|i| i..i + 1))
        };
        let selected = match stage.selected {
            Some(Target::Node(id)) => of(id),
            _ => None,
        };
        let middle = stage.axis.nearest(stage.clip.center().x);
        selected.unwrap_or(middle..middle + 1)
    }

    /// The notes that found no room, as a number that opens a list of them.
    fn crowds(&mut self, ui: &mut Ui, cx: &Cx, stage: &Stage) {
        let t = &stage.t;
        for (nth, (rect, notes)) in self.chips(stage).into_iter().enumerate() {
            let r = ui.interact(rect, ui.scope_id().with(("crowd", nth)), Sense::click());
            let fill = if r.hovered() { t.hover } else { t.raised };
            ui.painter().rect(rect, 8.0, fill, Stroke::new(1.0, t.line), StrokeKind::Inside);
            let text = widgets::text(format!("+{}", notes.len()), 11.0, 600.0, t.muted);
            let text = widgets::line(ui, text, 40.0);
            widgets::paint_line(ui, rect.center().x - text.size().x / 2.0, rect.center().y, text);
            let name = count!(notes.len(), "{n} more note here", "{n} more notes here");
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
            widgets::menu(&r, 230.0, |ui| {
                ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    for id in notes {
                        let Some(note) = cx.book.notes.get(&id) else { continue };
                        let title = pack::title_of(note);
                        if widgets::menu_color(ui, t, t.tint(note.color), &title, false).clicked() {
                            self.window = Some(Window::new(Some(id), None));
                        }
                    }
                });
            });
            r.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(name);
        }
    }
}

impl Layer for Notes {
    fn about(&self) -> About {
        About {
            id: "notes",
            icon: icons::STICKY_NOTE,
            name: tr("Notes"),
            hint: tr("General and important notes on the stretch of the story they are about"),
        }
    }
    fn prepare(&mut self, line: &Line, cx: &Cx) {
        self.drag = None;
        self.arrange(&line.story, cx);
    }
    fn brief(&self, story: &Story, cx: &Cx) -> Vec<Mark> {
        let mut out = vec![Mark::NONE; story.scenes.len()];
        for note in cx.book.notes.values() {
            let Some(scenes) = story.covered(&note.span).filter(|s| s.len() < out.len()) else { continue };
            // A flag where it begins, and a low band as far as it goes.
            let (ink, high) = if note.important { (Ink::Gold, 1.0) } else { (Ink::Of(note.color), 0.7) };
            for (nth, mark) in out[scenes].iter_mut().enumerate() {
                let high = if nth == 0 { high } else { high * 0.3 };
                if mark.high < high {
                    *mark = Mark { ink, high };
                }
            }
        }
        out
    }
    fn height(&self) -> f32 {
        let foot = if self.packed.crowds.is_empty() { FOOT } else { CROWD };
        self.packed.rows.max(1) as f32 * ROW + foot
    }
    fn empty(&self) -> &'static str {
        tr("Double-click here to pin a note to the story.")
    }

    fn head(&mut self, ui: &mut Ui, cx: &mut Cx, stage: &Stage) {
        let t = &stage.t;
        let [important, other] = self.count;
        // "3 important" and below it "5 more", or "5 notes" if none is important.
        let rest = if important > 0 {
            count!(other, "{n} more##note", "{n} more##notes")
        } else {
            count!(other, "{n} note", "{n} notes")
        };
        let lines = [
            (
                icons::STAR,
                t.accent,
                important,
                count!(important, "{n} important##note", "{n} important##notes"),
            ),
            (icons::STICKY_NOTE, t.muted, other, rest),
        ];
        for (row, (icon, color, _, name)) in lines.into_iter().filter(|l| l.2 > 0).enumerate() {
            let at = stage.head.left_top() + vec2(19.0, (row as f32 + 0.5) * ROW);
            ui.painter().text(at, Align2::CENTER_CENTER, icon, FontId::proportional(12.0), color);
            let text = widgets::text(name, 12.0, 450.0, t.muted);
            widgets::paint_line(ui, at.x + 11.0, at.y, widgets::line(ui, text, stage.head.width() - 40.0));
        }

        let selected = match stage.selected {
            Some(Target::Note(id)) => Some(id),
            _ => None,
        };
        if self.selected != selected || std::mem::take(&mut self.stale) {
            self.selected = selected;
            self.arrange(stage.story, cx);
            ui.ctx().request_repaint();
        }
        ui.scope_builder(UiBuilder::new().id_salt("crowds").max_rect(stage.body), |ui| {
            ui.set_clip_rect(stage.clip);
            self.crowds(ui, cx, stage);
        });
        self.window(ui, cx, stage);

        let twice = ui.input(|i| i.pointer.button_double_clicked(PointerButton::Primary));
        let at = ui.input(|i| i.pointer.interact_pos()).filter(|_| twice).filter(|p| {
            let free =
                self.hit(cx, stage, *p).is_none() && !self.chips(stage).iter().any(|c| c.0.contains(*p));
            free && stage.clip.contains(*p) && ui.ctx().layer_id_at(*p) == Some(ui.layer_id())
        });
        if let Some(p) = at {
            let scene = stage.axis.nearest(p.x);
            self.open_new(cx, stage, scene..scene + 1);
            ui.ctx().request_repaint();
        } else if let Some(scenes) = self.wanted.take() {
            let scenes = scenes.filter(|s| s.end <= stage.story.scenes.len());
            self.open_new(cx, stage, scenes.unwrap_or_else(|| Self::at_hand(stage)));
            ui.ctx().request_repaint();
        }
    }

    fn tools(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        if widgets::quiet(ui, &t, icons::PLUS, tr("New note")).clicked() {
            self.wanted = Some(None);
        }
        let hint = tr("Only important");
        if widgets::icon_button(ui, &t, icons::STAR, hint, self.only_important).clicked() {
            self.only_important = !self.only_important;
            self.stale = true;
            ui.ctx().request_repaint();
        }
    }

    fn paint(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        self.draw(p, cx, stage);
    }

    fn takes_notes(&self) -> bool {
        true
    }
    fn note_on(&mut self, scenes: Range<usize>) {
        self.wanted = Some(Some(scenes));
    }

    fn hit(&self, _: &Cx, stage: &Stage, at: Pos2) -> Option<Target> {
        let spots = self.spots(stage);
        let on = |s: &&paint::Spot| s.touch.contains(at);
        // Where two marks meet, the important one counts.
        let found = spots.iter().filter(on).max_by_key(|s| self.packed.items[s.item].important)?;
        self.packed.items[found.item].id.map(Target::Note)
    }

    fn place(&self, stage: &Stage, target: Target) -> Option<Rect> {
        let Target::Note(id) = target else { return None };
        let at = self.packed.items.iter().position(|i| i.id == Some(id));
        let spot = at.and_then(|at| self.spots(stage).into_iter().find(|s| s.item == at));
        spot.map(|s| s.rect)
            .or_else(|| self.chips(stage).into_iter().find(|c| c.1.contains(&id)).map(|c| c.0))
    }

    /// A click on the note that is selected already opens its window.
    fn click(&mut self, _: &mut Cx, stage: &Stage, target: Target) -> bool {
        match target {
            Target::Note(id) if stage.selected == Some(target) => {
                self.open(id, None);
                true
            }
            _ => false,
        }
    }

    fn menu(&mut self, ui: &mut Ui, cx: &mut Cx, stage: &Stage, target: Option<Target>, at: Pos2) {
        let t = cx.theme;
        let near = stage.axis.nearest(at.x);
        let note = match target {
            Some(Target::Note(id)) => cx.book.notes.get(&id).map(|n| (id, n.important)),
            _ => None,
        };
        if let Some((id, important)) = note {
            if widgets::menu_item(ui, &t, icons::PENCIL, tr("Edit note"), None).clicked() {
                self.open(id, Some(near));
            }
            if widgets::menu_choice(ui, &t, icons::STAR, tr("Important"), important).clicked() {
                cx.edit("mark note", |b| {
                    if let Some(n) = b.notes.get_mut(&id) {
                        n.important = !important;
                    }
                });
            }
        }
        if widgets::menu_item(ui, &t, icons::PLUS, tr("New note here"), None).clicked() {
            self.open_new(cx, stage, near..near + 1);
        }
        if let Some((id, _)) = note
            && widgets::menu_danger(ui, &t, icons::TRASH_2, tr("Delete note")).clicked()
        {
            window::delete(cx, id);
        }
    }

    fn grab(&mut self, cx: &Cx, stage: &Stage, at: Pos2) -> bool {
        let Some(Target::Note(note)) = self.hit(cx, stage, at) else { return false };
        let spots = self.spots(stage);
        let Some(spot) = spots.iter().find(|s| self.packed.items[s.item].id == Some(note)) else {
            return false;
        };
        let item = &self.packed.items[spot.item];
        let part = spot.part(at.x);
        // A note about the whole story has nowhere to go; the canvas moves instead.
        if part == Part::Whole && item.open == [true, true] {
            return false;
        }
        let (old, start) = (item.scenes.clone(), held(stage, part, at.x));
        self.drag = Some(Drag { note, part, start, new: old.clone(), old, open: item.open });
        true
    }
    fn pull(&mut self, cx: &mut Cx, stage: &Stage, to: Pos2, pull: Pull) {
        let Some(mut drag) = self.drag.take() else { return };
        let by = held(stage, drag.part, to.x) as isize - drag.start as isize;
        drag.new = pack::pulled(&drag.old, drag.open, drag.part, by, stage.story.scenes.len());
        match pull {
            Pull::Going => self.drag = Some(drag),
            Pull::Dropped if drag.new != drag.old => {
                let label = if drag.part == Part::Whole { msg!("move note") } else { msg!("stretch note") };
                cx.edit(label, |b| {
                    if let Some(n) = b.notes.get_mut(&drag.note) {
                        pack::write(stage.story, &mut n.span, &drag.old, &drag.new);
                    }
                });
            }
            Pull::Dropped | Pull::Cancelled => {}
        }
    }
}
