//! Draws the page.

use super::{
    Editor, GAP,
    flow::{At, Shown},
    name,
    selection::{Cursor, Part},
};
use crate::{
    bidi,
    cx::Cx,
    i18n::tr,
    theme::{Theme, mix},
};
use eframe::egui::{
    Color32, CursorIcon, FontId, IMEPurpose, Painter, Pos2, Rect, Response, Role, Shape, Stroke, Ui,
    WidgetInfo,
    epaint::text::{LayoutJob, TextFormat, VariationCoords},
    output::IMEOutput,
    pos2, vec2,
};
use loom_core::{ParaKind, Pos, Style};
use std::{ops::Range, time::Duration};

/// Seconds the cursor is shown and hidden, and after which it stops blinking.
const BLINK: (f64, f64) = (0.65, 0.5);
const REST: f64 = 20.0;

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
        self.note_comment(cx.book);
        let shown = std::mem::take(&mut self.flow.shown);
        let selected = self.cursor.is_some_and(|c| !c.is_empty());
        let selected = if selected { self.parts(cx.book) } else { vec![] };
        let clip = ui.clip_rect();
        for s in &shown {
            let top = origin.y + s.y;
            // Notes set everything, but only the visible part has to be drawn.
            if top < clip.bottom() + 200.0 && top + s.laid.height > clip.top() - 200.0 {
                self.paragraph(ui, cx, s, origin + vec2(0.0, s.y), &selected);
            }
        }
        let caret = self.cursor.and_then(|c| self.caret(&shown, origin, c));
        let target = self.carry.as_ref().and_then(|c| c.to);
        if let Some(target) = target.and_then(|to| self.caret(&shown, origin, to)) {
            ui.painter().rect_filled(target, 1.0, cx.theme.accent);
        }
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
            node.set_value(cx.book.text(c.text).map(|t| t.plain()).unwrap_or_default());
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
    fn paragraph(&mut self, ui: &Ui, cx: &mut Cx, s: &Shown, at: Pos2, selected: &[Part]) {
        let Some(look) = self.flow.look else { return };
        let (t, laid, kind) = (cx.theme, &s.laid, s.laid.para.kind);
        let p = ui.painter();
        let text = self.flow.pieces[s.at.text].at;
        let (size, base) = (look.size(kind), look.baseline(kind));
        let paper = if look.notes { ui.visuals().panel_fill } else { t.page };
        if s.at.para == 0 && self.flow.headed() {
            scene_title(
                p,
                &t,
                &name(cx.book, text),
                at,
                look.width,
                look.line(ParaKind::Body),
                s.at.text > 0,
            );
        }

        // --- behind the text -----------------------------------------------------------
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
            if let Some(h) = m.format.highlight {
                words(m.start..m.end, t.highlight(h));
            }
            if let Some(id) = m.format.comment
                && cx.book.comments.get(&id).is_some_and(|c| !c.resolved)
            {
                let open = self.open_comment == Some(id);
                if m.format.highlight.is_none() {
                    words(m.start..m.end, mix(paper, t.accent, if open { 0.24 } else { 0.1 }));
                }
                rule(m.start..m.end, size * 0.32, Stroke::new(1.5, mix(paper, t.accent, 0.6)));
            }
        }
        let selected = selected.iter().find(|p| p.0 == text);
        let len = laid.para.text.len();
        for f in self.found.iter().filter(|f| f.0 == text) {
            if (f.1.start.para..=f.1.end.para).contains(&s.at.para) && selected != Some(f) {
                words(Self::part(&f.1, s.at.para, len), t.selection);
            }
        }
        let mut whole = false;
        if let Some((_, range)) = selected.filter(|p| (p.1.start.para..=p.1.end.para).contains(&s.at.para)) {
            let bytes = Self::part(range, s.at.para, len);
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
            whole = s.at.para < range.end.para && (s.at.para > range.start.para || range.start.byte == 0);
            // The line break at the end is selected, too.
            if s.at.para < range.end.para && kind != ParaKind::SceneBreak {
                let (line, x) = laid.caret(len, false);
                let min = at + vec2(x, laid.lines[line].y);
                let end = min + vec2(size * if laid.rtl { -0.35 } else { 0.35 }, laid.line_height);
                p.rect_filled(Rect::from_two_pos(min, end), 0.0, t.selection);
            }
        }

        // --- the text ------------------------------------------------------------------
        if let Some(rect) = laid.image {
            picture(ui, cx, kind, rect.translate(at.to_vec2()), look.width, whole);
        }
        let from_start = |x: f32| if laid.rtl { look.width - x } else { x };
        match kind {
            ParaKind::SceneBreak => {
                let middle = pos2(look.px(at.x + look.width * 0.5), look.px(at.y + laid.line_height * 0.5));
                if whole {
                    let rect = Rect::from_center_size(middle, vec2(size * 6.0, laid.line_height));
                    p.rect_filled(rect, 3.0, t.selection);
                }
                ornament(p, middle, size, t.accent);
            }
            ParaKind::Bullet => {
                p.circle_filled(at + vec2(from_start(size * 1.05), base - size * 0.3), size * 0.13, t.accent);
            }
            ParaKind::Numbered => {
                let number = self.flow.slot(s.at).map_or(1, |s| s.number);
                let mut format = look.format(kind, Style::default());
                format.color = t.accent;
                let (text, align) =
                    if laid.rtl { (format!(".{number}"), 0.0) } else { (format!("{number}."), 1.0) };
                write(p, &text, format, at + vec2(from_start(size * 1.4), base), align);
            }
            _ => {}
        }
        if let Some(galley) = &laid.galley {
            p.galley(at, galley.clone(), t.ink);
        }
        for m in marks {
            let ink = look.format(kind, m.format.style).color;
            if m.format.style.has(Style::UNDERLINE) {
                rule(m.start..m.end, size * 0.16, Stroke::new((size / 16.0).max(1.0), ink));
            }
            if m.format.style.has(Style::STRIKE) {
                rule(m.start..m.end, size * -0.27, Stroke::new((size / 16.0).max(1.0), ink));
            }
        }

        let here = self.here().filter(|(i, c)| (*i, c.head.para) == (s.at.text, s.at.para)).map(|h| h.1);
        if laid.para.text.is_empty() {
            let hint = if matches!(kind, ParaKind::Image(_)) {
                here.map(|_| tr("Write a caption…"))
            } else {
                cx.book.text(text).filter(|t| t.is_empty()).map(|_| tr("Start writing…"))
            };
            if let Some(hint) = hint {
                let mut format = look.format(kind, Style::default());
                format.color = t.faint;
                let (aside, align) = if laid.rtl { (-3.0, 1.0) } else { (3.0, 0.0) };
                let start = vec2(laid.lines[0].stops[0].1 + aside, laid.lines[0].y + base);
                write(p, hint, format, at + start, align);
            }
        } else if cx.prefs.editor.spelling && here.is_none_or(|_| self.preedit.is_none()) {
            let typing = here.filter(|_| self.typing).map(|c| c.head.byte);
            for word in self.misspelled(cx, s.at).iter() {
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
    let galley = p.layout_job(LayoutJob::single_section(bidi::line(text).into_owned(), format));
    let base = galley.rows.first().and_then(|r| r.glyphs.first()).map_or(0.0, |g| g.pos.y);
    let width = galley.size().x;
    p.galley(pos2(at.x - width * align, at.y - base), galley, Color32::PLACEHOLDER);
    width
}

/// The quiet title above each of several scenes. `at` is the top left of its first paragraph.
fn scene_title(p: &Painter, t: &Theme, title: &str, at: Pos2, width: f32, line: f32, rule: bool) {
    let middle = at.x + width * 0.5;
    if rule {
        let y = at.y - line * 2.7;
        p.hline(middle - 20.0..=middle + 20.0, y, Stroke::new(1.0, mix(t.page, t.accent, 0.55)));
    }
    let format = TextFormat {
        font_id: FontId::proportional(12.0),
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

fn picture(ui: &Ui, cx: &mut Cx, kind: ParaKind, rect: Rect, width: f32, selected: bool) {
    let ParaKind::Image(id) = kind else { return };
    let (p, t) = (ui.painter(), cx.theme);
    let side = width * ui.pixels_per_point();
    match cx.images.get(ui.ctx(), cx.book, id, side as u32) {
        Some(texture) => {
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            p.image(texture.id(), rect, uv, Color32::WHITE);
        }
        None => {
            p.rect_filled(rect, 6.0, t.hover);
            let format =
                TextFormat { font_id: FontId::proportional(13.0), color: t.muted, ..TextFormat::default() };
            write(p, tr("This image cannot be shown"), format, rect.center() + vec2(0.0, 4.0), 0.5);
        }
    }
    if selected {
        p.rect_filled(rect, 0.0, t.selection.gamma_multiply(0.45));
    }
}
