//! Finds texts that have no room: cut off, over each other, or out of their button.

use eframe::egui::{Rect, Shape, epaint::ClippedShape, pos2};

/// A line of text as it is painted, and the area it may paint in.
struct Line {
    /// The text it belongs to, by its number.
    of: usize,
    text: String,
    ink: Rect,
    clip: Rect,
}

/// What does not fit in this picture, in words.
pub fn problems(shapes: &[ClippedShape]) -> Vec<String> {
    let (mut lines, mut areas, mut found, mut texts) = (vec![], vec![], vec![], 0);
    for s in shapes {
        let to = s.transform_after_tessellation;
        each(&s.shape, &mut |shape| match shape {
            Shape::Rect(r) => {
                let area = to.mul_rect(r.rect);
                if r.fill.a() == 255 {
                    // What a dialog or a menu lies on is not in its way.
                    let covers = |l: &Line| {
                        area.contains_rect(l.ink) || area.height() > 60.0 && area.intersects(l.ink)
                    };
                    lines.retain(|l| !covers(l));
                }
                if r.fill.a() > 0 || r.stroke.width > 0.0 {
                    areas.push(area.intersect(to.mul_rect(s.clip_rect)));
                }
            }
            Shape::Text(t) => {
                let clip = s.clip_rect;
                if t.angle != 0.0 || t.opacity_factor == 0.0 {
                    return;
                }
                let words = t.galley.text();
                texts += 1;
                // The rows know better than the galley where an Arabic text ended up.
                let inks =
                    t.galley.rows.iter().filter(|r| r.visuals.mesh_bounds.is_positive()).map(|r| {
                        to.mul_rect(r.visuals.mesh_bounds.translate(r.pos.to_vec2() + t.pos.to_vec2()))
                    });
                let whole = inks.fold(Rect::NOTHING, Rect::union);
                if !whole.is_positive() || !clip.intersects(whole) {
                    return;
                }
                if t.galley.elided {
                    found.push(format!("shortened: {words}"));
                }
                if whole.left() < clip.left() - 1.0 || whole.right() > clip.right() + 1.0 {
                    found.push(format!("cut off: {words}"));
                }
                let button = areas.iter().rev().find(|a| a.contains(whole.center()));
                if let Some(b) = button
                    && b.height() < 60.0
                    && b.width() > 30.0
                    && (whole.left() < b.left() + 1.0 || whole.right() > b.right() - 1.0)
                {
                    found.push(format!("out of its button: {words}"));
                }
                for row in &t.galley.rows {
                    let ink = row.visuals.mesh_bounds.translate(row.pos.to_vec2() + t.pos.to_vec2());
                    let ink = to.mul_rect(ink);
                    if ink.is_positive() && clip.contains_rect(ink.shrink(1.0)) {
                        lines.push(Line { of: texts, text: row.text(), ink, clip });
                    }
                }
            }
            _ => {}
        });
    }
    for (i, a) in lines.iter().enumerate() {
        for b in &lines[..i] {
            // The same text twice is one with a halo, and lines of one paragraph are as far from
            // each other as their font says.
            let common = a.ink.intersect(b.ink);
            if a.of != b.of
                && a.text != b.text
                && common.width() > 1.5
                && common.height() > 1.5
                && a.clip.intersects(b.clip)
            {
                found.push(format!("over each other: {} | {}", b.text, a.text));
            }
        }
    }
    found
}

/// Fails if something does not fit, apart from what is about one of the `known` texts: names in
/// the sample that are too long on purpose, or that the edge of a chart cuts.
pub fn check(shapes: &[ClippedShape], known: &[&str], place: &str) {
    let mut found = problems(shapes);
    found.retain(|p| {
        let texts = p.split_once(": ").map_or(p.as_str(), |(_, texts)| texts);
        !texts.split(" | ").any(|text| known.contains(&text))
    });
    assert!(found.is_empty(), "{place}: {found:#?}");
}

fn each(shape: &Shape, see: &mut impl FnMut(&Shape)) {
    match shape {
        Shape::Vec(all) => all.iter().for_each(|s| each(s, see)),
        s => see(s),
    }
}

#[test]
fn texts_without_room_are_found() {
    use eframe::egui::{Align2, Color32, Context, FontId, RawInput, vec2};
    let show = |width: f32, second: f32| {
        let ctx = Context::default();
        let mut found = vec![];
        for _ in 0..3 {
            let mut out = ctx.run_ui(RawInput::default(), |ui| {
                let r = Rect::from_min_size(pos2(200.0, 100.0), vec2(width, 30.0));
                ui.painter().rect_filled(r, 3.0, Color32::RED);
                let font = FontId::proportional(14.0);
                ui.painter().text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    "A long word",
                    font.clone(),
                    Color32::WHITE,
                );
                let at = pos2(r.left(), r.bottom() + second);
                ui.painter().text(at, Align2::LEFT_TOP, "Another", font, Color32::WHITE);
            });
            found = problems(&out.shapes);
            out.textures_delta.clear();
        }
        found
    };
    assert_eq!(show(140.0, 20.0), Vec::<String>::new());
    assert_eq!(show(50.0, 20.0), ["out of its button: A long word"]);
    assert_eq!(show(140.0, -20.0), ["over each other: A long word | Another"]);
}
