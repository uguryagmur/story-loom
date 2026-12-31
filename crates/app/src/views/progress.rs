//! Goals and writing history.

mod charts;
pub mod date;
mod facts;
mod tapestry;
mod way;

use crate::{
    clock,
    cx::{Command, Cx},
    i18n::{self, count, tr},
    views::{publish::books, write::volume},
    widgets::{self, number, text},
};
use charts::Column;
use eframe::egui::*;
use facts::{Facts, duration, written};
use loom_core::{Book, Language, NodeId};

/// Days in the chart of the last weeks.
const RECENT: usize = 42;
/// Rows in the lists of shares.
const SHARES: usize = 6;

#[derive(Default)]
pub struct ProgressView {
    facts: Facts,
    /// The project, the book, the revision, the day and the language `facts` are from.
    of: Option<(String, Option<NodeId>, u64, String, Language)>,
    /// All books of a series together and not only one.
    all: bool,
}

impl ProgressView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.of.as_ref().is_some_and(|of| of.0 != cx.book.uid) {
            self.all = false;
        }
        let now = cx.volume();
        let volume = (!(self.all && cx.book.is_series())).then_some(now);
        let now = Some((cx.book.uid.clone(), volume, *cx.revision, clock::today(), i18n::language()));
        if self.of != now {
            self.facts = Facts::of(cx.book, volume, cx.counts, &clock::today());
            self.of = now;
        }
        let f = &self.facts;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let all = ui.available_rect_before_wrap();
            let width = (all.width() - 48.0).min(1080.0);
            let left = (all.center().x - width / 2.0).floor();
            let page = Rect::from_x_y_ranges(left..=left + width, all.top() + 24.0..=all.bottom());
            ui.scope_builder(UiBuilder::new().max_rect(page), |ui| {
                ui.spacing_mut().item_spacing.y = 16.0;
                let series = cx.book.is_series();
                if series {
                    scope(ui, cx, &mut self.all);
                }
                standing(ui, cx, f);
                if let Some(id) = volumes(ui, cx, f) {
                    cx.open_volume(id);
                    self.all = false;
                }
                if way::shown(f) {
                    let pace = match f.language.counts_characters() {
                        true => count!(
                            f.pace,
                            "{n} character a day in the last four weeks##length of a text",
                            "{n} characters a day in the last four weeks##length of a text",
                        ),
                        false => count!(
                            f.pace,
                            "{n} word a day in the last four weeks",
                            "{n} words a day in the last four weeks",
                        ),
                    };
                    card(ui, cx, tr("The way to the goal"), &pace, |ui, cx| way::chart(ui, &cx.theme, f));
                }
                goals(ui, cx, volume);
                weeks(ui, cx, f);
                card(ui, cx, tr("Your year"), &year_note(f, series), |ui, cx| {
                    tapestry::year(ui, &cx.theme, f.language, &f.days, f.daily);
                });
                chapters(ui, cx, f);
                scenes(ui, cx, f);
            });
            ui.add_space(24.0);
        });
    }
}

/// "All books · 130 days of writing · at most 12 days in a row"
fn year_note(f: &Facts, series: bool) -> String {
    let wrote = f.days.iter().filter(|d| d.1.added > 0).count();
    let mut parts = vec![];
    if series {
        parts.push(tr("All books").into());
    }
    match wrote {
        0 => parts.push(tr("Every day you write is woven in here").into()),
        n => parts.push(count!(n, "{n} day of writing", "{n} days of writing")),
    }
    if f.longest > 1 {
        parts.push(count!(f.longest, "at most {n} day in a row", "at most {n} days in a row"));
    }
    parts.join(" · ")
}

/// One book of the series or all of them, and which one.
fn scope(ui: &mut Ui, cx: &mut Cx, all: &mut bool) {
    ui.horizontal(|ui| {
        let choices = [(false, "", tr("This book")), (true, "", tr("All books"))];
        widgets::segmented(ui, &cx.theme, all, &choices);
        if !*all {
            ui.add_space(4.0);
            books::picker(ui, cx, ui.available_width().min(420.0));
        }
    });
}

fn card<R>(ui: &mut Ui, cx: &mut Cx, head: &str, note: &str, add: impl FnOnce(&mut Ui, &mut Cx) -> R) -> R {
    let t = cx.theme;
    let frame = widgets::card(&t).inner_margin(Margin::symmetric(24, 20));
    frame
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.horizontal(|ui| {
                ui.label(widgets::title(head, 17.0, t.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(text(note, 12.0, 450.0, t.muted));
                });
            });
            ui.add_space(4.0);
            add(ui, cx)
        })
        .inner
}

