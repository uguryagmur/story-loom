//! Lays the notes into as few rows as possible, important ones on top.

use crate::i18n::tr;
use loom_core::{Rgb, Span, StoryNote, StoryNoteId, story::Story};
use std::{cmp::Reverse, ops::Range};

/// More notes than this on one spot are only counted there.
pub const ROWS: usize = 6;

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// `None` for a note that is not in the book yet.
    pub id: Option<StoryNoteId>,
    pub title: String,
    pub important: bool,
    pub color: Rgb,
    pub scenes: Range<usize>,
    /// Whether it goes on before the first and after the last scene.
    pub open: [bool; 2],
    pub row: usize,
}
impl Item {
    /// A note about one scene is a pin.
    pub fn is_pin(&self) -> bool {
        self.scenes.len() == 1 && self.open == [false, false]
    }
}

/// Notes that found no room, all on one spot.
#[derive(Clone, Debug, PartialEq)]
pub struct Crowd {
    pub scenes: Range<usize>,
    pub notes: Vec<StoryNoteId>,
}

#[derive(Default)]
pub struct Packed {
    /// By row, and in each row from left to right.
    pub items: Vec<Item>,
    pub rows: usize,
    pub crowds: Vec<Crowd>,
}

/// The scenes a note is about. If they were moved and it now ends before it starts, it is
/// about what lies in between. If they are all deleted, it stays beside its old place, so that
/// she can choose others. `None` if they are in books that are switched off.
pub fn scenes_of(story: &Story, span: &Span) -> Option<Range<usize>> {
    let turned = || {
        let ends = [span.until?, span.from?].map(|s| story.position(s));
        (ends[0]? < ends[1]?).then_some(ends[0]?..ends[1]? + 1)
    };
    story.covered(span).or_else(turned).or_else(|| story.ends().beside(span).map(|at| at..at + 1))
}

/// The first words of a note without a title stand for it.
pub fn title_of(note: &StoryNote) -> String {
    let title = if note.title.trim().is_empty() { &note.text } else { &note.title };
    let words = title.split_whitespace().take(12).collect::<Vec<_>>().join(" ");
    if words.is_empty() { tr("Note without a title").into() } else { words }
}

pub fn pack<'a>(story: &Story, notes: impl Iterator<Item = (Option<StoryNoteId>, &'a StoryNote)>) -> Packed {
    let item = |(id, note): (Option<StoryNoteId>, &StoryNote)| {
        Some(Item {
            id,
            title: title_of(note),
            important: note.important,
            color: note.color,
            scenes: scenes_of(story, &note.span)?,
            open: [note.span.from, note.span.until].map(|end| story.ends().is_open(end)),
            row: 0,
        })
    };
    let mut items: Vec<Item> = notes.filter_map(item).collect();
    // One that is just being written has to be seen in any case.
    items.sort_by_key(|i| (i.id.is_some(), !i.important, i.scenes.start, Reverse(i.scenes.end)));
    // What a title needs when the whole story is on screen, if there is that much room.
    let label = story.scenes.len().div_ceil(12).min(2 * story.scenes.len() / items.len().max(1));
    let mut rows: Vec<Vec<Range<usize>>> = vec![];
    let mut packed = Packed::default();
    let mut left: Vec<Item> = vec![];
    for mut item in items {
        let roomy = item.scenes.start..item.scenes.end.max(item.scenes.start + label);
        let free = |r: &[Range<usize>], new: &Range<usize>, wide: bool| {
            r.iter().all(|o| {
                let end = if wide { o.end.max(o.start + label) } else { o.end };
                end <= new.start || new.end <= o.start
            })
        };
        let row = rows
            .iter()
            .position(|r| free(r, &roomy, true))
            .or((rows.len() < ROWS).then_some(rows.len()))
            .or_else(|| rows.iter().position(|r| free(r, &item.scenes, false)));
        let Some(row) = row else {
            left.push(item);
            continue;
        };
        if row == rows.len() {
            rows.push(vec![]);
        }
        rows[row].push(item.scenes.clone());
        item.row = row;
        packed.items.push(item);
    }
    packed.rows = rows.len();
    packed.items.sort_by_key(|i| (i.row, i.scenes.start));
    left.sort_by_key(|i| i.scenes.start);
    for item in left {
        let Some(id) = item.id else { continue };
        match packed.crowds.last_mut().filter(|c| item.scenes.start < c.scenes.end) {
            Some(c) => {
                // The spot they share is where all of them are.
                c.scenes = item.scenes.start..c.scenes.end.min(item.scenes.end);
                c.notes.push(id);
            }
            None => packed.crowds.push(Crowd { scenes: item.scenes, notes: vec![id] }),
        }
    }
    packed
}

