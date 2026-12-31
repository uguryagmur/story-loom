//! What the mouse and the keys do on the canvas, and the context menu: first what the layer
//! offers, then what fits everything of a kind.

use super::{
    Drag, FrameData, LoomView,
    axis::Axis,
    layer::{Pull, Target},
    overview::range_of,
};
use crate::{
    cx::{Command, Cx, View},
    i18n::tr,
    icons, widgets,
};
use eframe::egui::*;
use loom_core::story::{Story, ThreadId};
use std::ops::Range;

/// Where the context menu was opened.
#[derive(Clone, Copy)]
pub struct Spot {
    layer: usize,
    target: Option<Target>,
    at: Pos2,
}

impl LoomView {
    pub(super) fn pointer(
        &mut self,
        ui: &Ui,
        cx: &mut Cx,
        canvas: &Response,
        frame: &FrameData,
        over: Option<(usize, Option<Target>)>,
    ) {
        let at = ui.input(|i| i.pointer.interact_pos()).unwrap_or_default();
        if canvas.drag_started() {
            let from = ui.input(|i| i.pointer.press_origin()).unwrap_or(at);
            let layer =
                frame.layer_at(from, &self.rows).filter(|_| canvas.drag_started_by(PointerButton::Primary));
            let taken = layer.filter(|i| {
                let stage = frame.stage(*i, &self.rows);
                stage.is_some_and(|stage| self.rows[*i].layer.grab(cx, &stage, from))
            });
            self.drag = Some(taken.map_or(Drag::Pan, Drag::Layer));
        }
        match self.drag {
            Some(Drag::Pan) if canvas.dragged() => {
                let delta = canvas.drag_delta();
                self.camera.jump_to((self.camera.scale, self.camera.offset - delta.x));
                self.down -= delta.y;
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            }
            Some(Drag::Layer(i)) => {
                let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
                let pull = match (escape, canvas.dragged()) {
                    (true, _) => Pull::Cancelled,
                    (_, true) => Pull::Going,
                    _ => Pull::Dropped,
                };
                if let Some(stage) = frame.stage(i, &self.rows) {
                    self.rows[i].layer.pull(cx, &stage, at, pull);
                }
                if pull != Pull::Going {
                    self.drag = None;
                    ui.ctx().stop_dragging();
                }
            }
            _ => {}
        }
        if !canvas.dragged() {
            self.drag = None;
        }

        let target = over.and_then(|o| o.1);
        if canvas.double_clicked() {
            match target {
                Some(Target::Node(id)) if frame.story.position(id).is_some() => {
                    cx.commands.push(Command::Write(id));
                }
                Some(target) => self.close_up(cx, target),
                None => {}
            }
        } else if canvas.clicked() {
            canvas.request_focus();
            let done = over.is_some_and(|(i, target)| {
                let (Some(target), Some(stage)) = (target, frame.stage(i, &self.rows)) else { return false };
                self.rows[i].layer.click(cx, &stage, target)
            });
            if !done {
                // A second click on a thread lets go of it.
                let again = matches!(target, Some(Target::Thread(_))) && target == self.selected;
                if self.selected.is_none() {
                    let pause = ui.ctx().options(|o| o.input_options.max_double_click_delay);
                    self.opens = ui.input(|i| i.time) + pause;
                }
                self.select(cx, target.filter(|_| !again));
                if let (Some((layer, _)), Some(Target::Thread(_))) = (over, target) {
                    self.see_whole(layer);
                }
            }
        }
    }

