//! Places and scenes on the map: how they look and what one can do with them.

use super::{
    Hand, MapView,
    ask::Asking,
    camera::share,
    canvas::Look,
    change,
    layout::{Ink, Pin, Rest},
    scene_name, sheet_name,
    side::target_key,
    spots::{Mark, PLACE, SCENE},
};
use crate::{
    cx::{Command, Cx},
    i18n::tr,
    icons, playback,
    theme::{Theme, mix},
    widgets,
};
use eframe::egui::*;
use loom_core::{NodeId, PinTarget, StoryMap};
use std::sync::Arc;

impl MapView {
    fn target(&self, mark: Mark) -> PinTarget {
        match mark {
            Mark::Place(id) => PinTarget::Place(id),
            Mark::Scene(i) => PinTarget::Scene(self.stage.order[i]),
        }
    }
    /// How a pin looks; `hot` is the one under the mouse.
    pub(super) fn sign(&self, ink: &mut Ink, ui: &Ui, cx: &Cx, look: &Look, pin: &Pin, hot: bool) {
        let strength = if hot { 1.0 } else { pin.strength };
        match pin.mark {
            Mark::Place(id) => {
                let color = cx.book.sheets.get(&id).map_or(look.ink.muted, |s| look.ink.tint(s.color));
                ink.medal(ui.painter(), &look.ink, pin.at, color, strength, hot);
            }
            Mark::Scene(i) => {
                let now = look.now == Some(i);
                ink.bead(ui, &look.ink, pin.at, &(i + 1).to_string(), strength, hot, now);
            }
        }
    }

