//! The context menu: first what the layer offers, then what fits everything of a kind.

use super::{FrameData, LoomView, layer::Target};
use crate::{
    cx::{Command, Cx, View},
    i18n::tr,
    icons, widgets,
};
use eframe::egui::*;
use loom_core::story::ThreadId;

impl LoomView {
    pub(super) fn context_menu(
        &mut self,
        cx: &mut Cx,
        canvas: &Response,
        frame: &FrameData,
        over: Option<(usize, Option<Target>)>,
    ) {
        if canvas.secondary_clicked() {
            let at = canvas.interact_pointer_pos().unwrap_or_default();
            self.menu = over.map(|(layer, target)| (layer, target, at));
        }
        let Some((layer, target, at)) = self.menu else { return };
        Popup::context_menu(canvas).show(|ui| {
            ui.set_min_width(200.0);
            if let Some(stage) = frame.stage(layer, &self.rows) {
                self.rows[layer].layer.menu(ui, cx, &stage, target, at);
            }
            match target {
                Some(target) => self.common(ui, cx, frame, target),
                None => {
                    if widgets::menu_item(ui, &cx.theme, icons::MAXIMIZE, tr("Show everything"), None)
                        .clicked()
                    {
                        self.show_all();
                    }
                }
            }
        });
    }

    fn common(&mut self, ui: &mut Ui, cx: &mut Cx, frame: &FrameData, target: Target) {
        let t = cx.theme;
        match target {
            Target::Node(id) => {
                let scene = frame.story.position(id).is_some();
                if scene
                    && widgets::menu_item(ui, &t, icons::PEN_LINE, tr("Open in the editor"), None).clicked()
                {
                    cx.commands.push(Command::Write(id));
                }
                if !scene && widgets::menu_item(ui, &t, icons::ZOOM_IN, tr("Fill the window"), None).clicked()
                {
                    self.close_up(cx, target);
                }
                if widgets::menu_item(ui, &t, icons::LAYOUT_GRID, tr("Show on the board"), None).clicked() {
                    (cx.nav.node, cx.nav.view) = (Some(id), View::Board);
                }
            }
            Target::Thread(ThreadId::Character(id) | ThreadId::Place(id)) => {
                if widgets::menu_item(ui, &t, icons::NOTEBOOK_PEN, tr("Open the sheet"), None).clicked() {
                    cx.commands.push(Command::OpenSheet(id));
                }
            }
            Target::Note(_)
                if widgets::menu_item(ui, &t, icons::ZOOM_IN, tr("Fill the window"), None).clicked() =>
            {
                self.close_up(cx, target);
            }
            _ => {}
        }
    }
}
