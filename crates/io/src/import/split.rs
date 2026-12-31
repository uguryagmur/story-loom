//! Finds title, parts, chapters and scenes in a list of paragraphs. Shared by all readers.
//!
//! Every word arrives in the title, a part or chapter title or a scene. Only numbers that the
//! app writes itself ("Chapter 3") and scene marks ("***") are left out. A line that could also be
//! a sentence or a name keeps its number.

mod looks;
mod scenes;

use super::pieces::{first_word, last_word, trimmed};
use super::remarks::{On, Remarks};
use super::words::{self, Apart, Kind};
use super::{Chapter, Manuscript};
use loom_core::{Align, Format, NOTE, Para, ParaKind, Screen, Style, Text};
use std::{borrow::Cow, collections::HashSet, ops::Range, sync::Arc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Role {
    #[default]
    Text,
    /// The title of the book.
    Title,
    /// A heading made with a style, 1 is the highest.
    Heading(u8),
}

#[derive(Clone, Debug, Default)]
pub struct Line {
    pub para: Para,
    pub role: Role,
    /// Starts on a new page.
    pub new_page: bool,
    /// The other program writes a chapter number in front, so even an empty heading counts.
    pub numbered: bool,
}

impl Line {
    /// The words without the signs of footnotes.
    fn text(&self) -> Cow<'_, str> {
        let text = &self.para.text;
        if self.para.notes.is_empty() { text.into() } else { text.replace(NOTE, "").into() }
    }
    fn is_blank(&self) -> bool {
        self.para.text.trim().is_empty() && !self.para.is_block() && !self.numbered
    }
    fn is_text(&self) -> bool {
        let screen = matches!(self.para.kind, ParaKind::Screen(_));
        self.role == Role::Text && !screen && !self.para.is_block() && !self.is_blank()
    }
    /// Centred, bold or in capitals, the way people make headings without styles.
    fn stands_out(&self) -> bool {
        let text = self.text();
        let capitals = || !text.chars().any(char::is_lowercase) && text.chars().any(char::is_uppercase);
        self.is_centred() || capitals() || self.is_all(Style::BOLD)
    }
    /// The first line of a scene: of a screenplay, or "Szene 3".
    fn is_scene_heading(&self) -> bool {
        match self.para.kind {
            ParaKind::Screen(kind) => kind == Screen::Scene,
            _ => self.is_text() && words::is_scene(&self.text()),
        }
    }
    fn is_centred(&self) -> bool {
        self.para.align == Align::Center
    }
    pub fn is_all(&self, style: Style) -> bool {
        let p = &self.para;
        p.segments().iter().all(|(r, f)| f.style.has(style) || p.text[r.clone()].trim().is_empty())
    }
    fn words(&self) -> usize {
        words::count(&self.para.text)
    }
    /// Short, standing out and not a sentence.
    fn like_a_title(&self) -> bool {
        let text = self.text();
        let text = text.trim();
        self.is_text()
            && self.para.kind == ParaKind::Body
            && words::count(text) <= 8
            && text.chars().any(char::is_alphanumeric)
            && !text.ends_with(UNFINISHED)
            && !text.ends_with(words::ENDS)
            && self.stands_out()
    }
}

/// What a line does to the book.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
enum Mark {
    #[default]
    Text,
    Blank,
    Break,
    /// Words that went into a title.
    Used,
    /// Text that opens a chapter without a heading.
    Opening,
    /// `counted`: the line had a number or name of its own and is not just the title of the
    /// heading before it.
    Part {
        title: String,
        counted: bool,
    },
    Chapter {
        title: String,
        counted: bool,
    },
    Heading(u8),
}

/// Signs at the end of a line that is no title.
const UNFINISHED: [char; 4] = [',', ';', ':', '、'];

/// Fewer words than this before the first chapter are its front, such as a title page.
const SHORT_FRONT: usize = 150;

