//! A footnote or the cell of a table while it is written: an editor inside the editor. It has its
//! own cursor and keyboard; the text around it only knows where it is and what happens at its ends.

use super::{Cursor, Editor, Layout, Reveal, edit, flow::At, is_copy, table::Change};
use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::{Area, Id, Margin, Order, Pos2, Rect, ScrollArea, Sense, Ui, UiBuilder, pos2, vec2};
use loom_core::{Book, Inner, NOTE, Part, Pos, Text, TextRef};

pub struct Child {
    pub scene: TextRef,
    pub at: Inner,
    pub editor: Editor,
    /// Its place was looked up in the text of this frame.
    known: bool,
    /// Where the card of a footnote was in the last frame.
    pub(super) card: Option<Rect>,
}

/// How the cursor wants to leave a cell or a footnote.
#[derive(Clone, Copy, PartialEq)]
pub enum Leave {
    /// Back to the text around it.
    Out,
    /// To the next or previous cell.
    Cell { next: bool, adds: bool },
    /// Up or down at this x.
    Line { down: bool, x: f32 },
    /// The menu of the table was used.
    Table(Change),
}

/// The scene around a footnote or cell.
pub fn around(text: TextRef) -> Option<(TextRef, Inner)> {
    match text {
        TextRef::Inner(id, inner) => Some((TextRef::Scene(id), inner)),
        _ => None,
    }
}
pub fn inside(scene: TextRef, inner: Inner) -> Option<TextRef> {
    match scene {
        TextRef::Scene(id) => Some(TextRef::Inner(id, inner)),
        _ => None,
    }
}

/// Where the cursor of the scene is while something in it is written: behind the sign, or at the
/// table.
fn beside(text: &Text, inner: Inner) -> Pos {
    let sign = text.sign_of(inner).map(|p| Pos::new(p.para, p.byte + NOTE.len_utf8()));
    sign.unwrap_or(Pos::new(inner.para, 0))
}

/// A footnote without words that she has left. What was undone can still be done again, so it
/// stays then.
fn is_forsaken(cx: &Cx, scene: TextRef, note: Inner) -> bool {
    let words = cx.book.text(scene).and_then(|t| t.inner(note));
    matches!(note.part, Part::Note(_))
        && !is_copy(cx.book)
        && words.is_some_and(Text::is_empty)
        && cx.history.redo_label().is_none()
}

const CARD: f32 = 440.0;

impl Editor {
    /// Whether a footnote or a cell is being written.
    pub(super) fn is_inside(&self) -> bool {
        self.inner.is_some()
    }
    /// Escape first closes what is open in the text. Returns whether there was something.
    pub fn step_out(&mut self, cx: &mut Cx) -> bool {
        if self.close_offer() {
            return true;
        }
        match self.inner.as_ref().map(|c| c.at.part) {
            Some(Part::Cell(..)) => self.change_here(cx, Change::Caption),
            Some(Part::Note(_)) => {
                self.close_child(cx);
                self.wants_focus = true;
            }
            None => return false,
        }
        true
    }
    pub(super) fn child(&self) -> Option<&Editor> {
        self.inner.as_ref().map(|c| &c.editor)
    }
    /// Has the keyboard, or gets it in the next frame.
    fn writes(&self) -> bool {
        self.had_focus || self.wants_focus
    }
    pub(super) fn in_cell(&self) -> bool {
        self.cursor.is_some_and(|c| matches!(c.text, TextRef::Inner(_, Inner { part: Part::Cell(..), .. })))
    }

    /// Puts the cursor into a text, which may be inside of another one.
    pub(super) fn stand(&mut self, c: Cursor, reveal: Reveal, focus: bool) {
        let around = around(c.text).filter(|_| self.owner.is_none());
        let Some((scene, at)) = around else {
            // Whoever had the keyboard hands it on.
            let old = self.inner.take();
            let had = old.as_ref().is_some_and(|c| c.editor.writes());
            self.left = old.map(|c| (c.scene, c.at)).or(self.left.take());
            self.put(c, reveal);
            self.wants_focus |= focus || had;
            return;
        };
        let mut child = match self.inner.take() {
            Some(child) if (child.scene, child.at) == (scene, at) => child,
            other => {
                self.wants_focus |= other.as_ref().is_some_and(|c| c.editor.writes());
                self.left = other.map(|c| (c.scene, c.at)).or(self.left.take());
                Box::new(Child { scene, at, editor: Self::default(), known: false, card: None })
            }
        };
        child.known = false;
        child.editor.put(c, reveal);
        child.editor.wants_focus |= focus || self.had_focus || std::mem::take(&mut self.wants_focus);
        self.inner = Some(child);
        self.put(Cursor::at(scene, Pos::new(at.para, 0)), Reveal::Near);
        self.reveal = None;
    }

