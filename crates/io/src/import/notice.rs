//! What the author should know about a file that was read, or why it cannot be. The app has the
//! sentences for it, in the language of the menus.

/// Something that came differently or not at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// Tables that only drew a frame are text now.
    TablesAsText(usize),
    /// Footnotes in places that cannot have any stand in brackets there.
    FootnotesInBrackets(usize),
    /// The text is as if all tracked changes were accepted, and each is a comment.
    ChangesAccepted,
    /// Tracked changes of formats, which are no comments.
    FormatsChanged(usize),
    /// Pictures in a format that a book cannot have.
    PicturesLeftOut(usize),
    /// Only their descriptions are there.
    PicturesDescribed(usize),
    /// From a special font, so that they may look different.
    Symbols(usize),
    /// Documents inside the file.
    DocumentsLeftOut(usize),
    ContentsLeftOut,
    /// With their words.
    HeadersLeftOut(Vec<String>),
    HiddenTextShown,
    /// Lines such as "tags: sea" at the top of the file.
    DetailsLeftOut(Vec<String>),
    /// Page breaks inside chapters begin new scenes.
    PagesAsScenes(usize),
    /// Single empty lines that begin new scenes.
    LinesAsScenes(usize),
    /// Single empty lines that do not.
    LinesLeftOut(usize),
    /// The text before the first chapter is its first scene.
    FrontInChapter,
    /// What a comment said that has no place in the text.
    LostComment(String),
    LostFootnote(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Office {
    Word,
    Excel,
}

/// Why a file cannot be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// It has a password, or the form that Office wrote before 2007; both look the same.
    Password(Office),
    /// It is no file of this program.
    OtherKind(Office),
    Damaged,
    TooBig,
}

/// For errors of other libraries, which nobody but a programmer understands.
pub fn damaged<E>(_: E) -> Problem {
    Problem::Damaged
}
