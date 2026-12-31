//! Turns the rows of a table into sheets and scenes.

use super::dates;
use super::split::numbered_title;
use super::words::{self, Apart, Kind, key, squeeze};
use super::xlsx::{Column, Mapping, Sheet, Target};
use super::{add, clear_if_empty};
use loom_core::{Book, Field, Named, NodeId, NodeKind, PlotlineId, Rgb, SheetId, SheetKind, Text};
use std::collections::{HashMap, HashSet};

/// Longer summaries of sheets go to their notes, because cards show one line.
const TAGLINE: usize = 120;

/// Adds the rows to the project and returns how many; scenes go into `volume`. A sheet or scene
/// with the same name is completed instead of added twice.
pub fn apply(book: &mut Book, volume: NodeId, sheet: &Sheet, mapping: &Mapping) -> usize {
    let rows = sheet.rows.iter().map(|r| Row::read(r, &mapping.columns)).filter(|r| *r != Row::default());
    let rows: Vec<Row> = rows.collect();
    if rows.is_empty() {
        return 0;
    }
    match mapping.target {
        Target::Skip => 0,
        Target::Sheets(kind) => {
            let mut names = Names::of(book);
            rows.into_iter().filter(|r| add_sheet(book, &mut names, kind, r)).count()
        }
        Target::Scenes => add_scenes(book, volume, &rows),
    }
}

/// The cells of one row by meaning.
#[derive(Clone, Debug, Default, PartialEq)]
struct Row {
    name: String,
    summary: String,
    notes: String,
    fields: Vec<Field>,
    chapter: String,
    when: String,
    place: String,
    characters: Vec<String>,
    pov: Vec<String>,
    plotlines: Vec<String>,
    keywords: Vec<String>,
    /// Plotline or character, and what happens.
    grid: Vec<(String, String)>,
}

impl Row {
    fn read(cells: &[String], columns: &[Column]) -> Self {
        let mut r = Self::default();
        for (value, column) in cells.iter().zip(columns).filter(|(v, _)| !v.trim().is_empty()) {
            let value = value.trim();
            let line = squeeze(value);
            match column {
                Column::Skip => {}
                Column::Name => join(&mut r.name, &line, " "),
                Column::Summary => join(&mut r.summary, value, "\n"),
                Column::Notes => join(&mut r.notes, value, "\n"),
                Column::Field(name) => r.fields.push(Field { name: name.clone(), value: value.into() }),
                Column::Chapter => join(&mut r.chapter, &line, " "),
                Column::When => join(&mut r.when, &line, " "),
                Column::Place => join(&mut r.place, &line, ", "),
                Column::Characters => r.characters.extend(names(value)),
                Column::Pov => r.pov.extend(names(value)),
                Column::Plotlines => r.plotlines.extend(names(value)),
                Column::Keywords => r.keywords.extend(names(value)),
                Column::Plotline(name) => r.grid.push((squeeze(name), value.into())),
            }
        }
        r
    }

    /// Whether the row says more than where it belongs.
    fn has_scene(&self) -> bool {
        *self != Row { chapter: self.chapter.clone(), ..Row::default() }
    }
}

fn join(all: &mut String, more: &str, between: &str) {
    if !all.is_empty() {
        all.push_str(between);
    }
    all.push_str(more);
}

fn names(value: &str) -> impl Iterator<Item = String> {
    value.split([',', ';', '\n']).map(squeeze).filter(|n| !n.is_empty())
}

/// Whether `new` is one of the entries, or some that follow each other. "4" is not in "42".
fn has_entry(all: &str, new: &str, between: &str) -> bool {
    format!("{between}{all}{between}").contains(&format!("{between}{new}{between}"))
}
/// Adds an entry that is not there yet.
fn complete(old: &mut String, new: &str, between: &str) {
    if !new.is_empty() && !has_entry(old, new, between) {
        join(old, new, between);
    }
}
fn complete_notes(notes: &mut Text, new: &str) {
    if notes.is_empty() {
        *notes = new.into();
    } else if !has_entry(&notes.plain(), new, "\n") {
        let end = notes.end();
        notes.insert(end..end, &format!("\n{new}"), Default::default());
    }
}

