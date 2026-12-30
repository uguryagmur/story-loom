//! Binder, editor and inspector.

use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::Ui;

#[derive(Default)]
pub struct WriteView {}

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
