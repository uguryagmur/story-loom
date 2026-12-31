//! A small finished-looking book, to explore the app and for tests and screenshots.

mod series;

pub use series::{huge, series};

use loom_core::*;
use std::sync::Arc;

/// "The Salt Road": two sisters, a lighthouse and a map with a missing island.
pub fn book() -> Book {
    let mut b = Book::new("The Salt Road", "Defne Aydın", Language::EnglishUk);
    b.uid = "sample".into();
    let volume = b.first();
    b.volume_mut(volume).info.subtitle = "A novel".into();

    let mut person = |name: &str, tagline: &str, fields: &[(&str, &str)]| {
        let id = b.add_sheet(SheetKind::Character, name);
        let s = b.sheet_mut(id).expect("just added");
        s.tagline = tagline.into();
        s.fields = fields.iter().map(|(n, v)| Field { name: (*n).into(), value: (*v).into() }).collect();
        id
    };
    let ela = person(
        "Ela Tuna",
        "Mapmaker, 31",
        &[("Goal", "Find the island her father drew"), ("Fear", "Open water"), ("Voice", "Dry, precise")],
    );
    let suna = person(
        "Suna Tuna",
        "Her younger sister, 26",
        &[("Goal", "Sell the lighthouse"), ("Secret", "She burned the last letter")],
    );
    let ilyas =
        person("İlyas", "Ferry captain", &[("Goal", "Pay off the boat"), ("Habit", "Counts waves aloud")]);
    let holt = person(
        "Dr Holt",
        "Collector of charts",
        &[("Goal", "Own the last map"), ("Voice", "Polite, never answers")],
    );
    let light = b.add_sheet(SheetKind::Place, "The lighthouse");
    let harbour = b.add_sheet(SheetKind::Place, "Kızılada harbour");
    let sea = b.add_sheet(SheetKind::Place, "Open sea");

    let mut line = |name: &str, n: usize| {
        let id: PlotlineId = b.new_id();
        b.plotlines.insert(id, Named { name: name.into(), color: Rgb::nth(n) });
        id
    };
    let (search, sisters, debt) =
        (line("The missing island", 0), line("The sisters", 2), line("The debt", 3));
    let clue: LabelId = b.new_id();
    b.labels.insert(clue, Named { name: "Clue".into(), color: Rgb::nth(1) });
    let turn: LabelId = b.new_id();
    b.labels.insert(turn, Named { name: "Turning point".into(), color: Rgb::nth(4) });

    let first = b.children(volume)[0];
    b.trash_node(first);
    b.empty_trash();
    type Row<'a> = (
        &'a str,
        &'a str,
        Status,
        &'a str,
        SheetId,
        &'a [SheetId],
        SheetId,
        &'a [PlotlineId],
        Option<LabelId>,
        &'a str,
    );
    let chapters: [(&str, &[Row]); 4] = [
        (
            "The Letter",
            &[
                (
                    "A key without a door",
                    "Ela inherits the lighthouse and finds a map that shows an island nobody knows.",
                    Status::Done,
                    "3 March",
                    ela,
                    &[ela, suna],
                    light,
                    &[search, sisters],
                    Some(clue),
                    "The key was heavier than it looked, and it fitted nothing.\nEla tried it in the front door, the cellar door and the little iron door of the stove. Then she sat down on the lowest step of the lighthouse and laughed, because that was exactly the kind of thing her father would have left her: an answer, carefully wrapped, without the question.\n“He was not well at the end,” said Suna from the window.\n“He was never well. He was accurate.”",
                ),
                (
                    "Suna counts the cost",
                    "Suna wants to sell. She hides that a letter is missing.",
                    Status::Revised,
                    "3 March",
                    suna,
                    &[suna, ela],
                    light,
                    &[sisters, debt],
                    None,
                    "There were eleven rooms and nine of them leaked. Suna had written it all down on the back of the undertaker's bill, one line for each room, and at the bottom a number that made her want to open a window.",
                ),
            ],
        ),
        (
            "Kızılada",
            &[
                (
                    "The ferry captain",
                    "İlyas knows the current that is drawn on the map.",
                    Status::Revised,
                    "5 March",
                    ela,
                    &[ela, ilyas],
                    harbour,
                    &[search],
                    Some(clue),
                    "“That is not a coastline,” said İlyas, and turned the paper around. “That is a current. Whoever drew this did not look at the sea. He listened to it.”",
                ),
                (
                    "An offer",
                    "Dr Holt offers far too much money for a worthless map.",
                    Status::Draft,
                    "6 March",
                    suna,
                    &[suna, holt],
                    harbour,
                    &[debt],
                    Some(turn),
                    "Dr Holt had the kind of manners that made you check your pockets.",
                ),
            ],
        ),
        (
            "The Crossing",
            &[
                (
                    "Eleven waves",
                    "Ela goes on board although she cannot look at the water.",
                    Status::Draft,
                    "9 March",
                    ela,
                    &[ela, ilyas],
                    sea,
                    &[search],
                    None,
                    "Every eleventh wave was the big one. İlyas counted them aloud, softly, the way other people pray.",
                ),
                (
                    "What Suna burned",
                    "Suna confesses to the letter. Eight years earlier.",
                    Status::Outlined,
                    "Eight years earlier",
                    suna,
                    &[suna],
                    light,
                    &[sisters],
                    Some(turn),
                    "",
                ),
            ],
        ),
        (
            "The Island",
            &[
                (
                    "Low tide",
                    "The island exists for one hour a day.",
                    Status::Outlined,
                    "10 March",
                    ela,
                    &[ela, ilyas, holt],
                    sea,
                    &[search, debt],
                    Some(turn),
                    "",
                ),
                (
                    "The door",
                    "The key fits.",
                    Status::Idea,
                    "10 March",
                    ela,
                    &[ela, suna],
                    sea,
                    &[search, sisters],
                    None,
                    "",
                ),
            ],
        ),
    ];
    let mut scenes = vec![];
    for (title, rows) in chapters {
        let c = b.add_node(volume, usize::MAX, NodeKind::Chapter, title).expect("the root takes chapters");
        for (title, synopsis, status, when, pov, who, place, lines, label, text) in rows {
            let id = b.add_node(c, usize::MAX, NodeKind::Scene, title).expect("chapters take scenes");
            let n = b.node_mut(id);
            n.synopsis = (*synopsis).into();
            n.status = *status;
            n.when = (*when).into();
            n.pov = Some(*pov);
            n.characters = who.iter().copied().collect();
            n.place = Some(*place);
            n.plotlines = lines.iter().copied().collect();
            n.labels = label.iter().copied().collect();
            n.text = (*text).into();
            scenes.push(id);
        }
    }
    // Suna's confession happened long before everything else.
    b.move_in_story(scenes[5], 0);
    for (from, to, note) in [(0, 7, "The key"), (5, 1, "The burned letter"), (3, 6, "Holt follows them")] {
        let id = b.new_id();
        b.links.push(Link { id, from: scenes[from], to: scenes[to], note: note.into() });
    }
    let mut relations = vec![];
    for (from, to, kind, label, start) in [
        (ela, suna, RelationKind::Family, "sisters", None),
        (ela, ilyas, RelationKind::Friend, "trust", Some(scenes[2])),
        (suna, holt, RelationKind::Other, "owes money", Some(scenes[3])),
        (holt, ela, RelationKind::Rival, "wants the map", Some(scenes[6])),
    ] {
        let span = Span { from: start, until: None };
        relations.push(Relation { id: b.new_id(), from, to, kind, label: label.into(), span });
    }
    let nodes = [(ela, [0.0, 0.0]), (suna, [260.0, 0.0]), (ilyas, [0.0, 200.0]), (holt, [260.0, 200.0])];
    b.chart = Arc::new(Chart {
        nodes: nodes.map(|(sheet, pos)| ChartNode { sheet, pos, span: Span::default() }).to_vec(),
        relations,
    });
    b.node_mut(volume).word_goal = Some(80_000);
    b.goals = Goals { daily_words: Some(500), session_words: None };
    b
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_sample_is_a_valid_book() {
        super::book().check();
    }
}
