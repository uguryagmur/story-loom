//! What the screens share about the books of a series: the spine, the length, the menu and
//! the question before one goes to the trash.

use crate::{
    cx::{Cx, View},
    filter_bar::submenu,
    i18n::{count, msg, tr},
    icons,
    theme::{Theme, mix},
    tree, widgets,
};
use eframe::egui::*;
use loom_core::{Book, Language, NodeId, NodeKind};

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
    pub fn spoken(self, language: Language) -> String {
        match self.goal {
            Some(goal) => length_of(language, &widgets::number(self.words), goal),
            None => length(language, self.words),
        }
    }
}

/// "12,345 words", or characters in a language whose authors count those.
pub fn length(language: Language, n: usize) -> String {
    counted(n, language.counts_characters())
}
pub fn counted(n: usize, characters: bool) -> String {
    match characters {
        true => count!(n, "{n} character##length of a text", "{n} characters##length of a text"),
        false => count!(n, "{n} word", "{n} words"),
    }
}
/// "12,345 of 80,000 words"
pub fn length_of(language: Language, written: &str, goal: usize) -> String {
    match language.counts_characters() {
        true => count!(
            goal,
            "{written} of {n} character##length of a text",
            "{written} of {n} characters##length of a text",
            written = written
        ),
        false => count!(goal, "{written} of {n} word", "{written} of {n} words", written = written),
    }
}
/// What a large number counts; it stands above.
pub fn unit(language: Language, words: usize) -> String {
    match language.counts_characters() {
        true => count!(
            words,
            "character##below a large number: length of a text",
            "characters##below a large number: length of a text"
        ),
        false => count!(words, "word##below a large number", "words##below a large number"),
    }
}
/// What stands at the field for the goal, and in Undo.
pub fn goal_name(language: Language) -> (&'static str, &'static str) {
    match language.counts_characters() {
        true => (tr("Goal in characters##length of a text"), msg!("goal")),
        false => (tr("Word goal"), msg!("word goal")),
    }
}
pub fn scenes(n: usize) -> String {
    count!(n, "{n} scene", "{n} scenes")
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
        let mut color = tree::color_of(cx.book, volume);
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
                cx.edit("move##undo, a book, chapter or scene", |b| b.move_volume(volume, to));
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
        let head = tr!("Move “{name}” to the trash?", name = tree::name(cx.book, row.id, row.number));
        let body = tr!(
            "The book goes there with everything in it: {scenes}, {words}. Until you empty the trash, you can bring it back.",
            scenes = scenes(cx.book.scenes_in(row.id).len()),
            words = length(cx.book.language, cx.counts.words(cx.book, row.id))
        );
        let yes = widgets::confirm(ctx, &cx.theme, "trash-book", &head, &body, tr("Move to trash"))?;
        self.0 = None;
        yes.then_some(row.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;

    #[test]
    fn lengths_are_whole_sentences() {
        let spoken = |words, goal| Length { words, goal }.spoken(Language::Turkish);
        assert_eq!([spoken(1, None), spoken(1234, None)], ["1 word", "1,234 words"]);
        assert_eq!([spoken(0, Some(1)), spoken(1, Some(80_000))], ["0 of 1 word", "1 of 80,000 words"]);
        assert_eq!([scenes(1), scenes(2)], ["1 scene", "2 scenes"]);
        let spoken = |words, goal| Length { words, goal }.spoken(Language::Japanese);
        assert_eq!([spoken(1, None), spoken(1234, None)], ["1 character", "1,234 characters"]);
        assert_eq!(spoken(1, Some(120_000)), "1 of 120,000 characters");
    }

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
