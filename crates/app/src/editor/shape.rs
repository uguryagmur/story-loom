//! The letters of a paragraph as egui shapes them, on one endless line.
//!
//! egui gives glyphs and not which characters they are for. In Latin, Greek, Cyrillic, Chinese,
//! Japanese and Korean there is one for each. In Arabic and Hindi letters join, change places and
//! stand on each other, so there the glyphs of each cluster are found by their distance: egui puts
//! extra space between clusters, never inside of one.

use super::layout::Look;
use crate::bidi;
use eframe::egui::{
    Context, FontId, Galley,
    epaint::text::{ByteRangeExt, LayoutJob, Row},
};
use loom_core::{NOTE, Para, Style};
use std::{ops::Range, sync::Arc};
use unicode_bidi::Level;
use unicode_segmentation::UnicodeSegmentation;

pub struct Shaped {
    pub galley: Option<Arc<Galley>>,
    /// The glyphs, to be moved to their places.
    pub row: Option<Row>,
    pub chars: Vec<char>,
    /// Whether the cursor may stand before each character.
    pub starts: Vec<bool>,
    /// The width of all characters before each one in the text, and of all.
    pub x: Vec<f32>,
    /// The glyphs of each character.
    pub own: Vec<Range<usize>>,
    /// If the glyphs are not simply those of one character after the other.
    pub mixed: Option<Mixed>,
    /// What a long paragraph was shaped in, for the next change.
    pub runs: Vec<Arc<Run>>,
}

/// Some words of a long paragraph, shaped by themselves. Most of them are the same after a change,
/// and shaping is what takes long in Arabic and Hindi.
pub struct Run {
    galley: Arc<Galley>,
    clusters: Vec<Cluster>,
}

/// More about each character.
pub struct Mixed {
    pub levels: Vec<Level>,
    /// The first of the characters that share glyphs. It has them.
    pub owner: Vec<usize>,
    /// Where its glyphs are on the endless line of its [`Run`].
    pub place: Vec<f32>,
    /// The font has no italics for it.
    pub leans: Vec<bool>,
}

/// Characters for which there is more to do than putting them side by side.
fn needs_care(c: char) -> bool {
    c >= '\u{590}'
        && matches!(c, '\u{590}'..='\u{109F}' | '\u{1780}'..='\u{17FF}' | '\u{200E}' | '\u{200F}'
            | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{A800}'..='\u{A95F}' | '\u{A980}'..='\u{ABFF}'
            | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFE}' | NOTE | '\u{10800}'..='\u{11FFF}' | '\u{1E800}'..='\u{1EFFF}')
}

/// Shapes a paragraph. `note` is the number of its first footnote, `before` what it was shaped in
/// before a change.
pub fn shape(ctx: &Context, look: &Look, para: &Para, rtl: bool, note: usize, before: &[Arc<Run>]) -> Shaped {
    if rtl || para.text.chars().any(needs_care) {
        mixed(ctx, look, para, rtl, note, before)
    } else {
        plain(ctx, look, para)
    }
}

/// For each character whether the cursor may stand before it.
fn cluster_starts(text: &str) -> Vec<bool> {
    let simple = |c: char| {
        c < '\u{300}'
            || matches!(c, '\u{370}'..='\u{482}' | '\u{48A}'..='\u{52F}' | '\u{1E00}'..='\u{1FFF}'
                | '\u{2010}'..='\u{2027}' | '\u{3000}'..='\u{3029}' | '\u{3041}'..='\u{3096}' | '\u{30A0}'..='\u{30FF}'
                | '\u{4E00}'..='\u{9FFF}')
    };
    if text.chars().all(simple) {
        return vec![true; text.chars().count()];
    }
    text.graphemes(true).flat_map(|g| g.chars().enumerate().map(|(i, _)| i == 0)).collect()
}

fn endless() -> LayoutJob {
    let mut job = LayoutJob { break_on_newline: false, ..LayoutJob::default() };
    job.wrap.max_width = f32::INFINITY;
    job
}

