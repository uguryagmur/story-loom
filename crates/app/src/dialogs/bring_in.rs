//! Brings back what an editor has changed in a copy of the book: its password, then what came of
//! it. The book changes in one step for undo.

use super::{
    buttons, file_line,
    password::{Secret, secret_field},
    question,
};
use crate::{
    app::explain,
    clock,
    cx::{Command, Cx},
    i18n::{count, tr},
    icons,
    theme::Theme,
    views::publish::job::Job,
    widgets,
};
use eframe::egui::*;
use loom_core::{
    Book, Brought, NotBrought,
    store::{self, StoreError},
};
use std::path::PathBuf;

pub struct BringIn {
    path: PathBuf,
    step: Step,
}

enum Step {
    /// Not begun. Whether the file has a password is seen by reading it.
    New,
    Reading(Job<Result<Book, StoreError>>),
    Password(Typed),
    Done {
        brought: Brought,
        editor: String,
    },
    /// Heading and text, and whether older changes have to be decided first.
    Failed {
        head: String,
        body: String,
        waiting: bool,
    },
}

#[derive(Default)]
struct Typed {
    value: Secret,
    show: bool,
    wrong: bool,
    opened: bool,
}

fn failed(head: &str, body: impl Into<String>) -> Step {
    Step::Failed { head: head.into(), body: body.into(), waiting: false }
}

impl BringIn {
    pub fn new(path: PathBuf) -> Self {
        Self { path, step: Step::New }
    }

    fn read(&mut self, ctx: &Context, password: Option<Secret>) {
        let path = self.path.clone();
        let work = move || store::read(&path, password.as_ref().map(Secret::as_str));
        self.step = Step::Reading(Job::start(ctx, work));
    }

    fn receive(&mut self, ctx: &Context, cx: &mut Cx) {
        if matches!(self.step, Step::New) {
            self.read(ctx, None);
        }
        let Step::Reading(job) = &self.step else { return };
        let Some(result) = job.poll() else { return };
        self.step = match result {
            Ok(Ok(copy)) => take(cx, &copy),
            Ok(Err(StoreError::NeedsPassword)) => Step::Password(Typed::default()),
            Ok(Err(StoreError::WrongPassword)) => Step::Password(Typed { wrong: true, ..Typed::default() }),
            Ok(Err(StoreError::NotABook)) => no_copy(),
            Ok(Err(StoreError::Damaged(_))) => failed(
                tr("This file is damaged"),
                tr("It did not arrive whole, or something has changed it. Ask your editor to send it again."),
            ),
            Ok(Err(e)) => {
                let (head, body) = explain(&e);
                failed(&head, body)
            }
            Err(_) => failed(
                tr("The file could not be read"),
                tr("Something went wrong inside the program. Your book is safe."),
            ),
        };
        ctx.request_repaint();
    }

    /// Returns whether the dialog stays open.
    pub fn ui(&mut self, ctx: &Context, cx: &mut Cx) -> bool {
        self.receive(ctx, cx);
        let t = cx.theme;
        let mut stays = true;
        let mut password = None;
        let shown = question(ctx, "bring-in", 480.0, |ui| match &mut self.step {
            Step::New | Step::Reading(_) => {
                ui.label(widgets::title(tr("The changes of your editor"), 20.0, t.text));
                ui.horizontal(|ui| {
                    ui.add(Spinner::new().size(18.0).color(t.accent));
                    ui.label(widgets::text(tr("Reading the copy…"), 13.5, 450.0, t.muted));
                });
                buttons(ui, |ui| stays = !widgets::secondary(ui, &t, "", tr("Cancel")).clicked());
            }
            Step::Password(typed) => {
                ui.label(widgets::title(tr("The changes of your editor"), 20.0, t.text));
                let body = tr("Type the password you gave your editor for this copy.");
                ui.label(widgets::text(body, 13.5, 400.0, t.muted));
                file_line(ui, icons::LOCK, &self.path, |s| widgets::text(s, 12.5, 500.0, t.text));
                (password, stays) = ask(ui, &t, typed);
            }
            Step::Done { brought, editor } => stays = done(ui, cx, brought, editor),
            Step::Failed { head, body, waiting } => {
                ui.label(widgets::title(&*head, 20.0, t.text));
                ui.label(widgets::text(&*body, 13.5, 400.0, t.muted));
                if !*waiting {
                    file_line(ui, icons::FILE_TEXT, &self.path, |s| widgets::text(s, 12.5, 500.0, t.text));
                }
                buttons(ui, |ui| {
                    let (icon, label, command) = match waiting {
                        true => (icons::LIST, tr("Look at the changes"), Command::Changes),
                        false => (icons::FOLDER_OPEN, tr("Choose another file…"), Command::BringIn(None)),
                    };
                    if widgets::primary(ui, &t, icon, label).clicked() {
                        cx.commands.push(command);
                        stays = false;
                    }
                    stays &= !widgets::secondary(ui, &t, "", tr("Cancel")).clicked();
                });
            }
        });
        if password.is_some() {
            self.read(ctx, password);
        }
        stays && shown.is_some()
    }
}

fn no_copy() -> Step {
    failed(
        tr("This is not a copy for an editor"),
        tr(
            "Choose the file that you have made for your editor and got back. Its name ends in “.loomedit”. A Word document with changes comes in with Import.",
        ),
    )
}

