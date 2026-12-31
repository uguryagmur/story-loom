//! Draws the canvas. Nothing in here changes anything.

use super::{
    grid::{CELLS, Grid, TITLES},
    links::Way,
    plan::{Key, Plan, scene_name},
};
use crate::{
    theme::{Theme, mix},
    widgets,
};
use eframe::egui::{text::TextWrapping, *};
use loom_core::{Book, LinkId, Rgb, SheetId};
use std::sync::Arc;

/// Everything that is on the canvas in one frame.
pub struct Picture<'a> {
    pub t: Theme,
    pub book: &'a Book,
    pub plan: &'a Plan,
    pub grid: Grid,
    /// Column and lane of every card; between two cells while cards glide.
    pub spots: &'a [(f32, f32)],
    /// Scenes that are dimmed.
    pub dim: &'a [bool],
    pub selected: Option<usize>,
    pub now: Option<usize>,
    /// Where the light of the moment is, on its way from the scene before.
    pub light: f32,
    pub follow: Option<SheetId>,
    /// The card that is being dragged and drawn elsewhere.
    pub lifted: Option<usize>,
    pub hovered: Option<usize>,
    pub hovered_link: Option<LinkId>,
}

/// Text in at most `rows` lines, cut off with "…".
pub fn lines(ui: &Ui, text: RichText, width: f32, rows: usize) -> Arc<Galley> {
    let job = WidgetText::from(text).into_layout_job(ui.style(), FontSelection::Default, Align::Min);
    let mut job = Arc::unwrap_or_clone(job);
    job.wrap = TextWrapping { max_width: width.max(1.0), max_rows: rows, ..Default::default() };
    ui.fonts_mut(|f| f.layout_job(job))
}

/// A round mark with the first letter of a name.
pub fn initial(painter: &Painter, t: &Theme, at: Pos2, radius: f32, name: &str, color: Rgb) {
    painter.circle_filled(at, radius, t.tint(color));
    if radius >= 6.5
        && let Some(c) = name.trim().chars().next()
    {
        painter.text(at, Align2::CENTER_CENTER, c, FontId::proportional(radius * 1.25), t.raised);
    }
}

fn faded(c: Color32, t: &Theme, part: f32) -> Color32 {
    mix(t.bg, c, part)
}