/// The large picture: how far the book is, and today.
fn standing(ui: &mut Ui, cx: &mut Cx, f: &Facts) {
    let t = cx.theme;
    widgets::card(&t).inner_margin(Margin::symmetric(28, 24)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let today = f.daily.map(|goal| written(&f.today) as f32 / goal as f32);
            charts::ring(ui, &t, f.part(), today, 176.0);
            ui.add_space(24.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.add_space(4.0);
                {
                    let [before, words, after] = length(f.language, f.words, f.goal);
                    let large = widgets::line(ui, widgets::title(&words, 42.0, t.text), 400.0);
                    let size = vec2(ui.available_width(), large.size().y);
                    let (rect, r) = ui.allocate_exact_size(size, Sense::hover());
                    let (mut x, y) = (rect.left(), rect.center().y);
                    // On the same base line as the large number.
                    let small = |ui: &Ui, x: f32, s: &str| {
                        let l = widgets::line(ui, text(s.trim(), 15.0, 450.0, t.muted), rect.right() - x);
                        widgets::paint_line(ui, x, y + 9.0, l) + 12.0
                    };
                    if !before.is_empty() {
                        x = small(ui, x, &before);
                    }
                    x = widgets::paint_line(ui, x, y, large) + 12.0;
                    small(ui, x, &after);
                    let name = before + &words + &after;
                    r.widget_info(|| WidgetInfo::labeled(Role::Label, true, &name));
                }
                ui.label(text(f.outlook(), 14.0, 450.0, t.muted));
                if let Some(forecast) = f.forecast() {
                    ui.label(text(forecast, 14.0, 450.0, t.muted));
                }
                ui.add_space(14.0);
                {
                    let today = written(&f.today);
                    let value = number(today);
                    let characters = f.language.counts_characters();
                    let note = match f.daily {
                        Some(goal) if today >= goal => tr("your goal for the day is done").into(),
                        Some(goal) if characters => count!(
                            goal,
                            "of {n} character##below a large number: length written today, of the goal",
                            "of {n} characters##below a large number: length written today, of the goal",
                        ),
                        Some(goal) => count!(
                            goal,
                            "of {n} word##below a large number: words written today, of the goal",
                            "of {n} words##below a large number: words written today, of the goal",
                        ),
                        None => volume::unit(f.language, today),
                    };
                    let series = cx.book.is_series();
                    let head =
                        if series { tr("Today, all books") } else { tr("Today##above a number of words") };
                    let written_today = (head, value, note, f.daily.is_some());
                    let note = if f.streak == 0 {
                        tr("start whenever you like##above it stands “0 days”")
                    } else {
                        tr("of writing##above it stands “3 days”")
                    };
                    let days = count!(f.streak, "{n} day", "{n} days");
                    let row = (tr("In a row##above “3 days of writing”"), days, note.into(), false);
                    let note = match f.today.minutes {
                        0 if series => tr("with this series##above it stands how long").into(),
                        0 => tr("with this book##above it stands how long").into(),
                        m => tr!("{time} of it today", time = duration(m.into())),
                    };
                    let time = (tr("Time spent"), duration(f.minutes), note, false);
                    figures(ui, cx, &[written_today, row, time]);
                }
            });
        });
    });
}

/// "12,345 of 80,000 words" as what stands before the first number, the number and the rest.
fn length(language: Language, words: usize, goal: Option<usize>) -> [String; 3] {
    let number = number(words);
    let (sentence, place) = match goal {
        // A sign that no translation has finds the right one of the two numbers.
        Some(goal) => (volume::length_of(language, "\n", goal), "\n"),
        None => (volume::length(language, words), number.as_str()),
    };
    match sentence.split_once(place) {
        Some((before, after)) => [before.into(), number, after.into()],
        None => [String::new(), sentence, String::new()], // "one word"
    }
}

/// In a column, which would spread a text of two lines over its whole width.
fn left(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.with_layout(Layout::top_down(Align::Min), add);
}

/// What stands above a number, the number, and what stands below it; `true` for the one that the
/// inner ring shows.
type Figure = (&'static str, String, String, bool);

/// Side by side and equally wide, unless one of them needs the room of the others.
fn figures(ui: &mut Ui, cx: &Cx, all: &[Figure]) {
    let t = cx.theme;
    let wide = |s: RichText| widgets::line(ui, s, f32::INFINITY).size().x;
    let need = |f: &Figure| {
        let head = wide(text(f.0, 12.0, 600.0, t.muted)) + if f.3 { 26.0 } else { 0.0 };
        let word = f.2.split_whitespace().map(|w| wide(text(w, 12.0, 450.0, t.muted))).fold(60.0, f32::max);
        head.max(wide(widgets::title(&f.1, 21.0, t.text))).max(word)
    };
    let needs: Vec<f32> = all.iter().map(need).collect();
    let gap = ui.spacing().item_spacing.x;
    let room = ui.available_width() - gap * (all.len() - 1) as f32;
    let (share, sum) = (room / all.len() as f32, needs.iter().sum::<f32>());
    let even = needs.iter().all(|n| *n <= share);
    ui.horizontal_top(|ui| {
        for (f, need) in all.iter().zip(needs) {
            let size = vec2(if even { share } else { room * need / sum }, 0.0);
            ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
                ui.set_width(size.x);
                figure(ui, cx, f);
            });
        }
    });
}

