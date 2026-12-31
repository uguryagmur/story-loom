//! egui's own text field for Arabic. It keeps the text, the keys and undo; egui thinks however that
//! every letter stands to the right of the one before it, so where letters, clicks and the
//! selection are is found here.

use super::{
    layout::{Look, lay},
    line::Laid,
};
use crate::{bidi, i18n, mirror, theme::serif};
use eframe::egui::{
    Align, Align2, Color32, Context, CursorIcon, Event, FontId, Galley, Id, Key, Mesh, Rect, Response,
    TextBuffer, TextEdit, Ui, Vec2,
    epaint::text::{LayoutJob, PlacedRow},
    pos2,
    text::{CCursor, CCursorRange},
    text_edit::TextEditState,
    vec2,
};
use loom_core::{Para, ParaKind, Text};
use std::{ops::Range, sync::Arc};

/// A text field in which Arabic can be written. `more` sets everything about it except its font.
/// Without Arabic, in the text or the menus, it is the field that egui has. In a mirrored window
/// every text stands at the right.
pub fn text_field(
    ui: &mut Ui,
    value: &mut String,
    font: FontId,
    multiline: bool,
    more: impl for<'t> FnOnce(TextEdit<'t>) -> TextEdit<'t>,
) -> Response {
    let edit = if multiline { TextEdit::multiline } else { TextEdit::singleline };
    let rtl = bidi::is_rtl(value, i18n::language().rtl());
    let turned = mirror::on();
    if !turned && !rtl && !bidi::has_rtl(value) {
        return more(edit(value)).font(font).show(ui).response.response;
    }

    let mut shown = None;
    let mut layouter = |ui: &Ui, text: &dyn TextBuffer, width: f32| {
        let lines =
            Lines::new(ui.ctx(), text.as_str(), &font, if multiline { Some(width) } else { None }, width);
        let galley = lines.galley(ui.ctx(), text.as_str(), &font);
        shown = Some(lines);
        galley
    };
    let mut edit = more(edit(value)).font(font.clone()).layouter(&mut layouter);
    if rtl && !turned {
        edit = edit.align(Align2([Align::Max, if multiline { Align::Min } else { Align::Center }]));
    }
    // egui takes the right for onward; the mirror has turned the arrows round already.
    if rtl != turned {
        ui.input_mut(|i| turn_arrows(&mut i.events));
    }
    let way = ui.input(|i| up_or_down(&i.events)).filter(|_| multiline);
    // The selection is drawn below, in as many pieces as it has.
    let selection = std::mem::replace(&mut ui.visuals_mut().selection.bg_fill, Color32::TRANSPARENT);
    let before =
        edit_id(ui).and_then(|id| TextEditState::load(ui.ctx(), id)).and_then(|s| s.cursor.char_range());
    let out = edit.show(ui);
    ui.visuals_mut().selection.bg_fill = selection;
    if rtl != turned {
        ui.input_mut(|i| turn_arrows(&mut i.events));
    }

    let (r, mut state) = (out.response.response, out.state);
    let Some(lines) = shown else { return r };
    if let Some(pos) = r.interact_pointer_pos()
        && let Some(egui_range) = state.cursor.char_range()
    {
        let (pressed, shift) = ui.input(|i| (i.pointer.primary_pressed(), i.modifiers.shift));
        let at = lines.hit(pos - out.galley_pos);
        let range = if r.double_clicked() {
            Some(lines.word(at))
        } else if pressed && !shift && !r.triple_clicked() {
            Some(at..at)
        } else if r.dragged() || (pressed && shift) {
            Some(egui_range.secondary.index.0..at)
        } else {
            None
        };
        if let Some(range) = range {
            let cursor = |at: usize| CCursor::new(at);
            let range = CCursorRange { primary: cursor(range.end), ..CCursorRange::one(cursor(range.start)) };
            if (range.primary, range.secondary) != (egui_range.primary, egui_range.secondary) {
                state.cursor.set_char_range(Some(range));
                store(ui.ctx(), &r, state.clone());
            }
        }
    }
    lines.keep_column(ui, &r, &mut state, before, way);
    if let Some(range) = state.cursor.char_range().filter(|r| !r.is_empty() && ui.is_visible())
        && r.has_focus()
    {
        let painter = ui.painter_at(out.text_clip_rect);
        let range = range.as_sorted_char_range();
        for rect in lines.selected(range.start.0..range.end.0) {
            painter.rect_filled(rect.translate(out.galley_pos.to_vec2()), 0.0, selection);
        }
        // It covers the letters.
        painter.galley(out.galley_pos, out.galley, ui.visuals().text_color());
    }
    if r.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::Text);
    }
    r
}

/// The field with the keyboard, which is the only one that looks at the arrows.
fn edit_id(ui: &Ui) -> Option<Id> {
    ui.memory(|m| m.focused())
}
/// Whether an arrow without other keys goes up (-1) or down (1) in this frame.
fn up_or_down(events: &[Event]) -> Option<(i32, bool)> {
    events.iter().find_map(|e| match e {
        Event::Key { key: Key::ArrowUp, pressed: true, modifiers: m, .. } if !m.any() || m.shift_only() => {
            Some((-1, m.shift))
        }
        Event::Key { key: Key::ArrowDown, pressed: true, modifiers: m, .. } if !m.any() || m.shift_only() => {
            Some((1, m.shift))
        }
        _ => None,
    })
}

