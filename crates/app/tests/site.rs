//! The pictures of the app on the website and in the README, light and dark. Needs ImageMagick:
//! `cargo test -p storyloom --test site -- --ignored` writes site/images/*.webp.

use eframe::egui::{Vec2, vec2};
use egui_kittest::Harness;
use loom_core::*;
use std::{path::Path, process::Command, sync::Arc};
use storyloom::{app::App, cx::View, prefs::Prefs, sample, session::Session, theme::ThemeKind};

const OPENING: &str = "The key came in an envelope without a stamp, on a Tuesday, when the ferry was not running.
Ela turned it over in her palm. It was heavier than it looked, and it smelled of salt and lamp oil. Somebody had tied a strip of paper to the ring, and on the paper, in a hand she had not seen for eight years, stood one word.
“Where did you get that?” Suna asked from the stairs.
“It was under the door.”
“Nothing is ever under the door. We live on a rock.” Her sister came down the last steps and held out her hand, and then, when she saw the writing, she took the hand back.
Outside, the lamp began its round. It passed over the table, the cold stove, the two chairs and the third one that nobody used. Ela counted the seconds until it came back, as she had done as a child.
Eleven. It had always been twelve.";

fn sheet(b: &Book, name: &str) -> SheetId {
    *b.sheets.iter().find(|(_, s)| s.name == name).expect("in the sample").0
}

/// The sample with what its author would have added by now: a full sheet, a chart, a real first page.
fn series() -> Book {
    let mut b = sample::series();
    let first = b.scenes()[0];
    b.node_mut(first).text = OPENING.into();
    let ela = b.sheet_mut(sheet(&b, "Ela Tuna")).expect("just found");
    ela.fields = [
        ("Age", "31"),
        ("Wants", "To finish the map her father began"),
        ("Fears", "That he left because of her"),
        ("Secret", "She has drawn the island before, as a child, from memory"),
        ("Voice", "Short sentences. Counts things when she is afraid."),
    ]
    .map(|(name, value)| Field { name: name.into(), value: value.into() })
    .to_vec();
    ela.notes = "Never without a pencil. Trusts paper more than people, and the sea more than paper.".into();

    let nodes = [
        ("Aunt Şükran", [0.0, -260.0]),
        ("Rıza Tuna", [-300.0, -230.0]),
        ("Old Osman", [-600.0, -120.0]),
        ("Ela Tuna", [-300.0, 20.0]),
        ("Suna Tuna", [0.0, 20.0]),
        ("Meryem", [-600.0, 110.0]),
        ("Dr Holt", [330.0, -200.0]),
        ("Viola Holt", [330.0, 40.0]),
        ("Çağan", [620.0, -90.0]),
        ("İlyas", [-300.0, 270.0]),
        ("Nil", [0.0, 270.0]),
        ("Kerem", [300.0, 270.0]),
    ];
    let relations = [
        ("Rıza Tuna", "Ela Tuna", RelationKind::Family, "father"),
        ("Rıza Tuna", "Suna Tuna", RelationKind::Family, "father"),
        ("Rıza Tuna", "Aunt Şükran", RelationKind::Family, "brother"),
        ("Ela Tuna", "Suna Tuna", RelationKind::Family, "sisters"),
        ("Old Osman", "Rıza Tuna", RelationKind::Friend, "kept the lamp for him"),
        ("Meryem", "Ela Tuna", RelationKind::Friend, "lies to her once"),
        ("Dr Holt", "Suna Tuna", RelationKind::Rival, "holds her debt"),
        ("Dr Holt", "Viola Holt", RelationKind::Family, "daughter"),
        ("Dr Holt", "Çağan", RelationKind::Command, "pays"),
        ("Viola Holt", "Suna Tuna", RelationKind::Friend, "changes sides"),
        ("Ela Tuna", "İlyas", RelationKind::Friend, "trusts"),
        ("İlyas", "Nil", RelationKind::Family, "daughter"),
        ("Nil", "Kerem", RelationKind::Love, ""),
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

/// Kittest leaves an empty border of 8 points around the window; `-shave` takes it off again.
const BORDER: f32 = 8.0;

fn shoot(view: View, theme: ThemeKind, to: &Path) {
    let prefs = Prefs { theme, ..Prefs::default() };
    let book = series();
    let (first, ela) = (book.scenes()[0], sheet(&book, "Ela Tuna"));
    let mut session = Session::new(book, None, None);
    session.nav.view = view;
    match view {
        View::Write => session.nav.node = Some(first),
        View::World => session.nav.sheet = Some(ela),
        _ => {}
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
        ("world", View::World),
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
                        magick.args(["-quality", "80", "-define", "webp:method=6"]);
                        magick.arg(site.join(format!("{name}-{suffix}{ending}.webp")));
                        assert!(magick.status().expect("ImageMagick is installed").success());
                    }
                }
            });
        }
    });
}
