//! The side panel with everything about what is selected.

use super::{LoomView, card};
use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::*;
use loom_core::story::Story;

impl LoomView {
    pub(super) fn panel(&mut self, ui: &mut Ui, cx: &mut Cx, story: &Story) {
        let t = cx.theme;
        let Some(target) = self.selected else { return };
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::icon_button(ui, &t, icons::X, tr("Close"), false).clicked() {
                self.selected = None;
            }
        });
        card::show(ui, cx, story, target);
    }
}