/// Everything in the book that a table can refer to by name.
struct Names {
    sheets: HashMap<(SheetKind, String), SheetId>,
    /// Characters by first name; nothing if several share it.
    first_names: HashMap<String, Option<SheetId>>,
    plotlines: HashMap<String, PlotlineId>,
    keywords: HashMap<String, String>,
}

impl Names {
    fn of(book: &Book) -> Self {
        let mut first_names = HashMap::new();
        for (id, s) in book.sheets.iter().filter(|(_, s)| s.kind == SheetKind::Character) {
            if let Some((first, _)) = key(&s.name).split_once(' ') {
                first_names.entry(first.to_owned()).and_modify(|n| *n = None).or_insert(Some(*id));
            }
        }
        let nodes = book.walk();
        let keywords = nodes.iter().flat_map(|(_, id)| &book.node(*id).keywords);
        Self {
            sheets: book.sheets.iter().rev().map(|(id, s)| ((s.kind, key(&s.name)), *id)).collect(),
            first_names,
            plotlines: book.plotlines.iter().rev().map(|(id, p)| (key(&p.name), *id)).collect(),
            keywords: keywords.map(|k| (key(k), k.clone())).collect(),
        }
    }

    fn find(&self, kind: SheetKind, name: &str) -> Option<SheetId> {
        let key = key(name);
        let by_first =
            || self.first_names.get(&key).copied().flatten().filter(|_| kind == SheetKind::Character);
        self.sheets.get(&(kind, key.clone())).copied().or_else(by_first)
    }
    fn sheet(&mut self, book: &mut Book, kind: SheetKind, name: &str) -> SheetId {
        self.find(kind, name).unwrap_or_else(|| self.new_sheet(book, kind, name))
    }
    fn new_sheet(&mut self, book: &mut Book, kind: SheetKind, name: &str) -> SheetId {
        let id = book.add_sheet(kind, name);
        self.sheets.insert((kind, key(name)), id);
        id
    }
    fn plotline(&mut self, book: &mut Book, name: &str) -> PlotlineId {
        *self.plotlines.entry(key(name)).or_insert_with(|| {
            let id = book.new_id();
            let color = Rgb::nth(book.plotlines.len());
            book.plotlines.insert(id, Named { name: name.into(), color });
            id
        })
    }
}

fn add_sheet(book: &mut Book, names: &mut Names, kind: SheetKind, row: &Row) -> bool {
    // A row without a name goes on with nothing to hold on to, but its words are kept.
    let name = if row.name.is_empty() { first_words(&row.text()) } else { row.name.clone() };
    if name.is_empty() {
        return false;
    }
    let known = names.sheets.get(&(kind, key(&name))).copied();
    let id = known.unwrap_or_else(|| names.new_sheet(book, kind, &name));
    let Some(s) = book.sheet_mut(id) else { return false };
    let mut notes = row.notes.clone();
    if !row.summary.is_empty() && row.summary != s.tagline {
        let short = row.summary.chars().count() <= TAGLINE && !row.summary.contains('\n');
        if s.tagline.is_empty() && short {
            s.tagline.clone_from(&row.summary);
        } else {
            notes = if notes.is_empty() { row.summary.clone() } else { format!("{}\n{notes}", row.summary) };
        }
    }
    if !notes.is_empty() {
        complete_notes(&mut s.notes, &notes);
    }
    for f in &row.fields {
        match s.fields.iter_mut().find(|old| key(&old.name) == key(&f.name)) {
            Some(old) => complete(&mut old.value, &f.value, "\n"),
            None => s.fields.push(f.clone()),
        }
    }
    true
}

impl Row {
    fn text(&self) -> String {
        let fields = self.fields.first().map_or("", |f| f.value.as_str());
        [&self.summary, &self.notes, fields].into_iter().find(|s| !s.is_empty()).unwrap_or_default().into()
    }
}

/// The start of a text as a title.
fn first_words(text: &str) -> String {
    const WORDS: usize = 6;
    let line = text.lines().find(|l| !l.trim().is_empty()).unwrap_or_default();
    let sentence = line.split_inclusive(['.', '!', '?', '…']).next().unwrap_or_default();
    let words: Vec<&str> = sentence.split_whitespace().collect();
    let cut = words.len() > WORDS;
    let title = words[..words.len().min(WORDS)].join(" ");
    let title = title.trim_end_matches(['.', ',', ';', ':']);
    if cut { format!("{title}…") } else { title.into() }
}