fn figure(ui: &mut Ui, cx: &Cx, (head, value, note, ring): &Figure) {
    let ring = *ring;
    let t = cx.theme;
    ui.spacing_mut().item_spacing.y = 3.0;
    ui.horizontal(|ui| {
        ui.scope(|ui| {
            ui.set_max_width(ui.available_width() - if ring { 18.0 } else { 0.0 });
            ui.add(Label::new(text(*head, 12.0, 600.0, t.muted)).truncate());
        });
        if ring {
            let (sign, _) = ui.allocate_exact_size(vec2(10.0, 14.0), Sense::hover());
            ui.painter().circle_stroke(sign.center(), 3.5, Stroke::new(2.2, t.good));
        }
    });
    left(ui, |ui| {
        let long = widgets::line(ui, widgets::title(value, 21.0, t.text), f32::INFINITY).size().x;
        let size = if long > ui.available_width() { 16.0 } else { 21.0 };
        ui.label(widgets::title(value, size, t.text));
        ui.label(text(note, 12.0, 450.0, t.muted));
    });
}

/// How long every book of the series is. Returns the one that was clicked.
fn volumes(ui: &mut Ui, cx: &mut Cx, f: &Facts) -> Option<NodeId> {
    if f.books.len() < 2 {
        return None;
    }
    let note = tr("Click a book to see more");
    let head = match f.language.counts_characters() {
        true => tr("Characters per book##length of a text"),
        false => tr("Words per book"),
    };
    card(ui, cx, head, note, |ui, cx| charts::books(ui, &cx.theme, f.language, &f.books))
}

/// The goals of a book and of the days; the latter are the same for all books.
fn goals(ui: &mut Ui, cx: &mut Cx, volume: Option<NodeId>) {
    card(ui, cx, tr("Your goals"), tr("Leave empty what you do not need"), |ui, cx| {
        let all = if volume.is_some() { 4 } else { 2 };
        let fields = if ui.available_width() > 640.0 { all } else { 2 };
        // The name and an example: a Japanese novel has about 120,000 characters.
        let [book, day, session] = match cx.book.language.counts_characters() {
            true => [
                (tr("Characters for the book##length of a text"), "120000"),
                (tr("Characters per day##length of a text"), "1000"),
                (tr("Characters per session##length of a text, of writing"), "500"),
            ],
            false => [
                (tr("Words for the book"), "80000"),
                (tr("Words per day"), "500"),
                (tr("Words per session##of writing"), "250"),
            ],
        };
        ui.columns(fields, |ui| {
            if volume.is_some() {
                goal(&mut ui[0], cx, book, |b, v| &mut b.node_mut(v).word_goal);
                deadline(&mut ui[1], cx);
            }
            goal(&mut ui[(all - 2) % fields], cx, day, |b, _| &mut b.goals.daily_words);
            goal(&mut ui[(all - 1) % fields], cx, session, |b, _| &mut b.goals.session_words);
        });
    });
}

fn goal(
    ui: &mut Ui,
    cx: &mut Cx,
    (name, hint): (&str, &str),
    get: fn(&mut Book, NodeId) -> &mut Option<u32>,
) {
    left(ui, |ui| widgets::section(ui, &cx.theme, name));
    let volume = cx.volume();
    // Reading through `get` copies shared parts at most once; it changes nothing.
    let mut value = *get(cx.book, volume);
    let r = widgets::number_field(ui, name, hint, &mut value);
    if r.changed() {
        cx.edit_run("goal", None, |b| *get(b, volume) = value);
    }
    if r.lost_focus() {
        cx.history.end_run();
    }
}

fn deadline(ui: &mut Ui, cx: &mut Cx) {
    left(ui, |ui| widgets::section(ui, &cx.theme, tr("Deadline")));
    let volume = cx.volume();
    let now = cx.book.volume(volume).deadline.clone();
    if let Some(day) = date::field(ui, &cx.theme, tr("Deadline"), now.as_deref()) {
        cx.edit("deadline", |b| b.volume_mut(volume).deadline = day);
    }
}

