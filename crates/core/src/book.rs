//! A whole book and the rules that keep it consistent.

use crate::*;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, collections::BTreeSet, sync::Arc};

/// Everything in one book. Cloning is cheap: the big parts are shared until they change.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    /// Stays the same for the life of the book; names its backup folder.
    pub uid: String,
    next_id: u64,
    pub language: Language,
    pub info: Info,
    pub matter: Matter,

    nodes: BTreeMap<NodeId, Arc<Node>>,
    /// Top level of the manuscript.
    roots: Vec<NodeId>,
    /// Deleted branches, kept until the author empties the trash.
    trash: Vec<NodeId>,
    /// Scenes in the order in which they happen. Reading order is the tree itself.
    story: Vec<NodeId>,

    pub sheets: BTreeMap<SheetId, Arc<Sheet>>,
    pub plotlines: BTreeMap<PlotlineId, Named>,
    pub labels: BTreeMap<LabelId, Named>,
    pub filters: Vec<SavedFilter>,
    pub links: Vec<Link>,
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
        Self {
            uid: String::new(),
            next_id: 1,
            language: Language::default(),
            info: Info::default(),
            matter: Matter::default(),
            nodes: BTreeMap::new(),
            roots: vec![],
            trash: vec![],
            story: vec![],
            sheets: BTreeMap::new(),
            plotlines: BTreeMap::new(),
            labels: BTreeMap::new(),
            filters: vec![],
            links: vec![],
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
    #[error("it does not fit there: parts hold chapters and scenes, chapters hold scenes")]
    WrongLevel,
}

