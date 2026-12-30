//! Pages around the story, preview and export.

use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::Ui;

#[derive(Default)]
pub struct PublishView {}

impl PublishView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        widgets::empty(
            ui,
            &cx.theme,
            icons::BOOK_UP,
            tr("Almost a book"),
            tr("Choose a format to export your book."),
            None,
        );
    }
}
