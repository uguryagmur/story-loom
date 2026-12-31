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
    app::names,
    cx::{Command, Cx},
    editor::Editor,
    mirror,
};
use eframe::egui::{
    Align, Context, Frame, Id, Key, Layout, Modal, Modifiers, ScrollArea, Sense, Ui, UiBuilder, vec2,
};
use settings::{On, Shell};
use std::path::Path;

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
        // The buttons stand where the last lines would fade out.
        let fade = std::mem::replace(&mut ui.spacing_mut().scroll.fade.strength, 0.0);
        let content = |ui: &mut Ui| {
            ui.spacing_mut().scroll.fade.strength = fade;
            ui.set_max_width(width);
            add(ui)
        };
        scroll.show(ui, content).inner
    });
    let free = r.is_top_modal && !r.any_popup_open;
    let escape = free && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    (!escape).then_some(r.inner)
}

/// The buttons below a question, the main one first and on the right. Where the window is too low
/// for all, they stay in sight and the rest scrolls below them.
pub fn buttons(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    const GAP: f32 = 10.0;
    let id = ui.scope_id().with("buttons");
    // Long words may need two rows.
    let height = ui.data(|d| d.get_temp(id)).unwrap_or(34.0_f32);
    let (_, place) = ui.allocate_space(vec2(ui.available_width(), GAP + height));
    let hidden = (place.bottom() - ui.clip_rect().bottom() + 2.0).max(0.0);
    let mut place = place.translate(vec2(0.0, -hidden));
    if hidden > 0.0 {
        ui.painter().rect_filled(place.expand2(vec2(4.0, 2.0)), 0.0, ui.visuals().window_fill);
        let line = ui.visuals().widgets.noninteractive.bg_stroke;
        ui.painter().hline(place.x_range(), place.top(), line);
        // Nobody clicks a field that lies below.
        ui.interact(place, id, Sense::click_and_drag());
    }
    place.min.y += GAP;
    let layout = Layout::right_to_left(Align::Center).with_main_wrap(true);
    let row = ui.scope_builder(UiBuilder::new().max_rect(place).layout(layout), add);
    ui.data_mut(|d| d.insert_temp(id, row.response.rect.height().max(34.0)));
}

/// A file as it is shown to the author. It is read from left to right in an Arabic window, too.
pub fn file(path: &Path) -> String {
    let words = names::spoken(path);
    if mirror::on() { format!("\u{2066}{words}\u{2069}") } else { words }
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
