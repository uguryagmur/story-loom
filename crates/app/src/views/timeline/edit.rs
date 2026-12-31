//! What the author can change on the timeline, as plain changes to the book.

use super::plan::{By, Key, holds};
use crate::tree;
use loom_core::{
    Beat, Book, Link, LinkId, Named, NodeId, NodeKind, PlotlineId, Rgb, SheetKind, Structure, moment::Order,
};

/// Next to another scene, before or after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beside {
    pub scene: NodeId,
    pub after: bool,
}

/// A place in the story, or in the manuscript, counted before the move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Story(usize),
    Reading(NodeId, usize),
}

fn reading_place(book: &Book, to: Beside) -> Option<(NodeId, usize)> {
    let parent = book.parent(to.scene)?;
    let index = book.children(parent).iter().position(|n| *n == to.scene)?;
    Some((parent, index + usize::from(to.after)))
}

/// Where a scene goes when it is dropped beside another one. `None` if it is there already.
pub fn destination(book: &Book, order: Order, id: NodeId, to: Beside) -> Option<Place> {
    let stays = |old: usize, new: usize| new == old || new == old + 1;
    match order {
        Order::Story => {
            let find = |id| book.story_order().iter().position(|s| *s == id);
            let new = find(to.scene)? + usize::from(to.after);
            (!stays(find(id)?, new)).then_some(Place::Story(new))
        }
        Order::Reading => {
            let (parent, new) = reading_place(book, to)?;
            let old = book.children(parent).iter().position(|n| *n == id);
            (!old.is_some_and(|old| stays(old, new))).then_some(Place::Reading(parent, new))
        }
    }
}

pub fn put(book: &mut Book, id: NodeId, to: Place) {
    match to {
        Place::Story(index) => book.move_in_story(id, index),
        // Only scenes move here, beside other scenes: they always fit.
        Place::Reading(parent, index) => _ = book.move_node(id, parent, index),
    }
}

/// Adds a scene beside another one in the shown order, or at the end of a book.
pub fn add_scene(
    book: &mut Book,
    volume: NodeId,
    order: Order,
    at: Option<Beside>,
    lane: Key,
) -> Option<NodeId> {
    let (parent, index) = match at {
        Some(at) => reading_place(book, at)?,
        None => {
            let (parent, index) = tree::place_after(book, &tree::rows(book), Some(volume), NodeKind::Scene);
            if book.node(parent).kind == NodeKind::Chapter {
                (parent, index)
            } else {
                (book.add_node(parent, usize::MAX, NodeKind::Chapter, "").ok()?, usize::MAX)
            }
        }
    };
    let id = book.add_node(parent, index, NodeKind::Scene, "").ok()?;
    if let Some(at) = at.filter(|_| order == Order::Story) {
        let index = book.story_order().iter().position(|s| *s == at.scene)?;
        book.move_in_story(id, index + usize::from(at.after));
    }
    set_lane(book, id, lane, true);
    Some(id)
}

/// Adds a scene to a lane or takes it out. Who tells a scene is in it, and who leaves it
/// no longer tells it.
pub fn set_lane(book: &mut Book, id: NodeId, key: Key, on: bool) {
    let place =
        matches!(key, Key::Sheet(s) if book.sheets.get(&s).is_some_and(|s| s.kind == SheetKind::Place));
    let n = book.node_mut(id);
    match (key, on) {
        (Key::Sheet(s), true) if place => n.place = Some(s),
        (Key::Sheet(s), true) => _ = n.characters.insert(s),
        (Key::Sheet(s), false) if place => n.place = n.place.filter(|p| *p != s),
        (Key::Sheet(s), false) => {
            n.characters.remove(&s);
            n.pov = n.pov.filter(|p| *p != s);
        }
        (Key::Plotline(p), true) => _ = n.plotlines.insert(p),
        (Key::Plotline(p), false) => _ = n.plotlines.remove(&p),
        (Key::Without, _) => {}
    }
}

/// Moves a card or knot from one lane to another. The point of view goes with it.
pub fn change_lane(book: &mut Book, id: NodeId, from: Key, to: Key) {
    let told = matches!((from, to), (Key::Sheet(a), Key::Sheet(_)) if book.node(id).pov == Some(a));
    set_lane(book, id, from, false);
    set_lane(book, id, to, true);
    if let (true, Key::Sheet(s)) = (told, to) {
        book.node_mut(id).pov = Some(s);
    }
}

