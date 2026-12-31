//! Places and scenes on the map: how they look and what one can do with them.

use super::{
    Hand, MapView,
    ask::Asking,
    camera::share,
    canvas::Look,
    change, scene_name, sheet_name,
    side::target_key,
    spots::{self, FIT, Label, Mark, PLACE, SCENE, Spot},
};
use crate::{
    cx::{Command, Cx},
    i18n::tr,
    icons, playback,
    theme::{Theme, mix, serif_italic},
    widgets,
};
use eframe::egui::*;
use loom_core::{NodeId, PinTarget, StoryMap};
use std::sync::Arc;

/// How strongly pins show that are not part of the journey or of the story so far.
const ASIDE: f32 = 0.38;
const LATER: f32 = 0.6;

impl MapView {
    fn target(&self, mark: Mark) -> PinTarget {
        match mark {
            Mark::Place(id) => PinTarget::Place(id),
            Mark::Scene(i) => PinTarget::Scene(self.stage.order[i]),
        }
    }
    fn strength(&self, look: &Look, mark: Mark) -> f32 {
        let scene = |i: usize| {
            let journey = look.follow.and_then(|f| self.stage.journey(Some(f)));
            if look.follow.is_some() && journey.is_none_or(|j| j.stops.binary_search(&i).is_err()) {
                ASIDE
            } else if look.now.is_some_and(|now| i > now) {
                LATER
            } else {
                1.0
            }
        };
        match mark {
            Mark::Scene(i) => scene(i),
            Mark::Place(_) if look.follow.is_none() => 1.0,
            Mark::Place(id) => {
                let here = |i: &usize| self.stage.host[*i] == Some(id);
                (0..self.stage.order.len()).filter(here).map(scene).fold(ASIDE, f32::max)
            }
        }
    }

    /// Draws a spot with all its pins and returns the rooms they take.
    pub(super) fn spot(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        map: &StoryMap,
        look: &Look,
        spot: &Spot,
    ) -> Vec<Rect> {
        let mut rects = vec![];
        let others = &spot.marks[1..];
        let shown = if others.len() > FIT { FIT - 1 } else { others.len() };
        let places = spots::around(others.len().min(FIT));
        for (mark, by) in others[..shown].iter().zip(&places) {
            rects.push(self.pin(ui, cx, map, look, *mark, spot.at + *by, false));
        }
        if others.len() > shown {
            let at = spot.at + places[shown];
            rects.push(self.rest(ui, cx, look, &spot.marks, &others[shown..], at));
        }
        rects.push(self.pin(ui, cx, map, look, spot.marks[0], spot.at, true));
        rects
    }

