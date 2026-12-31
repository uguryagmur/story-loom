//! What the author can change on the chart.

use super::tidy;
use loom_core::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

pub fn chart(b: &mut Book) -> &mut Chart {
    Arc::make_mut(&mut b.chart)
}
pub fn node(b: &mut Book, sheet: SheetId) -> Option<&mut ChartNode> {
    chart(b).nodes.iter_mut().find(|n| n.sheet == sheet)
}
pub fn relation(b: &mut Book, id: RelationId) -> Option<&mut Relation> {
    chart(b).relations.iter_mut().find(|r| r.id == id)
}

/// Characters who are not on the chart, by name.
pub fn waiting(b: &Book) -> Vec<SheetId> {
    let on: BTreeSet<SheetId> = b.chart.nodes.iter().map(|n| n.sheet).collect();
    let mut out: Vec<(&SheetId, &Arc<Sheet>)> =
        b.sheets.iter().filter(|(id, s)| s.kind == SheetKind::Character && !on.contains(id)).collect();
    out.sort_by(|a, b_| lang::compare(b.language, &a.1.name, &b_.1.name));
    out.into_iter().map(|(id, _)| *id).collect()
}

/// Puts a character on the chart. Ties from an earlier stay come back by themselves.
pub fn add(b: &mut Book, sheet: SheetId, pos: [f32; 2]) {
    if node(b, sheet).is_none() {
        chart(b).nodes.push(ChartNode { sheet, pos, span: Span::default() });
    }
}

/// The free place nearest to `near`.
pub fn free_spot(c: &Chart, near: [f32; 2]) -> [f32; 2] {
    let (dx, dy) = (tidy::COLUMN * 0.7, tidy::ROW * 0.9);
    let free = |p: &[f32; 2]| {
        c.nodes.iter().all(|n| (n.pos[0] - p[0]).abs() > dx * 0.9 || (n.pos[1] - p[1]).abs() > dy * 0.9)
    };
    // One of the rings must have room: they hold more places than there are people.
    (0..=c.nodes.len() as i32 + 1)
        .flat_map(|ring| {
            let side = -ring..=ring;
            side.clone()
                .flat_map(move |y| side.clone().map(move |x| (x, y)))
                .filter(move |(x, y)| x.abs().max(y.abs()) == ring)
        })
        .map(|(x, y)| [near[0] + x as f32 * dx, near[1] + y as f32 * dy])
        .find(free)
        .unwrap_or(near)
}

pub fn place(b: &mut Book, places: &BTreeMap<SheetId, [f32; 2]>) {
    for n in &mut chart(b).nodes {
        n.pos = places.get(&n.sheet).copied().unwrap_or(n.pos);
    }
}

/// Takes characters off the chart. They and their ties stay in the book.
pub fn remove(b: &mut Book, who: &BTreeSet<SheetId>) {
    chart(b).nodes.retain(|n| !who.contains(&n.sheet));
}

pub fn remove_relation(b: &mut Book, id: RelationId) {
    chart(b).relations.retain(|r| r.id != id);
}

pub fn swap(b: &mut Book, id: RelationId) {
    if let Some(r) = relation(b, id) {
        std::mem::swap(&mut r.from, &mut r.to);
    }
}

pub fn connect(b: &mut Book, from: SheetId, to: SheetId, kind: RelationKind, label: &str) -> RelationId {
    let id = b.new_id();
    let label = label.trim().into();
    chart(b).relations.push(Relation { id, from, to, kind, label, span: Span::default() });
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_finds_a_free_place() {
        let mut b = Book::new("", "", Language::Turkish);
        for i in 0..60 {
            let id = b.add_sheet(SheetKind::Character, &format!("Kişi {i}"));
            let pos = free_spot(&b.chart, [10.0, 20.0]);
            add(&mut b, id, pos);
            add(&mut b, id, [0.0, 0.0]);
        }
        let nodes = &b.chart.nodes;
        assert_eq!((nodes.len(), nodes[0].pos), (60, [10.0, 20.0]));
        for (i, a) in nodes.iter().enumerate() {
            for c in &nodes[..i] {
                assert!((a.pos[0] - c.pos[0]).abs() > 130.0 || (a.pos[1] - c.pos[1]).abs() > 130.0);
            }
        }
        assert!(waiting(&b).is_empty());
    }

    #[test]
    fn waiting_characters_are_sorted_and_keep_their_ties() {
        let mut b = Book::new("", "", Language::Turkish);
        let [i, c, d] = ["İlyas", "Çağla", "Deniz"].map(|n| b.add_sheet(SheetKind::Character, n));
        b.add_sheet(SheetKind::Place, "Ankara");
        assert_eq!(waiting(&b), [c, d, i]);
        add(&mut b, c, [0.0, 0.0]);
        add(&mut b, d, [200.0, 0.0]);
        let tie = connect(&mut b, c, d, RelationKind::Love, " aşk ");
        remove(&mut b, &[c].into());
        assert_eq!((waiting(&b), b.chart.relations[0].label.as_str()), (vec![c, i], "aşk"));
        swap(&mut b, tie);
        assert_eq!((b.chart.relations[0].from, b.chart.relations[0].to), (d, c));
        remove_relation(&mut b, tie);
        assert!(b.chart.relations.is_empty());
    }
}
