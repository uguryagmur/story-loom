//! The picture with everything on it.

use super::{
    Hand, MapView,
    ask::Asking,
    camera::{Camera, Share, on_screen, share},
    change,
    legend::journey_color,
    path::{self, Lanes, Leg, RIM},
    spots::{self, PLACE, Spot},
    walk::{self, Walk},
};
use crate::{
    cx::Cx,
    i18n::tr,
    icons,
    playback::Moment,
    theme::{Theme, ThemeKind, mix},
    widgets,
};
use eframe::egui::*;
use loom_core::{PinTarget, SheetId, StoryMap};
use std::collections::{BTreeSet, HashSet};

/// Seconds of one slow pulse, and how many there are after a scene came on.
const PULSE: f64 = 1.6;
const PULSES: f64 = 3.0;

/// What everything on the map needs to know in one frame.
pub struct Look {
    /// What one sees.
    pub view: Rect,
    /// Where the whole picture is.
    pub picture: Rect,
    /// Colours for drawing on the picture, which looks the same in every theme.
    pub ink: Theme,
    pub now: Option<usize>,
    pub follow: Option<SheetId>,
}

/// The longest side a texture needs to look sharp at this size on screen.
fn detail(ui: &Ui, size: Vec2) -> u32 {
    ((size.max_elem() * ui.ctx().pixels_per_point()) as u32).clamp(1024, 4096).next_power_of_two()
}

impl MapView {
    pub(super) fn canvas(&mut self, ui: &mut Ui, cx: &mut Cx, map: &StoryMap, moment: &Moment) {
        let t = cx.theme;
        let view = ui.max_rect();
        ui.set_clip_rect(view.intersect(ui.clip_rect()));
        let r = ui.interact(view, ui.scope_id().with("map"), Sense::CLICK | Sense::DRAG);
        r.widget_info(|| WidgetInfo::labeled(Role::Canvas, true, &map.name));
        if self.detail == 0 {
            self.detail = detail(ui, view.size());
        }
        let picture = cx.images.get(ui.ctx(), cx.book, map.image, self.detail);
        let image = picture.as_ref().map_or(vec2(3.0, 2.0), |p| p.resolution_vec2());
        self.navigate(ui, &r, view, image);

        let look = Look {
            view,
            picture: self.camera.picture(view, image),
            ink: Theme::of(ThemeKind::Parchment),
            now: moment.now,
            follow: cx.nav.playhead.follow.filter(|id| cx.book.sheets.contains_key(id)),
        };
        self.paint_picture(ui, &t, &look, picture.as_ref());
        let carried = self.carry(ui, cx, map, &look, &r);
        self.on_the_map(ui, cx, map, &look, image);
        if let Some((target, at)) = carried {
            self.ghost(ui, cx, &look, target, at);
        }
        self.overlays(ui, cx, &look, image);
        self.popover(ui, cx, map, look.picture);
        self.clicks(ui, cx, map, &look, &r);
    }

    fn navigate(&mut self, ui: &Ui, r: &Response, view: Rect, image: Vec2) {
        let before = self.camera;
        if r.dragged_by(PointerButton::Primary) || r.dragged_by(PointerButton::Middle) {
            self.camera.pan(view, image, r.drag_delta());
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        }
        if let Some(p) = ui.input(|i| i.pointer.hover_pos())
            && r.contains_pointer()
        {
            let (zoom, by) = ui.input(|i| (i.zoom_delta(), i.smooth_scroll_delta()));
            if zoom != 1.0 {
                self.camera.zoom(view, image, zoom, p);
            } else if by != Vec2::ZERO {
                self.camera.pan(view, image, by);
            }
        }
        if self.camera != before {
            self.goal = None;
        } else if let Some(goal) = self.goal {
            let next = self.camera.toward(&goal, ui.input(|i| i.stable_dt.min(0.05)));
            self.camera = next.unwrap_or(goal);
            self.goal = next.map(|_| goal);
            ui.ctx().request_repaint();
        }
        // A sharper picture once the zoom has come to rest.
        let still = self.camera.zoom == before.zoom;
        let wanted = detail(ui, self.camera.picture(view, image).size());
        if still && wanted != self.detail {
            self.detail = wanted;
            ui.ctx().request_repaint();
        }
    }

    fn paint_picture(&self, ui: &Ui, t: &Theme, look: &Look, picture: Option<&TextureHandle>) {
        let (p, rect) = (ui.painter(), look.picture);
        p.add(t.shadow(24).as_shape(rect, 3));
        match picture {
            Some(picture) => {
                let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
                // A little dimmer at night.
                let light = if t.dark() { mix(Color32::WHITE, t.bg, 0.16) } else { Color32::WHITE };
                p.image(picture.id(), rect, uv, light);
            }
            None => {
                p.rect_filled(rect, 3, look.ink.hover);
                let text =
                    tr("The picture of this map cannot be shown. You can replace it in the menu above.");
                let line =
                    widgets::text(format!("{}  {text}", icons::TRIANGLE_ALERT), 13.0, 450.0, look.ink.muted);
                let line = widgets::line(ui, line, rect.width() - 24.0);
                p.galley(rect.center() - line.size() / 2.0, line, look.ink.muted);
            }
        }
        p.rect_stroke(rect, 3, Stroke::new(1.0, mix(look.ink.line, look.ink.ink, 0.35)), StrokeKind::Outside);
    }

