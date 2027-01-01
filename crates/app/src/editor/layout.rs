//! One paragraph set in lines.
//!
//! egui shapes the paragraph as one long line (`shape`); the lines are broken here, because egui's
//! own wrapping loses the first-line indent of justified text, never breaks after a dash, and
//! knows no text from right to left.

use super::{
    Layout,
    breaks::{can_break, can_stretch, is_space},
    grid::Grid,
    line::{Cell, Laid, Line},
    shape::{Run, Shaped, shape},
};
use crate::{
    bidi, fonts, i18n, mirror,
    prefs::EditorPrefs,
    theme::{Theme, ThemeKind, serif, serif_italic},
};
use eframe::egui::{
    Color32, Context, FontFamily, FontId, Rect, Vec2,
    epaint::text::{LayoutJob, PlacedRow, Row, TextFormat, VariationCoords},
    pos2, vec2,
};
use loom_core::{Align, Language, NOTE, Para, ParaKind, Screen, Script, Style, lang};
use std::{borrow::Cow, ops::Range, sync::Arc};

/// Everything that decides how text is set. A change means setting it again.
#[derive(Clone, Copy, PartialEq)]
pub struct Look {
    pub theme: Theme,
    pub notes: bool,
    /// A footnote or a cell: written on the paper of the page, too, but without a page of its own.
    pub inner: bool,
    /// The heading row of a table.
    strong: bool,
    serif: bool,
    size: f32,
    /// How many times as large as usual the page is; `size` and `width` have it in them.
    pub zoom: f32,
    line: f32,
    /// Width of the text column.
    pub width: f32,
    pub indent: bool,
    justify: bool,
    pub lang: Language,
    /// For a mirrored window.
    pub turned: bool,
    ppp: f32,
}

/// How far the top of a slanted letter leans over, for scripts that have no italics.
const LEAN: f32 = 0.2;