struct Scenes {
    names: Names,
    /// Scenes by title. Those of this table only match rows of the same chapter.
    by_title: HashMap<String, Vec<NodeId>>,
    added: HashSet<NodeId>,
    /// The scenes of the table in its order, with the chapter and date of their row.
    order: Vec<(NodeId, NodeId, String)>,
}

fn add_scenes(book: &mut Book, volume: NodeId, rows: &[Row]) -> usize {
    clear_if_empty(book, volume);
    let mut by_title: HashMap<String, Vec<NodeId>> = HashMap::new();
    for id in book.scenes_in(volume) {
        by_title.entry(key(&book.node(id).title)).or_default().push(id);
    }
    let mut all = Scenes { names: Names::of(book), by_title, added: HashSet::new(), order: vec![] };
    let mut chapter: Option<NodeId> = None;
    let mut count = 0;
    for row in rows {
        if !row.chapter.is_empty() {
            chapter = Some(find_chapter(book, volume, &row.chapter));
        }
        // An empty chapter cell means the one above; without any, the end of the book.
        let place = chapter.unwrap_or_else(|| {
            let last = chapters(book, volume).last().copied();
            last.unwrap_or_else(|| add(book, volume, NodeKind::Chapter, ""))
        });
        let mut row = row.clone();
        let mut in_grid = false;
        for (name, text) in std::mem::take(&mut row.grid) {
            let mut scene =
                Row { summary: text, when: row.when.clone(), place: row.place.clone(), ..Row::default() };
            match all.names.find(SheetKind::Character, &name) {
                Some(_) => scene.characters.push(name),
                None => scene.plotlines.push(name),
            }
            // What stands beside the grid goes with its first scene.
            scene.notes = std::mem::take(&mut row.notes);
            scene.fields = std::mem::take(&mut row.fields);
            scene.keywords = std::mem::take(&mut row.keywords);
            scene.pov = std::mem::take(&mut row.pov);
            scene.characters.append(&mut row.characters);
            scene.plotlines.append(&mut row.plotlines);
            all.add(book, place, &scene);
            count += 1;
            in_grid = true;
        }
        if in_grid && row.name.is_empty() && row.summary.is_empty() {
            continue;
        }
        if row.has_scene() {
            all.add(book, place, &row);
            count += 1;
        }
    }
    order_story(book, volume, &all.order);
    count
}

impl Scenes {
    fn add(&mut self, book: &mut Book, chapter: NodeId, row: &Row) {
        // "1" is a number for the author and no title. "On" and "Yedi" can be one.
        let numbered = words::numbered(&row.name).is_some_and(|n| n.1.is_empty())
            && !row.name.contains(char::is_alphabetic);
        let named = !row.name.is_empty() && (!numbered || row.text().is_empty());
        let title = if named { row.name.clone() } else { first_words(&row.text()) };
        let fits = |id: &&NodeId| {
            let same_text = named || book.node(**id).synopsis == row.summary;
            same_text && (!self.added.contains(*id) || book.children(chapter).contains(*id))
        };
        let same = self.by_title.get(&key(&title)).filter(|_| !title.is_empty());
        let known = same.and_then(|ids| {
            let here = ids.iter().filter(fits).find(|id| book.children(chapter).contains(id));
            here.or_else(|| ids.iter().find(fits)).copied()
        });
        let id = known.unwrap_or_else(|| {
            let id = add(book, chapter, NodeKind::Scene, &title);
            self.by_title.entry(key(&title)).or_default().push(id);
            self.added.insert(id);
            id
        });

        let mut who: Vec<SheetId> = vec![];
        for name in &row.characters {
            who.push(self.names.sheet(book, SheetKind::Character, name));
        }
        let pov: Vec<SheetId> =
            row.pov.iter().map(|n| self.names.sheet(book, SheetKind::Character, n)).collect();
        let place = (!row.place.is_empty()).then(|| self.names.sheet(book, SheetKind::Place, &row.place));
        let lines: Vec<PlotlineId> = row.plotlines.iter().map(|n| self.names.plotline(book, n)).collect();
        let keywords: Vec<String> = row
            .keywords
            .iter()
            .map(|k| self.names.keywords.entry(key(k)).or_insert_with(|| k.clone()).clone())
            .collect();

        let n = book.node_mut(id);
        complete(&mut n.synopsis, &row.summary, "\n");
        complete(&mut n.when, &row.when, ", ");
        n.pov = n.pov.or(pov.first().copied());
        n.characters.extend(who.into_iter().chain(pov));
        n.plotlines.extend(lines);
        n.keywords.extend(keywords);
        let mut notes: Vec<String> = vec![row.notes.clone()];
        notes.extend(row.fields.iter().map(|f| format!("{}: {}", f.name, f.value)));
        if n.place.is_some() && n.place != place && place.is_some() {
            notes.push(row.place.clone());
        }
        n.place = n.place.or(place);
        for note in notes.iter().filter(|n| !n.is_empty()) {
            complete_notes(&mut n.notes, note);
        }
        self.order.push((id, chapter, row.when.clone()));
    }
}

