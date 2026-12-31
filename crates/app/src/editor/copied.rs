//! What was copied or cut last, with its formats. It may be pasted into another project, where the
//! ids of its pictures and comments belong to something else.

use super::remarks::is_marked;
use eframe::egui::{Context, Id};
use loom_core::{Asset, AssetId, Book, Comment, CommentId, ParaKind, Text};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// One for all editors of the window.
#[derive(Clone)]
pub struct Copied {
    /// As it is on the clipboard.
    plain: String,
    pub part: Text,
    book: String,
    pictures: BTreeMap<AssetId, Asset>,
    comments: BTreeMap<CommentId, Comment>,
    /// Comments that are still on other words of the book.
    shared: BTreeSet<CommentId>,
}

impl Copied {
    fn id() -> Id {
        Id::unique("editor-copied")
    }
    /// `book` is as it was before `part` was cut.
    pub fn new(book: &Book, plain: String, part: Text) -> Self {
        let pictures = part.paras().iter().filter_map(|p| match p.kind {
            ParaKind::Image(id) => Some((id, book.assets.get(&id)?.clone())),
            _ => None,
        });
        let comments = part.comments().into_iter();
        Self {
            plain,
            book: book.uid.clone(),
            pictures: pictures.collect(),
            comments: comments.filter_map(|id| Some((id, book.comments.get(&id)?.clone()))).collect(),
            shared: BTreeSet::new(),
            part,
        }
    }
    /// Call after cutting: a comment goes back to its words once, unless it was on others as well.
    pub fn is_cut_from(&mut self, book: &Book) {
        self.shared = self.comments.keys().copied().filter(|id| is_marked(book, *id)).collect();
    }
    pub fn keep(self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(Self::id(), self));
    }
    /// If the clipboard still has it.
    pub fn find(ctx: &Context, plain: &str) -> Option<Self> {
        ctx.data(|d| d.get_temp::<Self>(Self::id())).filter(|c| c.plain == plain)
    }

    /// Makes `part` a text of this book, which gets the pictures and comments it does not have.
    pub fn bring(&self, mut part: Text, book: &mut Book) -> Text {
        let own = !self.book.is_empty() && self.book == book.uid;
        let mut comments = BTreeMap::new();
        for (id, comment) in part.comments().into_iter().filter_map(|id| Some((id, self.comments.get(&id)?)))
        {
            if !own || book.comments.get(&id) != Some(comment) {
                let new: CommentId = book.new_id();
                book.comments.insert(new, comment.clone());
                comments.insert(id, new);
            } else if self.shared.contains(&id) || !is_marked(book, id) {
                comments.insert(id, id);
            }
        }
        part.change_comments(&|id| comments.get(&id).copied());

        let mut pictures = BTreeMap::new();
        for i in 0..part.paras().len() {
            let ParaKind::Image(id) = part.para(i).kind else { continue };
            let here = book.assets.get(&id).map(|a| &a.bytes);
            let kind =
                match self.pictures.get(&id) {
                    Some(asset) if here == Some(&asset.bytes) => continue,
                    Some(asset) => ParaKind::Image(*pictures.entry(id).or_insert_with(|| {
                        book.add_asset(&asset.name, &asset.mime, Arc::clone(&asset.bytes))
                    })),
                    None if own => continue,
                    // It was missing there already; its caption is still worth something.
                    None => ParaKind::Body,
                };
            part.para_mut(i).kind = kind;
        }
        part
    }
}
