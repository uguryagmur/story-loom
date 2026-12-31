//! What the screens share about the books of a series: the spine, the length, the menu and
//! the question before one goes to the trash.

use crate::{
    cx::{Cx, View},
    filter_bar::submenu,
    i18n::tr,
    icons,
    theme::{Theme, mix},
    tree,
    views::loom::color_of,
    widgets,
};
use eframe::egui::*;
use loom_core::{Book, NodeId, NodeKind};

/// The back of a cloth-bound book, with two raised bands.
pub fn spine(p: &Painter, t: &Theme, rect: Rect, color: Color32) {
    p.rect_filled(rect, (rect.width() * 0.28).min(4.0), color);
    let band = Stroke::new((rect.width() * 0.16).clamp(1.0, 2.0), mix(color, t.raised, 0.55));
    for y in [0.2, 0.8] {
        p.hline(rect.x_range(), rect.top() + rect.height() * y, band);
    }
}

/// The number of a book in its series, as in [`tree::rows`], without going through all scenes.
pub fn number(book: &Book, volume: NodeId) -> Option<usize> {
    let mut counted = book.volumes().iter().filter(|v| !book.node(**v).exclude);
    counted.position(|v| *v == volume).filter(|_| book.is_series()).map(|i| i + 1)
}

/// How much is written of a book, and how much of it the author wants.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Length {
    pub words: usize,
    pub goal: Option<usize>,
}
impl Length {
    pub fn of(cx: &mut Cx, volume: NodeId) -> Self {
        let goal = cx.book.node(volume).word_goal.filter(|g| *g > 0).map(|g| g as usize);
        Self { words: cx.counts.words(cx.book, volume), goal }
    }
    /// How far it is, from 0 to 1 and more.
    pub fn part(self) -> Option<f32> {
        self.goal.map(|g| self.words as f32 / g as f32)
    }
    /// "12,345 of 80,000 words"
    pub fn spoken(self) -> String {
        let words = widgets::number(self.words);
        match self.goal {
            Some(goal) => format!("{words} {} {} {}", tr("of"), widgets::number(goal), tr("words")),
            None if self.words == 1 => format!("1 {}", tr("word")),
            None => format!("{words} {}", tr("words")),
        }
    }
}

/// Shows the pages, details and formats of a book.
pub fn publish(cx: &mut Cx, volume: NodeId) {
    cx.open_volume(volume);
    cx.nav.view = View::Publish;
}

/// The part of a menu that is only about books.
pub fn menu(ui: &mut Ui, cx: &mut Cx, volume: NodeId) {
    let t = cx.theme;
    submenu(ui, &t, icons::PALETTE, tr("Colour"), |ui| {
        let mut color = color_of(cx.book, volume);
        if widgets::colors(ui, &t, &mut color) {
            cx.edit("colour of the book", |b| b.volume_mut(volume).color = Some(color));
            ui.close();
        }
    });
    let shelf = cx.book.volumes();
    let (at, last) = (shelf.iter().position(|v| *v == volume).unwrap_or(0), shelf.len() - 1);
    for (icon, name, possible, to) in [
        (icons::ARROW_UP, tr("Move up"), at > 0, at.saturating_sub(1)),
        // Counted before the move: after the next one.
        (icons::ARROW_DOWN, tr("Move down"), at < last, at + 2),
    ] {
        ui.add_enabled_ui(possible, |ui| {
            if widgets::menu_item(ui, &t, icon, name, None).clicked() {
                cx.edit("move", |b| b.move_volume(volume, to));
            }
        });
    }
    widgets::menu_line(ui, &t);
    if widgets::menu_item(ui, &t, icons::BOOK_UP, tr("Export this book"), None).clicked() {
        publish(cx, volume);
    }
}

/// The question before a whole book goes to the trash.
#[derive(Default)]
pub struct Farewell(Option<NodeId>);

impl Farewell {
    pub fn ask(&mut self, volume: NodeId) {
        self.0 = Some(volume);
    }
    /// Returns the book when the author says yes.
    pub fn ui(&mut self, ctx: &Context, cx: &mut Cx) -> Option<NodeId> {
        let rows = tree::rows(self.0.map(|_| &*cx.book)?);
        let row = self.0.and_then(|id| tree::find(&rows, id)).map(|i| rows[i]);
        let Some(row) = row.filter(|r| r.kind == NodeKind::Volume) else {
            self.0 = None;
            return None;
        };
        let head = format!("{} “{}”", tr("Move to the trash:"), tree::name(cx.book, row.id, row.number));
        let body = format!(
            "{} {}, {}. {}",
            tr("The book goes there with everything in it:"),
            scenes(cx.book.scenes_in(row.id).len()),
            Length { goal: None, ..Length::of(cx, row.id) }.spoken(),
            tr("Until you empty the trash, you can bring it back.")
        );
        let yes = widgets::confirm(ctx, &cx.theme, "trash-book", &head, &body, tr("Move to trash"))?;
        self.0 = None;
        yes.then_some(row.id)
    }
}

pub fn scenes(n: usize) -> String {
    format!("{n} {}", if n == 1 { tr("scene") } else { tr("scenes") })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;

    #[test]
    fn books_have_the_numbers_of_the_list() {
        let mut b = sample::series();
        assert_eq!(number(&sample::book(), sample::book().first()), None);
        let second = b.volumes()[1];
        b.node_mut(second).exclude = true;
        for r in tree::rows(&b).iter().filter(|r| r.kind == NodeKind::Volume) {
            assert_eq!(number(&b, r.id), r.number);
        }
        assert_eq!(number(&b, b.volumes()[2]), Some(2));
    }
}
