//! Draws the page.

use super::{
    Editor, GAP,
    flow::{At, Shown},
    inner::around,
    is_copy,
    layout::Look,
    line::Laid,
    name,
    selection::{Cursor, Part},
    tracked,
};
use crate::{
    cx::Cx,
    i18n::tr,
    theme::{Theme, mix},
};
use eframe::egui::{
    Color32, CursorIcon, FontId, IMEPurpose, Id, Painter, Pos2, Rect, Response, Role, Shape, Stroke, Ui,
    WidgetInfo,
    epaint::text::{LayoutJob, TextFormat, VariationCoords},
    output::IMEOutput,
    pos2, vec2,
};
use loom_core::{Edit, Inner, ParaKind, Part as In, Pos, Style, TextRef, Tracked};
use std::{ops::Range, sync::Arc, time::Duration};

/// Seconds the cursor is shown and hidden, and after which it stops blinking.
const BLINK: (f64, f64) = (0.65, 0.5);
const REST: f64 = 20.0;

/// A paragraph to paint, on the page or in a cell.
pub(super) struct Set<'a> {
    pub text: TextRef,
    pub para: usize,
    pub laid: &'a Laid,
    pub look: Look,
    /// The number of a numbered paragraph.
    pub number: u32,
    pub misspelled: Arc<[Range<usize>]>,
    /// The cursor, if it is in this paragraph.
    pub here: Option<Cursor>,
}

impl Editor {
    /// The sheet of paper.
    pub(super) fn sheet(&self, ui: &Ui, cx: &Cx, origin: Pos2, screen: Rect, margin: f32) {
        let (Some(first), Some(last), Some(look)) =
            (self.flow.shown.first(), self.flow.shown.last(), self.flow.look)
        else {
            return;
        };
        let offset = self.flow.offset();
        let top = if self.flow.before(first.at).is_none() { origin.y + GAP - offset } else { f32::MIN };
        let bottom = if self.flow.after(last.at).is_none() {
            origin.y + last.y + last.laid.height + self.flow.pad.1 - GAP
        } else {
            f32::MAX
        };
        let bottom = bottom.max(origin.y - offset + screen.height() - GAP);
        // The rest of a long sheet only costs time.
        let visible = screen.expand(80.0);
        let sheet = Rect::from_min_max(
            pos2(origin.x - margin, top.max(visible.top())),
            pos2(origin.x + look.width + margin, bottom.min(visible.bottom())),
        );
        let t = &cx.theme;
        ui.painter().add(t.shadow(22).as_shape(sheet, 3.0));
        ui.painter().rect_filled(sheet, 3.0, t.page);
        let edge = mix(t.page, t.line, 0.7);
        ui.painter().rect_stroke(sheet, 3.0, Stroke::new(1.0, edge), eframe::egui::StrokeKind::Inside);
    }

