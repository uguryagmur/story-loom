//! Where something is used, and the question before it is deleted.

use super::Item;
use crate::{
    app::sentences,
    cx::Cx,
    i18n::{count, tr},
    widgets,
};
use eframe::egui::Context;
use loom_core::{Book, Node, NodeKind, PinTarget};

#[derive(Debug, Default, PartialEq)]
pub struct Uses {
    scenes: usize,
    /// Labels can also be on chapters and parts.
    chapters: usize,
    trashed: usize,
    /// Characters, places and notes that carry a label.
    sheets: usize,
    chart: bool,
    relations: usize,
    maps: usize,
}

/// Whether a scene, chapter or part mentions it.
fn mentions(n: &Node, item: Item) -> bool {
    match item {
        Item::Sheet(id) => n.pov == Some(id) || n.place == Some(id) || n.characters.contains(&id),
        Item::Plotline(id) => n.plotlines.contains(&id),
        Item::Label(id) => n.labels.contains(&id),
    }
}

pub fn uses(book: &Book, item: Item) -> Uses {
    let mut uses = Uses::default();
    for (_, id) in book.walk() {
        let n = book.node(id);
        if mentions(n, item) {
            *(if n.kind == NodeKind::Scene { &mut uses.scenes } else { &mut uses.chapters }) += 1;
        }
    }
    let trashed = book.trash().iter().flat_map(|id| book.scenes_in(*id));
    uses.trashed = trashed.filter(|id| mentions(book.node(*id), item)).count();
    match item {
        Item::Sheet(id) => {
            uses.chart = book.chart.nodes.iter().any(|n| n.sheet == id);
            uses.relations = book.chart.relations.iter().filter(|r| r.from == id || r.to == id).count();
            let on_map = |m: &&loom_core::StoryMap| m.pins.iter().any(|p| p.target == PinTarget::Place(id));
            uses.maps = book.maps.iter().filter(on_map).count();
        }
        Item::Label(id) => uses.sheets = book.sheets.values().filter(|s| s.labels.contains(&id)).count(),
        Item::Plotline(_) => {}
    }
    uses
}

impl Uses {
    pub fn any(&self) -> bool {
        *self != Self::default()
    }
    /// "in 5 scenes, on the chart with 3 relations and on 1 map"
    fn places(&self) -> String {
        let mut parts = vec![];
        if self.scenes > 0 {
            parts.push(count!(
                self.scenes,
                "in {n} scene##in: It is used in 5 scenes and on 1 map",
                "in {n} scenes##in: It is used in 5 scenes and on 1 map"
            ));
        }
        if self.chapters > 0 {
            parts.push(count!(
                self.chapters,
                "in {n} chapter##in: It is used in 5 scenes and on 1 map",
                "in {n} chapters##in: It is used in 5 scenes and on 1 map"
            ));
        }
        if self.trashed > 0 {
            parts.push(count!(
                self.trashed,
                "in {n} scene in the trash##in: It is used in 5 scenes and on 1 map",
                "in {n} scenes in the trash##in: It is used in 5 scenes and on 1 map"
            ));
        }
        if self.sheets > 0 {
            parts.push(count!(
                self.sheets,
                "on {n} page##in: It is used in 5 scenes and on 1 map",
                "on {n} pages##in: It is used in 5 scenes and on 1 map"
            ));
        }
        if self.relations > 0 {
            parts.push(count!(
                self.relations,
                "on the chart with {n} relation##in: It is used in 5 scenes and on 1 map",
                "on the chart with {n} relations##in: It is used in 5 scenes and on 1 map"
            ));
        } else if self.chart {
            parts.push(tr("on the chart##in: It is used in 5 scenes and on 1 map").into());
        }
        if self.maps > 0 {
            parts.push(count!(
                self.maps,
                "on {n} map##in: It is used in 5 scenes and on 1 map",
                "on {n} maps##in: It is used in 5 scenes and on 1 map"
            ));
        }
        match parts.split_last() {
            Some((last, rest)) if !rest.is_empty() => tr!(
                "{some} and {last}##such as: in 5 scenes, on 1 page and on 1 map",
                some = widgets::list(rest.to_vec()),
                last = last
            ),
            _ => parts.concat(),
        }
    }
}

/// `None` while the question is open.
pub fn ask(ctx: &Context, cx: &Cx, item: Item) -> Option<bool> {
    let places = uses(cx.book, item).places();
    let head = tr!("Delete “{name}”?", name = item.name(cx.book));
    let body = match item {
        Item::Sheet(_) => tr("Your scenes stay, only the mention is taken out. Undo brings everything back."),
        Item::Plotline(_) => tr("Your scenes stay, only the plotline goes. Undo brings everything back."),
        Item::Label(_) => tr("What it is on stays, only the label goes. Undo brings everything back."),
    };
    let body = if places.is_empty() {
        body.into()
    } else {
        let used =
            tr!("It is used {places}.##such as: It is used in 5 scenes and on 1 map.", places = places);
        sentences(&used, body)
    };
    widgets::confirm(ctx, &cx.theme, "delete-world", &head, &body, tr("Delete##verb"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{LabelId, Language, NodeKind, Pin, SheetKind, StoryMap};

    #[test]
    fn every_kind_of_use_is_named() {
        let mut b = Book::new("", "", Language::Turkish);
        let (chapter, scene) = (b.children(b.first())[0], b.scenes()[0]);
        let place = b.add_sheet(SheetKind::Place, "Liman");
        assert!(!uses(&b, Item::Sheet(place)).any());
        b.node_mut(scene).place = Some(place);
        let gone = b.add_node(chapter, 1, NodeKind::Scene, "").unwrap();
        b.node_mut(gone).place = Some(place);
        b.trash_node(gone);
        let pin = Pin { id: b.new_id(), target: PinTarget::Place(place), pos: [0.5, 0.5] };
        let (id, image) = (b.new_id(), b.new_id());
        b.maps.push(StoryMap {
            id,
            name: String::new(),
            image,
            pins: vec![pin],
            pieces: vec![],
            water: Default::default(),
        });
        let item = Item::Sheet(place);
        assert_eq!(uses(&b, item).places(), "in 1 scene, in 1 scene in the trash and on 1 map");

        let label: LabelId = b.new_id();
        b.node_mut(chapter).labels.insert(label);
        b.sheet_mut(place).unwrap().labels.insert(label);
        let item = Item::Label(label);
        assert_eq!(uses(&b, item).places(), "in 1 chapter and on 1 page");

        let many = Uses { scenes: 5, chapters: 2, trashed: 3, sheets: 4, relations: 2, chart: true, maps: 2 };
        let said = "in 5 scenes, in 2 chapters, in 3 scenes in the trash, on 4 pages, \
                    on the chart with 2 relations and on 2 maps";
        assert_eq!(many.places(), said);
        let one = Uses { relations: 1, ..Uses::default() };
        assert_eq!(one.places(), "on the chart with 1 relation");
    }
}
