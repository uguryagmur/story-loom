//! Brings a Word, Markdown or text manuscript, or an Excel workbook, into the open book.
//!
//! First a file, then what was found in it, then what was added. Several manuscripts at once
//! become several books of the series. The book changes only at the
//! last step, and as one step for undo.

mod manuscript;
mod read;
mod several;
mod table;

use crate::app::editorial::ENDING;
use crate::{
    cx::{Command, Cx, View},
    i18n::{count, tr},
    icons,
    theme::Theme,
    views::{publish::job::Job, write::volume::length},
    widgets,
};
use eframe::egui::{Layout as Flow, *};
use loom_core::{Language, NodeId, SheetId, cast};
use manuscript::Plan;
pub use read::ENDINGS;
use read::Found;
use several::{Read, Several};
use std::path::PathBuf;
use table::Tables;

/// Height of the row with the buttons.
const FOOTER: f32 = 46.0;

pub struct Import {
    /// Asks for files. Tests answer it themselves.
    pub choose: Box<dyn FnMut() -> Vec<PathBuf>>,
    step: Step,
    /// Names of the chosen files.
    file: String,
    /// The copy of an editor was chosen, which has a dialog of its own.
    edited: Option<PathBuf>,
}

enum Step {
    /// With the reason why the last file could not be read.
    Choose(Option<String>),
    Reading(Job<Vec<Read>>),
    Manuscript(Box<Plan>),
    Several(Several),
    Tables(Box<Tables>),
    Done(Added),
}

/// What an import has added or would add.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Added {
    /// New books of the series.
    pub books: usize,
    pub parts: usize,
    pub chapters: usize,
    pub scenes: usize,
    pub words: usize,
    pub characters: usize,
    pub places: usize,
    pub notes: usize,
    pub plotlines: usize,
    /// Sheets and scenes that were there already and know more now.
    pub completed: usize,
    pub first_node: Option<NodeId>,
    pub first_sheet: Option<SheetId>,
}

impl Added {
    /// "24 characters", "61 scenes" and so on, without what is not there.
    /// With `plot` the scenes come from a table and have no text yet.
    fn list(&self, language: Language, plot: bool) -> Vec<(&'static str, String)> {
        let scenes = match plot {
            true => count!(self.scenes, "{n} scene for the plot", "{n} scenes for the plot"),
            false => count!(self.scenes, "{n} scene", "{n} scenes"),
        };
        let people = count!(
            self.characters,
            "{n} character##person in the story",
            "{n} characters##people in the story"
        );
        let all = [
            (icons::LIBRARY, self.books, count!(self.books, "{n} book", "{n} books")),
            (icons::LAYERS, self.parts, count!(self.parts, "{n} part##of a book", "{n} parts##of a book")),
            (icons::BOOKMARK, self.chapters, count!(self.chapters, "{n} chapter", "{n} chapters")),
            (icons::USERS, self.characters, people),
            (icons::MAP_PIN, self.places, count!(self.places, "{n} place", "{n} places")),
            (icons::STICKY_NOTE, self.notes, count!(self.notes, "{n} note", "{n} notes")),
            (icons::FILE_TEXT, self.scenes, scenes),
            (icons::WAYPOINTS, self.plotlines, count!(self.plotlines, "{n} plotline", "{n} plotlines")),
            (icons::PEN_LINE, self.words, length(language, self.words)),
        ];
        all.into_iter().filter(|a| a.1 > 0).map(|(icon, _, line)| (icon, line)).collect()
    }
}

impl Default for Import {
    fn default() -> Self {
        Self { choose: Box::new(ask_files), step: Step::Choose(None), file: String::new(), edited: None }
    }
}

fn ask_files() -> Vec<PathBuf> {
    let dialog = rfd::FileDialog::new().set_title(tr("Choose one or more files to import"));
    let endings = [&ENDINGS[..], &[ENDING]].concat();
    dialog.add_filter(tr("Manuscripts and tables"), &endings).pick_files().unwrap_or_default()
}

