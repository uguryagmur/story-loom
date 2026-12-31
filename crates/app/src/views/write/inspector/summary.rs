//! What a folded part of the inspector says about its content.

use crate::{i18n::tr, widgets};
use loom_core::{Book, NodeId, SheetId};

fn list<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let names: Vec<_> = names.map(str::trim).filter(|n| !n.is_empty()).collect();
    names.join(", ")
}

pub fn people(book: &Book, id: NodeId) -> String {
    let n = book.node(id);
    let others = n.characters.iter().filter(|c| Some(**c) != n.pov);
    let all = n.pov.iter().chain(others).chain(&n.place);
    list(all.filter_map(|id: &SheetId| book.sheets.get(id)).map(|s| s.name.as_str()))
}

pub fn threads(book: &Book, id: NodeId) -> String {
    let n = book.node(id);
    let plotlines = n.plotlines.iter().filter_map(|p| book.plotlines.get(p));
    let labels = n.labels.iter().filter_map(|l| book.labels.get(l));
    list(plotlines.chain(labels).map(|n| n.name.as_str()).chain(n.keywords.iter().map(String::as_str)))
}

pub fn turn(book: &Book, id: NodeId) -> String {
    let n = book.node(id);
    let first = |s: &str| s.lines().next().unwrap_or_default().trim().to_owned();
    let (before, after) = (first(&n.before), first(&n.after));
    if before.is_empty() || after.is_empty() { before + &after } else { format!("{before} → {after}") }
}

pub fn length(book: &Book, id: NodeId, words: usize) -> String {
    let n = book.node(id);
    let goal = n.word_goal.filter(|g| *g > 0).map(|g| {
        tr!(
            "{words} of {goal}##how many words are written, and the goal",
            words = widgets::number(words),
            goal = widgets::number(g as usize)
        )
    });
    let export = n.exclude.then(|| tr("not in the export##of a scene, after a comma").to_owned());
    list(goal.iter().chain(&export).map(String::as_str))
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{Language, SheetKind};

    #[test]
    fn summaries_name_everything_once() {
        let mut b = Book::new("", "", Language::Turkish);
        let id = b.scenes()[0];
        assert_eq!(people(&b, id) + &threads(&b, id) + &turn(&b, id) + &length(&b, id, 5), "");
        let ela = b.add_sheet(SheetKind::Character, "Ela");
        let suna = b.add_sheet(SheetKind::Character, "Suna");
        let island = b.add_sheet(SheetKind::Place, "Kızılada");
        let n = b.node_mut(id);
        n.characters.extend([ela, suna]);
        (n.pov, n.place) = (Some(suna), Some(island));
        n.keywords.insert("anahtar".into());
        (n.before, n.after) = ("Kapı kapalı.\nHep.".into(), "Kapı açık.".into());
        (n.word_goal, n.exclude) = (Some(1200), true);
        assert_eq!(people(&b, id), "Suna, Ela, Kızılada");
        assert_eq!(threads(&b, id), "anahtar");
        assert_eq!(turn(&b, id), "Kapı kapalı. → Kapı açık.");
        assert_eq!(length(&b, id, 5), "5 of 1,200, not in the export");
    }
}