pub fn split(mut lines: Vec<Line>, remarks: &mut Remarks) -> Manuscript {
    let mut new_page = false;
    for l in &mut lines {
        // A break on an empty line belongs to the next text.
        l.new_page |= std::mem::take(&mut new_page);
        if l.is_blank() {
            new_page = std::mem::take(&mut l.new_page);
        }
        if l.role != Role::Text && l.para.text.chars().count() > 200 {
            l.role = Role::Text;
        }
    }
    let mut marks: Vec<Mark> = lines
        .iter()
        .map(|l| match l {
            l if l.is_blank() => Mark::Blank,
            l if l.para.kind == ParaKind::SceneBreak => Mark::Break,
            l if l.is_text() && words::is_ornament(&l.text()) => Mark::Break,
            _ => Mark::Text,
        })
        .collect();

    let typed = typed_headings(&lines, &marks);
    let mut out =
        Manuscript { title: find_title(&mut lines, &mut marks, typed.len()), ..Manuscript::default() };
    mark_styled(&lines, &mut marks);
    for (i, mark) in typed {
        if marks[i] == Mark::Text {
            marks[i] = mark;
        }
    }
    let mut short_front = SHORT_FRONT;
    if !mark_chapters(&lines, &mut marks) {
        short_front = 30;
        mark_pages(&lines, &mut marks, short_front);
    }
    mark_titles_below(&lines, &mut marks);
    let scene_starts = scenes::find(&lines, &marks, &mut out.notes);
    build(lines, marks, &scene_starts, short_front, remarks, &mut out);
    out
}

/// Chapters that have no heading by style or by the word "chapter": by a number, or by the look
/// of the line. Returns whether the book has chapters now.
fn mark_chapters(lines: &[Line], marks: &mut Vec<Mark>) -> bool {
    let is_chapter = |i: &usize| matches!(marks[*i], Mark::Chapter { .. });
    let all: Vec<usize> = (0..marks.len()).filter(is_chapter).collect();
    // A prologue says nothing about how the other chapters look.
    let named = |i: &usize| words::heading(&lines[*i].text()).is_some_and(|h| h.kind == Kind::Named);
    if !all.iter().all(named) {
        mark_numbers(lines, marks, true);
        return true;
    }
    let mut numbered = marks.clone();
    let found = mark_numbers(lines, &mut numbered, false);
    let first =
        |i: &usize| numbered[*i] != marks[*i] && number_of(&lines[*i].text()).is_some_and(|n| n.0 == 1);
    // Numbers that start again count the scenes of chapters with names.
    let again = (0..marks.len()).filter(first).count() > 1;
    let titles = if !found || again { looks::titles(lines, marks) } else { vec![] };
    if !titles.is_empty() {
        for i in titles {
            marks[i] = Mark::Chapter { title: words::squeeze(&lines[i].text()), counted: true };
        }
        mark_numbers(lines, marks, true);
    } else if found {
        *marks = numbered;
    }
    marks.iter().any(|m| matches!(m, Mark::Chapter { .. }))
}

fn next_filled(marks: &[Mark], after: usize) -> Option<usize> {
    (after + 1..marks.len()).find(|i| marks[*i] != Mark::Blank)
}

/// Somebody talks or writes about a chapter: "— Birinci bölüm, dedi.", "Chapter 3, as he knew, …"
fn is_spoken(line: &str, heading: &words::Heading) -> bool {
    let line = line.trim();
    let dash = |c: char| matches!(c, '-' | '–' | '—');
    let last = line.split_whitespace().next_back().unwrap_or_default();
    let sentence = line.ends_with(['.', ',', '!', '?', '…', '。', '，', '！', '？', '।', '؟', '،'])
        && !line.contains(':')
        && (last.starts_with(char::is_lowercase) || !line.contains(char::is_lowercase));
    heading.comma || sentence || (line.starts_with(dash) && !line.ends_with(dash))
}

/// Whether a line is nothing but a heading, so that its number can go: "Chapter 3", "3. Bölüm",
/// "Kısım II: Dönüş", but not "Part I Remember".
fn is_clean(line: &str, heading: &words::Heading) -> bool {
    // "Birinci bölüm." is the whole paragraph and no sentence about it.
    let line = words::squeeze(line);
    let bare = heading.title.is_empty() && !heading.comma && line.starts_with(char::is_alphanumeric);
    // "BÖLÜM 3 – KİM GELDİ?"
    let asks = line.ends_with(['?', '!'])
        && before_title(&line, &heading.title).trim_end().ends_with(['-', '–', '—', '|']);
    !heading.loose && (bare || asks || !is_spoken(&line, heading))
}

/// The title in a heading: without the number, or the whole line.
fn title_of(line: &str, heading: &words::Heading, apart: bool) -> String {
    if apart || is_clean(line, heading) { heading.title.clone() } else { words::squeeze(line) }
}

