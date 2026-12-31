//! Where the change was that is undone. Undo belongs to the app and the cursor to one of
//! several editors, so they leave each other word in the memory of the window.

use super::{Cursor, Editor, Reveal};
use eframe::egui::{Context, Id};
use loom_core::{Place, Pos, Text, TextRef};

/// The editor that had the keyboard last, and its cursor.
#[derive(Clone, Copy)]
struct Last {
    editor: Id,
    place: (TextRef, Pos),
}

/// A place for whoever shows the text.
#[derive(Clone, Copy)]
struct Wanted {
    place: (TextRef, Pos),
    since: u64,
}

/// Frames in which only the editor she used last may answer, and then any other.
const FIRST: u64 = 2;
const PATIENCE: u64 = 5;

fn last_id() -> Id {
    Id::unique("editor-used-last")
}
fn wanted_id() -> Id {
    Id::unique("editor-place-wanted")
}

/// The cursor of the editor that was used last.
pub fn last_place(ctx: &Context) -> Place {
    ctx.data(|d| d.get_temp::<Last>(last_id())).map(|l| l.place)
}
/// Puts the cursor there in the editor that shows this text, now or in the next frame.
pub fn go_back_to(ctx: &Context, place: (TextRef, Pos)) {
    let since = ctx.cumulative_frame_nr();
    ctx.data_mut(|d| d.insert_temp(wanted_id(), Wanted { place, since }));
    ctx.request_repaint();
}
/// Another book: nothing of the last one is worth going back to.
pub fn forget(ctx: &Context) {
    ctx.data_mut(|d| {
        d.remove::<Last>(last_id());
        d.remove::<Wanted>(wanted_id());
    });
}

/// The end of what is different in `new`.
pub fn end_of_change(old: &Text, new: &Text) -> Option<Pos> {
    if old == new {
        return None;
    }
    let (a, b) = (old.paras(), new.paras());
    let same = a.iter().rev().zip(b.iter().rev()).take_while(|(x, y)| x == y).count();
    let Some(para) = b.len().checked_sub(same + 1) else { return Some(new.start()) };
    let text = &b[para].text;
    let before = a.len().checked_sub(same + 1).map_or("", |i| &a[i].text);
    // Where the ends of both paragraphs begin to be the same.
    let tail: usize = text
        .chars()
        .rev()
        .zip(before.chars().rev())
        .take_while(|(x, y)| x == y)
        .map(|(c, _)| c.len_utf8())
        .sum();
    // “aa” that became “aaa” has the same end and the same start; the change is not before that.
    let head: usize =
        text.chars().zip(before.chars()).take_while(|(x, y)| x == y).map(|(c, _)| c.len_utf8()).sum();
    let head = if a.len() == b.len() { head } else { 0 };
    Some(new.clamp(Pos::new(para, (text.len() - tail).max(head))))
}

impl Editor {
    pub(super) fn note_place(&self, ctx: &Context, editor: Id) {
        if let Some(place) = self.place() {
            ctx.data_mut(|d| d.insert_temp(last_id(), Last { editor, place }));
        }
    }
    pub(super) fn answer_undo(&mut self, ctx: &Context, editor: Id, texts: &[TextRef]) {
        let Some(wanted) = ctx.data(|d| d.get_temp::<Wanted>(wanted_id())) else { return };
        let age = ctx.cumulative_frame_nr().saturating_sub(wanted.since);
        if age > PATIENCE {
            return ctx.data_mut(|d| d.remove::<Wanted>(wanted_id()));
        }
        let (text, pos) = wanted.place;
        if !texts.contains(&text) {
            return;
        }
        let last = ctx.data(|d| d.get_temp::<Last>(last_id()));
        let mine = last.is_some_and(|l| l.editor == editor);
        if !mine && age <= FIRST && last.is_some_and(|l| l.place.0 == text) {
            return ctx.request_repaint();
        }
        self.put(Cursor::at(text, pos), Reveal::Around);
        self.wants_focus |= mine;
        ctx.data_mut(|d| d.remove::<Wanted>(wanted_id()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_of_a_change_is_found() {
        let end = |old: &str, new: &str| end_of_change(&old.into(), &new.into());
        assert_eq!(end("Kış", "Kış"), None);
        assert_eq!(end("Bir üç", "Bir iki üç"), Some(Pos::new(0, "Bir iki".len())));
        assert_eq!(end("aa", "aaa"), Some(Pos::new(0, 2)));
        assert_eq!(end("Bir\nİki", "Bir"), Some(Pos::new(0, 3)));
        assert_eq!(end("Bir\nÜç", "Bir\nİki\nÜç"), Some(Pos::new(1, "İki".len())));
        assert_eq!(end("ığüş", "ış"), Some(Pos::new(0, "ı".len())));
        assert_eq!(end("", "ş"), Some(Pos::new(0, 2)));
    }
}
