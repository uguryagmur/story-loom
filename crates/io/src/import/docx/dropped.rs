//! What a Word document has that a book has not.

use super::super::Notice;

#[derive(Default)]
pub struct Dropped {
    /// Tracked changes, which are comments now.
    pub changes: bool,
    /// Tracked changes of formats, which are not.
    pub formats: usize,
    /// Tables that only drew a frame.
    pub tables: usize,
    /// Footnotes in places that cannot have any.
    pub notes: usize,
    pub images: usize,
    pub symbols: usize,
    pub documents: usize,
    pub contents: bool,
    /// The words of headers and footers.
    pub headers: Vec<String>,
    pub hidden: bool,
}

impl Dropped {
    pub fn describe(self, notes: &mut Vec<Notice>) {
        let some = |n: usize, notice: fn(usize) -> Notice| (n > 0).then(|| notice(n));
        let all = [
            some(self.tables, Notice::TablesAsText),
            some(self.notes, Notice::FootnotesInBrackets),
            self.changes.then_some(Notice::ChangesAccepted),
            some(self.formats, Notice::FormatsChanged),
            some(self.images, Notice::PicturesLeftOut),
            some(self.symbols, Notice::Symbols),
            some(self.documents, Notice::DocumentsLeftOut),
            self.contents.then_some(Notice::ContentsLeftOut),
            (!self.headers.is_empty()).then_some(Notice::HeadersLeftOut(self.headers)),
            self.hidden.then_some(Notice::HiddenTextShown),
        ];
        notes.extend(all.into_iter().flatten());
    }
}
