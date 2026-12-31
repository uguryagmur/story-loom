//! Brings laid out text into the order in which it is read.
//!
//! egui breaks the lines and shapes each Arabic word, but puts the words from left to right. A
//! word is one stretch of glyphs, the last letter first, followed by empty ones.

use crate::{bidi, icons};
use eframe::egui::{
    Align, Context, Rect,
    epaint::{
        Mesh, TextShape,
        text::{Galley, LayoutJob, Row, TextFormat},
    },
    pos2, vec2,
};
use std::{collections::HashMap, sync::Arc};
use unicode_bidi::Level;

/// Icons that show a way or the side of something, which is the other one in a mirrored window.
const DIRECTED: &[&str] = &[
    icons::ARROW_LEFT,
    icons::ARROW_RIGHT,
    icons::CHART_GANTT,
    icons::CHEVRON_LEFT,
    icons::CHEVRON_RIGHT,
    icons::CHEVRONS_LEFT,
    icons::CHEVRONS_RIGHT,
    icons::EXTERNAL_LINK,
    icons::LIST,
    icons::LOG_OUT,
    icons::PANEL_LEFT,
    icons::PANEL_RIGHT,
    icons::PLAY,
    icons::REDO_2,
    icons::SKIP_BACK,
    icons::SKIP_FORWARD,
    icons::TEXT_ALIGN_END,
    icons::TEXT_ALIGN_START,
    icons::TRENDING_UP,
    icons::UNDO_2,
];

/// No text is cut with this sign, so it can be a mark.
const DONE: char = '\u{FFFF}';

/// Marks a text whose letters stand in their places already, so that it is only moved.
pub fn done(job: &mut LayoutJob) {
    job.wrap.overflow_character = Some(DONE);
}
fn is_done(galley: &Galley) -> bool {
    galley.job.wrap.overflow_character == Some(DONE)
}

/// The texts of the last frame. A text is set once, as long as it is shown.
#[derive(Default)]
pub struct Letters {
    pub(super) made: HashMap<(usize, bool), Made>,
}
pub(super) struct Made {
    /// Holds the place in memory, which is the key.
    from: Arc<Galley>,
    set: Arc<Galley>,
    used: bool,
}

impl Letters {
    /// For a window from left to right: only what has Arabic in it changes.
    pub fn set(&mut self, ctx: &Context, text: &mut TextShape) {
        let words = &text.galley.job.text;
        if !words.is_ascii() && bidi::has_rtl(words) && !is_done(&text.galley) {
            self.put(ctx, text, false);
        }
    }
    /// For a mirrored window: lines stand at the other side as well.
    pub fn turn(&mut self, ctx: &Context, text: &mut TextShape) {
        if !is_done(&text.galley) {
            self.put(ctx, text, true);
        }
    }
    fn put(&mut self, ctx: &Context, text: &mut TextShape, turned: bool) {
        let made = self.made.entry((Arc::as_ptr(&text.galley) as usize, turned)).or_insert_with(|| {
            let whole = uncut(ctx, &text.galley);
            Made {
                from: text.galley.clone(),
                set: Arc::new(set(&whole, text.galley.rect, turned)),
                used: true,
            }
        });
        debug_assert!(Arc::ptr_eq(&made.from, &text.galley));
        made.used = true;
        text.galley = made.set.clone();
    }
    pub fn forget_unused(&mut self) {
        self.made.retain(|_, m| std::mem::take(&mut m.used));
    }
}

/// A text of a page, which looks the same in both windows. If the page goes from right to left, so
/// do its lines.
pub fn on_page(galley: Arc<Galley>, rtl: bool) -> Arc<Galley> {
    let mut out = if rtl || bidi::has_rtl(&galley.job.text) {
        set(&galley, galley.rect, rtl)
    } else {
        Arc::unwrap_or_clone(galley)
    };
    done(Arc::make_mut(&mut out.job));
    Arc::new(out)
}
/// How many characters of the text stand in the first rows.
pub fn chars_in(galley: &Galley, rows: usize) -> usize {
    let written = Written::new(&galley.job);
    let (places, _) = written.places(galley);
    let mut last = places
        .iter()
        .zip(&galley.rows)
        .take(rows)
        .filter_map(|(p, row)| Some(p.iter().max()? + 1 + usize::from(row.ends_with_newline)));
    last.next_back().unwrap_or(0)
}

