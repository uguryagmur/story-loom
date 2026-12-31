//! General and important notes on the stretch of the story they are about.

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
pub struct Notes;

impl Layer for Notes {
    fn about(&self) -> About {
        About {
            id: "notes",
            icon: icons::STICKY_NOTE,
            name: tr("Notes"),
            hint: tr("General and important notes on the stretch of the story they are about"),
        }
    }
    fn prepare(&mut self, _story: &Rc<Story>, _cx: &Cx) {}
    fn height(&self) -> f32 {
        0.0
    }
    fn empty(&self) -> &'static str {
        tr("Double-click here to pin a note to the story.")
    }
    fn paint(&self, _painter: &Painter, _cx: &Cx, _stage: &Stage) {}
    fn hit(&self, _cx: &Cx, _stage: &Stage, _at: Pos2) -> Option<Target> {
        None
    }
    fn place(&self, _stage: &Stage, _target: Target) -> Option<Rect> {
        None
    }
}