    pub(super) fn paint(&mut self, ui: &mut Ui, cx: &mut Cx, r: &Response, origin: Pos2) {
        if self.inner.is_none() {
            self.note_comment(cx.book);
        }
        self.covered.clear();
        self.under_mouse.set(None);
        let shown = std::mem::take(&mut self.flow.shown);
        let selected = self.cursor.is_some_and(|c| !c.is_empty());
        let selected = if selected { self.parts(cx.book) } else { vec![] };
        let clip = ui.clip_rect();
        for s in &shown {
            let top = origin.y + s.y;
            // Notes set everything, but only the visible part has to be drawn.
            if top < clip.bottom() + 200.0 && top + s.laid.height > clip.top() - 200.0 {
                self.paragraph(ui, cx, r.id, s, origin + vec2(0.0, s.y), &selected);
            }
        }
        let caret = self.cursor.and_then(|c| self.caret(&shown, origin, c));
        let target = self.carry.as_ref().and_then(|c| c.to);
        if let Some(target) = target.and_then(|to| self.caret(&shown, origin, to)) {
            ui.painter().rect_filled(target, 1.0, cx.theme.accent);
        }
        self.remark_tip(ui, cx, r);
        self.flow.shown = shown;
        if r.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::Text);
        }
        self.carry_icon(ui);
        if let Some(caret) = caret.filter(|_| r.has_focus()) {
            self.blink(ui, cx.theme.accent, caret);
            let should_interrupt_composition = std::mem::take(&mut self.interrupt_ime);
            ui.output_mut(|o| {
                o.ime = Some(IMEOutput {
                    purpose: IMEPurpose::Normal,
                    rect: r.rect,
                    cursor_rect: caret,
                    should_interrupt_composition,
                });
            });
        }
        let Some(c) = self.cursor else { return };
        let label = name(cx.book, c.text);
        r.widget_info(|| WidgetInfo::labeled(Role::MultilineTextInput, true, &label));
        ui.ctx().accesskit_node_builder(r.id, |node| {
            node.set_label(label.clone());
            // Any program may read what is said to screen readers.
            if !is_copy(cx.book) {
                node.set_value(cx.book.text(c.text).map(|t| t.plain()).unwrap_or_default());
            }
        });
    }

    fn caret(&self, shown: &[Shown], origin: Pos2, c: Cursor) -> Option<Rect> {
        let look = self.flow.look?;
        let at = At { text: self.flow.find(c.text)?, para: c.head.para };
        let s = shown.iter().find(|s| s.at == at)?;
        let composing = self.preedit.as_ref().filter(|_| self.cursor == Some(c));
        let byte = c.head.byte + composing.map_or(0, |p| p.1);
        let before = c.before || (composing.is_some_and(|p| p.1 > 0) && s.laid.is_mixed());
        let (line, x) = s.laid.caret(byte, before);
        let kind = s.laid.para.kind;
        let base = origin.y + s.y + s.laid.lines[line].y + look.baseline(kind);
        let size = look.size(kind);
        let x = look.px(origin.x + x);
        Some(Rect::from_min_max(pos2(x - 1.0, base - size * 0.95), pos2(x + 1.0, base + size * 0.3)))
    }
    fn blink(&mut self, ui: &Ui, color: Color32, caret: Rect) {
        let (now, focused) = ui.input(|i| (i.time, i.focused));
        let since = now - *self.blink.get_or_insert(now);
        if !focused {
            return;
        }
        let phase = since % (BLINK.0 + BLINK.1);
        let resting = since > REST;
        if self.cursor.is_some_and(|c| !c.is_empty()) {
            return;
        }
        if resting || phase < BLINK.0 {
            ui.painter().rect_filled(caret, 1.0, color);
        }
        if !resting {
            let next = if phase < BLINK.0 { BLINK.0 } else { BLINK.0 + BLINK.1 };
            ui.ctx().request_repaint_after(Duration::from_secs_f64((next - phase).max(0.01)));
        }
    }

    /// Bytes of a paragraph that are inside a range of its text.
    fn part(range: &Range<Pos>, para: usize, len: usize) -> Range<usize> {
        let from = if para == range.start.para { range.start.byte.min(len) } else { 0 };
        let to = if para == range.end.para { range.end.byte.min(len) } else { len };
        from..to
    }

    /// One paragraph; `at` is the top left corner of its lines.
    fn paragraph(&mut self, ui: &mut Ui, cx: &mut Cx, id: Id, s: &Shown, at: Pos2, selected: &[Part]) {
        let Some(look) = self.flow.look else { return };
        let (t, kind) = (cx.theme, s.laid.para.kind);
        let text = self.flow.pieces[s.at.text].at;
        if s.at.para == 0 && self.flow.headed() {
            scene_title(
                ui.painter(),
                &t,
                &if is_copy(cx.book) { String::new() } else { name(cx.book, text) },
                at,
                &look,
                s.at.text > 0,
            );
        }
        let here = self.here().filter(|(i, c)| (*i, c.head.para) == (s.at.text, s.at.para)).map(|h| h.1);
        let misspelled = if s.laid.para.text.is_empty() || !cx.prefs.editor.spelling {
            Arc::default()
        } else {
            self.misspelled(cx, s.at)
        };
        let number = self.flow.slot(s.at).map_or(1, |s| s.number);
        let set = Set { text, para: s.at.para, laid: &s.laid, look, number, misspelled, here };
        let whole = self.behind(ui, cx, &set, at, selected);
        if let Some(rect) = s.laid.image {
            picture(ui, cx, kind, rect.translate(at.to_vec2()), &look, whole);
        }
        self.table(ui, cx, id, s, at, whole);
        self.signs(ui, cx, id, s, at);
        self.front(ui, cx, &set, at);
    }

    /// What is behind the words of a paragraph. Returns whether all of it is selected.
    pub(super) fn behind(&self, ui: &Ui, cx: &Cx, set: &Set, at: Pos2, selected: &[Part]) -> bool {
        let Set { text, para, laid, look, .. } = *set;
        let (t, kind, p) = (cx.theme, laid.para.kind, ui.painter());
        let (size, base) = (look.size(kind), look.baseline(kind));
        let paper = if look.notes && !look.inner { ui.visuals().panel_fill } else { t.page };
        let words = |bytes: Range<usize>, color: Color32| {
            for (line, a, b) in laid.words(bytes) {
                let y = at.y + line.y + base;
                let rect = Rect::from_min_max(
                    pos2(at.x + a - 1.0, y - size * 0.92),
                    pos2(at.x + b + 1.0, y + size * 0.32),
                );
                p.rect_filled(rect, 2.0, color);
            }
        };
        let rule = |bytes: Range<usize>, below: f32, stroke: Stroke| {
            for (line, a, b) in laid.words(bytes) {
                let y = look.px(at.y + line.y + base + below);
                p.hline(at.x + a..=at.x + b, y, stroke);
            }
        };
        let marks = &laid.para.marks;
        for m in marks {
            if let Some(change) = m.format.change {
                words(m.start..m.end, tracked::ground(&t, paper, change));
            }
            if let Some(h) = m.format.highlight {
                words(m.start..m.end, t.highlight(h));
            }
            if let Some(id) = m.format.comment
                && let Some(comment) = cx.book.comments.get(&id).filter(|c| !c.resolved)
            {
                let change = comment.from.as_ref().and_then(|r| r.change.as_ref());
                let open = self.open_comment == Some(id);
                let color = match change {
                    None => t.accent,
                    Some(Edit::Inserted | Edit::Replaced(_)) => t.good,
                    Some(Edit::Deleted(_) | Edit::DeletedBefore(_)) => t.danger,
                };
                if let Some(mouse) = ui.input(|i| i.pointer.hover_pos())
                    && laid.spans(m.start..m.end).any(|(line, a, b)| {
                        let left = at + vec2(a, line.y);
                        Rect::from_min_size(left, vec2(b - a, laid.line_height)).contains(mouse)
                    })
                {
                    self.under_mouse.set(Some(id));
                }
                // The words beside a gap are not changed themselves.
                let gap = matches!(change, Some(Edit::Deleted(_) | Edit::DeletedBefore(_)));
                if m.format.highlight.is_none() && (open || !gap) {
                    words(m.start..m.end, mix(paper, color, if open { 0.24 } else { 0.1 }));
                }
                if !gap {
                    rule(m.start..m.end, size * 0.32, Stroke::new(1.5, mix(paper, color, 0.6)));
                }
                let taken = match change {
                    Some(Edit::Deleted(_)) => Some((m.end, true)),
                    Some(Edit::DeletedBefore(_) | Edit::Replaced(_)) => Some((m.start, false)),
                    _ => None,
                };
                if let Some((byte, before)) = taken {
                    let (line, x) = laid.caret(byte, before);
                    let foot = at + vec2(x, laid.lines[line].y + base + size * 0.12);
                    wedge(p, foot, size, mix(paper, t.danger, 0.9));
                }
            }
        }
        let selected = selected.iter().find(|p| p.0 == text);
        let len = laid.para.text.len();
        for f in self.found.iter().filter(|f| f.0 == text) {
            if (f.1.start.para..=f.1.end.para).contains(&para) && selected != Some(f) {
                words(Self::part(&f.1, para, len), t.selection);
            }
        }
        let mut whole = false;
        if let Some((_, range)) = selected.filter(|p| (p.1.start.para..=p.1.end.para).contains(&para)) {
            let bytes = Self::part(range, para, len);
            if self.found.iter().any(|f| Some(f) == selected) {
                words(bytes, mix(t.selection, t.accent, 0.42));
            } else {
                for (line, a, b) in laid.spans(bytes) {
                    let top = at.y + line.y;
                    let rect =
                        Rect::from_min_max(pos2(at.x + a, top), pos2(at.x + b, top + laid.line_height));
                    p.rect_filled(rect, 0.0, t.selection);
                }
            }
            whole = para < range.end.para && (para > range.start.para || range.start.byte == 0);
            // Like deleting, which takes a table or picture with the start of its caption.
            whole |= laid.para.is_block() && range.start.para < para && 0 < range.end.byte;
            // The line break at the end is selected, too.
            if para < range.end.para && kind != ParaKind::SceneBreak {
                let (line, x) = laid.caret(len, false);
                let min = at + vec2(x, laid.lines[line].y);
                let end = min + vec2(size * if laid.stands_right() { -0.35 } else { 0.35 }, laid.line_height);
                p.rect_filled(Rect::from_two_pos(min, end), 0.0, t.selection);
            }
        }

        if kind == ParaKind::SceneBreak && whole {
            let middle = at + vec2(look.width, laid.line_height) * 0.5;
            let rect = Rect::from_center_size(middle, vec2(size * 6.0, laid.line_height));
            p.rect_filled(rect, 3.0, t.selection);
        }
        whole
    }

    /// The words of a paragraph with what is on and below them.
    pub(super) fn front(&self, ui: &Ui, cx: &Cx, set: &Set, at: Pos2) {
        let Set { text, laid, look, number, here, .. } = *set;
        let (t, kind, p) = (cx.theme, laid.para.kind, ui.painter());
        let (size, base) = (look.size(kind), look.baseline(kind));
        let paper = if look.notes && !look.inner { ui.visuals().panel_fill } else { t.page };
        let rule = |bytes: Range<usize>, below: f32, stroke: Stroke| {
            for (line, a, b) in laid.words(bytes) {
                let y = look.px(at.y + line.y + base + below);
                p.hline(at.x + a..=at.x + b, y, stroke);
            }
        };
        let from_start = |x: f32| if laid.stands_right() { look.width - x } else { x };
        match kind {
            ParaKind::SceneBreak => {
                let middle = pos2(look.px(at.x + look.width * 0.5), look.px(at.y + laid.line_height * 0.5));
                ornament(p, middle, size, t.accent);
            }
            ParaKind::Bullet => {
                p.circle_filled(at + vec2(from_start(size * 1.05), base - size * 0.3), size * 0.13, t.accent);
            }
            ParaKind::Numbered => {
                let mut format = look.format(kind, Style::default());
                format.color = t.accent;
                let align = if laid.stands_right() { 0.0 } else { 1.0 };
                // A sign without width tells to which side the full stop belongs.
                let side = if laid.rtl { "\u{200F}" } else { "\u{200E}" };
                let text =
                    if laid.rtl || laid.turned { format!("{side}{number}.") } else { format!("{number}.") };
                write(p, &text, format, at + vec2(from_start(size * 1.4), base), align);
            }
            _ => {}
        }
        if let Some(galley) = &laid.galley {
            p.galley(at, galley.clone(), t.ink);
        }
        for m in &laid.para.marks {
            let ink = look.format(kind, m.format.style).color;
            if m.format.style.has(Style::UNDERLINE) {
                rule(m.start..m.end, size * 0.16, Stroke::new((size / 16.0).max(1.0), ink));
            }
            if m.format.style.has(Style::STRIKE) {
                rule(m.start..m.end, size * -0.27, Stroke::new((size / 16.0).max(1.0), ink));
            }
            if let Some(change) = m.format.change {
                let below = if change == Tracked::Added { 0.16 } else { -0.27 };
                rule(m.start..m.end, size * below, Stroke::new((size / 16.0).max(1.0), t.danger));
            }
        }
        tracked::sign(p, &t, set, at);

        if laid.para.text.is_empty() {
            let empty = cx.book.text(text).is_some_and(|t| t.is_empty());
            let hint = match around(text) {
                _ if matches!(kind, ParaKind::Image(_) | ParaKind::Table) => {
                    here.map(|_| tr("Write a caption…"))
                }
                Some((_, Inner { part: In::Cell(..), .. })) => None,
                Some(_) => empty.then(|| tr("Write the footnote…")),
                None => empty.then(|| tr("Start writing…")),
            };
            if let Some(hint) = hint {
                let mut format = look.format(kind, Style::default());
                format.color = t.faint;
                let (aside, align) = if laid.stands_right() { (-3.0, 1.0) } else { (3.0, 0.0) };
                let start = vec2(laid.caret(0, false).1 + aside, laid.lines[0].y + base);
                write(p, hint, format, at + start, align);
            }
        } else if cx.prefs.editor.spelling && here.is_none_or(|_| self.preedit.is_none()) {
            let typing = here.filter(|_| self.typing).map(|c| c.head.byte);
            for word in set.misspelled.iter() {
                if !typing.is_some_and(|b| word.start <= b && b <= word.end) {
                    for (line, a, b) in laid.spans(word.clone()) {
                        let y = at.y + line.y + base + size * 0.21;
                        let ends = [pos2(at.x + a + 1.0, y), pos2(at.x + b, y)];
                        p.extend(Shape::dotted_line(&ends, mix(paper, t.danger, 0.8), 3.4, 0.85));
                    }
                }
            }
        }
    }
}

