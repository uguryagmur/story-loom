//! The paragraphs of all shown texts below each other. Only those near the window are set;
//! the height of the others is estimated.
//!
//! The scroll position is a paragraph and a distance, not a number of points from the top of
//! the book: so nothing on the screen moves when an estimate turns out wrong.

use super::{
    layout::{Look, lay},
    line::Laid,
};
use crate::cx::Cx;
use eframe::egui::{Color32, Context, FontId, Galley, vec2};
use loom_core::{Book, Para, ParaKind, Text, TextRef};
use std::{collections::HashMap, ops::Range, sync::Arc};

/// Set paragraphs kept beyond those on the screen.
const KEEP: usize = 300;

/// A paragraph on the page: index of the text and of the paragraph in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct At {
    pub text: usize,
    pub para: usize,
}

pub struct Slot {
    pub para: Arc<Para>,
    /// Free space above.
    pub top: f32,
    /// The number of a numbered paragraph.
    pub number: u32,
    /// The number of its first footnote.
    note: usize,
    first: bool,
    height: f32,
    laid: Option<Arc<Laid>>,
    pub misspelled: Option<Arc<[Range<usize>]>>,
}

impl Slot {
    fn new(para: &Arc<Para>, look: &Look) -> Self {
        let height = look.estimate(para);
        let para = para.clone();
        Self { para, top: 0.0, number: 0, note: 1, first: false, height, laid: None, misspelled: None }
    }
    fn full(&self) -> f32 {
        self.top + self.height
    }
}

pub struct Piece {
    pub at: TextRef,
    pub slots: Vec<Slot>,
}

impl Piece {
    /// Takes over the changed paragraphs. Returns what was replaced and by how many.
    fn sync(&mut self, text: &Text, look: &Look, head: f32) -> Option<(Range<usize>, usize)> {
        let new = text.paras();
        let same = |(s, p): &(&Slot, &Arc<Para>)| Arc::ptr_eq(&s.para, p);
        let kept = self.slots.iter().zip(new).take_while(same).count();
        if kept == new.len() && kept == self.slots.len() {
            return None;
        }
        let tail = self.slots[kept..].iter().rev().zip(new[kept..].iter().rev()).take_while(same).count();
        let (old, fresh) = (kept..self.slots.len() - tail, &new[kept..new.len() - tail]);
        self.slots.splice(old.clone(), fresh.iter().map(|p| Slot::new(p, look)));
        self.arrange(look, head);
        Some((old, fresh.len()))
    }

    /// Space between paragraphs, numbers of lists and which paragraphs have no indent.
    /// `head` is the space above the first one in lines.
    fn arrange(&mut self, look: &Look, head: f32) {
        use ParaKind::*;
        let line = look.line(Body);
        let mut before = None;
        let mut number = 0;
        let mut note = 1;
        for s in &mut self.slots {
            let kind = s.para.kind;
            let space = match (before, kind) {
                (None, _) => head,
                (Some(Heading(_)), Heading(_)) => 0.3,
                (_, Heading(1)) => 1.3,
                (_, Heading(_)) => 1.0,
                (Some(Heading(_)), _) => 0.4,
                (Some(Image(_) | Table), _) | (_, Image(_) | Table) => 0.8,
                (Some(SceneBreak), _) | (_, SceneBreak) => 0.6,
                (Some(Body), Body) | (Some(Quote), Quote) => {
                    if look.indent {
                        0.0
                    } else if look.notes {
                        0.3
                    } else {
                        0.6
                    }
                }
                (Some(Bullet), Bullet) | (Some(Numbered), Numbered) => 0.15,
                _ => 0.5,
            };
            number = if kind == Numbered { number + 1 } else { 0 };
            let first = before != Some(Body);
            if first != s.first || (note != s.note && !s.para.notes.is_empty()) {
                s.laid = None;
            }
            (s.first, s.note) = (first, note);
            note += s.para.notes.len();
            (s.top, s.number) = (look.px(space * line), number);
            before = Some(kind);
        }
    }
}

/// A paragraph on the screen. `y` is the top of its lines below the top of the window.
pub struct Shown {
    pub at: At,
    pub y: f32,
    pub laid: Arc<Laid>,
}

#[derive(Default)]
pub struct Flow {
    pub look: Option<Look>,
    pub pieces: Vec<Piece>,
    pub shown: Vec<Shown>,
    /// Space above the first and below the last paragraph.
    pub pad: (f32, f32),
    /// The paragraph at the top of the window, and how much of it is above the window.
    top: At,
    dy: f32,
    /// A paragraph with text of an input method that is not final yet.
    preedit: Option<(At, Arc<Para>)>,
    laid: usize,
    marker: Option<Arc<Galley>>,
}