fn store(ctx: &Context, r: &Response, state: TextEditState) {
    state.store(ctx, r.id);
    ctx.request_repaint();
}

/// Only the field with the keyboard looks at these keys.
fn turn_arrows(events: &mut [Event]) {
    for e in events {
        if let Event::Key { key, .. } = e {
            *key = match *key {
                Key::ArrowLeft => Key::ArrowRight,
                Key::ArrowRight => Key::ArrowLeft,
                other => other,
            };
        }
    }
}

/// The text of a field in lines.
struct Lines {
    /// Each paragraph with the number of its first character.
    paras: Vec<(usize, Laid)>,
    width: f32,
}

impl Lines {
    /// `wrap` is the width at which lines are broken; the text takes at least `width`.
    fn new(ctx: &Context, text: &str, font: &FontId, wrap: Option<f32>, width: f32) -> Self {
        let line = ctx.fonts_mut(|f| f.row_height(font));
        let set = |width: f32| {
            let look = Look::field(font.size, font.family == serif(), line, width, ctx.pixels_per_point());
            let mut at = 0;
            let para = |s: &str| {
                let mut para = Para::of(ParaKind::Body, s);
                if look.turned && !bidi::is_rtl(s, true) {
                    para.align = loom_core::Align::Right;
                }
                let laid = lay(ctx, &look, &Arc::new(para), true, 1, None, None);
                let first = at;
                at += s.chars().count() + 1;
                (first, laid)
            };
            text.split('\n').map(para).collect::<Vec<_>>()
        };
        // Wide enough for anything in one line, but still exact.
        const ENDLESS: f32 = 60_000.0;
        let width = wrap.unwrap_or_else(|| {
            let all = 0..text.len();
            let used =
                set(ENDLESS).iter().flat_map(|p| p.1.spans(all.clone())).map(|s| s.2 - s.1).sum::<f32>();
            (used + 2.0).ceil().max(if width.is_finite() { width } else { 0.0 })
        });
        let paras = set(width);
        Self { width: paras.first().map_or(width, |p| p.1.width), paras }
    }

    fn rows(&self) -> impl Iterator<Item = (f32, usize, &Laid, usize)> {
        let mut y = 0.0;
        self.paras.iter().flat_map(move |(first, laid)| {
            let top = y;
            y += laid.height;
            (0..laid.lines.len()).map(move |line| (top + laid.lines[line].y, *first, laid, line))
        })
    }

