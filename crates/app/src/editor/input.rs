//! Mouse, keyboard, clipboard and input methods.

use super::{Action, Cursor, Editor, Reveal, edit, flow::At};
use crate::cx::{Command, Cx};
use eframe::egui::{Event, EventFilter, ImeEvent, Key, Modifiers, PointerButton, Pos2, Response, Ui};
use loom_core::{Format, ParaKind, Pos, Style, Text};
use std::{ops::Range, sync::Arc};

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
    pub(super) fn input(&mut self, ui: &mut Ui, cx: &mut Cx, r: &Response, origin: Pos2, height: f32) {
        if self.wants_focus && self.here().is_some() {
            self.wants_focus = false;
            r.request_focus();
        }
        self.pointer(ui, cx, r, origin, height);
        self.context_menu(cx, r);
        if !r.has_focus() {
            self.preedit = None;
            self.show_preedit(cx);
            return;
        }
        let notes = self.flow.look.is_some_and(|l| l.notes);
        let filter =
            EventFilter { tab: !notes, horizontal_arrows: true, vertical_arrows: true, escape: true };
        ui.memory_mut(|m| m.set_focus_lock_filter(r.id, filter));

        let events = ui.input(|i| i.events.clone());
        let used: Vec<bool> =
            (0..events.len()).map(|i| self.event(ui, cx, &events[i], events.get(i + 1), height)).collect();
        let mut used = used.into_iter();
        ui.input_mut(|i| i.events.retain(|_| !used.next().unwrap_or(false)));
        self.show_preedit(cx);
    }

    fn pointer(&mut self, ui: &Ui, cx: &mut Cx, r: &Response, origin: Pos2, height: f32) {
        let (events, now) = ui.input(|i| (i.events.clone(), i.time));
        for e in &events {
            let Event::PointerButton { pos, button, pressed, modifiers } = e else { continue };
            match button {
                PointerButton::Primary if *pressed && r.hovered() => {
                    self.press(ui, cx, r, origin, *pos, *modifiers, now);
                }
                PointerButton::Primary if !pressed => self.drag = None,
                PointerButton::Secondary if *pressed && r.hovered() => {
                    self.finish_preedit(cx);
                    if let Some((at, byte, before)) = self.hit(*pos - origin) {
                        let pos = Pos::new(at.para, byte);
                        let text = self.flow.pieces[at.text].at;
                        let inside = self.cursor.is_some_and(|c| {
                            c.text == text
                                && c.range().start <= pos
                                && pos <= c.range().end
                                && c.anchor != c.head
                        });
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
        let Some(drag) = &mut self.drag else { return };
        let beyond =
            if pos.y < r.rect.top() { pos.y - r.rect.top() } else { (pos.y - r.rect.bottom()).max(0.0) };
        if drag.pos == pos && beyond == 0.0 {
            return;
        }
        drag.pos = pos;
        let (from, unit) = (drag.from.clone(), drag.unit);
        if beyond != 0.0 && height.is_finite() && !self.flow.look.is_some_and(|l| l.notes) {
            self.flow.scroll(beyond.clamp(-120.0, 120.0) * 12.0 * ui.input(|i| i.stable_dt.min(0.05)));
            self.flow.place(ui.ctx(), cx, height);
            ui.ctx().request_repaint();
        }
        let Some((index, c)) = self.here() else { return };
        let Some((at, byte, before)) = self.hit(pos - origin) else { return };
        let Some(text) = cx.book.text(c.text) else { return };
        // The selection stays in the text where it began.
        let to = match at.text.cmp(&index) {
            std::cmp::Ordering::Less => text.start(),
            std::cmp::Ordering::Equal => text.clamp(Pos::new(at.para, byte)),
            std::cmp::Ordering::Greater => text.end(),
        };
        let part = unit_at(text, to, unit);
        let (anchor, head) = if part.start < from.start {
            (from.end, part.start)
        } else {
            (from.start, part.end.max(from.end))
        };
        self.move_to(cx, Cursor { text: c.text, anchor, head, before: before && unit == Unit::Char });
        self.reveal = None;
        if self.flow.look.is_some_and(|l| l.notes) && beyond == 0.0 {
            self.reveal = Some(Reveal::Near);
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn press(&mut self, ui: &Ui, cx: &mut Cx, r: &Response, origin: Pos2, pos: Pos2, m: Modifiers, now: f64) {
        r.request_focus();
        self.finish_preedit(cx);
        let Some((at, byte, before)) = self.hit(pos - origin) else { return };
        let index = self.flow.pieces[at.text].at;
        let Some(text) = cx.book.text(index) else { return };
        let to = text.clamp(Pos::new(at.para, byte));
        let delay = ui.ctx().options(|o| o.input_options.max_double_click_delay);
        let again = now - self.presses.time < delay && self.presses.pos.distance(pos) < 6.0;
        let count = if again { self.presses.count % 3 + 1 } else { 1 };
        self.presses = Presses { count, time: now, pos };
        let old = self.cursor.filter(|c| m.shift && c.text == index);
        let unit = match count {
            _ if old.is_some() => Unit::Char,
            1 => Unit::Char,
            2 => Unit::Word,
            _ => Unit::Para,
        };
        let part = old.map_or_else(|| unit_at(text, to, unit), |c| c.anchor..c.anchor);
        let head = if old.is_some() { to } else { part.end };
        let before = before && unit == Unit::Char;
        self.move_to(cx, Cursor { text: index, anchor: part.start, head, before });
        self.reveal = None;
        self.drag = Some(Drag { from: part, unit, pos });
    }

    /// The place in the text nearest to a point of the page.
    fn hit(&self, p: eframe::egui::Vec2) -> Option<(At, usize, bool)> {
        let shown = &self.flow.shown;
        let i = shown.partition_point(|s| s.y + s.laid.height <= p.y);
        let Some(s) = shown.get(i) else {
            let s = shown.last()?;
            let below = self.flow.after(s.at).is_none();
            let (byte, before) =
                if below { (s.laid.para.text.len(), false) } else { s.laid.hit(s.laid.lines.len() - 1, p.x) };
            return Some((s.at, byte, before));
        };
        let (byte, before) = s.laid.hit(s.laid.line_at(p.y - s.y), p.x);
        Some((s.at, byte, before))
    }

    /// Moves the cursor by hand, which ends a run of typing.
    fn move_to(&mut self, cx: &mut Cx, c: Cursor) {
        cx.history.end_run();
        self.put(c, Reveal::Near);
    }

    // --- keyboard ----------------------------------------------------------------------

    /// Returns whether the event was meant for the editor.
    fn event(&mut self, ui: &Ui, cx: &mut Cx, e: &Event, next: Option<&Event>, height: f32) -> bool {
        match e {
            Event::Ime(e) => self.ime(cx, e),
            // While an input method is composing, the keys belong to it.
            Event::Key { .. } | Event::Text(_) if self.preedit.is_some() => {}
            Event::Text(s) => self.type_text(cx, &edit::clean(s).replace('\n', "")),
            Event::Copy => self.copy(ui, cx, false),
            Event::Cut => self.copy(ui, cx, true),
            Event::Paste(s) => self.paste(cx, s),
            Event::Key { key, pressed: true, modifiers, .. } => {
                // AltGr and Option type characters although they look like shortcuts.
                let typed = matches!(next, Some(Event::Text(s)) if !s.is_empty());
                return !(typed && modifiers.any()) && self.key(ui, cx, *key, *modifiers, height);
            }
            _ => return false,
        }
        true
    }

    fn key(&mut self, ui: &Ui, cx: &mut Cx, key: Key, m: Modifiers, height: f32) -> bool {
        let mac = ui.ctx().os().is_mac();
        // The modifiers that move by words and, on a Mac, to the ends of a line.
        let (word, line) = if mac { (m.alt, m.command) } else { (m.command, false) };
        let Some((index, c)) = self.here() else { return false };
        let Some(text) = cx.book.text(c.text) else { return false };
        let (head, range) = (text.clamp(c.head), c.range());
        let len = text.para(head.para).text.len();
        let ends = |end: bool| if end { text.end() } else { text.start() };

        let to = match key {
            Key::ArrowLeft | Key::ArrowRight if line => {
                return self.go_to_line_end(ui, cx, key == Key::ArrowRight, m);
            }
            Key::Home | Key::End if !m.command => return self.go_to_line_end(ui, cx, key == Key::End, m),
            Key::Home | Key::End => ends(key == Key::End),
            Key::ArrowLeft | Key::ArrowRight if !word && !m.shift && !range.is_empty() => {
                if key == Key::ArrowLeft { range.start } else { range.end }
            }
            Key::ArrowLeft | Key::ArrowRight => {
                let left = key == Key::ArrowLeft;
                let to = match (left, word) {
                    (true, true) => text.prev_word(head),
                    (true, false) => text.prev(head),
                    (false, true) => edit::word_right(text, head, mac),
                    (false, false) => text.next(head),
                };
                if to == head && !m.shift {
                    let other = if left { index.checked_sub(1) } else { Some(index + 1) };
                    if let Some(p) = other.and_then(|i| self.flow.pieces.get(i)) {
                        let pos = if left { cx.text(p.at).end() } else { Pos::default() };
                        let c = Cursor::at(p.at, pos);
                        self.move_to(cx, c);
                        return true;
                    }
                }
                to
            }
            Key::ArrowUp | Key::ArrowDown if line => ends(key == Key::ArrowDown),
            Key::ArrowUp if word => match head {
                Pos { para, byte: 0 } => Pos::new(para.saturating_sub(1), 0),
                Pos { para, .. } => Pos::new(para, 0),
            },
            Key::ArrowDown if word => match text.paras().get(head.para + 1) {
                Some(_) if !mac => Pos::new(head.para + 1, 0),
                Some(p) if head.byte == len => Pos::new(head.para + 1, p.text.len()),
                _ => Pos::new(head.para, len),
            },
            Key::ArrowUp => return self.vertical(ui, cx, false, 1, m.shift),
            Key::ArrowDown => return self.vertical(ui, cx, true, 1, m.shift),
            Key::PageUp | Key::PageDown => {
                let line = self.flow.look.map_or(24.0, |l| l.line(ParaKind::Body));
                let lines = ((height / line) as usize).saturating_sub(2).max(1);
                if height.is_finite() && !self.flow.look.is_some_and(|l| l.notes) {
                    let by = lines as f32 * line;
                    self.flow.scroll(if key == Key::PageUp { -by } else { by });
                    self.flow.place(ui.ctx(), cx, height);
                }
                return self.vertical(ui, cx, key == Key::PageDown, lines, m.shift);
            }
            Key::A if mac && m.ctrl && !m.command => Pos::new(head.para, 0),
            Key::E if mac && m.ctrl && !m.command => Pos::new(head.para, len),
            Key::A if m.command && !m.alt && !m.shift => {
                let (anchor, head) = (text.start(), text.end());
                self.move_to(cx, Cursor { text: c.text, anchor, head, before: false });
                self.reveal = None;
                return true;
            }
            Key::Backspace | Key::Delete => {
                let line = line || (!mac && m.command && m.shift);
                self.delete(ui, cx, key == Key::Delete, word, line);
                return true;
            }
            Key::Enter if !m.command && !m.alt => {
                let breaks = text.para(range.start.para).text.trim() == "***";
                self.edit(cx, if breaks { "scene break" } else { "typing" }, !breaks, edit::enter);
                return true;
            }
            Key::Tab => return true,
            _ => return self.shortcut(cx, key, m, mac),
        };
        self.go(cx, to, m.shift);
        true
    }

    fn shortcut(&mut self, cx: &mut Cx, key: Key, m: Modifiers, mac: bool) -> bool {
        let action = match (key, m.command, m.alt, m.shift) {
            (Key::B, true, false, false) => Action::Toggle(Style::BOLD),
            (Key::I, true, false, false) => Action::Toggle(Style::ITALIC),
            (Key::U, true, false, false) => Action::Toggle(Style::UNDERLINE),
            (Key::Num0, true, true, false) => Action::Kind(ParaKind::Body),
            (Key::Num1, true, true, false) => Action::Kind(ParaKind::Heading(1)),
            (Key::Num2, true, true, false) => Action::Kind(ParaKind::Heading(2)),
            (Key::Num3, true, true, false) => Action::Kind(ParaKind::Heading(3)),
            (Key::Z, true, false, false) => return self.command(cx, Command::Undo),
            (Key::Z, true, false, true) => return self.command(cx, Command::Redo),
            (Key::Y, true, false, false) if !mac => return self.command(cx, Command::Redo),
            _ => return false,
        };
        self.apply(cx, action);
        true
    }
    fn command(&self, cx: &mut Cx, command: Command) -> bool {
        cx.commands.push(command);
        true
    }

    fn go(&mut self, cx: &mut Cx, to: Pos, extend: bool) {
        if let Some(c) = self.cursor {
            let anchor = if extend { c.anchor } else { to };
            self.move_to(cx, Cursor { text: c.text, anchor, head: to, before: false });
        }
    }

    /// The start or end of the line on the screen.
    fn line_end(&mut self, ui: &Ui, cx: &mut Cx, end: bool) -> Option<(Pos, bool)> {
        let (text, c) = self.here()?;
        let laid = self.flow.laid(ui.ctx(), cx, At { text, para: c.head.para })?;
        let line = laid.caret(c.head.byte, c.before).0;
        let (byte, before) = if end { laid.line_end(line) } else { (laid.lines[line].start(), false) };
        Some((Pos::new(c.head.para, byte), before))
    }
    fn go_to_line_end(&mut self, ui: &Ui, cx: &mut Cx, end: bool, m: Modifiers) -> bool {
        if let Some((to, before)) = self.line_end(ui, cx, end) {
            self.go(cx, to, m.shift);
            if let Some(c) = &mut self.cursor {
                c.before = before;
            }
        }
        true
    }

    /// Moves by lines, keeping the horizontal position.
    fn vertical(&mut self, ui: &Ui, cx: &mut Cx, down: bool, lines: usize, extend: bool) -> bool {
        let Some((text, mut c)) = self.here() else { return false };
        if !extend && c.anchor != c.head {
            c = Cursor::at(c.text, if down { c.range().end } else { c.range().start });
        }
        let mut at = At { text, para: c.head.para };
        let Some(mut laid) = self.flow.laid(ui.ctx(), cx, at) else { return false };
        let (mut line, x) = laid.caret(c.head.byte, c.before);
        let goal = self.goal.unwrap_or(x);
        let mut end = None;
        for _ in 0..lines {
            if down && line + 1 < laid.lines.len() {
                line += 1;
            } else if !down && line > 0 {
                line -= 1;
            } else {
                let next = if down { self.flow.after(at) } else { self.flow.before(at) };
                let next = next.filter(|n| !extend || n.text == text);
                let Some((n, l)) = next.and_then(|n| Some((n, self.flow.laid(ui.ctx(), cx, n)?))) else {
                    end = Some(if down { laid.para.text.len() } else { 0 });
                    break;
                };
                (at, laid) = (n, l);
                line = if down { 0 } else { laid.lines.len() - 1 };
            }
        }
        let (byte, before) = end.map_or_else(|| laid.hit(line, goal), |byte| (byte, false));
        let head = Pos::new(at.para, byte);
        let anchor = if extend { c.anchor } else { head };
        self.move_to(cx, Cursor { text: self.flow.pieces[at.text].at, anchor, head, before });
        self.goal = Some(goal);
        true
    }

    fn delete(&mut self, ui: &Ui, cx: &mut Cx, forward: bool, word: bool, line: bool) {
        let Some(c) = self.cursor else { return };
        let mac = ui.ctx().os().is_mac();
        let end = if line { self.line_end(ui, cx, forward).map(|e| e.0) } else { None };
        self.edit(cx, "deleting", true, |t, range| {
            if !range.is_empty() {
                return edit::delete(t, range);
            }
            let head = t.clamp(c.head);
            let to = match (end, word) {
                (Some(end), _) => end,
                (None, true) if forward => edit::word_right(t, head, mac),
                (None, true) => t.prev_word(head),
                _ => head,
            };
            // At the ends of a paragraph all of them join it with the next one.
            if to != head && to.para == head.para {
                edit::delete(t, to.min(head)..to.max(head))
            } else if forward {
                edit::delete_forward(t, head)
            } else {
                edit::backspace(t, head)
            }
        });
        self.typing = false;
    }

    // --- typing and the clipboard ------------------------------------------------------

    /// Types text at the cursor, with typographic quotes, dashes and ellipses.
    fn type_text(&mut self, cx: &mut Cx, s: &str) {
        let mut rest = s;
        while !rest.is_empty() {
            let special = rest.find(['"', '\'', '-', '.']).map_or(rest.len(), |i| i + 1);
            let (now, later) = rest.split_at(special);
            rest = later;
            let Some(c) = self.cursor else { return };
            let Some(text) = cx.book.text(c.text) else { return };
            let format = self.typing_format(text, c);
            self.edit(cx, "typing", true, |t, range| edit::insert(t, range, now, format));
            self.typing = true;

            let Some(c) = self.cursor else { return };
            let Some(text) = cx.book.text(c.text) else { return };
            // What was typed comes first, so that one undo brings it back.
            if let Some((range, new)) = edit::smart(&text.para(c.head.para).text, c.head.byte) {
                let at = |byte| Pos::new(c.head.para, byte);
                let label = "smart punctuation";
                self.edit(cx, label, false, |t, _| {
                    edit::insert(t, at(range.start)..at(range.end), new, format)
                });
            }
        }
    }

    pub(super) fn copy(&mut self, ui: &Ui, cx: &mut Cx, cut: bool) {
        let Some(c) = self.cursor.filter(|c| c.anchor != c.head) else { return };
        let Some(mut part) = cx.book.text(c.text).map(|t| t.slice(c.range())) else { return };
        if !cut {
            // A comment belongs to one place.
            part.format(part.start()..part.end(), |f| f.comment = None);
        }
        ui.ctx().copy_text(part.plain());
        self.copied = Some((part.plain(), part));
        if cut {
            self.edit(cx, "cut", false, edit::delete);
        }
    }

    pub(super) fn paste(&mut self, cx: &mut Cx, s: &str) {
        let s = edit::clean(s);
        let Some(c) = self.cursor else { return };
        let Some(text) = cx.book.text(c.text) else { return };
        if let Some((_, rich)) = self.copied.clone().filter(|(plain, _)| *plain == s) {
            self.edit(cx, "paste", false, |t, range| edit::paste(t, range, &rich));
            return;
        }
        let format = self.typing_format(text, c);
        // Spreadsheets put a line break behind the last cell.
        let s = s.strip_suffix('\n').unwrap_or(&s);
        if !s.is_empty() {
            self.edit(cx, "paste", false, |t, range| edit::insert(t, range, s, format));
        }
    }

    // --- input methods -----------------------------------------------------------------

    fn ime(&mut self, cx: &mut Cx, e: &ImeEvent) {
        match e {
            ImeEvent::Preedit { text, active_range_chars } => {
                if text.is_empty() {
                    self.preedit = None;
                    return;
                }
                if self.cursor.is_some_and(|c| c.anchor != c.head) {
                    self.edit(cx, "typing", true, edit::delete);
                }
                let chars = active_range_chars.as_ref().map_or(usize::MAX, |r| r.end);
                let at = text.char_indices().nth(chars).map_or(text.len(), |(i, _)| i);
                self.preedit = Some((text.clone(), at));
                (self.reveal, self.blink) = (Some(Reveal::Near), None);
            }
            ImeEvent::Commit(s) => {
                self.preedit = None;
                self.type_text(cx, &edit::clean(s).replace('\n', ""));
            }
            ImeEvent::DeleteSurrounding { before_chars, after_chars } => {
                let (before, after) = (*before_chars, *after_chars);
                self.edit(cx, "typing", true, |t, range| {
                    let at = t.clamp(range.start);
                    let (left, right) = t.para(at.para).text.split_at(at.byte);
                    let from = left.char_indices().rev().take(before).last().map_or(at.byte, |(i, _)| i);
                    let to = right.char_indices().nth(after).map_or(right.len(), |(i, _)| i) + at.byte;
                    edit::delete(t, Pos::new(at.para, from)..Pos::new(at.para, to))
                });
            }
            _ => {}
        }
    }
    /// Keeps what the input method shows so far, before the cursor goes elsewhere.
    fn finish_preedit(&mut self, cx: &mut Cx) {
        if let Some((text, _)) = self.preedit.take() {
            self.type_text(cx, &text);
            self.show_preedit(cx);
            self.interrupt_ime = true;
        }
    }
    /// Shows the text of the input method inside the paragraph.
    fn show_preedit(&mut self, cx: &Cx) {
        let shown = self.preedit.as_ref().and_then(|(s, _)| {
            let (text, c) = self.here()?;
            let old = cx.book.text(c.text)?.paras().get(c.head.para)?;
            let mut para = loom_core::Para { kind: old.kind, align: old.align, ..Default::default() };
            let mut format: Format = old.typing_format(c.head.byte);
            format.style = format.style.with(Style::UNDERLINE, true);
            para.push_from(old, 0..c.head.byte);
            para.push(s, format);
            para.push_from(old, c.head.byte..old.text.len());
            Some((At { text, para: c.head.para }, Arc::new(para)))
        });
        self.flow.set_preedit(shown);
    }
}
