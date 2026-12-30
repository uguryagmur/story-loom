//! Binder, editor and inspector.

use crate::{cx::Cx, editor::Editor, i18n::tr, icons, widgets};
use eframe::egui::Ui;

#[derive(Default)]
pub struct WriteView {
    /// The main editor; the app asks it for the cursor when undoing.
    pub editor: Editor,
}

impl WriteView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        widgets::empty(
            ui,
            &cx.theme,
            icons::PEN_LINE,
            tr("Pick a scene"),
            tr("Choose a scene on the left and start writing."),
            None,
        );
    }
}
