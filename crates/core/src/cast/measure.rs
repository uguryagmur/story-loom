//! How often the program is right, measured on whole stories with a list of what is true in them.
//!
//! `cargo test -p loom-core cast::measure -- --nocapture` shows the numbers and every mistake.

use super::*;
use crate::{Book, Language, NodeId, SheetId, SheetKind, TextRef, lang};
use std::collections::{BTreeMap, BTreeSet};

struct Story {
    name: &'static str,
    book: Book,
    scenes: Vec<Truth>,
    /// Kind, full name, and what else the program may call it.
    names: Vec<(SheetKind, Vec<String>)>,
    facts: BTreeSet<String>,
}

/// Who is in a scene, and where it happens, if it says so.
struct Truth {
    id: NodeId,
    who: BTreeSet<String>,
    place: Option<String>,
}

fn story(name: &'static str, language: Language, text: &str) -> Story {
    let (head, body) = text.split_once("\n# ").expect("a story has scenes");
    let parts: Vec<(&str, &str)> = body.split("\n# ").map(|s| s.split_once('\n').unwrap()).collect();
    let (mut names, mut facts) = (vec![], BTreeSet::new());
    for line in head.lines().filter(|l| !l.is_empty()) {
        let (what, rest) = line.split_once(' ').unwrap();
        let all = || rest.split(" | ").map(str::to_owned).collect::<Vec<_>>();
        match what {
            "who" => names.push((SheetKind::Character, all())),
            "place" => names.push((SheetKind::Place, all())),
            _ => _ = facts.insert(rest.to_owned()),
        }
    }
    let mut book = Book::new("", "", language);
    let first = book.scenes()[0];
    let chapter = book.parent(first).unwrap();
    let mut scenes = vec![];
    for (i, (truth, prose)) in parts.iter().enumerate() {
        let id = match i {
            0 => first,
            _ => book.add_node(chapter, i, crate::NodeKind::Scene, "").unwrap(),
        };
        let prose: Vec<&str> = prose.split("\n\n").map(str::trim).collect();
        *book.text_mut(TextRef::Scene(id)).unwrap() = prose.join("\n").as_str().into();
        let (who, place) = truth.split_once(" @ ").unwrap();
        let who = who.split(", ").filter(|w| *w != "-").map(str::to_owned).collect();
        scenes.push(Truth { id, who, place: (place != "-").then(|| place.to_owned()) });
    }
    for name in scenes.iter().flat_map(|s| s.who.iter().chain(&s.place)) {
        assert!(names.iter().any(|(_, n)| n[0] == *name), "{name} is not in the list");
    }
    Story { name, book, scenes, names, facts }
}

fn stories() -> [Story; 8] {
    [
        story("english_1", Language::EnglishUk, include_str!("stories/english_1.txt")),
        story("turkish_1", Language::Turkish, include_str!("stories/turkish_1.txt")),
        story("english_2", Language::EnglishUk, include_str!("stories/english_2.txt")),
        story("turkish_2", Language::Turkish, include_str!("stories/turkish_2.txt")),
        story("english_3", Language::EnglishUk, include_str!("stories/english_3.txt")),
        story("turkish_3", Language::Turkish, include_str!("stories/turkish_3.txt")),
        story("english_4", Language::EnglishUk, include_str!("stories/english_4.txt")),
        story("turkish_4", Language::Turkish, include_str!("stories/turkish_4.txt")),
    ]
}

const WHAT: [&str; 4] = ["new names", "facts", "scenes, all names known", "scenes, names as found"];

/// What was said and what is true.
#[derive(Default, Clone, Copy)]
struct Score {
    right: usize,
    said: usize,
    truth: usize,
}

