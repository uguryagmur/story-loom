//! The rich text editor. One widget for manuscript scenes, notes and front matter pages.
//!
//! `edit` changes texts, `layout` sets one paragraph in lines, `flow` puts the paragraphs of
//! all shown texts below each other, `input` and `menu` react to the author, `paint` draws.

mod edit;
mod flow;
mod input;
mod layout;
mod menu;
mod paint;

use crate::{cx::Cx, i18n::tr};
use eframe::egui::{
    Context, Pos2, Rect, ScrollArea, Sense, Ui,
    containers::scroll_area::{DragScroll, ScrollSource},
    pos2, vec2,
};
use flow::{At, Flow};
use layout::Look;
use loom_core::{
    Align, AssetId, Book, Comment, CommentId, Format, Highlight, ParaKind, Place, Pos, Style, Text, TextRef,
    lang,
};
use std::{collections::HashSet, ops::Range};

/// How the text is laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Layout {
    /// A sheet of paper in the middle, scrolling, in the author's font. Several texts follow
    /// each other as one, each scene under a small heading with its title.
    #[default]
    Page,
    /// Fills the width in the interface font and grows with its content, for notes.
    Notes,
}

/// A change from a toolbar, menu or shortcut, applied to the selection or at the cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Toggle(Style),
    /// Quotes and lists that already have the kind become body text again.
    Kind(ParaKind),
    /// Paragraphs that already are aligned like that follow the book's style again.
    Align(Align),
    Highlight(Option<Highlight>),
    /// Adds an empty comment to the selected words; its id is in `Editor::open_comment`.
    Comment,
    SceneBreak,
    Image(AssetId),
    ClearFormat,
}

/// The format at the cursor or of the whole selection, for toolbars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub style: Style,
    pub kind: ParaKind,
    pub align: Align,
    pub highlight: Option<Highlight>,
    pub has_selection: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct Cursor {
    text: TextRef,
    /// The fixed end of the selection.
    anchor: Pos,
    head: Pos,
    /// Shown at the end of a wrapped line instead of the start of the next.
    before: bool,
}

impl Cursor {
    fn at(text: TextRef, pos: Pos) -> Self {
        Self { text, anchor: pos, head: pos, before: false }
    }
    fn range(&self) -> Range<Pos> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }
}

/// How to bring the cursor into view.
#[derive(Clone, Copy, PartialEq)]
enum Reveal {
    Near,
    /// With some text around it, if it was out of view.
    Around,
}

#[derive(Default)]
pub struct Editor {
    /// Matches of the find panel, painted behind the text.
    pub found: Vec<(TextRef, Range<Pos>)>,
    /// The comment the cursor stands in, or that was just added.
    pub open_comment: Option<CommentId>,

    flow: Flow,
    cursor: Option<Cursor>,
    /// Frames for which the text of the cursor was not among the shown ones.
    away: u8,
    reveal: Option<Reveal>,
    wants_focus: bool,
    /// Horizontal position to keep while moving up and down.
    goal: Option<f32>,
    /// Format for the next typed character, chosen without a selection.
    pending: Option<Format>,
    /// Text of an input method that is not final yet, with the cursor in it.
    preedit: Option<(String, usize)>,
    interrupt_ime: bool,
    /// The last change was typing: the word at the cursor is not finished.
    typing: bool,
    presses: input::Presses,
    drag: Option<input::Drag>,
    /// What was copied last, as the plain text on the clipboard and with its formats.
    copied: Option<(String, Text)>,
    menu: Option<menu::Word>,
    /// Lower-case words the speller accepts, and the revision of the book they are from.
    known: HashSet<String>,
    known_at: Option<u64>,
    /// Scroll position of the last frame, and the one egui should use in the next.
    offset: Option<f32>,
    correct: Option<f32>,
    /// Rest of a smooth movement.
    glide: f32,
    /// Start of the current blink of the cursor.
    blink: Option<f64>,
    commented: Option<Cursor>,
}

/// Around the sheet of paper.
const GAP: f32 = 26.0;

