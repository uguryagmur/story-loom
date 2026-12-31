//! The form for a new book or a series.

use crate::{
    app::{Answer, Fresh, names},
    dialogs::{self, buttons, password::NewPassword, question},
    i18n::{tr, tr_in},
    icons,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use loom_core::{Book, Language, Structure, lang, templates};
use std::path::PathBuf;

pub struct NewBook {
    series: bool,
    series_title: String,
    title: String,
    author: String,
    language: Language,
    /// Place in the list of story structures.
    structure: Option<usize>,
    protect: bool,
    password: NewPassword,
    pub folder: PathBuf,
    import: bool,
    /// A manuscript dropped on the window, to import after the book is made.
    pub file: Option<PathBuf>,
    pub error: Option<String>,
    opened: bool,
}

impl NewBook {
    pub fn new(author: &str, language: Language, folder: PathBuf, import: bool) -> Self {
        Self {
            series: false,
            series_title: String::new(),
            title: String::new(),
            author: author.into(),
            language,
            structure: None,
            protect: false,
            password: NewPassword::default(),
            folder,
            import,
            file: None,
            error: None,
            opened: false,
        }
    }

    /// Starts the book from this manuscript. Its name stands for a title that is not there yet.
    pub fn take_file(&mut self, path: PathBuf) {
        if self.title.trim().is_empty() {
            self.title = lang::stem(&path);
        }
        (self.import, self.file) = (true, Some(path));
    }

    pub fn ui(&mut self, ctx: &Context, t: &Theme, waiting: bool) -> Answer {
        let mut answer = Answer::Stay;
        let shown = question(ctx, "new-book", widgets::DIALOG, |ui| {
            let (head, body) = if self.file.is_some() {
                (
                    tr("A new book from your manuscript"),
                    tr(
                        "First the book, then you see what comes from the file. The file itself is not changed.",
                    ),
                )
            } else if self.import {
                (
                    tr("A new book from your manuscript"),
                    tr("First the book, then you choose the Word file. The file itself is not changed."),
                )
            } else {
                (tr("A new book"), tr("Everything here can be changed later."))
            };
            // Beside the short title there is room for the choice, so that small windows show more.
            let changed = if self.import {
                ui.label(widgets::title(head, 22.0, t.text));
                false
            } else {
                ui.horizontal(|ui| {
                    ui.label(widgets::title(head, 22.0, t.text));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| self.kind(ui, t, waiting)).inner
                })
                .inner
            };
            ui.label(widgets::text(body, 13.5, 400.0, t.muted));
            if let Some(file) = &self.file {
                let name = file.file_name().unwrap_or(file.as_os_str()).to_string_lossy();
                let line = widgets::text(format!("{}  {name}", icons::FILE_TEXT), 13.0, 550.0, t.text);
                ui.add(Label::new(line).truncate());
            }
            ui.add_enabled_ui(!waiting, |ui| self.fields(ui, t, changed, &mut answer));
            if let Some(error) = &self.error {
                ui.add_space(4.0);
                ui.label(widgets::text(error, 13.0, 500.0, t.danger));
            }
            let ready = !waiting && (!self.protect || self.password.ready());
            let enter = ready && ui.input(|i| i.key_pressed(Key::Enter)) && !Popup::is_any_open(ctx);
            buttons(ui, |ui| {
                let label = match (&self.file, self.import, self.series) {
                    (Some(_), ..) => tr("Create and import"),
                    (None, true, _) => tr("Create and choose the file…"),
                    (None, false, true) => tr("Create series"),
                    (None, false, false) => tr("Create book"),
                };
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

    /// One book or a series. Returns whether that was changed.
    fn kind(&mut self, ui: &mut Ui, t: &Theme, waiting: bool) -> bool {
        let mut kinds =
            [(false, icons::BOOK_OPEN, tr("One book")), (true, icons::LIBRARY_BIG, tr("A series"))];
        if ui.layout().prefer_right_to_left() {
            kinds.reverse();
        }
        ui.add_enabled_ui(!waiting, |ui| widgets::segmented(ui, t, &mut self.series, &kinds)).inner
    }

    fn fields(&mut self, ui: &mut Ui, t: &Theme, mut changed: bool, answer: &mut Answer) {
        ui.spacing_mut().item_spacing.y = 5.0;
        if self.import {
            ui.add_space(4.0);
            changed = self.kind(ui, t, false);
        }
        let fresh = !std::mem::replace(&mut self.opened, true) || changed;
        let hint = tr("A working title is enough");
        let first = if self.series {
            ui.columns(2, |ui| {
                let names = [tr("Name of the series"), tr("Title of the first book")];
                for (ui, name) in ui.iter_mut().zip(names) {
                    // A column would spread a long name over its whole width.
                    ui.with_layout(Layout::top_down(Align::Min), |ui| widgets::section(ui, t, name));
                }
                let series = widgets::field(&mut ui[0], names[0], hint, &mut self.series_title);
                widgets::field(&mut ui[1], names[1], hint, &mut self.title);
                series
            })
        } else {
            widgets::section(ui, t, tr("Title##of a book, chapter or scene"));
            widgets::field(ui, tr("Title##of a book, chapter or scene"), hint, &mut self.title)
        };
        if fresh {
            first.request_focus();
        }
        widgets::section(ui, t, tr("Author##of a book"));
        widgets::field(ui, tr("Author##of a book"), tr("Your name or pen name"), &mut self.author);
        widgets::section(ui, t, tr("Language of the book"));
        widgets::language_menu(ui, t, &mut self.language);
        if !self.import {
            widgets::section(ui, t, tr("Story structure"));
            self.structures(ui, t);
        }
        widgets::switch(ui, t, tr("Protect with a password"), &mut self.protect);
        if self.protect {
            self.password.ui(ui, t);
        }
        widgets::section(ui, t, tr("Saved in##heading above the folder of a new book"));
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let change = tr("Change the folder");
                if widgets::quiet_named(ui, t, "", tr("Change…##the folder"), change, None).clicked() {
                    *answer = Answer::Folder;
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let path = names::free_path(&self.folder, &self.file_name());
                    let line = format!("{}  {}", icons::FOLDER, dialogs::file(&path));
                    ui.add(Label::new(widgets::text(line, 13.0, 450.0, t.muted)).truncate())
                        .on_hover_text(path.display().to_string());
                });
            });
        });
    }

    fn structures(&mut self, ui: &mut Ui, t: &Theme) {
        let all = templates::structures(|text| tr_in(self.language, text));
        let none = tr("None, I follow the story##instead of a structure such as “Three acts”");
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
        if let Some(chosen) = pick.and_then(|i| all.get(i)) {
            beats(ui, t, chosen);
        }
    }

    fn file_name(&self) -> String {
        let series = self.series_title.trim();
        names::safe_name(if self.series && !series.is_empty() { series } else { &self.title })
    }

    fn fresh(&mut self) -> Fresh {
        let mut book = Book::new(self.title.trim(), self.author.trim(), self.language);
        if self.series {
            book.title = self.series_title.trim().into();
        }
        if let Some(i) = self.structure.filter(|_| !self.import) {
            book.structure = templates::structures(|text| tr_in(self.language, text)).into_iter().nth(i);
        }
        let password = self.protect.then(|| self.password.take());
        Fresh { book, folder: self.folder.clone(), password, import: self.import && self.file.is_none() }
    }
}

