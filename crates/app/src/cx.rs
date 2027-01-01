//! What every view gets to work with.

use crate::{images::Images, prefs::Prefs, theme::Theme, tree};
use loom_core::{Book, Counts, History, MapId, NodeId, NodeKind, SheetId, TextRef, moment::Order};
use loom_spell::Speller;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum View {
    #[default]
    Write,
    /// The whole series on one line.
    Loom,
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
    /// The selected book, part, chapter or scene.
    pub node: Option<NodeId>,
    /// The book of a series the author is in; see [`Cx::volume`].
    volume: Option<NodeId>,
    /// The selection that `volume` was last taken from, and its book.
    seen: Option<(NodeId, NodeId)>,
    /// What was selected at the last change that can be part of a run.
    run: (Option<NodeId>, Option<SheetId>),
    pub sheet: Option<SheetId>,
    pub map: Option<MapId>,
    /// Hides everything but the page.
    pub focus: bool,
    pub playhead: Playhead,
    /// Words written minus words deleted since the book was opened.
    pub written: i64,
}

impl Nav {
    pub fn at(node: Option<NodeId>) -> Self {
        Self { node, ..Self::default() }
    }
    fn volume(&mut self, book: &Book) -> NodeId {
        let live = self.node.filter(|id| book.is_live(*id));
        let now = live.map(|id| (id, book.volume_of(id)));
        if self.node.is_none() || now.is_some_and(|now| Some(now) != self.seen) {
            self.seen = now;
            self.volume = now.map(|now| now.1).or(self.volume);
        }
        self.volume.filter(|v| book.volumes().contains(v)).unwrap_or(book.first())
    }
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
    /// Brings back what an editor has changed in the copy at this path, or asks for it first.
    BringIn(Option<PathBuf>),
    /// Shows the changes of an editor beside the text.
    Changes,
    /// Looks for characters and places in the text.
    Names,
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
    /// Like [`Cx::edit`] for typing and dragging: a run of changes becomes one undo step. With
    /// something else selected a new one begins, also in a field that keeps the keyboard.
    pub fn edit_run<R>(
        &mut self,
        label: &'static str,
        place: loom_core::Place,
        change: impl FnOnce(&mut Book) -> R,
    ) -> R {
        let selected = (self.nav.node, self.nav.sheet);
        if place.is_none() && std::mem::replace(&mut self.nav.run, selected) != selected {
            self.history.end_run();
        }
        self.history.record_run(self.book, label, place);
        *self.revision += 1;
        change(self.book)
    }
    /// The book of the series the author is in: the one with the last selected scene, or the
    /// one chosen with [`Cx::open_volume`]. In a project with one book always that one.
    pub fn volume(&mut self) -> NodeId {
        self.nav.volume(self.book)
    }
    /// Goes to another book of the series and leaves the selection as it is.
    pub fn open_volume(&mut self, volume: NodeId) {
        self.nav.volume(self.book);
        self.nav.volume = Some(volume);
    }
    /// Adds a book, part, chapter or scene after `at` and selects it. Returns it and the
    /// scene to write in.
    pub fn add(&mut self, at: Option<NodeId>, kind: NodeKind) -> Option<(NodeId, NodeId)> {
        let new = self.edit(tree::add_label(kind), |b| tree::add(b, at, kind));
        self.nav.node = new.map(|n| n.0).or(self.nav.node);
        new
    }
    /// One-line input bound to a text of the book. `label` names the undo step and, translated
    /// here, the field for screen readers and tests.
    pub fn field(
        &mut self,
        ui: &mut eframe::egui::Ui,
        label: &'static str,
        hint: &str,
        get: impl Fn(&mut Book) -> Option<&mut String>,
    ) -> Option<eframe::egui::Response> {
        let mut value = get(self.book)?.clone();
        // Reading through `get` copies shared parts at most once; it changes nothing.
        let r = crate::widgets::field(ui, crate::i18n::tr(label), hint, &mut value);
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

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::Language;

    #[test]
    fn the_book_the_author_is_in_follows_the_selection() {
        let mut b = Book::new("Salt", "", Language::EnglishUs);
        let (one, scene) = (b.first(), b.scenes()[0]);
        let (two, ash) = tree::add(&mut b, None, NodeKind::Volume).unwrap();
        let mut nav = Nav::at(Some(scene));
        assert_eq!(nav.volume(&b), one);
        nav.node = Some(ash);
        assert_eq!(nav.volume(&b), two);
        nav.node = None;
        assert_eq!(nav.volume(&b), two, "stays without a selection");
        nav.volume = Some(one);
        assert_eq!(nav.volume(&b), one, "chosen by hand");
        nav.node = Some(two);
        assert_eq!(nav.volume(&b), two);
        b.trash_node(two);
        assert_eq!(nav.volume(&b), one, "the other book was deleted");
    }

    #[test]
    fn the_book_follows_a_scene_that_moves_to_another_one() {
        let mut b = Book::new("Salt", "", Language::EnglishUs);
        let (one, scene) = (b.first(), b.scenes()[0]);
        let (two, ash) = tree::add(&mut b, None, NodeKind::Volume).unwrap();
        let mut nav = Nav::at(Some(scene));
        assert_eq!(nav.volume(&b), one);
        let before = b.clone();
        b.move_node(scene, b.children(two)[0], 0).unwrap();
        assert_eq!(nav.volume(&b), two);
        assert_eq!(nav.volume(&before), one, "and back with undo");
        nav.volume = Some(two);
        assert_eq!(nav.volume(&before), two, "chosen by hand");
        nav.node = Some(ash);
        assert_eq!(nav.volume(&b), two);
        nav.node = None;
        nav.volume(&b);
        nav.volume = Some(one);
        nav.node = Some(ash);
        assert_eq!(nav.volume(&b), two, "selected again");
    }
}
