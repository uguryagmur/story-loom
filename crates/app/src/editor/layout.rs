//! One paragraph set in lines.
//!
//! egui shapes the paragraph as one long line; the lines are broken here, because egui's own
//! wrapping loses the first-line indent of justified text and never breaks after a dash.

use super::Layout;
use crate::{
    prefs::EditorPrefs,
    theme::{Theme, serif, serif_italic},
};
use eframe::egui::{
    Context, FontFamily, FontId, Galley, Rect, Vec2,
    epaint::text::{LayoutJob, PlacedRow, TextFormat, VariationCoords},
    pos2, vec2,
};
use loom_core::{Align, Format, Language, Para, ParaKind, Style, Text, lang};
use std::{ops::Range, sync::Arc};

/// Everything that decides how text is set. A change means setting it again.
#[derive(Clone, Copy, PartialEq)]
pub struct Look {
    pub theme: Theme,
    pub notes: bool,
    serif: bool,
    size: f32,
    line: f32,
    /// Width of the text column.
    pub width: f32,
    pub indent: bool,
    justify: bool,
    lang: Language,
    ppp: f32,
}

impl Look {
    pub fn new(layout: Layout, p: &EditorPrefs, theme: Theme, lang: Language, width: f32, ppp: f32) -> Self {
        let notes = layout == Layout::Notes;
        let (size, height) =
            if notes { (14.0, 1.5) } else { (p.size.clamp(8.0, 60.0), p.line_height.clamp(1.0, 3.0)) };
        let mut look = Self {
            theme,
            notes,
            serif: p.serif && !notes,
            size,
            line: 0.0,
            width: 0.0,
            indent: p.indent && !notes,
            justify: p.justify && !notes,
            lang,
            ppp,
        };
        look.line = look.px(size * height);
        look.width = look.px(width.max(size * 4.0));
        look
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
            ParaKind::Image(_) => 0.82,
            _ => 1.0,
        };
        self.size * factor
    }
    /// Height of one line.
    pub fn line(&self, kind: ParaKind) -> f32 {
        match kind {
            ParaKind::Heading(_) => self.px(self.size(kind) * 1.35),
            ParaKind::Image(_) => self.px(self.line * 0.86),
            _ => self.line,
        }
    }
    /// Free space left and right of the lines.
    fn insets(&self, kind: ParaKind) -> (f32, f32) {
        match kind {
            ParaKind::Quote => (self.px(self.size * 1.9), self.px(self.size * 1.9)),
            ParaKind::Bullet | ParaKind::Numbered => (self.px(self.size * 1.8), 0.0),
            _ => (0.0, 0.0),
        }
    }
    /// Baseline below the top of a line.
    pub fn baseline(&self, kind: ParaKind) -> f32 {
        self.px(self.line(kind) * 0.5 + self.size(kind) * 0.34)
    }

    /// Font and colour for one stretch of text.
    pub fn format(&self, kind: ParaKind, style: Style) -> TextFormat {
        let t = &self.theme;
        let caption = matches!(kind, ParaKind::Image(_));
        let (plain, bold) =
            if matches!(kind, ParaKind::Heading(_)) { (620.0, 800.0) } else { (400.0, 700.0) };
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
                () if self.notes => t.text,
                () => t.ink,
            },
            italics: italic && !self.serif,
            coords: VariationCoords::new([(b"wght", if style.has(Style::BOLD) { bold } else { plain })]),
            ..TextFormat::default()
        }
    }

    fn append(&self, job: &mut LayoutJob, kind: ParaKind, text: &str, format: Format) {
        let normal = self.format(kind, format.style);
        if !format.style.has(Style::SMALL_CAPS) {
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

    /// A guess at the height of the lines of a paragraph that was not set yet.
    pub fn estimate(&self, para: &Para) -> f32 {
        let (l, r) = self.insets(para.kind);
        let per_line = ((self.width - l - r) / (self.size(para.kind) * 0.485)).max(1.0);
        let lines = (para.text.chars().count() as f32 / per_line).ceil().max(1.0);
        let image = if matches!(para.kind, ParaKind::Image(_)) { self.width * 0.6 } else { 0.0 };
        lines * self.line(para.kind) + image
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

pub struct Line {
    pub y: f32,
    /// Where the cursor can stand: byte in the paragraph and x. The last one is the end of
    /// the line, which for a wrapped line is also the start of the next.
    pub stops: Vec<(usize, f32)>,
}

impl Line {
    pub fn start(&self) -> usize {
        self.stops[0].0
    }
    fn end(&self) -> usize {
        self.stops[self.stops.len() - 1].0
    }
    fn x(&self, byte: usize) -> f32 {
        let i = self.stops.partition_point(|s| s.0 <= byte);
        self.stops[i.saturating_sub(1)].1
    }
}

/// A paragraph ready to paint. All positions are relative to its top left corner.
pub struct Laid {
    /// The paragraph as shown: with the text of an input method that is not final yet.
    pub para: Arc<Para>,
    pub galley: Option<Arc<Galley>>,
    pub lines: Vec<Line>,
    pub image: Option<Rect>,
    pub line_height: f32,
    pub height: f32,
}

impl Laid {
    /// Line and x of the cursor. `before` chooses the end of a wrapped line instead of the
    /// start of the next one.
    pub fn caret(&self, byte: usize, before: bool) -> (usize, f32) {
        let mut i = self.lines.partition_point(|l| l.start() <= byte).saturating_sub(1);
        if before && i > 0 && self.lines[i].start() == byte {
            i -= 1;
        }
        (i, self.lines[i].x(byte))
    }
    /// The nearest place for the cursor in a line, and whether it is the end of a wrapped line.
    pub fn hit(&self, line: usize, x: f32) -> (usize, bool) {
        let line = line.min(self.lines.len() - 1);
        let stops = &self.lines[line].stops;
        let near = |a: &(usize, f32), b: &(usize, f32)| (a.1 - x).abs().total_cmp(&(b.1 - x).abs());
        let byte = stops.iter().min_by(|a, b| near(a, b)).map_or(0, |s| s.0);
        self.settle(line, byte)
    }
    pub fn line_end(&self, line: usize) -> (usize, bool) {
        self.settle(line, self.lines[line].end())
    }
    /// The end of a wrapped line is in front of the space that was swallowed there.
    fn settle(&self, line: usize, byte: usize) -> (usize, bool) {
        let l = &self.lines[line];
        if line + 1 == self.lines.len() || byte != l.end() {
            return (byte, false);
        }
        match self.para.text[l.start()..byte].chars().next_back() {
            Some(c) if c.is_whitespace() && l.stops.len() > 2 => (byte - c.len_utf8(), false),
            _ => (byte, true),
        }
    }
    pub fn line_at(&self, y: f32) -> usize {
        self.lines.partition_point(|l| l.y <= y).saturating_sub(1)
    }
    /// The parts of a byte range in each line: line, left and right.
    pub fn spans(&self, range: Range<usize>) -> impl Iterator<Item = (&Line, f32, f32)> {
        self.lines.iter().filter_map(move |l| {
            let (a, b) = (range.start.max(l.start()), range.end.min(l.end()));
            (a < b).then(|| (l, l.x(a), l.x(b)))
        })
    }
    /// Like [`Laid::spans`] without the spaces swallowed at the end of a wrapped line.
    pub fn words(&self, range: Range<usize>) -> impl Iterator<Item = (&Line, f32, f32)> {
        let last = self.lines.len() - 1;
        self.lines.iter().enumerate().filter_map(move |(i, l)| {
            let line = &self.para.text[l.start()..l.end()];
            let end = if i == last { l.end() } else { l.start() + line.trim_end().len() };
            let (a, b) = (range.start.max(l.start()), range.end.min(end));
            (a < b).then(|| (l, l.x(a), l.x(b)))
        })
    }
}

fn is_wide(c: char) -> bool {
    matches!(c, '\u{2E80}'..='\u{9FFF}' | '\u{AC00}'..='\u{D7AF}' | '\u{F900}'..='\u{FAFF}' | '\u{FF00}'..='\u{FF60}')
}
fn is_space(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\u{A0}' | '\u{202F}' | '\u{2007}')
}
/// Whether a line may end between two characters.
fn can_break(before: char, a: char, b: char) -> bool {
    let opens = b.is_alphanumeric() || matches!(b, '“' | '‘' | '"' | '(');
    match a {
        _ if is_space(b) => false,
        _ if is_space(a) => true,
        '-' | '–' | '/' => before.is_alphabetic() && b.is_alphabetic(),
        '—' | '…' => opens && !is_space(before),
        _ => (is_wide(a) && (is_wide(b) || opens)) || (is_wide(b) && a.is_alphanumeric()),
    }
}

/// For each character whether the cursor may stand before it.
fn cluster_starts(para: &Arc<Para>) -> Vec<bool> {
    let simple = |c: char| c < '\u{300}' || matches!(c, '\u{2010}'..='\u{2027}' | '\u{1E00}'..='\u{1EFF}');
    if para.text.chars().all(simple) {
        return vec![true; para.text.chars().count()];
    }
    let text = Text::from(vec![para.clone()]);
    let mut at = text.start();
    para.text
        .char_indices()
        .map(|(i, _)| {
            while at.byte < i {
                at = text.next(at);
            }
            at.byte == i
        })
        .collect()
}

/// Sets a paragraph. `first` is the first one after a heading or break, which has no indent.
pub fn lay(ctx: &Context, look: &Look, para: &Arc<Para>, first: bool, image: Option<Vec2>) -> Laid {
    let kind = para.kind;
    let line_height = look.line(kind);
    let image = image.map(|size| {
        let size = vec2(look.px(size.x), look.px(size.y));
        Rect::from_min_size(pos2(look.px((look.width - size.x) * 0.5), 0.0), size)
    });
    let top = image.map_or(0.0, |r| r.bottom() + look.px(look.size * 0.4));
    if kind == ParaKind::SceneBreak {
        let line = Line { y: 0.0, stops: vec![(0, look.px(look.width * 0.5 - look.size * 2.4))] };
        return Laid {
            para: para.clone(),
            galley: None,
            lines: vec![line],
            image,
            line_height,
            height: line_height,
        };
    }

    let mut job = LayoutJob { break_on_newline: false, ..LayoutJob::default() };
    job.wrap.max_width = f32::INFINITY;
    for (range, format) in para.segments() {
        look.append(&mut job, kind, &para.text[range], format);
    }
    let galley = (!para.text.is_empty()).then(|| ctx.fonts_mut(|f| f.layout_job(job)));
    let chars: Vec<char> = galley.iter().flat_map(|g| g.job.text.chars()).collect();
    let mut row = galley.as_ref().map(|g| (*g.rows[0].row).clone());

    // The glyphs of each character. There can be more glyphs than characters, but never fewer.
    let glyphs = row.as_ref().map_or(&[][..], |r| &r.glyphs);
    let mut own = Vec::with_capacity(chars.len() + 1);
    let mut g = 0;
    for (i, c) in chars.iter().enumerate() {
        own.push(g);
        g = (g + 1).min(glyphs.len());
        let next = chars.get(i + 1);
        while g < glyphs.len() && next.is_none_or(|n| glyphs[g].chr != *n && glyphs[g].chr == *c) {
            g += 1;
        }
    }
    own.push(g);
    let end = glyphs.last().map_or(0.0, |g| g.max_x());
    let mut x: Vec<f32> = own.iter().map(|g| glyphs.get(*g).map_or(end, |g| g.pos.x)).collect();
    // The cursor can stand inside a ligature.
    let mut i = 0;
    while i < chars.len() {
        let joined = |j: usize| {
            j < chars.len()
                && chars[j].is_alphabetic()
                && glyphs.get(own[j]).is_some_and(|g| g.advance_width == 0.0)
        };
        let mut j = i + 1;
        while joined(j) {
            j += 1;
        }
        let (from, step) = (x[i], (x[j] - x[i]) / (j - i) as f32);
        for (k, x) in x[i..j].iter_mut().enumerate() {
            *x = from + step * k as f32;
        }
        i = j;
    }

    let (left, right) = look.insets(kind);
    let align = match (para.align, kind) {
        (Align::Auto, ParaKind::Image(_)) => Align::Center,
        (align, _) => align,
    };
    let flush = matches!(align, Align::Auto | Align::Left);
    let indent =
        if look.indent && !first && flush && kind == ParaKind::Body { look.px(look.size * 1.4) } else { 0.0 };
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

    let starts = cluster_starts(para);
    let bytes: Vec<usize> = para.text.char_indices().map(|(i, _)| i).chain([para.text.len()]).collect();
    let base = look.baseline(kind);
    let mut lines = Vec::with_capacity(breaks.len() - 1);
    for (n, w) in breaks.windows(2).enumerate() {
        let (s, e) = (w[0], w[1]);
        let last = n + 2 == breaks.len();
        let y = top + n as f32 * line_height;
        let indent = if n == 0 { indent } else { 0.0 };
        let mut t = e;
        while t > s && is_space(chars[t - 1]) {
            t -= 1;
        }
        let free = room - indent - (x[t] - x[s]);
        let from = left
            + indent
            + match align {
                Align::Center => free * 0.5,
                Align::Right => free,
                Align::Auto | Align::Left => 0.0,
            };
        let gaps = chars[s..t].iter().filter(|c| **c == ' ').count();
        let stretch = free / gaps.max(1) as f32;
        let justify = look.justify
            && !last
            && gaps > 0
            && para.align == Align::Auto
            && matches!(kind, ParaKind::Body | ParaKind::Quote)
            // Better a ragged line than one with holes in it.
            && stretch < look.size;
        let mut stops = Vec::with_capacity(e - s + 1);
        let mut passed = 0.0;
        for i in s..e {
            let dx = look.px(from - x[s] + if justify { passed * stretch } else { 0.0 });
            if starts[i] {
                stops.push((bytes[i], (x[i] + dx).min(look.width)));
            }
            if chars[i] == ' ' && i < t {
                passed += 1.0;
            }
            if let Some(row) = &mut row {
                for g in &row.glyphs[own[i]..own[i + 1]] {
                    if !g.uv_rect.is_nothing() {
                        let v = g.first_vertex as usize;
                        let corners = &mut row.visuals.mesh.vertices[v..v + 4];
                        // Letters slanted by egui lean over the next word without this.
                        let slanted = corners[0].pos.x > corners[2].pos.x;
                        let back = if slanted { look.px(look.size * 0.08) } else { 0.0 };
                        let by = vec2(dx - back, y + look.px(base - g.pos.y));
                        corners.iter_mut().for_each(|v| v.pos += by);
                    }
                }
            }
        }
        let dx = look.px(from - x[s] + if justify { passed * stretch } else { 0.0 });
        let stop = (bytes[e], (x[e] + dx).min(look.width));
        stops.push(stop);
        lines.push(Line { y, stops });
    }

    let height = top + lines.len() as f32 * line_height;
    let galley = galley.zip(row).map(|(galley, mut row)| {
        // Only coloured glyphs are looked at again when painting.
        if !row.glyphs.iter().any(|g| g.is_color) {
            row.glyphs = vec![];
        }
        row.size = vec2(look.width, height);
        row.visuals.mesh_bounds = row.visuals.mesh.calc_bounds();
        let mut galley = (*galley).clone();
        galley.rect = Rect::from_min_size(pos2(0.0, 0.0), row.size);
        galley.mesh_bounds = row.visuals.mesh_bounds;
        galley.rows = vec![PlacedRow { pos: pos2(0.0, 0.0), row: Arc::new(row), ends_with_newline: false }];
        Arc::new(galley)
    });
    Laid { para: para.clone(), galley, lines, image, line_height, height }
}
