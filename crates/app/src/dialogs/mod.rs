//! Everything that opens on top of a view. At most one is open at a time.
//!
//! A dialog's `ui` returns `false` when it wants to close. Escape closes every dialog; that is
//! handled here and by `widgets::dialog`.

pub mod find;
pub mod import;
pub mod palette;
pub mod snapshots;

use crate::{
    cx::{Command, Cx},
    editor::Editor,
};
use eframe::egui::{Context, Ui};

pub enum Dialog {
    Find(find::Find),
    Palette(palette::Palette),
    Snapshots(snapshots::Snapshots),
    Import(import::Import),
}

#[derive(Default)]
pub struct Dialogs {
    pub open: Option<Dialog>,
}

impl Dialogs {
    /// Opens the dialog a command asks for. Returns `false` if the command is not about one.
    pub fn run(&mut self, command: &Command) -> bool {
        self.open = Some(match command {
            Command::Find => Dialog::Find(Default::default()),
            Command::Palette => Dialog::Palette(Default::default()),
            Command::Snapshots(node) => Dialog::Snapshots(snapshots::Snapshots::new(*node)),
            Command::Import => Dialog::Import(Default::default()),
            _ => return false,
        });
        true
    }
    /// The find panel, beside the view. Call before the view is shown.
    pub fn panel(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) {
        if let Some(Dialog::Find(find)) = &mut self.open
            && !find.ui(ui, cx, editor)
        {
            editor.found.clear();
            self.open = None;
        }
    }
    /// Dialogs in the middle of the window. Call after the view is shown.
    pub fn ui(&mut self, ctx: &Context, cx: &mut Cx) {
        let stays = match &mut self.open {
            Some(Dialog::Palette(d)) => d.ui(ctx, cx),
            Some(Dialog::Snapshots(d)) => d.ui(ctx, cx),
            Some(Dialog::Import(d)) => d.ui(ctx, cx),
            Some(Dialog::Find(_)) | None => true,
        };
        if !stays {
            self.open = None;
        }
    }
}
