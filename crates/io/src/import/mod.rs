//! Reading manuscripts and tables made with other programs.
//!
//! Every reader returns a [`Manuscript`] or [`Workbook`] first, so that the app can show a
//! preview. Only `add_to_book` and `apply` change a book.

mod apply;
mod archive;
mod dates;
mod docx;
mod encoding;
pub(crate) mod fountain;
mod markdown;
mod notice;
mod parts;
mod pieces;
mod plain;
mod remarks;
mod split;
mod styles;
mod words;
mod xlsx;

pub use apply::apply;
pub use docx::read_docx;
pub use fountain::read_fountain;
pub use markdown::read_markdown;
pub use notice::{Notice, Office, Problem};
pub use plain::read_text;
pub use xlsx::{Column, Mapping, Sheet, Target, Workbook, guess_mapping, read_xlsx};

use loom_core::{AssetId, Book, Comment, CommentId, Node, NodeId, NodeKind, Para, ParaKind, Text};
use std::sync::Arc;

/// An imported manuscript, already split into chapters and scenes.
#[derive(Clone, Debug, Default)]
pub struct Manuscript {
    pub title: String,
    pub author: String,
    pub chapters: Vec<Chapter>,
    /// Images used in the text. [`loom_core::AssetId`]`(n)` in the text means `images[n]`.
    pub images: Vec<Image>,
    /// Comments, and tracked changes of a Word file. [`loom_core::CommentId`]`(n)` in the text
    /// means `comments[n]`.
    pub comments: Vec<Comment>,
    /// What came differently or not at all.
    pub notes: Vec<Notice>,
}
#[derive(Clone, Debug, Default)]
pub struct Chapter {
    /// The part this chapter starts, if any.
    pub part: Option<String>,
    pub title: String,
    pub scenes: Vec<Text>,
}
#[derive(Clone, Debug)]
pub struct Image {
    pub name: String,
    pub mime: String,
    pub bytes: Arc<[u8]>,
}

impl Manuscript {
    pub fn word_count(&self) -> usize {
        self.chapters.iter().flat_map(|c| &c.scenes).map(Text::word_count).sum()
    }
    /// Adds everything after the existing chapters of a volume and returns the new parts and
    /// chapters on its top level. A volume that is still empty takes over title and author and
    /// loses its empty chapter.
    pub fn add_to_book(self, book: &mut Book, volume: NodeId) -> Vec<NodeId> {
        if clear_if_empty(book, volume) {
            let info = &mut book.volume_mut(volume).info;
            for (own, new) in [(&mut info.title, self.title), (&mut info.author, self.author)] {
                if !new.is_empty() {
                    *own = new;
                }
            }
        }
        let images: Vec<AssetId> =
            self.images.into_iter().map(|i| book.add_asset(&i.name, &i.mime, i.bytes)).collect();
        let comments: Vec<CommentId> = self
            .comments
            .into_iter()
            .map(|comment| {
                let id = book.new_id();
                book.comments.insert(id, comment);
                id
            })
            .collect();

        let mut added = vec![];
        let mut part = None;
        for chapter in self.chapters {
            if let Some(title) = chapter.part {
                part = Some(add(book, volume, NodeKind::Part, &title));
                added.extend(part);
            }
            let id = add(book, part.unwrap_or(volume), NodeKind::Chapter, &chapter.title);
            if part.is_none() {
                added.push(id);
            }
            for mut text in chapter.scenes {
                renumber(&mut text, &images, &comments);
                let scene = add(book, id, NodeKind::Scene, "");
                book.node_mut(scene).text = text;
            }
        }
        added
    }
}

/// Adds a node at the end of `parent`, which takes this kind.
fn add(book: &mut Book, parent: NodeId, kind: NodeKind, title: &str) -> NodeId {
    book.add_node(parent, usize::MAX, kind, title).expect("the parent takes this kind")
}

/// Changes image and comment numbers of a manuscript to the ids in the book.
fn renumber(text: &mut Text, images: &[AssetId], comments: &[CommentId]) {
    for i in 0..text.paras().len() {
        let p = text.para(i);
        if let ParaKind::Image(n) = p.kind {
            // A picture that is missing leaves its caption.
            text.para_mut(i).kind =
                images.get(n.0 as usize).map_or(ParaKind::Body, |id| ParaKind::Image(*id));
        }
    }
    each_comment(text, &|n| comments.get(n.0 as usize).copied());
}

