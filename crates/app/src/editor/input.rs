//! Mouse, keyboard, clipboard and input methods.

use super::{
    Action, Cursor, Editor, Reveal,
    carry::{Carry, copies},
    edit,
    flow::At,
    selection::join,
    smart::{is_trigger, smart},
};
use crate::{
    bidi::has_rtl,
    cx::{Command, Cx},
};
use eframe::egui::{Event, EventFilter, Key, Modifiers, PointerButton, Pos2, Response, Ui};
use loom_core::{Book, ParaKind, Pos, Style, Text, TextRef};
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

/// The keys that every text field of a Mac has from the terminal, as those they stand for.
/// Ctrl+A and Ctrl+E go to the ends of the paragraph.
fn of_the_mac(key: Key, m: Modifiers) -> (Key, Modifiers) {
    if !m.ctrl || m.command {
        return (key, m);
    }
    let plain = Modifiers { ctrl: false, ..m };
    match key {
        Key::B => (Key::ArrowLeft, plain),
        Key::F => (Key::ArrowRight, plain),
        Key::P => (Key::ArrowUp, plain),
        Key::N => (Key::ArrowDown, plain),
        Key::H => (Key::Backspace, plain),
        Key::D => (Key::Delete, plain),
        _ => (key, m),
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
        self.keep_focus(ui, r);
        if !r.has_focus() {
            self.finish_preedit(cx);
            return;
        }
        self.note_place(ui.ctx(), r.id);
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

    /// After a dialog she goes on writing where she was.
    fn keep_focus(&mut self, ui: &Ui, r: &Response) {
        let dialog = ui.memory(|m| m.top_modal_layer().is_some());
        let had = std::mem::replace(&mut self.had_focus, r.has_focus());
        if dialog {
            self.interrupted |= had && !r.has_focus();
        } else if std::mem::take(&mut self.interrupted) && ui.memory(|m| m.focused().is_none()) {
            r.request_focus();
        }
    }

    fn pointer(&mut self, ui: &Ui, cx: &mut Cx, r: &Response, origin: Pos2, height: f32) {
        let (events, now) = ui.input(|i| (i.events.clone(), i.time));
        for e in &events {
            let Event::PointerButton { pos, button, pressed, modifiers } = e else { continue };
            match button {
                PointerButton::Primary if *pressed && r.hovered() => {
                    self.press(ui, cx, r, origin, *pos, *modifiers, now);
                }
                PointerButton::Primary if !pressed => {
                    self.drag = None;
                    self.put_down(cx, origin, copies(ui, *modifiers));
                }
                PointerButton::Secondary if *pressed && r.hovered() => {
                    self.finish_preedit(cx);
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
        let Some((at, byte, before)) = self.hit(pos - origin) else { return };
        let index = self.flow.pieces[at.text].at;
        let Some(text) = cx.book.text(index) else { return };
        let to = text.clamp(Pos::new(at.para, byte));
        let delay = ui.ctx().options(|o| o.input_options.max_double_click_delay);
        let again = now - self.presses.time < delay && self.presses.pos.distance(pos) < 6.0;
        let count = if again { self.presses.count % 3 + 1 } else { 1 };
        self.presses = Presses { count, time: now, pos };
        if count == 1 && !m.shift && self.is_selected(index, to) {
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
            Event::Text(s) => self.dictate(cx, s),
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
        if key == Key::Escape && self.carry.take().is_some() {
            return true;
        }
        let (key, m) = if mac { of_the_mac(key, m) } else { (key, m) };
        // The modifiers that move by words and, on a Mac, to the ends of a line.
        let (word, line) = if mac { (m.alt, m.command) } else { (m.command, false) };
        let moves = matches!(
            key,
            Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown | Key::Home | Key::End
        );
        let selected = self.cursor.is_some_and(|c| !c.is_empty());
        let laid =
            self.here().and_then(|(text, c)| self.flow.laid(ui.ctx(), cx, At { text, para: c.head.para }));
        // The arrows go to a side of the screen, which in Arabic is the other way in the text.
        let onward = if laid.as_ref().is_some_and(|l| l.rtl) { Key::ArrowLeft } else { Key::ArrowRight };
        if moves && selected && !m.shift {
            // Without Shift the selection ends on the side where the cursor goes.
            let end = key == onward || matches!(key, Key::ArrowDown | Key::End);
            let Some((text, pos)) = self.edges().map(|e| e[usize::from(end)]) else { return false };
            self.move_to(cx, Cursor::at(text, pos));
            if matches!(key, Key::ArrowLeft | Key::ArrowRight) && !word && !line {
                return true;
            }
        }
        let Some((index, c)) = self.here() else { return false };
        let Some(text) = cx.book.text(c.text) else { return false };
        let (head, range) = (text.clamp(c.head), c.range());
        let len = text.para(head.para).text.len();
        let ends = |end: bool| if end { text.end() } else { text.start() };
        // The scene first, and from its end that of everything on the page.
        let far = |end: bool| {
            let last = if end { self.flow.pieces.last() } else { self.flow.pieces.first() };
            last.filter(|_| head == ends(end)).map(|p| {
                (p.at, cx.book.text(p.at).map_or(Pos::default(), |t| if end { t.end() } else { t.start() }))
            })
        };

        let to = match key {
            Key::ArrowLeft | Key::ArrowRight if line => {
                return self.go_to_line_end(ui, cx, key == onward, m);
            }
            Key::Home | Key::End if !m.command => return self.go_to_line_end(ui, cx, key == Key::End, m),
            Key::Home | Key::End | Key::ArrowUp | Key::ArrowDown
                if line || matches!(key, Key::Home | Key::End) =>
            {
                let end = matches!(key, Key::End | Key::ArrowDown);
                if let Some((text, pos)) = far(end) {
                    self.go(cx, Cursor::at(text, pos), m.shift);
                    return true;
                }
                ends(end)
            }
            Key::ArrowLeft | Key::ArrowRight => {
                let forward = key == onward;
                let mut from = head;
                if let Some(laid) = laid.filter(|l| l.is_mixed() && !word) {
                    if let Some((byte, before)) = laid.step((head.byte, c.before), key == Key::ArrowLeft) {
                        let to = Cursor::at(c.text, Pos::new(head.para, byte));
                        self.go(cx, Cursor { before, ..to }, m.shift);
                        return true;
                    }
                    from.byte = if forward { len } else { 0 };
                }
                let to = match (forward, word) {
                    (false, true) => text.prev_word(from),
                    (false, false) => text.prev(from),
                    (true, true) => edit::word_right(text, from, mac),
                    (true, false) => text.next(from),
                };
                if to == from {
                    let other = if forward { Some(index + 1) } else { index.checked_sub(1) };
                    if let Some(p) = other.and_then(|i| self.flow.pieces.get(i)) {
                        let pos = if forward { Pos::default() } else { cx.text(p.at).end() };
                        self.go(cx, Cursor::at(p.at, pos), m.shift);
                        return true;
                    }
                }
                to
            }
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
                let mut all = Cursor { anchor: text.start(), ..Cursor::at(c.text, text.end()) };
                let whole =
                    c.from != c.text || (all.range() == range && !range.is_empty()) || text.is_empty();
                // Once more: everything on the page.
                if whole && let [first, .., last] = &self.flow.pieces[..] {
                    let end = cx.book.text(last.at).map_or(Pos::default(), |t| t.end());
                    all = Cursor { from: first.at, anchor: Pos::default(), ..Cursor::at(last.at, end) };
                }
                self.move_to(cx, all);
                self.reveal = None;
                return true;
            }
            Key::Backspace | Key::Delete => {
                let line = line || (!mac && m.command && m.shift);
                self.delete(ui, cx, key == Key::Delete, word, line);
                return true;
            }
            Key::Enter if !m.command && !m.alt => {
                let breaks = range.is_empty() && text.para(head.para).text.trim() == "***";
                self.edit(cx, if breaks { "scene break" } else { "typing" }, !breaks, edit::enter);
                return true;
            }
            Key::Tab => return true,
            _ => return self.shortcut(cx, key, m, mac),
        };
        self.go(cx, Cursor::at(c.text, to), m.shift);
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

    fn go(&mut self, cx: &mut Cx, to: Cursor, extend: bool) {
        let old = self.cursor.filter(|_| extend);
        self.move_to(cx, old.map_or(to, |c| Cursor { from: c.from, anchor: c.anchor, ..to }));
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
        if let Some((_, c)) = self.here()
            && let Some((to, before)) = self.line_end(ui, cx, end)
        {
            self.go(cx, Cursor { before, ..Cursor::at(c.text, to) }, m.shift);
        }
        true
    }

    /// Moves by lines, keeping the horizontal position.
    fn vertical(&mut self, ui: &Ui, cx: &mut Cx, down: bool, lines: usize, extend: bool) -> bool {
        let Some((text, c)) = self.here() else { return false };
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
                let Some((n, l)) = next.and_then(|n| Some((n, self.flow.laid(ui.ctx(), cx, n)?))) else {
                    end = Some(if down { laid.para.text.len() } else { 0 });
                    break;
                };
                (at, laid) = (n, l);
                line = if down { 0 } else { laid.lines.len() - 1 };
            }
        }
        let (byte, before) = end.map_or_else(|| laid.hit(line, goal), |byte| (byte, false));
        let to = Cursor::at(self.flow.pieces[at.text].at, Pos::new(at.para, byte));
        self.go(cx, Cursor { before, ..to }, extend);
        self.goal = Some(goal);
        true
    }

    fn delete(&mut self, ui: &Ui, cx: &mut Cx, forward: bool, word: bool, line: bool) {
        let Some(c) = self.cursor else { return };
        let mac = ui.ctx().os().is_mac();
        if !c.is_empty() {
            self.edit(cx, "deleting", true, edit::delete);
            self.typing = false;
            return;
        }
        let end = if line { self.line_end(ui, cx, forward).map(|e| e.0) } else { None };
        self.edit(cx, "deleting", true, |t, _| {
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

    /// Text from the keyboard or from speaking, which may have several paragraphs.
    pub(super) fn dictate(&mut self, cx: &mut Cx, s: &str) {
        let s = edit::clean(s);
        // The Enter key comes as a key; some systems send its character as well.
        if s.trim_matches('\n').is_empty() {
            return;
        }
        for (i, line) in s.split('\n').enumerate() {
            if i > 0 {
                self.edit(cx, "typing", true, edit::enter);
            }
            self.type_text(cx, line);
        }
    }

    /// Types text at the cursor, with typographic quotes, dashes and ellipses.
    pub(super) fn type_text(&mut self, cx: &mut Cx, s: &str) {
        let language = cx.book.language;
        let mut rest = s;
        let mut quoted = true;
        while !rest.is_empty() {
            // What follows a quotation mark may show that it is an apostrophe.
            let mut chars = rest.char_indices();
            let last = chars.find(|(i, c)| is_trigger(*c) || (*i == 0 && quoted));
            quoted = last.is_some_and(|(_, c)| c == '\'');
            let (now, later) = rest.split_at(last.map_or(rest.len(), |(i, c)| i + c.len_utf8()));
            rest = later;
            let format = self.typing_format(cx.book);
            self.edit(cx, "typing", true, |t, range| edit::insert(t, range, now, format));
            self.typing = true;

            let Some(c) = self.cursor else { return };
            let Some(text) = cx.book.text(c.text) else { return };
            // What was typed comes first, so that one undo brings it back.
            if let Some((range, new)) = smart(&text.para(c.head.para).text, c.head.byte, language) {
                let at = |byte| Pos::new(c.head.para, byte);
                let label = "smart punctuation";
                self.edit(cx, label, false, |t, _| {
                    edit::insert(t, at(range.start)..at(range.end), &new, format)
                });
            }
        }
        self.stay_behind(cx.book);
    }

    /// Between words of two directions the cursor stays beside the letter that was just typed.
    fn stay_behind(&mut self, book: &Book) {
        let Some(c) = &mut self.cursor else { return };
        let Some(text) = book.text(c.text).map(|t| &t.para(c.head.para).text) else { return };
        let typed = text[..c.head.byte].chars().next_back();
        c.before = has_rtl(text) && typed.is_some_and(|t| !t.is_whitespace());
    }

    pub(super) fn copy(&mut self, ui: &Ui, cx: &mut Cx, cut: bool) {
        if self.cursor.is_none_or(|c| c.is_empty()) {
            return;
        }
        let mut part = join(cx.book, &self.parts(cx.book));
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
        if let Some((_, rich)) = self.copied.clone().filter(|(plain, _)| *plain == s) {
            self.edit(cx, "paste", false, |t, range| edit::paste(t, range, &rich));
            return;
        }
        let format = self.typing_format(cx.book);
        // Spreadsheets put a line break behind the last cell.
        let s = s.strip_suffix('\n').unwrap_or(&s);
        if !s.is_empty() {
            self.edit(cx, "paste", false, |t, range| edit::insert(t, range, s, format));
        }
    }
}
