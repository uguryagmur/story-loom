//! The pictures of the app on the website and in the README, light and dark, and the still picture
//! of its opening. Needs ImageMagick, Node.js and Chrome, which the variable CHROME may name:
//! `cargo test -p storyloom --test site -- --ignored` writes site/images/*.webp and share.jpg.

use eframe::egui::{Vec2, vec2};
use egui_kittest::Harness;
use loom_core::*;
use std::{path::Path, process::Command, sync::Arc};
use storyloom::{app::App, cx::View, prefs::Prefs, sample, session::Session, theme::ThemeKind};

/// The sample has Turkish names, which its tests want. The website tells the same story in English.
const NAMES: [(&str, &str); 14] = [
    ("Ela", "Clara"),
    ("Suna", "Ruth"),
    ("Tuna", "Reed"),
    ("Rıza", "Thomas"),
    ("Şükran", "Margaret"),
    ("İlyas", "Amos"),
    ("Nil", "Nell"),
    ("Kerem", "Owen"),
    ("Meryem", "Hannah"),
    ("Çağan", "Grant"),
    ("Osman", "Walter"),
    ("Kızılada", "Redcliff"),
    ("Defne", "Emily"),
    ("Aydın", "Hart"),
];

const OPENING: &str = "The key came in an envelope without a stamp, on a Tuesday, when the ferry was not running.
Clara turned it over in her palm. It was heavier than it looked, and it smelled of salt and lamp oil. Somebody had tied a strip of paper to the ring, and on the paper, in a hand she had not seen for eight years, stood one word.
“Where did you get that?” Ruth asked from the stairs.
“It was under the door.”
“Nothing is ever under the door. We live on a rock.” Her sister came down the last steps and held out her hand, and then, when she saw the writing, she took the hand back.
Outside, the lamp began its round. It passed over the table, the cold stove, the two chairs and the third one that nobody used. Clara counted the seconds until it came back, as she had done as a child.
Eleven. It had always been twelve.";

fn sheet(b: &Book, name: &str) -> SheetId {
    *b.sheets.iter().find(|(_, s)| s.name == name).expect("in the sample").0
}

/// Every whole word of a text through `change`; what stands between the words stays.
fn each_word<'a>(text: &'a str, change: impl Fn(&'a str) -> &'a str) -> String {
    text.split_inclusive(|c: char| !c.is_alphanumeric())
        .map(|piece| {
            let word = piece.trim_end_matches(|c: char| !c.is_alphanumeric());
            change(word).to_owned() + &piece[word.len()..]
        })
        .collect()
}

/// Changes the names in the book as it is stored, so that no title, note or label is forgotten.
fn in_english(b: &Book) -> Book {
    let new_name = |word| NAMES.iter().find(|(old, _)| *old == word).map_or(word, |(_, new)| *new);
    let stored = serde_json::to_string(b).expect("a book can be stored");
    let mut english: Book =
        serde_json::from_str(&each_word(&stored, new_name)).expect("only names have changed");
    // Pictures are stored beside the text.
    english.assets = b.assets.clone();
    english
}

/// The sample with what its author would have added by now: a full sheet, a chart, a real first page.
fn series() -> Book {
    let mut b = in_english(&sample::series());
    let first = b.scenes()[0];
    b.node_mut(first).text = OPENING.into();
    let clara = b.sheet_mut(sheet(&b, "Clara Reed")).expect("just found");
    clara.fields = [
        ("Age", "31"),
        ("Wants", "To finish the map her father began"),
        ("Fears", "That he left because of her"),
        ("Secret", "She has drawn the island before, as a child, from memory"),
        ("Voice", "Short sentences. Counts things when she is afraid."),
    ]
    .map(|(name, value)| Field { name: name.into(), value: value.into() })
    .to_vec();
    clara.notes =
        "Never without a pencil. Trusts paper more than people, and the sea more than paper.".into();

    let nodes = [
        ("Aunt Margaret", [0.0, -260.0]),
        ("Thomas Reed", [-300.0, -230.0]),
        ("Old Walter", [-600.0, -120.0]),
        ("Clara Reed", [-300.0, 20.0]),
        ("Ruth Reed", [0.0, 20.0]),
        ("Hannah", [-600.0, 110.0]),
        ("Dr Holt", [330.0, -200.0]),
        ("Viola Holt", [330.0, 40.0]),
        ("Grant", [620.0, -90.0]),
        ("Amos", [-300.0, 270.0]),
        ("Nell", [0.0, 270.0]),
        ("Owen", [300.0, 270.0]),
    ];
    let relations = [
        ("Thomas Reed", "Clara Reed", RelationKind::Family, "father"),
        ("Thomas Reed", "Ruth Reed", RelationKind::Family, "father"),
        ("Thomas Reed", "Aunt Margaret", RelationKind::Family, "brother"),
        ("Clara Reed", "Ruth Reed", RelationKind::Family, "sisters"),
        ("Old Walter", "Thomas Reed", RelationKind::Friend, "kept the lamp for him"),
        ("Hannah", "Clara Reed", RelationKind::Friend, "lies to her once"),
        ("Dr Holt", "Ruth Reed", RelationKind::Rival, "holds her debt"),
        ("Dr Holt", "Viola Holt", RelationKind::Family, "daughter"),
        ("Dr Holt", "Grant", RelationKind::Command, "pays"),
        ("Viola Holt", "Ruth Reed", RelationKind::Friend, "changes sides"),
        ("Clara Reed", "Amos", RelationKind::Friend, "trusts"),
        ("Amos", "Nell", RelationKind::Family, "daughter"),
        ("Nell", "Owen", RelationKind::Love, ""),
    ];
    let nodes =
        nodes.map(|(name, pos)| ChartNode { sheet: sheet(&b, name), pos, span: Span::default() }).to_vec();
    let relations = relations.map(|(from, to, kind, label)| Relation {
        id: b.new_id(),
        from: sheet(&b, from),
        to: sheet(&b, to),
        kind,
        label: label.into(),
        span: Span::default(),
    });
    b.chart = Arc::new(Chart { nodes, relations: relations.to_vec() });
    b.check();
    b
}

