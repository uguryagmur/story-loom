//! One module per screen. Each view keeps only its own screen state; the book, the selection
//! and the playhead are in [`Cx`].

pub mod board;
pub mod editorial;
pub mod home;
pub mod loom;
pub mod map;
pub mod progress;
pub mod publish;
pub mod relations;
pub mod timeline;
pub mod world;
pub mod write;

use crate::cx::{Cx, View};
use eframe::egui::Ui;

#[derive(Default)]
pub struct Views {
    pub write: write::WriteView,
    pub loom: loom::LoomView,
    /// Of a copy for an editor; the app shows it instead of all others.
    pub editorial: editorial::EditorialView,
    board: board::BoardView,
    timeline: timeline::TimelineView,
    world: world::WorldView,
    relations: relations::RelationsView,
    map: map::MapView,
    progress: progress::ProgressView,
    pub publish: publish::PublishView,
}

impl Views {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if cx.nav.view != View::Publish {
            self.publish.for_editor.forget();
        }
        match cx.nav.view {
            View::Write => self.write.ui(ui, cx),
            View::Loom => self.loom.ui(ui, cx),
            View::Board => self.board.ui(ui, cx),
            View::Timeline => self.timeline.ui(ui, cx),
            View::World => self.world.ui(ui, cx),
            View::Relations => self.relations.ui(ui, cx),
            View::Map => self.map.ui(ui, cx),
            View::Progress => self.progress.ui(ui, cx),
            View::Publish => self.publish.ui(ui, cx),
        }
    }
}
