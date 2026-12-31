//! What floats above the map: hints, the card of the scene and the zoom buttons.

use super::{
    MapView,
    camera::{Camera, Share},
    canvas::Look,
    scene_name, sheet_name,
    spots::{SCENE, Spot},
    target_name, walk,
};
use crate::{
    cx::Cx,
    i18n::tr,
    icons,
    theme::{Theme, serif},
    views::publish::books::spine,
    widgets,
};
use eframe::egui::*;

/// Space between the edge of the map and what floats above it.
const GAP: f32 = 12.0;

fn plate(ui: &Ui, t: &Theme, rect: Rect) {
    ui.painter().add(t.shadow(16).as_shape(rect, 12));
    ui.painter().rect(rect, 12, t.raised, Stroke::new(1.0, t.line), StrokeKind::Inside);
}
/// Keeps clicks and drags from reaching the map below.
fn shield(ui: &Ui, name: &str, rect: Rect) -> Response {
    ui.interact(rect, ui.scope_id().with(name), Sense::CLICK | Sense::DRAG)
}

impl MapView {
    pub(super) fn overlays(&mut self, ui: &mut Ui, cx: &Cx, look: &Look, image: Vec2) {
        self.banner(ui, cx, look);
        self.zoom_buttons(ui, cx, look, image);
        self.drop_hint(ui, cx, look.view);
    }

