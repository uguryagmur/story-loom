//! The form for a new book.

use crate::{
    app::{Answer, Fresh, names},
    dialogs::{buttons, password::NewPassword, question, settings::LANGUAGES},
    i18n::tr,
    icons,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use loom_core::{Book, Language, templates};
use std::path::PathBuf;

pub struct NewBook {
    title: String,
    author: String,
    language: Language,
    /// Place in the list of story structures.
    structure: Option<usize>,
    protect: bool,
    password: NewPassword,
    pub folder: PathBuf,
    import: bool,
    pub error: Option<String>,
    opened: bool,
}

impl NewBook {
    pub fn new(author: &str, language: Language, folder: PathBuf, import: bool) -> Self {
        Self {
            title: String::new(),
            author: author.into(),
            language,
            structure: None,
            protect: false,
            password: NewPassword::default(),
            folder,
            import,
            error: None,
            opened: false,
        }
    }

    pub fn ui(&mut self, ctx: &Context, t: &Theme, waiting: bool) -> Answer {
        let mut answer = Answer::Stay;
        let shown = question(ctx, "new-book", 480.0, |ui| {
            let (head, body) = if self.import {
                (
                    tr("A new book from your manuscript"),
                    tr("First the book, then you choose the Word file. The file itself is not changed."),
                )
            } else {
                (tr("A new book"), tr("Everything here can be changed later."))
            };
            ui.label(widgets::title(head, 22.0, t.text));
            ui.label(widgets::text(body, 13.5, 400.0, t.muted));
            ui.add_enabled_ui(!waiting, |ui| self.fields(ui, t, &mut answer));
            if let Some(error) = &self.error {
                ui.add_space(4.0);
                ui.label(widgets::text(error, 13.0, 500.0, t.danger));
            }
            let ready = !waiting && (!self.protect || self.password.ready());
            let enter = ready && ui.input(|i| i.key_pressed(Key::Enter)) && !Popup::is_any_open(ctx);
            buttons(ui, |ui| {
                let label = if self.import { tr("Create and choose the file…") } else { tr("Create book") };
                let r = ui.add_enabled_ui(ready, |ui| widgets::primary(ui, t, icons::FEATHER, label));
                if r.inner.clicked() || enter {
                    self.error = None;
                    answer = Answer::Create(Box::new(self.fresh()));
                }
                if widgets::secondary(ui, t, "", tr("Cancel")).clicked() {
                    answer = Answer::Close;
                }
                if waiting {
                    ui.add(Spinner::new().size(16.0).color(t.accent));
                }
            });
        });
        if shown.is_none() { Answer::Close } else { answer }
    }

    fn fields(&mut self, ui: &mut Ui, t: &Theme, answer: &mut Answer) {
        ui.spacing_mut().item_spacing.y = 6.0;
        widgets::section(ui, t, tr("Title"));
        let title = widgets::field(ui, tr("Title"), tr("A working title is enough"), &mut self.title);
        if !std::mem::replace(&mut self.opened, true) {
            title.request_focus();
        }
        widgets::section(ui, t, tr("Author"));
        widgets::field(ui, tr("Author"), tr("Your name or pen name"), &mut self.author);
        widgets::section(ui, t, tr("Language of the book"));
        widgets::segmented(ui, t, &mut self.language, &LANGUAGES);
        if !self.import {
            widgets::section(ui, t, tr("Story structure"));
            self.structures(ui, t);
        }
        ui.add_space(6.0);
        widgets::switch(ui, t, tr("Protect with a password"), &mut self.protect);
        if self.protect {
            self.password.ui(ui, t);
        }
        widgets::section(ui, t, tr("Saved in"));
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let change = format!("{} {}", tr("Change"), tr("the folder"));
                if widgets::quiet_named(ui, t, "", tr("Change…"), &change, None).clicked() {
                    *answer = Answer::Folder;
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let path = names::free_path(&self.folder, &names::safe_name(&self.title));
                    let line = format!("{}  {}", icons::FOLDER, names::spoken(&path));
                    ui.add(Label::new(widgets::text(line, 13.0, 450.0, t.muted)).truncate())
                        .on_hover_text(path.display().to_string());
                });
            });
        });
    }

    fn structures(&mut self, ui: &mut Ui, t: &Theme) {
        let all = templates::structures(self.language);
        let none = tr("None, I follow the story");
        let now = self.structure.and_then(|i| all.get(i)).map_or(none, |s| &s.name);
        let r = widgets::dropdown(ui, t, icons::MILESTONE, tr("Story structure"), now, ui.available_width());
        ui.painter().rect_stroke(r.rect, 8.0, Stroke::new(1.0, t.line), StrokeKind::Inside);
        let mut pick = self.structure;
        widgets::menu(&r, 300.0, |ui| {
            if widgets::menu_choice(ui, t, icons::FEATHER, none, pick.is_none()).clicked() {
                pick = None;
            }
            for (i, s) in all.iter().enumerate() {
                if widgets::menu_choice(ui, t, icons::MILESTONE, &s.name, pick == Some(i)).clicked() {
                    pick = Some(i);
                }
            }
        });
        self.structure = pick;
    }

    fn fresh(&mut self) -> Fresh {
        let mut book = Book::new(self.title.trim(), self.author.trim(), self.language);
        if let Some(i) = self.structure.filter(|_| !self.import) {
            book.structure = templates::structures(self.language).into_iter().nth(i);
        }
        let password = self.protect.then(|| self.password.take());
        Fresh { book, folder: self.folder.clone(), password, import: self.import }
    }
}