/// Changes the numbers of all comments, also in footnotes and cells.
fn each_comment(text: &mut Text, new: &dyn Fn(CommentId) -> Option<CommentId>) {
    let has = |p: &Para| p.marks.iter().any(|m| m.format.comment.is_some());
    let inner: Vec<_> =
        text.inners().filter(|(_, t)| t.paras().iter().any(|p| has(p))).map(|t| t.0).collect();
    for at in inner {
        if let Some(t) = text.inner_mut(at) {
            each_comment(t, new);
        }
    }
    for i in 0..text.paras().len() {
        if has(text.para(i)) {
            let p = text.para_mut(i);
            p.format_range(0..p.text.len(), |f| f.comment = f.comment.and_then(new));
        }
    }
}

/// Removes the blank chapter of a volume in which nothing was written yet.
fn clear_if_empty(book: &mut Book, volume: NodeId) -> bool {
    let blank = |id: &NodeId| {
        let n = book.node(*id);
        *n == Node { kind: n.kind, children: n.children.clone(), ..Node::default() }
    };
    let empty = book.walk_in(volume).iter().all(|(_, id)| blank(id));
    if empty {
        let had_trash = !book.trash().is_empty();
        for id in book.children(volume).to_vec() {
            book.trash_node(id);
        }
        // Something the author deleted herself stays in the trash.
        if !had_trash {
            book.empty_trash();
        }
    }
    empty
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{Format, Language};

    fn manuscript() -> Manuscript {
        let mut words = Para::plain("One ");
        words.push("two", Format { comment: Some(CommentId(0)), ..Format::default() });
        let picture = Para::of(ParaKind::Image(AssetId(0)), "Map");
        let chapter = |part: Option<&str>, title: &str, text: Text| Chapter {
            part: part.map(Into::into),
            title: title.into(),
            scenes: vec![text, "Last".into()],
        };
        Manuscript {
            title: "Tuz".into(),
            chapters: vec![
                chapter(None, "Prolog", "p".into()),
                chapter(Some("I"), "", vec![words, picture].into()),
                chapter(None, "Deniz", "d".into()),
            ],
            images: vec![Image { name: "m.png".into(), mime: "image/png".into(), bytes: vec![1].into() }],
            comments: vec![Comment { text: "Why?".into(), ..Comment::default() }],
            ..Manuscript::default()
        }
    }

    #[test]
    fn an_empty_book_becomes_the_manuscript() {
        let mut b = Book::new("", "Ela", Language::Turkish);
        let v = b.first();
        let added = manuscript().add_to_book(&mut b, v);
        b.check();
        assert_eq!((b.volume(v).info.title.as_str(), b.volume(v).info.author.as_str()), ("Tuz", "Ela"));
        assert_eq!(b.children(b.first()), added);
        assert_eq!((added.len(), b.children(added[1]).len(), b.scenes().len()), (2, 2, 6));
        assert!(b.trash().is_empty());
        let text = &b.node(b.scenes()[2]).text;
        let id = text.para(0).marks[0].format.comment.unwrap();
        assert_eq!(b.comments[&id].text, "Why?");
        let ParaKind::Image(id) = text.para(1).kind else { panic!("no image") };
        assert_eq!(b.assets[&id].name, "m.png");
    }

    #[test]
    fn a_started_book_keeps_everything() {
        let mut b = Book::new("Mine", "", Language::EnglishUs);
        let (old, scene) = (b.children(b.first())[0], b.scenes()[0]);
        b.node_mut(scene).text = "Words".into();
        let v = b.first();
        let first = manuscript().add_to_book(&mut b, v);
        let second = manuscript().add_to_book(&mut b, v);
        b.check();
        assert_eq!(b.volume(b.first()).info.title, "Mine");
        assert_eq!(b.children(b.first()), [&[old][..], &first, &second].concat());
        assert_eq!((b.comments.len(), b.assets.len()), (2, 2));
    }
}