/// The text of a galley, one entry for each character that has glyphs.
struct Written<'a> {
    job: &'a LayoutJob,
    chars: Vec<char>,
    /// Which section a character belongs to: egui shapes each by itself.
    sections: Vec<usize>,
}

impl<'a> Written<'a> {
    fn new(job: &'a LayoutJob) -> Self {
        let mut n = 0;
        let sections = job.text.char_indices().map(|(at, _)| {
            while n + 1 < job.sections.len() && at >= job.sections[n].byte_range.end.0 {
                n += 1;
            }
            n
        });
        let sections = sections.collect();
        Self { job, chars: job.text.chars().collect(), sections }
    }
    /// The end of the Arabic word that begins at a character: of what is shaped at once.
    fn word(&self, at: usize) -> usize {
        let same = |i: usize| {
            self.sections[i] == self.sections[at]
                && (bidi::is_arabic(self.chars[i])
                    || i > at && matches!(self.chars[i], '\u{200C}' | '\u{200D}'))
        };
        (at..self.chars.len()).find(|i| !same(*i)).unwrap_or(self.chars.len())
    }
    fn format(&self, at: usize) -> &TextFormat {
        &self.job.sections[self.sections[at]].format
    }

    /// Which character each glyph of all rows belongs to, and the first character of a word whose
    /// end does not fit in and is cut off.
    fn places(&self, galley: &Galley) -> (Vec<Vec<usize>>, Option<usize>) {
        let last = self.chars.len().saturating_sub(1);
        // The first character of the word, the one of the last glyph, whether another can follow
        // that belongs to it as well, and how many empty glyphs are to come.
        enum In {
            Text,
            Word { from: usize, end: usize, at: usize, open: bool },
            Rest { end: usize, left: usize },
        }
        let mut state = In::Text;
        let (mut next, mut cluster) = (0, 0);
        let mut out = Vec::with_capacity(galley.rows.len());
        for (n, row) in galley.rows.iter().enumerate() {
            let sign = (galley.elided && n + 1 == galley.rows.len()).then(|| row.row.glyphs.len() - 1);
            let mut places = Vec::with_capacity(row.row.glyphs.len());
            for (g, glyph) in row.row.glyphs.iter().enumerate() {
                if let In::Rest { left: 0, end } = state {
                    (state, next) = (In::Text, end);
                }
                if matches!(state, In::Text) && next <= last && bidi::is_arabic(self.chars[next]) {
                    let end = self.word(next);
                    state = In::Word { from: next, end, at: end, open: false };
                    cluster = 0;
                }
                match &mut state {
                    // It says that the text goes on, and is no letter of the word.
                    In::Word { from, .. } if sign == Some(g) => places.push(*from),
                    In::Text => {
                        places.push(next.min(last));
                        next += 1;
                    }
                    In::Word { from, end, at, open } => {
                        if !(*open && glyph.chr == self.chars[*at]) {
                            *at = (*from..*at).rev().find(|i| self.chars[*i] == glyph.chr).unwrap_or(*from);
                            cluster = 0;
                        }
                        cluster += 1;
                        // Dots and signs come before the letter that carries them.
                        *open = glyph.advance_width == 0.0;
                        places.push(*at);
                        if *at == *from && !*open {
                            state = In::Rest { end: *end, left: (*end - *from).saturating_sub(cluster) };
                        }
                    }
                    In::Rest { end, left } => {
                        places.push(*end - 1);
                        *left -= 1;
                    }
                }
            }
            if let In::Rest { left: 0, end } = state {
                (state, next) = (In::Text, end);
            }
            if row.ends_with_newline && matches!(state, In::Text) {
                next += 1;
            }
            out.push(places);
        }
        let cut = match state {
            In::Word { from, .. } => Some(from),
            _ => None,
        };
        (out, cut)
    }
}

/// egui cuts a text that is too long at the end of its glyphs. For an Arabic word this is its
/// beginning, so such a text is laid out again with as many letters as there is room for.
fn uncut(ctx: &Context, galley: &Arc<Galley>) -> Arc<Galley> {
    let job = &galley.job;
    let Some(sign) = job.wrap.overflow_character.filter(|_| galley.elided) else { return galley.clone() };
    let written = Written::new(job);
    let (_, Some(from)) = written.places(galley) else { return galley.clone() };
    let end = written.word(from).min(from + galley.rows.last().map_or(0, |r| r.row.glyphs.len()));
    let starts: Vec<usize> = job.text.char_indices().map(|(at, _)| at).collect();
    for cut in (0..end).rev() {
        let mut job = (**job).clone();
        job.text.truncate(starts[cut]);
        while job.text.ends_with(' ') {
            job.text.pop();
        }
        job.text.push(sign);
        let keep = written.sections[cut] + 1;
        job.sections.truncate(keep);
        if let Some(section) = job.sections.last_mut() {
            section.byte_range.end = job.text.len().into();
        }
        let shorter = ctx.fonts_mut(|f| f.layout_job(job));
        if !shorter.elided {
            // Its letters may be new and reach the screen with the next frame.
            ctx.request_repaint();
            return shorter;
        }
    }
    galley.clone()
}