/// Takes a scene out of all lanes of a kind.
pub fn clear_lanes(book: &mut Book, id: NodeId, by: By) {
    let n = book.node_mut(id);
    match by {
        By::Characters => {
            n.characters.clear();
            n.pov = None;
        }
        By::Plotlines => n.plotlines.clear(),
        By::Places => n.place = None,
    }
}

pub fn add_lane(book: &mut Book, by: By, name: &str) -> Key {
    match by {
        By::Characters => Key::Sheet(book.add_sheet(SheetKind::Character, name)),
        By::Places => Key::Sheet(book.add_sheet(SheetKind::Place, name)),
        By::Plotlines => Key::Plotline(add_plotline(book, name)),
    }
}
pub fn add_plotline(book: &mut Book, name: &str) -> PlotlineId {
    let (id, color) = (book.new_id(), Rgb::nth(book.plotlines.len()));
    book.plotlines.insert(id, Named { name: name.into(), color });
    id
}
/// Scenes of the manuscript in a lane.
pub fn used(book: &Book, key: Key) -> usize {
    book.story_order().iter().filter(|id| holds(book.node(**id), key)).count()
}

pub fn can_link(book: &Book, from: NodeId, to: NodeId) -> bool {
    from != to && !book.links.iter().any(|l| (l.from, l.to) == (from, to))
}
pub fn add_link(book: &mut Book, from: NodeId, to: NodeId) -> LinkId {
    let id = book.new_id();
    book.links.push(Link { id, from, to, note: String::new() });
    id
}
pub fn turn_link(book: &mut Book, id: LinkId) {
    if let Some(l) = book.links.iter_mut().find(|l| l.id == id) {
        (l.from, l.to) = (l.to, l.from);
    }
}

