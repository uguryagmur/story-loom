//! What every view gets to work with.

use crate::{images::Images, prefs::Prefs, theme::Theme};
use loom_core::{Book, Counts, History, MapId, NodeId, SheetId, TextRef, moment::Order};
use loom_spell::Speller;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum View {
    #[default]
    Write,
    Board,
    Timeline,
    World,
    Relations,
    Map,
    Progress,
    Publish,
}

/// Where the author is. Shared by all views, so that a scene selected on the timeline is the
/// scene that opens in the editor.
#[derive(Clone, Debug, Default)]
pub struct Nav {
    pub view: View,
    /// The selected part, chapter or scene.
    pub node: Option<NodeId>,
    pub sheet: Option<SheetId>,
    pub map: Option<MapId>,
    /// Hides everything but the page.
    pub focus: bool,
    pub playhead: Playhead,
    /// Words written minus words deleted since the book was opened.
    pub written: i64,
}

/// The moment shown by timeline, chart and map together.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Playhead {
    pub order: Order,
    /// Index into the scenes of `order`; `None` shows the whole story at once.
    pub at: Option<usize>,
    pub playing: bool,
    /// When the current scene came on while playing.
    pub since: f64,
    /// Only this character's journey.
    pub follow: Option<SheetId>,
}

/// Something only the app itself can do.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Opens a node in the editor.
    Write(NodeId),
    OpenSheet(SheetId),
    Import,
    /// The find panel, the command palette and the other dialogs of `dialogs`.
    Find,
    Palette,
    Settings,
    /// Adds, changes or removes the password of the book.
    Password,
    /// Kept versions of scenes.
    Snapshots(Option<NodeId>),
    /// Backups of the whole book.
    Versions,
    /// The sheet with all shortcuts.
    Shortcuts,
    NewBook,
    OpenBook,
    CloseBook,
    Undo,
    Redo,
    SaveNow,
    /// A short message at the bottom of the window.
    Say(String),
}

pub struct Cx<'a> {
    pub book: &'a mut Book,
    pub history: &'a mut History,
    /// Grows with every change; the app saves when it differs from the saved one.
    pub revision: &'a mut u64,
    pub counts: &'a mut Counts,
    pub images: &'a mut Images,
    pub speller: &'a Speller,
    pub prefs: &'a mut Prefs,
    pub theme: Theme,
    pub nav: &'a mut Nav,
    pub commands: &'a mut Vec<Command>,
}

impl Cx<'_> {
    /// The only way to change the book: remembers it for undo and marks it for saving.
    pub fn edit<R>(&mut self, label: &'static str, change: impl FnOnce(&mut Book) -> R) -> R {
        self.history.record(self.book, label, None);
        *self.revision += 1;
        change(self.book)
    }
    /// Like [`Cx::edit`] for typing and dragging: a run of changes becomes one undo step.
    pub fn edit_run<R>(
        &mut self,
        label: &'static str,
        place: loom_core::Place,
        change: impl FnOnce(&mut Book) -> R,
    ) -> R {
        self.history.record_run(self.book, label, place);
        *self.revision += 1;
        change(self.book)
    }
    /// One-line input bound to a text of the book.
    pub fn field(
        &mut self,
        ui: &mut eframe::egui::Ui,
        label: &'static str,
        hint: &str,
        get: impl Fn(&mut Book) -> Option<&mut String>,
    ) -> Option<eframe::egui::Response> {
        let mut value = get(self.book)?.clone();
        // Reading through `get` copies shared parts at most once; it changes nothing.
        let r = crate::widgets::field(ui, label, hint, &mut value);
        if r.changed() {
            self.edit_run(label, None, |b| {
                if let Some(s) = get(b) {
                    *s = value;
                }
            });
        }
        if r.lost_focus() {
            self.history.end_run();
        }
        Some(r)
    }
    pub fn say(&mut self, message: impl Into<String>) {
        self.commands.push(Command::Say(message.into()));
    }
    /// Text of the book by reference, or an empty text.
    pub fn text(&self, at: TextRef) -> loom_core::Text {
        self.book.text(at).cloned().unwrap_or_default()
    }
}
