//! The small window at a note: everything about it can be changed here.

use super::{Notes, Part};
use crate::{
    cx::Cx,
    i18n::{msg, tr},
    icons,
    playback::cut,
    scene_list::SceneList,
    views::loom::{
        card,
        layer::{Layer, Stage, Target},
    },
    widgets,
};
use eframe::egui::*;
use loom_core::{Span, StoryNote, StoryNoteId, moment};

const FORM: f32 = 300.0;
const LIST: f32 = 380.0;
/// Typing goes on as one step of undo if the pause is shorter, in seconds.
const PAUSE: f64 = 1.0;

pub struct Window {
    /// `None` until something is written: a note she gives up leaves no trace.
    pub note: Option<StoryNoteId>,
    pub draft: StoryNote,
    /// The scene the window stands at, for notes that are wider than the screen.
    near: Option<usize>,
    /// The note was made here and the last word was typed then.
    typed: Option<f64>,
    choosing: Option<(Part, SceneList)>,
    /// The pass it was last drawn in.
    seen: Option<u64>,
}

#[derive(Clone, Copy, PartialEq)]
enum Answer {
    Stay,
    Done,
    Delete,
}

impl Window {
    pub fn new(note: Option<StoryNoteId>, near: Option<usize>) -> Self {
        Self { note, draft: StoryNote::default(), near, typed: None, choosing: None, seen: None }
    }

    fn save(&mut self, cx: &mut Cx, now: f64, new: StoryNote) {
        match self.note {
            Some(id) => {
                let fresh = self.typed.is_some_and(|last| now - last < PAUSE);
                self.typed = self.typed.filter(|_| fresh).map(|_| now);
                cx.edit_run(if fresh { msg!("new note") } else { msg!("edit note") }, None, |b| {
                    b.notes.insert(id, new);
                });
            }
            None if new.title.trim().is_empty() && new.text.trim().is_empty() => self.draft = new,
            None => {
                self.typed = Some(now);
                self.note = Some(cx.edit_run("new note", None, |b| {
                    let id = b.new_id();
                    b.notes.insert(id, new);
                    id
                }));
            }
        }
    }

    fn form(&mut self, ui: &mut Ui, cx: &Cx, places: &moment::Ends, note: &mut StoryNote) -> Answer {
        let t = cx.theme;
        ui.spacing_mut().item_spacing.y = 6.0;
        let title = widgets::field(ui, tr("Title"), tr("What is the note about?"), &mut note.title);
        if self.seen.is_none() {
            title.request_focus();
        }
        let done = title.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
            widgets::area(ui, tr("Text##of a note"), tr("Your thoughts"), &mut note.text, 3);
        });
        widgets::switch(ui, &t, tr("Important"), &mut note.important);
        widgets::colors(ui, &t, &mut note.color);
        let ends = [
            (
                Part::From,
                tr("From##first scene of a note"),
                tr("First scene"),
                note.span.from,
                tr("From the start"),
            ),
            (
                Part::Until,
                tr("Until##last scene of a note"),
                tr("Last scene"),
                note.span.until,
                tr("Until the end"),
            ),
        ];
        let indent = card::column(ui, &ends.each_ref().map(|e| e.1), 12.0);
        for (part, word, name, scene, open) in ends {
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(vec2(indent, 30.0), Layout::left_to_right(Align::Center), |ui| {
                    ui.set_min_width(indent);
                    ui.label(widgets::text(word, 12.0, 500.0, t.muted));
                });
                let label = scene.map_or(open.to_owned(), |id| card::scene_name(cx.book, id));
                let r = widgets::dropdown(ui, &t, "", name, &label, ui.available_width());
                ui.painter().rect_stroke(r.rect, 8.0, Stroke::new(1.0, t.line), StrokeKind::Inside);
                if r.clicked() {
                    self.choosing = Some((part, SceneList::new(cx)));
                }
            });
        }
        if let Some(text) = cut(places, &note.span) {
            ui.add(Label::new(widgets::text(text, 12.0, 450.0, t.muted)).wrap());
        }
        ui.add_space(4.0);
        let mut answer = if done { Answer::Done } else { Answer::Stay };
        ui.horizontal(|ui| {
            if widgets::quiet(ui, &t, icons::TRASH_2, tr("Delete note")).clicked() {
                answer = Answer::Delete;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::primary(ui, &t, icons::CHECK, tr("Done##button")).clicked() {
                    answer = Answer::Done;
                }
            });
        });
        answer
    }

    /// The window turns into a list of scenes and back.
    fn choose(&mut self, ui: &mut Ui, cx: &Cx, span: &mut Span) {
        let Some((part, list)) = &mut self.choosing else { return };
        let (head, open, now) = match part {
            Part::From => (tr("First scene"), tr("From the start"), span.from),
            _ => (tr("Last scene"), tr("Until the end"), span.until),
        };
        let back = ui.horizontal(|ui| {
            let back = widgets::icon_button(ui, &cx.theme, icons::ARROW_LEFT, tr("Back"), false).clicked();
            ui.label(widgets::text(head, 13.0, 600.0, cx.theme.text));
            back
        });
        let picked = list.ui(ui, cx, open, now);
        if let Some(scene) = picked {
            *span = with_end(cx.nav.playhead.order, cx.book, *span, *part, scene);
        }
        // Escape goes one step back and does not close the window.
        let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        if picked.is_some() || back.inner || escape {
            self.choosing = None;
        }
    }
}

