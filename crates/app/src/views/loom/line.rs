//! The story as one line, kept up to date with the book. Most changes touch a few scenes: then
//! only these are looked at again instead of the whole series.

use crate::tree;
use loom_core::{
    Book, Counts, Node, NodeId, NodeKind, Rgb, SheetKind,
    moment::Order,
    story::{Story, Thread, ThreadId},
};
use std::{
    collections::{BTreeSet, HashMap},
    rc::Rc,
    sync::Arc,
};

/// With more changed scenes than this, everything is made anew.
const FEW: usize = 200;

/// Names books, parts, chapters and scenes. They are counted once, and named when asked for.
#[derive(Default)]
pub struct Names {
    /// Of everything but scenes.
    numbers: HashMap<NodeId, Option<usize>>,
}

impl Names {
    fn new(book: &Book, branches: &[Branch]) -> Self {
        Self { numbers: tree::numbers(book, branches.iter().map(|b| (b.depth, b.id, &*b.node))) }
    }
    pub fn number(&self, id: NodeId) -> Option<usize> {
        self.numbers.get(&id).copied().flatten()
    }
    pub fn name(&self, book: &Book, id: NodeId) -> Option<String> {
        book.get(id).map(|_| tree::name(book, id, self.number(id)))
    }
    /// The name of what something is in.
    pub fn up(&self, book: &Book, id: NodeId) -> Option<String> {
        book.parent(id).filter(|up| self.numbers.contains_key(up)).and_then(|up| self.name(book, up))
    }
}

/// A book, part or chapter.
struct Branch {
    depth: usize,
    id: NodeId,
    node: Arc<Node>,
}

pub struct Line {
    pub story: Rc<Story>,
    /// The scenes of the story as they are in the book.
    pub nodes: Vec<Arc<Node>>,
    pub names: Rc<Names>,
    /// All books, parts and chapters.
    branches: Vec<Branch>,
    shelf: Vec<NodeId>,
    happens: Vec<NodeId>,
    order: Order,
    hidden: BTreeSet<NodeId>,
}

impl Line {
    pub fn new(book: &Book, counts: &mut Counts, order: Order, hidden: &BTreeSet<NodeId>) -> Self {
        let story = Story::new(book, order, counts, |v| !hidden.contains(&v));
        let node = |id: NodeId| book.get(id).cloned();
        let branch = |(depth, id)| {
            let node = node(id).filter(|n| n.kind != NodeKind::Scene)?;
            Some(Branch { depth, id, node })
        };
        let branches: Vec<_> = book.walk().into_iter().filter_map(branch).collect();
        Self {
            nodes: story.scenes.iter().filter_map(|s| node(s.id)).collect(),
            shelf: book.volumes().to_vec(),
            happens: book.story_order().to_vec(),
            story: Rc::new(story),
            hidden: hidden.clone(),
            names: Rc::new(Names::new(book, &branches)),
            branches,
            order,
        }
    }

    /// Takes over what has changed in the book. The story stays the same one if nothing in it
    /// is different.
    pub fn update(&mut self, book: &Book, counts: &mut Counts, order: Order, hidden: &BTreeSet<NodeId>) {
        let same = self.order == order && self.hidden == *hidden;
        if !same || !self.mend(book, counts) {
            *self = Self::new(book, counts, order, hidden);
        }
    }

    /// Returns false if more has changed than what is inside a few scenes.
    fn mend(&mut self, book: &Book, counts: &mut Counts) -> bool {
        if self.shelf != book.volumes() || self.happens != book.story_order() {
            return false;
        }
        let mut renamed = false;
        for Branch { id, node: old, .. } in &mut self.branches {
            let Some(new) = book.get(*id) else { return false };
            if !Arc::ptr_eq(old, new) {
                if old.children != new.children || old.kind != new.kind {
                    return false;
                }
                (*old, renamed) = (new.clone(), true);
            }
        }
        let mut changed = vec![];
        for (i, (stitch, old)) in self.story.scenes.iter().zip(&self.nodes).enumerate() {
            let Some(new) = book.get(stitch.id) else { return false };
            if !Arc::ptr_eq(old, new) {
                changed.push((i, new.clone()));
            }
        }
        if changed.len() > FEW || changed.iter().any(|(_, n)| n.kind != NodeKind::Scene) {
            return false;
        }

        let mut story = (*self.story).clone();
        for (i, node) in changed {
            let stitch = &mut story.scenes[i];
            (stitch.words, stitch.status) = (counts.words(book, stitch.id) as u32, node.status);
            let lists = [&mut story.plotlines, &mut story.characters, &mut story.places];
            for thread in lists.into_iter().flatten() {
                match (thread.scenes.binary_search(&(i as u32)), is_in(&node, thread.id)) {
                    (Ok(at), false) => _ = thread.scenes.remove(at),
                    (Err(at), true) => thread.scenes.insert(at, i as u32),
                    _ => {}
                }
            }
            self.nodes[i] = node;
        }
        let mut lines = book.plotlines.iter().map(|(id, p)| (ThreadId::Plotline(*id), &p.name, p.color));
        let mut people = vec![];
        let mut places = vec![];
        for (id, sheet) in &book.sheets {
            match sheet.kind {
                SheetKind::Character => {
                    people.push((ThreadId::Character(*id), &sheet.name, sheet.color));
                }
                SheetKind::Place => places.push((ThreadId::Place(*id), &sheet.name, sheet.color)),
                _ => {}
            }
        }
        let same = rename(&mut story.plotlines, &mut lines)
            && rename(&mut story.characters, &mut people.into_iter())
            && rename(&mut story.places, &mut places.into_iter());
        if !same {
            return false;
        }
        if renamed {
            self.names = Rc::new(Names::new(book, &self.branches));
        }
        if story != *self.story {
            self.story = Rc::new(story);
        }
        true
    }
}