    /// Before the text of this frame is taken over: which paragraph the child is in.
    pub(super) fn hold_child(&mut self) {
        let at = self.inner.as_ref().filter(|c| c.known);
        self.flow.within = at.and_then(|c| Some(At { text: self.flow.find(c.scene)?, para: c.at.para }));
    }
    /// Afterwards: the paragraph may have moved, or it is gone.
    pub(super) fn follow_child(&mut self, book: &Book) {
        let Some(child) = &mut self.inner else { return };
        if let Some(at) = self.flow.within.take().filter(|_| child.known) {
            child.at.para = at.para;
        }
        let here = inside(child.scene, child.at);
        let alive = here.is_some_and(|t| book.text(t).is_some())
            && self.cursor.is_some_and(|c| c.text == child.scene);
        if let (true, Some(here), Some(text)) = (alive, here, book.text(child.scene)) {
            if let Some(c) = &mut child.editor.cursor {
                (c.text, c.from) = (here, here);
            }
            self.cursor = Some(Cursor::at(child.scene, text.clamp(beside(text, child.at))));
            child.known = true;
        } else {
            self.wants_focus |= child.editor.writes();
            self.left = Some((child.scene, child.at));
            self.inner = None;
        }
    }

    /// The cursor went from a footnote straight to another place. If nothing was written, the
    /// footnote goes away all the same.
    pub(super) fn sweep(&mut self, cx: &mut Cx) {
        let Some((scene, note)) = self.left.take() else { return };
        if !is_forsaken(cx, scene, note) {
            return;
        }
        let Some(mut text) = cx.book.text(scene).cloned() else { return };
        let Some(sign) = text.sign_of(note) else { return };
        let end = Pos::new(sign.para, sign.byte + NOTE.len_utf8());
        edit::delete(&mut text, sign..end);
        // What stands behind it moves up.
        let back = |pos: &mut Pos| {
            if pos.para == sign.para && pos.byte >= end.byte {
                pos.byte -= NOTE.len_utf8();
            }
        };
        if let Some(c) = &mut self.cursor {
            (c.text == scene).then(|| back(&mut c.head));
            (c.from == scene).then(|| back(&mut c.anchor));
        }
        if let Some(child) = self.inner.as_mut().filter(|c| c.scene == scene && c.at.para == note.para)
            && let (Part::Note(n), Part::Note(gone)) = (&mut child.at.part, note.part)
            && *n > gone
        {
            *n -= 1;
        }
        cx.history.end_run();
        cx.edit_run("footnote", self.place(), |b| {
            if let Some(t) = b.text_mut(scene) {
                *t = text;
            }
        });
        cx.history.end_run();
    }

    /// Goes back to the text around it. A footnote without words goes away.
    pub(super) fn close_child(&mut self, cx: &mut Cx) {
        let Some(mut child) = self.inner.take() else { return };
        child.editor.finish_preedit(cx);
        let Some(text) = cx.book.text(child.scene) else { return };
        let at = beside(text, child.at);
        let sign = text.sign_of(child.at);
        self.put(Cursor::at(child.scene, at), Reveal::Near);
        self.wants_focus |= child.editor.writes();
        if let Some(sign) = sign.filter(|_| is_forsaken(cx, child.scene, child.at)) {
            self.edit(cx, "footnote", false, |t, _| edit::delete(t, sign..at));
        }
    }
    pub(super) fn delete_note(&mut self, cx: &mut Cx) {
        if is_copy(cx.book) {
            return;
        }
        let Some(child) = self.inner.take() else { return };
        let Some(sign) = cx.book.text(child.scene).and_then(|t| t.sign_of(child.at)) else { return };
        self.put(Cursor::at(child.scene, sign), Reveal::Near);
        let end = Pos::new(sign.para, sign.byte + NOTE.len_utf8());
        self.edit(cx, "delete footnote", false, |t, _| edit::delete(t, sign..end));
        self.wants_focus = true;
    }

