//! Everything that opens on top of a view. At most one is open at a time.
//!
//! A dialog's `ui` returns `false` when it wants to close. Escape closes every dialog; that is
//! handled here and by `widgets::dialog`.

pub mod bring_in;
pub mod find;
pub mod import;
pub mod names;
pub mod palette;
pub mod password;
pub mod settings;
pub mod snapshots;

use crate::{
    app::names::spoken,
    cx::{Command, Cx},
    editor::Editor,
    mirror, widgets,
};
use eframe::egui::{
    Align, Context, Frame, Id, Key, Label, Layout, Modal, Modifiers, Response, RichText, ScrollArea, Sense,
    Ui, UiBuilder, vec2,
};
use settings::{On, Shell};
use std::path::Path;

pub enum Dialog {
    Find(find::Find),
    Palette(palette::Palette),
    Snapshots(snapshots::Snapshots),
    Import(import::Import),
    BringIn(bring_in::BringIn),
    Names(names::Names),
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

/// A file on one line, behind an icon or `""`. It is read from left to right in an Arabic window,
/// too. Without room for the whole path the first folders become "…", because the name of the file
/// at the end is what the author looks for.
pub fn file_line(ui: &mut Ui, icon: &str, path: &Path, look: impl Fn(String) -> RichText) -> Response {
    let words = spoken(path);
    let show = |words: &str| {
        let words = if mirror::on() { format!("\u{2066}{words}\u{2069}") } else { words.into() };
        look(if icon.is_empty() { words } else { format!("{icon}  {words}") })
    };
    let room = ui.available_width();
    let fits = |words: &str| !widgets::line(ui, show(words), room).elided;
    let mut shown = words.clone();
    if !fits(&words) {
        for (at, sign) in words.char_indices() {
            if sign == '›' || std::path::is_separator(sign) {
                shown = format!("…{}{}", if sign == '›' { " " } else { "" }, &words[at..]);
                if fits(&shown) {
                    break;
                }
            }
        }
    }
    ui.add(Label::new(show(&shown)).truncate()).on_hover_text(path.display().to_string())
}

impl Dialogs {
    /// Opens the dialog a command asks for. Returns `false` if the command is not about one.
    pub fn run(&mut self, command: &Command) -> bool {
        self.open = Some(match command {
            Command::Find => Dialog::Find(Default::default()),
            Command::Palette => Dialog::Palette(Default::default()),
            Command::Snapshots(node) => Dialog::Snapshots(snapshots::Snapshots::new(*node)),
            Command::Import => Dialog::Import(Default::default()),
            Command::BringIn(Some(path)) => Dialog::BringIn(bring_in::BringIn::new(path.clone())),
            Command::Names => Dialog::Names(Default::default()),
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
            Some(Dialog::BringIn(d)) => d.ui(ctx, cx),
            Some(Dialog::Names(d)) => d.ui(ctx, cx),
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

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{RawInput, Shape};

    /// The line of a file in a window that is so wide, and whether it was cut at its end.
    fn painted(path: &str, width: f32) -> (String, bool) {
        let ctx = Context::default();
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            ui.set_max_width(width);
            file_line(ui, "", Path::new(path), |s| RichText::new(s).size(13.0));
        });
        out.textures_delta.clear();
        let text = out.shapes.drain(..).find_map(|s| match s.shape {
            Shape::Text(t) => Some((t.galley.text().to_owned(), t.galley.elided)),
            _ => None,
        });
        text.expect("the line of the file")
    }

    #[test]
    fn the_name_of_a_file_is_always_seen() {
        let deep = "/var/folders/q5/xlpmsm3s0x30clpb_kxky0lr0000gn/T/StoryLoom/Adsız kitap.loom";
        assert_eq!(painted(deep, 2000.0), (deep.into(), false));
        for width in [420.0, 300.0, 200.0] {
            let (line, cut) = painted(deep, width);
            assert!(line.starts_with("…/") && line.ends_with("/Adsız kitap.loom") && !cut, "{width}: {line}");
        }
        assert!(painted(deep, 420.0).0.len() > painted(deep, 200.0).0.len(), "as many folders as fit");
        // No room even for the name: its beginning is there.
        assert_eq!(painted(deep, 60.0), ("…/Adsız kitap.loom".into(), true));
        let home = std::env::home_dir().unwrap().join("Documents").join("StoryLoom").join("Kış Güneşi.loom");
        let mut lines: Vec<_> = (30..80).map(|w| painted(home.to_str().unwrap(), w as f32 * 5.0).0).collect();
        lines.dedup();
        let shorter = ["… › Kış Güneşi.loom", "… › StoryLoom › Kış Güneşi.loom"];
        assert_eq!(lines, [&shorter[..], &["Documents › StoryLoom › Kış Güneşi.loom"]].concat());
    }
}
