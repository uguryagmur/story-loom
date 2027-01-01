//! The copy for an editor: one book of the project with nothing but its story, and the way its
//! changes come back.

use super::*;
use crate::lang;
use merge::merge;
use std::ops::Range;

mod merge;

/// What makes a book the copy for an editor. The program then shows nothing but the story, and
/// every change is marked.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Editorial {
    pub id: String,
    /// The uid of the author's book.
    pub of: String,
    /// Who it is for. Stands on every page.
    pub editor: String,
    /// It also opens on systems where a program cannot prevent pictures of the screen.
    pub any_system: bool,
}

/// What came of an editor's copy.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Brought {
    pub scenes: usize,
    pub changes: usize,
    /// Changes in paragraphs that the author has changed, too. They are comments now.
    pub comments: usize,
    /// Changes that have found no place: the scene is gone, or has no words.
    pub lost: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotBrought {
    /// Not the copy for an editor.
    NoCopy,
    OtherBook,
    /// Changes from another copy, by this editor, wait for a decision.
    Waiting(String),
}

/// A paragraph without the author's own marks.
fn bare(p: &Para) -> Para {
    let mut p = p.clone();
    p.format_range(0..p.text.len(), |f| (f.comment, f.highlight, f.change) = (None, None, None));
    p.change = None;
    let parts: Vec<_> = p.inners().map(|(part, _)| part).collect();
    for part in parts {
        if let Some(text) = p.inner_mut(part) {
            *text = bare_text(text);
        }
    }
    p
}
fn bare_text(text: &Text) -> Text {
    text.paras().iter().map(|p| bare(p)).collect::<Vec<_>>().into()
}
impl Book {
    /// One book of the project for an editor: its story, its title and its author, and nothing
    /// else. Scenes that are left out of the finished book, and all their names, are not in it.
    pub fn for_editor(&self, volume: NodeId, editor: &str, any_system: bool) -> Book {
        let mut nodes = BTreeMap::new();
        let mut out: BTreeSet<NodeId> = BTreeSet::new();
        let mut todo = vec![volume];
        while let Some(id) = todo.pop() {
            let Some(node) = self.get(id) else { continue };
            let children: Vec<_> =
                node.children.iter().copied().filter(|c| self.get(*c).is_some_and(|n| !n.exclude)).collect();
            todo.extend(&children);
            out.insert(id);
            // The title of a scene is a working title.
            let title = if node.kind == NodeKind::Scene { String::new() } else { node.title.clone() };
            let text = bare_text(&node.text.settled(false));
            nodes.insert(id, Arc::new(Node { kind: node.kind, title, children, text, ..Node::default() }));
        }
        let Info { title, author, .. } = self.volume(volume).info.clone();
        let info = Info { title, author, ..Info::default() };
        let uid = store::new_uid();
        let mut book = Book {
            next_id: self.next_id,
            language: self.language,
            shelf: vec![volume],
            volumes: [(volume, Arc::new(Volume { info, ..Volume::default() }))].into(),
            // The order in which things happen is the author's secret: here it is that of reading.
            story: vec![],
            nodes,
            assets: self.assets.clone(),
            editorial: Some(Editorial {
                id: store::new_uid(),
                of: self.uid.clone(),
                editor: lang::composed(editor.trim()),
                any_system,
            }),
            uid,
            ..Book::default()
        };
        book.story = book.scenes();
        book.drop_unused_pictures();
        for asset in book.assets.values_mut() {
            asset.name.clear();
        }
        book
    }