/// A heading among the others: whether the one before or after it has the next number, and whether
/// a title without a mark comes apart from its number, as in "Bölüm 3 Deniz".
fn among(line: &str, heading: &words::Heading, around: [Option<u32>; 2]) -> (bool, bool) {
    let [before, after] = around;
    let follows = before.is_some_and(|b| Some(b + 1) == heading.number);
    let near = follows || after.is_some_and(|a| heading.number == a.checked_sub(1));
    let apart = match heading.apart {
        Apart::Never => false,
        Apart::Neighbour => near,
        Apart::Likely => near || before.is_none(),
        Apart::Always => true,
    };
    (near, heading.loose && apart && !is_spoken(line, heading))
}

/// For each heading the numbers of those of the same kind before and after it.
fn around(all: &[&words::Heading]) -> Vec<[Option<u32>; 2]> {
    let mut out = vec![[None; 2]; all.len()];
    let mut last = [None; 3];
    for (n, h) in all.iter().enumerate() {
        out[n][0] = last[h.kind as usize];
        last[h.kind as usize] = h.number.or(last[h.kind as usize]);
    }
    last = [None; 3];
    for (n, h) in all.iter().enumerate().rev() {
        out[n][1] = last[h.kind as usize];
        last[h.kind as usize] = h.number.or(last[h.kind as usize]);
    }
    out
}

fn before_title<'a>(line: &'a str, title: &str) -> &'a str {
    &line[..line.rfind(title).unwrap_or(0)]
}

/// The number at the start of a line and the title after it. "I, Claudius" is a name.
pub fn numbered_title(line: &str) -> Option<(u32, String)> {
    let (number, title) = words::numbered(line)?;
    let counts = !title.is_empty() && before_title(&words::squeeze(line), &title).contains(',');
    (!counts).then_some((number, title))
}

/// The same for a number that is spelled out in any language: "Drei".
fn number_of(line: &str) -> Option<(u32, String)> {
    numbered_title(line).or_else(|| Some((words::spelled(line)?, String::new())))
}

/// "Chapter 3" and the like in ordinary paragraphs.
fn typed_headings(lines: &[Line], marks: &[Mark]) -> Vec<(usize, Mark)> {
    let texts = lines.iter().enumerate().filter(|(i, l)| marks[*i] == Mark::Text && l.is_text());
    let all: Vec<(usize, words::Heading)> =
        texts.filter_map(|(i, l)| Some((i, words::heading(&l.text())?))).collect();
    let numbers = around(&all.iter().map(|a| &a.1).collect::<Vec<_>>());
    let mut found: Vec<(usize, Mark)> = vec![];
    for (n, (i, h)) in all.iter().enumerate() {
        let (i, l) = (*i, &lines[*i]);
        let line = &*l.text();
        let spoken = is_spoken(line, h);
        // A new page can start with a sentence, too.
        let opens_page = || {
            let ends = line.trim().ends_with(UNFINISHED) || line.trim().ends_with(words::ENDS);
            l.new_page && (is_clean(line, h) || !spoken && !ends)
        };
        let (near, apart) = among(line, h, numbers[n]);
        // "Bölüm 3 Deniz" between chapters 2 and 4 needs no other sign of a heading.
        let in_order = || near && apart && words::count(&h.title) <= 8;
        if (h.loose || spoken) && !l.stands_out() && !opens_page() && !in_order() {
            continue;
        }
        let title = title_of(line, h, apart);
        let mark = match h.kind {
            Kind::Part => Mark::Part { title, counted: true },
            _ => Mark::Chapter { title, counted: true },
        };
        found.push((i, mark));
    }
    // Three or more in a row are a table of contents typed by hand.
    let follows: Vec<bool> = found.windows(2).map(|w| next_filled(marks, w[0].0) == Some(w[1].0)).collect();
    let next = |n: usize| follows.get(n) == Some(&true);
    let before = |n: usize, steps: usize| n.checked_sub(steps).is_some_and(next);
    let in_list = |n: usize| before(n, 1) && (next(n) || before(n, 2)) || next(n) && next(n + 1);
    let mut seen = HashSet::new();
    // The last line of such a list can be the first real heading.
    let mut real = |n: usize| {
        let again = !seen.insert(&found[n].1);
        !in_list(n) || (again && !next(n))
    };
    let keep: Vec<bool> = (0..found.len()).map(&mut real).collect();
    found.into_iter().zip(keep).filter_map(|(f, k)| k.then_some(f)).collect()
}