/// Adds a beat, with a structure around it if there is none, and returns its index.
pub fn add_beat(book: &mut Book, name: &str, structure: &str, at: f32) -> usize {
    let s = book.structure.get_or_insert_with(|| Structure { name: structure.into(), beats: vec![] });
    s.beats.push(Beat { name: name.into(), hint: String::new(), at });
    let last = s.beats.len() - 1;
    move_beat(book, last, at)
}
/// Moves a beat and returns its new index: beats stay in the order of the book.
pub fn move_beat(book: &mut Book, index: usize, at: f32) -> usize {
    let Some(s) = book.structure.as_mut().filter(|s| index < s.beats.len()) else { return index };
    let mut beat = s.beats.remove(index);
    beat.at = at.clamp(0.0, 1.0);
    let new = s.beats.iter().position(|b| b.at > beat.at).unwrap_or(s.beats.len());
    s.beats.insert(new, beat);
    new
}
pub fn remove_beat(book: &mut Book, index: usize) {
    if let Some(s) = book.structure.as_mut().filter(|s| index < s.beats.len()) {
        s.beats.remove(index);
        if s.beats.is_empty() {
            book.structure = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use loom_core::{SheetId, templates};

    fn before(scene: NodeId) -> Beside {
        Beside { scene, after: false }
    }
    fn after(scene: NodeId) -> Beside {
        Beside { scene, after: true }
    }

    #[test]
    fn moving_in_the_story_leaves_the_manuscript_alone() {
        let mut b = sample::book();
        let (read, story) = (b.scenes(), b.story_order().to_vec());
        for same in [before(story[2]), after(story[2]), after(story[1]), before(story[3])] {
            assert_eq!(destination(&b, Order::Story, story[2], same), None);
        }
        let to = destination(&b, Order::Story, story[2], after(story[4])).unwrap();
        put(&mut b, story[2], to);
        assert_eq!(b.story_order()[4], story[2]);
        assert_eq!(b.scenes(), read);
        b.check();
    }

    #[test]
    fn moving_in_the_manuscript_can_change_the_chapter() {
        let mut b = sample::book();
        let (s, story) = (b.scenes(), b.story_order().to_vec());
        // Scene 2 starts its chapter. After scene 1 is the same place, but in the chapter before.
        assert_eq!(destination(&b, Order::Reading, s[2], before(s[3])), None);
        let to = destination(&b, Order::Reading, s[2], after(s[1])).unwrap();
        put(&mut b, s[2], to);
        assert_eq!(b.scenes(), s, "the order is the same");
        assert_eq!(b.parent(s[2]), b.parent(s[1]));
        let to = destination(&b, Order::Reading, s[7], before(s[0])).unwrap();
        put(&mut b, s[7], to);
        assert_eq!((b.scenes()[0], b.story_order()), (s[7], &story[..]));
        b.check();
    }

    #[test]
    fn new_scenes_land_where_the_author_points() {
        let mut b = sample::book();
        let suna = Key::Sheet(*b.sheets.keys().nth(1).unwrap());
        let (first, story) = (b.first(), b.story_order().to_vec());
        let id = add_scene(&mut b, first, Order::Story, Some(before(story[0])), suna).unwrap();
        assert_eq!(b.story_order()[..2], [id, story[0]]);
        assert_eq!(b.parent(id), b.parent(story[0]));
        assert!(holds(b.node(id), suna));
        let read = b.scenes();
        let id = add_scene(&mut b, first, Order::Reading, Some(after(read[1])), Key::Without).unwrap();
        assert_eq!(b.scenes()[2], id);
        let id = add_scene(&mut b, first, Order::Story, None, Key::Without).unwrap();
        assert_eq!(b.scenes().last(), Some(&id));
        let mut empty = Book::default();
        let blank = empty.first();
        add_scene(&mut empty, blank, Order::Story, None, Key::Without).unwrap();
        assert_eq!((empty.children(empty.first()).len(), empty.scenes().len()), (1, 1));
        let two = b.add_volume(1, "Two");
        b.add_volume(2, "Three");
        let id = add_scene(&mut b, two, Order::Story, None, Key::Without).unwrap();
        assert_eq!(b.scenes_in(two), [id], "in the book that is shown");
        b.check();
        empty.check();
    }

    #[test]
    fn lanes_change_characters_places_and_plotlines() {
        let mut b = sample::book();
        let s = b.scenes()[1]; // told by Suna, with Ela, in the lighthouse
        let ids: Vec<SheetId> = b.sheets.keys().copied().collect();
        let [ela, suna, ilyas] = [ids[0], ids[1], ids[2]];
        change_lane(&mut b, s, Key::Sheet(suna), Key::Sheet(ilyas));
        assert_eq!((b.node(s).pov, &b.node(s).characters), (Some(ilyas), &[ela, ilyas].into()));
        set_lane(&mut b, s, Key::Sheet(ilyas), false);
        assert_eq!((b.node(s).pov, &b.node(s).characters), (None, &[ela].into()));
        clear_lanes(&mut b, s, By::Characters);
        assert!(b.node(s).characters.is_empty());
        change_lane(&mut b, s, Key::Sheet(ids[4]), Key::Sheet(ids[6]));
        assert_eq!(b.node(s).place, Some(ids[6]));
        let line = add_lane(&mut b, By::Plotlines, "Deniz feneri");
        change_lane(&mut b, s, Key::Without, line);
        assert_eq!((used(&b, line), b.node(s).plotlines.len()), (1, 3));
    }

    #[test]
    fn links_are_made_once_and_can_be_turned() {
        let mut b = sample::book();
        let s = b.scenes();
        assert!(!can_link(&b, s[0], s[0]) && !can_link(&b, s[0], s[7]) && can_link(&b, s[7], s[0]));
        let id = add_link(&mut b, s[1], s[2]);
        turn_link(&mut b, id);
        let l = b.links.last().unwrap();
        assert_eq!((l.id, l.from, l.to), (id, s[2], s[1]));
    }

    #[test]
    fn beats_stay_in_order() {
        let mut b = sample::book();
        b.structure = templates::structures(|text| crate::i18n::tr_in(b.language, text)).into_iter().next();
        let names = |b: &Book| -> Vec<String> {
            b.structure.iter().flat_map(|s| &s.beats).map(|b| b.name.clone()).collect()
        };
        let old = names(&b);
        assert_eq!(move_beat(&mut b, 0, 2.0), old.len() - 1);
        assert_eq!(names(&b).last(), old.first());
        assert_eq!(b.structure.as_ref().unwrap().beats.last().unwrap().at, 1.0);
        assert_eq!(move_beat(&mut b, 99, 0.5), 99);
        for _ in &old {
            remove_beat(&mut b, 0);
        }
        assert_eq!(b.structure, None);
        assert_eq!(add_beat(&mut b, "Dönüm noktası", "Kendi yapım", 0.4), 0);
        assert_eq!(add_beat(&mut b, "Açılış", "", 0.1), 0);
        assert_eq!(b.structure.unwrap().name, "Kendi yapım");
    }
}
