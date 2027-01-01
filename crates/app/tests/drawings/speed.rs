//! How long a frame takes.

use super::*;
use loom_core::NodeKind;
use storyloom::views::map::drawings;

/// Maps full of drawings of all kinds: at rest, and while one moves the map.
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_a_map_with_300_drawings() {
    use eframe::egui::{Context, MouseWheelUnit, RawInput, TouchPhase, epaint};
    use std::time::Instant;
    let mut h = desk();
    let room = rect(&h, Role::Button, "Seas and oceans 1").width() - 10.0;
    let book = &mut h.state_mut().as_mut().unwrap().session.as_mut().unwrap().book;
    let chapter = book.children(book.first())[0];
    for i in 1..30 {
        book.add_node(chapter, i, NodeKind::Scene, "Işık").unwrap();
    }
    let scenes = book.scenes();
    let all: Vec<String> =
        drawings::ALL.iter().flat_map(|k| (0..k.count).map(|n| drawings::name(k, n))).collect();
    for i in 0..300 {
        let drawing = all[i * 7 % all.len()].clone();
        let (kind, _) = drawings::find(&drawing).unwrap();
        let size = drawings::first_width(kind, &drawings::art(&drawing).unwrap());
        let pos = [0.05 + (i % 20) as f32 * 0.047, 0.06 + (i / 20) as f32 * 0.062];
        let id = book.new_id();
        let mut piece = Piece { flip: i % 2 == 0, ..Piece::new(id, drawing, pos, size) };
        // Every third has a name, every fifth comes or goes with a scene.
        piece.name = if i % 3 == 0 { format!("Kızılada {i}") } else { String::new() };
        piece.from = (i % 10 == 0).then(|| scenes[i % scenes.len()]);
        piece.until = (i % 10 == 5).then(|| scenes[i % scenes.len()]);
        book.maps[0].pieces.push(piece);
    }
    let book = book.clone();
    let switch = rect(&h, Role::RadioButton, "Draw").center();
    for draw in [false, true] {
        let ctx = Context::default();
        let mut session = Session::new(book.clone(), None, None);
        session.nav.view = View::Map;
        let mut app = App::new(&ctx, Prefs::default(), Some(session));
        let mut frame = 0.0;
        let mut run = |events: Vec<Event>| {
            frame += 1.0;
            let screen_rect = Some(Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 900.0)));
            let input = RawInput { screen_rect, time: Some(frame / 60.0), events, ..Default::default() };
            let start = Instant::now();
            let mut out = ctx.run_ui(input, |ui| app.ui(ui));
            out.textures_delta.clear();
            let ui_time = start.elapsed().as_secs_f64() * 1000.0;
            let triangles: usize = ctx
                .tessellate(out.shapes, 2.0)
                .iter()
                .map(|c| match &c.primitive {
                    epaint::Primitive::Mesh(mesh) => mesh.indices.len() / 3,
                    _ => 0,
                })
                .sum();
            (ui_time, start.elapsed().as_secs_f64() * 1000.0, triangles)
        };
        if draw {
            // It can only be clicked once it is there.
            (0..5).for_each(|_| _ = run(vec![]));
            let pos = switch;
            for pressed in [true, false] {
                let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
                run(vec![Event::PointerMoved(pos), Event::PointerButton { pos, button, pressed, modifiers }]);
            }
        }
        for _ in 0..40 {
            run(vec![Event::PointerMoved(pos2(900.0, 450.0))]);
        }
        for what in ["at rest", "zooming", "playing", "scrolling the collection"] {
            let scrolls = what == "scrolling the collection";
            if scrolls && !draw {
                continue;
            }
            let over = if scrolls { pos2(150.0, 600.0) } else { pos2(900.0, 450.0) };
            run(vec![Event::PointerMoved(over)]);
            if what == "playing" {
                run(vec![key(Key::Space, true)]);
                run(vec![key(Key::Space, false)]);
            }
            let made = || all.iter().filter(|name| drawings::is_ready(&ctx, name, room, None)).count();
            let before = made();
            let mut times: Vec<_> = (0..200)
                .map(|i| {
                    let way = if i / 10 % 2 == 0 { 1.0 } else { -1.0 };
                    let wheel = |delta, modifiers| Event::MouseWheel {
                        unit: MouseWheelUnit::Point,
                        delta: vec2(0.0, delta),
                        phase: TouchPhase::Move,
                        source: eframe::egui::MouseWheelSource::Trackpad,
                        modifiers,
                    };
                    run(match what {
                        "zooming" => vec![wheel(way * 3.0, Modifiers::COMMAND)],
                        "scrolling the collection" => {
                            let down = i / 40 % 2 == 0;
                            vec![wheel(if down { -90.0 } else { 90.0 }, Modifiers::NONE)]
                        }
                        _ => vec![],
                    })
                })
                .collect();
            times.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (median, slow, triangles) = (times[100].0, times[190].0, times[100].2);
            times.sort_by(|a, b| a.1.total_cmp(&b.1));
            let with_triangles = times[100].1;
            assert!(!scrolls || made() > before + 60, "the list did not move");
            println!(
                "drawing {draw}, {what}: median {median:.2} ms, slow ones {slow:.2} ms, {with_triangles:.2} ms with {triangles} triangles"
            );
            assert!(median < 4.0);
            // New drawings come into sight in many of these frames, and each has to be made.
            assert!(!scrolls || slow < 4.0, "{slow}");
        }
    }
}

fn key(key: Key, pressed: bool) -> Event {
    Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }
}