impl Score {
    fn of<T: Ord + std::fmt::Debug>(what: &str, said: &BTreeSet<T>, truth: &BTreeSet<T>) -> Self {
        let wrong: Vec<_> = said.difference(truth).collect();
        let missed: Vec<_> = truth.difference(said).collect();
        if !wrong.is_empty() || !missed.is_empty() {
            println!("  {what}: wrong {wrong:?}, missed {missed:?}");
        }
        Self { right: said.intersection(truth).count(), said: said.len(), truth: truth.len() }
    }
    fn add(&mut self, other: Self) {
        self.right += other.right;
        self.said += other.said;
        self.truth += other.truth;
    }
    fn precision(self) -> f32 {
        if self.said == 0 { 1.0 } else { self.right as f32 / self.said as f32 }
    }
    fn recall(self) -> f32 {
        if self.truth == 0 { 1.0 } else { self.right as f32 / self.truth as f32 }
    }
    fn show(self, what: &str) {
        let Self { right, said, truth } = self;
        let (p, r) = (self.precision() * 100.0, self.recall() * 100.0);
        println!("  {what}: precision {p:.0}% ({right}/{said}), recall {r:.0}% ({right}/{truth})");
    }
}

impl Story {
    /// The full name of what the program calls so.
    fn full(&self, name: &str) -> String {
        let known = self.names.iter().find(|(_, all)| all.iter().any(|n| n == name));
        known.map_or_else(|| name.to_owned(), |(_, all)| all[0].clone())
    }
    fn new_names(&self) -> Score {
        let found = suggest(&self.book);
        let mut said = BTreeSet::new();
        for f in &found {
            // The same person twice is a mistake, too.
            if !said.insert((f.kind as u8, self.full(&f.name))) {
                said.insert((f.kind as u8, format!("{} again", f.name)));
            }
        }
        let truth = self.names.iter().map(|(kind, all)| (*kind as u8, all[0].clone())).collect();
        Score::of("new names", &said, &truth)
    }
    fn facts(&self) -> Score {
        let mut said = BTreeSet::new();
        for f in suggest(&self.book) {
            let name = self.full(&f.name);
            for fact in &f.facts {
                let about = lang::lower(Language::EnglishUk, &format!("{:?}", fact.about));
                said.insert(format!("{name}: {about} {}", fact.value));
            }
            said.extend(f.kin.iter().map(|k| format!("{name}: {} {}", k.word, self.full(&k.name))));
        }
        Score::of("facts", &said, &self.facts)
    }
    /// The book once everybody has a page: as she writes it, or as the program has found it.
    fn with_sheets(&self, by_hand: bool) -> Book {
        let mut book = self.book.clone();
        if by_hand {
            for (kind, all) in &self.names {
                book.add_sheet(*kind, &all[0]);
            }
            fill_all(&mut book, false);
        } else {
            let found = suggest(&book);
            accept(&mut book, &found, false, |_| vec![], |about| format!("{about:?}"));
        }
        book
    }
    /// What is filled in without asking: characters and the places of the scenes.
    fn scenes(&self, by_hand: bool) -> Score {
        let book = self.with_sheets(by_hand);
        let called: BTreeMap<SheetId, String> =
            book.sheets.iter().map(|(id, s)| (*id, self.full(&s.name))).collect();
        let mut out = Score::default();
        for (i, scene) in self.scenes.iter().enumerate() {
            let n = book.node(scene.id);
            let said = n.characters.iter().chain(&n.place).map(|id| called[id].clone()).collect();
            let truth = scene.who.iter().chain(&scene.place).cloned().collect();
            out.add(Score::of(&format!("scene {}", i + 1), &said, &truth));
        }
        out
    }
}

/// The first pair was written to tune the rules, the next two showed mistakes that were mended.
/// The last was read right the first time, and only names with a hyphen have changed since.
/// To know how good the rules are after another change, write a new story.
#[test]
fn what_is_found_is_right() {
    let mut all = [Score::default(); 4];
    for s in stories() {
        println!("{}", s.name);
        let scores = [s.new_names(), s.facts(), s.scenes(true), s.scenes(false)];
        for ((score, sum), what) in scores.into_iter().zip(&mut all).zip(WHAT) {
            score.show(what);
            sum.add(score);
            assert_eq!(score.right, score.said, "{}: {what} must not be wrong", s.name);
        }
    }
    println!("all");
    for ((sum, what), least) in all.into_iter().zip(WHAT).zip([0.85, 0.9, 0.65, 0.65]) {
        sum.show(what);
        assert!(sum.recall() >= least, "{what}: too much is missed");
    }
}
