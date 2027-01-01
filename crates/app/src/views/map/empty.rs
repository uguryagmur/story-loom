//! The screen before there is a map: what it could look like, and the first step.

use super::{
    MapView, add_parchment,
    camera::on_screen,
    chart,
    layout::Ink,
    path::{self, RIM},
    spots::PLACE,
};
use crate::{
    cx::Cx,
    i18n::tr,
    icons,
    theme::{Theme, ThemeKind, mix},
    widgets,
};
use eframe::egui::*;
use loom_core::Water;

/// Width of the example as it is painted once; it is shown smaller.
const DETAIL: u32 = 1200;
impl MapView {
    pub(super) fn empty(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        let all = ui.max_rect();
        // Below the picture there has to be room for the words and the buttons.
        let high = (ui.available_height() - 290.0).clamp(0.0, 330.0);
        let size = vec2(high * 1.5, high);
        let top = ((ui.available_height() - 290.0 - high) * 0.4).max(16.0);
        ui.vertical_centered(|ui| {
            ui.add_space(top);
            if high > 110.0 {
                let (rect, r) = ui.allocate_exact_size(size, Sense::hover());
                r.widget_info(|| WidgetInfo::labeled(Role::Image, true, tr("An example of a map")));
                self.example(ui, &t, rect);
                ui.add_space(20.0);
            }
            ui.label(widgets::title(tr("No map yet"), 21.0, t.text));
            ui.scope(|ui| {
                ui.set_max_width(ui.available_width().min(440.0));
                let body =
                    tr("Add a picture of your world to see where each scene happens and who travels where: \
                     a drawn kingdom, a city plan or the floor of one house.");
                ui.label(widgets::text(body, 14.0, 400.0, t.muted));
            });
            ui.add_space(8.0);
            if widgets::primary(ui, &t, icons::PENCIL, tr("Draw a map")).clicked() {
                self.draw_new(cx, false);
            }
            if widgets::secondary(ui, &t, icons::IMAGE_PLUS, tr("Add a picture…")).clicked() {
                self.add_from_file(cx);
            }
            if widgets::quiet(ui, &t, icons::SCROLL, tr("Start with a blank parchment")).clicked() {
                add_parchment(cx, Water::AroundLand);
            }
        });
        self.drop_hint(ui, cx, all);
    }

    /// A small chart with a journey from pin to pin.
    fn example(&mut self, ui: &Ui, t: &Theme, rect: Rect) {
        let picture = self.example.get_or_insert_with(|| {
            ui.ctx().load_texture("example-map", chart::picture(DETAIL), TextureOptions::LINEAR)
        });
        let (p, paper) = (ui.painter(), Theme::of(ThemeKind::Parchment));
        p.add(t.shadow(24).as_shape(rect, 6));
        let light = if t.dark() { mix(Color32::WHITE, t.bg, 0.16) } else { Color32::WHITE };
        Image::new(&*picture).corner_radius(6).tint(light).paint_at(ui, rect);
        let stops = [
            (tr("Where it begins##on an example map"), [0.2, 0.265], 0),
            (tr("The harbour##on an example map"), [0.364, 0.585], 2),
            (tr("Lost at sea##on an example map"), [0.61, 0.735], 7),
            (tr("The last chapter##on an example map"), [0.705, 0.575], 4),
        ];
        let at = |spot| on_screen(rect, spot);
        let edge = paper.page.gamma_multiply(0.7);
        for pair in stops.windows(2) {
            let way = path::bow(at(pair[0].1), at(pair[1].1), 0);
            let way = path::piece(&way, RIM, path::length(&way) - RIM);
            path::paint(p, &way, 2.5, paper.accent, edge, true);
        }
        let mut ink = Ink::default();
        for (i, (name, pos, color)) in stops.into_iter().enumerate() {
            ink.medal(p, &paper, at(pos), paper.tint(loom_core::Rgb::nth(color)), 1.0, false);
            let name = widgets::line(ui, widgets::title(name, 14.0, paper.ink), 220.0);
            // The last name stands above its pin, away from the way that leads there.
            let below = if i == 3 { -PLACE - 4.0 - name.size().y } else { PLACE + 2.0 };
            let left = at(pos).x - name.size().x / 2.0;
            let left = left.min(rect.right() - 8.0 - name.size().x).max(rect.left() + 8.0);
            ink.write(&paper, pos2(left, at(pos).y + below), name, 1.0);
        }
        ink.paint(p);
    }
}
