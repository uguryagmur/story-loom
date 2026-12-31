//! Makes the parts, chapters and scenes out of the marked lines.

use super::{Line, Mark};
use crate::import::pieces::{first_word, last_word, trimmed};
use crate::import::remarks::{On, Remarks};
use crate::import::{Chapter, Manuscript, Notice, words};
use loom_core::{Format, Para, ParaKind, Text};
use std::{ops::Range, sync::Arc};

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
    fn take(&mut self, p: &Para, remarks: &mut Remarks) {
        self.on.extend(remarks.taken_from(p));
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

/// Puts the lines into chapters and scenes, as their marks say.
pub fn build(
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
    out.notes.extend(beside.notes.iter().map(|n| Notice::LostFootnote(n.readable().join(" "))));
    out.chapters.extend(open.map(Open::close));
    if let Some(part) = part {
        out.chapters.push(Open { part: Some(part), ..Open::default() }.close());
    }
    if moved_front {
        out.notes.push(Notice::FrontInChapter);
    }
}
