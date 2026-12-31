//! The mark of StoryLoom: threads that become the pages of a book, under a pen. The same
//! drawing as `assets/brand/mark.svg`, as shapes, so that it is sharp in every size.

use crate::theme::{BRAND_GOLD, BRAND_GREEN, mix};
use eframe::egui::{epaint::CubicBezierShape, epaint::PathStroke, *};

/// What the drawing covers of its square of 1024 points.
const FRAME: Rect = Rect { min: pos2(96.0, 160.0), max: pos2(928.0, 860.0) };
/// The threads that come from the left; the others mirror them.
const THREADS: [[Pos2; 4]; 3] = [
    [pos2(146.0, 404.0), pos2(296.0, 352.0), pos2(431.0, 448.0), pos2(712.0, 704.0)],
    [pos2(146.0, 492.0), pos2(296.0, 440.0), pos2(431.0, 534.4), pos2(672.0, 753.6)],
    [pos2(146.0, 580.0), pos2(296.0, 528.0), pos2(431.0, 620.8), pos2(632.0, 803.2)],
];
const THICK: f32 = 43.0;
/// A thread with the gap it leaves in the one below it.
const GAP: f32 = 67.0;

/// The mark on its dark tile, like the icon of the app.
pub fn logo(ui: &mut Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let ground = mix(BRAND_GREEN, Color32::BLACK, 0.2);
    ui.painter().rect_filled(rect, size * 0.225, ground);
    paint(ui.painter(), rect.shrink(size * 0.1), ground);
}

/// The mark alone. `ground` is the colour behind it.
pub fn mark(ui: &mut Ui, width: f32, ground: Color32) {
    let size = vec2(width, width * FRAME.height() / FRAME.width());
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    paint(ui.painter(), rect, ground);
}

fn paint(p: &Painter, rect: Rect, ground: Color32) {
    let scale = (rect.width() / FRAME.width()).min(rect.height() / FRAME.height());
    let at = move |q: Pos2| rect.center() + (q - FRAME.center()) * scale;
    let gold = move |q: Pos2| {
        let way = at(pos2(850.0, 850.0)) - at(pos2(150.0, 180.0));
        let part = (q - at(pos2(150.0, 180.0))).dot(way) / way.length_sq();
        let (light, dark) = (mix(BRAND_GOLD, Color32::WHITE, 0.4), mix(BRAND_GOLD, Color32::BLACK, 0.24));
        if part < 0.5 {
            mix(light, BRAND_GOLD, part.max(0.0) * 2.0)
        } else {
            mix(BRAND_GOLD, dark, part.min(1.0) * 2.0 - 1.0)
        }
    };
    let thread = |points: &[Pos2]| {
        let points = points.iter().map(|q| at(*q)).collect();
        p.add(Shape::line(points, PathStroke::new_uv(THICK * scale, move |_, q| gold(q))));
    };

    let left = THREADS.map(|points| {
        let curve = CubicBezierShape::from_points_stroke(points, false, Color32::TRANSPARENT, Stroke::NONE);
        (0..=64).map(|i| curve.sample(i as f32 / 64.0)).collect::<Vec<_>>()
    });
    let right = left.clone().map(|t| t.into_iter().map(|q| pos2(1024.0 - q.x, q.y)).collect::<Vec<_>>());
    for points in left.iter().chain(&right) {
        thread(points);
        for end in [points[0], points[points.len() - 1]] {
            p.circle_filled(at(end), THICK / 2.0 * scale, gold(at(end)));
        }
    }
    // They cross like in a weave: one over, one under.
    for (i, a) in left.iter().enumerate() {
        for (j, b) in right.iter().enumerate() {
            let pairs = a.iter().flat_map(|p| b.iter().map(move |q| (*p, p.distance_sq(*q))));
            let Some((cross, _)) = pairs.min_by(|x, y| x.1.total_cmp(&y.1)) else { continue };
            let over = if (i + j) % 2 == 0 { b } else { a };
            let near = |far: f32| -> Vec<Pos2> {
                over.iter().copied().filter(|q| q.distance(cross) < far).collect()
            };
            let gap = near(58.0).into_iter().map(at).collect();
            p.add(Shape::line(gap, PathStroke::new(GAP * scale, ground)));
            thread(&near(74.0));
        }
    }

    let side = |x: f32| [pos2(512.0, 176.0), pos2(x, 233.2), pos2(x, 353.3), pos2(512.0, 462.0)];
    let curve =
        |x: f32| CubicBezierShape::from_points_stroke(side(x), false, Color32::TRANSPARENT, Stroke::NONE);
    let (there, back) = (curve(590.4), curve(433.6));
    let mut nib: Vec<Pos2> = (0..=24).map(|i| at(there.sample(i as f32 / 24.0))).collect();
    nib.extend((1..24).rev().map(|i| at(back.sample(i as f32 / 24.0))));
    p.add(Shape::convex_polygon(nib, gold(at(pos2(512.0, 300.0))), Stroke::NONE));
    p.circle_filled(at(pos2(512.0, 299.0)), 18.9 * scale, ground);
    p.line_segment([at(pos2(512.0, 299.0)), at(pos2(512.0, 436.0))], Stroke::new(8.0 * scale, ground));
}