    /// What one can do with a pin, and its look while the mouse is on it.
    pub(super) fn pin(&mut self, ui: &mut Ui, cx: &mut Cx, map: &StoryMap, look: &Look, pin: &Pin) {
        let Pin { mark, at, radius, .. } = *pin;
        let target = self.target(mark);
        let rect = Rect::from_center_size(at, Vec2::splat(radius * 2.0));
        // While something waits to be pinned, the click belongs to the map.
        let waiting = matches!(self.hand, Some(Hand::Click(_)));
        let sense = if waiting { Sense::hover() } else { Sense::CLICK | Sense::DRAG };
        let r = ui.interact(rect.expand(1.0), Id::unique(("map-pin", map.id, target_key(target))), sense);
        let held = matches!(self.hand, Some(Hand::Drag { target: t, .. }) if t == target);
        let hot = held || r.hovered() || r.context_menu_opened();
        if hot || matches!(mark, Mark::Place(id) if cx.nav.sheet == Some(id)) {
            let mut ink = Ink::default();
            self.sign(&mut ink, ui, cx, look, pin, true);
            ink.paint(ui.painter());
        }
        r.widget_info(|| {
            let name = match mark {
                Mark::Place(id) => sheet_name(cx.book, id).to_owned(),
                Mark::Scene(i) => format!("{} {}", i + 1, scene_name(cx.book, self.stage.order[i])),
            };
            WidgetInfo::labeled(Role::Button, true, name)
        });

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
            return;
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
                let count = self.stage.guests.get(&id).map_or(0, Vec::len);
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
    pub(super) fn rest(&self, ui: &mut Ui, cx: &mut Cx, look: &Look, rest: &Rest) {
        let (t, Rest { at, all, hidden }) = (cx.theme, rest);
        let at = *at;
        let rect = Rect::from_center_size(at, Vec2::splat(SCENE * 2.0));
        let id = Id::unique(("map-rest", target_key(self.target(all[0]))));
        let r = ui.interact(rect, id, Sense::CLICK);
        let name = format!("{} {}", hidden.len(), tr("more scenes here"));
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
        if !r.hovered() && !Popup::is_id_open(ui.ctx(), Popup::default_response_id(&r)) {
            return;
        }
        let mut ink = Ink::default();
        rest.sign(&mut ink, ui, look, true);
        ink.paint(ui.painter());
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
    }

    /// What the mouse carries, if it is not on the map yet.
    pub(super) fn ghost(&self, ui: &Ui, cx: &Cx, look: &Look, target: PinTarget, at: Pos2) {
        let painter = ui.ctx().layer_painter(LayerId::new(Order::Tooltip, Id::unique("map-ghost")));
        let mut ink = Ink::default();
        let name = match target {
            PinTarget::Place(id) => {
                let color = cx.book.sheets.get(&id).map_or(look.ink.muted, |s| look.ink.tint(s.color));
                ink.medal(&painter, &look.ink, at, color, 1.0, true);
                sheet_name(cx.book, id)
            }
            PinTarget::Scene(id) => {
                painter.circle(at, SCENE, look.ink.page, Stroke::new(2.0, look.ink.accent));
                scene_name(cx.book, id)
            }
        };
        let name = widgets::line(ui, widgets::title(name, 15.0, look.ink.ink), 220.0);
        ink.write(&look.ink, at + vec2(-name.size().x / 2.0, PLACE + 3.0), name, 1.0);
        ink.paint(&painter);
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

impl Rest {
    pub fn sign(&self, ink: &mut Ink, ui: &Ui, look: &Look, hot: bool) {
        let now = look.now.is_some_and(|now| self.hidden.contains(&Mark::Scene(now)));
        ink.bead(ui, &look.ink, self.at, "…", 1.0, hot, now);
    }
}

impl Ink {
    /// The sign of a place: its colour with a light rim, like a sealed button.
    pub fn medal(&mut self, p: &Painter, ink: &Theme, at: Pos2, color: Color32, strength: f32, hot: bool) {
        const RADIUS: f32 = PLACE;
        let fade = |c: Color32| mix(ink.page, c, strength);
        let shade = Color32::from_black_alpha((60.0 * strength) as u8);
        let outline = Stroke::new(1.0, fade(ink.ink));
        self.shapes.extend([
            Shape::circle_filled(at + vec2(0.0, 1.5), RADIUS + 1.5, shade),
            epaint::CircleShape { center: at, radius: RADIUS, fill: fade(color), stroke: outline }.into(),
            Shape::circle_stroke(at, RADIUS - 1.6, Stroke::new(1.8, ink.page)),
        ]);
        let font = FontId::proportional(RADIUS * 0.98);
        let icon = p.layout_no_wrap(icons::LANDMARK.into(), font, ink.page);
        self.letters.push(Shape::galley(at - icon.size() / 2.0, icon, ink.page));
        if hot {
            self.shapes.push(Shape::circle_stroke(at, RADIUS + 3.0, Stroke::new(2.0, ink.accent)));
        }
    }
    /// The number of a scene on a small piece of paper.
    #[allow(clippy::too_many_arguments)]
    fn bead(&mut self, ui: &Ui, ink: &Theme, at: Pos2, number: &str, strength: f32, hot: bool, now: bool) {
        let (fill, text) = if now { (ink.accent, ink.page) } else { (ink.page, ink.ink) };
        let fade = |c: Color32| mix(ink.page, c, strength);
        let stroke = Stroke::new(if hot { 2.0 } else { 1.1 }, fade(if hot { ink.accent } else { ink.ink }));
        self.shapes.push(epaint::CircleShape { center: at, radius: SCENE, fill, stroke }.into());
        let size = if number.len() > 2 { 9.0 } else { 11.0 };
        let line = widgets::line(ui, widgets::text(number, size, 600.0, fade(text)), 40.0);
        self.letters.push(Shape::galley(at - line.size() / 2.0, line, text));
    }
    /// Writing on the picture, with a light edge around the letters.
    pub fn write(&mut self, ink: &Theme, at: Pos2, galley: Arc<Galley>, strength: f32) {
        let edge = ink.page.gamma_multiply(0.4 * strength);
        for i in 0..8 {
            let by = Vec2::angled(i as f32 * std::f32::consts::TAU / 8.0) * 1.7;
            self.letters.push(Shape::galley_with_override_text_color(at + by, galley.clone(), edge));
        }
        let color = mix(ink.page, ink.ink, 0.35 + 0.65 * strength);
        self.letters.push(Shape::galley_with_override_text_color(at, galley, color));
    }
}