    #[allow(clippy::too_many_arguments)]
    fn pin(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        map: &StoryMap,
        look: &Look,
        mark: Mark,
        at: Pos2,
        middle: bool,
    ) -> Rect {
        let target = self.target(mark);
        let radius = if middle && matches!(mark, Mark::Place(_)) { PLACE } else { SCENE };
        let rect = Rect::from_center_size(at, Vec2::splat(radius * 2.0));
        // While something waits to be pinned, the click belongs to the map.
        let waiting = matches!(self.hand, Some(Hand::Click(_)));
        let sense = if waiting { Sense::hover() } else { Sense::CLICK | Sense::DRAG };
        let r = ui.interact(rect.expand(1.0), Id::unique(("map-pin", map.id, target_key(target))), sense);
        let held = matches!(self.hand, Some(Hand::Drag { target: t, .. }) if t == target);
        let hot = held || r.hovered() || r.context_menu_opened();
        let strength = if hot { 1.0 } else { self.strength(look, mark) };
        match mark {
            Mark::Place(id) => {
                let sheet = cx.book.sheets.get(&id);
                let color = sheet.map_or(look.ink.muted, |s| look.ink.tint(s.color));
                let chosen = hot || cx.nav.sheet == Some(id);
                medal(ui.painter(), &look.ink, at, radius, color, strength, chosen);
                r.widget_info(|| WidgetInfo::labeled(Role::Button, true, sheet_name(cx.book, id)));
            }
            Mark::Scene(i) => {
                bead(ui, &look.ink, at, &(i + 1).to_string(), strength, hot, look.now == Some(i));
                let name = format!("{} {}", i + 1, scene_name(cx.book, self.stage.order[i]));
                r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
            }
        }

        if r.drag_started_by(PointerButton::Primary)
            && let Some(p) = ui.input(|i| i.pointer.press_origin())
        {
            self.hand = Some(Hand::Drag { target, grab: at - p, pinned: true });
        }
        if r.clicked() {
            match mark {
                Mark::Scene(i) => self.show_scene(cx, i),
                Mark::Place(id) => cx.nav.sheet = Some(id),
            }
        }
        if r.double_clicked() {
            open(cx, target);
        }
        // With hundreds of pins, what only the one under the mouse needs takes most of the time.
        if !hot && !r.secondary_clicked() {
            return rect;
        }
        Popup::context_menu(&r).show(|ui| {
            ui.set_min_width(220.0);
            ui.spacing_mut().item_spacing.y = 1.0;
            self.pin_menu(ui, cx, map, look, mark, at);
        });
        let r = r.on_hover_cursor(CursorIcon::PointingHand);
        if self.hand.is_none() {
            r.on_hover_ui(|ui| self.hint(ui, cx, mark));
        }
        rect
    }

    fn hint(&self, ui: &mut Ui, cx: &Cx, mark: Mark) {
        let t = cx.theme;
        ui.set_max_width(260.0);
        ui.spacing_mut().item_spacing.y = 3.0;
        let (head, body) = match mark {
            Mark::Scene(i) => {
                let id = self.stage.order[i];
                let synopsis = cx.book.get(id).map(|n| n.synopsis.clone()).unwrap_or_default();
                (format!("{}  {}", i + 1, scene_name(cx.book, id)), synopsis)
            }
            Mark::Place(id) => {
                let count = self.stage.host.iter().filter(|h| **h == Some(id)).count();
                let count = format!("{count} {}", if count == 1 { tr("scene") } else { tr("scenes") });
                let tagline = cx.book.sheets.get(&id).map_or("", |s| &s.tagline);
                let body = if tagline.is_empty() { count } else { format!("{tagline}\n{count}") };
                (sheet_name(cx.book, id).to_owned(), body)
            }
        };
        ui.label(widgets::text(head, 13.0, 600.0, t.text));
        if !body.is_empty() {
            ui.label(widgets::text(body, 12.5, 400.0, t.muted));
        }
    }

    fn pin_menu(&mut self, ui: &mut Ui, cx: &mut Cx, map: &StoryMap, look: &Look, mark: Mark, at: Pos2) {
        let t = cx.theme;
        let target = self.target(mark);
        let own = map.pins.iter().any(|p| p.target == target);
        match mark {
            Mark::Scene(_) => {
                if widgets::menu_item(ui, &t, icons::PEN_LINE, tr("Open scene"), None).clicked() {
                    open(cx, target);
                }
            }
            Mark::Place(id) => {
                if widgets::menu_item(ui, &t, icons::BOOK_OPEN, tr("Open place page"), None).clicked() {
                    open(cx, target);
                }
                if widgets::menu_item(ui, &t, icons::PENCIL, tr("Rename place…"), None).clicked() {
                    let name = cx.book.sheets.get(&id).map(|s| s.name.clone()).unwrap_or_default();
                    self.asking = Some(Asking::PlaceName { id, at: share(look.picture, at), name });
                }
            }
        }
        let label = if own { tr("Move pin") } else { tr("Give it a pin of its own") };
        if widgets::menu_item(ui, &t, icons::MOVE, label, None).clicked() {
            self.hand = Some(Hand::Click(target));
        }
        if own {
            widgets::menu_line(ui, &t);
            if widgets::menu_danger(ui, &t, icons::X, tr("Remove pin")).clicked() {
                change::unpin(cx, map.id, target);
            }
        }
    }

