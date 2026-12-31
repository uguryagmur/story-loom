//! What stands above the columns: beats, parts, chapters, dates and, from afar, the titles.

use super::{
    About, TimelineView,
    canvas::{Drag, Hit},
    edit,
    grid::{Grid, TITLES},
    plan::{Plan, scene_name},
};
use crate::{
    cx::{Command, Cx},
    i18n::{fill, number, tr},
    playback,
    theme::mix,
    views::publish::books::spine,
    widgets,
};
use eframe::egui::*;
use loom_core::Book;
use std::{ops::Range, sync::Arc};

const BEAT: f32 = 24.0;
const TITLE: f32 = 116.0;

/// The heights of the rows. Rows without content take no room.
pub struct Header {
    labels: Vec<Label>,
    beats: f32,
    books: f32,
    parts: f32,
    chapters: f32,
    dates: f32,
    titles: f32,
}

/// The label of a beat, measured from the first column.
struct Label {
    mark: f32,
    x: f32,
    width: f32,
    /// First or second row.
    row: usize,
    text: Arc<Galley>,
}

impl Header {
    pub fn new(ui: &Ui, book: &Book, plan: &Plan, scale: f32, drag: Option<Drag>, room: f32) -> Self {
        let row = |on: bool, height: f32| if on { height } else { 0.0 };
        // Slanted into view while the cards are too small to be read.
        let grow = remap_clamp(scale, 7.5..=9.5, 0.0..=1.0);
        let shrink = remap_clamp(scale, TITLES..=TITLES + 14.0, 1.0..=0.0);
        let longest =
            if grow * shrink > 0.0 { longest_title(ui, book, plan, scale).min(room * 0.24) } else { 0.0 };
        let labels = beat_labels(ui, book, plan.columns.len() as f32 * scale, drag);
        let two = labels.iter().any(|l| l.row == 1);
        let two = ui.ctx().animate_bool_responsive(Id::unique("timeline-beat-rows"), two);
        Self {
            labels,
            beats: row(book.structure.is_some(), BEAT * (1.0 + two) + 6.0),
            books: row(!plan.line.books.is_empty(), 28.0),
            parts: row(!plan.parts.is_empty(), 24.0),
            chapters: row(!plan.chapters.is_empty(), 26.0),
            dates: row(!plan.dates.is_empty(), 22.0),
            titles: grow * shrink * longest,
        }
    }
    pub fn height(&self) -> f32 {
        self.beats + self.books + self.parts + self.chapters + self.dates + self.titles + 6.0
    }
}

/// "25 %"
pub fn percent(part: f32) -> String {
    tr!("{n} %", n = number((part * 100.0).round() as usize))
}

fn title_size(scale: f32) -> f32 {
    ((scale * 0.85).clamp(8.5, 12.0) * 2.0).round() / 2.0
}
fn longest_title(ui: &Ui, book: &Book, plan: &Plan, scale: f32) -> f32 {
    let size = title_size(scale);
    let wide = |s: &str| {
        let text = widgets::text(s, size, 500.0, Color32::PLACEHOLDER);
        widgets::line(ui, text, TITLE).size().x
    };
    let all = plan.columns.iter().filter_map(|c| book.get(c.id)).map(|n| scene_name(n));
    // Only the longest few have to be measured.
    let mut all: Vec<_> = all.collect();
    all.sort_by_key(|s| std::cmp::Reverse(s.len()));
    all.iter().take(4).map(|s| wide(s)).fold(0.0, f32::max) + 12.0
}

fn beat_labels(ui: &Ui, book: &Book, wide: f32, drag: Option<Drag>) -> Vec<Label> {
    let beats = book.structure.iter().flat_map(|s| &s.beats).enumerate();
    let measured: Vec<_> = beats
        .map(|(i, b)| {
            let name = if b.name.trim().is_empty() { tr("Without a name") } else { &b.name };
            let (at, name) = match drag {
                Some(Drag::Beat { index, at }) if index == i => {
                    (at, fill("{name} · {part}", &[("name", &name), ("part", &percent(at))]))
                }
                _ => (b.at, name.into()),
            };
            // The colour is not known here; it comes with painting.
            let text = widgets::text(name, 11.5, 600.0, Color32::PLACEHOLDER);
            let text = widgets::line(ui, text, 220.0);
            let (mark, width) = (at * wide, text.size().x + 16.0);
            // The last ones open to the left, or they would leave the canvas.
            (mark, mark.min(wide + 50.0 - width).max(mark - width), width, text)
        })
        .collect();
    let rows = place(&measured.iter().map(|l| (l.1, l.2)).collect::<Vec<_>>());
    let labels = measured.into_iter().zip(rows);
    labels.map(|((mark, x, _, text), (row, width))| Label { mark, x, width, row, text }).collect()
}

