//! The rich text editor. One widget for manuscript scenes, notes and front matter pages.

use crate::cx::Cx;
use eframe::egui::Ui;
use loom_core::{Align, AssetId, Highlight, ParaKind, Place, Pos, Style, TextRef};
use std::ops::Range;

/// How the text is laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Layout {
    /// A sheet of paper in the middle, scrolling, in the author's font. Several texts follow
    /// each other as one, each scene under a small heading with its title.
    #[default]
    Page,
    /// Fills the width in the interface font and grows with its content, for notes.
    Notes,
}

/// A change from a toolbar, menu or shortcut, applied to the selection or at the cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Toggle(Style),
    Kind(ParaKind),
    Align(Align),
    Highlight(Option<Highlight>),
    /// Adds an empty comment to the selected words; its id is in `Editor::open_comment`.
    Comment,
    SceneBreak,
    Image(AssetId),
    ClearFormat,
}

/// The format at the cursor or of the whole selection, for toolbars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub style: Style,
    pub kind: ParaKind,
    pub align: Align,
    pub highlight: Option<Highlight>,
    pub has_selection: bool,
}

#[derive(Default)]
pub struct Editor {
    /// Matches of the find panel, painted behind the text.
    pub found: Vec<(TextRef, Range<Pos>)>,
    /// The comment the cursor stands in, or that was just added.
    pub open_comment: Option<loom_core::CommentId>,
}

impl Editor {
    pub fn show(&mut self, ui: &mut Ui, cx: &mut Cx, texts: &[TextRef], layout: Layout) {
        _ = (ui, cx, texts, layout);
    }
    pub fn apply(&mut self, cx: &mut Cx, action: Action) {
        _ = (cx, action);
    }
    pub fn state(&self, cx: &Cx) -> State {
        _ = cx;
        State::default()
    }
    /// The cursor, to restore it after an undo.
    pub fn place(&self) -> Place {
        None
    }
    /// Puts the cursor there and scrolls to it.
    pub fn restore(&mut self, place: Place) {
        _ = place;
    }
    /// Selects a range, scrolls to it and takes the keyboard.
    pub fn select(&mut self, text: TextRef, range: Range<Pos>) {
        _ = (text, range);
    }
    /// The selected range in reading order; empty at a cursor.
    pub fn selection(&self) -> Option<(TextRef, Range<Pos>)> {
        None
    }
}