    /// Puts the changes of an editor's copy into this book as marks that wait for a decision.
    /// Coming twice, a copy replaces what of it is still waiting. `now`: see [`Comment::created`].
    pub fn bring_in(&mut self, copy: &Book, now: &str) -> Result<Brought, NotBrought> {
        let from = copy.editorial.as_ref().ok_or(NotBrought::NoCopy)?;
        if from.of != self.uid {
            return Err(NotBrought::OtherBook);
        }
        if let Some(before) = self.received.as_ref().filter(|r| r.id != from.id)
            && self.scenes().into_iter().any(|id| self.node(id).text.has_changes())
        {
            return Err(NotBrought::Waiting(before.editor.clone()));
        }
        self.received = Some(from.clone());
        let mut out = Brought::default();
        for id in copy.scenes() {
            let edited = &copy.node(id).text;
            let waiting = self.get(id).is_some_and(|n| n.text.has_changes());
            if !edited.has_changes() && !waiting {
                continue;
            }
            if self.get(id).is_none_or(|n| n.kind != NodeKind::Scene) || !self.is_live(id) {
                out.lost.extend(edited.settled(true).readable());
                continue;
            }
            let (mut text, apart) = merge(&self.node(id).text.settled(false), edited);
            // What goes to the same paragraph is one comment, or the last would hide the others.
            let mut remarks: BTreeMap<usize, (Range<Pos>, Vec<String>)> = BTreeMap::new();
            for a in apart {
                // The same words elsewhere are another change.
                let told = self.remarks_with(&text, &a.words);
                let has = |r: &Range<Pos>| {
                    let p = text.para(r.start.para);
                    p.marks.iter().any(|m| m.format.comment.is_some_and(|c| told.contains(&c)))
                };
                if place_for(&text, a.para, &told).is_some_and(|r| has(&r)) {
                    continue;
                }
                match place_for(&text, a.para, &BTreeSet::new()) {
                    Some(at) => remarks.entry(at.start.para).or_insert((at, vec![])).1.push(a.words),
                    None => out.lost.push(a.words),
                }
            }
            for (range, words) in remarks.into_values() {
                out.comments += words.len();
                let comment = CommentId(self.new_id());
                let from = Some(Remark { author: from.editor.clone(), change: None });
                let words = Comment { text: words.join("\n\n"), created: now.into(), resolved: false, from };
                self.comments.insert(comment, words);
                text.format(range, |f| f.comment = Some(comment));
            }
            let changes = text.changes().len() + text.inners().map(|(_, t)| t.changes().len()).sum::<usize>();
            out.changes += changes;
            out.scenes += usize::from(changes > 0);
            self.node_mut(id).text = text;
        }
        Ok(out)
    }

    /// The comments that tell of a change in these words.
    fn remarks_with(&self, text: &Text, words: &str) -> BTreeSet<CommentId> {
        let apart = |s: &str| format!("\n\n{s}\n\n");
        let tells = |c: &Comment| c.from.is_some() && apart(&c.text).contains(&apart(words));
        text.comments().into_iter().filter(|c| self.comments.get(c).is_some_and(tells)).collect()
    }

    /// Every change that waits for a decision, in the order of the book.
    pub fn tracked_changes(&self) -> Vec<(TextRef, TrackedChange)> {
        let mut out = vec![];
        for id in self.scenes() {
            let text = &self.node(id).text;
            if !text.has_changes() {
                continue;
            }
            out.extend(text.changes().into_iter().map(|c| (TextRef::Scene(id), c)));
            for (at, inner) in text.inners() {
                out.extend(inner.changes().into_iter().map(|c| (TextRef::Inner(id, at), c)));
            }
        }
        out
    }

    /// Accepts (`take`) or rejects one change, or all of a text.
    pub fn settle_change(&mut self, at: TextRef, range: Option<&Range<Pos>>, take: bool) {
        if let Some(text) = self.text_mut(at) {
            text.settle(range, take);
        }
    }
    /// The same for the whole book.
    pub fn settle_changes(&mut self, take: bool) {
        for id in self.scenes() {
            if self.node(id).text.has_changes() {
                self.node_mut(id).text.settle(None, take);
            }
        }
    }
}

/// Words without a comment at or before a paragraph, and if there are none, after it. Those in
/// `but` do not count.
fn place_for(text: &Text, para: usize, but: &BTreeSet<CommentId>) -> Option<Range<Pos>> {
    let count = text.paras().len();
    let free = |i: usize| Some(i).zip(free_words(text.para(i), but));
    let (i, r) = (0..=para.min(count - 1)).rev().find_map(free).or_else(|| (0..count).find_map(free))?;
    Some(Pos::new(i, r.start)..Pos::new(i, r.end))
}
/// The longest stretch of a paragraph that has neither a comment nor a change.
fn free_words(p: &Para, but: &BTreeSet<CommentId>) -> Option<Range<usize>> {
    if p.is_block() {
        return None;
    }
    let mut all: Vec<Range<usize>> = vec![];
    let free = |f: &Format| f.change.is_none() && f.comment.is_none_or(|c| but.contains(&c));
    for (seg, _) in p.segments().into_iter().filter(|(_, f)| free(f)) {
        match all.last_mut() {
            Some(last) if last.end == seg.start => last.end = seg.end,
            _ => all.push(seg),
        }
    }
    all.retain(|r| p.text[r.clone()].chars().any(char::is_alphanumeric));
    all.into_iter().max_by_key(|r| r.len())
}

#[cfg(test)]
mod tests;
