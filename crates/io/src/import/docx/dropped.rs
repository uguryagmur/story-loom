//! What a Word document has that a book has not, in words for the author.

use super::super::split::count;

#[derive(Default)]
pub struct Dropped {
    pub insertions: usize,
    pub deletions: usize,
    pub tables: usize,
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
        if self.insertions + self.deletions > 0 {
            notes.push(format!(
                "Tracked changes were accepted: {} kept, {} left out",
                count(self.insertions, "insertion"),
                count(self.deletions, "deletion")
            ));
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
