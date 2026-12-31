//! Brings a Word, Markdown or text manuscript, or an Excel workbook, into the open book.

use crate::cx::Cx;
use eframe::egui::Context;

#[derive(Default)]
pub struct Import {}

impl Import {
    pub fn ui(&mut self, ctx: &Context, cx: &mut Cx) -> bool {
        _ = (ctx, cx);
        false
    }
}
