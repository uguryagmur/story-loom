//! What came with the words of a manuscript, and what the author should know about the rest.

use super::Item;
use crate::{
    i18n::{count, tr},
    icons,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use loom_core::{Comment, ParaKind, Text};
use loom_io::import::Notice;
use std::collections::BTreeSet;

/// Footnotes, tables, comments and tracked changes of the chapters that stay.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Came {
    pub screenplay: bool,
    pub footnotes: usize,
    pub tables: usize,
    pub comments: usize,
    /// Tracked changes, each of which is a comment.
    pub changes: usize,
}

impl Came {
    pub(super) fn count<'a>(chapters: impl Iterator<Item = &'a Item>, comments: &[Comment]) -> Self {
        let mut out = Self::default();
        let mut said = BTreeSet::new();
        for text in chapters.flat_map(|c| &c.scenes).map(|s| &s.text) {
            for p in text.paras() {
                out.screenplay |= matches!(p.kind, ParaKind::Screen(_));
                out.footnotes += p.notes.len();
                out.tables += usize::from(p.table.is_some());
            }
            said.extend(comments_in(text));
        }
        let change = |c: &&Comment| c.from.as_ref().is_some_and(|f| f.change.is_some());
        let all = || said.iter().filter_map(|id| comments.get(id.0 as usize));
        out.changes = all().filter(change).count();
        out.comments = all().count() - out.changes;
        out
    }

    /// Of several files together.
    pub fn and(self, other: Self) -> Self {
        Self {
            screenplay: self.screenplay || other.screenplay,
            footnotes: self.footnotes + other.footnotes,
            tables: self.tables + other.tables,
            comments: self.comments + other.comments,
            changes: self.changes + other.changes,
        }
    }

    /// Each with its icon; nothing for what is not there.
    fn list(&self) -> Vec<(&'static str, String)> {
        let changes = count!(self.changes, "{n} tracked change", "{n} tracked changes");
        let screenplay = (icons::SCROLL, usize::from(self.screenplay), tr("A screenplay").into());
        let all = [
            screenplay,
            (icons::PILCROW, self.footnotes, count!(self.footnotes, "{n} footnote", "{n} footnotes")),
            (icons::TABLE_2, self.tables, count!(self.tables, "{n} table", "{n} tables")),
            (icons::MESSAGE_SQUARE, self.comments, count!(self.comments, "{n} comment", "{n} comments")),
            (icons::GIT_COMPARE_ARROWS, self.changes, changes),
        ];
        all.into_iter().filter(|a| a.1 > 0).map(|(icon, _, words)| (icon, words)).collect()
    }

    pub fn ui(&self, ui: &mut Ui, t: &Theme) {
        let list = self.list();
        if list.is_empty() {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            for (i, (icon, words)) in list.into_iter().enumerate() {
                if i > 0 {
                    ui.add_space(10.0);
                }
                ui.label(widgets::text(icon, 13.0, 400.0, t.accent));
                ui.label(widgets::text(words, 13.0, 500.0, t.text));
            }
        });
    }
}

/// Every comment on a text and on its footnotes and tables.
pub fn comments_in(text: &Text) -> impl Iterator<Item = loom_core::CommentId> {
    let texts = std::iter::once(text).chain(text.inners().map(|i| i.1));
    texts.flat_map(|t| t.paras()).flat_map(|p| &p.marks).filter_map(|m| m.format.comment)
}

/// What came differently or not at all, one sentence for each.
pub fn notices(ui: &mut Ui, t: &Theme, list: &[Notice]) {
    ui.spacing_mut().item_spacing.y = 3.0;
    for notice in list {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 7.0;
            ui.label(widgets::text(icons::INFO, 13.0, 400.0, t.accent));
            ui.add(Label::new(widgets::text(sentence(notice), 12.5, 400.0, t.muted)).wrap());
        });
    }
}

