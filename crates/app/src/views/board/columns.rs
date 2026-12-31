//! The columns of the outline: which ones are shown, and how wide they are.

use super::fields::{Field, Set};
use crate::{
    filter_bar::dropdown_width,
    i18n::{count, tr},
    icons,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use loom_core::{Language, Status};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Column {
    Text(Field),
    Status,
    Set(Set),
    Words,
}
pub const TITLE: Column = Column::Text(Field::Title);

impl Column {
    pub fn name(self, language: Language) -> &'static str {
        match self {
            Column::Text(Field::Title) => tr("Title##of a book, chapter or scene"),
            Column::Text(Field::Synopsis) => tr("Synopsis"),
            Column::Text(Field::When) => tr("Date in the story"),
            Column::Text(Field::Goal) => tr("Goal##words to reach"),
            Column::Status => tr("Status##of a scene"),
            Column::Set(set) => set.name(),
            Column::Words if language.counts_characters() => tr("Characters##length of a text"),
            Column::Words => tr("Words##number of words"),
        }
    }
    /// Parts and chapters have only some of them.
    pub fn only_scenes(self) -> bool {
        match self {
            Column::Text(field) => field == Field::When,
            Column::Set(set) => set != Set::Labels,
            Column::Status | Column::Words => false,
        }
    }
    pub fn numeric(self) -> bool {
        self == Column::Words
    }
}

const ALL: [(Column, f32); 11] = [
    (TITLE, 236.0),
    (Column::Text(Field::Synopsis), 260.0),
    (Column::Status, 116.0),
    (Column::Set(Set::Pov), 124.0),
    (Column::Set(Set::Characters), 178.0),
    (Column::Set(Set::Place), 138.0),
    (Column::Set(Set::Plotlines), 178.0),
    (Column::Set(Set::Labels), 128.0),
    (Column::Text(Field::When), 128.0),
    (Column::Words, 72.0),
    (Column::Text(Field::Goal), 128.0),
];
const LEAST: f32 = 56.0;
const MOST: f32 = 720.0;

#[derive(Clone, Copy)]
struct Entry {
    column: Column,
    width: f32,
    shown: bool,
}
pub struct Columns(Vec<Entry>);

impl Default for Columns {
    fn default() -> Self {
        Self(ALL.map(|(column, width)| Entry { column, width, shown: true }).to_vec())
    }
}

/// A column on screen, `left` counted from the start of the table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub column: Column,
    pub left: f32,
    pub width: f32,
}

impl Columns {
    pub fn places(&self) -> Vec<Place> {
        let mut left = 0.0;
        let shown = self.0.iter().filter(|e| e.shown);
        shown
            .map(|e| {
                let place = Place { column: e.column, left, width: e.width };
                left += e.width;
                place
            })
            .collect()
    }
    pub fn resize(&mut self, column: Column, by: f32) {
        if let Some(e) = self.0.iter_mut().find(|e| e.column == column) {
            e.width = (e.width + by).clamp(LEAST, MOST);
        }
    }
    pub fn usual_width(&mut self, column: Column) {
        let usual = ALL.iter().find(|c| c.0 == column).map(|c| c.1);
        if let (Some(e), Some(w)) = (self.0.iter_mut().find(|e| e.column == column), usual) {
            e.width = w;
        }
    }

    /// Makes those in their usual width wide enough for their heading and for every status.
    pub fn fit(&mut self, ui: &Ui, language: Language) {
        let wide = |s: &str, size, weight| {
            widgets::line(ui, widgets::text(s, size, weight, Color32::PLACEHOLDER), f32::INFINITY).size().x
        };
        for e in &mut self.0 {
            let usual = ALL.iter().find(|c| c.0 == e.column).map_or(0.0, |c| c.1);
            if e.width != usual {
                continue;
            }
            let mut least = wide(e.column.name(language), 12.0, 600.0) + 24.0;
            if e.column == Column::Status {
                let names = Status::ALL.map(|s| wide(widgets::status_name(s), 12.5, 500.0));
                least = names.into_iter().fold(least, |a, b| a.max(b + 40.0));
            }
            e.width = usual.max(least.ceil());
        }
    }

    /// The button that opens the list of columns.
    pub fn menu(&mut self, ui: &mut Ui, t: &Theme, language: Language) {
        let hidden = self.0.iter().filter(|e| !e.shown).count();
        let label = match hidden {
            0 => tr("Columns").into(),
            n => count!(n, "Columns ({n} hidden)", "Columns ({n} hidden)"),
        };
        let width = dropdown_width(ui, &label, 290.0);
        let r = widgets::dropdown(ui, t, icons::COLUMNS_2, tr("Columns"), &label, width);
        let menu = Popup::menu(&r).close_behavior(PopupCloseBehavior::CloseOnClickOutside).gap(4.0);
        menu.show(|ui| self.list(ui, t, language));
    }
    /// The inside of the menu: a click hides or shows a column. The title always stays.
    pub fn list(&mut self, ui: &mut Ui, t: &Theme, language: Language) {
        ui.set_min_width(200.0);
        ui.spacing_mut().item_spacing.y = 1.0;
        for e in self.0.iter_mut().filter(|e| e.column != TITLE) {
            let icon = if e.shown { icons::SQUARE_CHECK } else { icons::SQUARE };
            if widgets::menu_item(ui, t, icon, e.column.name(language), None).clicked() {
                e.shown = !e.shown;
            }
        }
        widgets::menu_line(ui, t);
        if widgets::menu_item(ui, t, icons::ROTATE_CCW, tr("Show all in the usual width"), None).clicked() {
            *self = Self::default();
            ui.close();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_columns_leave_no_gap_and_widths_have_limits() {
        let mut c = Columns::default();
        c.0[1].shown = false;
        c.resize(TITLE, 10_000.0);
        let p = c.places();
        assert_eq!((p.len(), p[0].width, p[1].column, p[1].left), (10, MOST, Column::Status, MOST));
        c.resize(TITLE, -10_000.0);
        assert_eq!(c.places()[0].width, LEAST);
        c.usual_width(TITLE);
        assert_eq!(c.places()[0].width, ALL[0].1);
    }
}