    /// Follows the mouse with what it carries. Returns what is to be drawn beside the map's pins.
    fn carry(
        &mut self,
        ui: &Ui,
        cx: &mut Cx,
        map: &StoryMap,
        look: &Look,
        r: &Response,
    ) -> Option<(PinTarget, Pos2)> {
        let hand = self.hand?;
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            (self.hand, self.staged) = (None, None);
            ui.ctx().request_repaint();
            return None;
        }
        let (mouse, down) = ui.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down()));
        let here = mouse.filter(|p| look.view.contains(*p));
        match hand {
            Hand::Click(target) => {
                if r.contains_pointer() {
                    ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
                }
                here.filter(|_| r.contains_pointer()).map(|p| (target, p))
            }
            Hand::Drag { target, grab, pinned } => {
                let at = here.map(|p| p + grab);
                if !down {
                    // The stage is worked out again even if nothing changes in the book.
                    (self.hand, self.staged) = (None, None);
                    if let Some(at) = at {
                        change::pin(cx, map.id, target, share(look.picture, at));
                    }
                    ui.ctx().request_repaint();
                }
                ui.ctx().set_cursor_icon(if at.is_some() {
                    CursorIcon::Grabbing
                } else {
                    CursorIcon::NoDrop
                });
                if pinned {
                    if let Some(at) = at {
                        self.stage.moved(target, share(look.picture, at));
                    }
                    return None;
                }
                mouse.map(|p| (target, p))
            }
        }
    }

    /// Clicks on the map itself.
    fn clicks(&mut self, ui: &Ui, cx: &mut Cx, map: &StoryMap, look: &Look, r: &Response) {
        let at = r.interact_pointer_pos().filter(|p| look.picture.contains(*p));
        if let (Some(Hand::Click(target)), Some(p), true) = (self.hand, at, r.clicked()) {
            self.hand = None;
            change::pin(cx, map.id, target, share(look.picture, p));
        } else if let Some(p) = at.filter(|_| r.double_clicked()) {
            self.asking = Some(Asking::NewPlace { at: share(look.picture, p), name: String::new() });
            ui.ctx().request_repaint();
        }
        Popup::context_menu(r).show(|ui| {
            let t = cx.theme;
            ui.set_min_width(200.0);
            ui.spacing_mut().item_spacing.y = 1.0;
            // Where the menu was opened, not where the mouse is now.
            let id = Id::unique("map-menu-at");
            if let Some(p) = r.interact_pointer_pos().filter(|_| r.secondary_clicked()) {
                ui.data_mut(|d| d.insert_temp(id, p));
            }
            if widgets::menu_item(ui, &t, icons::MAP_PIN, tr("New place here…"), None).clicked()
                && let Some(p) = ui.data(|d| d.get_temp::<Pos2>(id))
            {
                self.asking = Some(Asking::NewPlace { at: share(look.picture, p), name: String::new() });
            }
            if widgets::menu_item(ui, &t, icons::FOCUS, tr("Show the whole map"), None).clicked() {
                self.goal = Some(Camera::default());
            }
        });
    }

    // --- pins and journeys -----------------------------------------------------------------

    fn on_the_map(&mut self, ui: &mut Ui, cx: &mut Cx, map: &StoryMap, look: &Look, image: Vec2) {
        let time = ui.input(|i| i.time);
        if self.now.0 != look.now {
            self.now = (look.now, time);
        }
        let playhead = cx.nav.playhead;
        let part = if playhead.playing { walk::progress(time - playhead.since) } else { 0.0 };
        let story = self.stage.journey(look.follow).map_or(&[][..], |j| &j.stops);
        let walk = look.now.map(|now| Walk::at(story, &self.stage.at, now)).unwrap_or_default();
        let spot = walk.stop.and_then(|i| self.stage.at[i]);
        self.lines(ui, cx, look, part);

        let screen = |s: Share| on_screen(look.picture, s);
        let places: Vec<_> = self.stage.places.iter().map(|(id, at)| (*id, screen(*at))).collect();
        let scenes = self.stage.at.iter().zip(&self.stage.host).enumerate();
        let scenes: Vec<_> = scenes.filter_map(|(i, (at, host))| Some((i, screen((*at)?), *host))).collect();
        let near = look.view.expand(120.0);
        let mut spots: Vec<Spot> = spots::gather(&places, &scenes);
        spots.retain(|s| near.contains(s.at));

        let stop = spot.map(screen);
        if let Some(at) = stop {
            self.pulse(ui, look, at, time, playhead.playing);
        }
        let mut taken: Vec<Rect> = spots.iter().flat_map(|s| self.spot(ui, cx, map, look, s)).collect();
        let people = match (look.follow, walk.stop) {
            (Some(who), Some(_)) => vec![who],
            (None, Some(i)) => {
                cx.book.get(self.stage.order[i]).map(|n| walk::people(cx.book, n)).unwrap_or_default()
            }
            _ => vec![],
        };
        // The flag hangs below the pin the people stand on.
        let below = vec2(0.0, PLACE - 1.0);
        if let Some(at) = stop.filter(|_| !people.is_empty()) {
            taken.push(walk::marker_rect(at + below, people.len()));
        }
        self.names(ui, cx, look, &spots, taken);
        if let Some(at) = stop {
            let way = walk.leg.map(|leg| path::bow(at, screen(leg.to), 0));
            let on_the_way = way.and_then(|w| path::piece(&w, 0.0, path::length(&w) * part).last().copied());
            // On the way there is no pin to keep clear of.
            let below = below * (2.0 * part - 1.0).powi(2);
            walk::marker(ui, cx, &look.ink, on_the_way.unwrap_or(at) + below, &people);
        }
        self.card(ui, cx, look, &spots, stop);
        let next = walk.leg.filter(|_| part > 0.0).map(|l| l.to).or(spot);
        self.look_for(look, image, next.map(|s| (s, screen(s))));
        if playhead.playing || self.goal.is_some() {
            ui.ctx().request_repaint();
        }
    }

    /// The journeys up to the scene of the moment; `part` is how much of the next leg is done.
    fn lines(&self, ui: &Ui, cx: &Cx, look: &Look, part: f32) {
        let shown = match look.follow {
            Some(who) => BTreeSet::from([Some(who)]),
            None => self.chosen(),
        };
        let mut lanes = Lanes::default();
        let journeys = self.stage.journeys.iter().enumerate().filter(|(_, j)| shown.contains(&j.who));
        let edge = look.ink.page.gamma_multiply(0.7);
        let width = if look.follow.is_some() { 3.2 } else { 2.5 };
        let bow = |leg: &Leg, lane| {
            path::bow(on_screen(look.picture, leg.from), on_screen(look.picture, leg.to), lane)
        };
        for (n, journey) in journeys {
            let color = journey_color(cx, &look.ink, journey.who);
            let mut legs = path::legs(&journey.stops, &self.stage.at);
            let lane: Vec<usize> = legs.iter().map(|l| lanes.of(n, l)).collect();
            let next = look.now.and_then(|now| legs.iter().position(|l| l.until == now + 1));
            if let Some(i) = next.filter(|_| part > 0.0) {
                let way = bow(&legs[i], lane[i]);
                let way = path::piece(&way, RIM, path::length(&way) * part);
                path::paint(ui.painter(), &way, width, color, edge, false);
            }
            if let Some(now) = look.now {
                legs.truncate(legs.partition_point(|l| l.until <= now));
            }
            // A way that is taken twice is one line, as strong as the last time.
            let mut seen = HashSet::new();
            let last: Vec<(usize, &Leg)> = legs
                .iter()
                .enumerate()
                .rev()
                .filter(|(_, l)| seen.insert([l.from, l.to].map(|s| s.map(f32::to_bits))))
                .collect();
            for (i, leg) in last.into_iter().rev() {
                let age = if look.now.is_some() { legs.len() - 1 - i } else { 0 };
                let strength = (1.0 - age as f32 * 0.14).max(0.35);
                let way = bow(leg, lane[i]);
                let all = path::length(&way);
                let rim = RIM.min(all * 0.25);
                let way = path::piece(&way, rim, all - rim - 1.0);
                let [color, edge] = [color, edge].map(|c| c.gamma_multiply(strength));
                path::paint(ui.painter(), &way, width, color, edge, true);
            }
        }
    }

    /// A ring around the current stop that breathes for a while and then rests.
    fn pulse(&self, ui: &Ui, look: &Look, at: Pos2, time: f64, playing: bool) {
        let since = time - self.now.1;
        let accent = look.ink.accent;
        ui.painter().circle_filled(at, PLACE + 7.0, look.ink.page.gamma_multiply(0.75));
        ui.painter().circle_stroke(at, PLACE + 5.0, Stroke::new(2.2, accent));
        if playing || since < PULSE * PULSES {
            let part = (since / PULSE).fract() as f32;
            let ring = Stroke::new(2.5, accent.gamma_multiply(0.7 * (1.0 - part)));
            ui.painter().circle_stroke(at, PLACE + 5.0 + part * 16.0, ring);
            ui.ctx().request_repaint();
        }
    }
}
