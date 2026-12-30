//! The first screen: recent books, new book, open, import.

use crate::{cx::Command, i18n::tr, icons, prefs::Prefs, theme::Theme, widgets};
use eframe::egui::Ui;

pub fn ui(ui: &mut Ui, t: &Theme, prefs: &mut Prefs, commands: &mut Vec<Command>) {
    _ = (prefs, commands);
    widgets::empty(ui, t, icons::FEATHER, tr("StoryLoom"), tr("Start a new book or open one."), None);
}
