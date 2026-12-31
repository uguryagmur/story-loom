//! A series of three books, for the loom: tests, pictures and the website.

use loom_core::*;
use std::collections::BTreeMap;

/// Characters, plotlines and places by the short names used in [`BOOKS`].
const PEOPLE: [(&str, &str, &str); 12] = [
    ("e", "Ela Tuna", "Mapmaker"),
    ("s", "Suna Tuna", "Her younger sister"),
    ("i", "İlyas", "Ferry captain"),
    ("h", "Dr Holt", "Collector of charts"),
    ("f", "Rıza Tuna", "The father, gone for eight years"),
    ("m", "Meryem", "Keeper of the archive"),
    ("c", "Çağan", "Customs officer"),
    ("n", "Nil", "İlyas's daughter"),
    ("a", "Aunt Şükran", "Knows more than she says"),
    ("k", "Kerem", "Diver"),
    ("v", "Viola Holt", "Her father's accountant"),
    ("o", "Old Osman", "The last lamp keeper"),
];
const LINES: [(&str, &str, usize); 6] = [
    ("M", "The missing island", 0),
    ("S", "The sisters", 2),
    ("D", "The debt", 3),
    ("A", "The archive", 4),
    ("H", "Holt's collection", 9),
    ("L", "Nil and Kerem", 6),
];
const PLACES: [(&str, &str); 7] = [
    ("l", "The lighthouse"),
    ("k", "Kızılada harbour"),
    ("o", "Open sea"),
    ("a", "The archive"),
    ("i", "The island"),
    ("h", "Holt House"),
    ("d", "The drowned village"),
];

/// Title, people (the first one tells it), place, plotlines, words.
type Scene = (&'static str, &'static str, &'static str, &'static str, usize);
type Chapter = (&'static str, &'static [Scene]);

const BOOKS: [(&str, &[Chapter]); 3] = [
    (
        "The Salt Road",
        &[
            (
                "The Letter",
                &[
                    ("A key without a door", "esa", "l", "MS", 1900),
                    ("Suna counts the cost", "sea", "l", "SD", 1400),
                    ("The map in the stove", "e", "l", "M", 900),
                ],
            ),
            (
                "Kızılada",
                &[
                    ("The ferry captain", "ein", "k", "M", 2100),
                    ("An offer", "shv", "k", "DH", 1700),
                    ("Papers, please", "sc", "k", "D", 1100),
                ],
            ),
            (
                "The Archive",
                &[
                    ("Meryem opens a drawer", "me", "a", "AM", 1600),
                    ("Two signatures", "emh", "a", "AH", 1800),
                    ("What the father wrote", "fm", "a", "A", 2300),
                ],
            ),
            (
                "Sisters",
                &[
                    ("The quarrel on the stairs", "se", "l", "S", 2000),
                    ("What Suna burned", "sf", "l", "S", 1200),
                    ("Aunt Şükran's tea", "ase", "l", "SA", 1300),
                ],
            ),
            (
                "Eleven Waves",
                &[
                    ("Ela goes on board", "ei", "o", "M", 1500),
                    ("The big one", "ie", "o", "M", 1900),
                    ("A light behind them", "ihv", "o", "MH", 1000),
                ],
            ),
            (
                "The Chase",
                &[
                    ("Çağan makes a call", "ch", "k", "DH", 900),
                    ("Suna follows", "scn", "k", "DS", 1400),
                    ("Fog", "ei", "o", "M", 1700),
                ],
            ),
            (
                "Low Tide",
                &[
                    ("One hour a day", "eih", "i", "MD", 2200),
                    ("The door", "es", "i", "MS", 1800),
                    ("The room below", "esf", "i", "MSA", 2600),
                ],
            ),
        ],
    ),
    (
        "The Drowned Map",
        &[
            (
                "After the Tide",
                &[
                    ("Nobody believes them", "esc", "k", "M", 1500),
                    ("Holt sends flowers", "sv", "l", "DH", 1200),
                    ("Nil finds a coin", "ni", "k", "L", 1000),
                ],
            ),
            (
                "The Diver",
                &[
                    ("Kerem goes down", "kn", "o", "L", 1900),
                    ("Roofs under water", "kne", "d", "LM", 2400),
                    ("Bad air", "nk", "d", "L", 1300),
                ],
            ),
            (
                "Holt House",
                &[
                    ("Forty clocks", "eh", "h", "H", 2000),
                    ("Viola's ledger", "vs", "h", "HD", 1700),
                    ("The empty frame", "vh", "h", "H", 1100),
                ],
            ),
            (
                "The Second Archive",
                &[
                    ("A shelf that is not there", "mo", "a", "A", 1600),
                    ("Old Osman talks", "om", "l", "A", 2100),
                    ("Meryem lies", "me", "a", "AM", 1200),
                ],
            ),
            (
                "Paid in Salt",
                &[
                    ("Suna signs", "svh", "h", "DHS", 1500),
                    ("The ferry is sold", "in", "k", "DL", 1800),
                    ("Ela finds out", "es", "l", "SD", 2200),
                ],
            ),
            (
                "Below",
                &[
                    ("The bell in the church", "ken", "d", "ML", 2500),
                    ("What Rıza hid", "fo", "d", "A", 1900),
                    ("The rope", "nk", "d", "L", 1000),
                ],
            ),
            (
                "Storm Warning",
                &[
                    ("Everyone leaves", "ic", "k", "D", 1300),
                    ("Ela stays", "eo", "l", "MS", 1600),
                    ("The lamp goes out", "oea", "l", "MA", 2300),
                ],
            ),
        ],
    ),
    (
        "The Last Lamp",
        &[
            (
                "Dark Coast",
                &[
                    ("Eleven ships", "ci", "o", "D", 1400),
                    ("Suna lights a fire", "sa", "l", "S", 1100),
                    ("A name in the log", "eo", "l", "A", 0),
                ],
            ),
            (
                "The Auction",
                &[
                    ("Lot 41", "hve", "h", "HM", 1900),
                    ("Viola raises her hand", "vhs", "h", "HD", 800),
                    ("The wrong map", "eh", "h", "HM", 0),
                ],
            ),
            ("Rıza", &[("The man on the pier", "fsea", "k", "SA", 600), ("Eight years", "fe", "l", "SA", 0)]),
            (
                "The Way Back",
                &[
                    ("All in one boat", "iesnk", "o", "MLS", 0),
                    ("The drowned bell rings", "ken", "d", "ML", 0),
                    ("Holt alone", "h", "i", "H", 0),
                ],
            ),
            ("The Last Lamp", &[("High water", "esih", "i", "MSDH", 0), ("Light", "seofm", "l", "MSA", 0)]),
        ],
    ),
];

