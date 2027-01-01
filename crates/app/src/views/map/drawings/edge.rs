//! Outlines of any shape: soft ones through a few points, coasts with capes and bays, and how to
//! fill them.

use super::pen::Pen;
use eframe::egui::{Pos2, pos2};

/// A soft closed line through these points.
pub fn closed(points: &[(f32, f32)]) -> Vec<Pos2> {
    const STEPS: usize = 6;
    let n = points.len();
    let get = |i: usize| pos2(points[i % n].0, points[i % n].1).to_vec2();
    let mut out = vec![];
    for i in 0..n {
        let [a, b, c, d] = [get(i + n - 1), get(i), get(i + 1), get(i + 2)];
        for s in 0..STEPS {
            let t = s as f32 / STEPS as f32;
            let v = b * 2.0
                + (c - a) * t
                + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t
                + (b * 3.0 - a - c * 3.0 + d) * t * t * t;
            out.push((v * 0.5).to_pos2());
        }
    }
    out
}

/// The same line, gnawed by the sea: large and small bays, here more and there less.
pub fn rugged(p: &mut Pen, edge: &[Pos2], rough: f32) -> Vec<Pos2> {
    // How many bays there are around the land, and how deep they go.
    let bays = [(14, 1.0), (29, 0.55), (61, 0.3), (110, 0.13)];
    let bays = bays.map(|(n, deep)| ((0..n).map(|_| p.between(-deep, deep)).collect::<Vec<_>>(), n));
    const POINTS: usize = 300;
    let n = edge.len();
    let at = |t: f32| {
        let t = t.rem_euclid(1.0) * n as f32;
        let (a, b) = (edge[t as usize % n], edge[(t as usize + 1) % n]);
        a + (b - a) * t.fract()
    };
    (0..POINTS)
        .map(|i| {
            let t = i as f32 / POINTS as f32;
            let out: f32 = bays
                .iter()
                .map(|(deep, n)| {
                    let (k, part) = ((t * *n as f32) as usize, (t * *n as f32).fract());
                    let soft = part * part * (3.0 - 2.0 * part);
                    deep[k % n] + (deep[(k + 1) % n] - deep[k % n]) * soft
                })
                .sum();
            at(t) + (at(t + 0.015) - at(t - 0.015)).normalized().rot90() * out * rough
        })
        .collect()
}

/// The same line farther in, for shades along the edge. Negative goes outwards.
pub fn within(edge: &[Pos2], by: f32) -> Vec<Pos2> {
    let n = edge.len();
    let by = if area(edge) > 0.0 { by } else { -by };
    (0..n).map(|i| edge[i] + (edge[(i + 2) % n] - edge[(i + n - 2) % n]).normalized().rot90() * -by).collect()
}

/// From a point to a line between two others.
pub fn distance(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let way = b - a;
    let t = ((p - a).dot(way) / way.length_sq().max(1e-9)).clamp(0.0, 1.0);
    (p - (a + way * t)).length()
}

fn cross(a: Pos2, b: Pos2, c: Pos2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}
fn area(edge: &[Pos2]) -> f32 {
    (1..edge.len().saturating_sub(1)).map(|i| cross(edge[0], edge[i], edge[i + 1])).sum()
}

/// Triangles that fill a shape with any bays, as numbers of its points. They are cut off one after
/// the other where a corner has no other point inside.
pub fn fill(edge: &[Pos2]) -> Vec<[u32; 3]> {
    let turn = area(edge).signum();
    let mut left: Vec<usize> = (0..edge.len()).collect();
    let mut out = vec![];
    let (mut i, mut tried) = (0, 0);
    while left.len() > 2 {
        let n = left.len();
        let at = [left[(i + n - 1) % n], left[i % n], left[(i + 1) % n]];
        let [a, b, c] = at.map(|k| edge[k]);
        let size = cross(a, b, c) * turn;
        let blocked = || {
            left.iter().any(|k| {
                let p = edge[*k];
                !at.contains(k)
                    && cross(a, b, p) * turn > 0.0
                    && cross(b, c, p) * turn > 0.0
                    && cross(c, a, p) * turn > 0.0
            })
        };
        // A line that crosses itself has no such corner at some point: then any will do.
        if tried > n || (size >= 0.0 && !blocked()) {
            if size > 0.0 {
                out.push(at.map(|k| k as u32));
            }
            left.remove(i % n);
            tried = 0;
        } else {
            tried += 1;
        }
        // Going on, not staying, makes fewer long thin triangles.
        i = (i + 1) % left.len().max(1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shape_with_a_bay_is_filled_exactly() {
        let bay = [(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (3.0, 3.0), (2.0, 1.0), (1.0, 3.0), (0.0, 3.0)];
        let mut edge = bay.map(|(x, y)| pos2(x, y)).to_vec();
        for _ in 0..2 {
            let size: f32 = fill(&edge).iter().map(|t| cross_of(&edge, t).abs()).sum();
            assert!((size - area(&edge).abs()).abs() < 1e-3);
            edge.reverse();
        }
    }
    fn cross_of(edge: &[Pos2], t: &[u32; 3]) -> f32 {
        let [a, b, c] = t.map(|k| edge[k as usize]);
        cross(a, b, c)
    }

    #[test]
    fn strange_shapes_end_too() {
        let eight = [(0.0, 0.0), (2.0, 2.0), (2.0, 0.0), (0.0, 2.0)].map(|(x, y)| pos2(x, y));
        assert!(!fill(&eight).is_empty());
        assert!(fill(&[Pos2::ZERO; 5]).is_empty());
        assert!(fill(&[]).is_empty());
    }
}
