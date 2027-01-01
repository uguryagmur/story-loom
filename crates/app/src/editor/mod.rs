//! The rich text editor. One widget for manuscript scenes, notes and front matter pages.
//!
//! `edit` changes texts, `selection` applies that to the book, `layout` sets one paragraph in
//! lines with the letters from `shape`, `flow` puts the paragraphs of all shown texts below each
//! other, `input`, `mouse`, `compose`, `carry`, `format` and `menu` react to the author, `paint` draws,
//! `place` remembers for undo, `zoom` makes the page larger and smaller.

mod breaks;
mod carry;
mod compose;
mod copied;
mod edit;
mod field;
mod flow;
mod format;
mod grid;
mod hover;
mod inner;
mod input;
mod layout;
mod line;
mod menu;
mod mouse;
mod notes;
mod paint;
pub mod place;
mod play;
pub mod remarks;
mod selection;
pub mod settle;
mod shape;
mod smart;
mod table;
mod tracked;
mod zoom;

use crate::{
    cx::Cx,
    i18n::{msg, tr},
    prefs::Prefs,
};
use eframe::egui::{
    Context, Id, Pos2, Rect, ScrollArea, Sense, Ui,
    containers::scroll_area::{DragScroll, ScrollSource},
    pos2, vec2,
};
pub use field::text_field;
use flow::{At, Flow};
pub use hover::{what, who};
use layout::Look;
use loom_core::{
    Align, AssetId, Book, CommentId, Format, Highlight, Inner, Language, ParaKind, Part, Place, Pos, Style,
    TextRef, lang,
};
pub use notes::{KEY as NOTE_KEY, SIGN};
use selection::Cursor;
use std::cell::Cell;
use std::{collections::HashSet, ops::Range};
pub use table::{Change, menu as table_menu};
pub use tracked::is_copy;

/// How the text is laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Layout {
    /// A sheet of paper in the middle, scrolling, in the author's font. Several texts follow
    /// each other as one, each scene under a small heading with its title.
    #[default]
    Page,
    /// Fills the width in the interface font and grows with its content, for notes.
    Notes,
    /// A footnote in its card, on the paper of the page and in the author's font.
    Footnote,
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
    /// Only scenes have footnotes and tables, see [`Editor::can`].
    Footnote,
    /// With so many rows and columns.
    Table(usize, usize),
    /// Changes the table with the cursor.
    InTable(Change),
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
    /// Words are being deleted: whether those after the cursor.
    deletes: Option<bool>,
    /// The last change was typing: the word at the cursor is not finished.
    typing: bool,
    presses: mouse::Presses,
    drag: Option<mouse::Drag>,
    /// Selected words on their way to another place.
    carry: Option<carry::Carry>,
    /// A dialog took the keyboard and gives it back when it closes.
    interrupted: bool,
    had_focus: bool,
    menu: Option<menu::Word>,
    /// Lower-case words the speller accepts, and the revision of the book they are from.
    known: HashSet<String>,
    known_at: Option<u64>,
    /// The language of the dictionary the marks are from, and whether it was there already.
    speller: Option<(Language, bool)>,
    /// Scroll position of the last frame, and the one egui should use in the next.
    offset: Option<f32>,
    correct: Option<f32>,
    /// Where the page was in the last frame, and what stays in its place while it is zoomed.
    page: Option<zoom::Page>,
    hold: Option<zoom::Hold>,
    /// Rest of a smooth movement.
    glide: f32,
    /// Start of the current blink of the cursor.
    blink: Option<f64>,
    commented: Option<Cursor>,

    /// The footnote or cell that is being written; the cursor here is beside it.
    inner: Option<Box<inner::Child>>,
    /// The footnote the cursor has just left for another place.
    left: Option<(TextRef, Inner)>,
    /// For a footnote or cell: the editor around it.
    owner: Option<Id>,
    /// How the cursor of a footnote or cell leaves it.
    leave: Option<inner::Leave>,
    /// The press of the mouse in this frame was still for the editor around it.
    pressed: bool,
    /// Until the button is released: egui takes that for a click beside the cell.
    handed: bool,
    /// Names for the line of a screenplay.
    offer: Option<play::Offer>,
    border: Option<table::Border>,
    /// The comment whose words the mouse is on.
    under_mouse: Cell<Option<CommentId>>,
    /// What lies on the page and takes the press of the mouse for itself.
    covered: Vec<Rect>,
    /// The revision of the book the footnotes were counted in.
    counted_at: Option<u64>,
}

/// Around the sheet of paper.
const GAP: f32 = 26.0;

/// The width of the lines on the page and the margin of the paper beside them.
pub fn page_width(prefs: &Prefs, room: f32) -> (f32, f32) {
    let zoom = prefs.editor.scale();
    let margin = (room * 0.09).clamp(16.0, 92.0) * zoom.min(1.0);
    ((prefs.editor.width.clamp(200.0, 2000.0) * zoom).min(room - 2.0 * (margin + GAP)), margin)
}

