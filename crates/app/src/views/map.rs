//! The author's own map with scenes pinned to it.

use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::Ui;

#[derive(Default)]
pub struct MapView {}

impl MapView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        widgets::empty(
            ui,
            &cx.theme,
            icons::MAP,
            tr("No map yet"),
            tr("Add a picture of your world: a drawn kingdom, a city plan or the floor of one house."),
            None,
        );
    }
}
