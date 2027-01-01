//! The encrypted copy for an editor: who it is for, its password, and what one should know.

use super::Saved;
use crate::{
    app::explain,
    cx::Cx,
    dialogs::password::{NewPassword, Secret},
    i18n::tr,
    icons, images,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use loom_core::{
    Book, NodeId,
    store::{self, BookFile, Key},
};
use std::path::PathBuf;

/// Beside each other from this width on.
const WIDE: f32 = 600.0;

pub struct ForEditor {
    /// Makes the key of the file. It is slow on purpose, so tests take a quicker one.
    pub key: fn(&str) -> Key,
    name: String,
    password: NewPassword,
    any_system: bool,
}

impl Default for ForEditor {
    fn default() -> Self {
        Self {
            key: Key::for_editor,
            name: String::new(),
            password: NewPassword::default(),
            any_system: false,
        }
    }
}

impl ForEditor {
    /// For another book.
    pub fn afresh(&self) -> Self {
        Self { key: self.key, ..Self::default() }
    }
    /// Wipes the password, as soon as she does something else.
    pub fn forget(&mut self) {
        if !self.password.is_empty() {
            self.password = NewPassword::default();
        }
    }

    pub fn ui(&mut self, ui: &mut Ui, t: &Theme) {
        let width = ui.available_width();
        if width < WIDE {
            self.fields(ui, t);
            ui.add_space(8.0);
            return facts(ui, t);
        }
        ui.horizontal_top(|ui| {
            let half = (width - 28.0) / 2.0;
            ui.vertical(|ui| {
                ui.set_width(half);
                self.fields(ui, t);
            });
            ui.add_space(16.0 - ui.spacing().item_spacing.x);
            ui.vertical(|ui| {
                ui.set_width(half);
                facts(ui, t);
            });
        });
    }

    fn fields(&mut self, ui: &mut Ui, t: &Theme) {
        widgets::section(ui, t, tr("Name of your editor"));
        let hint = tr("It stands on every page of the copy");
        widgets::field(ui, tr("Name of your editor"), hint, &mut self.name);
        self.password.fields(ui, t);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if widgets::quiet(ui, t, icons::KEY_ROUND, tr("Make a strong password")).clicked() {
                self.password.set(&store::new_password());
            }
            if self.password.ready() && widgets::quiet(ui, t, icons::COPY, tr("Copy the password")).clicked()
            {
                ui.ctx().copy_text(self.password.first().as_str().into());
            }
        });
        widgets::switch(ui, t, tr("May also be opened on Linux"), &mut self.any_system);
        let note = tr(
            "StoryLoom asks macOS and Windows to leave the text out of pictures of the screen. Linux cannot do that.",
        );
        ui.label(widgets::text(note, 12.0, 400.0, t.muted));
    }

    /// What is missing before the copy can be made.
    pub fn missing(&self) -> Option<&'static str> {
        if self.name.trim().is_empty() {
            Some(tr("Write the name of your editor first."))
        } else if self.password.first().is_empty() {
            Some(tr("Choose a password, or let StoryLoom make one."))
        } else if !self.password.is_very_strong() {
            Some(tr(
                "This password is too weak for a file that leaves your computer. Take four unusual words or more, or let StoryLoom make one.",
            ))
        } else if !self.password.ready() {
            Some(tr("Type the same password in both fields."))
        } else {
            None
        }
    }

    /// Makes and writes the copy. Takes a second or two, so it belongs on another thread.
    pub(super) fn work(
        &self,
        cx: &Cx,
        volume: NodeId,
        path: PathBuf,
    ) -> impl FnOnce() -> Result<Saved, String> + Send + 'static {
        let (book, name, any_system): (Book, _, _) = (cx.book.clone(), self.name.clone(), self.any_system);
        let (make_key, password) = (self.key, Secret::from(self.password.first().as_str()));
        move || {
            let mut copy = book.for_editor(volume, &name, any_system);
            for asset in copy.assets.values_mut() {
                // One that cannot be read is not shown anywhere, and nobody knows what is in it.
                let (bytes, mime) = images::without_traces(&asset.bytes).unwrap_or_default();
                (asset.bytes, asset.mime) = (bytes.into(), mime.into());
            }
            let key = make_key(password.as_str());
            drop(password);
            // The dialog of the system has asked before replacing a file.
            BookFile::create(&path, &mut copy, Some(key), true).map_err(|e| explain(&e).1)?;
            Ok(Saved { path, pages: None })
        }
    }
}

/// What the editor gets, and how safe it is.
fn facts(ui: &mut Ui, t: &Theme) {
    let all = [
        (
            icons::BOOK_OPEN,
            tr("Only the story"),
            tr(
                "Your editor gets the text with its chapters, the title and your name. Your notes, comments, characters and plans, and the other books of a series, are not in the file.",
            ),
        ),
        (
            icons::LOCK,
            tr("Fully encrypted"),
            tr(
                "Without the password nobody can read anything in it. Nobody can recover a lost password: then make a new copy.",
            ),
        ),
        (
            icons::MESSAGE_SQUARE,
            tr("Two separate ways"),
            tr("Never send the password together with the file. Tell it on the telephone, for example."),
        ),
        (
            icons::CAMERA,
            tr("What no program can do"),
            tr(
                "Nobody can prevent a photo of the screen taken with a camera. Give the copy only to somebody you trust.",
            ),
        ),
    ];
    let frame = Frame::new().fill(t.panel).corner_radius(10).inner_margin(14);
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 12.0;
        for (icon, head, body) in all {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.label(widgets::text(icon, 17.0, 400.0, t.accent));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(widgets::text(head, 13.0, 600.0, t.text));
                    ui.add(Label::new(widgets::text(body, 12.5, 400.0, t.muted)).wrap());
                });
            });
        }
    });
}
