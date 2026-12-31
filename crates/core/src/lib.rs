//! StoryLoom's book model and everything that works on it without a user interface.
//!
//! A scene exists exactly once, as a [`Node`]. The manuscript, corkboard, timeline,
//! map and chart are all views of the same scenes.

mod book;
pub mod compare;
mod counts;
mod filter;
pub mod find;
mod history;
mod ids;
pub mod lang;
mod language;
mod model;
pub mod moment;
mod pictures;
pub mod progress;
pub mod snapshots;
pub mod store;
pub mod story;
mod table;
pub mod templates;
mod text;

pub use book::{Book, MoveError};
pub use counts::Counts;
pub use history::{History, Place};
pub use ids::*;
pub use language::{Language, Quotes, Script};
pub use model::*;
pub use table::Table;
pub use text::{Align, Format, Highlight, Inner, Mark, NOTE, Para, ParaKind, Part, Pos, Screen, Style, Text};
