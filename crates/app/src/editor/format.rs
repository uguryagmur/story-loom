//! Formats from the toolbar, the menu and the keyboard, and which ones the selection has.

use super::{Action, Cursor, Editor, State, edit, is_copy};
use crate::cx::Cx;
use crate::i18n::msg;
use loom_core::{Book, Comment, CommentId, Format, ParaKind, Style};

impl Editor {
    pub fn apply(&mut self, cx: &mut Cx, action: Action) {
        if is_copy(cx.book) {
            return;
        }
        if let Action::InTable(change) = action {
            return self.change_here(cx, change);
        }
        if !self.can(action) {
            return;
        }
        if let Some(child) = &mut self.inner {
            child.editor.apply(cx, action);
            self.open_comment = child.editor.open_comment;
            return;
        }
        self.wants_focus = true;
        let Some(c) = self.cursor else { return };
        let mut parts = self.parts(cx.book);
        let empty = c.is_empty();
        if empty
            && matches!(action, Action::Highlight(_) | Action::Comment)
            && let Some(text) = cx.book.text(c.text)
            && let Some(part) = parts.first_mut()
        {
            part.1 = text.word_at(c.head);
        }
        match action {
            Action::Toggle(style) if empty => {
                let mut f = self.typing_format(cx.book);
                f.style = f.style.with(style, !f.style.has(style));
                self.pending = Some(f);
            }
            Action::Toggle(style) => {
                let on = !parts
                    .iter()
                    .filter(|p| !p.1.is_empty())
                    .all(|(at, range)| cx.book.text(*at).is_some_and(|t| t.all_have(range.clone(), style)));
                let label = match style {
                    Style::BOLD => msg!("bold"),
                    Style::ITALIC => msg!("italic"),
                    Style::UNDERLINE => msg!("underline"),
                    Style::STRIKE => msg!("strikethrough"),
                    Style::SMALL_CAPS => msg!("small caps"),
                    _ => msg!("formatting"),
                };
                self.each(cx, label, &parts, |t, range| {
                    t.format(range, |f| f.style = f.style.with(style, on));
                });
            }
            Action::Kind(ParaKind::Screen(kind)) => self.set_screen_kind(cx, kind),
            Action::Kind(kind) => {
                let label = match kind {
                    ParaKind::Heading(_) => msg!("heading"),
                    ParaKind::Quote => msg!("quote"),
                    ParaKind::Bullet | ParaKind::Numbered => msg!("list"),
                    _ => msg!("body text"),
                };
                if !matches!(kind, ParaKind::SceneBreak | ParaKind::Image(_) | ParaKind::Table) {
                    self.each(cx, label, &parts, |t, r| {
                        edit::set_kind(t, r.start.para..r.end.para + 1, kind);
                    });
                }
            }
            Action::Align(align) => self.each(cx, "alignment", &parts, |t, r| {
                edit::set_align(t, r.start.para..r.end.para + 1, align);
            }),
            Action::Highlight(color) => self.each(cx, "highlight", &parts, |t, range| {
                t.format(range, |f| f.highlight = color);
            }),
            Action::Comment => {
                // A comment belongs to one place: the first of several scenes.
                let Some((at, range)) = parts.into_iter().find(|p| !p.1.is_empty()) else { return };
                cx.history.end_run();
                let created = crate::clock::now();
                let id = cx.edit_run("comment", self.place(), |b| {
                    let id: CommentId = b.new_id();
                    b.comments.insert(id, Comment { created, ..Comment::default() });
                    if let Some(t) = b.text_mut(at) {
                        t.format(range.clone(), |f| f.comment = Some(id));
                    }
                    id
                });
                cx.history.end_run();
                // The keyboard is needed for writing the comment.
                self.wants_focus = false;
                self.open_comment = Some(id);
                self.cursor = Some(Cursor { from: at, anchor: range.start, ..Cursor::at(at, range.end) });
                self.commented = self.cursor;
            }
            Action::SceneBreak => {
                self.edit(cx, "scene break", false, |t, r| edit::insert_block(t, r, ParaKind::SceneBreak));
            }
            Action::Image(id) => {
                self.edit(cx, "image", false, |t, r| edit::insert_block(t, r, ParaKind::Image(id)));
            }
            Action::Footnote => self.add_note(cx),
            Action::Table(rows, columns) => self.add_table(cx, rows, columns),
            Action::InTable(_) => {}
            Action::ClearFormat if empty => self.pending = Some(Format::default()),
            Action::ClearFormat => self.each(cx, "clear formatting", &parts, |t, range| {
                t.format(range, |f| (f.style, f.highlight) = (Style::default(), None));
            }),
        }
    }

    /// The format of the next typed character.
    pub(super) fn typing_format(&self, book: &Book) -> Format {
        self.pending.unwrap_or_else(|| {
            let first = self.parts(book).into_iter().next();
            let Some((text, range)) = first.and_then(|(at, r)| Some((book.text(at)?, r))) else {
                return Format::default();
            };
            // Text typed over a selection looks like its first character.
            let at = if range.is_empty() { range.start } else { text.next(range.start) };
            text.para(at.para).typing_format(at.byte)
        })
    }

    pub fn state(&self, cx: &Cx) -> State {
        if let Some(child) = self.child() {
            return child.state(cx);
        }
        let parts = self.parts(cx.book);
        let Some((first, range)) = parts.first() else { return State::default() };
        let Some(text) = cx.book.text(*first) else { return State::default() };
        let para = text.para(range.start.para);
        let has_selection = self.cursor.is_some_and(|c| !c.is_empty());
        let mut state = State { kind: para.kind, align: para.align, has_selection, ..State::default() };
        let mut common: Option<Format> = None;
        if !has_selection {
            common = Some(self.typing_format(cx.book));
        }
        for (at, r) in parts.iter().filter(|p| !p.1.is_empty()) {
            let Some(text) = cx.book.text(*at) else { continue };
            for (i, p) in text.paras().iter().enumerate().take(r.end.para + 1).skip(r.start.para) {
                let from = if i == r.start.para { r.start.byte } else { 0 };
                let to = if i == r.end.para { r.end.byte } else { p.text.len() };
                for (seg, f) in p.segments() {
                    if seg.start.max(from) < seg.end.min(to) {
                        let c = common.get_or_insert(f);
                        c.style.0 &= f.style.0;
                        c.highlight = c.highlight.filter(|h| f.highlight == Some(*h));
                    }
                }
            }
        }
        if let Some(f) = common {
            (state.style, state.highlight) = (f.style, f.highlight);
        }
        state
    }
}