impl Editor {
    pub fn show(&mut self, ui: &mut Ui, cx: &mut Cx, texts: &[TextRef], layout: Layout) {
        let id = ui.scope_id().with(("editor", texts.first()));
        let ctx = ui.ctx().clone();
        let ppp = ctx.pixels_per_point();
        let look =
            |cx: &Cx, width| Look::new(layout, &cx.prefs.editor, cx.theme, cx.book.language, width, ppp);
        self.learn_words(cx);
        if self.cursor.is_some_and(|c| self.preedit.is_some() && !texts.contains(&c.text)) {
            self.finish(cx);
        }
        self.answer_undo(&ctx, id, texts);
        self.answer(&ctx, cx, id);
        self.sweep(cx);
        if layout != Layout::Page {
            self.page = None;
            let look = look(cx, ui.available_width());
            self.flow.pad = (0.0, 0.0);
            self.sync(&ctx, cx, texts, look);
            self.flow.place(&ctx, cx, f32::INFINITY);
            let height = self.flow.total();
            let least = if layout == Layout::Footnote { 2.0 } else { 3.0 };
            let size = vec2(ui.available_width(), height.max(look.line(ParaKind::Body) * least));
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
        let (width, margin) = page_width(cx.prefs, room.x);
        let look = look(cx, width);
        self.flow.pad = if cx.prefs.editor.typewriter {
            (room.y * 0.45, room.y * 0.55)
        } else {
            (GAP + margin * 0.85, (GAP + margin).max(room.y * 0.35))
        };
        let zooms = self.keep_line(ui, look.zoom);
        self.sync(&ctx, cx, texts, look);
        if zooms {
            self.show_line(&ctx, cx, ui.available_rect_before_wrap().top());
        }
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
            let (beyond, by) = match zooms {
                true => (0.0, 0.0),
                false => (view.top() - offset, offset - self.offset.unwrap_or(offset)),
            };
            if by.abs() > 0.5 {
                self.hold = None;
            }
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
            self.page = Some(zoom::Page { window: screen, left });
            self.input(ui, cx, &r, origin, height);
            self.cell_input(ui, cx, id, origin, height);
            self.show_cursor(ui, cx, origin, height);
            self.flow.place(&ctx, cx, height);
            self.sheet(ui, cx, origin, screen, margin);
            self.paint(ui, cx, &r, origin);
            self.cell_paint(ui, cx, id, origin);
            self.note_card(ui, cx, id, origin, screen);
            self.offer_names(ui, cx, id, origin, screen);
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
        self.hold_child();
        let other = self.flow.sync(ctx, cx.book, texts, look);
        self.count_notes(cx, other);
        self.follow_child(cx.book);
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
                (self.preedit, self.pending, self.drag, self.carry) = (None, None, None, None);
            }
        }
    }
    /// The text may have been changed from outside.
    fn clamp(&mut self, book: &Book) {
        let Some(c) = &mut self.cursor else { return };
        if let Some(text) = book.text(c.text) {
            c.head = text.clamp(c.head);
        }
        match book.text(c.from).filter(|_| c.from == c.text || self.flow.find(c.from).is_some()) {
            Some(text) => c.anchor = text.clamp(c.anchor),
            None => (c.from, c.anchor) = (c.text, c.head),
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
        self.bring(ctx, cx, y + line, high, height, how);
    }
    /// Scrolls so that a line can be seen; `top` is its place in the window.
    fn bring(&mut self, ctx: &Context, cx: &Cx, top: f32, high: f32, height: f32, how: Reveal) {
        let bottom = top + high;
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
        // A dictionary from a file comes some frames after its book.
        let speller = Some((cx.speller.language(), cx.speller.is_ready()));
        if self.speller != speller {
            self.speller = speller;
            self.flow.forget_spelling();
        }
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

    /// The cursor, to restore it after an undo.
    pub fn place(&self) -> Place {
        self.child().unwrap_or(self).cursor.map(|c| (c.text, c.head))
    }
    /// Puts the cursor there and scrolls to it.
    pub fn restore(&mut self, place: Place) {
        if let Some((text, pos)) = place {
            self.stand(Cursor::at(text, pos), Reveal::Around, false);
        }
    }
    /// Selects a range, scrolls to it and takes the keyboard.
    pub fn select(&mut self, text: TextRef, range: Range<Pos>) {
        let c = Cursor { anchor: range.start, ..Cursor::at(text, range.end) };
        self.stand(c, Reveal::Around, true);
    }
    fn put(&mut self, c: Cursor, reveal: Reveal) {
        self.cursor = Some(c);
        self.reveal = Some(reveal);
        self.away = 0;
        self.typing = false;
        (self.goal, self.pending, self.blink) = (None, None, None);
        self.hold = None;
    }
    /// The selected range in reading order; empty at a cursor and if it goes over several texts.
    pub fn selection(&self) -> Option<(TextRef, Range<Pos>)> {
        self.child().unwrap_or(self).cursor.map(|c| (c.text, c.range()))
    }

    /// What an input method shows but has not finished becomes text. For when the editor is about
    /// to go away.
    pub fn finish(&mut self, cx: &mut Cx) {
        if let Some(child) = &mut self.inner {
            child.editor.finish_preedit(cx);
            self.left = Some((child.scene, child.at));
        }
        self.finish_preedit(cx);
        self.sweep(cx);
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
    if is_copy(book) && matches!(at, TextRef::Scene(_)) {
        return tr("Scene").into();
    }
    let or = |s: &str, empty| if s.trim().is_empty() { tr(empty).to_owned() } else { s.to_owned() };
    match at {
        TextRef::Scene(id) => or(book.get(id).map_or("", |n| &n.title), msg!("Untitled scene")),
        TextRef::Notes(_) => tr("Notes").into(),
        TextRef::Sheet(id) => or(book.sheets.get(&id).map_or("", |s| &s.name), msg!("Notes")),
        TextRef::Copyright(_) => tr("Copyright").into(),
        TextRef::Dedication(_) => tr("Dedication").into(),
        TextRef::Epigraph(_) => tr("Epigraph").into(),
        TextRef::Acknowledgements(_) => tr("Acknowledgements").into(),
        TextRef::AboutAuthor(_) => tr("About the author").into(),
        TextRef::Inner(_, Inner { part: Part::Note(_), .. }) => tr("Footnote").into(),
        TextRef::Inner(_, Inner { part: Part::Cell(..), .. }) => tr("Table cell").into(),
    }
}

#[cfg(test)]
mod tests;