impl Look {
    pub fn new(layout: Layout, p: &EditorPrefs, theme: Theme, lang: Language, width: f32, ppp: f32) -> Self {
        let notes = layout != Layout::Page;
        let inner = layout == Layout::Footnote;
        let zoom = if layout == Layout::Notes { 1.0 } else { p.scale() };
        let written = p.size.clamp(8.0, 60.0) * zoom;
        let (size, height) = match layout {
            Layout::Page => (written, p.line_height.clamp(1.0, 3.0)),
            Layout::Notes => (14.0, 1.5),
            Layout::Footnote => (written * 0.88, 1.5),
        };
        let mut look = Self {
            theme,
            notes,
            inner,
            strong: false,
            serif: p.serif && (!notes || inner),
            size,
            zoom,
            line: 0.0,
            width: 0.0,
            indent: p.indent && !notes,
            justify: p.justify && !notes,
            lang,
            turned: mirror::on(),
            ppp,
        };
        look.line = look.px(size * height);
        look.width = look.px(width.max(size / zoom * 4.0));
        look
    }
    /// A text field of the interface. Its colour is given when it is painted.
    pub fn field(size: f32, serif: bool, line: f32, width: f32, ppp: f32) -> Self {
        let theme = Theme { text: Color32::PLACEHOLDER, ..Theme::of(ThemeKind::Light) };
        let lang = i18n::language();
        let (indent, justify) = (false, false);
        let (inner, strong) = (false, false);
        let mut look = Self {
            theme,
            notes: true,
            inner,
            strong,
            serif,
            size,
            zoom: 1.0,
            line: 0.0,
            width: 0.0,
            indent,
            justify,
            lang,
            turned: mirror::on(),
            ppp,
        };
        (look.line, look.width) = (look.px(line), look.px(width));
        look
    }
    /// The cells of a table on this page, so many times as large as the text around it.
    pub fn cell(&self, factor: f32, width: f32, strong: bool) -> Self {
        let size = self.size * factor;
        let line = self.px((size * 1.4).min(self.line));
        let (indent, justify) = (false, false);
        Self { notes: true, inner: true, strong, size, line, width: self.px(width), indent, justify, ..*self }
    }
    /// How many pixels a picture on the page needs at most. A small page uses the one of the usual
    /// size, which also tells how large a small picture is.
    pub fn picture_side(&self) -> u32 {
        (self.width / self.zoom.min(1.0) * self.ppp) as u32
    }
    /// The size of the text on the page.
    pub fn text_size(&self) -> f32 {
        self.size
    }
    /// The nearest whole pixel.
    pub fn px(&self, v: f32) -> f32 {
        (v * self.ppp).round() / self.ppp
    }
    pub fn size(&self, kind: ParaKind) -> f32 {
        let factor = match kind {
            ParaKind::Heading(1) if self.notes => 1.35,
            ParaKind::Heading(2) if self.notes => 1.18,
            ParaKind::Heading(1) => 1.6,
            ParaKind::Heading(2) => 1.3,
            ParaKind::Heading(_) => 1.08,
            ParaKind::Image(_) | ParaKind::Table => 0.82,
            _ => 1.0,
        };
        self.size * factor
    }
    /// Height of one line.
    pub fn line(&self, kind: ParaKind) -> f32 {
        match kind {
            ParaKind::Heading(_) => self.px(self.size(kind) * 1.35),
            ParaKind::Image(_) | ParaKind::Table => self.px(self.line * 0.86),
            _ => self.line,
        }
    }
    /// Free space left and right of the lines.
    pub fn insets(&self, kind: ParaKind, rtl: bool) -> (f32, f32) {
        // Large letters in a narrow window need the room themselves.
        let ems = |ems: f32| self.px((self.size * ems).min(self.width * 0.25));
        let (start, end) = match kind {
            ParaKind::Quote => (ems(1.9), ems(1.9)),
            ParaKind::Bullet | ParaKind::Numbered => (ems(1.8), 0.0),
            // The same parts of the page as in the PDF.
            ParaKind::Screen(Screen::Character) => (self.px(self.width * 0.37), 0.0),
            ParaKind::Screen(Screen::Parenthetical) => {
                (self.px(self.width * 0.27), self.px(self.width * 0.28))
            }
            ParaKind::Screen(Screen::Dialogue) => (self.px(self.width * 0.18), self.px(self.width * 0.22)),
            _ => (0.0, 0.0),
        };
        if rtl { (end, start) } else { (start, end) }
    }
    /// The indent of a first line.
    fn indent(&self, text: &str, first: bool) -> f32 {
        let ems = match self.lang.script() {
            // Many authors write a wide space at the start themselves.
            Script::Japanese | Script::Chinese if text.starts_with('\u{3000}') => 0.0,
            Script::Japanese => 1.0,
            Script::Chinese => 2.0,
            _ if first => 0.0,
            _ => 1.4,
        };
        self.px(self.size * ems)
    }
    /// Baseline below the top of a line.
    pub fn baseline(&self, kind: ParaKind) -> f32 {
        self.px(self.line(kind) * 0.5 + self.size(kind) * 0.34)
    }

    /// Font and colour for one stretch of text.
    pub fn format(&self, kind: ParaKind, style: Style) -> TextFormat {
        let t = &self.theme;
        let caption = matches!(kind, ParaKind::Image(_) | ParaKind::Table);
        let (plain, bold) = match kind {
            ParaKind::Heading(_) => (620.0, 800.0),
            ParaKind::Screen(Screen::Scene) => (640.0, 800.0),
            _ if self.strong => (620.0, 800.0),
            _ => (400.0, 700.0),
        };
        let italic = style.has(Style::ITALIC) != caption;
        let family = match (self.serif, italic) {
            (true, true) => serif_italic(),
            (true, false) => serif(),
            _ => FontFamily::Proportional,
        };
        TextFormat {
            font_id: FontId::new(self.size(kind), family),
            color: match () {
                () if caption => t.muted,
                () if self.notes && !self.inner => t.text,
                () => t.ink,
            },
            italics: italic && !self.serif,
            coords: VariationCoords::new([(b"wght", if style.has(Style::BOLD) { bold } else { plain })]),
            ..TextFormat::default()
        }
    }

