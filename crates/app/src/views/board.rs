//! All scenes at once: as cards on a board or as an outline table.

mod card;
mod cards;
mod cells;
mod columns;
mod desk;
mod fields;
mod headings;
mod layout;
mod outline;
mod pinned;

use crate::tree::{self, Row};
use crate::{cx::Cx, filter_bar, i18n::tr, icons, widgets};
use cards::{Cards, ColorBy, Size};
use desk::{Desk, NEW_CHAPTER, NEW_SCENE};
use eframe::egui::*;
use loom_core::{Filter, NodeKind};
use outline::Outline;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Mode {
    #[default]
    Cards,
    Outline,
}

#[derive(Default)]
pub struct BoardView {
    mode: Mode,
    filter: Filter,
    desk: Desk,
    cards: Cards,
    outline: Outline,
    /// The open book, to start afresh with another one.
    book: String,
}

impl BoardView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.book != cx.book.uid {
            *self = Self { book: cx.book.uid.clone(), ..Self::default() };
        }
        let t = cx.theme;
        if cx.book.outline().is_empty() {
            let head = tr("Nothing planned yet");
            let body = tr("Every scene is a card. Add a scene and move the cards until the story works.");
            let action = Some((icons::PLUS, tr("Add a chapter")));
            if widgets::empty(ui, &t, icons::LAYOUT_GRID, head, body, action) {
                self.desk.add_after(cx, None, NodeKind::Chapter);
            }
            return;
        }

        let bar = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(16, 8));
        let before = self.filter.clone();
        Panel::top("board-tools").resizable(false).frame(bar).show(ui, |ui| {
            self.tools(ui, cx);
            filter_bar::ui(ui, cx, &mut self.filter);
        });
        if self.filter != before {
            self.desk.fresh = None;
            self.desk.reveal = true;
        }

        let filtered = !self.filter.is_empty();
        let mut rows = tree::rows(cx.book);
        self.desk.follow(ui, cx, &rows);
        let revision = *cx.revision;
        self.desk.keys(ui, cx, &rows);
        self.desk.ask(ui.ctx(), cx);
        if *cx.revision != revision {
            rows = tree::rows(cx.book);
        }
        rows = self.matching(ui, cx, rows);
        let revision = *cx.revision;
        self.desk.move_keys(ui, cx, &rows);
        if *cx.revision != revision {
            rows = self.matching(ui, cx, tree::rows(cx.book));
        }
        CentralPanel::no_frame().frame(Frame::new().fill(t.bg)).show(ui, |ui| {
            if rows.is_empty() {
                let head = tr("No scene matches");
                let body = tr("The filter hides every scene. Clear it to see all of them again.");
                let action = Some((icons::X, tr("Show all scenes")));
                if widgets::empty(ui, &t, icons::FILTER, head, body, action) {
                    self.filter = Filter::default();
                }
                return;
            }
            match self.mode {
                Mode::Cards => self.cards.ui(ui, cx, &mut self.desk, &rows),
                Mode::Outline => self.outline.ui(ui, cx, &mut self.desk, &rows, filtered),
            }
        });
    }

    /// The rows the filter leaves.
    fn matching(&self, ui: &Ui, cx: &mut Cx, rows: Vec<Row>) -> Vec<Row> {
        if self.filter.is_empty() {
            return rows;
        }
        let matching = filter_bar::matching(ui.ctx(), cx, &self.filter);
        tree::matching(&rows, |r| {
            r.kind == NodeKind::Scene && (matching.contains(&r.id) || self.desk.keeps(r.id))
        })
    }

    fn tools(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        ui.horizontal(|ui| {
            let modes = [
                (Mode::Cards, icons::LAYOUT_GRID, tr("Cards##view of the board")),
                (Mode::Outline, icons::TABLE_2, tr("Outline##view of the board")),
            ];
            if widgets::segmented(ui, &t, &mut self.mode, &modes) {
                self.desk.reveal = true;
            }
            ui.add_space(4.0);
            match self.mode {
                Mode::Cards => {
                    let sizes = [
                        (Size::Small, "", tr("Small##size of the cards")),
                        (Size::Medium, "", tr("Medium##size of the cards")),
                        (Size::Large, "", tr("Large##size of the cards")),
                    ];
                    if widgets::segmented(ui, &t, &mut self.cards.size, &sizes) {
                        self.desk.reveal = true;
                    }
                    let wide = |label: &str| filter_bar::dropdown_width(ui, label, 290.0);
                    let room = ui.available_width() - wide(tr("Add##verb")) - 8.0;
                    let all = tr!("Colour by: {what}", what = self.cards.color.name());
                    // Only the icon rather than a word that is cut.
                    let labels = [all.as_str(), self.cards.color.name(), ""];
                    let label = labels.into_iter().find(|l| wide(l) <= room).unwrap_or("");
                    let width = wide(label);
                    let r = widgets::dropdown(ui, &t, icons::PALETTE, tr("Colour by"), label, width);
                    widgets::menu(&r, 180.0, |ui| {
                        for c in ColorBy::ALL {
                            let on = c == self.cards.color;
                            if widgets::menu_choice(ui, &t, c.icon(), c.name(), on).clicked() {
                                self.cards.color = c;
                            }
                        }
                    });
                }
                Mode::Outline => self.outline.columns.menu(ui, &t, cx.book.language),
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let add = widgets::primary(ui, &t, icons::PLUS, tr("Add##verb"));
                widgets::menu(&add, 210.0, |ui| {
                    for (kind, icon, name, keys) in [
                        (NodeKind::Scene, icons::FILE_PLUS, tr("New scene"), Some(NEW_SCENE)),
                        (NodeKind::Chapter, icons::BOOKMARK, tr("New chapter"), Some(NEW_CHAPTER)),
                        (NodeKind::Part, icons::LAYERS, tr("New part"), None),
                    ] {
                        if widgets::menu_item(ui, &t, icon, name, keys).clicked() {
                            self.desk.add_after(cx, cx.nav.node, kind);
                        }
                    }
                    widgets::menu_line(ui, &t);
                    let name = tr("New book in this series");
                    if widgets::menu_item(ui, &t, icons::BOOK_PLUS, name, None).clicked() {
                        self.desk.add_after(cx, cx.nav.node, NodeKind::Volume);
                    }
                });
            });
        });
    }
}
