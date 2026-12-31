//! The window from right to left, for menus in Arabic.
//!
//! All screens are drawn from left to right. The finished picture is mirrored here, just before it
//! is painted, and the pointer goes the way back, so no screen has to know. Words are not turned
//! round: [`letters`] sets them anew, also where Arabic stands in a window from left to right.
//!
//! What must look the same in both windows (a map, a printed page, the text of the editor) asks
//! [`on`] and turns itself round before, so that the mirror turns it back.

mod letters;

pub use letters::{chars_in, done, on_page};

use crate::i18n;
use eframe::egui::{
    self, Context, CursorIcon, Event, FullOutput, Key, Plugin, Pos2, RawInput, Rect, Shape, TextureId, emath,
    epaint::{self, ColorMode, CornerRadius, Mesh},
};
use std::{cell::Cell, sync::Arc};

/// Signs without width around a part that has a direction of its own.
const APART: [char; 3] = ['\u{2066}', '\u{2068}', '\u{2069}'];

thread_local!(static ON: Cell<bool> = const { Cell::new(false) });

/// Whether this frame is mirrored. A new language of the menus counts from the next one on.
pub fn on() -> bool {
    ON.get()
}
/// The arrow that is on the key. In a mirrored window all others get the opposite one, since for
/// them the left is the right.
pub fn on_the_key(key: Key) -> Key {
    match key {
        Key::ArrowLeft if on() => Key::ArrowRight,
        Key::ArrowRight if on() => Key::ArrowLeft,
        key => key,
    }
}

pub fn install(ctx: &Context) {
    ctx.add_plugin(Mirror::default());
}

#[derive(Default)]
struct Mirror {
    letters: letters::Letters,
    /// The left edge of the window plus its right one: what a place and its image add up to.
    sum: f32,
}

impl Plugin for Mirror {
    fn debug_name(&self) -> &'static str {
        "mirror"
    }

    fn setup(&mut self, _: &Context) {
        // Another window of this thread may have been mirrored.
        ON.set(false);
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        ON.set(i18n::language().rtl());
        if !on() {
            return;
        }
        let window = input.screen_rect.unwrap_or_else(|| ctx.viewport_rect());
        self.sum = window.left() + window.right();
        for event in &mut input.events {
            turn_event(event, self.sum);
        }
    }

    fn output_hook(&mut self, ctx: &Context, out: &mut FullOutput) {
        for clipped in &mut out.shapes {
            if on() {
                let t = &mut clipped.transform_after_tessellation;
                t.translation.x = self.sum * (1.0 - t.scaling) - t.translation.x;
                clipped.clip_rect = turn_rect(clipped.clip_rect, self.sum);
                turn(&mut clipped.shape, self.sum, &mut |text| self.letters.turn(ctx, text));
            } else {
                each_text(&mut clipped.shape, &mut |text| self.letters.set(ctx, text));
            }
        }
        self.letters.forget_unused();
        if !on() {
            return;
        }
        let platform = &mut out.platform_output;
        platform.cursor_icon = turn_cursor(platform.cursor_icon);
        if let Some(ime) = &mut platform.ime {
            ime.rect = turn_rect(ime.rect, self.sum);
            ime.cursor_rect = turn_rect(ime.cursor_rect, self.sum);
        }
        if let Some(update) = &mut platform.accesskit_update {
            for (_, node) in &mut update.nodes {
                // The signs that keep names apart are only for the eye.
                if let Some(plain) = node.label().filter(|l| l.contains(APART)).map(|l| l.replace(APART, ""))
                {
                    node.set_label(plain);
                }
                if let Some(b) = node.bounds() {
                    let sum = f64::from(self.sum);
                    node.set_bounds(egui::accesskit::Rect { x0: sum - b.x1, x1: sum - b.x0, ..b });
                }
            }
        }
    }
}

fn turn_event(event: &mut Event, sum: f32) {
    match event {
        Event::PointerMoved(pos)
        | Event::PointerButton { pos, .. }
        | Event::MiddleClickPaste { pos, .. }
        | Event::Touch { pos, .. } => pos.x = sum - pos.x,
        Event::MouseMoved(way) | Event::MouseWheel { delta: way, .. } => way.x = -way.x,
        // Lists, trees and the timeline go where the arrow points.
        Event::Key { key: key @ Key::ArrowLeft, .. } => *key = Key::ArrowRight,
        Event::Key { key: key @ Key::ArrowRight, .. } => *key = Key::ArrowLeft,
        _ => {}
    }
}