/// Puts the changes into the book. Nothing is in the history if nothing came of it.
fn take(cx: &mut Cx, copy: &Book) -> Step {
    let mut book = cx.book.clone();
    match book.bring_in(copy, &clock::now()) {
        Ok(brought) => {
            let same = |id| book.get(id).map(|n| &n.text) == cx.book.get(id).map(|n| &n.text);
            if !book.scenes().into_iter().all(same) {
                // Apart from the words typed just before.
                cx.history.end_run();
                cx.edit("bring in changes", |b| *b = book);
            }
            let editor = copy.editorial.as_ref().map_or_else(String::new, |e| e.editor.clone());
            Step::Done { brought, editor }
        }
        Err(NotBrought::NoCopy) => no_copy(),
        Err(NotBrought::OtherBook) => failed(
            tr("This copy belongs to another book"),
            tr(
                "It was not made from the book that is open now. Open the book it was made from, and bring the copy in there.",
            ),
        ),
        Err(NotBrought::Waiting(editor)) => Step::Failed {
            head: tr("Other changes are still waiting").into(),
            body: tr!(
                "You have not decided all changes by {editor} from another copy. Accept or reject them first, then bring in this one.",
                editor = editor
            ),
            waiting: true,
        },
    }
}

/// The password, if she has typed one, and whether the dialog stays.
fn ask(ui: &mut Ui, t: &Theme, typed: &mut Typed) -> (Option<Secret>, bool) {
    ui.add_space(4.0);
    let field = secret_field(ui, t, tr("Password"), tr("Password"), &mut typed.value, &mut typed.show);
    if !std::mem::replace(&mut typed.opened, true) {
        field.request_focus();
    }
    if typed.wrong && typed.value.is_empty() {
        let hint = tr(
            "That was not the right password. It is the one of this copy, not of your book. Look at capital letters and the keyboard language, then try again.",
        );
        ui.label(widgets::text(hint, 13.0, 500.0, t.danger));
    }
    let enter = ui.input(|i| i.key_pressed(Key::Enter));
    let (mut password, mut stays) = (None, true);
    buttons(ui, |ui| {
        let ready = !typed.value.is_empty();
        let bring = |ui: &mut Ui| widgets::primary(ui, t, icons::DOWNLOAD, tr("Bring in the changes"));
        let clicked = ui.add_enabled_ui(ready, bring).inner.clicked();
        if ready && (clicked || enter) {
            password = Some(std::mem::take(&mut typed.value));
        }
        stays = !widgets::secondary(ui, t, "", tr("Cancel")).clicked();
    });
    (password, stays)
}

fn done(ui: &mut Ui, cx: &mut Cx, brought: &Brought, editor: &str) -> bool {
    let t = cx.theme;
    let Brought { scenes, changes, comments, lost } = brought;
    let nothing = *changes == 0 && *comments == 0 && lost.is_empty();
    let head = match nothing {
        true => tr("Nothing was changed in this copy"),
        false => tr("The changes are in your book"),
    };
    ui.label(widgets::title(head, 20.0, t.text));
    if !editor.trim().is_empty() {
        let from = tr!("Copy for {editor}", editor = editor);
        ui.add(Label::new(widgets::text(from, 13.0, 400.0, t.muted)).truncate());
    }
    ui.add_space(4.0);
    let line = |ui: &mut Ui, icon: &str, words: String| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.label(widgets::text(icon, 16.0, 400.0, t.accent));
            ui.add(Label::new(widgets::text(words, 13.5, 450.0, t.text)).wrap());
        });
    };
    if nothing {
        let body = tr(
            "Every word is as you gave it away. Perhaps your editor has sent the wrong file, or has not saved it.",
        );
        ui.label(widgets::text(body, 13.5, 400.0, t.muted));
    }
    if *changes > 0 {
        let found = count!(*changes, "{n} change", "{n} changes");
        let places = count!(*scenes, "in {n} scene", "in {n} scenes");
        let all = tr!(
            "{changes} {places}##such as “12 changes” and “in 3 scenes”",
            changes = found,
            places = places
        );
        line(ui, icons::PEN_LINE, all);
    }
    if *comments > 0 {
        let all = count!(
            *comments,
            "{n} change became a comment, because you have changed the same paragraph meanwhile",
            "{n} changes became comments, because you have changed the same paragraphs meanwhile"
        );
        line(ui, icons::MESSAGE_SQUARE, all);
    }
    if !lost.is_empty() {
        lost_words(ui, &t, lost);
    }
    if !nothing {
        let hint =
            tr("Your text stays as it is until you accept a change. One undo takes all of them out again.");
        ui.label(widgets::text(hint, 12.5, 400.0, t.muted));
    }
    let mut stays = true;
    buttons(ui, |ui| {
        if *changes > 0 && widgets::primary(ui, &t, icons::LIST, tr("Look at the changes")).clicked() {
            cx.commands.push(Command::Changes);
            stays = false;
        }
        stays &= !widgets::secondary(ui, &t, "", tr("Close")).clicked();
    });
    stays
}

/// All of it, because it is nowhere in the book.
fn lost_words(ui: &mut Ui, t: &Theme, lost: &[String]) {
    let all = lost.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n\n");
    let frame = Frame::new().fill(t.hover).corner_radius(10).inner_margin(12);
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.label(widgets::text(tr("These words found no place"), 13.5, 600.0, t.text));
        let body =
            tr("Their scene is gone or empty now, so they are not in your book. Copy what you want to keep.");
        ui.label(widgets::text(body, 12.5, 400.0, t.muted));
        ScrollArea::vertical().id_salt("lost").max_height(180.0).auto_shrink([false, true]).show(ui, |ui| {
            let words = RichText::new(&all).font(FontId::new(14.0, crate::theme::serif())).color(t.text);
            ui.add(Label::new(words).wrap().selectable(true));
        });
        if widgets::quiet(ui, t, icons::COPY, tr("Copy these words")).clicked() {
            ui.ctx().copy_text(all.clone());
        }
    });
}
