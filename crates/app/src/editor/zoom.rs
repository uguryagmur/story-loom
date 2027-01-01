//! Zooming the page. What one looks at stays where it is: the line below the mouse that
//! zooms, or else the one with the cursor.

use super::{Editor, flow::At, inner::Child};
use crate::cx::Cx;
use eframe::egui::{Context, Order, Pos2, Rect, Ui};
use loom_core::{Inner, Part, TextRef};

/// Seconds in which one movement of the hand goes on. Each step keeps the same letter in place,
/// so that nothing wanders while the lines break anew.
const PAUSE: f64 = 0.6;

/// The page as it was last painted.
#[derive(Clone, Copy)]
pub struct Page {
    pub window: Rect,
    /// The left edge of the lines.
    pub left: f32,
}

/// A place in the text that stays at a height of the screen.
pub struct Hold {
    text: TextRef,
    para: usize,
    spot: Spot,
    y: f32,
    mouse: Option<Pos2>,
    time: f64,
}

#[derive(Clone, Copy)]
enum Spot {
    /// The line with this letter, and how many lines below its top.
    Line(usize, bool, f32),
    /// The row of a table and the part of it.
    Row(usize, f32),
    /// The part of a picture.
    Picture(f32),
}

impl Editor {
    /// Cmd or Ctrl with the wheel, and two fingers. Asked before anything is drawn, so that the
    /// whole screen has the new size at once.
    pub fn zoom_by_hand(&self, ui: &Ui, cx: &mut Cx) {
        let by = ui.input(|i| i.zoom_delta());
        if by != 1.0 && self.mouse_on_page(ui).is_some() {
            let zoom = cx.prefs.editor.zoom;
            cx.prefs.editor.set_zoom(zoom * by);
        }
    }
    /// Gives the keyboard back to the text after a click beside it.
    pub fn write_on(&mut self) {
        match &mut self.inner {
            Some(child) => child.editor.wants_focus = true,
            None => self.wants_focus = true,
        }
    }

    fn mouse_on_page(&self, ui: &Ui) -> Option<Pos2> {
        let mouse = ui.input(|i| i.pointer.hover_pos())?;
        let layer = ui.ctx().layer_id_at(mouse)?;
        // The card of a footnote lies on the page, a menu or a dialog above both.
        let card = self.inner.as_ref().and_then(|c| c.card).is_some_and(|c| c.contains(mouse));
        let on_page = layer == ui.layer_id() || (card && layer.order == Order::Middle);
        (on_page && self.page?.window.contains(mouse)).then_some(mouse)
    }

    /// Notes what has to stay in place if the page is about to get another size. Returns whether
    /// it is.
    pub(super) fn keep_line(&mut self, ui: &Ui, zoom: f32) -> bool {
        let Some(page) = self.page.filter(|_| self.flow.look.is_some_and(|l| l.zoom != zoom)) else {
            return false;
        };
        (self.goal, self.glide) = (None, 0.0);
        let (by_hand, time) = ui.input(|i| (i.zoom_delta() != 1.0, i.time));
        // The keys and the slider mean the cursor, wherever the mouse rests.
        let mouse = self.mouse_on_page(ui).filter(|_| by_hand);
        let goes_on = |h: &Hold| h.mouse == mouse && time - h.time < PAUSE;
        let hold = self.hold.take().filter(goes_on);
        let hold = hold.or_else(|| match mouse {
            Some(p) => self.under(page, p),
            None => self.at_cursor(page).or_else(|| self.under(page, page.window.center())),
        });
        self.hold = hold.map(|h| Hold { mouse, time, ..h });
        true
    }

    fn under(&self, page: Page, p: Pos2) -> Option<Hold> {
        let (x, y) = (p.x - page.left, p.y - page.window.top());
        let shown = &self.flow.shown;
        let i = shown.partition_point(|s| s.y + s.laid.height <= y);
        let s = shown.get(i).or(shown.last())?;
        let (laid, y) = (&s.laid, y - s.y);
        let above = laid.lines[0].y;
        let spot = match &laid.grid {
            Some(grid) if (0.0..grid.size().y).contains(&y) => {
                let row = grid.ys.partition_point(|r| *r <= y) - 1;
                Spot::Row(row, (y - grid.ys[row]) / (grid.ys[row + 1] - grid.ys[row]))
            }
            None if (0.0..above).contains(&y) => Spot::Picture(y / above),
            _ => {
                let line = laid.line_at(y);
                let (byte, before) = laid.hit(line, x);
                Spot::Line(byte, before, (y - laid.lines[line].y) / laid.line_height)
            }
        };
        self.hold_at(s.at, spot, p.y)
    }

    /// The cursor, if it can be seen.
    fn at_cursor(&self, page: Page) -> Option<Hold> {
        let (text, c) = self.here()?;
        let s = self.flow.shown.iter().find(|s| s.at == At { text, para: c.head.para })?;
        let (spot, y) = match (self.inner.as_deref(), &s.laid.grid) {
            (Some(Child { at: Inner { part: Part::Cell(row, _), .. }, .. }), Some(grid)) => {
                (Spot::Row(*row, 0.0), *grid.ys.get(*row)?)
            }
            _ => {
                let line = s.laid.caret(c.head.byte, c.before).0;
                (Spot::Line(c.head.byte, c.before, 0.5), s.laid.lines[line].y + s.laid.line_height * 0.5)
            }
        };
        let y = page.window.top() + s.y + y;
        self.hold_at(s.at, spot, y).filter(|_| page.window.y_range().contains(y))
    }
    fn hold_at(&self, at: At, spot: Spot, y: f32) -> Option<Hold> {
        let text = self.flow.pieces.get(at.text)?.at;
        Some(Hold { text, para: at.para, spot, y, mouse: None, time: 0.0 })
    }

    /// Brings it back to its height in the new size. `top` is the upper edge of the window.
    pub(super) fn show_line(&mut self, ctx: &Context, cx: &mut Cx, top: f32) {
        if let Some(Hold { text, para, spot, y: height, .. }) = self.hold
            && let Some(text) = self.flow.find(text)
            && let Some(laid) = self.flow.laid(ctx, cx, At { text, para })
        {
            let y = match spot {
                Spot::Line(byte, before, part) => {
                    laid.lines[laid.caret(byte, before).0].y + part * laid.line_height
                }
                Spot::Row(row, part) => laid.grid.as_ref().map_or(0.0, |g| match g.ys.get(row..row + 2) {
                    Some(r) => r[0] + part * (r[1] - r[0]),
                    None => 0.0,
                }),
                Spot::Picture(part) => laid.lines[0].y * part,
            };
            let at = At { text, para };
            let above = self.flow.slot(at).map_or(0.0, |s| s.top);
            self.flow.jump(at, above + y, height - top);
        }
        let offset = self.flow.offset().max(0.0);
        (self.correct, self.offset) = (Some(offset), Some(offset));
    }
}
