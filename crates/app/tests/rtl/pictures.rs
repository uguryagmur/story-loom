//! `SHOTS=write,map cargo test -p storyloom --test rtl -- --ignored` writes target/shots/rtl-*.png,
//! without SHOTS all screens.

use eframe::egui::vec2;
use egui_kittest::Harness;
use loom_core::{Book, Language};
use std::path::Path;
use storyloom::{app::App, clock, cx::View, i18n, prefs::Prefs, sample, session::Session, theme::ThemeKind};

pub const VIEWS: [(&str, View); 9] = [
    ("write", View::Write),
    ("loom", View::Loom),
    ("board", View::Board),
    ("timeline", View::Timeline),
    ("world", View::World),
    ("relations", View::Relations),
    ("map", View::Map),
    ("progress", View::Progress),
    ("publish", View::Publish),
];

/// The sample with Arabic in the places where one writes most.
pub fn arabic_book() -> Book {
    let mut b = sample::book();
    b.language = Language::Arabic;
    let titles = ["المنارة (القديمة)", "رسالة من Ela", "في الميناء، ليلًا", "25 خطوة إلى البحر"];
    let first = b.first();
    *b.title_mut(first) = "طريق الملح".into();
    for (i, id) in b.scenes().into_iter().enumerate() {
        let n = b.node_mut(id);
        n.title = titles[i % titles.len()].into();
        n.synopsis = "تعود ليلى إلى المدينة بعد 12 عامًا، وتجد باب المنارة مفتوحًا.".into();
        if i < 3 {
            n.text = "قالت ليلى: «لن أعود إلى هناك أبدًا»، ثم أغلقت الباب (ببطء).\n\
                      كان البحر هادئًا في الساعة 5:30، ولم يكن في الميناء سوى سفينة Ela القديمة التي \
                      انتظرت 12 عامًا.\nنظرت إلى الرسالة مرة أخرى؛ ما الذي أخفاه عنها؟"
                .into();
        }
    }
    b
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn all_screens() {
    let only = std::env::var("SHOTS").unwrap_or_default();
    let dir = std::env::var("SHOTS_IN").map_or_else(
        |_| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots"),
        |dir| Path::new(&dir).to_owned(),
    );
    std::fs::create_dir_all(&dir).unwrap();
    let looks = [
        ("light", ThemeKind::Light, vec2(1280.0, 800.0)),
        ("dark", ThemeKind::Dark, vec2(1280.0, 800.0)),
        ("small", ThemeKind::Parchment, vec2(820.0, 560.0)),
    ];
    std::thread::scope(|threads| {
        for (look, theme, size) in looks {
            let (only, dir) = (&only, &dir);
            threads.spawn(move || {
                clock::fix("2027-03-14T19:30");
                // Everything in Arabic, an English book in an Arabic window and the other way round.
                for (kind, menus, book) in [
                    ("ar", Language::Arabic, arabic_book as fn() -> Book),
                    ("en-book", Language::Arabic, sample::book),
                    ("en-window", Language::EnglishUs, arabic_book),
                ] {
                    i18n::set(menus);
                    let home = [("home", None)].into_iter();
                    for (name, view) in home.chain(VIEWS.map(|(name, view)| (name, Some(view)))) {
                        let file = format!("{name}-{kind}-{look}");
                        if !only.is_empty() && !only.split(',').any(|o| file.starts_with(o)) {
                            continue;
                        }
                        let session = view.map(|view| {
                            let mut s = Session::new(book(), None, None);
                            s.nav.view = view;
                            s
                        });
                        let mut session = Some(session);
                        let mut app = None;
                        let harness = Harness::builder().with_size(size).with_pixels_per_point(1.5).wgpu();
                        let mut h = harness.build_ui(move |ui| {
                            let prefs = Prefs { theme, ..Prefs::default() };
                            let app = app
                                .get_or_insert_with(|| App::new(ui.ctx(), prefs, session.take().flatten()));
                            app.ui(ui);
                        });
                        h.run_steps(8);
                        h.render().unwrap().save(dir.join(format!("rtl-{file}.png"))).unwrap();
                    }
                }
            });
        }
    });
}