impl Book {
    /// An empty book with one chapter and one scene, ready to write in.
    pub fn new(title: &str, author: &str, language: Language) -> Self {
        let mut b = Self { language, ..Self::default() };
        b.info.title = title.into();
        b.info.author = author.into();
        let chapter = b.add_node(None, usize::MAX, NodeKind::Chapter, "").expect("the root takes chapters");
        b.add_node(Some(chapter), 0, NodeKind::Scene, "").expect("chapters take scenes");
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
    /// Panics if the node does not exist; use [`Book::get`] for ids that may be stale.
    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[&id]
    }
    pub fn node_mut(&mut self, id: NodeId) -> &mut Node {
        Arc::make_mut(self.nodes.get_mut(&id).expect("node exists"))
    }
    pub fn roots(&self) -> &[NodeId] {
        &self.roots
    }
    pub fn trash(&self) -> &[NodeId] {
        &self.trash
    }
    pub fn children(&self, parent: Option<NodeId>) -> &[NodeId] {
        parent.map_or(&self.roots, |p| &self.node(p).children)
    }
    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.nodes.iter().find(|(_, n)| n.children.contains(&id)).map(|(p, _)| *p)
    }
    /// Whether the node is in the manuscript, not in the trash.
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
    pub fn is_live(&self, id: NodeId) -> bool {
        let mut top = id;
        while let Some(p) = self.parent(top) {
            top = p;
        }
        self.roots.contains(&top)
    }

    /// Nothing can be added to a branch that was deleted.
    fn takes(&self, parent: NodeId) -> bool {
        self.nodes.contains_key(&parent) && self.is_live(parent)
    }

    fn fits(&self, parent: Option<NodeId>, kind: NodeKind) -> bool {
        match parent.map(|p| self.node(p).kind) {
            None => true,
            Some(NodeKind::Part) => kind != NodeKind::Part,
            Some(NodeKind::Chapter) => kind == NodeKind::Scene,
            Some(NodeKind::Scene) => false,
        }
    }

    /// Adds a node at `index` of its parent (`usize::MAX` for the end).
    /// A new scene also enters the story order, after the scene it follows in the book.
    pub fn add_node(
        &mut self,
        parent: Option<NodeId>,
        index: usize,
        kind: NodeKind,
        title: &str,
    ) -> Result<NodeId, MoveError> {
        if parent.is_some_and(|p| !self.takes(p)) {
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

    fn attach(&mut self, id: NodeId, parent: Option<NodeId>, index: usize) {
        let list = match parent {
            Some(p) => &mut self.node_mut(p).children,
            None => &mut self.roots,
        };
        list.insert(index.min(list.len()), id);
    }
    fn detach(&mut self, id: NodeId) {
        self.roots.retain(|n| *n != id);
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
    pub fn move_node(&mut self, id: NodeId, parent: Option<NodeId>, index: usize) -> Result<(), MoveError> {
        if !self.nodes.contains_key(&id) || parent.is_some_and(|p| !self.takes(p)) {
            return Err(MoveError::Missing);
        }
        let mut up = parent;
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
    /// spans stay, so that restoring brings everything back.
    pub fn trash_node(&mut self, id: NodeId) {
        if self.nodes.contains_key(&id) && !self.trash.contains(&id) {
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
        self.links.retain(|l| !gone.contains(&l.from) && !gone.contains(&l.to));
        for m in &mut self.maps {
            m.pins.retain(|p| !matches!(p.target, PinTarget::Scene(s) if gone.contains(&s)));
        }
        let fix = |s: &mut Span| {
            s.from = s.from.filter(|n| !gone.contains(n));
            s.until = s.until.filter(|n| !gone.contains(n));
        };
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

    /// All nodes of the manuscript in reading order with their depth.
    pub fn walk(&self) -> Vec<(usize, NodeId)> {
        fn go(b: &Book, ids: &[NodeId], depth: usize, out: &mut Vec<(usize, NodeId)>) {
            for id in ids {
                out.push((depth, *id));
                go(b, &b.node(*id).children, depth + 1, out);
            }
        }
        let mut out = Vec::with_capacity(self.nodes.len());
        go(self, &self.roots, 0, &mut out);
        out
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
            TextRef::Copyright => &self.matter.copyright,
            TextRef::Dedication => &self.matter.dedication,
            TextRef::Epigraph => &self.matter.epigraph,
            TextRef::Acknowledgements => &self.matter.acknowledgements,
            TextRef::AboutAuthor => &self.matter.about_author,
        })
    }
    pub fn text_mut(&mut self, at: TextRef) -> Option<&mut Text> {
        Some(match at {
            TextRef::Scene(id) => &mut Arc::make_mut(self.nodes.get_mut(&id)?).text,
            TextRef::Notes(id) => &mut Arc::make_mut(self.nodes.get_mut(&id)?).notes,
            TextRef::Sheet(id) => &mut Arc::make_mut(self.sheets.get_mut(&id)?).notes,
            TextRef::Copyright => &mut self.matter.copyright,
            TextRef::Dedication => &mut self.matter.dedication,
            TextRef::Epigraph => &mut self.matter.epigraph,
            TextRef::Acknowledgements => &mut self.matter.acknowledgements,
            TextRef::AboutAuthor => &mut self.matter.about_author,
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
        for top in self.roots.iter().chain(&self.trash) {
            let mut branch = BTreeSet::new();
            self.collect(*top, &mut branch);
            for id in branch {
                assert!(seen.insert(id), "{id:?} is in the tree twice");
            }
        }
        assert_eq!(seen.len(), self.nodes.len(), "a node is outside the tree");
        for (id, n) in &self.nodes {
            assert!(id.0 < self.next_id);
            n.text.check();
            n.notes.check();
            for c in &n.children {
                assert!(self.fits(Some(*id), self.node(*c).kind), "wrong level");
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
        let c1 = b.roots()[0];
        let part = b.add_node(None, 1, NodeKind::Part, "II").unwrap();
        let c2 = b.add_node(Some(part), 0, NodeKind::Chapter, "2").unwrap();
        for i in 0..3 {
            b.add_node(Some(c1), usize::MAX, NodeKind::Scene, &format!("a{i}")).unwrap();
            b.add_node(Some(c2), usize::MAX, NodeKind::Scene, &format!("b{i}")).unwrap();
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
        let (c1, last) = (b.roots()[0], *b.scenes().last().unwrap());
        b.move_node(last, Some(c1), 0).unwrap();
        b.check();
        assert_eq!(b.scenes()[0], last);
        assert_eq!(b.story_order(), story);
        b.move_in_story(last, 0);
        assert_eq!(b.story_order()[0], last);
    }

    #[test]
    fn prologues_have_no_number() {
        let mut b = Book::new("", "", Language::Turkish);
        let id = b.roots()[0];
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
    fn wrong_moves_are_refused() {
        let (mut b, _) = sample();
        let (c1, part) = (b.roots()[0], b.roots()[1]);
        let c2 = b.children(Some(part))[0];
        let scene = b.scenes()[5];
        assert_eq!(b.move_node(part, Some(c2), 0), Err(MoveError::IntoItself));
        assert_eq!(b.move_node(c1, Some(scene), 0), Err(MoveError::WrongLevel));
        assert_eq!(b.move_node(NodeId(999), None, 0), Err(MoveError::Missing));
        b.check();
    }

    #[test]
    fn trash_and_restore() {
        let (mut b, _) = sample();
        let (c1, scene) = (b.roots()[0], b.scenes()[0]);
        let other = b.scenes()[4];
        let id = b.new_id();
        b.links.push(Link { id, from: scene, to: other, note: String::new() });
        b.trash_node(c1);
        b.check();
        assert!(!b.is_live(scene) && !b.story_order().contains(&scene));
        b.move_node(c1, None, 0).unwrap();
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
        fn any_series_of_moves_keeps_the_book_whole(ops in prop::collection::vec((0usize..12, 0usize..13, 0usize..6, 0u8..4), 0..40)) {
            let (mut b, ids) = sample();
            for (id, parent, index, op) in ops {
                let id = ids[id % ids.len()];
                match op {
                    0 if b.get(id).is_some() => b.trash_node(id),
                    1 => b.move_in_story(id, index),
                    _ => _ = b.move_node(id, ids.get(parent).copied(), index),
                }
                b.check();
            }
            let json = serde_json::to_string(&b).unwrap();
            prop_assert_eq!(serde_json::from_str::<Book>(&json).unwrap(), b);
        }
    }
}
