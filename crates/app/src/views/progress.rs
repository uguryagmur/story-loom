//! Goals and writing history.

mod charts;
pub mod date;
mod facts;
mod tapestry;
mod way;

use crate::{
    clock,
    cx::{Command, Cx},
    i18n::tr,
    views::publish::books,
    widgets::{self, number, text},
};
use charts::Column;
use eframe::egui::*;
use facts::{Facts, duration, written};
use loom_core::{Book, NodeId};

/// Days in the chart of the last weeks.
const RECENT: usize = 42;
/// Rows in the lists of shares.
const SHARES: usize = 6;

#[derive(Default)]
pub struct ProgressView {
    facts: Facts,
    /// The project, the book, the revision and the day `facts` are from.
    of: Option<(String, Option<NodeId>, u64, String)>,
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
        let now = Some((cx.book.uid.clone(), volume, *cx.revision, clock::today()));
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
                    let pace = format!("{} {}", number(f.pace), tr("words a day in the last four weeks"));
                    card(ui, cx, tr("The way to the goal"), &pace, |ui, cx| way::chart(ui, &cx.theme, f));
                }
                goals(ui, cx, volume);
                weeks(ui, cx, f);
                card(ui, cx, tr("Your year"), &year_note(f, series), |ui, cx| {
                    tapestry::year(ui, &cx.theme, &f.days, f.daily);
                });
                chapters(ui, cx, f);
                scenes(ui, cx, f);
            });
            ui.add_space(24.0);
        });
    }
}

/// "All books · 130 days of writing · at most 12 in a row"
fn year_note(f: &Facts, series: bool) -> String {
    let wrote = f.days.iter().filter(|d| d.1.added > 0).count();
    let mut parts = vec![];
    if series {
        parts.push(tr("All books").into());
    }
    match wrote {
        0 => parts.push(tr("Every day you write is woven in here").into()),
        1 => parts.push(format!("1 {}", tr("day of writing"))),
        n => parts.push(format!("{n} {}", tr("days of writing"))),
    }
    if f.longest > 1 {
        parts.push(format!("{} {} {}", tr("at most"), f.longest, tr("in a row")));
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
                    let of = match f.goal {
                        Some(goal) => format!("{} {} {}", tr("of"), number(goal), tr("words")),
                        None if f.words == 1 => tr("word").into(),
                        None => tr("words").into(),
                    };
                    let words = widgets::line(ui, widgets::title(number(f.words), 42.0, t.text), 400.0);
                    let size = vec2(ui.available_width(), words.size().y);
                    let (rect, r) = ui.allocate_exact_size(size, Sense::hover());
                    let y = rect.center().y;
                    let x = widgets::paint_line(ui, rect.left(), y, words) + 12.0;
                    // On the same base line as the large number.
                    let of_line = widgets::line(ui, text(&of, 15.0, 450.0, t.muted), rect.right() - x);
                    widgets::paint_line(ui, x, y + 9.0, of_line);
                    let name = format!("{} {of}", number(f.words));
                    r.widget_info(|| WidgetInfo::labeled(Role::Label, true, &name));
                }
                ui.label(text(f.outlook(), 14.0, 450.0, t.muted));
                if let Some(forecast) = f.forecast() {
                    ui.label(text(forecast, 14.0, 450.0, t.muted));
                }
                ui.add_space(14.0);
                ui.columns(3, |ui| {
                    let today = written(&f.today);
                    let value = number(today);
                    let note = match f.daily {
                        Some(goal) if today >= goal => tr("your goal for the day is done").into(),
                        Some(goal) => format!("{} {} {}", tr("of"), number(goal), tr("words")),
                        None => tr("words").into(),
                    };
                    let series = cx.book.is_series();
                    let head = if series { tr("Today, all books") } else { tr("Today") };
                    figure(&mut ui[0], cx, head, &value, &note, f.daily.is_some());
                    let days = if f.streak == 1 { tr("day") } else { tr("days") };
                    let note = if f.streak == 0 { tr("start whenever you like") } else { tr("of writing") };
                    figure(&mut ui[1], cx, tr("In a row"), &format!("{} {days}", f.streak), note, false);
                    let note = match f.today.minutes {
                        0 if series => tr("with this series").into(),
                        0 => tr("with this book").into(),
                        m => format!("{} {}", duration(m.into()), tr("of it today")),
                    };
                    figure(&mut ui[2], cx, tr("Time spent"), &duration(f.minutes), &note, false);
                });
            });
        });
    });
}

/// `ring` marks the figure that the inner ring shows.
fn figure(ui: &mut Ui, cx: &Cx, head: &str, value: &str, note: &str, ring: bool) {
    let t = cx.theme;
    ui.spacing_mut().item_spacing.y = 3.0;
    ui.horizontal(|ui| {
        ui.label(text(head, 12.0, 600.0, t.muted));
        if ring {
            let (sign, _) = ui.allocate_exact_size(vec2(10.0, 14.0), Sense::hover());
            ui.painter().circle_stroke(sign.center(), 3.5, Stroke::new(2.2, t.good));
        }
    });
    ui.label(widgets::title(value, 21.0, t.text));
    ui.label(text(note, 12.0, 450.0, t.muted));
}

