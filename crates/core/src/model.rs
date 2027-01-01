//! The parts of a book. Plain data; the rules live in `book.rs`.

use crate::*;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, sync::Arc};

/// Red, green, blue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Rgb(pub [u8; 3]);

impl Rgb {
    /// Colours handed out in turn to new labels, plotlines and characters.
    /// All of them stay readable on the light, dark and parchment themes.
    pub const PALETTE: [Rgb; 10] = [
        Rgb([0xC9, 0x9A, 0x2E]),
        Rgb([0x3E, 0x8E, 0x6E]),
        Rgb([0xB8, 0x5C, 0x4A]),
        Rgb([0x4F, 0x7F, 0xB5]),
        Rgb([0x8E, 0x68, 0xA8]),
        Rgb([0x6F, 0x8F, 0x3A]),
        Rgb([0xC2, 0x6E, 0x8E]),
        Rgb([0x3B, 0x95, 0x9E]),
        Rgb([0xB0, 0x77, 0x3C]),
        Rgb([0x73, 0x7F, 0x8C]),
    ];
    pub fn nth(n: usize) -> Rgb {
        Self::PALETTE[n % Self::PALETTE.len()]
    }
}
impl Default for Rgb {
    fn default() -> Self {
        Self::PALETTE[0]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum NodeKind {
    /// A book of the series. Its title is in [`Volume::info`], not in [`Node::title`].
    Volume,
    Part,
    Chapter,
    #[default]
    Scene,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Status {
    #[default]
    Idea,
    Outlined,
    Draft,
    Revised,
    Done,
}
impl Status {
    pub const ALL: [Status; 5] = [Self::Idea, Self::Outlined, Self::Draft, Self::Revised, Self::Done];
}

/// A part, chapter or scene. Only scenes use the fields from `text` on.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Node {
    pub kind: NodeKind,
    pub title: String,
    pub synopsis: String,
    pub children: Vec<NodeId>,
    pub status: Status,
    pub labels: BTreeSet<LabelId>,
    pub keywords: BTreeSet<String>,
    pub word_goal: Option<u32>,
    /// Left out when the book is exported.
    pub exclude: bool,
    pub notes: Text,

    pub text: Text,
    pub pov: Option<SheetId>,
    pub characters: BTreeSet<SheetId>,
    pub place: Option<SheetId>,
    pub plotlines: BTreeSet<PlotlineId>,
    /// Story date in the author's own words: "3 May 1943", "Day 2", "Kış".
    pub when: String,
    /// How things stand before and after the scene.
    pub before: String,
    pub after: String,
    /// Characters and places the program has put into this scene by itself. It does so only once, so
    /// that what the author takes out stays out.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub filled: BTreeSet<SheetId>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SheetKind {
    #[default]
    Character,
    Place,
    Note,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Field {
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sheet {
    pub kind: SheetKind,
    pub name: String,
    /// Other names the text uses: "the Captain", "Lizzy".
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    /// One line, shown on cards: "Detective, 42".
    pub tagline: String,
    pub color: Rgb,
    pub image: Option<AssetId>,
    pub fields: Vec<Field>,
    pub labels: BTreeSet<LabelId>,
    pub notes: Text,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Named {
    pub name: String,
    pub color: Rgb,
}

/// Cause and effect between two scenes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub id: LinkId,
    pub from: NodeId,
    pub to: NodeId,
    #[serde(default)]
    pub note: String,
}

/// A stretch of the story, given by scenes. Open ends mean "from the start" and "to the end".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Span {
    pub from: Option<NodeId>,
    pub until: Option<NodeId>,
}

/// A character on the relationship chart. Positions are free units, y grows downwards.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChartNode {
    pub sheet: SheetId,
    pub pos: [f32; 2],
    #[serde(default)]
    pub span: Span,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RelationKind {
    Family,
    Love,
    #[default]
    Friend,
    Rival,
    /// `from` leads `to`.
    Command,
    Other,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Relation {
    pub id: RelationId,
    pub from: SheetId,
    pub to: SheetId,
    pub kind: RelationKind,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub span: Span,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chart {
    pub nodes: Vec<ChartNode>,
    pub relations: Vec<Relation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PinTarget {
    Scene(NodeId),
    Place(SheetId),
}

/// `pos` is relative to the map image: 0..1 from left to right and top to bottom.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pin {
    pub id: PinId,
    pub target: PinTarget,
    pub pos: [f32; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryMap {
    pub id: MapId,
    pub name: String,
    pub image: AssetId,
    #[serde(default)]
    pub pins: Vec<Pin>,
    /// The drawings on it, from the lowest to the highest.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pieces: Vec<Piece>,
    #[serde(default, skip_serializing_if = "Water::is_none")]
    pub water: Water,
}
impl StoryMap {
    pub fn new(id: MapId, name: impl Into<String>, image: AssetId) -> Self {
        Self { id, name: name.into(), image, pins: vec![], pieces: vec![], water: Water::None }
    }
}

/// Where a map that is being drawn has water without a drawing of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Water {
    #[default]
    None,
    /// Everywhere around the land, once there is a continent or an island.
    AroundLand,
    Everywhere,
}
impl Water {
    fn is_none(&self) -> bool {
        *self == Self::None
    }
}

/// A drawing from the collection of the program, such as a mountain or an island.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    pub id: PieceId,
    /// Its name in the collection: "volcano-3". One that is unknown comes from a newer version.
    pub drawing: String,
    /// Its middle, like [`Pin::pos`].
    pub pos: [f32; 2],
    /// Its width as a part of the width of the map.
    pub size: f32,
    /// Clockwise, in degrees.
    #[serde(default)]
    pub turn: f32,
    #[serde(default)]
    pub flip: bool,
    /// What the author calls it; written on the map.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The scene with which it appears on the map. `None`: it is there from the start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<NodeId>,
    /// The scene with which it is gone. `None`: it stays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<NodeId>,
    /// The line of a road or border drawn by hand, around `pos`: 1 is the width of the drawing,
    /// down as well as across.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub way: Vec<[f32; 2]>,
}
impl Piece {
    pub fn new(id: PieceId, drawing: impl Into<String>, pos: [f32; 2], size: f32) -> Self {
        Self {
            id,
            drawing: drawing.into(),
            pos,
            size,
            turn: 0.0,
            flip: false,
            name: String::new(),
            from: None,
            until: None,
            way: vec![],
        }
    }
}

/// One beat of a story structure. `at` is its place in the book, 0..1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Beat {
    pub name: String,
    #[serde(default)]
    pub hint: String,
    pub at: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Structure {
    pub name: String,
    pub beats: Vec<Beat>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Comment {
    pub text: String,
    /// `2027-01-31T18:20`, local time.
    pub created: String,
    pub resolved: bool,
    /// Set if it came with a Word file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<Remark>,
}

/// What an editor left in a Word file: a comment, or a tracked change shown as one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Remark {
    pub author: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<Edit>,
}

/// A tracked change. The text of the scene has it already.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Edit {
    /// The commented words are new.
    Inserted,
    /// These words stood right behind the commented ones, which are not part of the change.
    Deleted(String),
    /// The same at the start of a paragraph: they stood right before the commented words.
    DeletedBefore(String),
    /// The commented words are new and stand where these stood.
    Replaced(String),
}

/// Which scenes to show. Empty parts match everything.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Filter {
    pub text: String,
    pub labels: BTreeSet<LabelId>,
    pub keywords: BTreeSet<String>,
    pub statuses: BTreeSet<Status>,
    pub characters: BTreeSet<SheetId>,
    pub places: BTreeSet<SheetId>,
    pub plotlines: BTreeSet<PlotlineId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedFilter {
    pub id: FilterId,
    pub name: String,
    pub filter: Filter,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asset {
    pub name: String,
    /// `image/png` or `image/jpeg`.
    pub mime: String,
    /// Stored as a separate file inside the book, not in its JSON.
    #[serde(skip)]
    pub bytes: Arc<[u8]>,
}

/// An earlier version of one scene, or of all scenes, kept to compare and restore.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: SnapshotId,
    pub name: String,
    /// `2027-01-31T18:20`, local time.
    pub created: String,
    /// Title and text at that time.
    pub scenes: Vec<(NodeId, String, Text)>,
}

/// What belongs to one book of the series. Its word goal is [`Node::word_goal`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Volume {
    pub info: Info,
    pub matter: Matter,
    /// `2027-01-31`
    pub deadline: Option<String>,
    /// Its color on the loom; `None` picks one by position.
    pub color: Option<Rgb>,
}

/// A note about the story: for all of it, for a stretch of scenes, or for one scene.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StoryNote {
    pub title: String,
    pub text: String,
    /// Stands out on the loom.
    pub important: bool,
    pub color: Rgb,
    /// Open on both sides: a general note about the whole story.
    pub span: Span,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Goals {
    pub daily_words: Option<u32>,
    pub session_words: Option<u32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Day {
    /// Words added minus words removed.
    pub net: i64,
    pub added: u32,
    pub minutes: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Info {
    pub title: String,
    pub subtitle: String,
    pub author: String,
    pub series: String,
    pub publisher: String,
    pub isbn: String,
    /// For the first page of a manuscript sent to an agent or editor.
    pub contact: String,
    pub cover: Option<AssetId>,
}

/// Pages around the story. Empty ones are left out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Matter {
    pub title_page: bool,
    pub contents: bool,
    pub copyright: Text,
    pub dedication: Text,
    pub epigraph: Text,
    pub acknowledgements: Text,
    pub about_author: Text,
}
impl Default for Matter {
    fn default() -> Self {
        Self {
            title_page: true,
            contents: true,
            copyright: Text::default(),
            dedication: Text::default(),
            epigraph: Text::default(),
            acknowledgements: Text::default(),
            about_author: Text::default(),
        }
    }
}

/// Any rich text of the book, so that one editor can edit them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TextRef {
    Scene(NodeId),
    /// The notes beside a part, chapter or scene.
    Notes(NodeId),
    Sheet(SheetId),
    Copyright(NodeId),
    Dedication(NodeId),
    Epigraph(NodeId),
    Acknowledgements(NodeId),
    AboutAuthor(NodeId),
    /// A footnote or a cell of a table in a scene.
    Inner(NodeId, Inner),
}