impl Import {
    pub fn ui(&mut self, ctx: &Context, cx: &mut Cx) -> bool {
        self.receive(ctx, cx);
        if let Some(path) = self.edited.take() {
            cx.commands.push(Command::BringIn(Some(path)));
            return false;
        }
        let width = match &self.step {
            Step::Manuscript(_) | Step::Several(_) => widgets::WIDE_DIALOG,
            Step::Tables(_) => 940.0,
            _ => widgets::DIALOG,
        };
        let height = (ctx.content_rect().height() - 90.0).min(620.0);
        let mut escape = ctx.input(|i| i.key_pressed(Key::Escape));
        if escape
            && let Step::Manuscript(plan) = &mut self.step
            && plan.escape()
        {
            ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            escape = false;
        }
        // A click beside the window must not throw away what she has set right in the preview.
        let holds = !escape && !matches!(self.step, Step::Choose(_) | Step::Done(_));
        widgets::dialog(ctx, "import", width, |ui| self.step(ui, cx, height)).unwrap_or(holds)
    }

    pub fn read(&mut self, ctx: &Context, paths: Vec<PathBuf>) {
        let is_edited = |p: &&PathBuf| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(ENDING));
        self.edited = paths.iter().find(is_edited).cloned();
        if self.edited.is_some() {
            return ctx.request_repaint();
        }
        let names: Vec<String> = paths
            .iter()
            .map(|p| p.file_name().unwrap_or(p.as_os_str()).to_string_lossy().into_owned())
            .collect();
        if names.is_empty() {
            return;
        }
        self.file = names.join(", ");
        let read = move || names.into_iter().zip(&paths).map(|(name, p)| (name, read::read(p))).collect();
        self.step = Step::Reading(Job::start(ctx, read));
    }

    /// Dropped files and results of the reading thread.
    fn receive(&mut self, ctx: &Context, cx: &mut Cx) {
        let dropped = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_owned()).collect());
        self.read(ctx, dropped);
        if let Step::Reading(job) = &self.step
            && let Some(result) = job.poll()
        {
            self.step = match result {
                Ok(mut read) if read.len() == 1 => match read.remove(0).1 {
                    Ok(Found::Manuscript(plan)) => Step::Manuscript(plan),
                    Ok(Found::Tables(tables)) => Step::Tables(tables),
                    Err(why) => Step::Choose(Some(why)),
                },
                Ok(read) => match Several::new(read, cx.book.language) {
                    Ok(several) => Step::Several(several),
                    Err(why) => Step::Choose(Some(why)),
                },
                Err(_) => {
                    Step::Choose(Some(tr("This file has something in it that nobody expected.").into()))
                }
            };
        }
        if let Step::Tables(tables) = &mut self.step {
            tables.count(ctx, cx);
        }
    }

    /// Returns whether the dialog stays open.
    fn step(&mut self, ui: &mut Ui, cx: &mut Cx, height: f32) -> bool {
        let t = cx.theme;
        let top = ui.cursor().top();
        let head = match self.step {
            Step::Choose(_) | Step::Reading(_) => tr("Import##heading of a dialog"),
            Step::Manuscript(_) | Step::Tables(_) | Step::Several(_) => tr("This is what was found"),
            Step::Done(Added { books: 0, .. }) => tr("It is in your book"),
            Step::Done(Added { books: 1, .. }) => tr("The new book is in your series"),
            Step::Done(_) => tr("The new books are in your series"),
        };
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(widgets::title(head, 22.0, t.text));
            let below = match self.step {
                Step::Choose(_) => tr("Bring in what you have already written. Your file stays as it is."),
                _ => &self.file,
            };
            ui.add(Label::new(widgets::text(below, 13.0, 400.0, t.muted)).truncate());
        });
        ui.add_space(6.0);
        let rest = height - (ui.cursor().top() - top);
        let next = match &mut self.step {
            Step::Choose(why) => {
                let (chosen, stays) = choose(ui, &t, &self.file, why.as_deref());
                if chosen {
                    let paths = (self.choose)();
                    self.read(ui.ctx(), paths);
                }
                return stays;
            }
            Step::Reading(_) => {
                let mut stays = true;
                ui.vertical_centered(|ui| {
                    ui.add_space(60.0);
                    ui.add(Spinner::new().size(30.0).color(t.accent));
                    ui.add_space(6.0);
                    ui.label(widgets::text(
                        tr("Looking for chapters, scenes and tables…"),
                        13.5,
                        450.0,
                        t.muted,
                    ));
                    ui.add_space(60.0);
                });
                footer(ui, |ui| stays = !widgets::secondary(ui, &t, "", tr("Cancel")).clicked());
                return stays;
            }
            Step::Manuscript(plan) => match plan.ui(ui, cx, rest) {
                Some(true) => Step::Done(plan.apply(cx)),
                Some(false) => Step::Choose(None),
                None => return true,
            },
            Step::Several(several) => match several.ui(ui, cx, rest) {
                Some(true) => Step::Done(several.apply(cx)),
                Some(false) => Step::Choose(None),
                None => return true,
            },
            Step::Tables(tables) => match tables.ui(ui, cx, rest) {
                Some(true) => match tables.apply(cx) {
                    Some(added) => Step::Done(added),
                    None => return true,
                },
                Some(false) => Step::Choose(None),
                None => return true,
            },
            Step::Done(added) => return done(ui, cx, added),
        };
        self.step = next;
        ui.ctx().request_repaint();
        true
    }
}