    /// Opens a footnote or cell with the cursor there and gives it the keyboard.
    pub(super) fn open(&mut self, cx: &mut Cx, scene: TextRef, at: Inner, pos: Pos) {
        let Some(text) = inside(scene, at) else { return };
        cx.history.end_run();
        self.stand(Cursor::at(text, pos), Reveal::Near, true);
    }
    pub(super) fn open_end(&mut self, cx: &mut Cx, scene: TextRef, at: Inner) {
        let end = cx.book.text(scene).and_then(|t| t.inner(at)).map(Text::end);
        self.open(cx, scene, at, end.unwrap_or_default());
    }

    /// What is typed into a cell. The cell is painted later, when its table has its new height.
    pub(super) fn cell_input(&mut self, ui: &mut Ui, cx: &mut Cx, id: Id, origin: Pos2, height: f32) {
        let Some(mut child) = self.inner.take() else { return };
        let Part::Cell(row, column) = child.at.part else {
            self.inner = Some(child);
            return;
        };
        let (Some(text), Some(index)) = (inside(child.scene, child.at), self.flow.find(child.scene)) else {
            return;
        };
        let at = At { text: index, para: child.at.para };
        let laid = self.flow.laid(ui.ctx(), cx, at);
        let Some(grid) = laid.and_then(|l| l.grid.clone()) else { return };
        let (Some(rect), Some(words)) = (grid.rect(row, column), grid.inside(row, column)) else { return };
        let look = grid.cells[row][column].look;
        let top = self.flow.shown.iter().find(|s| s.at == at).map(|s| origin + vec2(0.0, s.y));
        // A cell that was scrolled away keeps the keyboard.
        let place = top.map_or(Rect::NOTHING, |t| rect.translate(t.to_vec2()));

        let e = &mut child.editor;
        e.owner = Some(id);
        e.found = self.found.iter().filter(|f| f.0 == text).cloned().collect();
        e.learn_words(cx);
        e.flow.pad = (0.0, 0.0);
        e.sync(ui.ctx(), cx, &[text], look);
        e.flow.place(ui.ctx(), cx, f32::INFINITY);
        let r = ui.interact(place, id.with("cell"), Sense::click_and_drag());
        let origin = top.unwrap_or(origin) + words.min.to_vec2();
        e.covered.clone_from(&self.covered);
        e.input(ui, cx, &r, origin, f32::INFINITY);
        e.flow.place(ui.ctx(), cx, f32::INFINITY);
        self.flow.refresh(cx.book, index);

        // Its place in the window, for the page to follow.
        if let Some(how) = e.reveal {
            let caret = e.here().and_then(|(text, c)| {
                let laid = e.flow.laid(ui.ctx(), cx, At { text, para: c.head.para })?;
                let line = &laid.lines[laid.caret(c.head.byte, c.before).0];
                let y = e.flow.shown.iter().find(|s| s.at.para == c.head.para)?.y;
                Some((y + line.y, laid.line_height))
            });
            match (self.flow.y_of(ui.ctx(), cx, at, height * 2.0), caret) {
                (Some(y), Some((line, high))) => {
                    e.reveal = None;
                    self.bring(ui.ctx(), cx, y + words.top() + line, high, height, how);
                }
                _ => self.reveal = Some(Reveal::Around),
            }
        }
        self.pass_on(&child);
        let leave = child.editor.leave.take();
        child.card = None;
        self.inner = Some(child);
        if let Some(leave) = leave {
            self.leave(ui, cx, at, (row, column), leave);
            ui.ctx().request_repaint();
        }
    }
    /// What others want to know about the place where she writes.
    fn pass_on(&mut self, child: &Child) {
        self.open_comment = child.editor.open_comment;
        self.commented = self.cursor;
    }

    /// Paints the open cell in its place, with cursor and selection.
    pub(super) fn cell_paint(&mut self, ui: &mut Ui, cx: &mut Cx, id: Id, origin: Pos2) {
        let Some(mut child) = self.inner.take() else { return };
        if let Part::Cell(row, column) = child.at.part
            && let Some(text) = self.flow.find(child.scene)
            && let Some(s) = self.flow.shown.iter().find(|s| s.at == At { text, para: child.at.para })
            && let Some(grid) = &s.laid.grid
            && let (Some(rect), Some(words)) = (grid.rect(row, column), grid.inside(row, column))
        {
            let top = origin + vec2(0.0, s.y);
            let r = ui.interact(rect.translate(top.to_vec2()), id.with("cell"), Sense::click_and_drag());
            child.editor.paint(ui, cx, &r, top + words.min.to_vec2());
        }
        self.inner = Some(child);
    }

