//! Characters, places and notes.

use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::Ui;

#[derive(Default)]
pub struct WorldView {}

impl WorldView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        widgets::empty(
            ui,
            &cx.theme,
            icons::USERS,
            tr("Nobody lives here yet"),
            tr("Add the people and places of your story."),
            None,
        );
    }
}
