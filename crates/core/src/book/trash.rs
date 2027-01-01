//! The trash: what went there, where everything in it was, and the way back.

use super::Book;
use crate::{Node, NodeId, NodeKind, Span, moment::Ends, moment::Order};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    sync::Arc,
};

/// What comes right before something, also if that is in the trash itself; `None` at the start.
type After = Option<NodeId>;

/// Where a trashed branch was.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Origin {
    /// `None` for a whole book.
    parent: Option<NodeId>,
    after: After,
    /// Its scenes, each with the one that happens right before it.
    story: Vec<(NodeId, After)>,
}

/// The live ones with the lost ones where they were. A lost one without a place is left out.
fn woven(live: &[NodeId], lost: Vec<(NodeId, After)>) -> Vec<NodeId> {
    if lost.is_empty() {
        return live.to_vec();
    }
    let mut seen: HashSet<NodeId> = live.iter().copied().collect();
    let mut behind: HashMap<After, Vec<NodeId>> = HashMap::new();
    for (id, after) in lost.into_iter().rev().filter(|l| seen.insert(l.0)) {
        behind.entry(after).or_default().push(id);
    }
    let mut out = Vec::with_capacity(seen.len());
    for at in std::iter::once(None).chain(live.iter().copied().map(Some)) {
        out.extend(at);
        let mut next = behind.remove(&at).unwrap_or_default();
        while let Some(id) = next.pop() {
            out.push(id);
            next.extend(behind.remove(&Some(id)).unwrap_or_default());
        }
    }
    out
}
fn before(all: &[NodeId], id: NodeId) -> After {
    all.iter().position(|n| *n == id)?.checked_sub(1).map(|i| all[i])
}

impl Book {
    pub fn trash(&self) -> &[NodeId] {
        &self.trash
    }

    /// Moves a branch to the trash. Its scenes leave the story order; links, pins and
    /// spans stay, and [`Book::restore`] brings everything back. The only volume stays.
    pub fn trash_node(&mut self, id: NodeId) {
        if !self.nodes.contains_key(&id) || self.trash.contains(&id) || self.shelf == [id] {
            return;
        }
        let gone: HashSet<NodeId> = self.scenes_in(id).into_iter().collect();
        let all = self.whole_story();
        let place = |i: usize| (all[i], i.checked_sub(1).map(|i| all[i]));
        let story = (0..all.len()).filter(|i| gone.contains(&all[*i])).map(place).collect();
        let parent = self.parent(id);
        let after = before(&self.siblings(parent), id);
        match parent {
            Some(p) => self.node_mut(p).children.retain(|n| *n != id),
            None => self.shelf.retain(|n| *n != id),
        }
        self.story.retain(|s| !gone.contains(s));
        self.forget(&gone);
        self.trash.push(id);
        self.origins.insert(id, Origin { parent, after, story });
    }

    /// Brings something back from the trash, or one scene out of a branch in the trash, to
    /// where it was. If that place is gone, the nearest one in the same book takes it.
    pub fn restore(&mut self, id: NodeId) {
        let Some(kind) = self.get(id).map(|n| n.kind).filter(|_| !self.is_live(id)) else { return };
        let (parent, after) = if kind == NodeKind::Volume {
            (None, self.origins.get(&id).map_or(self.shelf.last().copied(), |o| o.after))
        } else {
            let (parent, after) = self.home(id, kind).unwrap_or_else(|| self.end(kind));
            (Some(parent), after)
        };
        self.wake(id);
        self.detach(id);
        self.put(id, parent, after);
        self.enter_story(id);
    }

    /// Adds a scene again that was deleted for good, in the chapter where it was.
    pub(crate) fn add_again(&mut self, old: NodeId, title: &str) -> NodeId {
        let home = self.homes.remove(&old).and_then(|place| self.home(place, NodeKind::Scene));
        let (parent, after) = home.unwrap_or_else(|| self.end(NodeKind::Scene));
        let id: NodeId = self.new_id();
        self.nodes.insert(id, Arc::new(Node { title: title.into(), ..Node::default() }));
        self.put(id, Some(parent), after);
        self.enter_story(id);
        id
    }

