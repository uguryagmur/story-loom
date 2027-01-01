//! Turns a drawing into triangles for one size on the screen. That is done once for each size, and
//! then the triangles only move: a map may have hundreds of drawings with thousands of lines.

use super::{edge, pen::Mark};
use crate::theme::Tone;
use eframe::egui::{Color32, Mesh, Pos2, Vec2, pos2};

/// How far a line may be from where it belongs, in points on the screen.
const NEAR: f32 = 0.22;
/// Lines finer than this are left out, but never the outline of something.
const FINEST: f32 = 0.14;

pub struct Ink<'a> {
    /// How wide the drawing is on the screen.
    width: f32,
    /// How wide the soft edge is: one pixel.
    soft: f32,
    color: &'a dyn Fn(Tone) -> Color32,
    mesh: Mesh,
}

/// The triangles of a drawing around the origin.
pub fn mesh(marks: &[Mark], width: f32, soft: f32, color: &dyn Fn(Tone) -> Color32) -> Mesh {
    let mut ink = Ink { width, soft, color, mesh: Mesh::default() };
    for mark in marks {
        match mark {
            Mark::Area { edge, color, covered } => ink.area(edge, *color, *covered),
            Mark::Line { way, width, color, closed } => ink.line(way, *width, *color, *closed),
        }
    }
    ink.mesh
}

impl Ink<'_> {
    fn scaled(&self, way: &[Pos2], closed: bool) -> Vec<Pos2> {
        let mut way: Vec<Pos2> = way.iter().map(|p| pos2(p.x * self.width, p.y * self.width)).collect();
        if closed && way.len() > 3 {
            // Two halves, so that both ends of each stay.
            way.push(way[0]);
            let middle = way.len() / 2;
            let mut out = thinned(&way[..=middle]);
            out.pop();
            out.extend(thinned(&way[middle..]));
            out.pop();
            return out;
        }
        thinned(&way)
    }

    fn area(&mut self, way: &[Pos2], color: Tone, covered: bool) {
        let (way, color) = (self.scaled(way, true), (self.color)(color));
        let first = self.mesh.vertices.len() as u32;
        way.iter().for_each(|p| self.mesh.colored_vertex(*p, color));
        for [a, b, c] in edge::fill(&way) {
            self.mesh.add_triangle(first + a, first + b, first + c);
        }
        if !covered {
            self.stroke(&way, 0.0, color, true);
        }
    }

    fn line(&mut self, way: &[Pos2], width: f32, color: Tone, closed: bool) {
        let width = width * self.width;
        if width >= FINEST || closed {
            let way = self.scaled(way, closed);
            self.stroke(&way, width, (self.color)(color), closed);
        }
    }

    /// A line with soft sides. Width 0 is only the soft sides.
    fn stroke(&mut self, way: &[Pos2], width: f32, color: Color32, closed: bool) {
        let n = way.len();
        if n < 2 {
            return;
        }
        // What is finer than a pixel gets paler instead.
        let thin = width > 0.0 && width < self.soft;
        let color = if thin { color.gamma_multiply((width / self.soft).max(0.5)) } else { color };
        // Nobody sees the corners of a fine line.
        let fine = width < self.soft * 1.6;
        let half = if fine { 0.0 } else { (width - self.soft) / 2.0 };
        let far = if fine { self.soft.max(width / 2.0 + self.soft * 0.5) } else { half + self.soft };
        let side = |a: Pos2, b: Pos2| (b - a).normalized().rot90();
        let first = self.mesh.vertices.len() as u32;
        let each = if half > 0.0 { 4 } else { 3 };
        let mut rows = 0;
        for i in 0..n {
            let p = way[i];
            let into = (closed || i > 0).then(|| side(way[(i + n - 1) % n], p));
            let out = (closed || i + 1 < n).then(|| side(p, way[(i + 1) % n]));
            let (a, b) = (into.or(out).unwrap_or(Vec2::UP), out.or(into).unwrap_or(Vec2::UP));
            let middle = (a + b).normalized();
            let cos = middle.dot(a);
            // Around sharp corners in steps, never as a needle.
            let fan = if cos > if fine { 0.6 } else { 0.88 } {
                [Some(middle / cos), None, None]
            } else {
                [Some(a), (!fine).then_some(middle), Some(b)]
            };
            for d in fan.into_iter().flatten() {
                self.mesh.colored_vertex(p + d * far, Color32::TRANSPARENT);
                self.mesh.colored_vertex(p + d * half, color);
                if each == 4 {
                    self.mesh.colored_vertex(p - d * half, color);
                }
                self.mesh.colored_vertex(p - d * far, Color32::TRANSPARENT);
                rows += 1;
            }
        }
        for row in 0..if closed { rows } else { rows - 1 } {
            let (a, b) = (first + row * each, first + (row + 1) % rows * each);
            for k in 0..each - 1 {
                self.mesh.add_triangle(a + k, a + k + 1, b + k);
                self.mesh.add_triangle(b + k, a + k + 1, b + k + 1);
            }
        }
    }
}

/// The same line without the points one would not miss.
pub(super) fn thinned(way: &[Pos2]) -> Vec<Pos2> {
    let Some((first, last)) = way.first().zip(way.last()) else { return vec![] };
    let mut out = vec![*first];
    keep(way, &mut out);
    if way.len() > 1 {
        out.push(*last);
    }
    out
}
fn keep(way: &[Pos2], out: &mut Vec<Pos2>) {
    let (Some(a), Some(b)) = (way.first(), way.last()) else { return };
    let inner = way.iter().enumerate().take(way.len() - 1).skip(1);
    let far = inner.map(|(i, p)| (i, edge::distance(*p, *a, *b))).max_by(|x, y| x.1.total_cmp(&y.1));
    if let Some((i, _)) = far.filter(|f| f.1 > NEAR) {
        keep(&way[..=i], out);
        out.push(way[i]);
        keep(&way[i..], out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Rect, vec2};
    use std::f32::consts::PI;

    fn bounds(mesh: &Mesh) -> Rect {
        mesh.vertices.iter().fold(Rect::NOTHING, |r, v| r | Rect::from_pos(v.pos))
    }

    #[test]
    fn a_needle_gets_no_longer_by_its_line() {
        let edge = vec![pos2(-0.5, 0.0), pos2(0.5, 0.001), pos2(-0.5, 0.002)];
        let line = Mark::Line { way: edge, width: 0.02, color: Tone::Ink, closed: true };
        let all = bounds(&mesh(&[line], 400.0, 1.0, &|_| Color32::BLACK));
        assert!(all.right() < 206.0 && all.left() > -206.0, "{all:?}");
    }

    #[test]
    fn what_is_small_needs_few_triangles() {
        let circle = |i: usize| pos2((i as f32 / 50.0 * PI).cos(), (i as f32 / 50.0 * PI).sin()) * 0.5;
        let edge: Vec<_> = (0..100).map(circle).collect();
        let area = [Mark::Area { edge, color: Tone::Ink, covered: false }];
        let [small, large] = [8.0, 800.0].map(|w| mesh(&area, w, 1.0, &|_| Color32::BLACK));
        assert!(small.vertices.len() * 2 < large.vertices.len());
        let size = bounds(&small).size();
        assert!((size - vec2(10.0, 10.0)).length() < 0.6, "{size:?}");
    }
}