fn plain(ctx: &Context, look: &Look, para: &Para) -> Shaped {
    let mut job = endless();
    let changed = look.changed();
    for (range, format) in para.segments() {
        let look = if format.change.is_some() { &changed } else { look };
        look.append(&mut job, para.kind, &para.text[range], format.style);
    }
    let galley = (!para.text.is_empty()).then(|| ctx.fonts_mut(|f| f.layout_job(job)));
    let chars: Vec<char> = galley.iter().flat_map(|g| g.job.text.chars()).collect();
    let row = galley.as_ref().map(|g| (*g.rows[0].row).clone());

    // The glyphs of each character. There can be more glyphs than characters, but never fewer.
    let glyphs = row.as_ref().map_or(&[][..], |r| &r.glyphs);
    let mut own = Vec::with_capacity(chars.len());
    let mut g = 0;
    for (i, c) in chars.iter().enumerate() {
        let first = g;
        g = (g + 1).min(glyphs.len());
        let next = chars.get(i + 1);
        while g < glyphs.len() && next.is_none_or(|n| glyphs[g].chr != *n && glyphs[g].chr == *c) {
            g += 1;
        }
        own.push(first..g);
    }
    let end = glyphs.last().map_or(0.0, |g| g.max_x());
    let mut x: Vec<f32> = own.iter().map(|r| glyphs.get(r.start).map_or(end, |g| g.pos.x)).collect();
    x.push(glyphs.get(g).map_or(end, |g| g.pos.x));
    // The cursor can stand inside a ligature.
    let mut i = 0;
    while i < chars.len() {
        let joined = |j: usize| {
            j < chars.len()
                && chars[j].is_alphabetic()
                && glyphs.get(own[j].start).is_some_and(|g| g.advance_width == 0.0)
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
    Shaped { galley, row, chars, starts: cluster_starts(&para.text), x, own, mixed: None, runs: vec![] }
}

// --- Arabic, Hindi and footnotes -------------------------------------------------------

/// Makes egui shape what follows from right to left, even if it is only a full stop.
const ARABIC: char = '\u{61C}';
/// Joins an Arabic letter to one that is not there.
const JOINER: char = '\u{200D}';

/// How a stretch of the text is given to egui.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// As it is.
    Plain,
    /// From right to left in the Arabic font.
    Arabic,
    /// One character from right to left that the Arabic font does not have.
    Alone,
    /// Slanted, in a font that has no italics.
    Leaning,
    /// The number of a footnote.
    Note,
}

/// A section of the job.
struct Section {
    /// Its first character in the paragraph, and how many of them there are.
    from: usize,
    len: usize,
    way: Way,
    leans: bool,
}

/// What the bundled Arabic fonts have beside letters.
fn in_arabic_font(c: char) -> bool {
    bidi::is_arabic(c)
        || c == '\u{A0}'
        || (' '..='~').contains(&c)
        || matches!(c, '«' | '»' | '“' | '”' | '‘' | '’' | '–' | '—' | '…' | '\u{202F}' | '\u{200C}' | JOINER)
}

/// Whether the letter before `at` reaches over to the one behind it.
fn joins(chars: &[char], at: usize) -> bool {
    let mark = |c: &char| matches!(c, '\u{64B}'..='\u{65F}' | '\u{670}' | '\u{6D6}'..='\u{6ED}');
    let letter = |c: char| bidi::is_arabic(c) && c.is_alphabetic() && c != 'ء';
    let before = chars[..at].iter().rev().find(|c| !mark(c));
    let after = chars[at..].iter().find(|c| !mark(c));
    let ends = "اأإآٱدذرزژوؤةڈڑۆۇۈۋەۀ";
    before.is_some_and(|c| letter(*c) && !ends.contains(*c)) && after.is_some_and(|c| letter(*c))
}

/// From this many characters on a paragraph is shaped in several runs.
const LONG: usize = 400;

/// Where a run of a long paragraph begins: behind about every eighth space. The word in front of
/// it decides, so that a change moves none of the others.
fn cuts(chars: &[char]) -> Vec<bool> {
    let mut out = vec![false; chars.len()];
    if chars.len() < LONG {
        return out;
    }
    let mut word = 0u32;
    for (i, c) in chars.iter().enumerate().take(chars.len() - 1) {
        if *c != ' ' {
            word = (word ^ *c as u32).wrapping_mul(0x0100_0193);
            continue;
        }
        out[i + 1] = (word >> 16).is_multiple_of(8) && chars[i + 1] != ' ';
        word = 0;
    }
    out
}

/// The runs of the paragraph, in sections that can be shaped by themselves.
fn jobs(
    look: &Look,
    para: &Para,
    chars: &[char],
    starts: &[bool],
    levels: &[Level],
    apart: f32,
    note: usize,
) -> Vec<(LayoutJob, Vec<Section>)> {
    let mut styles: Vec<(usize, Style, bool)> = vec![];
    let red = look.changed();
    let mut count = 0;
    for (range, format) in para.segments() {
        // Joined letters are not torn apart where only a comment or highlight begins.
        let changed = format.change.is_some();
        if styles.last().is_none_or(|s| (s.1, s.2) != (format.style, changed)) {
            styles.push((count, format.style, changed));
        }
        count += para.text[range].chars().count();
    }
    let way = |i: usize, style: Style| match chars[i] {
        NOTE => Way::Note,
        c if levels[i].is_rtl() => {
            if in_arabic_font(c) {
                Way::Arabic
            } else {
                Way::Alone
            }
        }
        '\u{900}'..='\u{D7F}' if style.has(Style::ITALIC) => Way::Leaning,
        _ => Way::Plain,
    };

    let cuts = cuts(chars);
    let mut done = vec![];
    let mut job = endless();
    let mut sections = vec![];
    let mut notes = note..;
    for (n, (from, style, changed)) in styles.iter().enumerate() {
        let look = if *changed { &red } else { look };
        let to = styles.get(n + 1).map_or(chars.len(), |s| s.0);
        let mut at = *from;
        while at < to {
            if cuts[at] && starts[at] {
                done.push((std::mem::replace(&mut job, endless()), std::mem::take(&mut sections)));
            }
            let own = way(at, *style);
            let goes_on = |i: &usize| {
                !starts[*i]
                    || (!cuts[*i]
                        && way(*i, *style) == own
                        && levels[*i] == levels[at]
                        && !matches!(own, Way::Note | Way::Alone))
            };
            let end = (at + 1..to).take_while(goes_on).last().unwrap_or(at) + 1;
            let text: String = chars[at..end].iter().collect();
            let before = job.sections.len();
            match own {
                Way::Plain | Way::Alone => look.append(&mut job, para.kind, &text, *style),
                Way::Leaning => look.append(&mut job, para.kind, &text, style.with(Style::ITALIC, false)),
                Way::Arabic => {
                    let front = if joins(chars, at) { JOINER.into() } else { String::new() };
                    let back = if joins(chars, end) { JOINER.into() } else { String::new() };
                    let text = format!("{ARABIC}{front}{text}{back}");
                    job.append(&text, apart, look.arabic(para.kind, *style));
                }
                Way::Note => {
                    let n = notes.next().unwrap_or(note);
                    let inside = para.notes.get(n - note).is_some_and(|t| t.has_changes());
                    let look = if inside { &red } else { look };
                    let number = n.to_string();
                    let mut format = look.format(para.kind, Style::default());
                    format.font_id = FontId::new(format.font_id.size * 0.66, format.font_id.family);
                    format.color = look.theme.accent;
                    job.append(&number, apart, format);
                }
            }
            let mut from = at;
            for section in &mut job.sections[before..] {
                let len = match own {
                    Way::Arabic | Way::Note => end - at,
                    _ => job.text[section.byte_range.as_usize()].chars().count(),
                };
                section.leading_space = apart * SECTION;
                if own != Way::Note {
                    section.format.extra_letter_spacing = apart;
                }
                let leans = style.has(Style::ITALIC) && matches!(own, Way::Arabic | Way::Leaning);
                sections.push(Section { from, len, way: own, leans });
                from += len;
            }
            at = end;
        }
    }
    done.push((job, sections));
    done
}

/// Glyphs that belong together, in the order in which egui sets them.
struct Cluster {
    glyphs: Range<usize>,
    section: usize,
    /// Its first character.
    chr: char,
    x: f32,
    width: f32,
}

/// Space in front of a section, as so many times that between clusters: egui does not tell which
/// section a glyph is from.
const SECTION: f32 = 4.0;

/// Finds the clusters of a row and takes away the space between them.
fn clusters(row: &mut Row, apart: f32) -> Vec<Cluster> {
    let mut out: Vec<Cluster> = vec![];
    let (mut pen, mut spread) = (0.0f64, 0.0);
    let mut sections = 0;
    for (i, g) in row.glyphs.iter_mut().enumerate() {
        let mut gap = (f64::from(g.pos.x - spread) - pen) as f32 / apart;
        let new = (gap / SECTION).round().max(0.0);
        gap -= new * SECTION;
        sections += new as usize;
        let far = gap > 0.5;
        spread += apart * (new * SECTION + if far { 1.0 } else { 0.0 });
        let section = sections.saturating_sub(1);
        match out.last_mut() {
            Some(c) if !far && c.section == section => {
                c.glyphs.end = i + 1;
                c.width += g.advance_width;
            }
            _ => {
                let (x, width) = (pen as f32, g.advance_width);
                out.push(Cluster { glyphs: i..i + 1, section, chr: g.chr, x, width });
            }
        }
        pen += f64::from(g.advance_width);
        g.pos.x -= spread;
        if !g.uv_rect.is_nothing() {
            let v = g.first_vertex as usize;
            row.visuals.mesh.vertices[v..v + 4].iter_mut().for_each(|v| v.pos.x -= spread);
        }
    }
    out
}

impl Run {
    fn new(ctx: &Context, job: LayoutJob, apart: f32) -> Self {
        let mut galley = (*ctx.fonts_mut(|f| f.layout_job(job))).clone();
        let clusters = clusters(Arc::make_mut(&mut galley.rows[0].row), apart);
        Self { galley: Arc::new(galley), clusters }
    }
    fn row(&self) -> &Row {
        &self.galley.rows[0].row
    }
}

/// All glyphs in one row, each run where its own line begins.
fn together(runs: &[Arc<Run>]) -> Option<Row> {
    let (first, others) = runs.split_first()?;
    let mut all = first.row().clone();
    for run in others {
        let row = run.row();
        let vertices = all.visuals.mesh.vertices.len() as u32;
        all.glyphs.extend(row.glyphs.iter().map(|g| {
            let mut g = *g;
            g.first_vertex += vertices;
            g
        }));
        all.visuals.mesh.append_ref(&row.visuals.mesh);
    }
    all.visuals.glyph_vertex_range.end = all.visuals.mesh.vertices.len();
    Some(all)
}

fn mixed(ctx: &Context, look: &Look, para: &Para, rtl: bool, note: usize, before: &[Arc<Run>]) -> Shaped {
    let chars: Vec<char> = para.text.chars().collect();
    let starts = cluster_starts(&para.text);
    let by_byte = bidi::levels(&para.text, rtl);
    let levels: Vec<Level> = para.text.char_indices().map(|(i, _)| by_byte[i]).collect();
    // More than any glyph is moved from its place, in whole pixels.
    let apart = look.px(look.size(para.kind) * 5.0);
    let jobs = match chars.is_empty() {
        true => vec![],
        false => jobs(look, para, &chars, &starts, &levels, apart, note),
    };
    // Small capitals and the names of a screenplay are shaped as other letters than those written.
    let mut shown = chars.clone();
    for (job, sections) in &jobs {
        for (s, section) in sections.iter().zip(&job.sections) {
            if !matches!(s.way, Way::Arabic | Way::Note) {
                let letters = job.text[section.byte_range.as_usize()].chars();
                shown[s.from..s.from + s.len].iter_mut().zip(letters).for_each(|(to, c)| *to = c);
            }
        }
    }
    // What was there before is found in the same order.
    let mut next = 0;
    let mut run = |job: LayoutJob| {
        let found = before[next..].iter().position(|r| *r.galley.job == job);
        let Some(i) = found else { return Arc::new(Run::new(ctx, job, apart)) };
        next += i + 1;
        before[next - 1].clone()
    };
    let (runs, sections): (Vec<_>, Vec<_>) = jobs.into_iter().map(|(job, s)| (run(job), s)).unzip();

    let n = chars.len();
    let mut width = vec![0.0; n];
    let mut own = vec![0..0; n];
    let mut m = Mixed { levels, owner: (0..n).collect(), place: vec![0.0; n], leans: vec![false; n] };
    let mut base = 0;
    let of_runs = runs.iter().zip(&sections).flat_map(|(run, sections)| {
        let glyphs = base;
        base += run.row().glyphs.len();
        sections.iter().enumerate().map(move |(s, section)| (run, glyphs, s, section))
    });
    let mut rest = &[][..];
    for (run, glyphs, s, Section { from, len, way, leans }) in of_runs {
        if s == 0 {
            rest = &run.clusters[..];
        }
        let moved = |c: &Cluster| c.glyphs.start + glyphs..c.glyphs.end + glyphs;
        let (these, later) = rest.split_at(rest.iter().take_while(|c| c.section == s).count());
        rest = later;
        let mut in_text: Vec<&Cluster> = these.iter().filter(|c| c.chr != ARABIC).collect();
        if *way == Way::Arabic {
            in_text.reverse();
        }
        let to = from + len;
        let (mut at, mut seen) = (*from, *from);
        for (k, c) in in_text.iter().enumerate() {
            // egui may cut a syllable into several clusters: the later ones begin inside of it.
            let next = (seen + 1..to).find(|i| starts[*i]).unwrap_or(to);
            let inside = (seen + 1..next).find(|i| shown[*i] == c.chr);
            let follows = |chr: Option<char>| next < to && chr == Some(shown[next]);
            let more = follows(in_text.get(k + 1).map(|c| c.chr));
            match inside {
                _ if k == 0 || *way == Way::Note => {}
                Some(inside) if more || !follows(Some(c.chr)) => seen = inside,
                _ => seen = (next..to).find(|i| starts[*i] && shown[*i] == c.chr).unwrap_or(seen),
            }
            match starts[seen] && seen > at {
                true => at = seen,
                false if k > 0 => {
                    let o: &mut Range<usize> = &mut own[at];
                    let glyphs = moved(c);
                    *o = o.start.min(glyphs.start)..o.end.max(glyphs.end);
                    m.place[at] = c.x.min(m.place[at]);
                    width[at] += c.width;
                    continue;
                }
                false => {}
            }
            (own[at], m.place[at], width[at], m.leans[at]) = (moved(c), c.x, c.width, *leans);
        }
        // Characters that share glyphs, as in a ligature, share their width.
        let mut at = *from;
        while at < to {
            let end = (at + 1..to).find(|i| !own[*i].is_empty()).unwrap_or(to);
            let stops = starts[at..end].iter().filter(|s| **s).count().max(1);
            let part = width[at] / stops as f32;
            for i in at..end {
                m.owner[i] = at;
                width[i] = if starts[i] || i == at { part } else { 0.0 };
            }
            at = end;
        }
    }
    let mut x = Vec::with_capacity(n + 1);
    let mut sum = 0.0;
    x.push(sum);
    for w in width {
        sum += w;
        x.push(sum);
    }
    let (galley, row) = (runs.first().map(|r| r.galley.clone()), together(&runs));
    let runs = if runs.len() > 1 { runs } else { vec![] };
    Shaped { galley, row, chars, starts, x, own, mixed: Some(m), runs }
}