    /// The card of a footnote, below the sentence with its sign or above it.
    pub(super) fn note_card(&mut self, ui: &mut Ui, cx: &mut Cx, id: Id, origin: Pos2, screen: Rect) {
        let Some(mut child) = self.inner.take() else { return };
        let Part::Note(_) = child.at.part else {
            self.inner = Some(child);
            return;
        };
        let (Some(text), Some(index)) = (inside(child.scene, child.at), self.flow.find(child.scene)) else {
            return;
        };
        let Some((spot, number)) = self.sign_place(cx, index, child.at, origin) else {
            self.inner = Some(child);
            return;
        };
        let t = cx.theme;
        let (page, zoom) = self.flow.look.map_or((CARD, 1.0), |l| (l.width, l.zoom));
        let width = (CARD * zoom).min(page + 24.0).min(screen.width() - 16.0);
        let height = child.card.map_or(110.0, |c| c.height());
        let fits = |y: f32| y >= screen.top() + 4.0 && y + height <= screen.bottom() - 4.0;
        let (below, above) = (spot.bottom() + 8.0, spot.top() - 8.0 - height);
        let y = if fits(below) || !fits(above) { below } else { above };
        // The sign may be scrolled away; the card then waits at the edge.
        let y = y.min(screen.bottom() - 4.0 - height).max(screen.top() + 4.0);
        let left = (spot.center().x - width * 0.5)
            .min(origin.x + page + 12.0 - width)
            .max(origin.x - 12.0)
            .max(screen.left() + 8.0);

        let e = &mut child.editor;
        e.owner = Some(id);
        e.found = self.found.iter().filter(|f| f.0 == text).cloned().collect();
        let mut delete = false;
        let area = Area::new(id.with("footnote"))
            .order(Order::Middle)
            .constrain(false)
            .fixed_pos(pos2(left, y))
            .fade_in(false);
        let out = area.show(ui.ctx(), |ui| {
            let frame = widgets::card(&t).fill(t.page).inner_margin(Margin::symmetric(14, 10));
            frame.shadow(t.shadow(18)).show(ui, |ui| {
                ui.set_width(width - 28.0);
                ui.spacing_mut().item_spacing.y = 4.0;
                let head = ui.allocate_exact_size(vec2(width - 28.0, 24.0), Sense::hover()).0;
                let title = widgets::text(tr!("Footnote {n}", n = number), 12.0, 600.0, t.muted);
                let title = widgets::line(ui, title, width - 70.0);
                widgets::paint_line(ui, head.left(), head.center().y, title);
                let corner = Rect::from_min_max(pos2(head.right() - 26.0, head.top()), head.max);
                let corner = UiBuilder::new().max_rect(corner);
                let corner = if is_copy(cx.book) { corner.invisible() } else { corner };
                ui.scope_builder(corner, |ui| {
                    delete =
                        widgets::icon_button(ui, &t, icons::TRASH_2, tr("Delete footnote"), false).clicked();
                });
                ScrollArea::vertical().max_height((screen.height() * 0.4).max(80.0)).show(ui, |ui| {
                    ui.set_width(width - 28.0);
                    e.show(ui, cx, &[text], Layout::Footnote);
                });
            });
        });
        self.flow.refresh(cx.book, index);
        let rect = out.response.rect;
        if child.card.is_none_or(|c| (c.height() - rect.height()).abs() > 0.5) {
            ui.ctx().request_repaint();
        }
        child.card = Some(rect);
        self.pass_on(&child);
        let leave = child.editor.leave.take();
        self.inner = Some(child);
        if delete {
            self.delete_note(cx);
        } else if leave == Some(Leave::Out) {
            self.close_child(cx);
            self.wants_focus = true;
        } else {
            return;
        }
        ui.ctx().request_repaint();
    }

    /// A press beside the card of a footnote only closes it.
    pub(super) fn closes_card(&mut self, cx: &mut Cx) -> bool {
        let card = self.inner.as_ref().is_some_and(|c| c.card.is_some());
        self.close_child(cx);
        card
    }
}
