//! A kept version beside the text of today, scene by scene.

use crate::tree::titles;
use loom_core::{
    Book, NodeId, Snapshot, Text,
    compare::{Change, Line, compare},
};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Same,
    Changed,
    /// Not in the manuscript any more.
    Gone,
}

#[derive(Debug, PartialEq)]
pub enum Block {
    Line(Line),
    /// Paragraphs without a change, put away until the author asks for them.
    Fold(Vec<Line>),
}

#[derive(Debug, Default, PartialEq)]
pub struct Diff {
    pub blocks: Vec<Block>,
    /// Words added and removed since.
    pub added: usize,
    pub removed: usize,
}

pub struct Scene {
    pub id: NodeId,
    /// The title of today, or the old one if the scene is gone.
    pub title: String,
    /// The old title, if it was another one.
    pub was: Option<String>,
    pub state: State,
    /// Computed when there is time for it.
    pub diff: Option<Diff>,
}

/// The scenes of a version, changed ones first. `only` leaves out all others.
pub fn scenes(book: &Book, version: &Snapshot, only: Option<&HashSet<NodeId>>) -> Vec<Scene> {
    let titles = titles(book);
    let live: HashSet<NodeId> = book.scenes().into_iter().collect();
    let scene = |(id, title, text): &(NodeId, String, Text)| {
        let untitled = || crate::i18n::tr("Untitled scene").to_owned();
        let old = if title.trim().is_empty() { untitled() } else { title.clone() };
        let Some(now) = book.get(*id).filter(|_| live.contains(id)) else {
            return Scene { id: *id, title: old, was: None, state: State::Gone, diff: None };
        };
        let same = now.text == *text && now.title == *title;
        Scene {
            id: *id,
            title: titles.get(id).map_or_else(untitled, |t| t.name.clone()),
            was: (now.title != *title).then_some(old),
            state: if same { State::Same } else { State::Changed },
            diff: None,
        }
    };
    let wanted = |s: &&(NodeId, String, Text)| only.is_none_or(|o| o.contains(&s.0));
    let mut out: Vec<Scene> = version.scenes.iter().filter(wanted).map(scene).collect();
    out.sort_by_key(|s| s.state == State::Same);
    out
}

/// Compares one scene of a version with today.
pub fn diff(book: &Book, version: &Snapshot, id: NodeId, state: State) -> Diff {
    let Some((_, _, old)) = version.scenes.iter().find(|s| s.0 == id) else { return Diff::default() };
    // A scene that is gone is shown as it was, not crossed out.
    let now = if state == State::Gone { old } else { &book.node(id).text };
    // What an editor has suggested is not in the text yet.
    let lines = compare(&old.settled(false), &now.settled(false));
    let count = |change| {
        let words = lines.iter().flatten().filter(|s| s.0 == change);
        words.map(|s| Text::from(s.1.as_str()).word_count()).sum()
    };
    let (added, removed) = (count(Change::Added), count(Change::Removed));
    Diff { blocks: fold(lines, state == State::Gone), added, removed }
}

/// Keeps changed paragraphs with one neighbour on each side and folds the rest.
fn fold(lines: Vec<Line>, start: bool) -> Vec<Block> {
    let changed: Vec<bool> = lines.iter().map(|l| l.iter().any(|s| s.0 != Change::Same)).collect();
    let near = |i: usize| {
        (start && i < 3) || changed[i.saturating_sub(1)..(i + 2).min(changed.len())].contains(&true)
    };
    let shown: Vec<bool> = (0..lines.len()).map(near).collect();
    let mut out = vec![];
    let mut folded: Vec<Line> = vec![];
    let put_away = |folded: &mut Vec<Line>, out: &mut Vec<Block>| match folded.len() {
        0 => {}
        1 => out.push(Block::Line(folded.remove(0))),
        _ => out.push(Block::Fold(std::mem::take(folded))),
    };
    for (line, shown) in lines.into_iter().zip(shown) {
        if shown {
            put_away(&mut folded, &mut out);
            out.push(Block::Line(line));
        } else {
            folded.push(line);
        }
    }
    put_away(&mut folded, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{Language, snapshots};

    #[test]
    fn unchanged_paragraphs_are_folded() {
        let mut b = Book::new("", "", Language::Turkish);
        let id = b.scenes()[0];
        let text = |changed: &str| -> Text {
            let line = |i| if i == 5 { format!("Beşinci {changed}") } else { format!("satır {i}") };
            (0..12).map(line).collect::<Vec<_>>().join("\n").as_str().into()
        };
        b.node_mut(id).text = text("gün ağır geçti");
        snapshots::take(&mut b, "", "", &[id]);
        b.node_mut(id).text = text("gece ağır geçti");
        let version = b.snapshots[0].clone();
        let d = diff(&b, &version, id, State::Changed);
        let shape: Vec<usize> = d
            .blocks
            .iter()
            .map(|b| match b {
                Block::Line(l) => l.len(),
                Block::Fold(l) => l.len() * 100,
            })
            .collect();
        assert_eq!(shape, [400, 1, 4, 1, 500]);
        assert_eq!((d.added, d.removed), (1, 1));
    }

    #[test]
    fn scenes_know_what_became_of_them() {
        let mut b = Book::new("", "", Language::Turkish);
        let (chapter, first) = (b.children(b.first())[0], b.scenes()[0]);
        let mut add = |title| b.add_node(chapter, 9, loom_core::NodeKind::Scene, title).unwrap();
        let (second, third) = (add("İki"), add("Üç"));
        snapshots::take(&mut b, "", "", &[first, second, third]);
        b.node_mut(second).title = "Yeni".into();
        b.trash_node(third);
        let version = b.snapshots[0].clone();
        let all = scenes(&b, &version, None);
        let seen: Vec<_> = all.iter().map(|s| (s.title.as_str(), s.was.as_deref(), s.state)).collect();
        let expect = [
            ("Yeni", Some("İki"), State::Changed),
            ("Üç", None, State::Gone),
            ("Untitled scene", None, State::Same),
        ];
        assert_eq!(seen, expect);
        b.empty_trash();
        assert_eq!(diff(&b, &version, third, State::Gone).removed, 0);
        assert_eq!(scenes(&b, &version, Some(&[first].into())).len(), 1);
    }
}
