//! Which places get a lane, and the way of the story from one to the next.

use loom_core::{
    Rgb, SheetId,
    story::{Story, ThreadId},
};
use std::{cmp::Reverse, ops::Range};

/// So many lanes until the author asks for the rest.
pub const FEW: usize = 8;

pub struct Lane {
    pub id: SheetId,
    pub name: String,
    pub color: Rgb,
    pub scenes: usize,
    /// Scenes here that follow each other without another place in between.
    pub runs: Vec<Range<usize>>,
}

/// The story leaves one block and goes on in the next one, `from.1` and `to.1` being the end
/// and the start of these blocks. The lanes are counted among those that are shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub from: (usize, usize),
    pub to: (usize, usize),
}

/// All places by first appearance; those where nothing happens yet come last.
pub fn lanes(story: &Story) -> Vec<Lane> {
    let mut threads: Vec<_> = story.places.iter().collect();
    threads.sort_by_key(|t| t.scenes.first().copied().unwrap_or(u32::MAX));
    let lane = |t: &loom_core::story::Thread| {
        let ThreadId::Place(id) = t.id else { return None };
        let mut runs: Vec<Range<usize>> = vec![];
        for at in t.scenes.iter().map(|s| *s as usize) {
            match runs.last_mut().filter(|r| r.end == at) {
                Some(run) => run.end = at + 1,
                None => runs.push(at..at + 1),
            }
        }
        Some(Lane { id, name: t.name.clone(), color: t.color, scenes: t.scenes.len(), runs })
    };
    threads.into_iter().filter_map(lane).collect()
}

/// The lanes to show: all, or those with most scenes and the selected one.
pub fn rows(lanes: &[Lane], all: bool, selected: Option<SheetId>) -> Vec<usize> {
    let mut rows: Vec<usize> = (0..lanes.len()).collect();
    if !all {
        rows.sort_by_key(|i| Reverse(lanes[*i].scenes));
        let mut nth = 0;
        rows.retain(|i| {
            nth += 1;
            nth <= FEW || selected == Some(lanes[*i].id)
        });
        rows.sort_unstable();
    }
    rows
}

/// The way of the story through the lanes that are shown, in order.
pub fn steps(lanes: &[Lane], rows: &[usize]) -> Vec<Step> {
    let mut stops: Vec<(Range<usize>, usize)> = vec![];
    for (row, lane) in rows.iter().enumerate() {
        stops.extend(lanes[*lane].runs.iter().map(|run| (run.clone(), row)));
    }
    stops.sort_unstable_by_key(|s| s.0.start);
    let step = |s: &[(Range<usize>, usize)]| Step { from: (s[0].1, s[0].0.end), to: (s[1].1, s[1].0.start) };
    stops.windows(2).map(step).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use loom_core::{Book, Counts, SheetKind, moment::Order};

    fn story(b: &Book) -> Story {
        Story::new(b, Order::Reading, &mut Counts::default(), |_| true)
    }

    #[test]
    fn places_are_sorted_by_first_appearance() {
        let mut b = sample::series();
        let new = b.add_sheet(SheetKind::Place, "Çeşme");
        let lanes = lanes(&story(&b));
        let names: Vec<_> = lanes.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names[..4], ["The lighthouse", "Kızılada harbour", "The archive", "Open sea"]);
        assert_eq!(lanes.last().unwrap().id, new, "nothing happens there yet");
        assert_eq!(lanes[0].runs[..3], [0..3, 9..12, 22..23]);
        assert!(lanes.iter().all(|l| l.runs.iter().map(Range::len).sum::<usize>() == l.scenes));
    }

    #[test]
    fn the_most_used_lanes_and_the_selected_one_are_shown() {
        let lanes = lanes(&story(&sample::huge(1)));
        let few = rows(&lanes, false, None);
        assert_eq!(few.len(), FEW);
        assert!(few.is_sorted(), "still by first appearance");
        let least = few.iter().map(|i| lanes[*i].scenes).min().unwrap();
        let other = (0..lanes.len()).find(|i| !few.contains(i)).unwrap();
        assert!(lanes[other].scenes <= least);
        let more = rows(&lanes, false, Some(lanes[other].id));
        assert!(more.len() == FEW + 1 && more.contains(&other));
        assert_eq!(rows(&lanes, true, None).len(), lanes.len());
    }

    #[test]
    #[ignore = "timing: tools/test.py --speed"]
    fn speed_of_the_lanes() {
        let story = story(&sample::huge(5));
        let start = std::time::Instant::now();
        let lanes = lanes(&story);
        let steps = steps(&lanes, &rows(&lanes, true, None));
        let took = start.elapsed().as_secs_f64() * 1000.0;
        println!("{} steps in {took:.2} ms", steps.len());
        assert!(took < 15.0);
    }

    #[test]
    fn the_story_goes_from_block_to_block() {
        let mut b = sample::series();
        let scenes = b.scenes();
        b.node_mut(scenes[4]).place = None;
        let lanes = lanes(&story(&b));
        let steps = steps(&lanes, &rows(&lanes, true, None));
        // From the lighthouse to the harbour, and on there after a scene without a place.
        assert_eq!(steps[0], Step { from: (0, 3), to: (1, 3) });
        assert_eq!(steps[1], Step { from: (1, 4), to: (1, 5) });
        assert_eq!(steps.len() + 1, lanes.iter().map(|l| l.runs.len()).sum::<usize>());
        assert!(steps.is_sorted_by_key(|s| s.to.1));
    }
}