const SENTENCES: [&str; 6] = [
    "The wind had turned in the night, and with it the smell of the harbour.",
    "She counted the steps again, because counting was easier than thinking.",
    "“You could have asked,” he said, and folded the paper along the old crease.",
    "Nobody on the island remembered who had painted the door green.",
    "There were things one said on a ferry and things one said on land.",
    "By the time the lamp was lit, the tide had taken the lower path.",
];

fn prose(words: usize, seed: usize) -> Text {
    let (mut out, mut count, mut i) = (String::new(), 0, seed);
    while count < words {
        let s = SENTENCES[i % SENTENCES.len()];
        count += s.split_whitespace().count();
        out += s;
        i += 1;
        out.push(if (i - seed).is_multiple_of(5) { '\n' } else { ' ' });
    }
    out.trim_end().into()
}

/// "The Salt Road", a trilogy: two books are written, the third is on its way.
pub fn series() -> Book {
    let mut b = Book::new("The Salt Road", "Defne Aydın", Language::EnglishUk);
    b.uid = "sample-series".into();
    b.title = "The Salt Road Trilogy".into();
    let mut people = BTreeMap::new();
    for (key, name, tagline) in PEOPLE {
        let id = b.add_sheet(SheetKind::Character, name);
        b.sheet_mut(id).expect("just added").tagline = tagline.into();
        people.insert(key, id);
    }
    let places: BTreeMap<_, _> =
        PLACES.iter().map(|(key, name)| (*key, b.add_sheet(SheetKind::Place, name))).collect();
    let mut lines = BTreeMap::new();
    for (key, name, color) in LINES {
        let id: PlotlineId = b.new_id();
        b.plotlines.insert(id, Named { name: name.into(), color: Rgb::nth(color) });
        lines.insert(key, id);
    }
    let mut all = vec![];
    for (nth, (title, chapters)) in BOOKS.into_iter().enumerate() {
        let volume = if nth == 0 { b.first() } else { b.add_volume(nth, title) };
        for id in b.children(volume).to_vec() {
            b.trash_node(id);
        }
        b.node_mut(volume).word_goal = Some([32_000, 35_000, 30_000][nth]);
        for (title, scenes) in chapters {
            let chapter =
                b.add_node(volume, usize::MAX, NodeKind::Chapter, title).expect("books take chapters");
            for (title, who, place, plots, words) in *scenes {
                let id =
                    b.add_node(chapter, usize::MAX, NodeKind::Scene, title).expect("chapters take scenes");
                let n = b.node_mut(id);
                n.status = match (nth, words) {
                    (0, _) => Status::Done,
                    (1, 0..1700) => Status::Revised,
                    (1, _) => Status::Draft,
                    (_, 0) => Status::Outlined,
                    _ => Status::Draft,
                };
                n.text = prose(*words, all.len());
                let who: Vec<_> = who
                    .char_indices()
                    .filter_map(|(i, c)| people.get(&who[i..i + c.len_utf8()]))
                    .copied()
                    .collect();
                n.pov = who.first().copied();
                n.characters = who.into_iter().collect();
                n.place = places.get(place).copied();
                n.plotlines =
                    plots.char_indices().filter_map(|(i, _)| lines.get(&plots[i..=i])).copied().collect();
                all.push(id);
            }
        }
    }
    b.empty_trash();
    // Rıza's own scenes happened years before the first book.
    b.move_in_story(all[8], 0);
    b.move_in_story(all[10], 1);
    b.move_in_story(all[37], 1);
    for (from, to, note) in [
        (0, 19, "The key"),
        (4, 33, "The debt comes due"),
        (10, 44, "The burned letter"),
        (23, 25, "The coin shows the way"),
        (30, 42, "The missing shelf"),
        (36, 50, "The bell"),
        (41, 54, "The lamp"),
    ] {
        let id = b.new_id();
        b.links.push(Link { id, from: all[from], to: all[to], note: note.into() });
    }
    for (title, text, important, color, from, until) in [
        ("Who has the map?", "Ela until the archive, then Holt, then the sea.", true, 0, 7, 7),
        ("Winter", "Short days, the ferry runs twice a week.", false, 3, 12, 26),
        ("Suna lies", "She must never say outright that the letter is gone.", true, 2, 1, 32),
        ("Check the tide tables", "One hour at low tide, a day later each time.", false, 7, 18, 20),
        ("Viola changes sides", "Plant it earlier: she looks away when Holt laughs.", true, 4, 33, 46),
        ("Rıza is alive", "The reader may guess it from here on.", true, 1, 37, 37),
        ("The last book is told backwards?", "Try it with the auction.", false, 9, 42, 54),
    ] {
        let id: StoryNoteId = b.new_id();
        let span = Span { from: Some(all[from]), until: Some(all[until]) };
        let color = Rgb::nth(color);
        b.notes.insert(id, StoryNote { title: title.into(), text: text.into(), important, color, span });
    }
    b
}