impl Editor {
    pub fn show(&mut self, ui: &mut Ui, cx: &mut Cx, texts: &[TextRef], layout: Layout) {
        let id = ui.scope_id().with(("editor", texts.first()));
        let ctx = ui.ctx().clone();
        let ppp = ctx.pixels_per_point();
        let look =
            |cx: &Cx, width| Look::new(layout, &cx.prefs.editor, cx.theme, cx.book.language, width, ppp);
        self.learn_words(cx);
        if layout == Layout::Notes {
            let look = look(cx, ui.available_width());
            self.flow.pad = (0.0, 0.0);
            self.sync(&ctx, cx, texts, look);
            self.flow.place(&ctx, cx, f32::INFINITY);
            let height = self.flow.total();
            let size = vec2(ui.available_width(), height.max(look.line(ParaKind::Body) * 3.0));
            let rect = ui.allocate_exact_size(size, Sense::hover()).0;
            let r = ui.interact(rect, id, Sense::click_and_drag());
            let origin = pos2(look.px(rect.left()), look.px(rect.top()));
            self.input(ui, cx, &r, origin, ui.clip_rect().height());
            self.flow.place(&ctx, cx, f32::INFINITY);
            self.show_cursor(ui, cx, origin, 0.0);
            self.paint(ui, cx, &r, origin);
            if self.flow.total() != height {
                ctx.request_repaint();
            }
            return;
        }

        let room = ui.available_size();
        let margin = (room.x * 0.09).clamp(16.0, 92.0);
        let width = cx.prefs.editor.width.clamp(200.0, 2000.0).min(room.x - 2.0 * (margin + GAP));
        let look = look(cx, width);
        self.flow.pad = if cx.prefs.editor.typewriter {
            (room.y * 0.45, room.y * 0.55)
        } else {
            (GAP + margin * 0.85, (GAP + margin).max(room.y * 0.35))
        };
        self.sync(&ctx, cx, texts, look);
        let mut area = ScrollArea::vertical()
            .id_salt(id)
            .auto_shrink(false)
            .content_margin(0.0)
            .scroll_source(ScrollSource { drag: DragScroll::Never, ..ScrollSource::ALL });
        if let Some(offset) = self.correct.take() {
            area = area.vertical_scroll_offset(offset);
        }
        let out = area.show_viewport(ui, |ui, view| {
            let height = view.height();
            let all = ui.max_rect();
            let screen = Rect::from_min_size(pos2(all.left(), all.top() + view.top()), view.size());
            // A trackpad can pull the page a little beyond its ends.
            let offset = view.top().clamp(0.0, (self.flow.total() - height).max(0.0));
            let beyond = view.top() - offset;
            let by = offset - self.offset.unwrap_or(offset);
            if by.abs() > height * 3.0 {
                self.flow.seek(offset);
            } else {
                self.flow.scroll(by);
            }
            self.glide(&ctx);
            self.flow.place(&ctx, cx, height);
            let r = ui.interact(screen, id, Sense::click_and_drag());
            let left = look.px(screen.center().x - look.width * 0.5);
            let origin = pos2(left, look.px(screen.top() - beyond));
            self.input(ui, cx, &r, origin, height);
            self.show_cursor(ui, cx, origin, height);
            self.flow.place(&ctx, cx, height);
            self.sheet(ui, cx, origin, screen, margin);
            self.paint(ui, cx, &r, origin);
            ui.set_min_height(self.flow.total());
            offset
        });
        // Paragraphs that were set now may be higher or lower than estimated above.
        let offset = self.flow.offset();
        if (offset - out.inner).abs() > 0.5 {
            self.correct = Some(out.state.unclamped_offset().y + offset - out.inner);
            self.offset = Some(offset);
        } else {
            self.offset = Some(out.inner);
        }
    }