fn turn_cursor(icon: CursorIcon) -> CursorIcon {
    use CursorIcon::*;
    match icon {
        ResizeEast => ResizeWest,
        ResizeWest => ResizeEast,
        ResizeNeSw => ResizeNwSe,
        ResizeNwSe => ResizeNeSw,
        ResizeNorthEast => ResizeNorthWest,
        ResizeNorthWest => ResizeNorthEast,
        ResizeSouthEast => ResizeSouthWest,
        ResizeSouthWest => ResizeSouthEast,
        icon => icon,
    }
}

fn turn_rect(r: Rect, sum: f32) -> Rect {
    Rect::from_x_y_ranges(sum - r.right()..=sum - r.left(), r.y_range())
}
fn turn_corners(r: CornerRadius) -> CornerRadius {
    CornerRadius { nw: r.ne, ne: r.nw, sw: r.se, se: r.sw }
}

/// Mirrors a shape at the middle of the window, `sum` being twice the middle.
fn turn(shape: &mut Shape, sum: f32, text: &mut impl FnMut(&mut epaint::TextShape)) {
    let points = |points: &mut [Pos2]| points.iter_mut().for_each(|p| p.x = sum - p.x);
    match shape {
        Shape::Noop => {}
        Shape::Vec(shapes) => shapes.iter_mut().for_each(|s| turn(s, sum, text)),
        Shape::Circle(s) => s.center.x = sum - s.center.x,
        Shape::Ellipse(s) => {
            s.center.x = sum - s.center.x;
            s.angle = -s.angle;
        }
        Shape::LineSegment { points: ends, .. } => points(ends),
        Shape::Path(s) => {
            points(&mut s.points);
            if let ColorMode::UV(color) = &s.stroke.color {
                let color = color.clone();
                s.stroke.color =
                    ColorMode::UV(Arc::new(move |r, p| color(turn_rect(r, sum), Pos2::new(sum - p.x, p.y))));
            }
        }
        Shape::Band(s) => {
            s.points.iter_mut().for_each(|p| p.x = sum - p.x);
            s.angle = -s.angle;
        }
        Shape::Rect(s) => {
            s.rect = turn_rect(s.rect, sum);
            s.corner_radius = turn_corners(s.corner_radius);
            s.angle = -s.angle;
        }
        Shape::Text(s) => {
            text(s);
            let turned = s.galley.rect.rotate_bb(emath::Rot2::from_angle(s.angle));
            s.pos.x = sum - s.pos.x - (turned.left() + turned.right());
        }
        Shape::Mesh(mesh) => turn_mesh(Arc::make_mut(mesh), sum),
        Shape::QuadraticBezier(s) => points(&mut s.points),
        Shape::CubicBezier(s) => points(&mut s.points),
        Shape::Callback(s) => s.rect = turn_rect(s.rect, sum),
        Shape::Clear(rect) => *rect = turn_rect(*rect, sum),
    }
}

/// A picture goes to its place, but is not turned round: a face looks to the same side.
fn turn_mesh(mesh: &mut Mesh, sum: f32) {
    let picture = mesh.texture_id != TextureId::default();
    let bounds = if picture { mesh.calc_bounds() } else { Rect::ZERO };
    for v in &mut mesh.vertices {
        v.pos.x = if picture { v.pos.x + sum - bounds.left() - bounds.right() } else { sum - v.pos.x };
    }
}

fn each_text(shape: &mut Shape, text: &mut impl FnMut(&mut epaint::TextShape)) {
    match shape {
        Shape::Vec(shapes) => shapes.iter_mut().for_each(|s| each_text(s, text)),
        Shape::Text(s) => text(s),
        _ => {}
    }
}

