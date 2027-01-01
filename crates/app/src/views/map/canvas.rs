//! The picture with everything on it.

use super::{
    Hand, MapView,
    ask::Asking,
    camera::{Camera, share},
    change,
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

/// What everything on the map needs to know in one frame.
pub struct Look {
    /// What one sees.
    pub view: Rect,
    /// Where the whole picture is.
    pub picture: Rect,
    /// Colours for drawing on the picture, which looks the same in every theme.
    pub ink: Theme,
    pub now: Option<usize>,
    /// What was shown until now, while the screen moves away from it.
    pub before: Option<usize>,
    pub follow: Option<SheetId>,
    /// How much of the way to the current scene is done, 1 when they are there.
    pub part: f32,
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
        let before = self.camera.picture(view, image);
        self.desk_press(ui, cx, map, before, &r);
        self.navigate(ui, &r, view, image);

        let look = Look {
            view,
            picture: self.camera.picture(view, image),
            ink: Theme::of(ThemeKind::Parchment),
            now: moment.now,
            before: moment.before,
            follow: cx.nav.playhead.follow.filter(|id| cx.book.sheets.contains_key(id)),
            // Back to an earlier scene there is no way to go.
            part: if moment.before < moment.now { moment.part } else { 1.0 },
        };
        self.paint_picture(ui, &t, &look, picture.as_ref());
        self.sea(ui, cx, map, &look);
        self.drawings(ui, cx, map, &look);
        let carried = self.carry(ui, cx, map, &look, &r);
        ui.scope(|ui| {
            // While she draws, the pins are only there to see.
            if self.desk.on {
                ui.disable();
            }
            self.on_the_map(ui, cx, map, &look, image);
        });
        if let Some((target, at)) = carried {
            self.ghost(ui, cx, &look, target, at);
        }
        self.overlays(ui, cx, &look, image);
        if self.desk.on {
            return self.desk_tools(ui, cx, map, &look, &r);
        }
        self.popover(ui, cx, map, look.picture);
        self.clicks(ui, cx, map, &look, &r);
    }

    fn navigate(&mut self, ui: &Ui, r: &Response, view: Rect, image: Vec2) {
        let before = self.camera;
        if (r.dragged_by(PointerButton::Primary) && !self.desk.holds()) || r.dragged_by(PointerButton::Middle)
        {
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
                        self.layout = None;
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
}