pub fn sentence(notice: &Notice) -> String {
    use Notice::*;
    match notice {
        TablesAsText(n) => count!(
            *n,
            "{n} table only drew a frame around text, so its words are ordinary text now.",
            "{n} tables only drew a frame around text, so their words are ordinary text now."
        ),
        FootnotesInBrackets(n) => count!(
            *n,
            "{n} footnote stands in brackets behind its word, because cells and captions have no footnotes.",
            "{n} footnotes stand in brackets behind their words, because cells and captions have no footnotes."
        ),
        ChangesAccepted => {
            tr("The text is as if every tracked change was accepted. Each change is a comment in its place.")
                .into()
        }
        FormatsChanged(n) => count!(
            *n,
            "{n} tracked change of the formatting was accepted and has no comment.",
            "{n} tracked changes of the formatting were accepted and have no comments."
        ),
        PicturesLeftOut(n) => count!(
            *n,
            "{n} picture was left out. Only PNG and JPEG pictures can be taken over.",
            "{n} pictures were left out. Only PNG and JPEG pictures can be taken over."
        ),
        PicturesDescribed(n) => count!(
            *n,
            "{n} picture is not in this file. Its description is in the text instead.",
            "{n} pictures are not in this file. Their descriptions are in the text instead."
        ),
        Symbols(n) => count!(
            *n,
            "{n} symbol from a special font may look different.",
            "{n} symbols from a special font may look different."
        ),
        DocumentsLeftOut(n) => count!(
            *n,
            "{n} document inside the file could not be read.",
            "{n} documents inside the file could not be read."
        ),
        ContentsLeftOut => tr("The table of contents was left out. StoryLoom makes its own.").into(),
        HeadersLeftOut(words) => tr!(
            "Headers and footers were left out, because the printed book gets its own: {words}",
            words = words.join(" · ")
        ),
        HiddenTextShown => tr("Hidden text can be seen now.").into(),
        DetailsLeftOut(lines) => {
            tr!("These lines at the top were left out: {lines}", lines = lines.join(" · "))
        }
        PagesAsScenes(n) => count!(
            *n,
            "{n} page break inside a chapter starts a new scene.",
            "{n} page breaks inside chapters start new scenes."
        ),
        LinesAsScenes(n) => count!(
            *n,
            "A new scene starts after {n} single empty line.",
            "New scenes start after {n} single empty lines."
        ),
        LinesLeftOut(n) => count!(
            *n,
            "{n} empty line was left out. If it separated two scenes, split the scene there.",
            "{n} single empty lines were left out. If they separated scenes, split the scenes there."
        ),
        FrontInChapter => tr("The text before the first chapter is its first scene now.").into(),
        LostComment(words) => tr!("A comment has no place in the text: “{comment}”", comment = words),
        LostFootnote(words) => tr!("A footnote has no place in the text: “{footnote}”", footnote = words),
    }
}

#[cfg(test)]
mod tests {
    use super::{Notice::*, *};

    #[test]
    fn every_notice_is_a_sentence_with_its_numbers_and_words() {
        for n in [1, 3] {
            let counted = [
                TablesAsText(n),
                FootnotesInBrackets(n),
                FormatsChanged(n),
                PicturesLeftOut(n),
                PicturesDescribed(n),
                Symbols(n),
                DocumentsLeftOut(n),
                PagesAsScenes(n),
                LinesAsScenes(n),
                LinesLeftOut(n),
            ];
            for notice in &counted {
                let said = sentence(notice);
                assert!(said.contains(&n.to_string()) && !said.contains('{'), "{said}");
            }
        }
        for notice in [ChangesAccepted, ContentsLeftOut, HiddenTextShown, FrontInChapter] {
            assert!(!sentence(&notice).contains('{'));
        }
        let two = || vec!["Işık".into(), "Ağaç".into()];
        for notice in [HeadersLeftOut(two()), DetailsLeftOut(two())] {
            assert!(sentence(&notice).ends_with("Işık · Ağaç"));
        }
        for notice in [LostComment("Işık".into()), LostFootnote("Işık".into())] {
            assert!(sentence(&notice).ends_with("“Işık”"));
        }
    }
}