impl Picture<'_> {
    fn dimmed(&self, column: usize) -> bool {
        self.dim.get(column).copied().unwrap_or(false)
    }
    fn lane_color(&self, lane: usize) -> Rgb {
        self.plan.lanes.get(lane).map(|l| l.color).unwrap_or_default()
    }
    pub fn card_rect(&self, column: usize) -> Rect {
        self.grid.card(self.spots.get(column).copied().unwrap_or_default())
    }

    pub fn paint(&self, ui: &Ui) {
        let painter = ui.painter_at(self.grid.area);
        self.ground(&painter);
        self.weft(&painter);
        self.warp(&painter);
        self.journey(&painter);
        self.links(&painter);
        for i in self.grid.shown().filter(|i| self.lifted != Some(*i)) {
            self.card(ui, &painter, i, self.card_rect(i), self.dimmed(i));
        }
        self.reasons(ui, &painter);
    }

    /// Lanes, chapters and beats behind everything.
    fn ground(&self, painter: &Painter) {
        let (t, g) = (&self.t, &self.grid);
        let lanes = (0..self.plan.lanes.len()).filter(|l| g.lane_rect(*l).intersects(g.area));
        let last = g.x(g.columns as f32).min(g.area.right());
        for l in lanes {
            let rect = g.lane_rect(l);
            let tint = mix(t.bg, t.wash(self.lane_color(l)), if t.dark() { 0.34 } else { 0.42 });
            painter.rect_filled(rect.shrink2(vec2(0.0, 1.0)), 0.0, tint);
        }
        let chapter = Stroke::new(1.0, mix(t.bg, t.line, 0.8));
        for band in &self.plan.chapters {
            for x in [g.x(band.columns.start as f32), g.x(band.columns.end as f32)] {
                if g.area.x_range().contains(x) && x > g.area.left() + 1.0 {
                    painter.vline(x, g.area.y_range(), chapter);
                }
            }
        }
        for stretch in self.plan.line.books.iter().skip(1) {
            let x = g.x(stretch.steps.start as f32);
            if g.area.x_range().contains(x) {
                painter.vline(x, g.area.y_range(), Stroke::new(2.0, t.tint(stretch.book.color)));
            }
        }
        if self.now.is_some_and(|n| n < g.columns) {
            let x = g.x(self.light);
            let band = Rect::from_x_y_ranges(x..=x + g.scale, g.area.y_range());
            painter.rect_filled(band, 0.0, t.selection.gamma_multiply(0.75));
            let later = g.area.with_min_x((x + g.scale).max(g.area.left())).with_max_x(last);
            if later.is_positive() {
                painter.rect_filled(later, 0.0, t.bg.gamma_multiply(0.45));
            }
        }
        for beat in self.book.structure.iter().flat_map(|s| &s.beats) {
            let x = g.x(beat.at * g.columns as f32);
            if g.area.x_range().contains(x) {
                let line = [pos2(x, g.area.top()), pos2(x, g.area.bottom())];
                let stroke = Stroke::new(1.0, faded(t.accent, t, 0.45));
                painter.extend(Shape::dashed_line(&line, stroke, 3.0, 5.0));
            }
        }
    }

    /// The threads of the scenes, from the card down to its last knot.
    fn weft(&self, painter: &Painter) {
        let (t, g) = (&self.t, &self.grid);
        let width = (g.scale * 0.018).clamp(0.6, 2.2);
        for i in g.shown() {
            let lanes = &self.plan.columns[i].lanes;
            let (Some(first), Some(last)) = (lanes.first(), lanes.last()) else { continue };
            if first == last {
                continue;
            }
            let (column, top) = self.spots[i];
            let x = g.x(column + 0.5);
            let strength = if self.dimmed(i) {
                0.22
            } else if self.selected == Some(i) {
                1.0
            } else {
                0.62
            };
            let stroke = Stroke::new(width, faded(t.tint(self.lane_color(*first)), t, strength));
            let mut from = g.y(top) + g.row / 2.0;
            // Passes under the threads of lanes it does not belong to.
            for (l, lane) in self.plan.lanes.iter().enumerate().take(*last).skip(first + 1) {
                let crosses = lane.columns.first() < Some(&i) && lane.columns.last() > Some(&i);
                if crosses && !lanes.contains(&l) && g.row > 20.0 {
                    let y = g.y(l as f32 + 0.5);
                    if y - 4.0 > from {
                        painter.vline(x, from..=y - 4.0, stroke);
                    }
                    from = y + 4.0;
                }
            }
            painter.vline(x, from..=g.y(*last as f32 + 0.5), stroke);
        }
    }

    /// The threads of the lanes, from their first scene to their last, and the knots.
    fn warp(&self, painter: &Painter) {
        let (t, g) = (&self.t, &self.grid);
        let shown = g.shown();
        for (l, lane) in self.plan.lanes.iter().enumerate() {
            let y = g.y(l as f32 + 0.5);
            let (Some(first), Some(last)) = (lane.columns.first(), lane.columns.last()) else { continue };
            if lane.key == Key::Without || !g.lane_rect(l).intersects(g.area) {
                continue;
            }
            let (from, to) = (g.x(*first as f32 + 0.5), g.x(*last as f32 + 0.5));
            let color = t.tint(lane.color);
            let width = (g.row * 0.024).clamp(1.0, 2.4);
            let now = self.now.map_or(to, |_| g.x(self.light + 0.5).clamp(from, to));
            let area = g.area.x_range();
            let stretch = |from: f32, to: f32, strength: f32| {
                let (from, to) = (from.max(area.min), to.min(area.max));
                if to > from {
                    painter.hline(from..=to, y, Stroke::new(width, faded(color, t, strength)));
                }
            };
            let followed = self.follow.is_none_or(|f| lane.key == Key::Sheet(f));
            stretch(from, now, if followed { 0.55 } else { 0.2 });
            stretch(now, to, 0.2);
            let at = lane.columns.partition_point(|c| *c < shown.start);
            for c in lane.columns[at..].iter().take_while(|c| **c < shown.end) {
                if self.plan.columns[*c].lanes.first() != Some(&l) {
                    self.knot(painter, *c, l, color);
                }
            }
        }
    }

    fn knot(&self, painter: &Painter, column: usize, lane: usize, color: Color32) {
        let (t, g) = (&self.t, &self.grid);
        let at = g.knot(self.spots[column].0, lane);
        let r = g.knot_radius();
        let color = if self.dimmed(column) { faded(color, t, 0.3) } else { color };
        painter.circle(at, r, color, Stroke::new((r * 0.35).min(2.0), t.bg));
        // Whoever tells the scene has a ring for a knot.
        let teller = self.book.get(self.plan.columns[column].id).and_then(|n| n.pov).map(Key::Sheet);
        if r > 3.0 && teller == Some(self.plan.lanes[lane].key) {
            painter.circle_filled(at, r * 0.42, t.raised);
        }
    }

    /// The way of the followed character from scene to scene.
    fn journey(&self, painter: &Painter) {
        let Some((who, sheet)) = self.follow.and_then(|f| Some((f, self.book.sheets.get(&f)?))) else {
            return;
        };
        let (t, g) = (&self.t, &self.grid);
        let own = self.plan.lanes.iter().position(|l| l.key == Key::Sheet(who));
        let color = t.tint(sheet.color);
        let mut last: Option<(usize, Pos2)> = None;
        for (i, c) in self.plan.columns.iter().enumerate() {
            if !super::plan::holds(self.book.node(c.id), Key::Sheet(who)) {
                continue;
            }
            let (column, lane) = self.spots[i];
            let to = pos2(g.x(column + 0.5), g.y(own.map_or(lane, |l| l as f32) + 0.5));
            if let Some((_, from)) = last
                && to.x > g.area.left()
                && from.x < g.area.right()
            {
                let color = if self.now.is_some_and(|n| i > n) { faded(color, t, 0.3) } else { color };
                let bend = vec2((to.x - from.x) * 0.5, 0.0);
                let stroke = Stroke::new((g.scale * 0.04).clamp(2.0, 4.5), color);
                painter.add(epaint::CubicBezierShape::from_points_stroke(
                    [from, from + bend, to - bend, to],
                    false,
                    Color32::TRANSPARENT,
                    stroke,
                ));
            }
            last = Some((i, to));
        }
        if let (Some(own), true) = (own, last.is_some()) {
            for c in self.plan.lanes[own].columns.iter().filter(|c| g.shown().contains(c)) {
                self.knot(painter, *c, own, color);
            }
        }
    }

    pub fn way(&self, link: usize) -> Way {
        let l = &self.plan.links[link];
        // Three lines fit beside each other between two lanes.
        let aside = (link % 3) as f32 - 1.0;
        Way::between(&self.grid, self.card_rect(l.from), self.card_rect(l.to), aside * 3.5)
    }

    /// The links on screen with their colour, and whether they stand out.
    fn shown_links(&self) -> impl Iterator<Item = (usize, Color32, bool)> {
        let (t, shown) = (&self.t, self.grid.shown());
        self.plan.links.iter().enumerate().filter_map(move |(i, l)| {
            if l.from.max(l.to) < shown.start || l.from.min(l.to) >= shown.end {
                return None;
            }
            let mine = self.selected.is_some_and(|s| s == l.from || s == l.to);
            let strong = mine || self.hovered_link == Some(l.id);
            let color = match (l.wrong, strong) {
                (true, _) => t.danger,
                (_, true) => t.accent,
                _ => t.muted,
            };
            let strength = match (self.dimmed(l.from) || self.dimmed(l.to), strong) {
                (true, false) => 0.25,
                (_, true) => 1.0,
                _ => 0.75,
            };
            Some((i, faded(color, t, strength), strong))
        })
    }
    fn links(&self, painter: &Painter) {
        for (i, color, strong) in self.shown_links() {
            let width = if strong { 2.2 } else { 1.5 };
            self.way(i).paint(painter, color, width, (self.grid.scale * 0.07).clamp(4.0, 8.0));
        }
    }
    /// What leads from one scene to the other, in words on its line. They lie over the cards and
    /// never over each other; the strong ones choose first.
    fn reasons(&self, ui: &Ui, painter: &Painter) {
        let (t, g) = (&self.t, &self.grid);
        let mut taken: Vec<Rect> = vec![];
        let mut links: Vec<_> = self.shown_links().collect();
        links.sort_by_key(|l| !l.2);
        for (i, color, strong) in links {
            let l = &self.plan.links[i];
            if l.wrong {
                let at = self.way(i).spots()[0];
                painter.circle_filled(at, 9.0, t.bg);
                let icon = crate::icons::TRIANGLE_ALERT;
                painter.text(at, Align2::CENTER_CENTER, icon, FontId::proportional(13.0), color);
            } else if !l.note.is_empty() && g.scale >= TITLES {
                let ink = if strong { t.text } else { color };
                let note = widgets::line(ui, widgets::text(l.note.as_str(), 11.0, 550.0, ink), 150.0);
                let size = note.size() + vec2(14.0, 3.0);
                let spots = self.way(i).spots().map(|at| Rect::from_center_size(at, size));
                let free = |r: &&Rect| {
                    g.area.contains_rect(**r) && !taken.iter().any(|t| t.expand(3.0).intersects(**r))
                };
                let Some(rect) = spots.iter().find(free).copied() else { continue };
                painter.rect(rect, 8.0, t.bg, Stroke::new(1.0, faded(color, t, 0.6)), StrokeKind::Inside);
                painter.galley(rect.min + vec2(7.0, 1.5), note, ink);
                taken.push(rect);
            }
        }
    }

    /// One scene. More of it is told the larger it is.
    pub fn card(&self, ui: &Ui, painter: &Painter, column: usize, rect: Rect, dim: bool) {
        let (t, scale) = (&self.t, self.grid.scale);
        if !rect.intersects(painter.clip_rect()) {
            return;
        }
        let Some(n) = self.book.get(self.plan.columns[column].id) else { return };
        let mut painter = painter.clone();
        let radius = (rect.width() * 0.12).clamp(0.0, 9.0);
        if dim {
            // What is behind a pale card must not shine through.
            painter.rect_filled(rect, radius, t.bg);
            painter.set_opacity(0.3);
        }
        let color = self.lane_color(self.plan.columns[column].lanes[0]);
        let solid = ((scale - 12.0) / 24.0).clamp(0.0, 1.0);
        let fill = mix(t.tint(color), t.wash(color), solid);
        painter.rect_filled(rect, radius, fill);
        let marked = self.selected == Some(column) || self.now == Some(column);
        let stroke = if marked {
            Stroke::new(2.0, t.accent)
        } else if self.hovered == Some(column) {
            Stroke::new(1.5, t.tint(color))
        } else {
            Stroke::new(1.0, mix(fill, t.tint(color), 0.4))
        };
        if marked || scale >= CELLS {
            painter.rect_stroke(
                rect,
                radius,
                stroke,
                if marked { StrokeKind::Outside } else { StrokeKind::Inside },
            );
        }
        if scale < CELLS {
            return;
        }
        let teller = n.pov.and_then(|p| self.book.sheets.get(&p));
        if scale < TITLES {
            let r = (rect.width() * 0.26).clamp(2.5, 9.0);
            let tall = rect.height() > r * 2.0 + 20.0;
            if let Some(s) = teller {
                let y = if tall { rect.bottom() - r - 6.0 } else { rect.center().y };
                initial(&painter, t, pos2(rect.center().x, y), r, &s.name, s.color);
            }
            if tall {
                widgets::status_dot(&painter, t, pos2(rect.center().x, rect.top() + 10.0), n.status);
            }
            return;
        }

        let inner = rect.shrink2(vec2(10.0, 8.0));
        let size = (12.0 + (scale - TITLES) * 0.014).min(14.5);
        let size = (size * 2.0).round() / 2.0;
        let foot = 17.0;
        let row = size * 1.24;
        let rows = (((inner.height() - foot) / row) as usize).clamp(1, 2);
        let title = lines(ui, widgets::text(scene_name(n), size, 600.0, t.text), inner.width(), rows);
        let below = inner.top() + title.size().y + 4.0;
        painter.galley(inner.min, title, t.text);
        let room = ((inner.bottom() - foot - below) / 15.5).floor();
        if room >= 1.0 && scale >= 150.0 && !n.synopsis.trim().is_empty() {
            let text = widgets::text(n.synopsis.as_str(), 11.5, 400.0, t.muted);
            let text = lines(ui, text, inner.width(), room as usize);
            painter.galley(pos2(inner.left(), below), text, t.muted);
        }
        let y = inner.bottom() - 6.0;
        widgets::status_dot(&painter, t, pos2(inner.right() - 4.0, y), n.status);
        if let Some(s) = teller {
            initial(&painter, t, pos2(inner.left() + 7.0, y), 7.5, &s.name, s.color);
            if scale >= 120.0 {
                let name = widgets::text(s.name.as_str(), 11.0, 500.0, t.tint(s.color));
                let name = lines(ui, name, inner.width() - 34.0, 1);
                painter.galley(pos2(inner.left() + 19.0, y - name.size().y / 2.0), name, t.muted);
            }
        }
    }
}

/// The card under the mouse while it is dragged, and where it would land.
pub fn landing(painter: &Painter, t: &Theme, grid: &Grid, boundary: Option<f32>, lane: Option<usize>) {
    if let Some(lane) = lane {
        painter.rect_filled(grid.lane_rect(lane), 0.0, t.accent.gamma_multiply(0.14));
    }
    if let Some(b) = boundary {
        let x = grid.x(b);
        let line = Rect::from_x_y_ranges(x - 1.5..=x + 1.5, grid.area.y_range());
        painter.rect_filled(line, 1.5, t.accent);
    }
}

/// A short word on the canvas while something is dragged.
pub fn pill(ui: &Ui, painter: &Painter, t: &Theme, at: Pos2, label: &str) {
    let text = widgets::line(ui, widgets::text(label, 12.0, 600.0, t.on_fill), 220.0);
    let rect = Rect::from_center_size(at, text.size() + vec2(18.0, 8.0));
    painter.rect_filled(rect, 8.0, t.fill);
    painter.galley(rect.min + vec2(9.0, 4.0), text, t.on_fill);
}