    fn sync(&mut self, ctx: &Context, cx: &Cx, texts: &[TextRef], look: Look) {
        let other = self.flow.sync(ctx, cx.book, texts, look);
        match self.cursor {
            Some(_) if self.here().is_some() => {
                self.away = 0;
                self.clamp(cx.book);
            }
            // The view may be about to show it: `select` comes one frame earlier.
            Some(_) if !other && self.away < 3 => {
                self.away += 1;
                ctx.request_repaint();
            }
            _ => {
                self.away = 0;
                self.cursor = self.flow.pieces.first().map(|p| Cursor::at(p.at, Pos::default()));
                (self.preedit, self.pending, self.drag) = (None, None, None);
            }
        }
    }
    /// The text may have been changed from outside.
    fn clamp(&mut self, book: &Book) {
        if let Some(c) = &mut self.cursor
            && let Some(text) = book.text(c.text)
        {
            (c.anchor, c.head) = (text.clamp(c.anchor), text.clamp(c.head));
        }
    }

    /// The cursor and the index of its text among the shown ones.
    fn here(&self) -> Option<(usize, Cursor)> {
        let c = self.cursor?;
        Some((self.flow.find(c.text)?, c))
    }

    /// Scrolls so that the cursor can be seen, if something asked for it.
    fn show_cursor(&mut self, ui: &Ui, cx: &mut Cx, origin: Pos2, height: f32) {
        let Some((text, c)) = self.here() else { return };
        let Some(how) = self.reveal.take() else { return };
        let (ctx, at) = (ui.ctx(), At { text, para: c.head.para });
        let Some(laid) = self.flow.laid(ctx, cx, at) else { return };
        let (line, x) = laid.caret(c.head.byte, c.before);
        let (line, high) = (laid.lines[line].y, laid.line_height);
        if self.flow.look.is_some_and(|l| l.notes) {
            if let Some(s) = self.flow.shown.iter().find(|s| s.at == at) {
                let rect = Rect::from_min_size(origin + vec2(x, s.y + line), vec2(1.0, high));
                ui.scroll_to_rect(rect.expand(6.0), None);
            }
            return;
        }
        let Some(y) = self.flow.y_of(ctx, cx, at, height * 2.0) else {
            let top = self.flow.slot(at).map_or(0.0, |s| s.top);
            let part = if cx.prefs.editor.typewriter { 0.45 } else { 0.35 };
            self.flow.jump(at, top + line, height * part);
            return;
        };
        let (top, bottom) = (y + line, y + line + high);
        self.glide = 0.0;
        if cx.prefs.editor.typewriter {
            let by = top - (height * 0.45).round();
            if by.abs() < high * 4.0 {
                self.glide = by;
                ctx.request_repaint();
            } else {
                self.flow.scroll(by);
            }
            return;
        }
        let edge = (high * 1.5).min(height * 0.2);
        if how == Reveal::Around && (top < edge || bottom > height - edge) {
            self.flow.scroll(top - height * 0.35);
        } else if top < edge {
            self.flow.scroll(top - edge);
        } else if bottom > height - edge {
            self.flow.scroll(bottom - height + edge);
        }
    }
    fn glide(&mut self, ctx: &Context) {
        if self.glide != 0.0 {
            let part = 1.0 - (-22.0 * ctx.input(|i| i.stable_dt.min(0.1))).exp();
            let by = if self.glide.abs() < 1.0 { self.glide } else { self.glide * part };
            self.flow.scroll(by);
            self.glide -= by;
            ctx.request_repaint();
        }
    }

    /// The book's dictionary and the names of all sheets are spelled correctly.
    fn learn_words(&mut self, cx: &Cx) {
        if self.known_at == Some(*cx.revision) {
            return;
        }
        self.known_at = Some(*cx.revision);
        let names = cx.book.sheets.values().flat_map(|s| s.name.split(|c: char| !c.is_alphanumeric()));
        let words = cx.book.dictionary.iter().map(|w| w.as_str()).chain(names).filter(|w| !w.is_empty());
        let known = words.map(|w| lang::lower(cx.book.language, w)).collect();
        if self.known != known {
            self.known = known;
            self.flow.forget_spelling();
        }
    }

    // --- changing the text -------------------------------------------------------------