fn is_in(scene: &Node, thread: ThreadId) -> bool {
    match thread {
        ThreadId::Plotline(id) => scene.plotlines.contains(&id),
        ThreadId::Character(id) => scene.pov == Some(id) || scene.characters.contains(&id),
        ThreadId::Place(id) => scene.place == Some(id),
    }
}

/// Gives the threads their names and colours. Returns false if they are not the same ones.
fn rename(threads: &mut [Thread], now: &mut dyn Iterator<Item = (ThreadId, &String, Rgb)>) -> bool {
    for thread in threads {
        let Some((_, name, color)) = now.next().filter(|n| n.0 == thread.id) else { return false };
        thread.color = color;
        if thread.name != *name {
            thread.name.clone_from(name);
        }
    }
    now.next().is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;

    fn check(line: &mut Line, book: &Book, what: &str) {
        let (order, hidden) = (line.order, line.hidden.clone());
        line.update(book, &mut Counts::default(), order, &hidden);
        let new = Story::new(book, order, &mut Counts::default(), |v| !hidden.contains(&v));
        assert!(*line.story == new, "{what}");
        assert!(line.nodes.iter().zip(&new.scenes).all(|(n, s)| Arc::ptr_eq(n, book.get(s.id).unwrap())));
        assert_eq!(line.nodes.len(), new.scenes.len(), "{what}");
        for (id, titled) in tree::titles(book) {
            assert_eq!(line.names.name(book, id), Some(titled.name), "{what}");
            assert_eq!(line.names.up(book, id).unwrap_or_default(), titled.up, "{what}");
        }
    }

    #[test]
    fn a_line_that_follows_is_the_same_as_a_new_one() {
        for (order, hidden) in [(Order::Reading, false), (Order::Story, false), (Order::Story, true)] {
            let mut b = sample::series();
            let hidden = b.volumes()[..usize::from(hidden)].iter().copied().collect();
            let mut line = Line::new(&b, &mut Counts::default(), order, &hidden);
            let (scenes, first) = (b.scenes(), line.story.clone());
            let names = line.names.clone();
            b.notes.clear();
            check(&mut line, &b, "notes");
            assert!(Rc::ptr_eq(&line.story, &first), "nothing in the story has changed");

            let people: Vec<_> = line.story.characters.iter().map(|t| t.id).collect();
            for (i, scene) in scenes.iter().enumerate().skip(20).step_by(3) {
                let ThreadId::Character(who) = people[i % people.len()] else { unreachable!() };
                let n = b.node_mut(*scene);
                (n.pov, n.status) = (Some(who), loom_core::Status::Done);
                n.characters.remove(&who);
                n.plotlines.clear();
                (n.place, n.text) = (None, "Yeni bir sahne".into());
            }
            check(&mut line, &b, "inside of scenes");
            assert!(Rc::ptr_eq(&line.names, &names));

            let volume = b.volumes()[1];
            *b.title_mut(volume) = "Kül".into();
            let chapter = b.parent(scenes[1]).unwrap();
            b.node_mut(chapter).exclude = true;
            check(&mut line, &b, "a title, and a chapter without a number");
            assert!(!Rc::ptr_eq(&line.names, &names));
            assert_eq!(line.names.name(&b, volume).as_deref(), Some("Kül"));
            let ThreadId::Character(who) = people[0] else { unreachable!() };
            Arc::make_mut(b.sheets.get_mut(&who).unwrap()).name = "Işıl".into();
            check(&mut line, &b, "a name");
            b.sheets.remove(&who);
            check(&mut line, &b, "one less");
            b.move_in_story(scenes[30], 2);
            check(&mut line, &b, "the order");
            b.trash_node(scenes[31]);
            check(&mut line, &b, "a deleted scene");
            let chapter = b.parent(scenes[40]).unwrap();
            b.add_node(chapter, 0, NodeKind::Scene, "").unwrap();
            check(&mut line, &b, "a new scene");
        }
    }
}