/// A rectangle of a picture that must look the same in both windows, as the screen has to draw it.
pub fn same(r: Rect, inside: Rect) -> Rect {
    if on() { turn_rect(r, inside.left() + inside.right()) } else { r }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Color32, Stroke, pos2, vec2};

    fn shapes() -> Vec<Shape> {
        let line = Stroke::new(1.0, Color32::RED);
        let mut mesh = Mesh::default();
        mesh.add_colored_rect(Rect::from_min_max(pos2(3.0, 4.0), pos2(9.0, 6.0)), Color32::RED);
        let mut picture = mesh.clone();
        picture.texture_id = TextureId::User(1);
        let r = Rect::from_min_size(pos2(10.0, 20.0), vec2(30.0, 40.0));
        let corners = CornerRadius { nw: 1, ne: 2, sw: 3, se: 4 };
        vec![
            Shape::circle_filled(pos2(5.0, 6.0), 3.0, Color32::RED),
            Shape::line_segment([pos2(1.0, 2.0), pos2(30.0, 4.0)], line),
            Shape::line(vec![pos2(1.0, 2.0), pos2(30.0, 4.0), pos2(7.0, 9.0)], line),
            Shape::rect_filled(r, corners, Color32::RED),
            Shape::mesh(mesh),
            Shape::mesh(picture),
            Shape::Vec(vec![Shape::circle_filled(pos2(40.0, 6.0), 3.0, Color32::RED)]),
        ]
    }

    #[test]
    fn twice_mirrored_is_the_same() {
        for shape in shapes() {
            let mut turned = shape.clone();
            turn(&mut turned, 100.0, &mut |_| {});
            assert_ne!(turned, shape);
            turn(&mut turned, 100.0, &mut |_| {});
            assert_eq!(turned, shape);
        }
    }

    #[test]
    fn shapes_change_sides() {
        let all: Vec<Shape> = shapes()
            .into_iter()
            .map(|mut s| {
                turn(&mut s, 100.0, &mut |_| {});
                s
            })
            .collect();
        let Shape::Rect(r) = &all[3] else { panic!("a rectangle") };
        assert_eq!(r.rect.x_range(), emath::Rangef::new(60.0, 90.0));
        assert_eq!(r.corner_radius, CornerRadius { nw: 2, ne: 1, sw: 4, se: 3 });
        let corner = |s: &Shape| match s {
            Shape::Mesh(m) => (m.calc_bounds().left(), m.vertices[0].pos.x),
            _ => panic!("a mesh"),
        };
        assert_eq!(corner(&all[4]), (91.0, 97.0), "an area is turned round");
        assert_eq!(corner(&all[5]), (91.0, 91.0), "a picture only moves");
    }

    #[test]
    fn the_pointer_goes_the_way_back() {
        let mut moved = Event::PointerMoved(pos2(30.0, 5.0));
        turn_event(&mut moved, 100.0);
        assert_eq!(moved, Event::PointerMoved(pos2(70.0, 5.0)));
        let mut way = Event::MouseMoved(vec2(3.0, 5.0));
        turn_event(&mut way, 100.0);
        assert_eq!(way, Event::MouseMoved(vec2(-3.0, 5.0)));
    }

    /// What a window shows, and how many texts were set anew for it.
    fn shown(menus: loom_core::Language, plugin: bool) -> (Vec<epaint::ClippedShape>, usize) {
        i18n::set(menus);
        let ctx = Context::default();
        if plugin {
            install(&ctx);
        }
        crate::fonts::install(&ctx, &[]);
        let mut shapes = vec![];
        for _ in 0..3 {
            let mut out = ctx.run_ui(RawInput::default(), |ui| {
                ui.horizontal(|ui| ui.button("Işık (1)"));
                ui.label("Ты где? Fiancée → 25 %");
                ui.separator();
                ui.text_edit_singleline(&mut String::from("Straße"));
            });
            out.textures_delta.clear();
            shapes = out.shapes;
        }
        (shapes, ctx.plugin_opt::<Mirror>().map_or(0, |m| m.lock().letters.made.len()))
    }

    #[test]
    fn other_languages_do_not_notice() {
        let without = shown(loom_core::Language::EnglishUs, false).0;
        for menus in loom_core::Language::ALL {
            let (shapes, set) = shown(menus, true);
            assert_eq!(shapes == without, !menus.rtl(), "{menus:?}");
            assert_eq!(set, if menus.rtl() { 3 } else { 0 }, "{menus:?}");
        }
    }
}
