//! Everything that opens on top of a view. At most one is open at a time.
//!
//! A dialog's `ui` returns `false` when it wants to close. Escape closes every dialog; that is
//! handled here and by `widgets::dialog`.

pub mod find;
pub mod import;
pub mod palette;
pub mod password;
pub mod settings;
pub mod snapshots;

use crate::{
    cx::{Command, Cx},
    editor::Editor,
};
use eframe::egui::{Align, Context, Frame, Id, Key, Layout, Modal, Modifiers, ScrollArea, Ui, vec2};
use settings::{On, Shell};

pub enum Dialog {
    Find(find::Find),
    Palette(palette::Palette),
    Snapshots(snapshots::Snapshots),
    Import(import::Import),
    Settings(settings::Settings),
    Password(password::Password),
}

#[derive(Default)]
pub struct Dialogs {
    pub open: Option<Dialog>,
    /// What the password dialog asks the app to do.
    pub request: Option<password::Request>,
}

/// A dialog in which something is typed or decided: like `widgets::dialog`, but a click outside
/// does not close it, and it scrolls when the window is small. `None` after Escape.
pub fn question<R>(ctx: &Context, id: &str, width: f32, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let window = ctx.content_rect().size();
    let width = width.min(window.x - 60.0);
    // The scroll bar stands in the margin, not on the fields.
    let mut frame = Frame::window(&ctx.global_style());
    let bar = frame.inner_margin.right.min(14);
    frame.inner_margin.right -= bar;
    let r = Modal::new(Id::unique(id)).frame(frame).show(ctx, |ui| {
        ui.set_width(width + f32::from(bar));
        // Without a least height it would keep the height of its first, empty frame.
        let height = window.y - 90.0;
        ui.set_max_height(height);
        let scroll =
            ScrollArea::vertical().auto_shrink([false, true]).min_scrolled_height(height).max_height(height);
        let content = |ui: &mut Ui| {
            ui.set_max_width(width);
            add(ui)
        };
        scroll.show(ui, content).inner
    });
    let free = r.is_top_modal && !r.any_popup_open;
    let escape = free && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    (!escape).then_some(r.inner)
}

/// The buttons below a question, the main one first and on the right.
pub fn buttons(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.add_space(10.0);
    let layout = Layout::right_to_left(Align::Center).with_main_wrap(true);
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 34.0), layout, add);
}

impl Dialogs {
    /// Opens the dialog a command asks for. Returns `false` if the command is not about one.
    pub fn run(&mut self, command: &Command) -> bool {
        self.open = Some(match command {
            Command::Find => Dialog::Find(Default::default()),
            Command::Palette => Dialog::Palette(Default::default()),
            Command::Snapshots(node) => Dialog::Snapshots(snapshots::Snapshots::new(*node)),
            Command::Import => Dialog::Import(Default::default()),
            Command::Settings => Dialog::Settings(Default::default()),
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
    pub fn ui(&mut self, ctx: &Context, cx: &mut Cx, shell: &Shell) {
        let stays = match &mut self.open {
            Some(Dialog::Palette(d)) => d.ui(ctx, cx),
            Some(Dialog::Snapshots(d)) => d.ui(ctx, cx),
            Some(Dialog::Import(d)) => d.ui(ctx, cx),
            Some(Dialog::Settings(d)) => d.ui(ctx, &mut On::Book(cx), shell),
            Some(Dialog::Password(d)) => {
                let (stays, request) = d.ui(ctx, &cx.theme);
                self.request = request.or(self.request.take());
                stays
            }
            Some(Dialog::Find(_)) | None => true,
        };
        if !stays {
            self.open = None;
        }
    }
}