/// The turning points of a structure on the line of the story, so that a name like "Fifteen
/// beats" says something.
fn beats(ui: &mut Ui, t: &Theme, structure: &Structure) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    let p = ui.painter();
    let line = rect.shrink2(vec2(8.0, 0.0));
    let y = rect.top() + 12.0;
    p.hline(line.x_range(), y, Stroke::new(1.5, t.line));
    let pointer = ui.input(|i| i.pointer.hover_pos()).filter(|q| rect.contains(*q));
    let x_of = |at: f32| line.left() + at.clamp(0.0, 1.0) * line.width();
    let near = pointer.and_then(|q| {
        let far = |at: f32| (x_of(at) - q.x).abs();
        structure.beats.iter().min_by(|a, b| far(a.at).total_cmp(&far(b.at)))
    });
    for beat in &structure.beats {
        let on = near.is_some_and(|n| std::ptr::eq(n, beat));
        p.circle(pos2(x_of(beat.at), y), if on { 5.5 } else { 4.0 }, t.accent, Stroke::new(2.0, t.raised));
    }
    let words = match near {
        Some(beat) => beat.name.clone(),
        None => structure.beats.iter().map(|b| b.name.as_str()).collect::<Vec<_>>().join("  ·  "),
    };
    let words = widgets::line(ui, widgets::text(words, 12.0, 450.0, t.muted), rect.width());
    let x = near.map_or(rect.left(), |b| x_of(b.at) - words.size().x / 2.0);
    let x = x.min(rect.right() - words.size().x).max(rect.left());
    widgets::paint_line(ui, x, rect.top() + 31.0, words);
}