/// Chapters of a volume in reading order.
fn chapters(book: &Book, volume: NodeId) -> Vec<NodeId> {
    let all = book.walk_in(volume).into_iter().map(|(_, id)| id);
    all.filter(|id| book.node(*id).kind == NodeKind::Chapter).collect()
}

/// The chapter called "3", "Bölüm 3", "3. Deniz" or "Deniz"; makes it if it is missing.
fn find_chapter(book: &mut Book, volume: NodeId, name: &str) -> NodeId {
    let all = chapters(book, volume);
    let with_title = |book: &Book, title: &str| {
        all.iter().copied().find(|id| !title.is_empty() && key(&book.node(*id).title) == key(title))
    };
    if let Some(id) = with_title(book, name) {
        return id;
    }
    let parsed = words::heading(name).filter(|h| {
        let apart = !h.loose || matches!(h.apart, Apart::Likely | Apart::Always);
        h.kind == Kind::Chapter && apart
    });
    let (number, title) = match parsed {
        Some(h) => (h.number, h.title),
        None => numbered_title(name).map_or((None, name.into()), |(n, title)| (Some(n), title)),
    };
    if let Some(id) = with_title(book, &title) {
        return id;
    }
    // The author does not count prologue and epilogue.
    let is_named =
        |book: &Book, id: NodeId| words::heading(&book.node(id).title).is_some_and(|h| h.kind == Kind::Named);
    let mut counted: Vec<NodeId> = all.iter().copied().filter(|id| !is_named(book, *id)).collect();
    // New chapters go on in the last part.
    let parent = all.last().and_then(|id| book.parent(*id)).unwrap_or(volume);
    if let Some(n) = number.map(|n| n as usize).filter(|n| (1..=counted.len() + 100).contains(n)) {
        while counted.len() < n {
            counted.push(add(book, parent, NodeKind::Chapter, ""));
        }
        let id = counted[n - 1];
        if title.is_empty() || book.node(id).title.is_empty() {
            if !title.is_empty() {
                book.node_mut(id).title = title;
            }
            return id;
        }
    }
    add(book, parent, NodeKind::Chapter, if title.is_empty() { name } else { &title })
}

