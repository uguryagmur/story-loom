//! Corkboard and outline table.

use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::Ui;

#[derive(Default)]
pub struct BoardView {}

impl BoardView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        widgets::empty(
            ui,
            &cx.theme,
            icons::LAYOUT_GRID,
            tr("Nothing planned yet"),
            tr("Every scene is a card. Add a scene and move the cards until the story works."),
            None,
        );
    }
}