/// Text on a baseline. `align` is 0 for text to the right of the point, 1 to the left.
fn write(p: &Painter, text: &str, format: TextFormat, at: Pos2, align: f32) -> f32 {
    let galley = p.layout_job(LayoutJob::single_section(text.into(), format));
    let base = galley.rows.first().and_then(|r| r.glyphs.first()).map_or(0.0, |g| g.pos.y);
    let width = galley.size().x;
    p.galley(pos2(at.x - width * align, at.y - base), galley, Color32::PLACEHOLDER);
    width
}

/// The quiet title above each of several scenes. `at` is the top left of its first paragraph.
fn scene_title(p: &Painter, t: &Theme, title: &str, at: Pos2, look: &Look, rule: bool) {
    let (line, zoom) = (look.line(ParaKind::Body), look.zoom);
    let middle = at.x + look.width * 0.5;
    if rule {
        let y = at.y - line * 2.7;
        p.hline(
            middle - 20.0 * zoom..=middle + 20.0 * zoom,
            y,
            Stroke::new(1.0, mix(t.page, t.accent, 0.55)),
        );
    }
    let format = TextFormat {
        font_id: FontId::proportional(12.0 * zoom),
        color: t.muted,
        extra_letter_spacing: 0.5,
        coords: VariationCoords::new([(b"wght", 550.0)]),
        ..TextFormat::default()
    };
    write(p, title, format, pos2(middle, at.y - line * 1.05), 0.5);
}

