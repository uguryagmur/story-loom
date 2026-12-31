//! Kept versions of scenes: take, compare, restore.

use crate::cx::Cx;
use eframe::egui::Context;
use loom_core::NodeId;

pub struct Snapshots {
    /// Only versions of this part, chapter or scene; `None` is the whole book.
    node: Option<NodeId>,
}

impl Snapshots {
    pub fn new(node: Option<NodeId>) -> Self {
        Self { node }
    }
    pub fn ui(&mut self, ctx: &Context, cx: &mut Cx) -> bool {
        _ = (ctx, cx, self.node);
        false
    }
}
