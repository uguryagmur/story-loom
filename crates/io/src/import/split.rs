//! Finds title, parts, chapters and scenes in a list of paragraphs. Shared by all readers.
//!
//! Every word arrives in the title, a part or chapter title or a scene. Only numbers that the
//! app writes itself ("Chapter 3") and scene marks ("***") are left out.

use super::words::{self, Kind};
use super::{Chapter, Manuscript};
use loom_core::{Align, CommentId, Para, ParaKind, Style};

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
    fn is_blank(&self) -> bool {
        self.para.text.trim().is_empty() && !self.para.is_block() && !self.numbered
    }
    fn is_text(&self) -> bool {
        self.role == Role::Text && !self.para.is_block() && !self.is_blank()
    }
    /// Centred, bold or in capitals, the way people make headings without styles.
    fn stands_out(&self) -> bool {
        let p = &self.para;
        let bold = || {
            p.segments().iter().all(|(r, f)| f.style.has(Style::BOLD) || p.text[r.clone()].trim().is_empty())
        };
        let capitals = || !p.text.chars().any(char::is_lowercase) && p.text.chars().any(char::is_uppercase);
        p.align == Align::Center || capitals() || bold()
    }
    /// Short, standing out and not a sentence.
    fn like_a_title(&self) -> bool {
        let text = self.para.text.trim();
        self.is_text()
            && self.para.kind == ParaKind::Body
            && text.split_whitespace().count() <= 8
            && text.chars().any(char::is_alphanumeric)
            && !text.ends_with(['.', ',', ';', ':', '!', '?', '…', '"', '”', '’', '»'])
            && self.stands_out()
    }
}

/// What a line does to the book.
#[derive(Clone, Debug, Default, PartialEq)]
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

pub fn split(mut lines: Vec<Line>) -> Manuscript {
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
            l if l.is_text() && words::is_ornament(&l.para.text) => Mark::Break,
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
    let mut short_front = 150;
    let has_chapters = marks.iter().any(|m| matches!(m, Mark::Chapter { .. }));
    if !mark_numbers(&lines, &mut marks, has_chapters) && !has_chapters {
        short_front = 30;
        mark_pages(&lines, &mut marks, short_front);
    }
    mark_titles_below(&lines, &mut marks);
    let scene_starts = find_scenes(&lines, &marks, &mut out.notes);
    build(lines, marks, &scene_starts, short_front, &mut out);
    out
}

fn next_filled(marks: &[Mark], after: usize) -> Option<usize> {
    (after + 1..marks.len()).find(|i| marks[*i] != Mark::Blank)
}