    /// Deletes trashed branches for good, with everything that points to them. A stretch of the
    /// story that began or ended there gets the nearest scene that is left; one without any scene
    /// left stays as it is and covers nothing.
    pub fn empty_trash(&mut self) {
        let mut gone = BTreeSet::new();
        for id in &self.trash {
            self.collect(*id, &mut gone);
        }
        if gone.is_empty() {
            return;
        }
        let orders = [Order::Story, Order::Reading].map(|o| (o.scenes(self), Ends::new(self, o, |_| true)));
        let fix = |s: &mut Span| {
            let lost = [s.from, s.until].map(|end| end.is_some_and(|id| gone.contains(&id)));
            if lost == [false, false] {
                return;
            }
            let left = orders.iter().find_map(|(scenes, ends)| Some(&scenes[ends.covered(s)?]));
            let Some(left) = left else { return };
            s.from = if lost[0] { left.first().copied() } else { s.from };
            s.until = if lost[1] { left.last().copied() } else { s.until };
        };
        self.notes.values_mut().for_each(|n| fix(&mut n.span));
        let chart = Arc::make_mut(&mut self.chart);
        chart.nodes.iter_mut().for_each(|n| fix(&mut n.span));
        chart.relations.iter_mut().for_each(|r| fix(&mut r.span));

        // What appeared or vanished on a map with such a scene does so with the next one.
        let next = |id: NodeId| orders.iter().find_map(|(s, ends)| Some((s, ends.before(id)?)));
        for p in self.maps.iter_mut().flat_map(|m| &mut m.pieces) {
            if let Some(id) = p.from.filter(|id| gone.contains(id)) {
                p.from = next(id).and_then(|(s, at)| s.get(at).or(s.last()).copied());
            }
            if let Some(id) = p.until.filter(|id| gone.contains(id)) {
                p.until = next(id).and_then(|(s, at)| s.get(at).copied());
            }
        }

        self.homes = self.homes_without(&gone);
        self.trash.clear();
        self.origins.clear();
        self.nodes.retain(|id, _| !gone.contains(id));
        self.volumes.retain(|id, _| !gone.contains(id));
        self.links.retain(|l| !gone.contains(&l.from) && !gone.contains(&l.to));
        for m in &mut self.maps {
            m.pins.retain(|p| !matches!(p.target, crate::PinTarget::Scene(s) if gone.contains(&s)));
        }
    }

    /// Where the scenes that only kept versions remember belong once `gone` is deleted.
    fn homes_without(&self, gone: &BTreeSet<NodeId>) -> BTreeMap<NodeId, NodeId> {
        let kept = self.snapshots.iter().flat_map(|s| &s.scenes).map(|s| s.0);
        let kept: BTreeSet<NodeId> = kept.collect();
        let home = |id: NodeId| {
            let place = if gone.contains(&id) { id } else { *self.homes.get(&id)? };
            let stays = place != id && !gone.contains(&place);
            Some((id, if stays { place } else { self.home(place, NodeKind::Scene)?.0 }))
        };
        kept.into_iter().filter_map(home).collect()
    }

    /// Where something of this kind goes that is `id`, or was in it. `None` if its book is gone.
    fn home(&self, id: NodeId, kind: NodeKind) -> Option<(NodeId, After)> {
        let own = self.get(id)?.kind;
        if own < kind && self.is_live(id) {
            return Some((id, self.children(id).last().copied()));
        }
        let (mut at, mut exact) = (id, own == kind);
        let mut loose = None;
        while let Some(parent) = self.parent(at).or_else(|| self.origins.get(&at)?.parent) {
            // Always so, except in a damaged file.
            if self.get(parent)?.kind >= self.node(at).kind {
                return None;
            }
            if self.is_live(parent) {
                let all = self.siblings(Some(parent));
                let here = all.iter().position(|n| *n == at).unwrap_or(all.len());
                let place = (parent, here.checked_sub(1).map(|i| all[i]));
                if exact || kind != NodeKind::Scene {
                    return Some(place);
                }
                // A scene belongs into a chapter, if there is one.
                if let Some(chapter) = all[..here].iter().rev().find_map(|n| self.chapters(*n).pop()) {
                    return Some((chapter, self.children(chapter).last().copied()));
                }
                if let Some(chapter) = all[here..].iter().find_map(|n| self.chapters(*n).first().copied()) {
                    return Some((chapter, self.early_in(chapter, id)));
                }
                loose.get_or_insert(place);
            }
            (at, exact) = (parent, false);
        }
        loose
    }

    /// The place at the start of a chapter for a scene from before it. Several of them keep
    /// their order, because they stay behind what happens before them.
    fn early_in(&self, chapter: NodeId, scene: NodeId) -> After {
        let all = self.whole_story();
        let place = |id| all.iter().position(|s| *s == id);
        let mine = place(scene)?;
        self.children(chapter).iter().copied().take_while(|s| place(*s).is_some_and(|p| p < mine)).last()
    }

    /// The end of the last book, for what has no place of its own.
    fn end(&self, kind: NodeKind) -> (NodeId, After) {
        let mut parent = *self.shelf.last().expect("never empty");
        if kind == NodeKind::Scene {
            parent = self.chapters(parent).pop().unwrap_or(parent);
        }
        while let Some(last) = self.children(parent).last().filter(|n| self.node(**n).kind < kind) {
            parent = *last;
        }
        (parent, self.children(parent).last().copied())
    }