/// Takes the book title out of the lines.
fn find_title(lines: &mut [Line], marks: &mut [Mark], typed: usize) -> String {
    let filled = |l: &Line, i: usize, marks: &[Mark]| marks[i] == Mark::Text && l.role != Role::Text;
    let titles: Vec<usize> =
        (0..lines.len()).filter(|i| lines[*i].role == Role::Title && filled(&lines[*i], *i, marks)).collect();
    let headings: Vec<(usize, u8)> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, l)| match l.role {
            Role::Heading(n) if filled(l, i, marks) => Some((i, n)),
            _ => None,
        })
        .collect();
    // Some authors use the style "Title" for every chapter.
    let as_chapters = titles.len() > 2 && headings.is_empty();
    let mut title: Vec<String> = vec![];
    for i in titles {
        let start = title.is_empty() && headings.first().is_none_or(|h| i < h.0);
        let goes_on = marks[..i].iter().rev().find(|m| **m != Mark::Blank) == Some(&Mark::Used);
        if !as_chapters && (start || goes_on) {
            title.push(words::squeeze(&lines[i].text()));
            marks[i] = Mark::Used;
        } else {
            lines[i].role = Role::Heading(1);
        }
    }
    if title.is_empty()
        && !as_chapters
        && let Some(&(i, top)) = headings.first()
        && headings.iter().all(|h| h.0 == i || h.1 > top)
        && (headings.len() > 2 || typed > 1)
        && !lines[i].numbered
        && words::heading(&lines[i].text()).is_none()
    {
        // One highest heading before all others, as in "# Title".
        marks[i] = Mark::Used;
        return words::squeeze(&lines[i].text());
    }
    title.join(" ")
}

/// Turns headings made with styles into parts, chapters and headings inside scenes.
fn mark_styled(lines: &[Line], marks: &mut [Mark]) {
    let headings: Vec<(usize, u8, Option<words::Heading>)> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, l)| match l.role {
            Role::Heading(n) if marks[i] == Mark::Text => Some((i, n, words::heading(&l.text()))),
            _ => None,
        })
        .collect();
    let mut levels: Vec<u8> = headings.iter().map(|h| h.1).collect();
    levels.sort_unstable();
    levels.dedup();
    let Some(&top) = levels.first() else { return };
    let below = levels.get(1).copied();

    // How many headings of the second level follow each heading of the first.
    let mut children: Vec<(usize, usize)> = vec![];
    for (n, (_, level, _)) in headings.iter().enumerate() {
        if *level == top {
            children.push((n, 0));
        } else if Some(*level) == below
            && let Some(c) = children.last_mut()
        {
            c.1 += 1;
        }
    }
    let kind = |n: usize| headings[n].2.as_ref().map(|h| h.kind);
    let groups: Vec<_> = children.iter().filter(|(n, _)| kind(*n) != Some(Kind::Named)).collect();
    let last = groups.last().map(|g| g.0);
    let parts = below.is_some()
        && !groups.is_empty()
        && (groups.iter().all(|(n, _)| kind(*n) == Some(Kind::Part))
            // The last part of an unfinished book may have a single chapter.
            || groups.iter().all(|(n, c)| {
                kind(*n) != Some(Kind::Chapter) && (*c > 1 || *c == 1 && groups.len() > 1 && Some(*n) == last)
            }));
    let chapter_level = if parts { below.unwrap_or(top) } else { top };

    let known: Vec<&words::Heading> =
        headings.iter().filter(|h| h.1 <= chapter_level).filter_map(|h| h.2.as_ref()).collect();
    let numbers = around(&known);
    let (mut last_number, mut before) = (0, 0);
    for (n, (i, level, heading)) in headings.iter().enumerate() {
        if *level > chapter_level {
            marks[*i] = Mark::Heading((level - chapter_level).min(3));
            continue;
        }
        let text = words::squeeze(&lines[*i].text());
        let (title, number) = match heading {
            Some(h) => {
                let (_, apart) = among(&text, h, numbers[before]);
                before += 1;
                (title_of(&text, h, apart), h.number)
            }
            None => match numbered_title(&text) {
                // "3. The Sea", but not "10. Yıl" as the title of chapter 2.
                Some((v, title)) if title.is_empty() || v.abs_diff(last_number + 1) <= 1 => (title, Some(v)),
                _ => (text, None),
            },
        };
        let named = kind(n) == Some(Kind::Named);
        let counted = number.is_some() || named || lines[*i].numbered;
        if kind(n) == Some(Kind::Part) || (parts && *level == top && !named) {
            marks[*i] = Mark::Part { title, counted };
        } else {
            last_number = number.unwrap_or(last_number + u32::from(!named));
            marks[*i] = Mark::Chapter { title, counted };
        }
    }
}

