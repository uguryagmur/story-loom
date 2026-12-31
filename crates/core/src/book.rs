//! A whole project, one book or a series, and the rules that keep it consistent.

use crate::*;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, collections::BTreeSet, sync::Arc};

/// Everything in one project: one book or a series. Cloning is cheap: the big parts are shared
/// until they change.
///
/// The tree has four levels: volumes (the books of a series), parts, chapters, scenes. There is
/// always at least one volume. Characters, places, plotlines and notes belong to all volumes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    /// Stays the same for the life of the book; names its backup folder.
    pub uid: String,
    next_id: u64,
    pub language: Language,
    /// The name of the series; see [`Book::name`].
    pub title: String,

    nodes: BTreeMap<NodeId, Arc<Node>>,
    /// The books of the series, in order. Never empty.
    shelf: Vec<NodeId>,
    volumes: BTreeMap<NodeId, Arc<Volume>>,
    /// Deleted branches, kept until the author empties the trash.
    trash: Vec<NodeId>,
    /// Scenes in the order in which they happen. Reading order is the tree itself.
    story: Vec<NodeId>,

    pub sheets: BTreeMap<SheetId, Arc<Sheet>>,
    pub plotlines: BTreeMap<PlotlineId, Named>,
    pub labels: BTreeMap<LabelId, Named>,
    pub filters: Vec<SavedFilter>,
    pub links: Vec<Link>,
    /// Notes about the story as a whole, a stretch of it or one moment.
    pub notes: BTreeMap<StoryNoteId, StoryNote>,
    pub structure: Option<Structure>,
    pub chart: Arc<Chart>,
    pub maps: Vec<StoryMap>,
    pub comments: BTreeMap<CommentId, Comment>,
    pub goals: Goals,
    /// Writing history by local date, `2027-01-31`.
    pub days: BTreeMap<String, Day>,
    /// Words added to the spelling dictionary for this book.
    pub dictionary: BTreeSet<String>,
    pub snapshots: Vec<Arc<Snapshot>>,
    pub assets: BTreeMap<AssetId, Asset>,
}

