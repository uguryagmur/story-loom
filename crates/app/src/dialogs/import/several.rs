//! Several manuscripts at once: every file becomes a book of the series.

use super::{
    Added, footer, main_button,
    manuscript::{Plan, came::Came, is_empty},
    read::Found,
};
use crate::{
    cx::Cx,
    i18n::{count, tr},
    icons,
    theme::{Theme, mix},
    views::publish::books::{Shelved, spine},
    views::write::volume::length,
    widgets,
};
use eframe::egui::*;
use loom_core::{Book, Language, NodeId, Rgb, lang};

const ROW: f32 = 58.0;
const GAP: f32 = 6.0;

/// A file and what was found in it, or why it cannot be used.
pub type Read = (String, Result<Found, String>);

pub struct Several {
    files: Vec<File>,
    /// Files that are not manuscripts, each with the reason.
    others: Vec<(String, String)>,
    series: String,
}

struct File {
    name: String,
    plan: Box<Plan>,
    keep: bool,
}

/// What an author presses beside a file.
enum Act {
    Keep(usize),
    /// Changes places with the one after it.
    Swap(usize),
}

impl Several {
    /// `Err` with a reason if no file has a text in it.
    pub fn new(read: Vec<Read>, language: Language) -> Result<Self, String> {
        let (mut files, mut others) = (vec![], vec![]);
        for (name, found) in read {
            match found {
                Ok(Found::Manuscript(mut plan)) => {
                    if plan.title.trim().is_empty() {
                        plan.title = plan.stand_in().into();
                    }
                    files.push(File { name, plan, keep: true });
                }
                Ok(Found::Tables(_)) => {
                    others.push((
                        name,
                        tr("Tables are for the whole series. Import them by themselves.").into(),
                    ));
                }
                Err(why) => others.push((name, why)),
            }
        }
        if files.is_empty() {
            let reasons: Vec<_> = others.iter().map(|(name, why)| format!("{name}: {why}")).collect();
            return Err(reasons.join("\n"));
        }
        files.sort_by_cached_key(|f| natural(&lang::lower(language, &f.name)));
        Ok(Self { files, others, series: String::new() })
    }

    fn kept(&self) -> impl Iterator<Item = &File> {
        self.files.iter().filter(|f| f.keep)
    }

    /// Adds every file as a book of its own, in one step for undo.
    pub fn apply(&self, cx: &mut Cx) -> Added {
        let blank = blank(cx.book);
        let added = cx.edit("import", |b| {
            let mut sum = Added::default();
            for (i, file) in self.kept().enumerate() {
                let new = file.plan.add_to(b, blank.filter(|_| i == 0));
                sum.books += 1;
                sum.parts += new.parts;
                sum.chapters += new.chapters;
                sum.scenes += new.scenes;
                sum.words += new.words;
                sum.first_node = sum.first_node.or(new.first_node);
            }
            let series = self.series.trim();
            if b.is_series() && !series.is_empty() {
                b.title = series.into();
            }
            sum
        });
        if let Some(first) = added.first_node {
            cx.open_volume(cx.book.volume_of(first));
        }
        added
    }

    /// Returns whether she wants to import them, or to go back.
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, height: f32) -> Option<bool> {
        let t = cx.theme;
        let bottom = ui.cursor().top() + height;
        let there = if blank(cx.book).is_some() { 0 } else { cx.book.volumes().len() };
        let after = match there {
            0 => tr("Every file becomes a book. Set the titles and the order right here."),
            1 => tr("Every file becomes a book after the one that is already there."),
            _ => tr("Every file becomes a book after the ones that are already there."),
        };
        ui.add(Label::new(widgets::text(after, 13.0, 400.0, t.muted)).wrap());
        let books = self.kept().count();
        if cx.book.title.trim().is_empty() && there + books > 1 {
            ui.horizontal(|ui| {
                ui.label(widgets::text(tr("Name of the series"), 12.5, 600.0, t.muted));
                widgets::field(ui, tr("Name of the series"), tr("All books together"), &mut self.series);
            });
        }
        self.kept().map(|f| f.plan.came).fold(Came::default(), Came::and).ui(ui, &t);
        let mut act = None;
        let room = (bottom - ui.cursor().top() - super::FOOTER - 8.0).max(ROW * 2.0);
        ScrollArea::vertical().max_height(room).min_scrolled_height(room).auto_shrink([false, true]).show(
            ui,
            |ui| {
                ui.spacing_mut().item_spacing.y = GAP;
                let (mut number, last) = (there, self.files.len() - 1);
                for (i, file) in self.files.iter_mut().enumerate() {
                    number += usize::from(file.keep);
                    act = row(ui, cx, file, number, i, i == last).or(act.take());
                }
                self.others(ui, &t);
            },
        );
        match act {
            Some(Act::Keep(i)) => self.files[i].keep = !self.files[i].keep,
            Some(Act::Swap(i)) => self.files.swap(i, i + 1),
            None => {}
        }
        let mut out = None;
        footer(ui, |ui| {
            ui.add_enabled_ui(books > 0, |ui| {
                let label = count!(books, "Import {n} book", "Import {n} books");
                if main_button(ui, &t, icons::IMPORT, &label).clicked() {
                    out = Some(true);
                }
            });
            if widgets::secondary(ui, &t, "", tr("Choose other files")).clicked() {
                out = Some(false);
            }
        });
        out
    }

    /// What was not taken over, of files that are no manuscripts and of those that are.
    fn others(&self, ui: &mut Ui, t: &Theme) {
        let left = self
            .others
            .iter()
            .map(|(name, why)| tr!("“{file}” is left out. {reason}", file = name, reason = why));
        let told = self
            .kept()
            .flat_map(|f| f.plan.told().map(move |s| tr!("“{file}”: {notice}", file = f.name, notice = s)));
        for words in left.chain(told) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                ui.label(widgets::text(icons::INFO, 13.0, 400.0, t.accent));
                ui.add(Label::new(widgets::text(words, 12.5, 400.0, t.muted)).wrap());
            });
        }
    }
}

