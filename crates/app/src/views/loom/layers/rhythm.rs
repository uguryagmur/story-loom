//! How long the scenes are, and who tells them.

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
pub struct Rhythm;

impl Layer for Rhythm {
    fn about(&self) -> About {
        About {
            id: "rhythm",
            icon: icons::ACTIVITY,
            name: tr("Rhythm"),
            hint: tr("How long the scenes are, and who tells them"),
        }
    }
    fn prepare(&mut self, _story: &Rc<Story>, _cx: &Cx) {}
    fn height(&self) -> f32 {
        0.0
    }
    fn empty(&self) -> &'static str {
        tr("The rhythm of the story shows once there are words.")
    }
    fn paint(&self, _painter: &Painter, _cx: &Cx, _stage: &Stage) {}
    fn hit(&self, _cx: &Cx, _stage: &Stage, _at: Pos2) -> Option<Target> {
        None
    }
    fn place(&self, _stage: &Stage, _target: Target) -> Option<Rect> {
        None
    }
}