/// "Chapter 3" and the like in ordinary paragraphs.
fn typed_headings(lines: &[Line], marks: &[Mark]) -> Vec<(usize, Mark)> {
    let mut found: Vec<(usize, Mark)> = vec![];
    for (i, l) in lines.iter().enumerate() {
        if marks[i] != Mark::Text || !l.is_text() {
            continue;
        }
        let Some(h) = words::heading(&l.para.text) else { continue };
        if h.loose && !l.stands_out() && !l.new_page {
            continue;
        }
        let mark = match h.kind {
            Kind::Part => Mark::Part { title: h.title, counted: true },
            _ => Mark::Chapter { title: h.title, counted: true },
        };
        found.push((i, mark));
    }
    // Three or more in a row are a table of contents typed by hand.
    let follows: Vec<bool> = found.windows(2).map(|w| next_filled(marks, w[0].0) == Some(w[1].0)).collect();
    let in_list = |n: usize| {
        let before = follows[..n].iter().rev().take_while(|f| **f).count();
        let after = follows[n..].iter().take_while(|f| **f).count();
        before + after >= 2
    };
    // The last line of such a list can be the first real heading.
    let real = |n: usize| {
        let ends_list = follows.get(n) != Some(&true);
        !in_list(n) || (ends_list && found[..n].iter().any(|(_, m)| *m == found[n].1))
    };
    let keep: Vec<bool> = (0..found.len()).map(real).collect();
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
    let mut end = 0;
    let mut title: Vec<String> = vec![];
    for i in titles {
        let start = title.is_empty() && headings.first().is_none_or(|h| i < h.0);
        let goes_on = !title.is_empty() && marks[end + 1..i].iter().all(|m| *m == Mark::Blank);
        if !as_chapters && (start || goes_on) {
            title.push(words::squeeze(&lines[i].para.text));
            marks[i] = Mark::Used;
            end = i;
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
        && words::heading(&lines[i].para.text).is_none()
    {
        // One highest heading before all others, as in "# Title".
        marks[i] = Mark::Used;
        return words::squeeze(&lines[i].para.text);
    }
    title.join(" ")
}

/// Turns headings made with styles into parts, chapters and headings inside scenes.
fn mark_styled(lines: &[Line], marks: &mut [Mark]) {
    let headings: Vec<(usize, u8, Option<words::Heading>)> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, l)| match l.role {
            Role::Heading(n) if marks[i] == Mark::Text => Some((i, n, words::heading(&l.para.text))),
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

    let mut last_number = 0;
    for (n, (i, level, heading)) in headings.iter().enumerate() {
        if *level > chapter_level {
            marks[*i] = Mark::Heading((level - chapter_level).min(3));
            continue;
        }
        let text = words::squeeze(&lines[*i].para.text);
        let (title, number) = match heading {
            Some(h) => (h.title.clone(), h.number),
            None => match words::numbered(&text) {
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
            let (n, title) = words::numbered(&l.para.text)?;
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
            || (candidates.len() == 1 && *n == 1 && (lines[*i].stands_out() || lines[*i].new_page));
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
    let words = |from: usize, to: usize| {
        lines[from..to].iter().map(|l| l.para.text.split_whitespace().count()).sum::<usize>()
    };
    if words(starts[0], starts[1]) < short_front {
        starts.remove(0);
    }
    for i in starts {
        let title_line = lines[i].like_a_title()
            && next_filled(marks, i).is_some_and(|n| marks[n] == Mark::Text && !lines[n].new_page);
        marks[i] = if title_line {
            Mark::Chapter { title: words::squeeze(&lines[i].para.text), counted: true }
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
            let title = words::squeeze(&lines[n].para.text);
            marks[i] = if chapter {
                Mark::Chapter { title, counted: true }
            } else {
                Mark::Part { title, counted: true }
            };
            marks[n] = Mark::Used;
        }
    }
}

/// Scenes that start after a page break or after more empty lines than usual.
fn find_scenes(lines: &[Line], marks: &[Mark], notes: &mut Vec<String>) -> Vec<bool> {
    // Every paragraph that follows another one in the same chapter, with the empty lines between.
    let mut gaps: Vec<(usize, usize)> = vec![];
    let mut empty = None;
    for (i, mark) in marks.iter().enumerate() {
        match mark {
            Mark::Blank => empty = empty.map(|n: usize| n + 1),
            Mark::Text | Mark::Heading(_) | Mark::Opening => {
                if let Some(n) = empty
                    && *mark != Mark::Opening
                {
                    gaps.push((i, n));
                }
                empty = Some(0);
            }
            _ => empty = None,
        }
    }
    let dense = gaps.iter().filter(|g| g.1 == 0).count() * 2 >= gaps.len();
    let limit = if dense { 2 } else { 3 };
    let mut starts = vec![false; lines.len()];
    let mut page = 0;
    let mut single = 0;
    for (i, empty) in gaps {
        let new_page = lines[i].new_page;
        page += usize::from(new_page);
        starts[i] = new_page || empty >= limit;
        single += usize::from(dense && empty == 1 && !new_page);
    }
    if page > 0 {
        notes.push(format!("{} inside a chapter became new scenes", count(page, "page break")));
    }
    if single > 0 {
        notes.push(format!(
            "{} left out; if they separated scenes, split the scenes there",
            if single == 1 { "1 empty line was".into() } else { format!("{single} single empty lines were") }
        ));
    }
    starts
}

pub fn count(n: usize, what: &str) -> String {
    if n == 1 { format!("1 {what}") } else { format!("{n} {what}s") }
}

/// The paragraph without spaces and tabs around it: indents come from the style of the book.
fn trimmed(p: Para) -> Para {
    let text = p.text.trim();
    if text.len() == p.text.len() {
        return p;
    }
    let start = p.text.len() - p.text.trim_start().len();
    let mut out = Para { kind: p.kind, align: p.align, ..Para::default() };
    out.push_from(&p, start..start + text.len());
    out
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
        self.scenes.iter().flatten().map(|p| p.text.split_whitespace().count()).sum()
    }
    fn close(mut self) -> Chapter {
        self.scenes.retain(|s| !s.is_empty());
        let mut scenes: Vec<_> = self.scenes.into_iter().map(Into::into).collect();
        if scenes.is_empty() {
            scenes.push(loom_core::Text::default());
        }
        Chapter { part: self.part, title: self.title, scenes }
    }
}

fn build(
    lines: Vec<Line>,
    marks: Vec<Mark>,
    scene_starts: &[bool],
    short_front: usize,
    out: &mut Manuscript,
) {
    let mut open: Option<Open> = None;
    let mut part: Option<String> = None;
    let mut comment: Option<CommentId> = None;
    let mut moved_front = false;
    for (i, (line, mark)) in lines.into_iter().zip(marks).enumerate() {
        if matches!(mark, Mark::Used | Mark::Part { .. } | Mark::Chapter { .. }) {
            comment = comment.or(line.para.marks.iter().find_map(|m| m.format.comment));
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
                    open = Some(front.map_or_else(Open::default, |f| Open { front: false, ..f }));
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
                if !p.text.is_empty()
                    && !p.is_block()
                    && let Some(id) = comment.take()
                {
                    let word = p.text.find(char::is_whitespace).unwrap_or(p.text.len());
                    p.format_range(0..word, |f| f.comment = f.comment.or(Some(id)));
                }
                o.scenes.last_mut().expect("a scene was just added").push(p);
            }
        }
    }
    out.chapters.extend(open.map(Open::close));
    if let Some(part) = part {
        out.chapters.push(Open { part: Some(part), ..Open::default() }.close());
    }
    if moved_front {
        out.notes.push("The text before the first chapter is now its first scene".into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(s: &str) -> Line {
        Line { para: Para::plain(s), ..Line::default() }
    }
    fn styled(level: u8, s: &str) -> Line {
        Line { role: Role::Heading(level), ..text(s) }
    }
    fn centred(s: &str) -> Line {
        let mut l = text(s);
        l.para.align = Align::Center;
        l
    }
    fn page(l: Line) -> Line {
        Line { new_page: true, ..l }
    }
    /// `part/title[scene|scene]` for every chapter; paragraphs are joined with a space.
    fn shape(lines: Vec<Line>) -> String {
        let m = split(lines);
        let chapters: Vec<String> = m
            .chapters
            .iter()
            .map(|c| {
                let part = c.part.as_ref().map_or(String::new(), |p| format!("{p}/"));
                let scenes: Vec<String> = c.scenes.iter().map(|s| s.plain().replace('\n', " ")).collect();
                format!("{part}{}[{}]", c.title, scenes.join("|"))
            })
            .collect();
        let title = if m.title.is_empty() { String::new() } else { format!("{}: ", m.title) };
        title + &chapters.join(" ")
    }
    fn typed(s: &str) -> String {
        shape(s.lines().map(text).collect())
    }

    #[test]
    fn one_level_of_headings_makes_chapters() {
        let lines = vec![
            styled(2, "Chapter 1: The Sea"),
            text("a"),
            styled(2, "Bölüm 2"),
            text("b"),
            styled(3, "x"),
            text("c"),
        ];
        assert_eq!(shape(lines), "The Sea[a] [b x c]");
        let lines = vec![
            styled(1, "1. The Sea"),
            text("a"),
            styled(1, "10. Yıl"),
            text("b"),
            styled(1, "III"),
            text("c"),
        ];
        assert_eq!(shape(lines), "The Sea[a] 10. Yıl[b] [c]");
    }

    #[test]
    fn two_levels_make_parts_and_chapters() {
        let lines = |last: &str| {
            vec![
                styled(1, "Prologue"),
                text("p"),
                styled(1, "Winter"),
                styled(2, "One"),
                text("a"),
                styled(2, "Snow"),
                text("b"),
                styled(1, "Part 2: Spring"),
                text("Epigraph."),
                styled(2, last),
                text("c"),
            ]
        };
        assert_eq!(shape(lines("Sun")), "Prologue[p] Winter/[a] Snow[b] Spring/Sun[Epigraph.|c]");
        // Headings below only some chapters stay in the text.
        let lines = vec![
            styled(1, "A"),
            styled(2, "x"),
            text("a"),
            styled(2, "y"),
            text("b"),
            styled(1, "B"),
            text("c"),
        ];
        assert_eq!(shape(lines), "A[x a y b] B[c]");
        let lines =
            vec![styled(1, "Chapter 1"), styled(2, "The Sea"), text("a"), styled(1, "Chapter 2"), text("b")];
        assert_eq!(shape(lines), "The Sea[a] [b]");
    }

    #[test]
    fn a_single_highest_heading_is_the_title() {
        let lines = |t| vec![styled(1, t), styled(2, "A"), text("a"), styled(2, "B"), text("b")];
        assert_eq!(shape(lines("Salt")), "Salt: A[a] B[b]");
        assert_eq!(shape(lines("Part One")), "/A[a] B[b]");
    }

    #[test]
    fn title_style() {
        let title = |s| Line { role: Role::Title, ..text(s) };
        assert_eq!(shape(vec![title("Tuz"), title("Yolu"), text("a")]), "Tuz Yolu: [a]");
        let lines = vec![title("One"), text("a"), title("Sea"), text("b"), title("Sky"), text("c")];
        assert_eq!(shape(lines), "[a] Sea[b] Sky[c]");
    }

    #[test]
    fn typed_headings_without_styles() {
        assert_eq!(
            typed("Prolog\np\nBÖLÜM BİR\na\n2. Bölüm: Deniz\nb\nEpilog\ne"),
            "Prolog[p] [a] Deniz[b] Epilog[e]"
        );
        assert_eq!(typed("Birinci Kısım\nBölüm 1\na\nBölüm 2\nb\nİkinci Kısım\nBölüm 3\nc"), "/[a] [b] /[c]");
        assert_eq!(
            typed("Chapter 1\nTHE SEA\nIt was cold.\nChapter 2\nHe said no."),
            "THE SEA[It was cold.] [He said no.]"
        );
        assert_eq!(
            typed("Chapter 1\na\nChapter two was hard to write.\nb"),
            "[a Chapter two was hard to write. b]"
        );
    }

    #[test]
    fn contents_typed_by_hand_are_not_chapters() {
        let list = "Bölüm 1\nBölüm 2\nBölüm 3\n\nBölüm 1\na\nBölüm 2\nb\nBölüm 3\nc";
        assert_eq!(typed(list), "[Bölüm 1 Bölüm 2 Bölüm 3|a] [b] [c]");
    }

    #[test]
    fn numbers_as_headings_or_scenes() {
        assert_eq!(typed("1\na\n2\nb\n1984\nc"), "[a] [b 1984 c]");
        assert_eq!(typed("IV\na\nV\nb"), "[a] [b]");
        assert_eq!(typed("a\nOne.\nTwo.\nThree.\nb"), "[a One. Two. Three. b]");
        assert_eq!(typed("Chapter 1\n1\na\n2\nb\nChapter 2\nc"), "[a|b] [c]");
        assert_eq!(shape(vec![centred("1. Sea"), text("a"), centred("2. Sky"), text("b")]), "Sea[a] Sky[b]");
        assert_eq!(typed("1. Buy milk\n2. Buy bread"), "[1. Buy milk 2. Buy bread]");
    }

    #[test]
    fn pages_as_chapters() {
        let long = "word ".repeat(40);
        let long = long.trim();
        let lines =
            vec![centred("Salt"), text("by Ela"), page(centred("The Sea")), text(long), page(text(long))];
        assert_eq!(shape(lines), format!("The Sea[Salt by Ela|{long}] [{long}]"));
        assert_eq!(shape(vec![text(long), page(text("b"))]), format!("[{long}] [b]"));
        let lines = vec![styled(1, "A"), text("a"), page(text("b")), page(styled(1, "B")), text("c")];
        assert_eq!(shape(lines), "A[a|b] B[c]");
    }

    #[test]
    fn scenes_by_marks_and_empty_lines() {
        assert_eq!(typed("a\n***\n\n#\nb\nc\n* * *"), "[a|b c]");
        assert_eq!(typed("a\nb\n\n\nc\nd\n\ne\nf"), "[a b|c d e f]");
        assert_eq!(typed("a\n\nb\n\nc\n\nd\n\n\n\ne"), "[a b c d|e]");
        assert_eq!(typed("\n\n\na\n\n\n"), "[a]");
    }

    #[test]
    fn nothing_and_only_headings() {
        assert_eq!(shape(vec![]), "");
        assert_eq!(typed("\n\n***\n"), "");
        assert_eq!(shape(vec![styled(1, "Part 1"), styled(1, "Part 2: End")]), "/[] End/[]");
        assert_eq!(shape(vec![styled(1, "Chapter 1"), styled(1, "Chapter 2")]), "[] []");
    }

    #[test]
    fn a_comment_on_a_heading_moves_to_the_text() {
        let mut h = styled(1, "Chapter 1");
        h.para.format_range(0..9, |f| f.comment = Some(CommentId(0)));
        let m = split(vec![h, text("  First words.")]);
        let p = m.chapters[0].scenes[0].para(0);
        assert_eq!((p.text.as_str(), p.marks[0].end), ("First words.", 5));
        assert_eq!(p.marks[0].format.comment, Some(CommentId(0)));
    }
}