/// The only book of a project in which nothing was written yet.
fn blank(book: &Book) -> Option<NodeId> {
    Some(book.first()).filter(|v| !book.is_series() && is_empty(book, *v))
}

fn row(ui: &mut Ui, cx: &Cx, file: &mut File, number: usize, i: usize, last: bool) -> Option<Act> {
    const FACTS: f32 = 200.0;
    const BUTTONS: f32 = 100.0;
    let t = &cx.theme;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let back = if file.keep { t.panel } else { mix(t.panel, t.raised, 0.6) };
    ui.painter().rect(rect, 10.0, back, Stroke::new(1.0, t.line), StrokeKind::Inside);
    let y = rect.center().y;
    if file.keep {
        let book = Shelved { id: NodeId(0), name: String::new(), number, color: Rgb::nth(number) };
        spine(ui, ui.painter(), t, rect.left() + 14.0, y, &book);
    }
    let buttons = Rect::from_min_max(pos2(rect.right() - BUTTONS - 6.0, rect.top()), rect.right_bottom());
    let facts = buttons.left() - FACTS;
    let title = Rect::from_min_max(pos2(rect.left() + 44.0, y - 14.0), pos2(facts - 14.0, y + 14.0));
    let hint = file.plan.stand_in().to_owned();
    ui.scope_builder(UiBuilder::new().max_rect(title), |ui| {
        ui.add_enabled_ui(file.keep, |ui| {
            let name = tr!("Title of {file}", file = file.name);
            widgets::field(ui, &name, &hint, &mut file.plan.title);
        });
    });
    let (size, name) = if file.keep { (t.text, t.muted) } else { (t.faint, t.faint) };
    let words = length(cx.book.language, file.plan.words());
    let shown = widgets::line(ui, widgets::text(words, 13.0, 550.0, size), FACTS - 8.0);
    widgets::paint_line(ui, facts, y - 9.0, shown);
    let shown = widgets::line(ui, widgets::text(&file.name, 12.0, 400.0, name), FACTS - 8.0);
    widgets::paint_line(ui, facts, y + 10.0, shown);

    let mut act = None;
    let place = UiBuilder::new().max_rect(buttons).layout(Layout::right_to_left(Align::Center));
    ui.scope_builder(place, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let (icon, hint) = if file.keep {
            (icons::EYE, tr("Leave this book out"))
        } else {
            (icons::EYE_OFF, tr("Take this book in again"))
        };
        if widgets::icon_button(ui, t, icon, hint, false).clicked() {
            act = Some(Act::Keep(i));
        }
        ui.add_enabled_ui(!last, |ui| {
            if widgets::icon_button(ui, t, icons::ARROW_DOWN, tr("One book later"), false).clicked() {
                act = Some(Act::Swap(i));
            }
        });
        ui.add_enabled_ui(i > 0, |ui| {
            if widgets::icon_button(ui, t, icons::ARROW_UP, tr("One book earlier"), false).clicked() {
                act = Some(Act::Swap(i - 1));
            }
        });
    });
    act
}

/// For sorting names with numbers in them: "Book 2" before "Book 10".
fn natural(name: &str) -> Vec<(String, u64)> {
    let mut out = vec![];
    let mut rest = name;
    while !rest.is_empty() {
        let digits = rest.find(|c: char| c.is_ascii_digit()).unwrap_or(rest.len());
        let (word, tail) = rest.split_at(digits);
        let end = tail.find(|c: char| !c.is_ascii_digit()).unwrap_or(tail.len());
        out.push((word.to_owned(), tail[..end].parse().unwrap_or(0)));
        rest = &tail[end..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_sorted_like_people_count() {
        let mut names = vec!["kitap 10.docx", "kitap 2.docx", "kitap 1 son.docx", "ada.docx", "3.docx"];
        names.sort_by_cached_key(|n| natural(n));
        assert_eq!(names, ["3.docx", "ada.docx", "kitap 1 son.docx", "kitap 2.docx", "kitap 10.docx"]);
        assert_eq!(natural("99999999999999999999999").len(), 1, "no number is too long");
    }
}