    /// The same for egui: it finds the place of the cursor by glyphs, of which it expects one for
    /// each character in the order of the text.
    fn galley(&self, ctx: &Context, text: &str, font: &FontId) -> Arc<Galley> {
        let job = |s: &str| LayoutJob::simple(s.into(), font.clone(), Color32::PLACEHOLDER, f32::INFINITY);
        let (letter, any) = ctx.fonts_mut(|f| (f.layout_job(job("m")), f.layout_job(job(text))));
        let model = &letter.rows[0];
        let glyph = model.glyphs[0];
        // Arabic letters reach further down than the field expects.
        let lift = if bidi::has_rtl(text) { font.size * 0.1 } else { 0.0 };
        let lift = (lift * ctx.pixels_per_point()).round() / ctx.pixels_per_point();
        let rows = self.rows().map(|(y, _, laid, line)| {
            let mut row = (*model.row).clone();
            let (l, last) = (&laid.lines[line], line + 1 == laid.lines.len());
            let (start, end) = (l.start(), l.stops[l.stops.len() - 1].0);
            let own = laid.para.text[start..end].char_indices();
            let place = |byte: usize, before| pos2(laid.caret(byte, before).1, glyph.pos.y);
            row.glyphs = own
                .map(|(i, chr)| {
                    let mut letter = glyph;
                    (letter.chr, letter.pos, letter.first_vertex) = (chr, place(start + i, false), 0);
                    letter
                })
                .collect();
            row.size = vec2(place(end, !last).x, laid.line_height);
            row.visuals.mesh = letters(laid, line, lift);
            row.visuals.mesh_bounds = row.visuals.mesh.calc_bounds();
            row.visuals.glyph_index_start = 0;
            row.visuals.glyph_vertex_range = 0..0;
            PlacedRow { pos: pos2(0.0, y), row: Arc::new(row), ends_with_newline: last }
        });
        let mut galley = (*any).clone();
        mirror::done(Arc::make_mut(&mut galley.job));
        galley.rows = rows.collect();
        if let Some(last) = galley.rows.last_mut() {
            last.ends_with_newline = false;
        }
        let height = self.paras.iter().map(|p| p.1.height).sum();
        galley.rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(self.width, height));
        let meshes = || galley.rows.iter().map(|r| &r.row.visuals.mesh);
        (galley.num_vertices, galley.num_indices) =
            (meshes().map(|m| m.vertices.len()).sum(), meshes().map(|m| m.indices.len()).sum());
        galley.mesh_bounds = galley.rect.expand(font.size);
        Arc::new(galley)
    }

    /// The number of the character nearest to a point.
    fn hit(&self, at: Vec2) -> usize {
        let row = self.rows().take_while(|r| r.0 <= at.y).last().or_else(|| self.rows().next());
        let Some((_, first, laid, line)) = row else { return 0 };
        first + laid.para.text[..laid.hit(line, at.x).0].chars().count()
    }
    /// The row of a character and its place there.
    fn place(&self, at: usize) -> (usize, f32) {
        let Some((first, laid)) = self.paras.iter().rev().find(|p| p.0 <= at) else { return (0, 0.0) };
        let above = self.paras.iter().take_while(|p| p.0 < *first).map(|p| p.1.lines.len()).sum::<usize>();
        let text = &laid.para.text;
        let byte = text.char_indices().nth(at - first).map_or(text.len(), |c| c.0);
        let (line, x) = laid.caret(byte, false);
        (above + line, x)
    }
    /// Up and down stay in their column, also over a line that is shorter. egui looks for it
    /// among letters that go on to the right.
    fn keep_column(
        &self,
        ui: &Ui,
        r: &Response,
        state: &mut TextEditState,
        before: Option<CCursorRange>,
        way: Option<(i32, bool)>,
    ) {
        let salt = r.id.with("column");
        let Some(((way, shift), before)) = way.zip(before).filter(|_| r.has_focus() && !r.changed()) else {
            if ui.input(|i| i.events.iter().any(|e| matches!(e, Event::Key { pressed: true, .. })))
                || r.is_pointer_button_down_on()
            {
                ui.data_mut(|d| d.remove::<f32>(salt));
            }
            return;
        };
        let (row, x) = self.place(before.primary.index.0);
        let x = ui.data_mut(|d| *d.get_temp_mut_or(salt, x));
        let end = self.paras.last().map_or(0, |(first, laid)| first + laid.para.text.chars().count());
        let to = match row as i32 + way {
            ..0 => 0,
            to => self.rows().nth(to as usize).map_or(end, |(_, first, laid, line)| {
                first + laid.para.text[..laid.hit(line, x).0].chars().count()
            }),
        };
        let to = CCursor::new(to);
        let from = if shift { before.secondary } else { to };
        state.cursor.set_char_range(Some(CCursorRange { primary: to, ..CCursorRange::one(from) }));
        store(ui.ctx(), r, state.clone());
    }
    /// A paragraph with the bytes of a range of characters in it.
    fn part(&self, range: &Range<usize>) -> impl Iterator<Item = (usize, &Laid, Range<usize>)> {
        self.paras.iter().map(move |(first, laid)| {
            let text = &laid.para.text;
            let byte =
                |n: usize| text.char_indices().nth(n.saturating_sub(*first)).map_or(text.len(), |c| c.0);
            (*first, laid, byte(range.start)..byte(range.end))
        })
    }
    fn word(&self, at: usize) -> Range<usize> {
        let here = self.part(&(at..at)).filter(|p| p.0 <= at).last();
        let Some((first, laid, bytes)) = here else { return at..at };
        let text = Text::from(laid.para.text.as_str());
        let word = text.word_at(loom_core::Pos::new(0, bytes.start));
        let count = |byte: usize| first + laid.para.text[..byte].chars().count();
        count(word.start.byte)..count(word.end.byte)
    }
    fn selected(&self, range: Range<usize>) -> Vec<Rect> {
        let mut top = 0.0;
        let mut out = vec![];
        for (_, laid, bytes) in self.part(&range) {
            for (line, a, b) in laid.spans(bytes) {
                out.push(Rect::from_min_size(pos2(a, top + line.y), vec2(b - a, laid.line_height)));
            }
            top += laid.height;
        }
        out
    }
}

/// The letters of one line of a paragraph, moved to the top and a little higher.
fn letters(laid: &Laid, line: usize, lift: f32) -> Mesh {
    let mut out = Mesh::default();
    let Some(row) = laid.galley.as_ref().and_then(|g| g.rows.first()) else { return out };
    let all = &row.visuals.mesh;
    out.texture_id = all.texture_id;
    let top = laid.lines[line].y + lift;
    // Every letter is a rectangle: four corners and two triangles.
    for triangles in all.indices.as_chunks::<6>().0 {
        let first = triangles.iter().min().map_or(0, |i| *i as usize);
        let Some(corners) = all.vertices.get(first..first + 4) else { continue };
        if laid.line_at((corners[0].pos.y + corners[3].pos.y) * 0.5) == line {
            let base = out.vertices.len() as u32;
            out.indices.extend(triangles.iter().map(|i| base + i - first as u32));
            out.vertices.extend(corners.iter().map(|v| {
                let mut v = *v;
                v.pos.y -= top;
                v
            }));
        }
    }
    out
}