    /// Applies a change to a copy of the text and keeps it if it made a difference.
    fn change(
        &mut self,
        cx: &mut Cx,
        label: &'static str,
        run: bool,
        f: impl FnOnce(&mut Text, &mut Cursor),
    ) {
        let Some(mut c) = self.cursor else { return };
        let Some(mut text) = cx.book.text(c.text).cloned() else { return };
        f(&mut text, &mut c);
        if cx.book.text(c.text) != Some(&text) {
            // Changes of one run become one undo step.
            if !run {
                cx.history.end_run();
            }
            cx.edit_run(label, self.place(), |b| {
                if let Some(t) = b.text_mut(c.text) {
                    *t = text;
                }
            });
            if !run {
                cx.history.end_run();
            }
        }
        self.cursor = Some(c);
        if let Some(i) = self.flow.find(c.text) {
            self.flow.refresh(cx.book, i);
        }
        self.clamp(cx.book);
        (self.goal, self.pending, self.blink) = (None, None, None);
        self.reveal = Some(Reveal::Near);
    }
    /// A change after which the cursor stands at the returned position.
    fn edit(
        &mut self,
        cx: &mut Cx,
        label: &'static str,
        run: bool,
        f: impl FnOnce(&mut Text, Range<Pos>) -> Pos,
    ) {
        self.change(cx, label, run, |t, c| *c = Cursor::at(c.text, f(t, c.range())));
    }

    pub fn apply(&mut self, cx: &mut Cx, action: Action) {
        self.wants_focus = true;
        let Some(c) = self.cursor else { return };
        let Some(text) = cx.book.text(c.text) else { return };
        let mut range = text.clamp(c.range().start)..text.clamp(c.range().end);
        let paras = range.start.para..range.end.para + 1;
        if range.is_empty() && matches!(action, Action::Highlight(_) | Action::Comment) {
            range = text.word_at(c.head);
        }
        match action {
            Action::Toggle(style) if range.is_empty() => {
                let mut f = self.typing_format(text, c);
                f.style = f.style.with(style, !f.style.has(style));
                self.pending = Some(f);
            }
            Action::Toggle(style) => {
                let on = !text.all_have(range.clone(), style);
                let label = match style {
                    Style::BOLD => "bold",
                    Style::ITALIC => "italic",
                    Style::UNDERLINE => "underline",
                    Style::STRIKE => "strikethrough",
                    Style::SMALL_CAPS => "small caps",
                    _ => "formatting",
                };
                self.change(cx, label, false, |t, _| t.format(range, |f| f.style = f.style.with(style, on)));
            }
            Action::Kind(kind) => {
                let label = match kind {
                    ParaKind::Heading(_) => "heading",
                    ParaKind::Quote => "quote",
                    ParaKind::Bullet | ParaKind::Numbered => "list",
                    _ => "body text",
                };
                if !matches!(kind, ParaKind::SceneBreak | ParaKind::Image(_)) {
                    self.change(cx, label, false, |t, _| edit::set_kind(t, paras, kind));
                }
            }
            Action::Align(align) => {
                self.change(cx, "alignment", false, |t, _| edit::set_align(t, paras, align));
            }
            Action::Highlight(color) => {
                self.change(cx, "highlight", false, |t, _| t.format(range, |f| f.highlight = color));
            }
            Action::Comment if range.is_empty() => {}
            Action::Comment => {
                cx.history.end_run();
                let created = jiff::Zoned::now().strftime("%Y-%m-%dT%H:%M").to_string();
                let id = cx.edit_run("comment", self.place(), |b| {
                    let id: CommentId = b.new_id();
                    b.comments.insert(id, Comment { created, ..Comment::default() });
                    if let Some(t) = b.text_mut(c.text) {
                        t.format(range.clone(), |f| f.comment = Some(id));
                    }
                    id
                });
                cx.history.end_run();
                // The keyboard is needed for writing the comment.
                self.wants_focus = false;
                self.open_comment = Some(id);
                self.cursor = Some(Cursor { anchor: range.start, head: range.end, ..c });
                self.commented = self.cursor;
            }
            Action::SceneBreak => {
                self.edit(cx, "scene break", false, |t, r| edit::insert_block(t, r, ParaKind::SceneBreak));
            }
            Action::Image(id) => {
                self.edit(cx, "image", false, |t, r| edit::insert_block(t, r, ParaKind::Image(id)));
            }
            Action::ClearFormat if range.is_empty() => self.pending = Some(Format::default()),
            Action::ClearFormat => {
                self.change(cx, "clear formatting", false, |t, _| {
                    t.format(range, |f| (f.style, f.highlight) = (Style::default(), None));
                });
            }
        }
    }

