//! The books to show, the layers to show, order and zoom.

use super::{LoomView, layers::color_of};
use crate::{cx::Cx, i18n::tr, icons, theme::Theme, tree, widgets};
use eframe::egui::*;
use loom_core::moment::Order;

impl LoomView {
    pub(super) fn toolbar(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, &t, icons::ZOOM_IN, tr("Zoom in"), false).clicked() {
                    self.zoom(1.6);
                }
                if widgets::icon_button(ui, &t, icons::MAXIMIZE, tr("Show everything"), false).clicked() {
                    self.show_all();
                }
                if widgets::icon_button(ui, &t, icons::ZOOM_OUT, tr("Zoom out"), false).clicked() {
                    self.zoom(1.0 / 1.6);
                }
                let by_length = cx.prefs.loom.by_length;
                let hint = tr("Show long scenes wider");
                if widgets::icon_button(ui, &t, icons::RULER, hint, by_length).clicked() {
                    cx.prefs.loom.by_length = !by_length;
                }
                let orders = [(Order::Reading, "", tr("As read")), (Order::Story, "", tr("As it happens"))];
                widgets::segmented(ui, &t, &mut cx.nav.playhead.order, &orders);
                self.layers(ui, cx);
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| self.books(ui, cx));
            });
        });
        ui.add_space(6.0);
    }

    fn layers(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        let button = widgets::dropdown(ui, &t, icons::LAYERS, tr("Layers"), tr("Layers"), 100.0);
        Popup::menu(&button).close_behavior(PopupCloseBehavior::CloseOnClickOutside).gap(4.0).show(|ui| {
            ui.set_min_width(200.0);
            for row in self.rows.iter().skip(1) {
                let about = row.layer.about();
                let on = !cx.prefs.loom.hidden.contains(about.id);
                let r = widgets::menu_choice(ui, &t, about.icon, about.name, on);
                if r.on_hover_text(about.hint).clicked() {
                    if on {
                        cx.prefs.loom.hidden.insert(about.id.into());
                    } else {
                        cx.prefs.loom.hidden.remove(about.id);
                    }
                }
            }
        });
    }

    /// One switch for every book of the series. With Cmd, a click shows only this one.
    fn books(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if !cx.book.is_series() {
            return;
        }
        let t = cx.theme;
        ScrollArea::horizontal().id_salt("loom-books").show(ui, |ui| {
            for (i, volume) in cx.book.volumes().iter().enumerate() {
                let on = !self.hidden.contains(volume);
                let name = tree::name(cx.book, *volume, Some(i + 1));
                let r = book_switch(ui, &t, &name, t.tint(color_of(cx.book, *volume)), on)
                    .on_hover_text(tr("Click to show or hide. Double-click to see only this book."));
                if r.double_clicked() {
                    self.hidden = cx.book.volumes().iter().copied().filter(|v| v != volume).collect();
                } else if r.clicked() {
                    if on {
                        self.hidden.insert(*volume)
                    } else {
                        self.hidden.remove(volume)
                    };
                }
            }
        });
    }
}

fn book_switch(ui: &mut Ui, t: &Theme, name: &str, color: Color32, on: bool) -> Response {
    let ink = if on { t.text } else { t.muted };
    let line = widgets::line(ui, widgets::text(name, 12.5, 600.0, ink), 170.0);
    let (rect, r) = ui.allocate_exact_size(vec2(line.size().x + 34.0, 28.0), Sense::click());
    let fill = if r.hovered() {
        t.hover
    } else if on {
        t.raised
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect(
        rect,
        14.0,
        fill,
        Stroke::new(1.0, if on { color } else { t.line }),
        StrokeKind::Inside,
    );
    let dot = pos2(rect.left() + 14.0, rect.center().y);
    if on {
        ui.painter().circle_filled(dot, 4.5, color);
    } else {
        ui.painter().circle_stroke(dot, 4.0, Stroke::new(1.5, t.faint));
    }
    widgets::paint_line(ui, rect.left() + 24.0, rect.center().y, line);
    r.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, on, name));
    r
}
