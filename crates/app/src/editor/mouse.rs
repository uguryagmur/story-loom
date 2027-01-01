//! The mouse: placing the cursor, selecting, and carrying words.

use super::{
    Cursor, Editor, Reveal,
    carry::{Carry, copies},
    flow::At,
    is_copy,
};
use crate::cx::Cx;
use eframe::egui::{Event, Modifiers, PointerButton, Pos2, Response, Ui, Vec2};
use loom_core::{Pos, Text, TextRef};
use std::ops::Range;

/// Counts clicks that belong together.
#[derive(Default)]
pub struct Presses {
    count: u32,
    time: f64,
    pos: Pos2,
}

#[derive(Clone, Copy, PartialEq)]
enum Unit {
    Char,
    Word,
    Para,
}

/// Selecting with the mouse, in the unit it was started with.
pub struct Drag {
    text: TextRef,
    from: Range<Pos>,
    unit: Unit,
    /// Where the pointer was when the selection was last updated.
    pos: Pos2,
}

fn unit_at(text: &Text, pos: Pos, unit: Unit) -> Range<Pos> {
    match unit {
        Unit::Char => pos..pos,
        Unit::Word => text.word_at(pos),
        Unit::Para => Pos::new(pos.para, 0)..Pos::new(pos.para, text.para(pos.para).text.len()),
    }
}

impl Editor {
    pub(super) fn pointer(
        &mut self,
        ui: &Ui,
        cx: &mut Cx,
        r: &Response,
        origin: Pos2,
        height: f32,
        handed: bool,
    ) {
        let free = |pos| !self.covered.iter().any(|c| c.contains(pos));
        let on_page = handed || (r.hovered() && ui.input(|i| i.pointer.interact_pos()).is_some_and(free));
        let (events, now) = ui.input(|i| (i.events.clone(), i.time));
        for e in &events {
            let Event::PointerButton { pos, button, pressed, modifiers } = e else { continue };
            if !pressed && std::mem::take(&mut self.handed) {
                self.wants_focus = true;
            }
            match button {
                PointerButton::Primary if *pressed && on_page => {
                    self.press(ui, cx, r, origin, *pos, *modifiers, now);
                }
                PointerButton::Primary if !pressed => {
                    self.drag = None;
                    self.put_down(cx, origin, copies(ui, *modifiers));
                }
                PointerButton::Secondary if *pressed && on_page => {
                    self.finish_preedit(cx);
                    self.close_child(cx);
                    if self.press_cell(cx, *pos - origin) {
                        continue;
                    }
                    if let Some((at, byte, before)) = self.hit(*pos - origin) {
                        let pos = Pos::new(at.para, byte);
                        let text = self.flow.pieces[at.text].at;
                        let inside = self.is_selected(text, pos)
                            || self.edges().is_some_and(|[a, b]| a != b && b == (text, pos));
                        if !inside {
                            self.move_to(cx, Cursor { before, ..Cursor::at(text, pos) });
                            self.reveal = None;
                        }
                        self.open_menu(cx, text, pos);
                    }
                    r.request_focus();
                }
                _ => {}
            }
        }

        let Some(pos) = ui.input(|i| i.pointer.latest_pos()) else { return };
        if let Some(carry) = &self.carry {
            if !carry.begins(pos) {
                return;
            }
        } else if self.drag.is_none() {
            return;
        }
        let beyond =
            if pos.y < r.rect.top() { pos.y - r.rect.top() } else { (pos.y - r.rect.bottom()).max(0.0) };
        if beyond != 0.0 && height.is_finite() && !self.flow.look.is_some_and(|l| l.notes) {
            self.flow.scroll(beyond.clamp(-120.0, 120.0) * 12.0 * ui.input(|i| i.stable_dt.min(0.05)));
            self.flow.place(ui.ctx(), cx, height);
            ui.ctx().request_repaint();
        }
        let Some((at, byte, before)) = self.hit(pos - origin) else { return };
        let here = self.flow.pieces[at.text].at;
        let Some(text) = cx.book.text(here) else { return };
        let to = text.clamp(Pos::new(at.para, byte));
        if let Some(carry) = &mut self.carry {
            let to = Some(Cursor { before, ..Cursor::at(here, to) });
            if std::mem::replace(&mut carry.to, to) != to {
                ui.ctx().request_repaint();
            }
            return;
        }
        let Some(drag) = &mut self.drag else { return };
        if drag.pos == pos && beyond == 0.0 {
            return;
        }
        drag.pos = pos;
        let (began, from, unit) = (drag.text, drag.from.clone(), drag.unit);
        let Some(index) = self.flow.find(began) else { return };
        let part = unit_at(text, to, unit);
        let (anchor, head) = if (at.text, part.start) < (index, from.start) {
            (from.end, part.start)
        } else if at.text == index {
            (from.start, part.end.max(from.end))
        } else {
            (from.start, part.end)
        };
        let before = before && unit == Unit::Char;
        self.move_to(cx, Cursor { text: here, head, from: began, anchor, before });
        self.reveal = None;
        if self.flow.look.is_some_and(|l| l.notes) && beyond == 0.0 {
            self.reveal = Some(Reveal::Near);
        }
    }

