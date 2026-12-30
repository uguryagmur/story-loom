//! Chart of the characters and their ties, which change over the story.

use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::Ui;

#[derive(Default)]
pub struct RelationsView {}

impl RelationsView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        widgets::empty(
            ui,
            &cx.theme,
            icons::WAYPOINTS,
            tr("Nobody here yet"),
            tr("Add characters and draw who is tied to whom."),
            None,
        );
    }
}