/// How long every book of the series is. Returns the one that was clicked.
fn volumes(ui: &mut Ui, cx: &mut Cx, f: &Facts) -> Option<NodeId> {
    if f.books.len() < 2 {
        return None;
    }
    let note = tr("Click a book to see more");
    card(ui, cx, tr("Words per book"), note, |ui, cx| charts::books(ui, &cx.theme, &f.books))
}

/// The goals of a book and of the days; the latter are the same for all books.
fn goals(ui: &mut Ui, cx: &mut Cx, volume: Option<NodeId>) {
    card(ui, cx, tr("Your goals"), tr("Leave empty what you do not need"), |ui, cx| {
        let all = if volume.is_some() { 4 } else { 2 };
        let fields = if ui.available_width() > 640.0 { all } else { 2 };
        ui.columns(fields, |ui| {
            if volume.is_some() {
                goal(&mut ui[0], cx, tr("Words for the book"), "80000", |b, v| &mut b.node_mut(v).word_goal);
                deadline(&mut ui[1], cx);
            }
            goal(&mut ui[(all - 2) % fields], cx, tr("Words per day"), "500", |b, _| {
                &mut b.goals.daily_words
            });
            goal(&mut ui[(all - 1) % fields], cx, tr("Words per session"), "250", |b, _| {
                &mut b.goals.session_words
            });
        });
    });
}

fn goal(ui: &mut Ui, cx: &mut Cx, name: &str, hint: &str, get: fn(&mut Book, NodeId) -> &mut Option<u32>) {
    widgets::section(ui, &cx.theme, name);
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
    widgets::section(ui, &cx.theme, tr("Deadline"));
    let volume = cx.volume();
    let now = cx.book.volume(volume).deadline.clone();
    if let Some(day) = date::field(ui, &cx.theme, tr("Deadline"), now.as_deref()) {
        cx.edit("deadline", |b| b.volume_mut(volume).deadline = day);
    }
}

fn weeks(ui: &mut Ui, cx: &mut Cx, f: &Facts) {
    let days = &f.days[f.days.len().saturating_sub(RECENT)..];
    let total: usize = days.iter().map(|d| written(&d.1)).sum();
    let mut note = format!("{} {}", number(total), if total == 1 { tr("word") } else { tr("words") });
    if cx.book.is_series() {
        note = format!("{} · {note}", tr("All books"));
    }
    card(ui, cx, tr("The last six weeks"), &note, |ui, cx| {
        let column = |(i, (date, day)): (usize, &(String, _))| {
            let label = match days.len() - 1 - i {
                0 => tr("Today").into(),
                // Every seventh day, but not right beside "Today".
                n if n % 7 == 0 => clock::spoken(date).rsplit_once(' ').map_or(String::new(), |d| short(d.0)),
                _ => String::new(),
            };
            Column { value: written(day), label, tip: charts::day_tip(date, day) }
        };
        let items: Vec<Column> = days.iter().enumerate().map(column).collect();
        charts::columns(ui, &cx.theme, tr("Words of the last weeks"), &items, f.daily, false);
    });
}

/// "14 March" as "14 Mar".
fn short(day: &str) -> String {
    let (day, month) = day.split_once(' ').unwrap_or((day, ""));
    format!("{day} {}", month.chars().take(3).collect::<String>())
}

fn chapters(ui: &mut Ui, cx: &mut Cx, f: &Facts) {
    if f.words == 0 || f.chapters.is_empty() {
        return;
    }
    let average = number(f.words / f.chapters.len().max(1));
    card(ui, cx, tr("Words per chapter"), &format!("{} {average}", tr("On average")), |ui, cx| {
        let slot = ui.available_width() / f.chapters.len() as f32;
        let column = |(i, c): (usize, &facts::Chapter)| {
            let label = if slot > 44.0 {
                c.name.clone()
            } else if i % (24.0 / slot).ceil() as usize == 0 {
                (i + 1).to_string()
            } else {
                String::new()
            };
            let words = if c.words == 1 { tr("word") } else { tr("words") };
            Column {
                value: c.words,
                label,
                tip: vec![c.name.clone(), format!("{} {words}", number(c.words))],
            }
        };
        let items: Vec<Column> = f.chapters.iter().enumerate().map(column).collect();
        let clicked = charts::columns(ui, &cx.theme, tr("Words per chapter"), &items, None, true);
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
                    ui.label(text(hint, 13.0, 400.0, t.muted));
                }
                charts::shares(ui, &t, shares, f.scenes, SHARES);
            });
        }
    });
}
