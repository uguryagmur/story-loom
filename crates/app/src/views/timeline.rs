//! The story in lanes, as it happens or as it is read.

use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::Ui;

#[derive(Default)]
pub struct TimelineView {}

impl TimelineView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        widgets::empty(
            ui,
            &cx.theme,
            icons::CHART_GANTT,
            tr("No scenes yet"),
            tr("Scenes appear here in lanes for characters, plotlines and places."),
            None,
        );
    }
}