    pub(super) fn keys(&mut self, ui: &Ui, cx: &mut Cx, canvas: &Response, axis: &Axis, story: &Story) {
        let mine = canvas.has_focus() || ui.memory(|m| m.focused().is_none());
        if !mine || self.busy || ui.memory(|m| m.top_modal_layer().is_some()) || Popup::is_any_open(ui.ctx())
        {
            return;
        }
        if canvas.has_focus() {
            let arrows = EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(canvas.id, arrows));
        }
        let pressed = |k| ui.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        if pressed(Key::Escape) {
            self.selected = None;
        }
        if pressed(Key::Plus) || pressed(Key::Equals) {
            self.zoom(1.6);
        }
        if pressed(Key::Minus) {
            self.zoom(1.0 / 1.6);
        }
        if pressed(Key::Num0) {
            self.show_all();
        }
        for (key, by) in [(Key::ArrowUp, -48.0), (Key::ArrowDown, 48.0)] {
            if pressed(key) {
                self.down += by;
            }
        }
        for (key, way) in [
            (Key::ArrowLeft, Way::Back),
            (Key::ArrowRight, Way::On),
            (Key::Home, Way::First),
            (Key::End, Way::Last),
        ] {
            if !pressed(key) {
                continue;
            }
            match self.beside(story, way) {
                Some(next) => self.go(cx, axis, story, next),
                None => {
                    let (scale, offset) = self.camera.ahead();
                    let offset = match way {
                        Way::Back => offset - axis.area.span() * 0.3,
                        Way::On => offset + axis.area.span() * 0.3,
                        Way::First => 0.0,
                        Way::Last => f32::MAX,
                    };
                    let to = axis.moved((scale, offset));
                    self.camera.glide_to((to.scale, to.offset));
                }
            }
        }
        if let Some(target) = self.selected
            && pressed(Key::Enter)
        {
            match target {
                Target::Node(id) if story.position(id).is_some() => cx.commands.push(Command::Write(id)),
                Target::Thread(ThreadId::Character(id) | ThreadId::Place(id)) => {
                    cx.commands.push(Command::OpenSheet(id));
                }
                target => self.close_up(cx, target),
            }
        }
    }

    /// The scene or chapter after or before the selected one, for the buttons of the panel.
    pub(super) fn turn_page(&mut self, cx: &mut Cx, story: &Story, on: bool) {
        let next = self.beside(story, if on { Way::On } else { Way::Back });
        if let (Some(next), Some(axis)) = (next, self.axis.clone()) {
            self.go(cx, &axis, story, next);
        }
    }

    /// The scene, chapter, part or book beside the selected one; at the ends the selected one.
    fn beside(&self, story: &Story, way: Way) -> Option<Target> {
        let Some(Target::Node(id)) = self.selected else { return None };
        let step = |at: usize, count: usize| match way {
            Way::Back => at.saturating_sub(1),
            Way::On => (at + 1).min(count - 1),
            Way::First => 0,
            Way::Last => count - 1,
        };
        if let Some(at) = story.position(id) {
            return Some(Target::Node(story.scenes[step(at, story.scenes.len())].id));
        }
        let list = [&story.books, &story.parts, &story.chapters]
            .into_iter()
            .find(|l| l.iter().any(|s| s.id == id))?;
        // In story order a book can come up several times.
        let mut each = vec![];
        for s in list {
            if !each.contains(&s.id) {
                each.push(s.id);
            }
        }
        let at = each.iter().position(|e| *e == id)?;
        Some(Target::Node(each[step(at, each.len())]))
    }

    // --- the context menu ------------------------------------------------------------------

    pub(super) fn context_menu(
        &mut self,
        cx: &mut Cx,
        canvas: &Response,
        frame: &FrameData,
        over: Option<(usize, Option<Target>)>,
    ) {
        if canvas.secondary_clicked() {
            let at = canvas.interact_pointer_pos().unwrap_or_default();
            self.menu = over.map(|(layer, target)| Spot { layer, target, at });
        }
        let Some(spot) = self.menu else { return };
        let t = cx.theme;
        let Spot { layer, target, at } = spot;
        Popup::context_menu(canvas).show(|ui| {
            ui.set_min_width(200.0);
            ui.spacing_mut().item_spacing.y = 1.0;
            if let Some(stage) = frame.stage(layer, &self.rows) {
                self.rows[layer].layer.menu(ui, cx, &stage, target, at);
            }
            self.note_here(ui, cx, frame, &spot);
            if let Some(target) = target {
                self.common(ui, cx, frame, target);
            } else if widgets::menu_item(ui, &t, icons::MAXIMIZE, tr("Show everything"), None).clicked() {
                self.show_all();
            }
        });
    }

    /// Wherever she is: a note about what is under the mouse, in the layer for notes.
    fn note_here(&mut self, ui: &mut Ui, cx: &mut Cx, frame: &FrameData, spot: &Spot) {
        if self.rows[spot.layer].layer.takes_notes() {
            return;
        }
        let stretch = match spot.target {
            Some(target @ Target::Node(_)) => range_of(cx, frame.story, target),
            _ => None,
        };
        let here = || frame.axis.at(spot.at.x).map(|at| at..at + 1);
        let Some(scenes) = stretch.or_else(here) else { return };
        let label = tr("New note here");
        if widgets::menu_item(ui, &cx.theme, icons::STICKY_NOTE, label, None).clicked() {
            self.new_note(cx, scenes);
        }
    }
    pub(super) fn new_note(&mut self, cx: &mut Cx, scenes: Range<usize>) {
        if let Some(notes) = self.rows.iter().position(|r| r.layer.takes_notes()) {
            self.switch_layer(cx, notes, true);
            self.fold(cx, notes, false);
            self.rows[notes].layer.note_on(scenes);
        }
    }

    fn common(&mut self, ui: &mut Ui, cx: &mut Cx, frame: &FrameData, target: Target) {
        let t = cx.theme;
        match target {
            Target::Node(id) => {
                let scene = frame.story.position(id).is_some();
                if scene
                    && widgets::menu_item(ui, &t, icons::PEN_LINE, tr("Open in the editor"), None).clicked()
                {
                    cx.commands.push(Command::Write(id));
                }
                if !scene && widgets::menu_item(ui, &t, icons::ZOOM_IN, tr("Fill the window"), None).clicked()
                {
                    self.close_up(cx, target);
                }
                let volume = cx.book.is_series() && cx.book.volumes().contains(&id);
                if volume && widgets::menu_item(ui, &t, icons::EYE, tr("Show only this book"), None).clicked()
                {
                    self.only_book(cx, id);
                }
                if widgets::menu_item(ui, &t, icons::LAYOUT_GRID, tr("Show on the board"), None).clicked() {
                    (cx.nav.node, cx.nav.view) = (Some(id), View::Board);
                }
            }
            Target::Thread(ThreadId::Character(id) | ThreadId::Place(id)) => {
                if widgets::menu_item(ui, &t, icons::NOTEBOOK_PEN, tr("Open the sheet"), None).clicked() {
                    cx.commands.push(Command::OpenSheet(id));
                }
            }
            Target::Note(_)
                if widgets::menu_item(ui, &t, icons::ZOOM_IN, tr("Fill the window"), None).clicked() =>
            {
                self.close_up(cx, target);
            }
            _ => {}
        }
    }
}

#[derive(Clone, Copy)]
enum Way {
    Back,
    On,
    First,
    Last,
}