#[test]
fn no_name_of_the_turkish_story_is_left() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site");
    let page = |name: &str| std::fs::read_to_string(root.join(name)).expect("part of the website");
    let (old, book) = (sample::series(), series());
    assert_eq!((book.scenes().len(), book.sheets.len()), (old.scenes().len(), old.sheets.len()));
    assert!(book.maps.iter().all(|map| !book.assets[&map.image].bytes.is_empty()));
    let texts = [
        ("the book", serde_json::to_string(&book).unwrap()),
        ("index.html", page("index.html")),
        ("loom.js", page("loom.js")),
    ];
    for (place, text) in &texts {
        for word in text.split(|c: char| !c.is_alphanumeric()) {
            assert!(!NAMES.iter().any(|(old, _)| *old == word), "{word} is still in {place}");
        }
    }
    // The pages tell the same story as the pictures: every person and every scene.
    let titles = book.scenes().into_iter().map(|id| book.node(id).title.clone());
    for name in book.sheets.values().map(|s| s.name.clone()).chain(titles) {
        assert!(texts[2].1.contains(&format!("\"{name}\"")), "{name} is not in loom.js");
    }
}

#[test]
fn the_opening_is_woven_from_the_threads_of_the_loom() {
    let site = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site");
    let [colors, loom] =
        ["hero/colors.js", "loom.js"].map(|name| std::fs::read_to_string(site.join(name)).unwrap());
    let threads = colors.lines().find(|line| line.contains("THREADS =")).expect("the list of threads");
    let threads: Vec<_> = threads.split('"').filter(|part| part.starts_with('#')).collect();
    assert!(threads.len() >= 8);
    for color in threads {
        assert!(loom.contains(color), "{color} is no thread of the loom");
    }
}

/// Kittest leaves an empty border of 8 points around the window; `-shave` takes it off again.
const BORDER: f32 = 8.0;

fn shoot(view: View, theme: ThemeKind, to: &Path) {
    let prefs = Prefs { theme, ..Prefs::default() };
    let book = series();
    let first = book.scenes()[0];
    let mut session = Session::new(book, None, None);
    session.nav.view = view;
    if view == View::Write {
        session.nav.node = Some(first);
    }
    let mut session = Some(session);
    let mut app = None;
    let mut h = Harness::builder()
        .with_size(vec2(1440.0, 900.0) + Vec2::splat(2.0 * BORDER))
        .with_pixels_per_point(2.0)
        .wgpu()
        .build_ui(move |ui| {
            let app = app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), session.take()));
            app.ui(ui);
        });
    h.run_steps(6);
    h.render().unwrap().save(to).unwrap();
}

#[test]
#[ignore = "writes a picture instead of checking anything"]
fn still_picture_of_the_opening() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/site/still.mjs");
    assert!(Command::new("node").arg(script).status().expect("Node.js is installed").success());
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_the_website() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (raw, site) = (root.join("target/site"), root.join("site/images"));
    std::fs::create_dir_all(&raw).unwrap();
    std::fs::create_dir_all(&site).unwrap();
    let views = [
        ("write", View::Write),
        ("loom", View::Loom),
        ("board", View::Board),
        ("timeline", View::Timeline),
        ("map", View::Map),
        ("relations", View::Relations),
        ("publish", View::Publish),
    ];
    // One thread for each screen: a picture takes seconds without optimisation.
    std::thread::scope(|threads| {
        for (name, view) in views {
            let (raw, site) = (&raw, &site);
            threads.spawn(move || {
                for (theme, suffix) in [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark")] {
                    let png = raw.join(format!("{name}-{suffix}.png"));
                    shoot(view, theme, &png);
                    // Two sizes, so that a phone does not load the picture of a large screen.
                    for (width, ending) in [("960", "-small"), ("1920", "")] {
                        let mut magick = Command::new("magick");
                        magick.arg(&png).args(["-shave", "16x16", "-resize", width]);
                        magick.args(["-quality", "78", "-define", "webp:method=6"]);
                        magick.arg(site.join(format!("{name}-{suffix}{ending}.webp")));
                        assert!(magick.status().expect("ImageMagick is installed").success());
                    }
                }
            });
        }
    });
}