/// Characters for which a pair of the other direction is drawn.
fn turns_round(c: char) -> bool {
    bidi::has_pair(c) || matches!(c, '→' | '←')
}
fn is_icon(c: char) -> bool {
    matches!(c, '\u{E000}'..='\u{F8FF}')
}

/// The levels of all characters, and whether the paragraph of each goes from right to left.
fn levels(text: &str, turned: bool) -> (Vec<Level>, Vec<bool>) {
    let chars: Vec<char> = text.chars().collect();
    let next = |i: usize| chars.get(i + 1).copied().unwrap_or(' ');
    let before = |i: usize| if i > 0 { chars[i - 1] } else { ' ' };
    let plain = |(i, c): (usize, &char)| match *c {
        // No letter, although Unicode takes it for one.
        c if is_icon(c) => '\u{FFFC}',
        '·' => '\t',
        // The sign of a number stays in front of it.
        '+' | '-' | '−' if next(i).is_ascii_digit() && before(i).is_whitespace() => '0',
        c => c,
    };
    let plain: String = chars.iter().enumerate().map(plain).collect();
    let (mut levels, mut sides) = (vec![], vec![]);
    for para in plain.split_inclusive('\n') {
        let rtl = if para.contains(['\u{FFFC}', '\t']) {
            // Parts the app has put together stand like all others of the window.
            turned
        } else {
            turned && bidi::has_rtl(para) || bidi::is_rtl(para, turned)
        };
        let by_byte = bidi::levels(para, rtl);
        let from = levels.len();
        levels.extend(para.char_indices().map(|(at, _)| by_byte[at]));
        // What a dot separates follows each other in the direction of the line.
        let base = if rtl { Level::rtl() } else { Level::ltr() };
        let para: Vec<char> = para.chars().collect();
        for dot in (0..para.len()).filter(|i| para[*i] == '\t') {
            let gap = |i: &usize| para[*i].is_whitespace();
            let gaps = (0..dot).rev().take_while(gap).chain((dot..para.len()).take_while(gap));
            gaps.for_each(|i| levels[from + i] = base);
        }
        sides.resize(levels.len(), rtl);
    }
    (levels, sides)
}

/// `rect` is where the lines stand, which may be wider than a text that was made shorter.
fn set(galley: &Galley, rect: Rect, turned: bool) -> Galley {
    let written = Written::new(&galley.job);
    let (places, _) = written.places(galley);
    let mut text = galley.job.text.clone();
    if galley.elided
        && let Some(sign) = galley.job.wrap.overflow_character
    {
        // The sign stands for the last character that is there.
        let shown = places.iter().map(Vec::len).sum::<usize>();
        let last = places.last().and_then(|p| p.last()).copied().unwrap_or(0);
        if shown > 0 {
            text = written.chars[..last].iter().chain([&sign]).collect();
        }
    }
    let (levels, sides) = levels(&text, turned);
    let mut out = galley.clone();
    out.rect = rect;
    let paragraphs = out.rows.len() > 1;
    let (mut vertices, mut indices) = (0, 0);
    let mut bounds = Rect::NOTHING;
    for (placed, places) in out.rows.iter_mut().zip(&places) {
        if let Some(first) = places.first() {
            let rtl = sides.get(*first).copied().unwrap_or(false);
            let row = Arc::make_mut(&mut placed.row);
            let (left, right) = set_row(row, &written, places, &levels, rtl, turned);
            if turned || rtl && paragraphs && galley.job.halign == Align::Min {
                placed.pos.x = rect.left() + rect.right() - placed.pos.x - left - right;
            }
        }
        vertices += placed.row.visuals.mesh.vertices.len();
        indices += placed.row.visuals.mesh.indices.len();
        bounds |= placed.row.visuals.mesh_bounds.translate(placed.pos.to_vec2());
    }
    out.mesh_bounds = bounds;
    (out.num_vertices, out.num_indices) = (vertices, indices);
    out
}

