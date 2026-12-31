//! What a Word document has that a book has not, in words for the author.

use super::super::split::count;

#[derive(Default)]
pub struct Dropped {
    /// Tracked changes, which are comments now.
    pub changes: usize,
    /// Tracked changes of formats, which are not.
    pub formats: bool,
    /// Tables that only drew a frame.
    pub tables: usize,
    /// Footnotes in places that cannot have any.
    pub notes: usize,
    pub images: usize,
    pub symbols: usize,
    pub documents: usize,
    pub contents: bool,
    pub headers: bool,
    pub hidden: bool,
}

impl Dropped {
    pub fn describe(&self, notes: &mut Vec<String>) {
        let turned = |n: usize, what: &str, into: &str| {
            format!("{} {} turned into {into}", count(n, what), if n == 1 { "was" } else { "were" })
        };
        if self.tables > 0 {
            notes.push(turned(self.tables, "table", "text"));
        }
        if self.notes > 0 {
            notes.push(turned(self.notes, "footnote", "text in brackets"));
        }
        match self.changes {
            0 => {}
            1 => notes.push("1 tracked change was accepted and is a comment now".into()),
            n => notes.push(format!("{n} tracked changes were accepted and are comments now")),
        }
        if self.formats {
            notes.push("Tracked changes of the formatting were accepted without a comment".into());
        }
        if self.images > 0 {
            notes.push(format!(
                "{} could not be taken over; only PNG and JPEG work",
                count(self.images, "picture")
            ));
        }
        if self.symbols > 0 {
            notes.push(format!("{} from a special font may look different", count(self.symbols, "symbol")));
        }
        if self.documents > 0 {
            notes.push(format!("{} inside the file could not be read", count(self.documents, "document")));
        }
        if self.contents {
            notes.push("The table of contents was left out; the app makes its own".into());
        }
        if self.headers {
            notes.push("Headers and footers were left out; the printed book gets its own".into());
        }
        if self.hidden {
            notes.push("Hidden text is now visible".into());
        }
    }
}