    /// The same for words that an editor has changed.
    pub fn changed(mut self) -> Self {
        let red = self.theme.danger;
        (self.theme.ink, self.theme.text, self.theme.muted, self.theme.accent) = (red, red, red, red);
        self
    }

    /// Adds text to what is to be shaped; every character stays one character.
    pub fn append(&self, job: &mut LayoutJob, kind: ParaKind, text: &str, style: Style) {
        let text = &*self.as_shown(kind, text);
        if !text.chars().any(fonts::is_wide) {
            return self.append_narrow(job, kind, text, style);
        }
        let mut narrow = 0;
        for run in self.wide_runs(text) {
            self.append_narrow(job, kind, &text[narrow..run.start], style);
            let normal = self.format(kind, style);
            let bold = style.has(Style::BOLD) || matches!(kind, ParaKind::Heading(_));
            let format = TextFormat {
                font_id: FontId::new(normal.font_id.size, fonts::wide(self.serif, bold)),
                italics: style.has(Style::ITALIC),
                ..normal
            };
            job.append(&text[run.clone()], 0.0, format);
            narrow = run.end;
        }
        self.append_narrow(job, kind, &text[narrow..], style);
    }
    /// Headings and names of a screenplay stand in capitals, but the text stays as it was written.
    fn as_shown<'a>(&self, kind: ParaKind, text: &'a str) -> Cow<'a, str> {
        use Screen::{Character, Scene, Transition};
        if !matches!(kind, ParaKind::Screen(Scene | Character | Transition)) {
            return text.into();
        }
        text.chars().map(|c| if c.is_lowercase() { capital(self.lang, c) } else { c }).collect()
    }
    /// The parts of a text in Chinese, Japanese and Korean characters.
    fn wide_runs(&self, text: &str) -> Vec<Range<usize>> {
        // These are as wide as the others beside them, but Latin fonts have them, too.
        let shared = |c| !self.lang.spaced() && matches!(c, '“' | '”' | '‘' | '’' | '…' | '—' | '·');
        let mut out: Vec<Range<usize>> = vec![];
        // Where a run would start if a wide character follows.
        let mut open = None;
        for (i, c) in text.char_indices() {
            let end = i + c.len_utf8();
            let goes_on = out.last().is_some_and(|r| r.end == i);
            if fonts::is_wide(c) || (goes_on && shared(c)) {
                let start = open.take().unwrap_or(i);
                match out.last_mut().filter(|r| r.end == start) {
                    Some(run) => run.end = end,
                    None => out.push(start..end),
                }
            } else if shared(c) {
                open.get_or_insert(i);
            } else {
                open = None;
            }
        }
        out
    }
    fn append_narrow(&self, job: &mut LayoutJob, kind: ParaKind, text: &str, style: Style) {
        if text.is_empty() {
            return;
        }
        let normal = self.format(kind, style);
        if !style.has(Style::SMALL_CAPS) {
            job.append(text, 0.0, normal);
            return;
        }
        let small = TextFormat {
            font_id: FontId::new(normal.font_id.size * 0.8, normal.font_id.family.clone()),
            ..normal.clone()
        };
        let mut rest = text;
        while let Some(c) = rest.chars().next() {
            let low = c.is_lowercase();
            let end = rest.find(|c: char| c.is_lowercase() != low).unwrap_or(rest.len());
            let (run, tail) = rest.split_at(end);
            if low {
                job.append(
                    &run.chars().map(|c| capital(self.lang, c)).collect::<String>(),
                    0.0,
                    small.clone(),
                );
            } else {
                job.append(run, 0.0, normal.clone());
            }
            rest = tail;
        }
    }

    /// Arabic letters and what stands between them.
    pub fn arabic(&self, kind: ParaKind, style: Style) -> TextFormat {
        let normal = self.format(kind, style);
        // Its letters look smaller beside Latin ones of the same size.
        let size = normal.font_id.size * if self.serif { 1.1 } else { 1.04 };
        let font_id = FontId::new(size, fonts::arabic(self.serif));
        TextFormat { font_id, italics: false, ..normal }
    }

    /// A guess at the height of the lines of a paragraph that was not set yet.
    pub fn estimate(&self, para: &Para) -> f32 {
        let (l, r) = self.insets(para.kind, false);
        let letter = match self.lang.script() {
            Script::Japanese | Script::Chinese => 1.0,
            Script::Hangul => 0.8,
            _ => 0.485,
        };
        let per_line = ((self.width - l - r) / (self.size(para.kind) * letter)).max(1.0);
        let lines = (para.text.chars().count() as f32 / per_line).ceil().max(1.0);
        let above = match &para.table {
            Some(t) => t.rows.len() as f32 * self.line * 1.4,
            None if matches!(para.kind, ParaKind::Image(_)) => self.width * 0.6,
            None => 0.0,
        };
        lines * self.line(para.kind) + above
    }
}