/// Numbers standing alone. They are chapters, or scenes when the book has chapters already.
fn mark_numbers(lines: &[Line], marks: &mut [Mark], as_scenes: bool) -> bool {
    let candidates: Vec<(usize, u32, String)> = lines
        .iter()
        .enumerate()
        .filter(|(i, l)| marks[*i] == Mark::Text && l.is_text() && l.para.text.len() <= 100)
        .filter_map(|(i, l)| {
            let (n, title) = number_of(&l.text())?;
            // "Three." is more likely somebody speaking.
            let spelled = l.para.text.trim().trim_end_matches('.').chars().any(char::is_lowercase);
            if title.is_empty() && spelled && l.para.text.trim().ends_with('.') {
                return None;
            }
            let fits = title.is_empty() || (!as_scenes && l.para.kind == ParaKind::Body && l.stands_out());
            fits.then_some((i, n, title))
        })
        .collect();
    // Numbers right below each other are somebody counting.
    let counting: Vec<bool> =
        candidates.windows(2).map(|w| next_filled(marks, w[0].0) == Some(w[1].0)).collect();
    let mut found = false;
    for (c, (i, n, title)) in candidates.iter().enumerate() {
        let before = c > 0 && counting[c - 1];
        if before || counting.get(c) == Some(&true) {
            continue;
        }
        let in_order = (c > 0 && candidates[c - 1].1 + 1 == *n)
            || candidates.get(c + 1).is_some_and(|next| next.1 == n + 1)
            || (candidates.len() == 1
                && *n == 1
                && numbered_title(&lines[*i].text()).is_some()
                && (lines[*i].stands_out() || lines[*i].new_page));
        if in_order {
            found = true;
            marks[*i] =
                if as_scenes { Mark::Break } else { Mark::Chapter { title: title.clone(), counted: true } };
        }
    }
    found
}

/// Without any heading, every page break starts a chapter.
fn mark_pages(lines: &[Line], marks: &mut [Mark], short_front: usize) {
    let first = marks.iter().position(|m| *m == Mark::Text);
    let mut starts: Vec<usize> = (0..lines.len())
        .filter(|i| marks[*i] == Mark::Text && (lines[*i].new_page || Some(*i) == first))
        .collect();
    if starts.len() < 2 {
        return;
    }
    let words = |from: usize, to: usize| lines[from..to].iter().map(Line::words).sum::<usize>();
    if words(starts[0], starts[1]) < short_front {
        starts.remove(0);
    }
    for i in starts {
        let title_line = lines[i].like_a_title()
            && next_filled(marks, i).is_some_and(|n| marks[n] == Mark::Text && !lines[n].new_page);
        marks[i] = if title_line {
            Mark::Chapter { title: words::squeeze(&lines[i].text()), counted: true }
        } else {
            Mark::Opening
        };
    }
}

/// "Chapter 3" and below it "The Sea": the second line is the title.
fn mark_titles_below(lines: &[Line], marks: &mut [Mark]) {
    for i in 0..marks.len() {
        let chapter = match &marks[i] {
            Mark::Chapter { title, .. } if title.is_empty() => true,
            Mark::Part { title, .. } if title.is_empty() => false,
            _ => continue,
        };
        let Some(n) = next_filled(marks, i) else { continue };
        let is_title = match &marks[n] {
            Mark::Chapter { counted, .. } => chapter && !counted,
            Mark::Part { counted, .. } => !chapter && !counted,
            Mark::Heading(_) => chapter,
            Mark::Text => {
                lines[n].like_a_title()
                    && !lines[n].new_page
                    && next_filled(marks, n)
                        .is_some_and(|m| matches!(marks[m], Mark::Text | Mark::Chapter { .. }))
            }
            _ => false,
        };
        if is_title {
            let title = words::squeeze(&lines[n].text());
            marks[i] = if chapter {
                Mark::Chapter { title, counted: true }
            } else {
                Mark::Part { title, counted: true }
            };
            marks[n] = Mark::Used;
        }
    }
}

pub fn count(n: usize, what: &str) -> String {
    if n == 1 { format!("1 {what}") } else { format!("{n} {what}s") }
}

#[derive(Default)]
struct Open {
    part: Option<String>,
    title: String,
    scenes: Vec<Vec<Para>>,
    /// Text before the first heading, not a chapter of the author.
    front: bool,
}

