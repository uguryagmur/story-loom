//! Pictures of every screen, for looking at them:
//! `cargo test -p storyloom --test shots -- --ignored` writes target/shots/*.png.

use eframe::egui::{Vec2, vec2};
use egui_kittest::Harness;
use storyloom::{app::App, cx::View, prefs::Prefs, sample, session::Session, theme::ThemeKind};

fn shoot(name: &str, size: Vec2, theme: ThemeKind, session: Option<Session>) {
    let prefs = Prefs { theme, ..Prefs::default() };
    let mut session = Some(session);
    let mut app = None;
    let mut h = Harness::builder().with_size(size).with_pixels_per_point(1.5).wgpu().build_ui(move |ui| {
        let app = app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), session.take().flatten()));
        app.ui(ui);
    });
    h.run_steps(6);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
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
                shoot(&format!("{name}-{suffix}"), vec2(1280.0, 800.0), theme, Some(s));
            }
        }
        if wanted("home") {
            shoot(&format!("home-{suffix}"), vec2(1280.0, 800.0), theme, None);
        }
    }
}