/// The capital letter, if it is a single one: positions in the text have to stay the same.
fn capital(language: Language, c: char) -> char {
    let up = lang::upper(language, c.encode_utf8(&mut [0; 4]));
    let mut chars = up.chars();
    match (chars.next(), chars.next()) {
        (Some(up), None) => up,
        _ => c,
    }
}

/// Where a line goes: the characters in it, without the spaces at its end, and its place.
struct Strip {
    chars: Range<usize>,
    inner: usize,
    y: f32,
    left: f32,
    /// What is added behind every character where a line may be stretched.
    stretch: f32,
}

/// Sets a paragraph that was not set before, see [`lay_again`].
pub fn lay(
    ctx: &Context,
    look: &Look,
    para: &Arc<Para>,
    first: bool,
    note: usize,
    image: Option<Vec2>,
    grid: Option<Arc<Grid>>,
) -> Laid {
    lay_again(ctx, look, para, (first, note), image, grid, &[])
}

/// Sets a paragraph. `first` is the first one after a heading or break, which has no indent;
/// `note` is the number of its first footnote. A picture or table stands above its caption.
/// `before` is what it was made of when it was set last, with the same look.
pub fn lay_again(
    ctx: &Context,
    look: &Look,
    para: &Arc<Para>,
    (first, note): (bool, usize),
    image: Option<Vec2>,
    grid: Option<Arc<Grid>>,
    before: &[Arc<Run>],
) -> Laid {
    let kind = para.kind;
    let line_height = look.line(kind);
    let image = grid.as_ref().map(|g| g.size()).or(image);
    let image = image.map(|size| {
        let size = vec2(look.px(size.x), look.px(size.y));
        Rect::from_min_size(pos2(look.px((look.width - size.x) * 0.5), 0.0), size)
    });
    let top = image.map_or(0.0, |r| r.bottom() + look.px(look.size * 0.4));
    let rtl = bidi::is_rtl(&para.text, look.lang.rtl());
    if kind == ParaKind::SceneBreak {
        let middle = look.size * if rtl { 2.4 } else { -2.4 };
        let stops = vec![(0, look.px(look.width * 0.5 + middle))];
        return Laid {
            para: para.clone(),
            galley: None,
            lines: vec![Line { y: 0.0, stops, cells: vec![] }],
            image,
            grid,
            runs: vec![],
            rtl,
            turned: look.turned,
            width: look.width,
            line_height,
            height: line_height,
        };
    }

    let mut shaped = shape(ctx, look, para, rtl, note, before);
    let Shaped { chars, x, .. } = &shaped;

    let (left, right) = look.insets(kind, rtl);
    let align = match (para.align, kind) {
        (Align::Auto, ParaKind::Image(_) | ParaKind::Table) => Align::Center,
        (Align::Auto, ParaKind::Screen(Screen::Transition)) if !rtl => Align::Right,
        (Align::Auto, ParaKind::Screen(Screen::Transition)) => Align::Left,
        (Align::Auto, _) if rtl => Align::Right,
        (Align::Auto, _) => Align::Left,
        (align, _) => align,
    };
    let flush = align == if rtl { Align::Right } else { Align::Left };
    let indent =
        if look.indent && flush && kind == ParaKind::Body { look.indent(&para.text, first) } else { 0.0 };
    let room = look.width - left - right;

    let mut breaks = vec![0];
    let mut chance = 0;
    let mut start = 0;
    for i in 1..chars.len() {
        if can_break(if i > 1 { chars[i - 2] } else { ' ' }, chars[i - 1], chars[i]) {
            chance = i;
        }
        let room = if start == 0 { room - indent } else { room };
        if !is_space(chars[i]) && x[i + 1] - x[start] > room {
            start = if chance > start { chance } else { i };
            breaks.push(start);
        }
    }
    breaks.push(chars.len());

    let strips: Vec<Strip> = breaks
        .windows(2)
        .enumerate()
        .map(|(n, w)| {
            let (s, e) = (w[0], w[1]);
            let last = n + 2 == breaks.len();
            let indent = if n == 0 { indent } else { 0.0 };
            let mut t = e;
            while t > s && is_space(chars[t - 1]) {
                t -= 1;
            }
            let free = room - indent - (x[t] - x[s]);
            let gaps =
                (s..t).filter(|i| can_stretch(chars[*i], if i + 1 < t { chars[i + 1] } else { ' ' })).count();
            let stretch = free / gaps.max(1) as f32;
            let justify = look.justify
                && !last
                && gaps > 0
                && para.align == Align::Auto
                && matches!(kind, ParaKind::Body | ParaKind::Quote)
                // Better a ragged line than one with holes in it.
                && stretch < look.size;
            let aside = match align {
                _ if justify => 0.0,
                Align::Center => free * 0.5,
                Align::Right => free,
                Align::Auto | Align::Left => 0.0,
            };
            Strip {
                chars: s..e,
                inner: t,
                y: top + n as f32 * line_height,
                left: left + if rtl { 0.0 } else { indent } + aside,
                stretch: if justify { stretch } else { 0.0 },
            }
        })
        .collect();

    let height = top + strips.len() as f32 * line_height;
    let mut row = shaped.row.take();
    let bytes: Vec<usize> = para.text.char_indices().map(|(i, _)| i).chain([para.text.len()]).collect();
    let set = Setting { look, shaped: &shaped, bytes, base: look.baseline(kind), rtl };
    let lines = strips.iter().map(|s| set.line(s, row.as_mut())).collect();

    let runs = shaped.runs;
    let galley = shaped.galley.zip(row).map(|(galley, mut row)| {
        // Only coloured glyphs are looked at again when painting.
        if !row.glyphs.iter().any(|g| g.is_color) {
            row.glyphs = vec![];
        }
        row.size = vec2(look.width, height);
        row.visuals.mesh_bounds = row.visuals.mesh.calc_bounds();
        let mut galley = (*galley).clone();
        mirror::done(Arc::make_mut(&mut galley.job));
        galley.rect = Rect::from_min_size(pos2(0.0, 0.0), row.size);
        galley.mesh_bounds = row.visuals.mesh_bounds;
        let mesh = &row.visuals.mesh;
        (galley.num_vertices, galley.num_indices) = (mesh.vertices.len(), mesh.indices.len());
        galley.rows = vec![PlacedRow { pos: pos2(0.0, 0.0), row: Arc::new(row), ends_with_newline: false }];
        Arc::new(galley)
    });
    let (turned, width) = (look.turned, look.width);
    Laid { para: para.clone(), galley, lines, image, grid, runs, rtl, turned, width, line_height, height }
}