/// Puts the glyphs of one row into order and gives where they begin and end, without the spaces
/// at the end of the line.
fn set_row(
    row: &mut Row,
    written: &Written,
    places: &[usize],
    levels: &[Level],
    rtl: bool,
    turned: bool,
) -> (f32, f32) {
    let glyphs = &row.glyphs;
    let count = glyphs.len();
    let level = |g: usize| levels.get(places[g]).copied().unwrap_or(Level::ltr());

    // Where each glyph begins and how wide it is; one without width goes with a neighbour.
    let bases: Vec<usize> = (0..count).filter(|g| glyphs[*g].advance_width > 0.0).collect();
    let (Some(first), Some(last)) = (bases.first(), bases.last()) else { return (0.0, row.size.x) };
    let mut wide = vec![0.0; count];
    for pair in bases.windows(2) {
        wide[pair[0]] = glyphs[pair[1]].pos.x - glyphs[pair[0]].pos.x;
    }
    wide[*last] = glyphs[*last].advance_width;
    let start = glyphs[*first].pos.x;
    let end = bases.iter().rev().find(|g| !glyphs[**g].chr.is_whitespace()).map_or(count, |g| g + 1);
    let stop = bases.iter().rev().find(|g| **g < end).map_or(start, |g| glyphs[*g].pos.x + wide[*g]);

    // In the order of writing: a word that egui has turned is turned back.
    let mut logical: Vec<usize> = (0..end).collect();
    let mut from = 0;
    while from < end {
        let word = |g: usize| bidi::is_arabic(written.chars[places[g]]);
        if !word(from) {
            from += 1;
            continue;
        }
        let of = written.word(
            places[from..end]
                .iter()
                .copied()
                .take_while(|p| bidi::is_arabic(written.chars[*p]))
                .min()
                .unwrap_or(0),
        );
        let to = (from..end).find(|g| !word(*g) || places[*g] >= of).unwrap_or(end);
        logical[from..to].reverse();
        from = to.max(from + 1);
    }
    let chars: Vec<char> = logical.iter().map(|g| glyphs[*g].chr).collect();
    let row_levels: Vec<Level> = logical.iter().map(|g| level(*g)).collect();
    let seen: Vec<usize> = bidi::order(&chars, &row_levels, rtl).into_iter().map(|i| logical[i]).collect();

    let flips = |g: usize| {
        let c = glyphs[g].chr;
        level(g).is_rtl() && turns_round(c)
            || turned && is_icon(c) && DIRECTED.iter().any(|icon| icon.starts_with(c))
    };
    if seen.iter().enumerate().all(|(i, g)| i == *g && !flips(*g)) {
        return (start, stop);
    }

    // How far each one moves.
    let mut moves = vec![0.0; count];
    let mut x = start;
    for g in seen.iter().filter(|g| glyphs[**g].advance_width > 0.0) {
        moves[*g] = x - glyphs[*g].pos.x;
        x += wide[*g];
    }
    for g in 0..end {
        if glyphs[g].advance_width == 0.0 {
            let after = bases.iter().find(|b| **b > g);
            let before = bases.iter().rev().find(|b| **b < g);
            let base = if bidi::is_arabic(glyphs[g].chr) { after.or(before) } else { before.or(after) };
            moves[g] = base.map_or(0.0, |b| moves[*b]);
        }
    }

    let old = std::mem::take(&mut row.visuals.mesh);
    let mut mesh = Mesh::default();
    let plain = old.vertices.len() == row.visuals.glyph_vertex_range.len();
    let bands = if plain { vec![] } else { bands(row, written, places, &seen, &moves, &wide) };
    for (rect, format) in &bands {
        if format.background.a() > 0 {
            let rect = *rect + eframe::epaint::MarginF32::from(format.background_margin);
            mesh.add_colored_rect(rect.expand(format.expand_bg), format.background);
        }
    }
    row.visuals.glyph_index_start = mesh.indices.len();
    let from = mesh.vertices.len();
    for g in 0..count {
        let glyph = &mut row.glyphs[g];
        let quad = glyph.first_vertex as usize;
        glyph.first_vertex = mesh.vertices.len() as u32;
        glyph.pos.x += moves[g];
        let Some(quad) = old.vertices.get(quad..quad + 4).filter(|_| !glyph.uv_rect.is_nothing()) else {
            continue;
        };
        let at = mesh.vertices.len() as u32;
        mesh.add_triangle(at, at + 1, at + 2);
        mesh.add_triangle(at + 2, at + 1, at + 3);
        let turn = g < end && level(g).is_rtl() && turns_round(glyph.chr)
            || turned && is_icon(glyph.chr) && DIRECTED.iter().any(|icon| icon.starts_with(glyph.chr));
        for (n, v) in quad.iter().enumerate() {
            let mut v = *v;
            v.pos.x += moves[g];
            if turn {
                // The other corner of the same height, seen from the middle of the glyph.
                v.pos.x = 2.0 * glyph.pos.x + glyph.advance_width - (quad[n ^ 1].pos.x + moves[g]);
                v.uv = quad[n ^ 1].uv;
            }
            mesh.vertices.push(v);
        }
    }
    row.visuals.glyph_vertex_range = from..mesh.vertices.len();
    for (rect, format) in &bands {
        for (line, y) in [(format.underline, rect.bottom()), (format.strikethrough, rect.center().y)] {
            if !line.is_empty() {
                let line_rect =
                    Rect::from_x_y_ranges(rect.x_range(), y - line.width / 2.0..=y + line.width / 2.0);
                mesh.add_colored_rect(line_rect, line.color);
            }
        }
    }
    row.visuals.mesh_bounds = mesh.calc_bounds();
    row.visuals.mesh = mesh;
    (start, stop)
}

