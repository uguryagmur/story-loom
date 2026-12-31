//! How long frames take, and pictures of a very large series.

use super::common::*;
use eframe::egui::{Event, Modifiers, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use storyloom::{app::App, cx::View, prefs::Prefs, session::Session, theme::ThemeKind};

/// The time the app needs per frame while moving through 5 books with 3,000 scenes.
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_the_loom() {
    let mut h = open_at(huge(), vec2(1440.0, 900.0));
    h.event(Event::PointerMoved(pos2(800.0, 400.0)));
    let mut worst: f64 = 0.0;
    for level in 0..14 {
        let mut times = vec![];
        for i in 0..90 {
            h.event(Event::MouseWheel {
                unit: eframe::egui::MouseWheelUnit::Point,
                delta: if i % 60 < 30 { vec2(-60.0, -20.0) } else { vec2(60.0, 20.0) },
                phase: eframe::egui::TouchPhase::Move,
                source: eframe::egui::MouseWheelSource::Trackpad,
                modifiers: Modifiers::NONE,
            });
            let start = std::time::Instant::now();
            h.step();
            times.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        times.sort_by(f64::total_cmp);
        println!("zoom {level}: median {:.2} ms, slowest of 90 {:.2} ms", times[45], times[89]);
        worst = worst.max(times[45]);
        h.get_by_label("Zoom in").click();
        h.run_steps(40);
        h.event(Event::PointerMoved(pos2(800.0, 400.0)));
        h.run_steps(2);
    }
    assert!(worst < 4.0, "{worst:.2} ms");
}

/// Pictures of richer states in target/shots/loom-*.png.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let picture = |theme, name| {
        let mut s = Session::new(huge(), None, None);
        s.nav.view = View::Loom;
        let (mut s, prefs) = (Some(s), Prefs { theme, ..Prefs::default() });
        let mut h: Ui = Harness::builder()
            .with_size(vec2(1440.0, 900.0))
            .with_pixels_per_point(1.5)
            .wgpu()
            .build_ui_state(
                move |ui, app: &mut Option<App>| {
                    app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), s.take())).ui(ui);
                },
                None,
            );
        h.run_steps(8);
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
        std::fs::create_dir_all(&dir).unwrap();
        h.render().unwrap().save(dir.join(format!("loom-huge-{name}.png"))).unwrap();
    };
    std::thread::scope(|s| {
        s.spawn(|| picture(ThemeKind::Light, "light"));
        s.spawn(|| picture(ThemeKind::Dark, "dark"));
    });
}