    /// One pin for all that do not fit; its menu lists every scene of the spot.
    fn rest(&self, ui: &mut Ui, cx: &mut Cx, look: &Look, all: &[Mark], hidden: &[Mark], at: Pos2) -> Rect {
        let t = cx.theme;
        let rect = Rect::from_center_size(at, Vec2::splat(SCENE * 2.0));
        let id = Id::unique(("map-rest", target_key(self.target(all[0]))));
        let r = ui.interact(rect, id, Sense::CLICK);
        let now = look.now.is_some_and(|now| hidden.contains(&Mark::Scene(now)));
        bead(ui, &look.ink, at, "…", 1.0, r.hovered(), now);
        let name = format!("{} {}", hidden.len(), tr("more scenes here"));
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
        let scenes: Vec<(usize, NodeId)> = all
            .iter()
            .filter_map(|m| match m {
                Mark::Scene(i) => Some((*i, self.stage.order[*i])),
                Mark::Place(_) => None,
            })
            .collect();
        widgets::menu(&r, 260.0, |ui| {
            ScrollArea::vertical().max_height(300.0).show_rows(ui, 30.0, scenes.len(), |ui, range| {
                for (i, id) in &scenes[range] {
                    let label = format!("{}  {}", i + 1, scene_name(cx.book, *id));
                    if widgets::menu_choice(ui, &t, "", &label, look.now == Some(*i)).clicked() {
                        self.show_scene(cx, *i);
                    }
                }
            });
        });
        r.on_hover_text(name);
        rect
    }

    /// Names of the spots on screen, where there is room.
    pub(super) fn names(&self, ui: &Ui, cx: &Cx, look: &Look, spots: &[Spot], mut taken: Vec<Rect>) {
        let mut wanted = vec![];
        for s in spots {
            let mark = s.marks[0];
            let color = look.ink.ink;
            let (text, reach) = match mark {
                Mark::Place(id) => (widgets::title(sheet_name(cx.book, id), 15.0, color), PLACE),
                Mark::Scene(i) => {
                    let name = scene_name(cx.book, self.stage.order[i]);
                    let font = FontId::new(13.0, serif_italic());
                    (RichText::new(name).font(font).color(color), SCENE)
                }
            };
            let above = spots::around((s.marks.len() - 1).min(FIT));
            let above = above.iter().map(|v| SCENE - v.y).fold(reach, f32::max);
            let galley = widgets::line(ui, text, 180.0);
            let current = look.now.is_some_and(|now| s.marks.contains(&Mark::Scene(now)));
            let rank = (!current, matches!(mark, Mark::Scene(_)), usize::MAX - s.marks.len());
            // The ring around the current stop needs room, too.
            let reach = if current { reach + 8.0 } else { reach };
            let label = Label { at: s.at, size: galley.size() + vec2(4.0, 0.0), reach, above };
            wanted.push((rank, label, galley, self.strength(look, mark)));
        }
        wanted.sort_by_key(|w| w.0);
        // Names stay on the paper: their colour is made for it.
        let edge = look.view.intersect(look.picture);
        for side in [
            edge.with_min_y(edge.bottom()).with_max_y(edge.bottom() + 40.0),
            edge.with_min_x(edge.right()).with_max_x(edge.right() + 200.0),
            edge.with_max_x(edge.left()).with_min_x(edge.left() - 200.0),
        ] {
            taken.push(side);
        }
        let (mut labels, mut looks) = (vec![], vec![]);
        for (_, label, galley, strength) in wanted {
            labels.push(label);
            looks.push((galley, strength));
        }
        for (rect, (galley, strength)) in spots::labels(&labels, &taken).into_iter().zip(looks) {
            if let Some(rect) = rect {
                written(ui.painter(), &look.ink, rect.min + vec2(2.0, 0.0), galley, strength);
            }
        }
    }

