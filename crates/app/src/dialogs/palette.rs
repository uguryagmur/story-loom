//! Go anywhere and do anything by typing a few letters.

use crate::cx::Cx;
use eframe::egui::Context;

#[derive(Default)]
pub struct Palette {}

impl Palette {
    pub fn ui(&mut self, ctx: &Context, cx: &mut Cx) -> bool {
        _ = (ctx, cx);
        false
    }
}