/// What the mouse holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    From,
    Whole,
    Until,
}

/// The scenes of a note after pulling `part` by some scenes. Open ends stay where they are
/// unless they are pulled themselves.
pub fn pulled(old: &Range<usize>, open: [bool; 2], part: Part, by: isize, count: usize) -> Range<usize> {
    let to = |at: usize, by: isize| (at as isize + by).max(0) as usize;
    match part {
        Part::From => to(old.start, by).min(old.end - 1)..old.end,
        Part::Until => old.start..to(old.end, by).clamp(old.start + 1, count),
        Part::Whole => match open {
            [true, true] => old.clone(),
            [true, false] => old.start..to(old.end, by).clamp(old.start + 1, count),
            [false, true] => to(old.start, by).min(old.end - 1)..old.end,
            [false, false] => {
                let start = to(old.start, by).min(count - old.len());
                start..start + old.len()
            }
        },
    }
}

/// Writes new scenes into the span of a note. An end that has not moved stays as it was: it
/// may be open or in a book that is not on screen.
pub fn write(story: &Story, span: &mut Span, old: &Range<usize>, new: &Range<usize>) {
    let turned = story.covered(span).is_none();
    let scene = |at: usize| story.scenes.get(at).map(|s| s.id);
    if turned || old.start != new.start {
        span.from = scene(new.start);
    }
    if turned || old.end != new.end {
        span.until = scene(new.end - 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use loom_core::{Book, Counts, moment::Order};

    fn story(b: &Book) -> Story {
        Story::new(b, Order::Reading, &mut Counts::default(), |_| true)
    }
    fn notes(b: &Book) -> impl Iterator<Item = (Option<StoryNoteId>, &StoryNote)> {
        b.notes.iter().map(|(id, n)| (Some(*id), n))
    }
    fn span(b: &Book, from: usize, until: usize) -> Span {
        let scenes = b.scenes();
        Span { from: Some(scenes[from]), until: Some(scenes[until]) }
    }
    /// A series without notes but the ones about these scenes.
    fn with(spans: &[(usize, usize, bool)]) -> (Book, Vec<StoryNoteId>) {
        let mut b = sample::series();
        b.notes.clear();
        let mut ids = vec![];
        for (from, until, important) in spans {
            let (id, span) = (b.new_id(), span(&b, *from, *until));
            b.notes.insert(id, StoryNote { span, important: *important, ..StoryNote::default() });
            ids.push(id);
        }
        (b, ids)
    }

    #[test]
    fn few_rows_with_the_important_ones_on_top() {
        let b = sample::series();
        let p = pack(&story(&b), notes(&b));
        assert_eq!((p.items.len(), p.rows, p.crowds.len()), (7, 3, 0));
        let row = |title: &str| p.items.iter().find(|i| i.title == title).unwrap().row;
        assert_eq!((row("Suna lies"), row("Viola changes sides")), (0, 0));
        assert!(p.items.iter().filter(|i| i.important).all(|i| i.row < 2));
        for pair in p.items.windows(2).filter(|w| w[0].row == w[1].row) {
            assert!(pair[0].scenes.end <= pair[1].scenes.start, "nothing covers anything");
        }
        let huge = sample::huge(5);
        let p = pack(&story(&huge), notes(&huge));
        assert_eq!(p.items.len() + p.crowds.iter().map(|c| c.notes.len()).sum::<usize>(), 200);
        assert!(p.rows <= ROWS);
    }

    #[test]
    #[ignore = "timing: tools/test.py --speed"]
    fn speed_of_packing() {
        let b = sample::huge(5);
        let story = story(&b);
        let start = std::time::Instant::now();
        let packed = pack(&story, notes(&b));
        let took = start.elapsed().as_secs_f64() * 1000.0;
        println!("{} rows in {took:.2} ms", packed.rows);
        assert!(took < 15.0);
    }

    #[test]
    fn too_many_on_one_spot_are_counted() {
        let mut spans = vec![(10, 20, false); 8];
        spans.push((12, 13, true));
        spans.push((40, 41, false));
        let (b, ids) = with(&spans);
        let p = pack(&story(&b), notes(&b));
        assert_eq!((p.rows, p.items.len()), (ROWS, 7));
        assert_eq!(p.items[0].id, Some(ids[8]), "the important one is seen first");
        assert_eq!(p.crowds.len(), 1);
        assert_eq!((p.crowds[0].scenes.clone(), p.crowds[0].notes.len()), (10..21, 3));
    }

    #[test]
    fn deleted_moved_and_hidden_scenes() {
        let (mut b, ids) = with(&[(5, 9, false), (3, 3, false)]);
        let scenes = b.scenes();
        b.trash_node(scenes[9]);
        let of = |b: &Book, i: usize| scenes_of(&story(b), &b.notes[&ids[i]].span);
        assert_eq!(of(&b, 0), Some(5..9), "until the scene before");
        let p = pack(&story(&b), notes(&b));
        assert_eq!(p.items.iter().map(Item::is_pin).collect::<Vec<_>>(), [true, false]);
        assert_eq!(p.items[1].open, [false, false]);
        for s in &scenes[5..9] {
            b.trash_node(*s);
        }
        assert_eq!(story(&b).covered(&b.notes[&ids[0]].span), None);
        assert_eq!(of(&b, 0), Some(5..6), "beside its old place");
        b.empty_trash();
        assert_eq!(pack(&story(&b), notes(&b)).items.len(), 2);

        let (mut b, ids) = with(&[(5, 9, false)]);
        b.move_in_story(b.scenes()[9], 0);
        let happens = Story::new(&b, Order::Story, &mut Counts::default(), |_| true);
        let from = happens.position(b.scenes()[5]).unwrap();
        assert_eq!(scenes_of(&happens, &b.notes[&ids[0]].span), Some(0..from + 1), "turned around");

        let last = b.volumes()[2];
        let third = Story::new(&b, Order::Reading, &mut Counts::default(), |v| v == last);
        assert_eq!(scenes_of(&third, &b.notes[&ids[0]].span), None);
    }

    #[test]
    fn pulling_keeps_open_ends_and_stays_on_the_line() {
        let fixed = [false, false];
        assert_eq!(pulled(&(3..6), fixed, Part::Whole, 2, 10), 5..8);
        assert_eq!(pulled(&(3..6), fixed, Part::Whole, 99, 10), 7..10);
        assert_eq!(pulled(&(3..6), fixed, Part::Whole, -99, 10), 0..3);
        assert_eq!(pulled(&(3..6), fixed, Part::From, 99, 10), 5..6);
        assert_eq!(pulled(&(3..6), fixed, Part::From, -2, 10), 1..6);
        assert_eq!(pulled(&(3..6), fixed, Part::Until, -99, 10), 3..4);
        assert_eq!(pulled(&(3..6), fixed, Part::Until, 99, 10), 3..10);
        assert_eq!(pulled(&(3..10), [false, true], Part::Whole, 2, 10), 5..10);
        assert_eq!(pulled(&(0..6), [true, false], Part::Whole, 2, 10), 0..8);
        assert_eq!(pulled(&(0..10), [true, true], Part::Whole, 2, 10), 0..10);
    }

    #[test]
    fn only_the_end_that_moved_is_written() {
        let (b, ids) = with(&[(5, 9, false)]);
        let (s, scenes) = (story(&b), b.scenes());
        let mut open = Span { from: Some(scenes[5]), until: None };
        write(&s, &mut open, &(5..55), &(7..55));
        assert_eq!(open, Span { from: Some(scenes[7]), until: None });
        let mut both = b.notes[&ids[0]].span;
        write(&s, &mut both, &(5..10), &(6..11));
        assert_eq!(both, span(&b, 6, 10));
        let mut turned = span(&b, 9, 5);
        write(&s, &mut turned, &(5..10), &(5..12));
        assert_eq!(turned, span(&b, 5, 11));
    }
}