impl Flow {
    /// Brings everything up to date with the book. Returns whether other texts are shown now.
    pub fn sync(&mut self, ctx: &Context, book: &Book, texts: &[TextRef], look: Look) -> bool {
        // egui drops its glyph texture and all its set text when the texture is nearly full or the
        // theme changes. Our lines point into it, so a new marker means they must be set again.
        let marker = ctx.fonts_mut(|f| f.layout_no_wrap("m".into(), FontId::default(), Color32::PLACEHOLDER));
        if self.marker.as_ref().is_some_and(|m| !Arc::ptr_eq(m, &marker)) {
            self.slots().for_each(|s| s.laid = None);
        }
        self.marker = Some(marker);

        let live = || texts.iter().copied().filter(|t| book.text(*t).is_some());
        let other = !self.pieces.iter().map(|p| p.at).eq(live());
        if other {
            let top = self.pieces.get(self.top.text).map(|p| p.at);
            let mut old: HashMap<_, _> = self.pieces.drain(..).map(|p| (p.at, p)).collect();
            self.pieces = live().map(|at| old.remove(&at).unwrap_or(Piece { at, slots: vec![] })).collect();
            self.shown.clear();
            match self.pieces.iter().position(|p| Some(p.at) == top) {
                Some(text) => self.top.text = text,
                None => (self.top, self.dy) = (At::default(), -self.pad.0),
            }
        }
        if other || self.look != Some(look) {
            self.look = Some(look);
            for i in 0..self.pieces.len() {
                let head = self.head(i);
                let p = &mut self.pieces[i];
                for s in &mut p.slots {
                    (s.laid, s.height) = (None, look.estimate(&s.para));
                }
                p.arrange(&look, head);
            }
        }
        for i in 0..self.pieces.len() {
            self.refresh(book, i);
        }
        other
    }

    /// Takes over the changes of one text.
    pub fn refresh(&mut self, book: &Book, text: usize) {
        let head = self.head(text);
        let (Some(look), Some(piece)) = (self.look, self.pieces.get_mut(text)) else { return };
        let Some(new) = book.text(piece.at) else { return };
        let opened = piece.slots.is_empty();
        let Some((old, count)) = piece.sync(new, &look, head) else { return };
        if text == self.top.text && !opened {
            if self.top.para >= old.end {
                self.top.para = self.top.para - old.len() + count;
            }
            self.top.para = self.top.para.min(piece.slots.len() - 1);
        }
    }

    pub fn headed(&self) -> bool {
        self.pieces.len() > 1 && self.look.is_none_or(|l| !l.notes)
    }
    /// Lines of space for the title above a text.
    fn head(&self, text: usize) -> f32 {
        match text {
            _ if !self.headed() => 0.0,
            0 => 2.2,
            _ => 4.0,
        }
    }
    fn slots(&mut self) -> impl Iterator<Item = &mut Slot> {
        self.pieces.iter_mut().flat_map(|p| &mut p.slots)
    }
    pub fn forget_spelling(&mut self) {
        self.slots().for_each(|s| s.misspelled = None);
    }
    pub fn find(&self, text: TextRef) -> Option<usize> {
        self.pieces.iter().position(|p| p.at == text)
    }
    pub fn slot(&mut self, at: At) -> Option<&mut Slot> {
        self.pieces.get_mut(at.text)?.slots.get_mut(at.para)
    }
    pub fn after(&self, at: At) -> Option<At> {
        if at.para + 1 < self.pieces.get(at.text)?.slots.len() {
            return Some(At { para: at.para + 1, ..at });
        }
        (at.text + 1 < self.pieces.len()).then_some(At { text: at.text + 1, para: 0 })
    }
    pub fn before(&self, at: At) -> Option<At> {
        if at.para > 0 {
            return Some(At { para: at.para - 1, ..at });
        }
        let text = at.text.checked_sub(1)?;
        Some(At { text, para: self.pieces[text].slots.len() - 1 })
    }

    pub fn set_preedit(&mut self, preedit: Option<(At, Arc<Para>)>) {
        for at in [self.preedit.take(), preedit.clone()].into_iter().flatten().map(|p| p.0) {
            if let Some(s) = self.slot(at) {
                s.laid = None;
            }
        }
        self.preedit = preedit;
    }

