//! The shape of a link: up from its cause, across, and down to its effect.

use eframe::egui::*;

/// Where a wide arch has reached its height. In between it is flat like a bridge.
const SHOULDER: f32 = 300.0;

/// An arch on the screen. `to` can be left of `from`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arch {
    pub from: f32,
    pub to: f32,
    /// Where it stands.
    pub base: f32,
    pub height: f32,
}

impl Arch {
    /// `height` is what it has once there is room; a narrow arch stays low.
    pub fn new(from: f32, to: f32, base: f32, height: f32) -> Self {
        Self { from, to, base, height: height.min(9.0 + (to - from).abs() * 0.9) }
    }
    pub fn across(&self) -> Rangef {
        Rangef::new(self.from.min(self.to), self.from.max(self.to))
    }
    fn shoulder(&self) -> f32 {
        (self.across().span() / 2.0).min(SHOULDER)
    }

    /// The part inside `view` from left to right, and how much of the line lies before it.
    pub fn points(&self, view: Rangef) -> (Vec<Pos2>, f32) {
        let (across, shoulder) = (self.across(), self.shoulder());
        let flat = Rangef::new(across.min + shoulder, across.max - shoulder);
        let steps = ((shoulder + self.height).sqrt() * 0.9).clamp(5.0, 26.0) as usize;
        let turn = |i: usize| {
            let (up, along) = (i as f32 / steps as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
            (shoulder * (1.0 - along), self.height * up)
        };
        let mut out = Vec::with_capacity(2 * steps + 2);
        let mut before = 0.0;
        if flat.min > view.min {
            out.extend((0..=steps).map(turn).map(|(x, y)| pos2(across.min + x, self.base - y)));
        } else {
            let start = view.min.min(flat.max);
            before = start - across.min;
            out.push(pos2(start, self.base - self.height));
        }
        if flat.max < view.max {
            // Without a flat part both shoulders meet in one point.
            let first = usize::from(flat.span() < 0.5);
            let down = (0..=steps - first).rev().map(turn);
            out.extend(down.map(|(x, y)| pos2(across.max - x, self.base - y)));
        } else {
            out.push(pos2(view.max.max(flat.min), self.base - self.height));
        }
        (out, before)
    }

    /// The middle of its upper part inside `view`, and how much room there is for words.
    pub fn top(&self, view: Rangef) -> (Pos2, f32) {
        let part = self.across().shrink(self.shoulder() * 0.35);
        let seen = Rangef::new(part.min.max(view.min), part.max.min(view.max));
        let x = seen.center();
        (pos2(x, self.base - self.height_at(x)), seen.span())
    }
    pub fn height_at(&self, x: f32) -> f32 {
        let (across, shoulder) = (self.across(), self.shoulder());
        let inside = ((x - across.min).min(across.max - x) / shoulder.max(0.01)).clamp(0.0, 1.0);
        self.height * (1.0 - (1.0 - inside).powi(2)).sqrt()
    }

    /// Whether a point is close enough for a closer look.
    pub fn is_near(&self, at: Pos2, reach: f32) -> bool {
        self.across().expand(reach).contains(at.x) && at.y >= self.base - self.height - reach
    }
    pub fn distance(&self, at: Pos2, view: Rangef) -> f32 {
        let to_line = |(a, b): (Pos2, Pos2)| {
            let way = b - a;
            let part = ((at - a).dot(way) / way.length_sq().max(0.001)).clamp(0.0, 1.0);
            (a + way * part).distance(at)
        };
        let (points, _) = self.points(view);
        points.windows(2).map(|w| to_line((w[0], w[1]))).fold(f32::INFINITY, f32::min)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: Rangef = Rangef { min: 100.0, max: 1100.0 };

    #[test]
    fn an_arch_stands_on_both_scenes() {
        for (from, to) in [(200.0, 400.0), (400.0, 200.0), (150.0, 1050.0)] {
            let a = Arch::new(from, to, 90.0, 60.0);
            let (points, before) = a.points(VIEW);
            let (first, last) = (points[0], points[points.len() - 1]);
            assert!(first.distance(pos2(a.across().min, 90.0)) < 0.01, "{first:?}");
            assert!(last.distance(pos2(a.across().max, 90.0)) < 0.01, "{last:?}");
            assert!(points.is_sorted_by_key(|p| p.x) && before == 0.0);
            let high = points.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
            assert!((high - 30.0).abs() < 0.5, "{high}");
        }
    }

    #[test]
    fn only_the_visible_part_of_a_wide_arch_is_drawn() {
        let a = Arch::new(-5e5, 6e5, 90.0, 60.0);
        assert_eq!(a.points(VIEW).0, [pos2(100.0, 30.0), pos2(1100.0, 30.0)]);
        assert_eq!(a.top(VIEW), (pos2(600.0, 30.0), 1000.0));
        assert_eq!(a.distance(pos2(500.0, 34.0), VIEW), 4.0);
        assert!(a.is_near(pos2(500.0, 25.0), 6.0) && !a.is_near(pos2(500.0, 20.0), 6.0));
        let a = Arch::new(-5e5, 300.0, 90.0, 60.0);
        let (points, _) = a.points(VIEW);
        assert!(points.is_sorted_by_key(|p| p.x), "{points:?}");
        assert!(points.len() < 30 && points[points.len() - 1].x == 300.0);
    }

    #[test]
    fn narrow_arches_stay_low() {
        assert!(Arch::new(10.0, 12.0, 90.0, 60.0).height < 12.0);
        assert_eq!(Arch::new(10.0, 200.0, 90.0, 60.0).height, 60.0);
    }
}