impl Default for Book {
    fn default() -> Self {
        let first = NodeId(1);
        let node = Node { kind: NodeKind::Volume, ..Node::default() };
        Self {
            uid: String::new(),
            next_id: 2,
            language: Language::default(),
            title: String::new(),
            nodes: [(first, Arc::new(node))].into(),
            shelf: vec![first],
            volumes: [(first, Arc::default())].into(),
            trash: vec![],
            story: vec![],
            sheets: BTreeMap::new(),
            plotlines: BTreeMap::new(),
            labels: BTreeMap::new(),
            filters: vec![],
            links: vec![],
            notes: BTreeMap::new(),
            structure: None,
            chart: Arc::default(),
            maps: vec![],
            comments: BTreeMap::new(),
            goals: Goals::default(),
            days: BTreeMap::new(),
            dictionary: BTreeSet::new(),
            snapshots: vec![],
            assets: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MoveError {
    #[error("that part of the book no longer exists")]
    Missing,
    #[error("a chapter cannot be moved into itself")]
    IntoItself,
    #[error("it does not fit there: books hold parts and chapters, chapters hold scenes")]
    WrongLevel,
}

impl Book {
    /// An empty book with one chapter and one scene, ready to write in.
    pub fn new(title: &str, author: &str, language: Language) -> Self {
        let mut b = Self { language, ..Self::default() };
        let first = b.first();
        let info = &mut b.volume_mut(first).info;
        (info.title, info.author) = (title.into(), author.into());
        let chapter = b.add_node(first, 0, NodeKind::Chapter, "").expect("volumes take chapters");
        b.add_node(chapter, 0, NodeKind::Scene, "").expect("chapters take scenes");
        b
    }

    pub fn new_id<T: From<u64>>(&mut self) -> T {
        let id = self.next_id;
        self.next_id += 1;
        T::from(id)
    }

    // --- manuscript tree ---------------------------------------------------------------

    pub fn get(&self, id: NodeId) -> Option<&Arc<Node>> {
        self.nodes.get(&id)
    }
    pub(crate) fn nodes(&self) -> &BTreeMap<NodeId, Arc<Node>> {
        &self.nodes
    }
    /// Panics if the node does not exist; use [`Book::get`] for ids that may be stale.
    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[&id]
    }
    pub fn node_mut(&mut self, id: NodeId) -> &mut Node {
        Arc::make_mut(self.nodes.get_mut(&id).expect("node exists"))
    }
    /// The books of the series in order.
    pub fn volumes(&self) -> &[NodeId] {
        &self.shelf
    }
    pub fn first(&self) -> NodeId {
        self.shelf[0]
    }
    pub fn is_series(&self) -> bool {
        self.shelf.len() > 1
    }
    /// Details of one book of the series. Panics for a node that is not a volume.
    pub fn volume(&self, id: NodeId) -> &Volume {
        &self.volumes[&id]
    }
    pub fn get_volume(&self, id: NodeId) -> Option<&Volume> {
        self.volumes.get(&id).map(|v| &**v)
    }
    pub fn volume_mut(&mut self, id: NodeId) -> &mut Volume {
        Arc::make_mut(self.volumes.get_mut(&id).expect("volume exists"))
    }
    /// The volume a node belongs to, also in the trash; the first one if the node was deleted
    /// from a volume that remains.
    pub fn volume_of(&self, id: NodeId) -> NodeId {
        let mut top = id;
        while let Some(p) = self.parent(top) {
            top = p;
        }
        if self.volumes.contains_key(&top) { top } else { self.first() }
    }
    /// The name of the project: the series, or the book when there is only one.
    pub fn name(&self) -> &str {
        if self.is_series() && !self.title.trim().is_empty() {
            return &self.title;
        }
        &self.volume(self.first()).info.title
    }
    /// The title of a node as the author wrote it; for a volume the title of that book.
    pub fn title_of(&self, id: NodeId) -> &str {
        self.volumes.get(&id).map_or_else(|| self.node(id).title.as_str(), |v| v.info.title.as_str())
    }
    pub fn title_mut(&mut self, id: NodeId) -> &mut String {
        if self.volumes.contains_key(&id) {
            return &mut self.volume_mut(id).info.title;
        }
        &mut self.node_mut(id).title
    }
    /// Adds an empty book to the series, with the author and publisher of the one before.
    pub fn add_volume(&mut self, index: usize, title: &str) -> NodeId {
        let index = index.min(self.shelf.len());
        let before = &self.volume(self.shelf[index.saturating_sub(1)]).info;
        let info = Info {
            title: title.into(),
            author: before.author.clone(),
            publisher: before.publisher.clone(),
            contact: before.contact.clone(),
            ..Info::default()
        };
        let id: NodeId = self.new_id();
        self.nodes.insert(id, Arc::new(Node { kind: NodeKind::Volume, ..Node::default() }));
        self.volumes.insert(id, Arc::new(Volume { info, ..Volume::default() }));
        self.shelf.insert(index, id);
        id
    }
    /// Moves a volume to `index`, counted before the move, or brings it back from the trash.
    pub fn move_volume(&mut self, id: NodeId, index: usize) {
        if !self.volumes.contains_key(&id) {
            return;
        }
        let old = self.shelf.iter().position(|v| *v == id);
        let index = if old.is_some_and(|o| o < index) { index - 1 } else { index };
        self.detach(id);
        self.shelf.insert(index.min(self.shelf.len()), id);
        self.enter_story(id);
    }
    pub fn trash(&self) -> &[NodeId] {
        &self.trash
    }
    pub fn children(&self, parent: NodeId) -> &[NodeId] {
        &self.node(parent).children
    }
    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.nodes.iter().find(|(_, n)| n.children.contains(&id)).map(|(p, _)| *p)
    }
    /// Whether a chapter counts for "Chapter 1, 2, 3": prologues and the like do not.
    pub fn is_numbered(&self, chapter: NodeId) -> bool {
        const OUTSIDE: [&str; 14] = [
            "prologue",
            "prolog",
            "epilogue",
            "epilog",
            "preface",
            "foreword",
            "afterword",
            "introduction",
            "interlude",
            "önsöz",
            "sonsöz",
            "giriş",
            "son söz",
            "ön söz",
        ];
        let title = lang::lower(self.language, &self.node(chapter).title);
        // "Prologue" and "Prologue: The storm", but not "Introduction to flying".
        let head = title.split([':', '.', '–', '—', '-']).next().unwrap_or_default().trim();
        !OUTSIDE.contains(&head)
    }
    /// Whether the node is in the manuscript, not in the trash.
    pub fn is_live(&self, id: NodeId) -> bool {
        let mut top = id;
        while let Some(p) = self.parent(top) {
            top = p;
        }
        self.shelf.contains(&top)
    }

    /// Nothing can be added to a branch that was deleted.
    fn takes(&self, parent: NodeId) -> bool {
        self.nodes.contains_key(&parent) && self.is_live(parent)
    }

    fn fits(&self, parent: NodeId, kind: NodeKind) -> bool {
        self.node(parent).kind < kind
    }

    /// Adds a node at `index` of its parent (`usize::MAX` for the end).
    /// A new scene also enters the story order, after the scene it follows in the book.
    pub fn add_node(
        &mut self,
        parent: NodeId,
        index: usize,
        kind: NodeKind,
        title: &str,
    ) -> Result<NodeId, MoveError> {
        if !self.takes(parent) {
            return Err(MoveError::Missing);
        }
        if !self.fits(parent, kind) {
            return Err(MoveError::WrongLevel);
        }
        let id: NodeId = self.new_id();
        self.nodes.insert(id, Arc::new(Node { kind, title: title.into(), ..Node::default() }));
        self.attach(id, parent, index);
        self.enter_story(id);
        Ok(id)
    }

    fn attach(&mut self, id: NodeId, parent: NodeId, index: usize) {
        let list = &mut self.node_mut(parent).children;
        list.insert(index.min(list.len()), id);
    }
    fn detach(&mut self, id: NodeId) {
        self.shelf.retain(|n| *n != id);
        self.trash.retain(|n| *n != id);
        if let Some(p) = self.parent(id) {
            self.node_mut(p).children.retain(|n| *n != id);
        }
    }

    /// Puts the scenes of a branch into the story order next to their reading neighbours.
    fn enter_story(&mut self, id: NodeId) {
        let order = self.scenes();
        for scene in self.scenes_in(id) {
            if self.story.contains(&scene) {
                continue;
            }
            let here = order.iter().position(|s| *s == scene).unwrap_or(0);
            let before = order[..here].iter().rev().find_map(|s| self.story.iter().position(|t| t == s));
            self.story.insert(before.map_or(0, |i| i + 1), scene);
        }
    }

    /// Moves a node to `index` of `parent`, counted before the move. Story order stays.
    pub fn move_node(&mut self, id: NodeId, parent: NodeId, index: usize) -> Result<(), MoveError> {
        if !self.nodes.contains_key(&id) || !self.takes(parent) {
            return Err(MoveError::Missing);
        }
        let mut up = Some(parent);
        while let Some(p) = up {
            if p == id {
                return Err(MoveError::IntoItself);
            }
            up = self.parent(p);
        }
        if !self.fits(parent, self.node(id).kind) {
            return Err(MoveError::WrongLevel);
        }
        let old = self.children(parent).iter().position(|n| *n == id);
        let index = if old.is_some_and(|o| o < index) { index - 1 } else { index };
        self.detach(id);
        self.attach(id, parent, index);
        self.enter_story(id);
        Ok(())
    }

    /// Moves a branch to the trash. Its scenes leave the story order; links, pins and
    /// spans stay, so that restoring brings everything back. The only volume stays.
    pub fn trash_node(&mut self, id: NodeId) {
        let last = self.shelf == [id];
        if self.nodes.contains_key(&id) && !self.trash.contains(&id) && !last {
            let gone = self.scenes_in(id);
            self.detach(id);
            self.trash.push(id);
            self.story.retain(|s| !gone.contains(s));
        }
    }

    /// Deletes trashed branches for good, with everything that points to them.
    pub fn empty_trash(&mut self) {
        let mut gone = BTreeSet::new();
        for id in std::mem::take(&mut self.trash) {
            self.collect(id, &mut gone);
        }
        self.nodes.retain(|id, _| !gone.contains(id));
        self.volumes.retain(|id, _| !gone.contains(id));
        self.links.retain(|l| !gone.contains(&l.from) && !gone.contains(&l.to));
        for m in &mut self.maps {
            m.pins.retain(|p| !matches!(p.target, PinTarget::Scene(s) if gone.contains(&s)));
        }
        let fix = |s: &mut Span| {
            s.from = s.from.filter(|n| !gone.contains(n));
            s.until = s.until.filter(|n| !gone.contains(n));
        };
        self.notes.values_mut().for_each(|n| fix(&mut n.span));
        let chart = Arc::make_mut(&mut self.chart);
        chart.nodes.iter_mut().for_each(|n| fix(&mut n.span));
        chart.relations.iter_mut().for_each(|r| fix(&mut r.span));
    }

    fn collect(&self, id: NodeId, out: &mut BTreeSet<NodeId>) {
        out.insert(id);
        for c in &self.node(id).children {
            self.collect(*c, out);
        }
    }

    /// All nodes of the manuscript in reading order with their depth; volumes are at 0.
    pub fn walk(&self) -> Vec<(usize, NodeId)> {
        let mut out = Vec::with_capacity(self.nodes.len());
        self.go(&self.shelf, 0, &mut out);
        out
    }
    /// The nodes below one node in reading order; its children are at 0.
    pub fn walk_in(&self, id: NodeId) -> Vec<(usize, NodeId)> {
        let mut out = vec![];
        self.go(self.children(id), 0, &mut out);
        out
    }
    fn go(&self, ids: &[NodeId], depth: usize, out: &mut Vec<(usize, NodeId)>) {
        for id in ids {
            out.push((depth, *id));
            self.go(self.children(*id), depth + 1, out);
        }
    }
    /// What lists show: like [`Book::walk`], but the level of volumes only exists in a series.
    pub fn outline(&self) -> Vec<(usize, NodeId)> {
        let mut all = self.walk();
        if !self.is_series() {
            all.remove(0);
            all.iter_mut().for_each(|(depth, _)| *depth -= 1);
        }
        all
    }
    /// Scenes in reading order.
    pub fn scenes(&self) -> Vec<NodeId> {
        self.walk()
            .into_iter()
            .map(|(_, id)| id)
            .filter(|id| self.node(*id).kind == NodeKind::Scene)
            .collect()
    }
    /// Scenes of one branch in reading order; a scene is its own branch.
    pub fn scenes_in(&self, id: NodeId) -> Vec<NodeId> {
        let n = self.node(id);
        if n.kind == NodeKind::Scene {
            return vec![id];
        }
        n.children.iter().flat_map(|c| self.scenes_in(*c)).collect()
    }
    /// Scenes in the order in which they happen.
    pub fn story_order(&self) -> &[NodeId] {
        &self.story
    }
    /// Moves a scene within the story order, `index` counted before the move.
    pub fn move_in_story(&mut self, id: NodeId, index: usize) {
        if let Some(old) = self.story.iter().position(|s| *s == id) {
            self.story.remove(old);
            let index = if old < index { index - 1 } else { index };
            self.story.insert(index.min(self.story.len()), id);
        }
    }

    pub fn text(&self, at: TextRef) -> Option<&Text> {
        Some(match at {
            TextRef::Scene(id) => &self.nodes.get(&id)?.text,
            TextRef::Notes(id) => &self.nodes.get(&id)?.notes,
            TextRef::Sheet(id) => &self.sheets.get(&id)?.notes,
            TextRef::Copyright(v) => &self.volumes.get(&v)?.matter.copyright,
            TextRef::Dedication(v) => &self.volumes.get(&v)?.matter.dedication,
            TextRef::Epigraph(v) => &self.volumes.get(&v)?.matter.epigraph,
            TextRef::Acknowledgements(v) => &self.volumes.get(&v)?.matter.acknowledgements,
            TextRef::AboutAuthor(v) => &self.volumes.get(&v)?.matter.about_author,
        })
    }
    pub fn text_mut(&mut self, at: TextRef) -> Option<&mut Text> {
        Some(match at {
            TextRef::Scene(id) => &mut Arc::make_mut(self.nodes.get_mut(&id)?).text,
            TextRef::Notes(id) => &mut Arc::make_mut(self.nodes.get_mut(&id)?).notes,
            TextRef::Sheet(id) => &mut Arc::make_mut(self.sheets.get_mut(&id)?).notes,
            TextRef::Copyright(v) => &mut Arc::make_mut(self.volumes.get_mut(&v)?).matter.copyright,
            TextRef::Dedication(v) => &mut Arc::make_mut(self.volumes.get_mut(&v)?).matter.dedication,
            TextRef::Epigraph(v) => &mut Arc::make_mut(self.volumes.get_mut(&v)?).matter.epigraph,
            TextRef::Acknowledgements(v) => {
                &mut Arc::make_mut(self.volumes.get_mut(&v)?).matter.acknowledgements
            }
            TextRef::AboutAuthor(v) => &mut Arc::make_mut(self.volumes.get_mut(&v)?).matter.about_author,
        })
    }

    // --- sheets, images ----------------------------------------------------------------

    pub fn add_sheet(&mut self, kind: SheetKind, name: &str) -> SheetId {
        let color = Rgb::nth(self.sheets.values().filter(|s| s.kind == kind).count());
        let id: SheetId = self.new_id();
        self.sheets.insert(id, Arc::new(Sheet { kind, name: name.into(), color, ..Sheet::default() }));
        id
    }
    pub fn sheet_mut(&mut self, id: SheetId) -> Option<&mut Sheet> {
        self.sheets.get_mut(&id).map(Arc::make_mut)
    }
    pub fn remove_sheet(&mut self, id: SheetId) {
        self.sheets.remove(&id);
        for n in self.nodes.values_mut() {
            if n.pov == Some(id) || n.place == Some(id) || n.characters.contains(&id) {
                let n = Arc::make_mut(n);
                n.pov = n.pov.filter(|p| *p != id);
                n.place = n.place.filter(|p| *p != id);
                n.characters.remove(&id);
            }
        }
        let chart = Arc::make_mut(&mut self.chart);
        chart.nodes.retain(|n| n.sheet != id);
        chart.relations.retain(|r| r.from != id && r.to != id);
        for m in &mut self.maps {
            m.pins.retain(|p| p.target != PinTarget::Place(id));
        }
        for f in &mut self.filters {
            f.filter.characters.remove(&id);
            f.filter.places.remove(&id);
        }
    }
    pub fn remove_plotline(&mut self, id: PlotlineId) {
        self.plotlines.remove(&id);
        for n in self.nodes.values_mut().filter(|n| n.plotlines.contains(&id)) {
            Arc::make_mut(n).plotlines.remove(&id);
        }
        self.filters.iter_mut().for_each(|f| _ = f.filter.plotlines.remove(&id));
    }
    pub fn remove_label(&mut self, id: LabelId) {
        self.labels.remove(&id);
        for n in self.nodes.values_mut().filter(|n| n.labels.contains(&id)) {
            Arc::make_mut(n).labels.remove(&id);
        }
        for s in self.sheets.values_mut().filter(|s| s.labels.contains(&id)) {
            Arc::make_mut(s).labels.remove(&id);
        }
        self.filters.iter_mut().for_each(|f| _ = f.filter.labels.remove(&id));
    }
    pub fn add_asset(&mut self, name: &str, mime: &str, bytes: Arc<[u8]>) -> AssetId {
        let id: AssetId = self.new_id();
        self.assets.insert(id, Asset { name: name.into(), mime: mime.into(), bytes });
        id
    }

    /// Panics when an invariant is broken. For tests.
    pub fn check(&self) {
        let mut seen = BTreeSet::new();
        assert!(!self.shelf.is_empty(), "no volume");
        for top in self.shelf.iter().chain(&self.trash) {
            let mut branch = BTreeSet::new();
            self.collect(*top, &mut branch);
            for id in branch {
                assert!(seen.insert(id), "{id:?} is in the tree twice");
            }
        }
        assert_eq!(seen.len(), self.nodes.len(), "a node is outside the tree");
        for (id, n) in &self.nodes {
            assert!(id.0 < self.next_id);
            assert_eq!(n.kind == NodeKind::Volume, self.volumes.contains_key(id), "details of a volume");
            n.text.check();
            n.notes.check();
            for c in &n.children {
                assert!(self.fits(*id, self.node(*c).kind), "wrong level");
            }
        }
        let (mut story, mut scenes) = (self.story.clone(), self.scenes());
        story.sort();
        scenes.sort();
        assert_eq!(story, scenes, "story order and manuscript hold different scenes");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn sample() -> (Book, Vec<NodeId>) {
        let mut b = Book::new("Test", "Author", Language::Turkish);
        let c1 = b.children(b.first())[0];
        let part = b.add_node(b.first(), 1, NodeKind::Part, "II").unwrap();
        let c2 = b.add_node(part, 0, NodeKind::Chapter, "2").unwrap();
        for i in 0..3 {
            b.add_node(c1, usize::MAX, NodeKind::Scene, &format!("a{i}")).unwrap();
            b.add_node(c2, usize::MAX, NodeKind::Scene, &format!("b{i}")).unwrap();
        }
        b.check();
        let ids = b.walk().into_iter().map(|(_, id)| id).collect();
        (b, ids)
    }

    #[test]
    fn new_scenes_follow_their_reading_neighbour_in_the_story() {
        let (b, _) = sample();
        assert_eq!(b.story_order(), b.scenes());
    }

    #[test]
    fn moving_a_scene_changes_the_book_but_not_the_story() {
        let (mut b, _) = sample();
        let story = b.story_order().to_vec();
        let (c1, last) = (b.children(b.first())[0], *b.scenes().last().unwrap());
        b.move_node(last, c1, 0).unwrap();
        b.check();
        assert_eq!(b.scenes()[0], last);
        assert_eq!(b.story_order(), story);
        b.move_in_story(last, 0);
        assert_eq!(b.story_order()[0], last);
    }

    #[test]
    fn prologues_have_no_number() {
        let mut b = Book::new("", "", Language::Turkish);
        let id = b.children(b.first())[0];
        for (title, numbered) in [
            ("", true),
            ("Prolog", false),
            ("ÖNSÖZ", false),
            ("Giriş", false),
            ("Epilogue: The storm", false),
            ("Introduction to flying", true),
            ("Girişim", true),
        ] {
            b.node_mut(id).title = title.into();
            assert_eq!(b.is_numbered(id), numbered, "{title}");
        }
    }

    #[test]
    fn a_series_has_books_with_their_own_details_and_shared_people() {
        let (mut b, _) = sample();
        let (first, story) = (b.first(), b.story_order().to_vec());
        assert!(!b.is_series());
        assert_eq!((b.name(), b.outline()[0]), ("Test", (0, b.children(first)[0])));
        let third = b.add_volume(usize::MAX, "Üç");
        let second = b.add_volume(1, "İki");
        b.title = "Seri".into();
        assert_eq!((b.volumes(), b.name()), (&[first, second, third][..], "Seri"));
        assert_eq!(b.volume(second).info.author, "Author");
        *b.title_mut(second) = "Kış".into();
        let chapter = b.children(first)[0];
        *b.title_mut(chapter) = "Mektup".into();
        assert_eq!((b.title_of(second), b.title_of(chapter)), ("Kış", "Mektup"));
        assert_eq!(b.outline()[0], (0, first));
        let chapter = b.add_node(second, 0, NodeKind::Chapter, "").unwrap();
        let scene = b.add_node(chapter, 0, NodeKind::Scene, "").unwrap();
        assert_eq!((b.volume_of(scene), b.story_order().last()), (second, Some(&scene)));
        b.check();

        b.move_volume(second, 0);
        b.check();
        assert_eq!((b.volumes(), b.scenes()[0]), (&[second, first, third][..], scene));
        b.trash_node(second);
        b.check();
        assert!(!b.is_live(scene) && b.story_order() == story);
        assert_eq!(b.volume_of(scene), second);
        b.move_volume(second, 9);
        b.check();
        assert_eq!((b.volumes().last(), b.story_order().last()), (Some(&second), Some(&scene)));
        assert_eq!(b.move_node(second, first, 0), Err(MoveError::WrongLevel));
    }

    #[test]
    fn the_only_book_cannot_be_deleted() {
        let (mut b, _) = sample();
        let (first, other) = (b.first(), b.add_volume(9, ""));
        b.trash_node(first);
        b.trash_node(other);
        b.empty_trash();
        b.check();
        assert_eq!(b.volumes(), [other]);
        assert!(b.get_volume(first).is_none() && b.scenes().is_empty());
    }

    #[test]
    fn notes_survive_the_scenes_they_point_to() {
        let (mut b, _) = sample();
        let (scenes, id) = (b.scenes(), b.new_id());
        let span = Span { from: Some(scenes[0]), until: Some(scenes[5]) };
        b.notes.insert(id, StoryNote { title: "Sır".into(), span, ..StoryNote::default() });
        b.trash_node(scenes[0]);
        assert_eq!(b.notes[&id].span, span);
        b.empty_trash();
        assert_eq!(b.notes[&id].span, Span { from: None, until: Some(scenes[5]) });
    }

    #[test]
    fn wrong_moves_are_refused() {
        let (mut b, _) = sample();
        let (c1, part) = (b.children(b.first())[0], b.children(b.first())[1]);
        let c2 = b.children(part)[0];
        let scene = b.scenes()[5];
        assert_eq!(b.move_node(part, c2, 0), Err(MoveError::IntoItself));
        assert_eq!(b.move_node(c1, scene, 0), Err(MoveError::WrongLevel));
        assert_eq!(b.move_node(NodeId(999), b.first(), 0), Err(MoveError::Missing));
        b.check();
    }

    #[test]
    fn trash_and_restore() {
        let (mut b, _) = sample();
        let (c1, scene) = (b.children(b.first())[0], b.scenes()[0]);
        let other = b.scenes()[4];
        let id = b.new_id();
        b.links.push(Link { id, from: scene, to: other, note: String::new() });
        b.trash_node(c1);
        b.check();
        assert!(!b.is_live(scene) && !b.story_order().contains(&scene));
        b.move_node(c1, b.first(), 0).unwrap();
        b.check();
        assert!(b.is_live(scene) && b.links.len() == 1);
        b.trash_node(c1);
        b.empty_trash();
        b.check();
        assert!(b.get(scene).is_none() && b.links.is_empty());
    }

    #[test]
    fn removing_a_character_removes_every_trace() {
        let (mut b, _) = sample();
        let (s, x) = (b.scenes()[0], b.add_sheet(SheetKind::Character, "Işıl"));
        let y = b.add_sheet(SheetKind::Character, "Can");
        b.node_mut(s).pov = Some(x);
        b.node_mut(s).characters = [x, y].into();
        let id = b.new_id();
        Arc::make_mut(&mut b.chart).relations.push(Relation {
            id,
            from: x,
            to: y,
            kind: RelationKind::Family,
            label: String::new(),
            span: Span::default(),
        });
        b.remove_sheet(x);
        assert_eq!(b.node(s).pov, None);
        assert_eq!(b.node(s).characters, [y].into());
        assert!(b.chart.relations.is_empty());
    }

    proptest! {
        #[test]
        fn any_series_of_moves_keeps_the_book_whole(ops in prop::collection::vec((0usize..12, 0usize..13, 0usize..6, 0u8..5), 0..40)) {
            let (mut b, mut ids) = sample();
            let more = b.add_volume(1, "2");
            ids.push(more);
            for (id, parent, index, op) in ops {
                let (id, parent) = (ids[id % ids.len()], ids[parent % ids.len()]);
                match op {
                    0 if b.get(id).is_some() => b.trash_node(id),
                    1 => b.move_in_story(id, index),
                    2 => b.move_volume(id, index),
                    _ => _ = b.move_node(id, parent, index),
                }
                b.check();
            }
            let json = serde_json::to_string(&b).unwrap();
            prop_assert_eq!(serde_json::from_str::<Book>(&json).unwrap(), b);
        }
    }
}