    /// A paragraph in lines, set now if necessary.
    pub fn laid(&mut self, ctx: &Context, cx: &mut Cx, at: At) -> Option<Arc<Laid>> {
        let look = self.look?;
        let preedit = self.preedit.as_ref().filter(|p| p.0 == at).map(|p| p.1.clone());
        let slot = self.slot(at)?;
        if let Some(l) = &slot.laid {
            return Some(l.clone());
        }
        let image = match slot.para.kind {
            ParaKind::Image(id) => {
                let side = look.width * ctx.pixels_per_point();
                let size = cx.images.get(ctx, cx.book, id, side as u32).map(|t| t.resolution_vec2());
                // Small pictures keep their size, tall ones still fit on the screen.
                Some(size.map_or(vec2(look.width.min(280.0), 90.0), |s| {
                    s * (look.width / s.x).min(look.width * 1.1 / s.y).min(1.0)
                }))
            }
            _ => None,
        };
        let laid =
            Arc::new(lay(ctx, &look, preedit.as_ref().unwrap_or(&slot.para), slot.first, slot.note, image));
        (slot.height, slot.laid) = (laid.height, Some(laid.clone()));
        self.laid += 1;
        Some(laid)
    }
    /// The exact height of a paragraph with the space above it.
    fn full(&mut self, ctx: &Context, cx: &mut Cx, at: At) -> f32 {
        self.laid(ctx, cx, at);
        self.slot(at).map_or(0.0, |s| s.full())
    }

    pub fn total(&self) -> f32 {
        let slots = self.pieces.iter().flat_map(|p| &p.slots);
        self.pad.0 + slots.map(Slot::full).sum::<f32>() + self.pad.1
    }
    /// Distance of the top of the window from the top of everything.
    pub fn offset(&self) -> f32 {
        let whole = self.pieces.iter().take(self.top.text).flat_map(|p| &p.slots);
        let part =
            self.pieces.get(self.top.text).into_iter().flat_map(|p| p.slots.iter().take(self.top.para));
        self.pad.0 + whole.chain(part).map(Slot::full).sum::<f32>() + self.dy
    }

    /// Goes to a distance from the top, as good as it is known.
    pub fn seek(&mut self, offset: f32) {
        let mut rest = offset - self.pad.0;
        self.top = At::default();
        while let Some(next) = self.after(self.top) {
            let h = self.slot(self.top).map_or(0.0, |s| s.full());
            if rest < h {
                break;
            }
            rest -= h;
            self.top = next;
        }
        self.dy = rest;
    }
    pub fn scroll(&mut self, by: f32) {
        self.dy += by;
    }
    /// Shows a paragraph with this place in it at a height of the window.
    pub fn jump(&mut self, at: At, y: f32, height: f32) {
        (self.top, self.dy) = (at, y - height);
    }

    fn walk(&mut self, ctx: &Context, cx: &mut Cx) {
        while self.dy < 0.0
            && let Some(at) = self.before(self.top)
        {
            self.dy += self.full(ctx, cx, at);
            self.top = at;
        }
        while let Some(at) = self.after(self.top) {
            let h = self.full(ctx, cx, self.top);
            if self.dy < h {
                break;
            }
            self.dy -= h;
            self.top = at;
        }
    }
    /// Sets the paragraphs in a window of this height.
    pub fn place(&mut self, ctx: &Context, cx: &mut Cx, height: f32) {
        self.show(ctx, cx, height);
        if height.is_finite() {
            let offset = self.offset();
            let fix = offset.clamp(0.0, (self.total() - height).max(0.0)) - offset;
            if fix.abs() > 0.01 {
                self.dy += fix;
                self.show(ctx, cx, height);
            }
        }
        if self.laid > self.shown.len() + KEEP {
            self.slots().for_each(|s| s.laid = None);
            for s in std::mem::take(&mut self.shown) {
                if let Some(slot) = self.slot(s.at) {
                    slot.laid = Some(s.laid.clone());
                }
                self.shown.push(s);
            }
            self.laid = self.shown.len();
        }
    }
    fn show(&mut self, ctx: &Context, cx: &mut Cx, height: f32) {
        self.walk(ctx, cx);
        self.shown.clear();
        let mut y = self.look.map_or(0.0, |l| l.px(-self.dy));
        let mut next = Some(self.top);
        while let Some(at) = next.filter(|_| y < height) {
            let Some(laid) = self.laid(ctx, cx, at) else { break };
            let top = self.slot(at).map_or(0.0, |s| s.top);
            y += top;
            let below = y + laid.height;
            self.shown.push(Shown { at, y, laid });
            y = below;
            next = self.after(at);
        }
    }

    /// Where the lines of a paragraph start below the top of the window, unless that is
    /// further away than `limit`.
    pub fn y_of(&mut self, ctx: &Context, cx: &mut Cx, at: At, limit: f32) -> Option<f32> {
        let mut y = -self.dy;
        let mut i = self.top;
        while i < at {
            y += self.full(ctx, cx, i);
            i = self.after(i)?;
            if y > limit {
                return None;
            }
        }
        while i > at {
            i = self.before(i)?;
            y -= self.full(ctx, cx, i);
            if y < -limit {
                return None;
            }
        }
        self.laid(ctx, cx, at)?;
        Some(y + self.slot(at)?.top)
    }
}