fn weeks(ui: &mut Ui, cx: &mut Cx, f: &Facts) {
    let days = &f.days[f.days.len().saturating_sub(RECENT)..];
    let total: usize = days.iter().map(|d| written(&d.1)).sum();
    let mut note = volume::length(f.language, total);
    if cx.book.is_series() {
        note = format!("{} · {note}", tr("All books"));
    }
    card(ui, cx, tr("The last six weeks"), &note, |ui, cx| {
        let column = |(i, (date, day)): (usize, &(String, _))| {
            let label = match days.len() - 1 - i {
                0 => tr("Today").into(),
                // Every seventh day, but not right beside "Today".
                n if n % 7 == 0 => clock::day_month(date),
                _ => String::new(),
            };
            Column { value: written(day), label, tip: charts::day_tip(f.language, date, day) }
        };
        let items: Vec<Column> = days.iter().enumerate().map(column).collect();
        let name = match f.language.counts_characters() {
            true => tr("Characters of the last weeks##length of a text"),
            false => tr("Words of the last weeks"),
        };
        charts::columns(ui, &cx.theme, name, &items, f.daily, false);
    });
}

fn chapters(ui: &mut Ui, cx: &mut Cx, f: &Facts) {
    if f.words == 0 || f.chapters.is_empty() {
        return;
    }
    let average = number(f.words / f.chapters.len().max(1));
    let head = match f.language.counts_characters() {
        true => tr("Characters per chapter##length of a text"),
        false => tr("Words per chapter"),
    };
    card(ui, cx, head, &tr!("On average {n}##words per chapter", n = average), |ui, cx| {
        let slot = ui.available_width() / f.chapters.len() as f32;
        let column = |(i, c): (usize, &facts::Chapter)| {
            let label = if slot > 44.0 {
                c.name.clone()
            } else if i % (24.0 / slot).ceil() as usize == 0 {
                number(i + 1)
            } else {
                String::new()
            };
            Column { value: c.words, label, tip: vec![c.name.clone(), volume::length(f.language, c.words)] }
        };
        let items: Vec<Column> = f.chapters.iter().enumerate().map(column).collect();
        let clicked = charts::columns(ui, &cx.theme, head, &items, None, true);
        if let Some(id) = clicked.and_then(|i| f.chapters[i].id) {
            cx.commands.push(Command::Write(id));
        }
    });
}

/// Status, point of view and plotlines, beside each other if there is room.
fn scenes(ui: &mut Ui, cx: &mut Cx, f: &Facts) {
    let t = cx.theme;
    if f.scenes == 0 {
        return;
    }
    let lists = [
        (tr("Point of view"), &f.povs, tr("Choose who tells a scene beside its text.")),
        (tr("Plotlines"), &f.plotlines, tr("Give your scenes plotlines to see how they share the book.")),
    ];
    let rows = lists.iter().map(|l| l.1.len().min(SHARES)).max().unwrap_or(0).max(5);
    let wide = ui.available_width() > 760.0;
    ui.spacing_mut().item_spacing.x = 16.0;
    ui.columns(if wide { 3 } else { 1 }, |ui| {
        let mut show = |i: usize, head, add: &dyn Fn(&mut Ui)| {
            card(&mut ui[if wide { i } else { 0 }], cx, head, "", |ui, _| {
                if wide {
                    ui.set_min_height(rows as f32 * charts::ROW);
                }
                add(ui);
            });
        };
        show(0, tr("Scenes by status"), &|ui| charts::statuses(ui, &t, &f.statuses));
        for (i, (head, shares, hint)) in lists.into_iter().enumerate() {
            show(i + 1, head, &|ui| {
                if shares.is_empty() {
                    left(ui, |ui| _ = ui.label(text(hint, 13.0, 400.0, t.muted)));
                }
                charts::shares(ui, &t, shares, f.scenes, SHARES);
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_large_number_is_found_in_its_sentence() {
        use Language::{Chinese, Turkish};
        assert_eq!(length(Chinese, 1234, Some(120_000)), ["", "1,234", " of 120,000 characters"]);
        assert_eq!(length(Turkish, 1234, Some(1234)), ["", "1,234", " of 1,234 words"]);
        assert_eq!(length(Turkish, 0, Some(1)), ["", "0", " of 1 word"]);
        assert_eq!(
            [length(Turkish, 1, None), length(Turkish, 20, None)],
            [["", "1", " word"], ["", "20", " words"]]
        );
    }

    #[test]
    fn the_year_is_told_with_one_day_and_with_several() {
        let day = |added| (String::from("2027-03-04"), loom_core::Day { added, ..Default::default() });
        let note = |days: &[u32], longest| {
            let days = days.iter().map(|n| day(*n)).collect();
            year_note(&Facts { days, longest, ..Facts::default() }, true)
        };
        assert_eq!(note(&[0], 0), "All books · Every day you write is woven in here");
        assert_eq!(note(&[5, 0], 1), "All books · 1 day of writing");
        assert_eq!(note(&[5, 5], 2), "All books · 2 days of writing · at most 2 days in a row");
    }
}
