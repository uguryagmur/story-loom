//! Where things are on the canvas: zoom, scrolling and the way from columns to the screen.

use eframe::egui::*;

const LEAST: f32 = 1.5;
const MOST: f32 = 340.0;
/// Room after the last scene, for the button that adds one.
const TAIL: f32 = 60.0;
/// Room above the first lane for the arches of its links, and below the last for the button
/// that adds a lane.
const TOP: f32 = 22.0;
pub const FOOT: f32 = 44.0;

/// From this column width on, cards show their title.
pub const TITLES: f32 = 84.0;
/// Below this width a cell is too small to be changed by a click.
pub const CELLS: f32 = 16.0;

/// Column width and scroll position, and where they glide to.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub scale: f32,
    pub offset: Vec2,
    pub(super) goal: Option<(f32, Vec2)>,
}
impl Default for Camera {
    fn default() -> Self {
        Self { scale: 140.0, offset: Vec2::ZERO, goal: None }
    }
}
impl Camera {
    pub fn glide_to(&mut self, scale: f32, offset: Vec2) {
        self.goal = Some((scale, offset));
    }
    pub fn stop(&mut self) {
        self.goal = None;
    }
    /// Moves towards the goal. Returns whether there is more to go.
    pub fn step(&mut self, dt: f32) -> bool {
        let Some((scale, offset)) = self.goal else { return false };
        let part = 1.0 - (-dt.min(0.05) * 16.0).exp();
        self.scale += (scale - self.scale) * part;
        self.offset += (offset - self.offset) * part;
        if (self.scale - scale).abs() < 0.05 && (self.offset - offset).length() < 0.5 {
            (self.scale, self.offset, self.goal) = (scale, offset, None);
        }
        self.goal.is_some()
    }
    /// Where the camera is, or will be once it has arrived.
    pub fn ahead(&self) -> Self {
        let (scale, offset) = self.goal.unwrap_or((self.scale, self.offset));
        Self { scale, offset, goal: None }
    }
}

/// The canvas in one frame.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    /// The part of the screen with the cells.
    pub area: Rect,
    pub scale: f32,
    pub offset: Vec2,
    pub row: f32,
    pub columns: usize,
    pub lanes: usize,
}

impl Grid {
    /// The offset is kept within the content.
    pub fn new(area: Rect, camera: Camera, columns: usize, lanes: usize) -> Self {
        let scale = camera.scale.clamp(LEAST, MOST);
        // A few lanes share the height; many keep a readable one and scroll.
        let share = (area.height() - TOP - FOOT) / lanes.max(1) as f32;
        let row = (26.0 + (scale - 10.0) * 0.52).clamp(26.0, 150.0).max(share.min(96.0));
        let mut grid = Self { area, scale, offset: Vec2::ZERO, row, columns, lanes };
        grid.offset = camera.offset.clamp(Vec2::ZERO, (grid.size() - area.size()).max(Vec2::ZERO));
        grid
    }
    pub fn size(&self) -> Vec2 {
        vec2(self.columns as f32 * self.scale + TAIL, self.lanes as f32 * self.row + TOP + FOOT)
    }

    /// The left edge of a column.
    pub fn x(&self, column: f32) -> f32 {
        self.area.left() - self.offset.x + column * self.scale
    }
    /// The top of a lane.
    pub fn y(&self, lane: f32) -> f32 {
        self.area.top() - self.offset.y + TOP + lane * self.row
    }
    pub fn card(&self, (column, lane): (f32, f32)) -> Rect {
        let gap = (self.scale * 0.13).clamp(0.4, 24.0);
        let height = (self.row * 0.76).min(28.0 + self.scale * 1.5);
        let at = pos2(self.x(column) + self.scale / 2.0, self.y(lane) + self.row / 2.0);
        Rect::from_center_size(at, vec2(self.scale - gap, height))
    }
    /// The top of everything, above the first lane.
    pub fn top(&self) -> f32 {
        self.y(0.0) - TOP
    }
    pub fn knot(&self, column: f32, lane: usize) -> Pos2 {
        pos2(self.x(column + 0.5), self.y(lane as f32 + 0.5))
    }
    pub fn knot_radius(&self) -> f32 {
        (self.scale * 0.075).clamp(1.2, 7.0)
    }
    pub fn lane_rect(&self, lane: usize) -> Rect {
        Rect::from_x_y_ranges(self.area.x_range(), self.y(lane as f32)..=self.y(lane as f32 + 1.0))
    }
    /// Columns on screen.
    pub fn shown(&self) -> std::ops::Range<usize> {
        let first = (self.offset.x / self.scale).floor().max(0.0) as usize;
        let last = ((self.offset.x + self.area.width()) / self.scale).ceil() as usize;
        first.min(self.columns)..last.min(self.columns)
    }
    /// The column under a point, with fractions. May be outside.
    pub fn column_at(&self, x: f32) -> f32 {
        (x - self.area.left() + self.offset.x) / self.scale
    }
    pub fn lane_at(&self, y: f32) -> Option<usize> {
        let lane = (y - self.y(0.0)) / self.row;
        (lane >= 0.0 && lane < self.lanes as f32).then_some(lane as usize)
    }