/// As large as a series gets: `books` with 100 scenes in each of 6 parts, 150 characters.
pub fn huge(books: usize) -> Book {
    let mut b = Book::new("Büyük Seri", "", Language::Turkish);
    b.uid = "sample-huge".into();
    b.title = "Büyük Seri".into();
    let people: Vec<_> = (0..150).map(|i| b.add_sheet(SheetKind::Character, &format!("Kişi {i}"))).collect();
    let places: Vec<_> = (0..40).map(|i| b.add_sheet(SheetKind::Place, &format!("Yer {i}"))).collect();
    let lines: Vec<PlotlineId> = (0..20).map(|_| b.new_id()).collect();
    for (i, id) in lines.iter().enumerate() {
        b.plotlines.insert(*id, Named { name: format!("Olay {i}"), color: Rgb::nth(i) });
    }
    let text = prose(120, 0);
    let mut all = vec![];
    for book in 0..books {
        let volume = if book == 0 { b.first() } else { b.add_volume(book, &format!("Kitap {book}")) };
        for part in 0..6 {
            let part =
                b.add_node(volume, usize::MAX, NodeKind::Part, &format!("Kısım {part}")).expect("fits");
            for chapter in 0..20 {
                let title = format!("Bölüm {chapter}");
                let chapter = b.add_node(part, usize::MAX, NodeKind::Chapter, &title).expect("fits");
                for _ in 0..5 {
                    let i = all.len();
                    let id = b
                        .add_node(chapter, usize::MAX, NodeKind::Scene, &format!("Sahne {i}"))
                        .expect("fits");
                    let n = b.node_mut(id);
                    // People stay for a while and come back later, like in a real book.
                    let cast = |k: usize| people[(i / 40 * 7 + (i * (k + 3) + k * k) % 12) % people.len()];
                    n.characters = (0..2 + i % 4).map(cast).collect();
                    n.pov = Some(cast(0));
                    n.place = Some(places[(i / 9 + i % 3) % places.len()]);
                    n.plotlines =
                        (0..1 + i % 3).map(|k| lines[(i / 60 + k * 5 + i % 4) % lines.len()]).collect();
                    n.text = text.clone();
                    n.status = Status::ALL[i * 5 / (books * 600) % Status::ALL.len()];
                    all.push(id);
                }
            }
        }
    }
    for i in 0..200 {
        let id = b.new_id();
        let (from, to) = (all[i * 13 % all.len()], all[(i * 13 + 5 + i * i % 400) % all.len()]);
        b.links.push(Link { id, from, to, note: format!("Neden {i}") });
        let id: StoryNoteId = b.new_id();
        let span =
            Span { from: Some(all[i * 14 % all.len()]), until: Some(all[(i * 14 + i % 30) % all.len()]) };
        let note = StoryNote {
            title: format!("Not {i}"),
            text: "Işık söner.".into(),
            important: i % 3 == 0,
            color: Rgb::nth(i),
            span,
        };
        b.notes.insert(id, note);
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_series_is_valid_and_complete() {
        let b = series();
        b.check();
        assert_eq!((b.volumes().len(), b.scenes().len()), (3, 55));
        assert_eq!((b.links.len(), b.notes.len()), (7, 7));
        for id in b.scenes() {
            let n = b.node(id);
            assert!(n.pov.is_some() && n.place.is_some() && !n.plotlines.is_empty(), "{}", n.title);
        }
    }

    #[test]
    fn the_huge_series_is_as_large_as_promised() {
        let b = huge(5);
        b.check();
        assert!(b.scenes().len() >= 3000 && b.volumes().len() == 5);
    }
}