    fn zoom_buttons(&mut self, ui: &mut Ui, cx: &Cx, look: &Look, image: Vec2) {
        let t = cx.theme;
        let size = vec2(38.0, 98.0);
        let rect = Rect::from_min_size(look.view.max - size - Vec2::splat(GAP), size);
        shield(ui, "zoom-shield", rect);
        plate(ui, &t, rect);
        let mut goal = None;
        ui.scope_builder(UiBuilder::new().id_salt("zoom").max_rect(rect.shrink(4.0)), |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (icon, name, factor) in
                [(icons::ZOOM_IN, tr("Zoom in"), 1.5), (icons::ZOOM_OUT, tr("Zoom out"), 1.0 / 1.5)]
            {
                if widgets::icon_button(ui, &t, icon, name, false).clicked() {
                    let mut c = self.goal.unwrap_or(self.camera);
                    c.zoom(look.view, image, factor, look.view.center());
                    goal = Some(c);
                }
            }
            if widgets::icon_button(ui, &t, icons::FOCUS, tr("Show the whole map"), false).clicked() {
                goal = Some(Camera::default());
            }
        });
        self.goal = goal.or(self.goal);
    }

    /// What to do next, while there is something to say.
    fn banner(&self, ui: &Ui, cx: &Cx, look: &Look) {
        let t = cx.theme;
        let text = match self.hand {
            Some(super::Hand::Click(target)) => format!(
                "{} “{}”. {}",
                tr("Click the map to pin"),
                target_name(cx.book, target),
                tr("Escape cancels.")
            ),
            None if self.stage.places.is_empty() && self.stage.at.iter().all(Option::is_none) => {
                tr("Double-click the map to add a place.").into()
            }
            _ => return,
        };
        let line = widgets::line(ui, widgets::text(text, 13.0, 500.0, t.raised), look.view.width() - 80.0);
        let size = line.size() + vec2(28.0, 16.0);
        let rect = Rect::from_center_size(look.view.center_top() + vec2(0.0, GAP + size.y / 2.0), size);
        ui.painter().add(t.shadow(16).as_shape(rect, 10));
        ui.painter().rect_filled(rect, 10, t.text);
        ui.painter().galley(rect.min + vec2(14.0, 8.0), line, t.raised);
    }

    /// Shown while a file is held over the window.
    pub(super) fn drop_hint(&self, ui: &Ui, cx: &Cx, view: Rect) {
        if ui.input(|i| i.raw.hovered_files.is_empty()) {
            return;
        }
        let t = cx.theme;
        let rect = view.shrink(GAP);
        ui.painter().rect(
            rect,
            14,
            t.raised.gamma_multiply(0.9),
            Stroke::new(2.0, t.accent),
            StrokeKind::Inside,
        );
        let text = tr("Let go to add the picture as a new map");
        let font = FontId::new(20.0, serif());
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, font, t.text);
    }

    // --- the scene of the moment -----------------------------------------------------------

    /// Title and synopsis of the scene the playhead stands on, in the corner where it covers the
    /// fewest `spots` and not the current `stop`.
    pub(super) fn card(&self, ui: &Ui, cx: &Cx, look: &Look, spots: &[Spot], stop: Option<Pos2>) {
        let t = cx.theme;
        let Some((i, id)) = look.now.and_then(|i| Some((i, *self.stage.order.get(i)?))) else { return };
        let Some(scene) = cx.book.get(id) else { return };
        let small = look.view.height() < 460.0;
        let width = if small { 230.0 } else { 270.0 };
        let inner = width - 28.0;
        let block = |s: &str, font: FontId, color: Color32, rows: usize| {
            let mut job = text::LayoutJob::simple(s.to_owned(), font, color, inner);
            job.wrap.max_rows = rows;
            ui.painter().layout_job(job)
        };
        let quiet = |s: &str| block(s, FontId::proportional(12.0), t.muted, 1);

        let place = scene.place.map(|p| sheet_name(cx.book, p));
        let facts = [Some(scene.when.as_str()), place];
        let facts: Vec<&str> = facts.into_iter().flatten().filter(|s| !s.is_empty()).collect();
        let people = walk::people(cx.book, scene);
        let names: Vec<&str> = people.iter().map(|p| sheet_name(cx.book, *p)).collect();

        let mut lines = vec![(0.0, block(scene_name(cx.book, id), FontId::new(17.0, serif()), t.text, 2))];
        if !facts.is_empty() {
            lines.push((3.0, quiet(&facts.join(" · "))));
        }
        if !scene.synopsis.is_empty() {
            lines.push((
                8.0,
                block(&scene.synopsis, FontId::proportional(13.0), t.text, if small { 2 } else { 4 }),
            ));
        }
        if !names.is_empty() {
            lines.push((8.0, quiet(&names.join(", "))));
        }
        let away = look.follow.filter(|f| !people.contains(f));
        let note = match (self.stage.at[i], away) {
            (None, _) => Some(tr("This scene has no spot on this map.").to_owned()),
            (_, Some(f)) => Some(format!("{} {}", sheet_name(cx.book, f), tr("is not in this scene."))),
            _ => None,
        };
        if let Some(note) = &note {
            lines.push((8.0, block(note, FontId::proportional(12.0), t.accent, 2)));
        }

        const TOP: f32 = 34.0;
        let height = TOP + lines.iter().map(|(gap, g)| gap + g.size().y).sum::<f32>() + 14.0;
        // Judged by a usual height, so that the card stays where it is from scene to scene.
        let usual = if small { 140.0 } else { 180.0 };
        let (view, right) = (look.view.shrink(GAP), look.view.right() - GAP - 38.0 - GAP - width);
        let corner = |x: f32, low: bool, height: f32| {
            let y = if low { view.bottom() - height } else { view.top() };
            Rect::from_min_size(pos2(x, y), vec2(width, height))
        };
        let covers = |(x, low): &(f32, bool)| {
            let r = corner(*x, *low, usual).expand(16.0);
            let under = spots.iter().filter(|s| r.contains(s.at)).count();
            if stop.is_some_and(|s| r.expand(30.0).contains(s)) { usize::MAX } else { under }
        };
        let corners = [(view.left(), true), (view.left(), false), (right, true), (right, false)];
        let (x, low) = corners.into_iter().min_by_key(covers).unwrap_or(corners[0]);
        let rect = corner(x, low, height);
        let r = shield(ui, "scene-card", rect);
        let spoken = lines.iter().map(|(_, g)| g.job.text.as_str()).collect::<Vec<_>>().join("\n");
        r.widget_info(|| WidgetInfo::labeled(Role::Note, true, &spoken));
        plate(ui, &t, rect);

        let top = rect.min + vec2(14.0, 18.0);
        let of = format!("{} {} {} {}", tr("Scene"), i + 1, tr("of"), self.stage.order.len());
        let (x, of) = match self.stage.line.book_at(i) {
            Some(book) => {
                let x = spine(ui, ui.painter(), &t, top.x, top.y + 2.0, book) + 7.0;
                (x, book.name.clone())
            }
            None => {
                ui.painter().circle_filled(top + vec2(SCENE / 2.0, 2.0), 4.0, t.accent);
                (top.x + 14.0, of)
            }
        };
        let of = widgets::line(ui, widgets::text(of, 11.5, 600.0, t.muted), rect.right() - 14.0 - x);
        widgets::paint_line(ui, x, top.y + 2.0, of);
        let mut y = rect.top() + TOP;
        for (gap, g) in lines {
            y += gap;
            let height = g.size().y;
            ui.painter().galley(pos2(rect.left() + 14.0, y), g, t.text);
            y += height;
        }
    }

    /// Brings a stop into view when it becomes the current one.
    pub(super) fn look_for(&mut self, look: &Look, image: Vec2, stop: Option<(Share, Pos2)>) {
        let spot = stop.map(|s| s.0);
        if self.looked == spot {
            return;
        }
        self.looked = spot;
        if let Some((spot, at)) = stop
            && !look.view.shrink(56.0).contains(at)
        {
            let mut goal = Camera { center: spot, zoom: self.camera.zoom };
            goal.settle(look.view, image);
            self.goal = Some(goal);
        }
    }
}