/// Three small diamonds.
fn ornament(p: &Painter, middle: Pos2, size: f32, color: Color32) {
    for (i, scale) in [(-1.0, 0.8), (0.0, 1.0), (1.0, 0.8)] {
        let (c, r) = (middle + vec2(i * size * 1.15, 0.0), size * 0.17 * scale);
        let points = vec![c - vec2(0.0, r), c + vec2(r, 0.0), c + vec2(0.0, r), c - vec2(r, 0.0)];
        p.add(Shape::convex_polygon(points, color, Stroke::NONE));
    }
}

/// Shows where words were taken out.
fn wedge(p: &Painter, foot: Pos2, size: f32, color: Color32) {
    let (w, h) = (size * 0.22, size * 0.3);
    p.add(Shape::convex_polygon(vec![foot, foot + vec2(w, h), foot + vec2(-w, h)], color, Stroke::NONE));
}

fn picture(ui: &Ui, cx: &mut Cx, kind: ParaKind, rect: Rect, look: &Look, selected: bool) {
    let ParaKind::Image(id) = kind else { return };
    let (p, t) = (ui.painter(), cx.theme);
    match cx.images.get(ui.ctx(), cx.book, id, look.picture_side()) {
        Some(texture) => {
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            p.image(texture.id(), rect, uv, Color32::WHITE);
        }
        None => {
            p.rect_filled(rect, 6.0, t.hover);
            let format = TextFormat {
                font_id: FontId::proportional(13.0 * look.zoom),
                color: t.muted,
                ..TextFormat::default()
            };
            write(p, tr("This image cannot be shown"), format, rect.center() + vec2(0.0, 4.0), 0.5);
        }
    }
    if selected {
        p.rect_filled(rect, 0.0, t.selection.gamma_multiply(0.45));
    }
}
