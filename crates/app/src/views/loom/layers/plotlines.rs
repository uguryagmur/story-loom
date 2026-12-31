//! The plots as threads through all books.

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
pub struct Plotlines;

impl Layer for Plotlines {
    fn about(&self) -> About {
        About {
            id: "plotlines",
            icon: icons::ROUTE,
            name: tr("Plotlines"),
            hint: tr("The plots as threads through all books"),
        }
    }
    fn prepare(&mut self, _story: &Rc<Story>, _cx: &Cx) {}
    fn height(&self) -> f32 {
        0.0
    }
    fn empty(&self) -> &'static str {
        tr("Plotlines tie scenes together that belong to the same plot.")
    }
    fn paint(&self, _painter: &Painter, _cx: &Cx, _stage: &Stage) {}
    fn hit(&self, _cx: &Cx, _stage: &Stage, _at: Pos2) -> Option<Target> {
        None
    }
    fn place(&self, _stage: &Stage, _target: Target) -> Option<Rect> {
        None
    }
}
