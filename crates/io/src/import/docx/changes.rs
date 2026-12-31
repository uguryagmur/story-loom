//! Tracked changes. The text is as if all were accepted, and each change becomes a remark on it.

use super::super::{
    pieces::{first_word, last_word},
    remarks::Remarks,
    styles::attr,
};
use loom_core::{Comment, Edit, Remark};
use quick_xml::events::BytesStart;
use std::ops::Range;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Who {
    author: String,
    created: String,
}

impl Who {
    /// The author and date of a comment or change.
    pub fn read(e: &BytesStart) -> Self {
        // Word writes local time, though it looks like that of Greenwich: 2027-01-31T18:20:00Z.
        let date = attr(e, "date").unwrap_or_default();
        let shape = |(i, b): (usize, u8)| match i {
            4 | 7 => b == b'-',
            10 => b == b'T',
            13 => b == b':',
            _ => b.is_ascii_digit(),
        };
        let created = date.get(..16).filter(|d| d.bytes().enumerate().all(shape)).unwrap_or_default();
        Self { author: attr(e, "author").unwrap_or_default().trim().into(), created: created.into() }
    }
    pub fn comment(self, text: String) -> Comment {
        let from = Some(Remark { author: self.author, change: None });
        Comment { text, created: self.created, from, ..Comment::default() }
    }
}

/// Something added or taken away, and by whom.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub adds: bool,
    pub who: Who,
}

#[derive(Default)]
pub struct Changes {
    /// Those around the current place.
    open: Vec<Change>,
    deletions: usize,
    /// The remark of the last change, as long as nothing stands between it and the current place.
    last: Option<usize>,
    /// The remarks of all changes.
    remarks: Vec<usize>,
}

impl Changes {
    pub fn start(&mut self, adds: bool, e: &BytesStart) {
        self.deletions += usize::from(!adds);
        self.open.push(Change { adds, who: Who::read(e) });
    }
    pub fn end(&mut self) {
        if let Some(c) = self.open.pop() {
            self.deletions -= usize::from(!c.adds);
        }
    }
    pub fn deleting(&self) -> bool {
        self.deletions > 0
    }
    pub fn count(&self) -> usize {
        self.remarks.len()
    }
    /// Something that nobody changed: what follows is a change of its own.
    pub fn untouched(&mut self) {
        self.last = None;
    }

    /// The remark for a change here. Changes of one person that touch each other are one.
    fn remark(&mut self, who: &Who, remarks: &mut Remarks) -> usize {
        let same = |r: &usize| remarks.all[*r].from.as_ref().is_some_and(|f| f.author == who.author);
        let known = self.last.filter(same);
        let id = known.unwrap_or_else(|| {
            let id = remarks.add(who.clone().comment(String::new()));
            self.remarks.push(id);
            id
        });
        self.last = Some(id);
        id
    }

    /// The remark for words that stay in the text, if they are new.
    pub fn insert(&mut self, remarks: &mut Remarks) -> Option<usize> {
        let Some(who) = self.open.last().map(|c| c.who.clone()) else {
            self.untouched();
            return None;
        };
        let id = self.remark(&who, remarks);
        if let Some(from) = &mut remarks.all[id].from {
            from.change = Some(match from.change.take() {
                None | Some(Edit::Inserted) => Edit::Inserted,
                // Old and new words that touch each other: these stand in place of those.
                Some(Edit::Deleted(old) | Edit::DeletedBefore(old) | Edit::Replaced(old)) => {
                    Edit::Replaced(old)
                }
            });
        }
        Some(id)
    }

    /// The remark for words that are not in the text any more.
    pub fn delete(&mut self, words: &str, remarks: &mut Remarks) -> Option<usize> {
        let who = self.open.iter().rfind(|c| !c.adds)?.who.clone();
        Some(self.delete_by(&who, words, remarks))
    }
    fn delete_by(&mut self, who: &Who, words: &str, remarks: &mut Remarks) -> usize {
        let id = self.remark(who, remarks);
        if let Some(from) = &mut remarks.all[id].from {
            match &mut from.change {
                None => from.change = Some(Edit::Deleted(words.into())),
                Some(Edit::Inserted) => from.change = Some(Edit::Replaced(words.into())),
                Some(Edit::Deleted(all) | Edit::DeletedBefore(all) | Edit::Replaced(all)) => {
                    all.push_str(words);
                }
            }
        }
        id
    }

    /// The remark for the end of a paragraph that is new or was deleted.
    pub fn end_of_para(&mut self, change: &Change, remarks: &mut Remarks) -> usize {
        if change.adds {
            self.remark(&change.who, remarks)
        } else {
            self.delete_by(&change.who, "\n", remarks)
        }
    }

    /// Names the new ends of paragraphs, which are no words.
    pub fn finish(&self, remarks: &mut Remarks) {
        for id in &self.remarks {
            let c = &mut remarks.all[*id];
            if c.from.as_ref().is_some_and(|f| f.change.is_none()) {
                c.text = "+ ¶".into();
            }
        }
    }
}

/// The words that a change at this place of a paragraph belongs to. Deleted words get the spaces
/// that make them fit there again: right behind the word before, or at the start of a line right
/// before the first one.
pub fn place(change: Option<&mut Edit>, text: &str, at: usize) -> Range<usize> {
    const BREAK: char = '\u{2028}';
    let at = text.floor_char_boundary(at);
    let start = text[..at].rfind(BREAK).map_or(0, |i| i + BREAK.len_utf8());
    let end = text[at..].find(BREAK).map_or(text.len(), |i| at + i);
    let (before, after) = (&text[start..at], &text[at..end]);
    if before.trim().is_empty() && after.trim().is_empty() {
        let word = last_word(&text[..at]);
        return if word.is_empty() { first_word(text) } else { word };
    }
    let word = last_word(before);
    let word = start + word.start..start + word.end;
    if word.is_empty() {
        if let Some(change) = change
            && let Edit::Deleted(words) = change
        {
            let spaces = &after[..after.len() - after.trim_start().len()];
            *change = Edit::DeletedBefore(std::mem::take(words) + spaces);
        }
        let word = first_word(after);
        return at + word.start..at + word.end;
    }
    let gap = &text[word.end..at];
    if let Some(Edit::Deleted(words)) = change {
        if after.trim().is_empty() {
            // Spaces at the end of a paragraph go away.
            words.insert_str(0, gap);
        } else if let Some(rest) = words.strip_suffix(gap) {
            // "was |very |cold" is the same as "was| very| cold".
            *words = format!("{gap}{rest}");
        } else {
            return word.start..at;
        }
    }
    word
}
