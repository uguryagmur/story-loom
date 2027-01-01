//! The collection on the left. It may have a thousand drawings, so only what is in sight is laid out,
//! and a few drawings are made in each frame.

use super::{Desk, Held, spoken};
use crate::{
    cx::Cx,
    i18n::tr,
    mirror,
    theme::{Theme, ThemeKind, mix},
    views::map::{
        MapView,
        drawings::{self, Group, Kind, Spot, ways},
    },
    widgets,
};
use eframe::egui::*;
use loom_core::find::Words;

/// Drawings beside each other.
const ACROSS: usize = 3;
const GAP: f32 = 6.0;
/// As many as the collection shows again at the top.
const RECENT: usize = 9;
/// New drawings in one frame: making one can take longer than all the rest.
const MADE: usize = 2;
const HEADING: f32 = 34.0;
/// Buttons of sections beside each other.
const SECTIONS: usize = 7;
const LABEL: f32 = 22.0;

/// A line of the list.
enum Line {
    Recent,
    Used(usize),
    Group(Group),
    Kind(&'static Kind),
    Samples(&'static Kind, usize),
}
impl Line {
    fn high(&self, side: f32) -> f32 {
        match self {
            Self::Group(_) => HEADING,
            Self::Recent | Self::Kind(_) => LABEL,
            Self::Used(_) | Self::Samples(..) => side + GAP,
        }
    }
}

/// Where one is in the collection.
#[derive(Default)]
pub struct Place {
    /// The last drawings put down, the newest first.
    recent: Vec<String>,
    /// The section in sight.
    section: Option<Group>,
    /// The section she clicked last, and whether the list still has to go there.
    chosen: Option<Group>,
    go: bool,
    offset: f32,
    /// How many lines the drawings used last had.
    used: usize,
}

impl Desk {
    /// Remembers a drawing that was put down.
    pub(super) fn used(&mut self, drawing: &str) {
        let recent = &mut self.place.recent;
        recent.retain(|d| d != drawing);
        recent.insert(0, drawing.into());
        recent.truncate(RECENT);
    }

    fn lines(&self) -> Vec<Line> {
        let wanted = Words::new(&self.query, crate::i18n::language());
        let mut out = vec![];
        let recent = self.place.recent.len();
        if wanted.is_empty() && recent > 0 {
            out.push(Line::Recent);
            out.extend((0..recent).step_by(ACROSS).map(Line::Used));
        }
        for group in Group::ALL {
            let all = wanted.are_in(group.title());
            let fits = |k: &&Kind| all || wanted.are_in(tr(k.title)) || wanted.are_in(tr(k.words()));
            let mut kinds = drawings::ALL.iter().filter(|k| k.group == group).filter(fits).peekable();
            out.extend(kinds.peek().map(|_| Line::Group(group)));
            for kind in kinds {
                out.push(Line::Kind(kind));
                out.extend((0..kind.count).step_by(ACROSS).map(|n| Line::Samples(kind, n)));
            }
        }
        out
    }
}

impl MapView {
    pub(in crate::views::map) fn collection(&mut self, ui: &mut Ui, cx: &Cx) {
        let t = cx.theme;
        ui.add_space(2.0);
        ui.label(widgets::title(tr("Drawings"), 16.0, t.text));
        let hint = tr("Drag one onto the map, or click it and then the map.");
        ui.label(widgets::text(hint, 12.5, 400.0, t.muted));
        widgets::search(ui, &t, tr("Search drawings"), tr("Search##verb"), &mut self.desk.query);
        let lines = self.desk.lines();
        if lines.is_empty() {
            ui.add_space(12.0);
            let text = widgets::text(tr("Nothing here has that name."), 13.0, 400.0, t.muted);
            ui.vertical_centered(|ui| ui.label(text));
            return;
        }
        let groups = lines.iter().filter_map(|l| if let Line::Group(g) = l { Some(*g) } else { None });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(1.0, 1.0);
            let side = (ui.available_width() / SECTIONS as f32 - 1.0).floor().min(34.0);
            for group in groups {
                let on = self.desk.place.section == Some(group);
                if section(ui, &t, group, side, on).clicked() {
                    (self.desk.place.chosen, self.desk.place.go) = (Some(group), true);
                }
            }
        });

        let mut area = ScrollArea::vertical().id_salt("drawings").auto_shrink([false, false]);
        let used = lines.iter().filter(|l| matches!(l, Line::Used(_))).count();
        let more = used as f32 - self.desk.place.used as f32;
        if more != 0.0 && self.desk.query.is_empty() {
            // What she looks at stays where it is when the list above it grows.
            let side = side(ui.available_width() - ui.spacing().scroll.allocated_width());
            let heading = if self.desk.place.used == 0 { LABEL } else { 0.0 };
            if self.desk.place.offset > 1.0 {
                area = area.vertical_scroll_offset(self.desk.place.offset + heading + more * (side + GAP));
            }
            self.desk.place.used = used;
        }
        let out = area.show_viewport(ui, |ui, view| self.list(ui, &t, &lines, view));
        self.desk.place.offset = out.state.clamped_offset().y;
    }