/// Finds room for labels that start at `x` and are `width` long, in two rows: a label that
/// would run into the next one is cut.
fn place(labels: &[(f32, f32)]) -> Vec<(usize, f32)> {
    const GAP: f32 = 4.0;
    let mut out: Vec<(usize, f32)> = vec![];
    let mut last: [Option<usize>; 2] = [None, None];
    for (i, (x, width)) in labels.iter().enumerate() {
        let end =
            |row: usize, out: &[(usize, f32)]| last[row].map_or(f32::MIN, |l| labels[l].0 + out[l].1 + GAP);
        let ends = [end(0, &out), end(1, &out)];
        let row = if ends[0] <= *x || (ends[1] > *x && ends[0] <= ends[1]) { 0 } else { 1 };
        if let Some(l) = last[row].filter(|_| ends[row] > *x) {
            out[l].1 = (x - labels[l].0 - GAP).max(0.0);
        }
        out.push((row, *width));
        last[row] = Some(i);
    }
    out
}

impl TimelineView {
    pub(super) fn header(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        plan: &Plan,
        grid: &Grid,
        header: &Header,
        over: Hit,
    ) {
        let t = cx.theme;
        let bar = Rect::from_min_max(
            pos2(grid.area.left(), grid.area.top() - header.height()),
            grid.area.right_top(),
        );
        let painter = ui.painter_at(bar);
        painter.rect_filled(bar, 0.0, t.panel);
        let id = ui.make_persistent_id("header");
        let all = ui.interact(bar, id, Sense::click());
        let mut y = bar.top() + header.beats;
        let books = bar.with_min_y(y).with_max_y(y + header.books);
        y += header.books;
        let parts = bar.with_min_y(y).with_max_y(y + header.parts);
        y += header.parts;
        let chapters = bar.with_min_y(y).with_max_y(y + header.chapters);
        y += header.chapters;
        let dates = bar.with_min_y(y).with_max_y(y + header.dates);
        let titles = bar.with_min_y(y + header.dates);

        let mut hint = None;
        let mouse = all.hover_pos();
        for (bands, row, strong) in [(&plan.parts, parts, true), (&plan.chapters, chapters, false)] {
            for band in bands {
                let Some(rect) = band_rect(grid, &band.columns, row) else { continue };
                let fill = if strong { t.selection } else { t.hover };
                painter.rect_filled(rect, 5.0, fill);
                let weight = if strong { 600.0 } else { 500.0 };
                let text = widgets::text(band.label.as_str(), 12.0, weight, t.text);
                label(ui, &painter, rect.intersect(bar), text);
                if mouse.is_some_and(|m| rect.contains(m)) {
                    hint = Some(band.label.clone());
                }
            }
        }
        for band in &plan.dates {
            let Some(rect) = band_rect(grid, &band.columns, dates) else { continue };
            let line = Stroke::new(1.0, mix(t.panel, t.muted, 0.35));
            painter.hline(rect.x_range().shrink(1.0), rect.bottom(), line);
            let seen = rect.intersect(bar);
            let fits = |s: &str| {
                let line = widgets::line(ui, widgets::text(s, 11.5, 450.0, t.muted), f32::INFINITY);
                line.size().x <= seen.width() - 8.0
            };
            // "5" is a better short form of "5 March" than "5 M…".
            let day = band.label.split_whitespace().next().filter(|d| d.parse::<u32>().is_ok());
            let short = day.filter(|d| !fits(&band.label) && fits(d)).unwrap_or(&band.label);
            label(ui, &painter, seen, widgets::text(short, 11.5, 450.0, t.muted));
            if mouse.is_some_and(|m| rect.contains(m)) {
                hint = Some(band.label.clone());
            }
        }
        if header.titles > 14.0 {
            self.titles(ui, cx, plan, grid, titles, over);
        }
        let column = mouse.map(|m| grid.column_at(m.x) as usize).filter(|c| *c < grid.columns);
        if mouse.is_some_and(|m| titles.contains(m)) {
            hint = column.map(|c| scene_name(cx.book.node(plan.columns[c].id)).into());
        }
        if let Some(now) = self.seen.1.filter(|n| *n < grid.columns) {
            let (x, y) = (grid.x(now as f32 + 0.5), bar.bottom());
            let mark = vec![pos2(x - 6.0, y - 8.0), pos2(x + 6.0, y - 8.0), pos2(x, y)];
            painter.add(Shape::convex_polygon(mark, t.accent, Stroke::NONE));
        }
        let double = all.double_clicked();
        let clicked = all.clicked();
        if let Some(hint) = hint {
            all.on_hover_text_at_pointer(hint);
        }
        if let Some(c) = column.filter(|_| clicked) {
            self.select(cx, plan, c);
            if double {
                cx.commands.push(Command::Write(plan.columns[c].id));
            }
        }
        painter.hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0, t.line));
        self.row_names = [
            (tr("Structure##of the plot, such as three acts"), bar.top() + 14.0, header.beats),
            (tr("Books"), books.center().y, header.books),
            (tr("Parts##of a book"), parts.center().y, header.parts),
            (tr("Chapters"), chapters.center().y, header.chapters),
            (tr("Dates##in the story"), dates.center().y, header.dates),
        ]
        .into_iter()
        .filter(|r| r.2 > 0.0)
        .map(|r| (r.0, r.1))
        .collect();
        self.beats(ui, cx, grid, header, bar.with_max_y(bar.top() + header.beats));
        self.books(ui, cx, plan, grid, books);
    }

    /// The books of the series. A click shows only this one, or all of them again.
    fn books(&self, ui: &Ui, cx: &mut Cx, plan: &Plan, grid: &Grid, row: Rect) {
        let t = cx.theme;
        let painter = ui.painter_at(row);
        for stretch in &plan.line.books {
            let Some(rect) = band_rect(grid, &stretch.steps, row) else { continue };
            let (visible, book) = (rect.intersect(row), &stretch.book);
            let id = ui.make_persistent_id(("book", book.id, stretch.steps.start));
            let r = ui.interact(visible, id, Sense::click());
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &book.name));
            let now = self.seen.1.is_some_and(|now| stretch.steps.contains(&now));
            let strong = if now || r.hovered() { 0.2 } else { 0.0 };
            painter.rect_filled(rect, 6.0, mix(t.wash(book.color), t.tint(book.color), strong));
            if now {
                let line = Stroke::new(2.0, t.tint(book.color));
                painter.hline(rect.x_range().shrink(4.0), rect.bottom() - 1.0, line);
            }
            if visible.width() > 26.0 {
                let x = spine(ui, &painter, &t, visible.left() + 5.0, rect.center().y, book) + 7.0;
                let name = widgets::text(&book.name, 12.5, 600.0, t.text);
                if visible.right() - x > 24.0 {
                    let line = widgets::line(ui, name, visible.right() - x - 6.0);
                    painter.galley(pos2(x, rect.center().y - line.size().y / 2.0), line, t.text);
                }
            }
            let hint = match plan.line.only {
                Some(_) => tr("Click to show all books"),
                None => tr("Click to show only this book"),
            };
            if r.clicked() {
                playback::limit(ui.ctx(), cx, plan.line.only.is_none().then_some(book.id));
            }
            r.on_hover_text(format!("{}\n{hint}", book.name)).on_hover_cursor(CursorIcon::PointingHand);
        }
    }

    /// Titles that run upwards, one above each narrow column.
    fn titles(&self, ui: &Ui, cx: &Cx, plan: &Plan, grid: &Grid, row: Rect, over: Hit) {
        let t = cx.theme;
        let painter = ui.painter_at(row);
        for c in grid.shown() {
            let id = plan.columns[c].id;
            let on = cx.nav.node == Some(id) || over.column() == Some(c);
            let color = if on { t.text } else { t.muted };
            let title = scene_name(cx.book.node(id));
            // The weight stays the same: a heavier title would be a longer one.
            let line = widgets::line(
                ui,
                widgets::text(title, title_size(grid.scale), 500.0, color),
                row.height() - 12.0,
            );
            let at = pos2(grid.x(c as f32 + 0.5) - line.size().y / 2.0, row.bottom() - 8.0);
            if on {
                let back = Rect::from_x_y_ranges(grid.x(c as f32)..=grid.x(c as f32 + 1.0), row.y_range());
                painter.rect_filled(back.shrink2(vec2(0.5, 3.0)), 4.0, t.selection);
            }
            painter.add(epaint::TextShape::new(at, line, color).with_angle(-std::f32::consts::FRAC_PI_2));
        }
    }

    fn beats(&mut self, ui: &mut Ui, cx: &mut Cx, grid: &Grid, header: &Header, row: Rect) {
        let Some(structure) = cx.book.structure.clone() else { return };
        let t = cx.theme;
        let painter = ui.painter_at(row);
        let wide = grid.columns as f32 * grid.scale;
        for (i, l) in header.labels.iter().enumerate() {
            let top = row.top() + 4.0 + l.row as f32 * BEAT;
            let (mark, short) = (grid.x(0.0) + l.mark, l.width < 34.0);
            let rect = if short {
                Rect::from_center_size(pos2(mark, top + 10.0), vec2(10.0, 10.0))
            } else {
                Rect::from_min_size(pos2(grid.x(0.0) + l.x, top), vec2(l.width, 20.0))
            };
            let visible = rect.intersect(row);
            if !visible.is_positive() {
                continue;
            }
            let r = ui.interact(visible, ui.make_persistent_id(("beat", i)), Sense::click_and_drag());
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &structure.beats[i].name));
            let held = matches!(self.drag, Some(Drag::Beat { index, .. }) if index == i);
            let strong = r.hovered() || held;
            let line = Stroke::new(if strong { 2.0 } else { 1.0 }, mix(t.panel, t.accent, 0.5));
            painter.vline(mark, rect.bottom()..=row.bottom() + 40.0, line);
            let fill = mix(t.panel, t.accent, if strong { 0.26 } else { 0.14 });
            painter.rect_filled(rect, if short { 5.0 } else { 6.0 }, fill);
            if !short {
                let clip = painter.with_clip_rect(rect.shrink2(vec2(4.0, 0.0)).intersect(row));
                let name = widgets::text(&structure.beats[i].name, 11.5, 600.0, t.accent);
                let cut = l.text.size().x > l.width - 16.0;
                let text = if cut { widgets::line(ui, name, l.width - 14.0) } else { l.text.clone() };
                clip.galley(pos2(rect.left() + 8.0, rect.center().y - text.size().y / 2.0), text, t.accent);
            }

            if r.drag_started() {
                self.drag = Some(Drag::Beat { index: i, at: structure.beats[i].at });
                self.popover = None;
            }
            if let Some(Drag::Beat { index, at }) = self.drag.as_mut().filter(|_| r.dragged())
                && *index == i
            {
                *at = (*at + r.drag_delta().x / wide.max(1.0)).clamp(0.0, 1.0);
            }
            if r.drag_stopped()
                && let Some(Drag::Beat { index, at }) = self.drag.take()
            {
                cx.edit("move beat", |b| edit::move_beat(b, index, at));
            }
            if r.clicked() || r.secondary_clicked() {
                self.popover = Some((About::Beat(i), rect));
            }
            let r = r.on_hover_and_drag_cursor(CursorIcon::ResizeHorizontal);
            if self.popover.is_none() && self.drag.is_none() {
                let beat = &structure.beats[i];
                r.on_hover_ui(|ui| {
                    ui.set_max_width(280.0);
                    ui.label(widgets::text(beat.name.as_str(), 13.5, 600.0, t.text));
                    if !beat.hint.is_empty() {
                        ui.label(widgets::text(beat.hint.as_str(), 12.5, 400.0, t.muted));
                    }
                });
            }
        }
    }
}