    /// The format of the next typed character.
    fn typing_format(&self, text: &Text, c: Cursor) -> Format {
        let range = c.range();
        self.pending.unwrap_or_else(|| {
            let at = text.clamp(range.start);
            // Text typed over a selection looks like its first character.
            let at = if range.is_empty() { at } else { text.next(at) };
            text.para(at.para).typing_format(at.byte)
        })
    }

    pub fn state(&self, cx: &Cx) -> State {
        let Some(c) = self.cursor else { return State::default() };
        let Some(text) = cx.book.text(c.text) else { return State::default() };
        let (a, b) = (text.clamp(c.range().start), text.clamp(c.range().end));
        let first = text.para(a.para);
        let mut state =
            State { kind: first.kind, align: first.align, has_selection: a != b, ..State::default() };
        let mut common: Option<Format> = None;
        if a == b {
            common = Some(self.typing_format(text, c));
        } else {
            for i in a.para..=b.para {
                let p = text.para(i);
                let from = if i == a.para { a.byte } else { 0 };
                let to = if i == b.para { b.byte } else { p.text.len() };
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
    /// The cursor, to restore it after an undo.
    pub fn place(&self) -> Place {
        self.cursor.map(|c| (c.text, c.head))
    }
    /// Puts the cursor there and scrolls to it.
    pub fn restore(&mut self, place: Place) {
        if let Some((text, pos)) = place {
            self.put(Cursor::at(text, pos), Reveal::Around);
        }
    }
    /// Selects a range, scrolls to it and takes the keyboard.
    pub fn select(&mut self, text: TextRef, range: Range<Pos>) {
        let c = Cursor { text, anchor: range.start, head: range.end, before: false };
        self.put(c, Reveal::Around);
        self.wants_focus = true;
    }
    fn put(&mut self, c: Cursor, reveal: Reveal) {
        self.cursor = Some(c);
        self.reveal = Some(reveal);
        self.away = 0;
        self.typing = false;
        (self.goal, self.pending, self.blink) = (None, None, None);
    }
    /// The selected range in reading order; empty at a cursor.
    pub fn selection(&self) -> Option<(TextRef, Range<Pos>)> {
        self.cursor.map(|c| (c.text, c.range()))
    }

    /// Finds the comment at the cursor after it moved.
    fn note_comment(&mut self, book: &Book) {
        if self.commented == self.cursor {
            return;
        }
        self.commented = self.cursor;
        self.open_comment = self.cursor.and_then(|c| {
            let para = book.text(c.text)?.paras().get(c.head.para)?;
            let mark = |m: &&loom_core::Mark| {
                m.format.comment.is_some() && m.start <= c.head.byte && c.head.byte <= m.end
            };
            para.marks.iter().find(mark)?.format.comment
        });
    }
}

/// What a text is called above it and for screen readers.
fn name(book: &Book, at: TextRef) -> String {
    let or = |s: &str, empty| if s.trim().is_empty() { tr(empty).to_owned() } else { s.to_owned() };
    match at {
        TextRef::Scene(id) => or(book.get(id).map_or("", |n| &n.title), "Untitled scene"),
        TextRef::Notes(_) => tr("Notes").into(),
        TextRef::Sheet(id) => or(book.sheets.get(&id).map_or("", |s| &s.name), "Notes"),
        TextRef::Copyright => tr("Copyright").into(),
        TextRef::Dedication => tr("Dedication").into(),
        TextRef::Epigraph => tr("Epigraph").into(),
        TextRef::Acknowledgements => tr("Acknowledgements").into(),
        TextRef::AboutAuthor => tr("About the author").into(),
    }
}

#[cfg(test)]
mod tests;
