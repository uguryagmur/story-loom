//! What leads to what, across all books.

use crate::{
    cx::Cx,
    i18n::tr,
    icons,
    views::loom::layer::{About, Layer, Stage, Target},
};
use eframe::egui::*;
use loom_core::story::Story;
use std::rc::Rc;

#[derive(Default)]
pub struct Links;

impl Layer for Links {
    fn about(&self) -> About {
        About {
            id: "links",
            icon: icons::SPLINE,
            name: tr("Cause and effect"),
            hint: tr("What leads to what, across all books"),
        }
    }
    fn prepare(&mut self, _story: &Rc<Story>, _cx: &Cx) {}
    fn height(&self) -> f32 {
        0.0
    }
    fn empty(&self) -> &'static str {
        tr("Links between scenes show what leads to what.")
    }
    fn paint(&self, _painter: &Painter, _cx: &Cx, _stage: &Stage) {}
    fn hit(&self, _cx: &Cx, _stage: &Stage, _at: Pos2) -> Option<Target> {
        None
    }
    fn place(&self, _stage: &Stage, _target: Target) -> Option<Rect> {
        None
    }
}