    fn list(&mut self, ui: &mut Ui, t: &Theme, lines: &[Line], view: Rect) {
        let side = side(ui.available_width());
        let (left, top) = (ui.max_rect().left(), ui.max_rect().top());
        let all: f32 = lines.iter().map(|l| l.high(side)).sum();
        ui.set_height(all);
        let (mut y, mut left_to_make, mut section) = (0.0, MADE, None);
        let (chosen, go) = (self.desk.place.chosen, std::mem::take(&mut self.desk.place.go));
        let mut chosen_in_sight = false;
        for line in lines {
            let high = line.high(side);
            let rect = Rect::from_min_size(pos2(left, top + y), vec2(ui.available_width(), high));
            if let Line::Group(group) = line {
                if go && chosen == Some(*group) {
                    ui.scroll_to_rect(rect, Some(Align::TOP));
                }
                // The heading has just reached the top, or is above it.
                if y <= view.top() + HEADING || section.is_none() {
                    section = Some(*group);
                }
                chosen_in_sight |= chosen == Some(*group) && y >= view.top() && y < view.bottom();
            }
            let in_sight = y + high > view.top() && y < view.bottom();
            y += high;
            if !in_sight {
                continue;
            }
            match line {
                Line::Recent => label(ui, t, rect, tr("Recently used##drawings")),
                Line::Kind(kind) => label(ui, t, rect, tr(kind.title)),
                Line::Group(group) => {
                    let text = widgets::title(group.title(), 14.5, t.text);
                    let text = widgets::line(ui, text, rect.width());
                    let r = ui.interact(rect, Id::unique(("map-section", *group)), Sense::hover());
                    r.widget_info(|| WidgetInfo::labeled(Role::Heading, true, group.title()));
                    widgets::paint_line(ui, rect.left(), rect.bottom() - 11.0, text);
                }
                Line::Used(first) => {
                    let recent = self.desk.place.recent.iter().skip(*first).take(ACROSS);
                    let found: Vec<_> = recent.filter_map(|name| drawings::find(name)).collect();
                    for (i, (kind, n)) in found.into_iter().enumerate() {
                        self.sample(ui, t, (kind, n), cell(rect, i, side), true, &mut left_to_make);
                    }
                }
                Line::Samples(kind, first) => {
                    for (i, n) in (*first..kind.count).take(ACROSS).enumerate() {
                        self.sample(ui, t, (kind, n), cell(rect, i, side), false, &mut left_to_make);
                    }
                }
            }
        }
        // The last sections never reach the top; the one she asked for is still the one she sees.
        if view.bottom() > all - 1.0 && chosen_in_sight {
            section = chosen;
        }
        if self.desk.place.section != section {
            self.desk.place.section = section;
            ui.ctx().request_repaint();
        }
    }

    fn sample(
        &mut self,
        ui: &Ui,
        t: &Theme,
        (kind, n): (&'static Kind, usize),
        rect: Rect,
        recent: bool,
        left_to_make: &mut usize,
    ) {
        let name = drawings::name(kind, n);
        let id = Id::unique(("map-sample", recent, &name));
        let r = ui.interact(rect, id, Sense::CLICK | Sense::DRAG);
        let on = self.desk.held.as_ref().is_some_and(|h| h.drawing == name);
        r.widget_info(|| WidgetInfo::selected(Role::Button, true, on, spoken(kind, n)));
        let paper = Theme::of(ThemeKind::Parchment);
        let night = t.dark().then_some(t.bg);
        let page = night.map_or(paper.page, |bg| mix(paper.page, bg, 0.16));
        ui.painter().rect_filled(rect, 8, page);
        let room = rect.width() - 10.0;
        let ready = drawings::is_ready(ui.ctx(), &name, room, night);
        if !ready && *left_to_make == 0 {
            ui.ctx().request_repaint();
        } else if let Some(art) = drawings::art(&name) {
            let width = drawings::fitting(&art, room);
            if !ready {
                // Also where only the edge of its paper is in sight: it would be counted for ever.
                *left_to_make -= 1;
                drawings::triangles(ui.ctx(), &art, width, night);
            }
            let spot = Spot { at: rect.center(), width, turn: 0.0, flip: mirror::on() };
            drawings::paint(&ui.painter().with_clip_rect(rect.intersect(ui.clip_rect())), &art, &spot, night);
        }
        let line = if on || r.has_focus() {
            Stroke::new(2.0, t.accent)
        } else if r.hovered() {
            Stroke::new(1.5, t.muted)
        } else {
            Stroke::new(1.0, t.line)
        };
        ui.painter().rect_stroke(rect, 8, line, StrokeKind::Inside);
        if r.clicked() {
            self.desk.held = (!on).then(|| Held::new(name.clone(), false));
            // Its frame and buttons would be in the way.
            self.desk.selected = None;
        }
        if r.drag_started_by(PointerButton::Primary) {
            self.desk.held = Some(Held::new(name, true));
        }
        let r = r.on_hover_cursor(CursorIcon::Grab);
        if kind.is_way() {
            r.on_hover_text(tr(ways::NAMES[n]));
        }
    }
}

/// The button of a section, with one of its drawings.
fn section(ui: &mut Ui, t: &Theme, group: Group, side: f32, on: bool) -> Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    r.widget_info(|| WidgetInfo::selected(Role::Button, true, on, group.title()));
    let fill = if on { t.selection } else { t.hover };
    if on || r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 6.0, fill);
    }
    if on || r.has_focus() {
        ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
    if let Some(art) = drawings::art(group.picture()) {
        let width = drawings::fitting(&art, side - 6.0);
        let spot = Spot { at: rect.center(), width, turn: 0.0, flip: mirror::on() };
        drawings::paint(ui.painter(), &art, &spot, None);
    }
    r.on_hover_text(group.title())
}
fn side(width: f32) -> f32 {
    (width - GAP * (ACROSS as f32 - 1.0)) / ACROSS as f32
}
fn cell(line: Rect, i: usize, side: f32) -> Rect {
    Rect::from_min_size(line.min + vec2(i as f32 * (side + GAP), 0.0), Vec2::splat(side))
}
fn label(ui: &Ui, t: &Theme, rect: Rect, text: &str) {
    let text = widgets::line(ui, widgets::text(text, 11.5, 600.0, t.muted), rect.width());
    widgets::paint_line(ui, rect.left(), rect.center().y, text);
}