    /// The live chapters of a branch, itself included.
    fn chapters(&self, id: NodeId) -> Vec<NodeId> {
        if !self.is_live(id) {
            return vec![];
        }
        let below = self.walk_in(id).into_iter().map(|(_, n)| n);
        let all = std::iter::once(id).chain(below);
        all.filter(|n| self.node(*n).kind == NodeKind::Chapter).collect()
    }

    // --- places between live and trashed ones ----------------------------------------------

    /// What is or was in a parent, or on the shelf.
    fn siblings(&self, parent: Option<NodeId>) -> Vec<NodeId> {
        let live = parent.map_or(&self.shelf[..], |p| self.get(p).map_or(&[], |n| &n.children));
        let lost = self.origins.iter().filter(|(_, o)| o.parent == parent);
        woven(live, lost.map(|(id, o)| (*id, o.after)).collect())
    }
    /// All scenes as they happen, the trashed ones where they were.
    pub(crate) fn whole_story(&self) -> Vec<NodeId> {
        woven(&self.story, self.origins.values().flat_map(|o| o.story.iter().copied()).collect())
    }
    /// All scenes as they are read, the trashed ones where they were.
    pub(crate) fn whole_reading(&self) -> Vec<NodeId> {
        let mut lost: HashMap<Option<NodeId>, Vec<(NodeId, After)>> = HashMap::new();
        for (id, o) in self.origins.iter().filter(|(id, _)| self.nodes.contains_key(id)) {
            lost.entry(o.parent).or_default().push((*id, o.after));
        }
        let mut out = vec![];
        let mut todo = woven(&self.shelf, lost.remove(&None).unwrap_or_default());
        todo.reverse();
        while let Some(id) = todo.pop() {
            if self.node(id).kind == NodeKind::Scene {
                out.push(id);
            }
            let inside = woven(self.children(id), lost.remove(&Some(id)).unwrap_or_default());
            todo.extend(inside.into_iter().rev());
        }
        out
    }

    /// Puts a node that is nowhere right behind another one, which may be in the trash.
    pub(super) fn put(&mut self, id: NodeId, parent: Option<NodeId>, after: After) {
        let all = self.siblings(parent);
        let here = after.and_then(|a| all.iter().position(|n| *n == a)).map_or(0, |i| i + 1);
        let live = match parent {
            Some(p) => &mut self.node_mut(p).children,
            None => &mut self.shelf,
        };
        let index = all[..here].iter().rev().find_map(|n| live.iter().position(|l| l == n));
        live.insert(index.map_or(0, |i| i + 1), id);
        self.behind(parent, here.checked_sub(1).map(|i| all[i]), Some(id));
    }
    /// Takes a node out of the tree or the trash.
    pub(super) fn detach(&mut self, id: NodeId) {
        let parent = self.parent(id).or_else(|| self.origins.get(&id)?.parent);
        let after = before(&self.siblings(parent), id);
        self.origins.remove(&id);
        self.behind(parent, Some(id), after);
        self.shelf.retain(|n| *n != id);
        self.trash.retain(|n| *n != id);
        if let Some(p) = self.parent(id) {
            self.node_mut(p).children.retain(|n| *n != id);
        }
    }
    /// What was lost behind `old` is now behind `new`.
    fn behind(&mut self, parent: Option<NodeId>, old: After, new: After) {
        let lost = self.origins.values_mut().filter(|o| o.parent == parent && o.after == old);
        lost.for_each(|o| o.after = new);
    }

    /// Puts a live scene into the story, right behind the live one before `index`.
    pub(super) fn put_in_story(&mut self, id: NodeId, index: usize) {
        self.behind_in_story(index.checked_sub(1).map(|i| self.story[i]), Some(id));
        self.story.insert(index, id);
    }
    pub(super) fn take_from_story(&mut self, index: usize) {
        let id = self.story[index];
        if !self.origins.is_empty() {
            self.behind_in_story(Some(id), before(&self.whole_story(), id));
        }
        self.story.remove(index);
    }
    fn behind_in_story(&mut self, old: After, new: After) {
        let lost = self.origins.values_mut().flat_map(|o| &mut o.story);
        lost.filter(|s| s.1 == old).for_each(|s| s.1 = new);
    }
    /// The trashed scenes of a branch happen again where they did.
    pub(super) fn wake(&mut self, id: NodeId) {
        let mut wanted: HashSet<NodeId> = self.scenes_in(id).into_iter().collect();
        let all = self.whole_story();
        self.forget(&wanted);
        wanted.extend(&self.story);
        self.story = all.into_iter().filter(|s| wanted.contains(s)).collect();
    }
    fn forget(&mut self, scenes: &HashSet<NodeId>) {
        self.origins.values_mut().for_each(|o| o.story.retain(|s| !scenes.contains(&s.0)));
    }
}

#[cfg(test)]
mod tests;