/// Brings the letters from the endless line to their places.
struct Setting<'a> {
    look: &'a Look,
    shaped: &'a Shaped,
    bytes: Vec<usize>,
    base: f32,
    rtl: bool,
}

impl Setting<'_> {
    fn line(&self, strip: &Strip, row: Option<&mut Row>) -> Line {
        if self.shaped.mixed.is_some() { self.mixed(strip, row) } else { self.plain(strip, row) }
    }
    /// What is added behind a character of a justified line.
    fn stretch(&self, strip: &Strip, i: usize) -> f32 {
        let chars = &self.shaped.chars;
        if strip.stretch == 0.0 || i >= strip.inner {
            return 0.0;
        }
        let next = if i + 1 < strip.inner { chars[i + 1] } else { ' ' };
        if can_stretch(chars[i], next) { strip.stretch } else { 0.0 }
    }

    fn plain(&self, strip: &Strip, mut row: Option<&mut Row>) -> Line {
        let (look, Shaped { x, own, starts, .. }) = (self.look, self.shaped);
        let mut stops = Vec::with_capacity(strip.chars.len() + 1);
        let mut from = strip.left - x[strip.chars.start];
        for i in strip.chars.clone() {
            let dx = look.px(from);
            if starts[i] {
                stops.push((self.bytes[i], (x[i] + dx).min(look.width)));
            }
            if let Some(row) = &mut row {
                self.put(row, own[i].clone(), dx, strip.y, false);
            }
            from += self.stretch(strip, i);
        }
        let end = strip.chars.end;
        stops.push((self.bytes[end], (x[end] + look.px(from)).min(look.width)));
        Line { y: strip.y, stops, cells: vec![] }
    }

    /// A line in which not every character stands to the right of the one before it.
    fn mixed(&self, strip: &Strip, mut row: Option<&mut Row>) -> Line {
        let Shaped { x, own, starts, chars, mixed: Some(mixed), .. } = self.shaped else {
            return self.plain(strip, row);
        };
        let Range { start: s, end: e } = strip.chars;
        let mut at = strip.left;
        if self.rtl {
            // The spaces at the end of the line are at its left.
            at -= x[e] - x[strip.inner];
        }
        let mut cells = Vec::with_capacity(e - s);
        let (mut near, mut dx) = (f32::NAN, 0.0);
        let mut done = usize::MAX;
        for i in bidi::order(&chars[s..e], &mixed.levels[s..e], self.rtl).into_iter().map(|i| i + s) {
            // Characters that share glyphs are side by side; the left one comes first.
            let of = mixed.owner[i];
            if let Some(row) = row.as_mut().filter(|_| of != done && of >= s) {
                done = of;
                // Letters that are joined move by the same number of pixels.
                let want = at - mixed.place[of];
                if near.is_nan() || (want - near).abs() > 0.02 {
                    (near, dx) = (want, self.look.px(want));
                }
                let up = if chars[of] == NOTE { self.look.px(self.look.size * 0.36) } else { 0.0 };
                self.put(row, own[of].clone(), dx, strip.y - up, mixed.leans[of]);
            }
            let wide = x[i + 1] - x[i] + self.stretch(strip, i);
            if starts[i] {
                let end = (i + 1..e).find(|j| starts[*j]).unwrap_or(e);
                cells.push(Cell {
                    bytes: self.bytes[i]..self.bytes[end],
                    left: at,
                    right: at + wide,
                    rtl: mixed.levels[i].is_rtl(),
                });
            }
            at += wide;
        }
        let ends = if self.rtl { strip.left - (x[e] - x[strip.inner]) } else { at };
        let mut stops: Vec<_> =
            cells.iter().map(|c| (c.bytes.start, if c.rtl { c.right } else { c.left })).collect();
        stops.sort_unstable_by_key(|s| s.0);
        stops.push((self.bytes[e], ends.clamp(0.0, self.look.width)));
        Line { y: strip.y, stops, cells }
    }

    /// Moves glyphs from the endless line to their line.
    fn put(&self, row: &mut Row, glyphs: Range<usize>, dx: f32, y: f32, leans: bool) {
        let look = self.look;
        for g in &row.glyphs[glyphs] {
            if g.uv_rect.is_nothing() {
                continue;
            }
            let v = g.first_vertex as usize;
            let corners = &mut row.visuals.mesh.vertices[v..v + 4];
            // Letters slanted by egui lean over the next word without this.
            let slanted = corners[0].pos.x > corners[2].pos.x;
            let back = if slanted { look.px(look.size * 0.08) } else { 0.0 };
            let by = vec2(dx - back, y + look.px(self.base - g.pos.y));
            for corner in corners {
                if leans {
                    corner.pos.x += (g.pos.y - corner.pos.y) * LEAN;
                }
                corner.pos += by;
            }
        }
    }
}
