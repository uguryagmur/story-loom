//! Find and replace in the whole book: a panel on the right, so that the page stays visible.

use crate::{cx::Cx, editor::Editor};
use eframe::egui::Ui;

#[derive(Default)]
pub struct Find {}

impl Find {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) -> bool {
        _ = (ui, cx, editor);
        false
    }
}
