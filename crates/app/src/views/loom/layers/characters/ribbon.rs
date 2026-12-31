//! Smooth lines whose width and colour change on the way, all in one mesh.

use eframe::egui::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub at: Pos2,
    pub width: f32,
    pub color: Color32,
    /// Keeps other threads a little away, so that one sees which lies on top.
    pub halo: Color32,
}

/// Room between a thread and one below it.
const HALO: f32 = 2.2;

/// Adds a line through the points. `soft` is the width of its smooth edge, one pixel.
pub fn ribbon(mesh: &mut Mesh, points: &[Point], soft: f32) {
    if points.len() < 2 {
        return;
    }
    let halo = points.iter().any(|p| p.halo != Color32::TRANSPARENT);
    let across = if halo { 6 } else { 4 };
    let first = mesh.vertices.len() as u32;
    mesh.reserve_vertices(points.len() * across as usize);
    mesh.reserve_triangles((points.len() - 1) * (across as usize - 1) * 2);
    for (i, p) in points.iter().enumerate() {
        let way = points[(i + 1).min(points.len() - 1)].at - points[i.saturating_sub(1)].at;
        let normal = way.normalized().rot90();
        let (half, outside) = (p.width / 2.0 - soft / 2.0, p.width / 2.0 + soft / 2.0);
        let mut add = |far: f32, color| {
            mesh.vertices.push(epaint::Vertex::untextured(p.at + normal * far, color));
        };
        if halo {
            add(-outside - HALO, Color32::TRANSPARENT);
        }
        add(-outside, p.halo);
        add(-half, p.color);
        add(half, p.color);
        add(outside, p.halo);
        if halo {
            add(outside + HALO, Color32::TRANSPARENT);
        }
    }
    for i in 0..points.len() as u32 - 1 {
        for j in 0..across - 1 {
            let a = first + i * across + j;
            let b = a + across;
            mesh.indices.extend([a, a + 1, b, a + 1, b + 1, b]);
        }
    }
}

/// From 0 to 1, slow at both ends.
pub fn ease(part: f32) -> f32 {
    part * part * (3.0 - 2.0 * part)
}
