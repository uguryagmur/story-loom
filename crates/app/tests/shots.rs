//! Pictures of every screen, for looking at them:
//! `cargo test -p storyloom --test shots -- --ignored` writes target/shots/*.png.

use eframe::egui::{Vec2, vec2};
use egui_kittest::Harness;
use loom_core::Rgb;
use std::path::{Path, PathBuf};
use storyloom::{
    app::App,
    clock,
    cx::View,
    prefs::{Prefs, Recent},
    sample,
    session::Session,
    theme::ThemeKind,
};

fn folder() -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn shoot(name: &str, size: Vec2, prefs: Prefs, session: Option<Session>) {
    let mut session = Some(session);
    let mut app = None;
    let mut h = Harness::builder().with_size(size).with_pixels_per_point(1.5).wgpu().build_ui(move |ui| {
        let app = app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), session.take().flatten()));
        app.ui(ui);
    });
    h.run_steps(6);
    h.render().unwrap().save(folder().join(format!("{name}.png"))).unwrap();
}

/// So many books on the shelf of the first screen, every third one a series, and one file lost.
fn shelf(theme: ThemeKind, books: usize) -> Prefs {
    clock::fix("2027-03-14T19:30");
    let titles = ["Kış Güneşi", "The Salt Road", "Çığ", "Lighthouse Summer", "Günlük", "Fırtına Kuşu"];
    let files = folder().join("books");
    std::fs::create_dir_all(&files).unwrap();
    for i in (0..books).filter(|i| *i != 4) {
        std::fs::write(files.join(format!("{i}.loom")), "").unwrap();
    }
    let recent = (0..books).map(|i| Recent {
        path: files.join(format!("{i}.loom")),
        title: titles[i % titles.len()].into(),
        author: "Defne Aydın".into(),
        words: 4_210 + 7_919 * i,
        colors: if i % 3 == 1 { (i..i + 2 + i % 4).map(Rgb::nth).collect() } else { vec![] },
        opened: format!("2027-03-{:02}T09:30", 14 - i.min(13)),
        ..Recent::default()
    });
    Prefs { theme, author: "Defne Aydın".into(), recent: recent.collect(), ..Prefs::default() }
}

/// Set SHOTS=board,map to take only some of them.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn all_screens() {
    let only = std::env::var("SHOTS").unwrap_or_default();
    let wanted = |name: &str| only.is_empty() || only.split(',').any(|o| name.starts_with(o));
    let views = [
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
    for (theme, suffix) in
        [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
    {
        for (name, view) in views {
            if wanted(name) {
                let book = if name == "loom" { sample::series() } else { sample::book() };
                let mut s = Session::new(book, None, None);
                s.nav.view = view;
                let prefs = Prefs { theme, ..Prefs::default() };
                shoot(&format!("{name}-{suffix}"), vec2(1280.0, 800.0), prefs, Some(s));
            }
        }
        if wanted("home") {
            for books in [0, 1, 20] {
                let name = format!("home-{books}-{suffix}");
                shoot(&name, vec2(1280.0, 800.0), shelf(theme, books), None);
            }
            shoot(&format!("home-small-{suffix}"), vec2(820.0, 560.0), shelf(theme, 2), None);
        }
    }
}
