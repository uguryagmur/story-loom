//! Goals and writing history.

use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::Ui;

#[derive(Default)]
pub struct ProgressView {}

impl ProgressView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        widgets::empty(
            ui,
            &cx.theme,
            icons::TARGET,
            tr("No goal yet"),
            tr("Set a goal and see your progress."),
            None,
        );
    }
}