/// The buttons at the bottom, from right to left.
fn footer(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), FOOTER),
        Flow::right_to_left(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            add(ui);
        },
    );
}

/// The main button of a step. Return presses it as long as nothing else has the keyboard.
fn main_button(ui: &mut Ui, t: &Theme, icon: &str, label: &str) -> Response {
    let r = widgets::primary(ui, t, icon, label);
    if r.enabled() && ui.memory(|m| m.focused().is_none()) {
        r.request_focus();
    }
    r
}

/// Returns whether she wants to choose a file, and whether the dialog stays open.
fn choose(ui: &mut Ui, t: &Theme, file: &str, why: Option<&str>) -> (bool, bool) {
    if let Some(why) = why {
        let frame = Frame::new().fill(t.hover).corner_radius(10).inner_margin(Margin::symmetric(14, 12));
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.label(widgets::text(icons::CIRCLE_ALERT, 18.0, 400.0, t.danger));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let head = tr!("“{file}” could not be read", file = file);
                    ui.add(Label::new(widgets::text(head, 13.5, 600.0, t.text)).truncate());
                    ui.add(Label::new(widgets::text(why, 13.0, 400.0, t.muted)).wrap());
                });
            });
        });
        ui.add_space(4.0);
    }
    let over = ui.input(|i| !i.raw.hovered_files.is_empty());
    let (zone, _) = ui.allocate_exact_size(vec2(ui.available_width(), 170.0), Sense::hover());
    ui.painter().rect_filled(zone, 12.0, if over { t.selection } else { t.panel });
    let line = Stroke::new(if over { 2.0 } else { 1.2 }, if over { t.accent } else { t.faint });
    let r = zone.shrink(1.0);
    let corners = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    ui.painter().extend(Shape::dashed_line(&corners, line, 5.0, 5.0));
    let font = FontId::proportional(32.0);
    let at = zone.center_top() + vec2(0.0, 42.0);
    ui.painter().text(at, Align2::CENTER_CENTER, icons::FILE_UP, font, t.accent);
    let mut chosen = false;
    let mut inside = ui.new_child(UiBuilder::new().max_rect(zone.with_min_y(zone.top() + 70.0)));
    inside.vertical_centered(|ui| {
        let words = if over { tr("Let go to read it") } else { tr("Drop a file here, or") };
        ui.label(widgets::text(words, 13.5, 450.0, t.muted));
        ui.add_space(2.0);
        chosen = main_button(ui, t, icons::FOLDER_OPEN, tr("Choose a file…")).clicked();
    });
    ui.add_space(8.0);
    ui.columns(2, |ui| {
        let body = tr("Word, Markdown, Fountain or text. Chapters and scenes are found for you. Choose several files, and each becomes a book of a series.");
        kind(&mut ui[0], t, icons::FILE_TEXT, tr("A manuscript"), body);
        let body = tr("Excel. Tables become characters, places and scenes for the plot.");
        kind(&mut ui[1], t, icons::FILE_SPREADSHEET, tr("Notes and plot"), body);
    });
    let body = tr(
        "The copy you made for an editor (.loomedit). What was changed in it waits in your text until you accept or reject it.",
    );
    kind(ui, t, icons::LOCK, tr("The changes of your editor"), body);
    let mut stays = true;
    footer(ui, |ui| stays = !widgets::secondary(ui, t, "", tr("Cancel")).clicked());
    (chosen, stays)
}

