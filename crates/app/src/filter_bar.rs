//! The row of filters above the board and the timeline.

use crate::cx::Cx;
use eframe::egui::Ui;
use loom_core::Filter;

/// Shows and changes `filter`: search text, labels, keywords, status, characters, places and
/// plotlines, "Clear", and the saved filters of the book, which can be added and removed here.
/// Which scenes match is `Filter::matches`.
pub fn ui(ui: &mut Ui, cx: &mut Cx, filter: &mut Filter) {
    _ = (ui, cx, filter);
}
