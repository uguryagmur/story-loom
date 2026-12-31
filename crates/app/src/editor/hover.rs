//! What an editor did or said about the words under the mouse.

use super::{
    Editor,
    remarks::{self, Found},
};
use crate::{app::date_and_time, cx::Cx, i18n::tr, icons, theme::Theme, widgets};
use eframe::egui::{Color32, Response, Ui};
use loom_core::{Comment, Edit, Pos, TextRef};

/// Who made a comment, and when.
pub fn who(comment: &Comment) -> String {
    let when = date_and_time(&comment.created);
    match comment.from.as_ref().map(|r| r.author.trim()).filter(|a| !a.is_empty()) {
        Some(author) => format!("{author} · {when}"),
        None => when,
    }
}
/// What a change did, in a line with its colour. The words that were put in stand in the text.
pub fn what(t: &Theme, comment: &Comment) -> Option<(&'static str, String, Color32)> {
    let one_line = |words: &str| words.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(match comment.from.as_ref()?.change.as_ref()? {
        Edit::Inserted => (icons::PLUS, tr("Put in##words, by an editor").into(), t.good),
        Edit::Deleted(words) | Edit::DeletedBefore(words) => {
            (icons::X, tr!("Taken out: “{words}”", words = one_line(words)), t.danger)
        }
        Edit::Replaced(words) => {
            (icons::PENCIL, tr!("Instead of “{words}”", words = one_line(words)), t.good)
        }
    })
}

impl Editor {
    pub(super) fn remark_tip(&self, ui: &Ui, cx: &Cx, r: &Response) {
        let Some(id) = self.under_mouse.take().filter(|_| r.hovered() && !ui.input(|i| i.pointer.any_down()))
        else {
            return;
        };
        let Some(comment) = cx.book.comments.get(&id).filter(|c| c.from.is_some()) else { return };
        let t = cx.theme;
        r.clone().on_hover_ui_at_pointer(|ui| {
            ui.set_max_width(320.0);
            ui.spacing_mut().item_spacing.y = 4.0;
            if let Some((_, change, color)) = what(&t, comment) {
                ui.label(widgets::text(change, 13.0, 600.0, color));
            }
            if !comment.text.trim().is_empty() {
                ui.label(widgets::text(comment.text.trim(), 13.0, 400.0, t.text));
            }
            ui.label(widgets::text(who(comment), 11.5, 400.0, t.muted));
        });
    }

    /// The change of an editor at the cursor.
    pub(super) fn change_at(&self, cx: &Cx) -> Option<Found> {
        let c = self.cursor?;
        let para = cx.book.text(c.text)?.paras().get(c.head.para)?;
        let mark = para.marks.iter().find(|m| {
            (m.start..=m.end).contains(&c.head.byte)
                && m.format.comment.is_some_and(|id| remarks::is_change(cx.book, id))
        })?;
        remarks::in_text(cx.book, c.text)
            .into_iter()
            .find(|f| Some(f.id) == mark.format.comment && f.at == c.text)
    }
    pub(super) fn settle_change(&mut self, cx: &mut Cx, f: &Found, keep: bool) {
        cx.history.end_run();
        let label = if keep { "keep change" } else { "take back change" };
        let end = cx.edit_run(label, self.place(), |b| match keep {
            true => {
                remarks::keep(b, f);
                None
            }
            false => remarks::take_back(b, f),
        });
        cx.history.end_run();
        if let Some(pos) = end {
            self.go_near(f.at, pos);
        }
        self.wants_focus = true;
    }
    fn go_near(&mut self, at: TextRef, pos: Pos) {
        if self.cursor.is_some_and(|c| c.text == at) {
            self.put(super::Cursor::at(at, pos), super::Reveal::Near);
        }
    }
}