fn kind(ui: &mut Ui, t: &Theme, icon: &str, head: &str, body: &str) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        ui.label(widgets::text(icon, 20.0, 400.0, t.accent));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(widgets::text(head, 13.5, 600.0, t.text));
            ui.add(Label::new(widgets::text(body, 12.5, 400.0, t.muted)).wrap());
        });
    });
}

/// What was added and the way there. Returns whether the dialog stays open.
fn done(ui: &mut Ui, cx: &mut Cx, added: &Added) -> bool {
    let t = cx.theme;
    let frame = Frame::new().fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(10);
    frame.inner_margin(16).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 10.0;
        let mut lines = added.list(cx.book.language, false);
        if added.completed > 0 {
            let more = count!(added.completed, "{n} entry was completed", "{n} entries were completed");
            lines.push((icons::CIRCLE_CHECK, more));
        }
        for (icon, line) in lines {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                ui.label(widgets::text(icon, 16.0, 400.0, t.accent));
                ui.label(widgets::text(line, 14.0, 500.0, t.text));
            });
        }
    });
    let hint = tr("If something is not right, one undo takes the whole import back.");
    ui.label(widgets::text(hint, 12.5, 400.0, t.muted));
    let mut stays = true;
    if added.words > 0 && (cast::finds_new(cx.book.language) || !cx.book.sheets.is_empty()) {
        let find = tr("Find characters and places in the text");
        if widgets::quiet(ui, &t, icons::WAND_SPARKLES, find).clicked() {
            cx.commands.push(Command::Names);
            stays = false;
        }
    }
    footer(ui, |ui| {
        let manuscript = added.words > 0 || (added.scenes == 0 && added.chapters > 0);
        if let Some(id) = added.first_node.filter(|_| manuscript) {
            if main_button(ui, &t, icons::PEN_LINE, tr("Go to the text")).clicked() {
                cx.commands.push(Command::Write(id));
                stays = false;
            }
        } else {
            let look =
                if added.characters > 0 { tr("Look at the characters") } else { tr("Look at the sheets") };
            if let Some(id) = added.first_sheet
                && main_button(ui, &t, icons::USERS, look).clicked()
            {
                cx.commands.push(Command::OpenSheet(id));
                stays = false;
            }
            if let Some(id) = added.first_node {
                let sheets = added.first_sheet.is_some();
                let button = if sheets { widgets::secondary } else { main_button };
                if button(ui, &t, icons::CHART_GANTT, tr("See the plot")).clicked() {
                    (cx.nav.node, cx.nav.view) = (Some(id), View::Timeline);
                    stays = false;
                }
            }
        }
        if widgets::secondary(ui, &t, "", tr("Close")).clicked() {
            stays = false;
        }
        ui.with_layout(Flow::left_to_right(Align::Center), |ui| {
            if widgets::quiet(ui, &t, icons::UNDO_2, tr("Take it back")).clicked() {
                cx.commands.push(Command::Undo);
                stays = false;
            }
        });
    });
    stays
}