fn band_rect(grid: &Grid, columns: &Range<usize>, row: Rect) -> Option<Rect> {
    let x = grid.x(columns.start as f32)..=grid.x(columns.end as f32);
    let gap = (grid.scale * 0.08).min(1.5);
    let rect = Rect::from_x_y_ranges(x, row.y_range()).shrink2(vec2(gap, 2.0));
    rect.intersects(row).then_some(rect)
}
/// A label at the left end of what is visible of its band.
fn label(ui: &Ui, painter: &Painter, rect: Rect, text: RichText) {
    let inset = (rect.width() * 0.12).clamp(3.0, 8.0).min(rect.width() / 2.0);
    let room = rect.width() - inset * 2.0;
    if room > 20.0 {
        let line = widgets::line(ui, text, room);
        let at = pos2(rect.left() + inset, rect.center().y - line.size().y / 2.0);
        painter.galley(at, line, Color32::PLACEHOLDER);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_never_run_into_each_other() {
        assert_eq!(place(&[(0.0, 50.0), (60.0, 50.0)]), [(0, 50.0), (0, 50.0)]);
        assert_eq!(place(&[(0.0, 50.0), (20.0, 50.0), (60.0, 9.0)]), [(0, 50.0), (1, 50.0), (0, 9.0)]);
        let crowded = [(0.0, 90.0), (10.0, 90.0), (20.0, 90.0), (30.0, 90.0), (31.0, 90.0)];
        let places = place(&crowded);
        for row in 0..2 {
            let here: Vec<_> = (0..crowded.len()).filter(|i| places[*i].0 == row).collect();
            for w in here.windows(2) {
                assert!(crowded[w[0]].0 + places[w[0]].1 <= crowded[w[1]].0, "{places:?}");
            }
        }
        assert!(place(&[]).is_empty());
    }
}