    /// The camera after zooming around a point that stays where it is.
    pub fn zoomed(&self, factor: f32, around: Pos2) -> (f32, Vec2) {
        let scale = (self.scale * factor).clamp(LEAST, MOST);
        let new = Self::new(self.area, Camera { scale, ..Camera::default() }, self.columns, self.lanes);
        let at = around - self.area.min;
        let x = (self.offset.x + at.x) * scale / self.scale - at.x;
        let y = (self.offset.y + at.y - TOP) * new.row / self.row + TOP - at.y;
        (scale, vec2(x, y).max(Vec2::ZERO))
    }
    /// The column width at which all scenes are on screen.
    pub fn fit(&self) -> f32 {
        ((self.area.width() - TAIL) / self.columns.max(1) as f32).clamp(LEAST, 260.0)
    }
    /// The offset that shows a card, moving as little as possible or, with `centre`, to the middle.
    pub fn reveal(&self, column: usize, lane: usize, centre: bool) -> Vec2 {
        let at = vec2(column as f32 * self.scale, lane as f32 * self.row + TOP);
        let (cell, view) = (vec2(self.scale, self.row), self.area.size());
        let margin = vec2((view.x - cell.x).clamp(0.0, 48.0) / 2.0, 8.0);
        let foot = vec2(0.0, FOOT);
        let mut to = self.offset.max(at + cell + margin + foot - view).min((at - margin).max(Vec2::ZERO));
        if centre {
            to.x = at.x + (cell.x - view.x) / 2.0;
        }
        to.clamp(Vec2::ZERO, (self.size() - view).max(Vec2::ZERO))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(scale: f32, columns: usize, lanes: usize) -> Grid {
        let area = Rect::from_min_size(pos2(200.0, 100.0), vec2(1000.0, 600.0));
        Grid::new(area, Camera { scale, ..Camera::default() }, columns, lanes)
    }

    #[test]
    fn everything_fits_on_the_screen() {
        for n in [1, 8, 100, 600] {
            let g = grid(140.0, n, 60);
            let g = grid(g.fit(), n, 60);
            assert!(g.size().x <= g.area.width() + 0.1, "{n} scenes");
            assert_eq!(g.shown(), 0..n);
        }
    }

    #[test]
    fn a_point_stays_in_place_while_zooming() {
        let g = grid(50.0, 600, 60);
        let p = pos2(700.0, 400.0);
        let (column, lane) = (g.column_at(p.x), g.lane_at(p.y));
        let (scale, offset) = g.zoomed(2.5, p);
        let g = Grid::new(g.area, Camera { scale, offset, goal: None }, 600, 60);
        assert!((g.column_at(p.x) - column).abs() < 0.01);
        assert_eq!(g.lane_at(p.y), lane);
    }

    #[test]
    fn revealing_moves_no_more_than_needed() {
        let g = grid(100.0, 600, 60);
        assert_eq!(g.reveal(2, 1, false), Vec2::ZERO);
        let to = g.reveal(300, 40, false);
        let g = Grid { offset: to, ..g };
        assert!(g.area.contains_rect(g.card((300.0, 40.0))));
        assert_eq!(g.reveal(300, 40, false), to);
        assert_eq!(g.reveal(599, 59, true), g.size() - g.area.size());
    }

    #[test]
    fn the_camera_arrives() {
        let mut c = Camera::default();
        c.glide_to(20.0, vec2(500.0, 30.0));
        let mut steps = 0;
        while c.step(1.0 / 60.0) {
            steps += 1;
        }
        assert!(steps < 60 && (c.scale, c.offset) == (20.0, vec2(500.0, 30.0)));
    }
}