/// The span with another end. If it would end before it starts, the other end follows.
fn with_end(
    order: moment::Order,
    book: &loom_core::Book,
    old: Span,
    part: Part,
    scene: Option<loom_core::NodeId>,
) -> Span {
    let mut span = old;
    match part {
        Part::From => span.from = scene,
        _ => span.until = scene,
    }
    let both = span.from.is_some() && span.until.is_some();
    if both && moment::Ends::new(book, order, |_| true).covered(&span).is_none() {
        span = Span { from: scene, until: scene };
    }
    span
}

pub fn delete(cx: &mut Cx, note: StoryNoteId) {
    cx.edit("delete note", |b| b.notes.remove(&note));
    cx.say(tr("The note is deleted. You can undo this."));
}

impl Notes {
    /// Where the window stands: at the note, or at the edge if that is out of sight.
    fn anchor(&self, stage: &Stage, window: &Window) -> Rect {
        let spots = self.spots(stage);
        let spot = spots.iter().find(|s| self.packed.items[s.item].id == window.note).map(|s| s.rect);
        let rect = spot.or_else(|| self.place(stage, Target::Note(window.note?)));
        let near = window.near.map(|scene| stage.axis.middle(scene.min(stage.axis.len() - 1)));
        let clip = stage.clip;
        let rect = rect.unwrap_or(Rect::from_center_size(
            pos2(near.unwrap_or(clip.center().x), clip.center().y),
            Vec2::splat(20.0),
        ));
        let within = |x: f32| x.max(clip.left()).min(clip.right());
        let (left, right) = (within(rect.left()), within(rect.right()));
        let x = near.map_or(left, |x| (x - 10.0).max(left).min(right));
        Rect::from_x_y_ranges(x..=right.min(x + 20.0), rect.y_range())
    }

    pub(super) fn window(&mut self, ui: &Ui, cx: &mut Cx, stage: &Stage) {
        let Some(mut w) = self.window.take() else { return };
        let pass = ui.ctx().cumulative_pass_nr();
        // She went to another screen in the meantime.
        if w.seen.is_some_and(|seen| pass > seen + 2) {
            return;
        }
        let before = match w.note {
            Some(id) => cx.book.notes.get(&id).cloned(),
            None => Some(w.draft.clone()),
        };
        let Some(before) = before else { return };
        let mut note = before.clone();
        let mut open = true;
        let id = Id::unique("loom-note");
        let width = if w.choosing.is_some() { LIST } else { FORM };
        let shown = Popup::new(id, ui.ctx().clone(), self.anchor(stage, &w), ui.layer_id())
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .frame(Frame::popup(ui.style()).inner_margin(14).corner_radius(14))
            .open_bool(&mut open)
            .gap(8.0)
            .width(width)
            .show(|ui| {
                ui.set_width(width);
                if w.choosing.is_some() {
                    w.choose(ui, cx, &mut note.span);
                    Answer::Stay
                } else {
                    w.form(ui, cx, stage.story.ends(), &mut note)
                }
            });
        w.seen = Some(pass);
        let answer = shown.map_or(Answer::Stay, |s| s.inner);
        let changed = note != before;
        if changed {
            w.save(cx, ui.input(|i| i.time), note);
        }
        if !open {
            // The same key would let go of the selection, too.
            ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        }
        if answer == Answer::Delete
            && let Some(id) = w.note
        {
            delete(cx, id);
        }
        if open && answer == Answer::Stay {
            self.window = Some(w);
        } else {
            cx.history.end_run();
            self.stale = true;
        }
        if changed || self.stale {
            self.stale = true;
            ui.ctx().request_repaint();
        }
    }
}