    /// What the mouse carries, if it is not on the map yet.
    pub(super) fn ghost(&self, ui: &Ui, cx: &Cx, look: &Look, target: PinTarget, at: Pos2) {
        let painter = ui.ctx().layer_painter(LayerId::new(Order::Tooltip, Id::unique("map-ghost")));
        let name = match target {
            PinTarget::Place(id) => {
                let color = cx.book.sheets.get(&id).map_or(look.ink.muted, |s| look.ink.tint(s.color));
                medal(&painter, &look.ink, at, PLACE, color, 1.0, true);
                sheet_name(cx.book, id)
            }
            PinTarget::Scene(id) => {
                painter.circle(at, SCENE, look.ink.page, Stroke::new(2.0, look.ink.accent));
                scene_name(cx.book, id)
            }
        };
        let name = widgets::line(ui, widgets::title(name, 15.0, look.ink.ink), 220.0);
        written(&painter, &look.ink, at + vec2(-name.size().x / 2.0, PLACE + 3.0), name, 1.0);
    }
}

impl MapView {
    /// Makes a scene the moment that all screens show.
    fn show_scene(&self, cx: &mut Cx, index: usize) {
        cx.nav.node = self.stage.order.get(index).copied();
        playback::go_to(&mut cx.nav.playhead, &self.stage.line, index);
    }
}
fn open(cx: &mut Cx, target: PinTarget) {
    cx.commands.push(match target {
        PinTarget::Scene(id) => Command::Write(id),
        PinTarget::Place(id) => Command::OpenSheet(id),
    });
}

/// The sign of a place: its colour with a light rim, like a sealed button.
fn medal(p: &Painter, ink: &Theme, at: Pos2, radius: f32, color: Color32, strength: f32, hot: bool) {
    let fade = |c: Color32| mix(ink.page, c, strength);
    p.circle_filled(at + vec2(0.0, 1.5), radius + 1.5, Color32::from_black_alpha((60.0 * strength) as u8));
    p.circle(at, radius, fade(color), Stroke::new(1.0, fade(ink.ink)));
    p.circle_stroke(at, radius - 1.6, Stroke::new(1.8, ink.page));
    let (icon, font) = (icons::LANDMARK, FontId::proportional(radius * 0.98));
    p.text(at, Align2::CENTER_CENTER, icon, font, ink.page);
    if hot {
        p.circle_stroke(at, radius + 3.0, Stroke::new(2.0, ink.accent));
    }
}
/// The number of a scene on a small piece of paper.
fn bead(ui: &Ui, ink: &Theme, at: Pos2, number: &str, strength: f32, hot: bool, now: bool) {
    let p = ui.painter();
    let (fill, text) = if now { (ink.accent, ink.page) } else { (ink.page, ink.ink) };
    let fade = |c: Color32| mix(ink.page, c, strength);
    p.circle(
        at,
        SCENE,
        fill,
        Stroke::new(if hot { 2.0 } else { 1.1 }, fade(if hot { ink.accent } else { ink.ink })),
    );
    let size = if number.len() > 2 { 9.0 } else { 11.0 };
    let line = widgets::line(ui, widgets::text(number, size, 600.0, fade(text)), 40.0);
    p.galley(at - line.size() / 2.0, line, text);
}
/// Writing on the picture, with a light edge around the letters.
fn written(p: &Painter, ink: &Theme, at: Pos2, galley: Arc<Galley>, strength: f32) {
    let edge = ink.page.gamma_multiply(0.4 * strength);
    for i in 0..8 {
        let by = Vec2::angled(i as f32 * std::f32::consts::TAU / 8.0) * 1.7;
        p.galley_with_override_text_color(at + by, galley.clone(), edge);
    }
    p.galley_with_override_text_color(at, galley, mix(ink.page, ink.ink, 0.35 + 0.65 * strength));
}