/// Sets the story order from a table that is sorted by story date and not by chapter.
fn order_story(book: &mut Book, volume: NodeId, order: &[(NodeId, NodeId, String)]) {
    let dates = || order.iter().map(|o| o.2.as_str()).filter(|d| !d.is_empty());
    let reading: HashMap<NodeId, usize> = chapters(book, volume).into_iter().zip(0..).collect();
    let by_chapter = order.iter().map(|o| reading.get(&o.1)).is_sorted();
    if by_chapter || dates().count() * 2 < order.len() || !dates::ascending(dates()) {
        return;
    }
    for pair in order.windows(2) {
        let (before, id) = (pair[0].0, pair[1].0);
        if before != id
            && let Some(at) = book.story_order().iter().position(|s| *s == before)
        {
            book.move_in_story(id, at + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::Language;

    fn run(book: &mut Book, target: Target, columns: &[Column], rows: &[&[&str]]) -> usize {
        let rows = rows.iter().map(|r| r.iter().map(|c| (*c).to_owned()).collect()).collect();
        let sheet = Sheet { name: String::new(), header: vec![String::new(); columns.len()], rows };
        let volume = book.first();
        let n = apply(book, volume, &sheet, &Mapping { target, columns: columns.to_vec() });
        book.check();
        n
    }
    fn titles(book: &Book, ids: &[NodeId]) -> Vec<String> {
        ids.iter().map(|id| book.node(*id).title.clone()).collect()
    }
    /// `title[scene|scene]` for every chapter.
    fn shape(book: &Book) -> Vec<String> {
        let chapter =
            |id: &NodeId| format!("{}[{}]", book.node(*id).title, titles(book, book.children(*id)).join("|"));
        chapters(book, book.first()).iter().map(chapter).collect()
    }
    fn new_book() -> Book {
        Book::new("", "", Language::EnglishUs)
    }

    #[test]
    fn a_known_character_is_completed() {
        use Column::*;
        let mut b = new_book();
        let id = b.add_sheet(SheetKind::Character, "Işıl");
        b.sheet_mut(id).unwrap().fields.push(loom_core::Field { name: "Yaş".into(), value: "42".into() });
        let columns = [Name, Summary, Notes, Field("YAŞ".into()), Field("Göz".into()), Skip];
        let long = "x ".repeat(100);
        let rows: &[&[&str]] = &[
            &["IŞIL", "Ressam", "Bir.", "42", "ela", "gone"],
            &["işil", "Anne", "İki.", "43", "", ""],
            &["", "", "", "", "", "only skipped"],
            &["Can", &long, "n", "", "", ""],
        ];
        assert_eq!(run(&mut b, Target::Sheets(SheetKind::Character), &columns, rows), 3);
        assert_eq!(b.sheets.len(), 2);
        let s = &b.sheets[&id];
        assert_eq!((s.name.as_str(), s.tagline.as_str()), ("Işıl", "Ressam"));
        assert_eq!(s.notes.plain(), "Bir.\nAnne\nİki.");
        let fields: Vec<_> = s.fields.iter().map(|f| (f.name.as_str(), f.value.as_str())).collect();
        assert_eq!(fields, [("Yaş", "42\n43"), ("Göz", "ela")]);
        let can = b.sheets.values().find(|s| s.name == "Can").unwrap();
        assert!(can.tagline.is_empty() && can.notes.plain().starts_with("x x"));
    }

    #[test]
    fn names_in_scenes_are_created_once() {
        use Column::*;
        let mut b = new_book();
        let deniz = b.add_sheet(SheetKind::Character, "Deniz Er");
        let columns = [Name, Characters, Pov, Place, Plotlines, Keywords, Field("Weather".into())];
        let rows: &[&[&str]] = &[
            &["a", "Deniz, İLYAS;Irmak\nCan", "ilyas", "Liman", "Aşk", "Sır", "snow"],
            &["b", "ırmak", "", "LİMAN", "AŞK; Ada", "sır", ""],
        ];
        assert_eq!(run(&mut b, Target::Scenes, &columns, rows), 2);
        assert_eq!((b.sheets.len(), b.plotlines.len()), (5, 2));
        let scenes = b.scenes();
        let (first, second) = (b.node(scenes[0]), b.node(scenes[1]));
        assert!(first.characters.contains(&deniz) && first.characters.len() == 4);
        assert_eq!(b.sheets[&first.pov.unwrap()].name, "İLYAS");
        assert_eq!((first.place, first.notes.plain().as_str()), (second.place, "Weather: snow"));
        assert_eq!((&first.keywords, second.plotlines.len()), (&second.keywords, 2));
    }

    #[test]
    fn scenes_go_to_their_chapters() {
        use Column::*;
        let mut b = new_book();
        let rows: &[&[&str]] = &[
            &["Bölüm 2", "a", ""],
            &["", "b", ""],
            &["4. The End", "c", ""],
            &["Kara", "", "He waits. Then he goes."],
            &["2", "1", "Storm at sea"],
            &["Epilogue", "", ""],
        ];
        assert_eq!(run(&mut b, Target::Scenes, &[Chapter, Name, Summary], rows), 5);
        assert_eq!(
            shape(&b),
            ["[]", "[a|b|Storm at sea]", "[]", "The End[c]", "Kara[He waits]", "Epilogue[]"]
        );

        // Without a chapter they go to the end. A prologue is not counted.
        let mut b = new_book();
        let c = b.children(b.first())[0];
        b.node_mut(c).title = "Prolog".into();
        let v = b.first();
        add(&mut b, v, NodeKind::Chapter, "Deniz");
        let rows: &[&[&str]] = &[&["", "x", ""], &["1", "y", ""], &["DENİZ", "z", ""]];
        run(&mut b, Target::Scenes, &[Chapter, Name, Summary], rows);
        assert_eq!(shape(&b), ["Prolog[]", "Deniz[x|y|z]"]);
    }

    #[test]
    fn scenes_with_the_same_name() {
        use Column::*;
        let mut b = new_book();
        let first = b.scenes()[0];
        b.node_mut(first).title = "Dinner".into();
        let rows: &[&[&str]] =
            &[&["1", "DINNER", "Soup."], &["1", "Dinner", "Fish."], &["2", "Lunch", ""], &["3", "Lunch", ""]];
        assert_eq!(run(&mut b, Target::Scenes, &[Chapter, Name, Summary], rows), 4);
        assert_eq!(shape(&b), ["[Dinner]", "[Lunch]", "[Lunch]"]);
        assert_eq!(b.node(first).synopsis, "Soup.\nFish.");
    }

    #[test]
    fn entries_that_are_part_of_others_are_kept() {
        use Column::*;
        let mut b = new_book();
        let rows: &[&[&str]] = &[
            &["Ela", "42", "Anne of three"],
            &["Ela", "4", "Anne"],
            &["Ela", "2", "three"],
            &["Ela", "42", "Anne"],
        ];
        run(&mut b, Target::Sheets(SheetKind::Character), &[Name, Field("Yaş".into()), Notes], rows);
        let s = b.sheets.values().next().unwrap();
        assert_eq!(s.fields[0].value, "42\n4\n2");
        assert_eq!(s.notes.plain(), "Anne of three\nAnne\nthree");

        let rows: &[&[&str]] = &[
            &["Dinner", "May 13", "He waits."],
            &["Dinner", "May 1", "He"],
            &["Dinner", "May 1", "He waits."],
        ];
        run(&mut b, Target::Scenes, &[Name, When, Summary], rows);
        let scene = b.node(b.scenes()[0]);
        assert_eq!((scene.when.as_str(), scene.synopsis.as_str()), ("May 13, May 1", "He waits.\nHe"));
    }

    #[test]
    fn only_digits_are_no_title() {
        use Column::*;
        let mut b = new_book();
        let rows: &[&[&str]] = &[
            &["1", "On", "She turns the light on."],
            &["1", "Yedi", "Yedi kişi gelir."],
            &["1", "I", "He speaks."],
            &["1", "4.", "The storm."],
            &["I, Claudius", "a", ""],
        ];
        run(&mut b, Target::Scenes, &[Chapter, Name, Summary], rows);
        assert_eq!(shape(&b), ["[On|Yedi|I|The storm]", "I, Claudius[a]"]);
    }

    #[test]
    fn story_order_follows_a_table_sorted_by_date() {
        use Column::*;
        let story = |rows: &[&[&str]]| {
            let mut b = new_book();
            run(&mut b, Target::Scenes, &[Chapter, Name, When], rows);
            titles(&b, b.story_order()).concat()
        };
        assert_eq!(
            story(&[&["3", "a", "1940"], &["1", "b", "May 1943"], &["2", "c", "Day 4 of 1950"]]),
            "abc"
        );
        assert_eq!(story(&[&["3", "a", "1950"], &["1", "b", "1943"], &["2", "c", "1940"]]), "bca");
        assert_eq!(story(&[&["1", "a", "1950"], &["2", "b", "1943"]]), "ab");
        assert_eq!(story(&[&["2", "a", ""], &["1", "b", ""]]), "ba");
    }

    #[test]
    fn nothing_to_add_changes_nothing() {
        let mut b = new_book();
        let before = b.clone();
        assert_eq!(run(&mut b, Target::Scenes, &[Column::Name], &[&[""], &[]]), 0);
        assert_eq!(run(&mut b, Target::Skip, &[Column::Name], &[&["a"]]), 0);
        assert!(b == before);
    }
}