impl Open {
    fn words(&self) -> usize {
        self.scenes.iter().flatten().map(|p| words::count(&p.text)).sum()
    }
    fn close(mut self) -> Chapter {
        self.scenes.retain(|s| !s.is_empty());
        let mut scenes: Vec<_> = self.scenes.into_iter().map(Into::into).collect();
        if scenes.is_empty() {
            scenes.push(Text::default());
        }
        Chapter { part: self.part, title: self.title, scenes }
    }
}

/// Comments and footnotes on lines that are not in the text of a scene, such as titles. The next
/// paragraph gets them.
#[derive(Default)]
struct Beside {
    on: Vec<On>,
    notes: Vec<Arc<Text>>,
}

impl Beside {
    fn take(&mut self, p: &Para, remarks: &Remarks) {
        self.on.extend(remarks.on(p));
        self.notes.extend_from_slice(&p.notes);
    }
    fn give(&mut self, p: &mut Para, word: fn(&str) -> Range<usize>, remarks: &mut Remarks) {
        if self.on.is_empty() && self.notes.is_empty() {
            return;
        }
        let word = word(&p.text);
        let on = self.on.drain(..).map(|on| (word.clone(), On { beside: true, ..on })).collect();
        // Too many for the memory: then they are among those without a place.
        _ = remarks.put(p, on);
        for note in self.notes.drain(..) {
            p.push_note(note, Format::default());
        }
    }
}

fn build(
    lines: Vec<Line>,
    marks: Vec<Mark>,
    scene_starts: &[bool],
    short_front: usize,
    remarks: &mut Remarks,
    out: &mut Manuscript,
) {
    let mut open: Option<Open> = None;
    let mut part: Option<String> = None;
    let mut beside = Beside::default();
    let mut moved_front = false;
    for (i, (line, mark)) in lines.into_iter().zip(marks).enumerate() {
        if !matches!(mark, Mark::Text | Mark::Heading(_) | Mark::Opening) {
            beside.take(&line.para, remarks);
        }
        match mark {
            Mark::Used | Mark::Blank => {}
            Mark::Break => {
                if let Some(o) = &mut open {
                    o.scenes.push(vec![]);
                }
            }
            Mark::Part { title, .. } => {
                out.chapters.extend(open.take().map(Open::close));
                if let Some(empty) = part.replace(title) {
                    out.chapters.push(Open { part: Some(empty), ..Open::default() }.close());
                }
            }
            Mark::Chapter { title, .. } => {
                let mut next = Open { part: part.take(), title, ..Open::default() };
                match open.take() {
                    Some(o) if o.front && o.words() < short_front => {
                        next.part = o.part;
                        next.scenes = o.scenes;
                        next.scenes.push(vec![]);
                        moved_front = true;
                    }
                    o => out.chapters.extend(o.map(Open::close)),
                }
                open = Some(next);
            }
            Mark::Text | Mark::Heading(_) | Mark::Opening => {
                if mark == Mark::Opening {
                    let front = open.take_if(|o| o.front && o.words() < short_front);
                    out.chapters.extend(open.take().map(Open::close));
                    moved_front |= front.is_some();
                    let next = || Open { part: part.take(), ..Open::default() };
                    open = Some(front.map_or_else(next, |f| Open { front: false, ..f }));
                }
                let o =
                    open.get_or_insert_with(|| Open { part: part.take(), front: true, ..Open::default() });
                if o.scenes.is_empty() || scene_starts[i] || mark == Mark::Opening {
                    o.scenes.push(vec![]);
                }
                let mut p = trimmed(line.para);
                if let Mark::Heading(level) = mark {
                    p.kind = ParaKind::Heading(level);
                }
                if !p.text.is_empty() && !p.is_block() {
                    beside.give(&mut p, first_word, remarks);
                }
                o.scenes.last_mut().expect("a scene was just added").push(p);
            }
        }
    }
    if let Some(last) = open
        .iter_mut()
        .flat_map(|o| o.scenes.iter_mut().flatten())
        .rfind(|p| !p.text.is_empty() && !p.is_block())
    {
        beside.give(last, last_word, remarks);
    }
    out.notes.extend(
        beside
            .notes
            .iter()
            .map(|n| format!("A footnote has no place in the text: “{}”", n.readable().join(" "))),
    );
    out.chapters.extend(open.map(Open::close));
    if let Some(part) = part {
        out.chapters.push(Open { part: Some(part), ..Open::default() }.close());
    }
    if moved_front {
        out.notes.push("The text before the first chapter is now its first scene".into());
    }
}

#[cfg(test)]
mod tests;