/// Areas of one format beside each other, as they are seen.
fn bands<'a>(
    row: &Row,
    written: &'a Written,
    places: &[usize],
    seen: &[usize],
    moves: &[f32],
    wide: &[f32],
) -> Vec<(Rect, &'a TextFormat)> {
    let mut out: Vec<(Rect, &TextFormat)> = vec![];
    for g in seen.iter().copied().filter(|g| wide[*g] > 0.0) {
        let (format, tall) = (written.format(places[g]), row.glyphs[g].font_rect());
        let rect = Rect::from_min_size(
            pos2(row.glyphs[g].pos.x + moves[g], tall.top()),
            vec2(wide[g], tall.height()),
        );
        match out.last_mut() {
            Some((band, f)) if *f == format && band.y_range() == rect.y_range() => *band |= rect,
            _ => out.push((rect, format)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{i18n, theme::install_fonts};
    use eframe::egui::{Color32, FontId, RawInput, Stroke};

    fn with_fonts<R>(mut of: impl FnMut(&Context) -> R) -> R {
        i18n::set(loom_core::Language::EnglishUs);
        let ctx = Context::default();
        install_fonts(&ctx);
        let mut out = None;
        for _ in 0..2 {
            ctx.run_ui(RawInput::default(), |ui| out = Some(of(ui.ctx()))).textures_delta.clear();
        }
        out.expect("a frame was drawn")
    }
    fn laid(ctx: &Context, job: LayoutJob) -> Arc<Galley> {
        ctx.fonts_mut(|f| f.layout_job(job))
    }
    fn simple(text: &str, width: f32) -> LayoutJob {
        LayoutJob::simple(text.into(), FontId::proportional(14.0), Color32::WHITE, width)
    }
    /// The letters of a row as one sees them, from left to right. A sign without width follows
    /// its letter.
    fn seen(row: &Row) -> String {
        let mut glyphs: Vec<_> = row.glyphs.iter().filter(|g| g.advance_width > 0.0).collect();
        glyphs.sort_by(|a, b| a.pos.x.total_cmp(&b.pos.x));
        glyphs.iter().map(|g| g.chr).collect::<String>().trim().to_owned()
    }
    fn line(text: &str, turned: bool) -> String {
        with_fonts(|ctx| {
            let galley = laid(ctx, simple(text, f32::INFINITY));
            let set = set(&galley, galley.rect, turned);
            // Nothing lies upon something else, and nothing is lost.
            assert!((set.rows[0].glyphs.len(), set.rect) == (galley.rows[0].glyphs.len(), galley.rect));
            seen(&set.rows[0].row)
        })
    }

    #[test]
    fn words_come_in_the_order_of_reading() {
        for (text, turned, shown) in [
            ("كتب Ela نعم", true, "معن Ela بتك"),
            // The first letter decides in a window from left to right.
            ("كتب Ela نعم", false, "معن Ela بتك"),
            ("Ela كتب نعم 25", false, "Ela 25 معن بتك"),
            ("نعم (25 كتب).", true, ".(بتك 25) معن"),
            // Punctuation of an English sentence stays at its end.
            ("Where is it?", true, "Where is it?"),
            ("نعم: +5 −21", true, "−21 +5 :معن"),
        ] {
            // Brackets are turned round when they are painted, not in the text.
            let turn = |c| match c {
                '(' => ')',
                ')' => '(',
                c => c,
            };
            let real: String = line(text, turned).chars().map(turn).collect();
            assert_eq!(real, shown, "{text}");
        }
    }

    #[test]
    fn parts_and_icons_follow_the_window() {
        assert_eq!(line("The Letter · 3 March", true), "3 March · The Letter");
        assert_eq!(line("The Letter · 3 March", false), "The Letter · 3 March");
        let save = format!("{} Save", icons::ARROW_RIGHT);
        assert_eq!(line(&save, true), format!("Save {}", icons::ARROW_RIGHT));
    }

    #[test]
    fn lines_stand_at_the_right() {
        with_fonts(|ctx| {
            let text = "كان البحر هادئا في الميناء ولم يكن هناك أحد";
            let galley = laid(ctx, simple(text, 120.0));
            assert!(galley.rows.len() > 1);
            for turned in [true, false] {
                let set = set(&galley, galley.rect, turned);
                for (n, placed) in set.rows.iter().enumerate() {
                    let row = &placed.row;
                    let ink = row.visuals.mesh.calc_bounds().right() + placed.pos.x;
                    assert!((ink - galley.rect.right()).abs() < 3.0, "{turned} {n} {ink}");
                }
                assert_eq!(set.job.text, text);
                assert_eq!(
                    set.rows[0].row.glyphs.last().map(|g| g.chr),
                    galley.rows[0].glyphs.last().map(|g| g.chr)
                );
            }
        });
    }

    #[test]
    fn a_text_that_is_too_long_keeps_its_first_letters() {
        with_fonts(|ctx| {
            for (text, width) in [("المستكشفون", 40.0), ("المستكشفون", 60.0), ("الباب المستكشفون", 75.0)]
            {
                let mut job = simple(text, width);
                (job.wrap.max_rows, job.wrap.break_anywhere) = (1, true);
                let galley = laid(ctx, job);
                assert!(galley.elided);
                let whole = uncut(ctx, &galley);
                let set = set(&whole, galley.rect, true);
                let shown: String = seen(&set.rows[0].row).chars().rev().collect();
                let kept = shown.strip_suffix('…').unwrap_or_default().trim_end();
                assert!(kept.len() > 4 && text.starts_with(kept), "{width}: {shown}");
                assert!(whole.rect.width() <= width + 0.5);
            }
        });
    }

    #[test]
    fn lines_and_areas_go_with_their_words() {
        with_fonts(|ctx| {
            let font = FontId::proportional(14.0);
            let mut job = LayoutJob::default();
            let plain = TextFormat::simple(font.clone(), Color32::WHITE);
            let marked = TextFormat {
                background: Color32::RED,
                underline: Stroke::new(1.0, Color32::GREEN),
                ..plain.clone()
            };
            job.append("نعم ", 0.0, plain.clone());
            job.append("Ela", 0.0, marked);
            job.append(" كتب", 0.0, plain);
            let galley = laid(ctx, job);
            let set = set(&galley, galley.rect, true);
            let row = &set.rows[0].row;
            let of = |color| {
                let all = row.visuals.mesh.vertices.iter().filter(|v| v.color == color);
                all.fold(Rect::NOTHING, |r, v| r | Rect::from_pos(v.pos))
            };
            let name = row.glyphs.iter().filter(|g| "Ela".contains(g.chr));
            let name = name.fold(Rect::NOTHING, |r, g| r | g.logical_rect());
            for color in [Color32::RED, Color32::GREEN] {
                let band = of(color);
                assert!((band.left() - name.left()).abs() < 2.0 && (band.right() - name.right()).abs() < 2.0);
            }
        });
    }

    #[test]
    fn a_text_is_set_once() {
        with_fonts(|ctx| {
            let galley = laid(ctx, simple("نعم Ela", f32::INFINITY));
            let mut letters = Letters::default();
            let mut set = || {
                let mut shape = TextShape::new(pos2(0.0, 0.0), galley.clone(), Color32::WHITE);
                letters.turn(ctx, &mut shape);
                letters.forget_unused();
                shape.galley
            };
            let first = set();
            assert!(Arc::ptr_eq(&first, &set()));
            letters.forget_unused();
            assert!(letters.made.is_empty(), "texts that are gone are not kept");
        });
    }
}
