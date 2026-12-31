//! Which part of the picture is on screen.

use crate::mirror;
use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};

/// Free space around the whole picture.
const MARGIN: f32 = 22.0;
const LEAST: f32 = 0.6;
const MOST: f32 = 14.0;

/// A spot on the picture, 0..1 from left to right and top to bottom.
pub type Share = [f32; 2];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// The spot in the middle of the screen.
    pub center: Share,
    /// 1 shows the whole picture.
    pub zoom: f32,
}
impl Default for Camera {
    fn default() -> Self {
        Self { center: [0.5; 2], zoom: 1.0 }
    }
}

impl Camera {
    /// Where the whole picture of size `image` lies when `view` is what one sees.
    pub fn picture(&self, view: Rect, image: Vec2) -> Rect {
        let room = (view.size() - Vec2::splat(MARGIN * 2.0)).max(Vec2::splat(40.0));
        let size = image * (room.x / image.x).min(room.y / image.y) * self.zoom;
        let [x, y] = facing(self.center);
        Rect::from_min_size(view.center() - vec2(x * size.x, y * size.y), size)
    }
    pub fn pan(&mut self, view: Rect, image: Vec2, by: Vec2) {
        let size = self.picture(view, image).size();
        let [x, y] = facing(self.center);
        self.center = facing([x - by.x / size.x, y - by.y / size.y]);
        self.settle(view, image);
    }
    /// Zooms so that the spot below `at` stays there.
    pub fn zoom(&mut self, view: Rect, image: Vec2, factor: f32, at: Pos2) {
        let [x, y] = facing(spread(self.picture(view, image), at));
        self.zoom = (self.zoom * factor).clamp(LEAST, MOST);
        let size = self.picture(view, image).size();
        let off = at - view.center();
        self.center = facing([x - off.x / size.x, y - off.y / size.y]);
        self.settle(view, image);
    }
    /// Keeps the picture from getting lost outside the window.
    pub fn settle(&mut self, view: Rect, image: Vec2) {
        let size = self.picture(view, image).size();
        for (c, (size, view)) in self.center.iter_mut().zip([(size.x, view.width()), (size.y, view.height())])
        {
            let slack = ((size - view).max(0.0) / 2.0 + view * 0.3) / size;
            *c = c.clamp(0.5 - slack, 0.5 + slack);
        }
    }
    /// One step of a soft move to `goal`; `None` once it is there.
    pub fn toward(&self, goal: &Camera, seconds: f32) -> Option<Camera> {
        let part = 1.0 - (-seconds * 16.0).exp();
        let mix = |a: f32, b: f32| a + (b - a) * part;
        let far = (goal.center[0] - self.center[0]).abs().max((goal.center[1] - self.center[1]).abs());
        let zoom = (goal.zoom / self.zoom).ln();
        (far * self.zoom > 5e-4 || zoom.abs() > 1e-3).then(|| Camera {
            center: [mix(self.center[0], goal.center[0]), mix(self.center[1], goal.center[1])],
            zoom: self.zoom * (zoom * part).exp(),
        })
    }
}

fn spread(picture: Rect, at: Pos2) -> Share {
    let p = (at - picture.min) / picture.size();
    facing([p.x, p.y])
}
/// A map is not turned round in a mirrored window: its left side is the right one for the screen.
fn facing([x, y]: Share) -> Share {
    if mirror::on() { [1.0 - x, y] } else { [x, y] }
}
/// The spot of the picture below a point on screen; points beside it count as its edge.
pub fn share(picture: Rect, at: Pos2) -> Share {
    spread(picture, at).map(|v| v.clamp(0.0, 1.0))
}
pub fn on_screen(picture: Rect, spot: Share) -> Pos2 {
    let [x, y] = facing(spot);
    pos2(picture.left() + x * picture.width(), picture.top() + y * picture.height())
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: Rect = Rect { min: pos2(100.0, 50.0), max: pos2(900.0, 650.0) };
    const IMAGE: Vec2 = vec2(2000.0, 1000.0);

    #[test]
    fn it_starts_with_the_whole_picture() {
        let all = Camera::default().picture(VIEW, IMAGE);
        assert!(VIEW.contains_rect(all) && (all.center() - VIEW.center()).length() < 0.01);
        assert!((all.aspect_ratio() - 2.0).abs() < 0.01);
    }

    #[test]
    fn zooming_keeps_the_spot_below_the_mouse() {
        let mut c = Camera::default();
        let mouse = pos2(420.0, 300.0);
        let before = share(c.picture(VIEW, IMAGE), mouse);
        for factor in [1.5, 2.0, 0.7] {
            c.zoom(VIEW, IMAGE, factor, mouse);
            assert!((on_screen(c.picture(VIEW, IMAGE), before) - mouse).length() < 0.1);
        }
        c.zoom(VIEW, IMAGE, 1e9, mouse);
        assert_eq!(c.zoom, MOST);
    }

    #[test]
    fn the_picture_never_gets_lost() {
        for zoom in [0.1, 1.0, 5.0] {
            let mut c = Camera::default();
            c.zoom(VIEW, IMAGE, zoom, VIEW.center());
            for by in [vec2(1e6, -1e6), vec2(-1e6, 1e6)] {
                c.pan(VIEW, IMAGE, by);
                let seen = c.picture(VIEW, IMAGE).intersect(VIEW);
                assert!(seen.width() > 100.0 && seen.height() > 100.0, "{zoom}: {seen:?}");
            }
        }
    }

    #[test]
    fn soft_moves_arrive() {
        let goal = Camera { center: [0.9, 0.1], zoom: 4.0 };
        let mut c = Camera::default();
        let steps = (0..200).take_while(|_| c.toward(&goal, 1.0 / 60.0).map(|n| c = n).is_some()).count();
        assert!((8..45).contains(&steps), "{steps}");
    }
}
