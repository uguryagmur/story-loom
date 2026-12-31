//! Soft-edged lines whose width and colour change along the way, all in one mesh.

use eframe::egui::*;

/// A point of a line. Yarn has two colours that take turns on its upper and lower side.
#[derive(Clone, Copy, Debug)]
pub struct Bead {
    pub at: Pos2,
    pub width: f32,
    pub colors: [Color32; 2],
}

pub struct Ribbon {
    mesh: Mesh,
    /// Width of the soft edge: one pixel.
    soft: f32,
}

impl Ribbon {
    pub fn new(p: &Painter) -> Self {
        Self { mesh: Mesh::default(), soft: 1.0 / p.pixels_per_point() }
    }
    pub fn paint(self, p: &Painter) {
        if !self.mesh.is_empty() {
            p.add(Shape::mesh(self.mesh));
        }
    }

    pub fn add(&mut self, beads: &[Bead]) {
        if beads.len() < 2 {
            return;
        }
        let first = self.mesh.vertices.len() as u32;
        self.mesh.reserve_vertices(beads.len() * 4);
        self.mesh.reserve_triangles(beads.len() * 6);
        for (i, b) in beads.iter().enumerate() {
            let along = beads[(i + 1).min(beads.len() - 1)].at - beads[i.saturating_sub(1)].at;
            let side = along.normalized().rot90();
            // Thinner than a pixel: as wide as one, but weaker.
            let weak = (b.width / self.soft).min(1.0);
            let inner = side * ((b.width - self.soft) / 2.0).max(0.0);
            let outer = inner + side * self.soft;
            let [up, down] = if weak < 1.0 { b.colors.map(|c| c.gamma_multiply(weak)) } else { b.colors };
            self.mesh.vertices.extend(
                [
                    (b.at + outer, Color32::TRANSPARENT),
                    (b.at + inner, up),
                    (b.at - inner, down),
                    (b.at - outer, Color32::TRANSPARENT),
                ]
                .map(|(pos, color)| epaint::Vertex { pos, uv: epaint::WHITE_UV, color }),
            );
        }
        // Three strips between two points: soft edge, line, soft edge.
        for i in 0..beads.len() as u32 - 1 {
            let a = first + i * 4;
            let strips = [0, 1, 4, 1, 4, 5, 1, 2, 5, 2, 5, 6, 2, 3, 6, 3, 6, 7];
            self.mesh.indices.extend(strips.map(|corner| a + corner));
        }
    }

    /// The line in dashes. `done` is how far along the pattern it starts.
    pub fn dashed(&mut self, beads: &[Bead], [dash, gap]: [f32; 2], done: f32) {
        let mut at = done.rem_euclid(dash + gap);
        let mut piece = vec![];
        for pair in beads.windows(2) {
            let (long, mut walked) = (pair[0].at.distance(pair[1].at), 0.0);
            let between = |walked: f32| {
                let part = walked / long;
                Bead { at: pair[0].at.lerp(pair[1].at, part), ..pair[0] }
            };
            while walked < long {
                let drawn = at < dash;
                if drawn && piece.is_empty() {
                    piece.push(between(walked));
                }
                let next = (if drawn { dash - at } else { dash + gap - at }).max(0.01);
                let step = next.min(long - walked);
                (walked, at) = (walked + step, at + step);
                if drawn {
                    piece.push(between(walked));
                    if step == next {
                        self.add(&piece);
                        piece.clear();
                    }
                }
                if at >= dash + gap - 0.005 {
                    at = 0.0;
                }
            }
        }
        self.add(&piece);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(points: &[(f32, f32)]) -> Vec<Bead> {
        let bead = |(x, y): &(f32, f32)| Bead { at: pos2(*x, *y), width: 3.0, colors: [Color32::WHITE; 2] };
        points.iter().map(bead).collect()
    }
    fn ribbon() -> Ribbon {
        Ribbon { mesh: Mesh::default(), soft: 0.5 }
    }

    #[test]
    fn a_line_has_its_width_and_a_soft_edge() {
        let mut r = ribbon();
        r.add(&line(&[(0.0, 10.0), (20.0, 10.0), (40.0, 10.0)]));
        assert!(r.mesh.is_valid());
        let bounds = r.mesh.calc_bounds();
        assert_eq!((bounds.width(), bounds.height()), (40.0, 3.5));
        r.add(&line(&[(0.0, 0.0)]));
        assert_eq!(r.mesh.vertices.len(), 12, "a single point is no line");
    }

    #[test]
    fn dashes_go_around_corners_and_stay_in_step() {
        let mut r = ribbon();
        r.dashed(&line(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)]), [6.0, 4.0], 0.0);
        let once = r.mesh.vertices.len();
        assert_eq!(once, 16, "two dashes with two ends");
        r.dashed(&line(&[(0.0, 0.0), (4.0, 0.0)]), [6.0, 4.0], 16.0);
        assert_eq!(r.mesh.vertices.len(), once, "starts in a gap");
    }
}
