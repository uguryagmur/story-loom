//! How long frames take while moving through 5 books with 3,000 scenes.

use super::common::huge;
use eframe::egui::{
    Context, Event, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2, RawInput, Rect, TouchPhase, pos2, vec2,
};
use std::time::Instant;
use storyloom::{app::App, cx::View, prefs::Prefs, session::Session};

const LAYERS: [&str; 6] = ["notes", "plotlines", "characters", "places", "links", "rhythm"];
const MIDDLE: Pos2 = pos2(700.0, 420.0);

struct Bench {
    ctx: Context,
    app: App,
    frame: f64,
}

impl Bench {
    fn new(shown: &[&str]) -> Self {
        let ctx = Context::default();
        let mut session = Session::new(huge(), None, None);
        session.nav.view = View::Loom;
        let mut prefs = Prefs::default();
        prefs.loom.hidden = LAYERS.iter().filter(|l| !shown.contains(l)).map(|l| l.to_string()).collect();
        let app = App::new(&ctx, prefs, Some(session));
        let mut bench = Self { ctx, app, frame: 0.0 };
        bench.run(vec![Event::PointerMoved(MIDDLE)]);
        (0..30).for_each(|_| _ = bench.run(vec![]));
        bench
    }
    /// Milliseconds of one frame, without and with making the triangles.
    fn run(&mut self, events: Vec<Event>) -> (f64, f64) {
        self.frame += 1.0;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 900.0))),
            time: Some(self.frame / 60.0),
            events,
            ..Default::default()
        };
        let start = Instant::now();
        let out = self.ctx.run_ui(input, |ui| self.app.ui(ui));
        let ui = start.elapsed();
        assert!(!self.ctx.tessellate(out.shapes, 2.0).is_empty());
        (ui.as_secs_f64() * 1e3, start.elapsed().as_secs_f64() * 1e3)
    }
    /// Scrolls to and fro at every zoom. Returns the slowest median, without and with triangles.
    fn through_all_zooms(&mut self, name: &str) -> (f64, f64) {
        let mut slowest = (0.0f64, 0.0f64);
        for level in 0..13 {
            let mut times: Vec<_> = (0..60)
                .map(|i| {
                    let way = if i % 40 < 20 { -1.0 } else { 1.0 };
                    self.run(vec![Event::MouseWheel {
                        unit: MouseWheelUnit::Point,
                        delta: vec2(60.0, 20.0) * way,
                        phase: TouchPhase::Move,
                        source: MouseWheelSource::Trackpad,
                        modifiers: Modifiers::NONE,
                    }])
                })
                .collect();
            times.sort_by(|a, b| a.1.total_cmp(&b.1));
            let (median, worst) = (times[30], times[58]);
            println!(
                "{name}, zoom {level}: {:.2} ms, with triangles {:.2} ms, 2nd slowest {:.2} ms",
                median.0, median.1, worst.1
            );
            slowest = (slowest.0.max(median.0), slowest.1.max(median.1));
            self.run(vec![Event::Zoom(1.7)]);
            (0..5).for_each(|_| _ = self.run(vec![]));
        }
        slowest
    }
}

#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_the_loom() {
    let all = Bench::new(&LAYERS).through_all_zooms("all layers");
    let mut selected = Bench::new(&LAYERS);
    let session = selected.app.session.as_mut().unwrap();
    session.nav.node = Some(session.book.scenes()[1500]);
    (0..60).for_each(|_| _ = selected.run(vec![]));
    let selected = selected.through_all_zooms("with the panel");
    let bare = Bench::new(&[]).through_all_zooms("only books");
    let rhythm = Bench::new(&["rhythm"]).through_all_zooms("books and rhythm");
    println!("slowest medians: {all:.2?}, panel {selected:.2?}, books {bare:.2?}, with rhythm {rhythm:.2?}");
    assert!(all.0 < 4.0 && selected.0 < 4.0, "{all:?} {selected:?}");
}

/// A change of the book works out everything again.
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_the_loom_after_a_change() {
    let mut bench = Bench::new(&LAYERS);
    let mut times: Vec<f64> = (0..30)
        .map(|_| {
            bench.app.session.as_mut().unwrap().revision += 1;
            bench.run(vec![]).0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!("frame after a change: median {:.1} ms, slowest {:.1} ms", times[15], times[29]);
    assert!(times[15] < 50.0);
}