    /// Drops what was carried. A click into the selection that carried nothing puts the cursor
    /// there.
    fn put_down(&mut self, cx: &mut Cx, origin: Pos2, copy: bool) {
        let Some(carry) = self.carry.take() else { return };
        if let Some(to) = carry.to {
            return self.drop_at(cx, to, copy);
        }
        if let Some((at, byte, before)) = self.hit(carry.pressed - origin) {
            let to = Cursor::at(self.flow.pieces[at.text].at, Pos::new(at.para, byte));
            self.move_to(cx, Cursor { before, ..to });
            self.reveal = None;
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn press(&mut self, ui: &Ui, cx: &mut Cx, r: &Response, origin: Pos2, pos: Pos2, m: Modifiers, now: f64) {
        r.request_focus();
        self.finish_preedit(cx);
        if self.closes_card(cx) || (!m.shift && self.press_cell(cx, pos - origin)) {
            return;
        }
        let Some((at, byte, before)) = self.hit(pos - origin) else { return };
        let index = self.flow.pieces[at.text].at;
        let Some(text) = cx.book.text(index) else { return };
        let to = text.clamp(Pos::new(at.para, byte));
        let delay = ui.ctx().options(|o| o.input_options.max_double_click_delay);
        let again = now - self.presses.time < delay && self.presses.pos.distance(pos) < 6.0;
        let count = if again { self.presses.count % 3 + 1 } else { 1 };
        self.presses = Presses { count, time: now, pos };
        if count == 1 && !m.shift && self.is_selected(index, to) && !is_copy(cx.book) {
            self.carry = Some(Carry::new(pos));
            return;
        }
        let old = self.cursor.filter(|_| m.shift);
        let unit = match count {
            _ if old.is_some() => Unit::Char,
            1 => Unit::Char,
            2 => Unit::Word,
            _ => Unit::Para,
        };
        let part = old.map_or_else(|| unit_at(text, to, unit), |c| c.anchor..c.anchor);
        let head = if old.is_some() { to } else { part.end };
        let before = before && unit == Unit::Char;
        let from = old.map_or(index, |c| c.from);
        self.move_to(cx, Cursor { text: index, head, from, anchor: part.start, before });
        self.reveal = None;
        self.drag = Some(Drag { text: from, from: part, unit, pos });
    }

    /// The place in the text nearest to a point of the page.
    fn hit(&self, p: Vec2) -> Option<(At, usize, bool)> {
        let shown = &self.flow.shown;
        let i = shown.partition_point(|s| s.y + s.laid.height <= p.y);
        let Some(s) = shown.get(i) else {
            let s = shown.last()?;
            let below = self.flow.after(s.at).is_none();
            let (byte, before) =
                if below { (s.laid.para.text.len(), false) } else { s.laid.hit(s.laid.lines.len() - 1, p.x) };
            return Some((s.at, byte, before));
        };
        if let Some(grid) = s.laid.grid.as_ref().filter(|g| p.y - s.y < g.size().y) {
            // A table is before or behind the place, never cut in two.
            let end = p.y - s.y > grid.size().y * 0.5;
            return Some((s.at, if end { s.laid.para.text.len() } else { 0 }, false));
        }
        let (byte, before) = s.laid.hit(s.laid.line_at(p.y - s.y), p.x);
        Some((s.at, byte, before))
    }

    /// Opens the cell there and hands the press on to it.
    fn press_cell(&mut self, cx: &mut Cx, p: Vec2) -> bool {
        let Some((scene, cell)) = self.cell_at(p) else { return false };
        self.open(cx, scene, cell, Pos::default());
        if let Some(child) = &mut self.inner {
            child.editor.pressed = true;
        }
        true
    }
}
