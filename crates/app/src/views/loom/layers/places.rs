//! What happens where.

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
pub struct Places;

impl Layer for Places {
    fn about(&self) -> About {
        About { id: "places", icon: icons::MAP_PIN, name: tr("Places"), hint: tr("What happens where") }
    }
    fn prepare(&mut self, _story: &Rc<Story>, _cx: &Cx) {}
    fn height(&self) -> f32 {
        0.0
    }
    fn empty(&self) -> &'static str {
        tr("Places appear here once a scene happens in them.")
    }
    fn paint(&self, _painter: &Painter, _cx: &Cx, _stage: &Stage) {}
    fn hit(&self, _cx: &Cx, _stage: &Stage, _at: Pos2) -> Option<Target> {
        None
    }
    fn place(&self, _stage: &Stage, _target: Target) -> Option<Rect> {
        None
    }
}
