//! What the text says about characters and places that is not in the book yet.
//!
//! Every suggestion shows the sentence it comes from. Nothing is added before she says so, and then
//! as one step for undo.

use super::{buttons, question};
use crate::{
    cx::Cx,
    i18n::{count, tr, tr_in},
    icons,
    theme::Theme,
    views::publish::job::Job,
    widgets,
};
use eframe::egui::*;
use loom_core::{
    Book, Language, SheetKind,
    cast::{self, About, Done, Fact, Found},
    templates,
};

struct Row {
    found: Found,
    on: bool,
}

/// What the other thread has found.
struct Read {
    rows: Vec<Row>,
    /// Scenes in which characters and places with a sheet are missing.
    scenes: usize,
    /// The same if she takes everything that was found.
    with_all: usize,
}

#[derive(Default)]
enum Step {
    #[default]
    Start,
    Reading(Job<Read>),
    Choose(Read),
    Done(Done),
    Failed,
}

#[derive(Default)]
pub struct Names {
    step: Step,
    /// Also puts characters into scenes that only name them.
    named: bool,
}

fn read(book: &Book) -> Read {
    let found = cast::suggest(book);
    let with_all = cast::accept(&mut book.clone(), &found, false, |_| vec![], |_| String::new()).scenes;
    let scenes = cast::fill_all(&mut book.clone(), false);
    Read { rows: found.into_iter().map(|found| Row { found, on: true }).collect(), scenes, with_all }
}

/// The field of a sheet for this fact, in the language of the book.
fn field(language: Language, about: About) -> String {
    let name = match about {
        About::Age => tr_in(language, "Age##about a character"),
        About::Occupation => tr_in(language, "Occupation##about a character"),
    };
    name.into()
}
fn fact_name(about: About) -> &'static str {
    match about {
        About::Age => tr("Age##about a character"),
        About::Occupation => tr("Occupation##about a character"),
    }
}

impl Names {
    pub fn ui(&mut self, ctx: &Context, cx: &mut Cx) -> bool {
        if let Step::Start = self.step {
            let book = cx.book.clone();
            self.step = Step::Reading(Job::start(ctx, move || read(&book)));
        }
        if let Step::Reading(job) = &self.step
            && let Some(result) = job.poll()
        {
            self.step = result.map_or(Step::Failed, Step::Choose);
        }
        let t = cx.theme;
        question(ctx, "names", widgets::WIDE_DIALOG, |ui| {
            ui.label(widgets::title(tr("Characters and places from the text"), 22.0, t.text));
            match &mut self.step {
                Step::Start | Step::Reading(_) => reading(ui, &t),
                Step::Failed => {
                    let why = tr("The text could not be searched. Nothing in your book has changed.");
                    message(ui, &t, why)
                }
                Step::Choose(read) if read.rows.is_empty() && read.scenes == 0 => {
                    let words = match cast::finds_new(cx.book.language) {
                        true => tr("There is nothing in the text that your book does not know yet."),
                        false => tr("In this language only names that have a page are found. Add a character or a place, and their scenes are filled in."),
                    };
                    message(ui, &t, words)
                }
                Step::Choose(read) => match choose(ui, cx, read, &mut self.named) {
                    Some(true) => {
                        let done = accept(cx, read, self.named);
                        self.step = Step::Done(done);
                        ui.ctx().request_repaint();
                        true
                    }
                    Some(false) => false,
                    None => true,
                },
                Step::Done(done) => finished(ui, cx, *done),
            }
        })
        .unwrap_or(false)
    }
}

fn accept(cx: &mut Cx, read: &Read, named: bool) -> Done {
    let language = cx.book.language;
    let found: Vec<Found> = read.rows.iter().filter(|r| r.on).map(|r| r.found.clone()).collect();
    cx.edit("names from the text", |b| {
        let fields = |kind| templates::fields(kind, |s| tr_in(language, s));
        cast::accept(b, &found, named, fields, |about| field(language, about))
    })
}

fn reading(ui: &mut Ui, t: &Theme) -> bool {
    ui.vertical_centered(|ui| {
        ui.add_space(50.0);
        ui.add(Spinner::new().size(30.0).color(t.accent));
        ui.add_space(6.0);
        ui.label(widgets::text(tr("Reading your text…"), 13.5, 450.0, t.muted));
        ui.add_space(50.0);
    });
    let mut stays = true;
    buttons(ui, |ui| stays = !widgets::secondary(ui, t, "", tr("Cancel")).clicked());
    stays
}

fn message(ui: &mut Ui, t: &Theme, words: &str) -> bool {
    ui.add_space(6.0);
    ui.label(widgets::text(words, 13.5, 400.0, t.muted));
    let mut stays = true;
    buttons(ui, |ui| stays = !widgets::primary(ui, t, "", tr("Close")).clicked());
    stays
}

/// `Some(true)` to add what is ticked, `Some(false)` to close.
fn choose(ui: &mut Ui, cx: &Cx, read: &mut Read, named: &mut bool) -> Option<bool> {
    let t = cx.theme;
    let hint =
        tr("Found by fixed rules. Each comes with the sentence that shows it. Take out what is wrong.");
    ui.label(widgets::text(hint, 13.0, 400.0, t.muted));
    ui.add_space(4.0);
    for row in &mut read.rows {
        show(ui, &t, row);
        ui.add_space(2.0);
    }
    let scenes = if read.rows.iter().all(|r| r.on) { read.with_all } else { read.scenes };
    if scenes > 0 {
        let words = count!(
            scenes,
            "{n} scene will know who of them is in it, and where it is.##who is in a scene",
            "{n} scenes will know who of them is in them, and where they are.##who is in a scene"
        );
        ui.horizontal_wrapped(|ui| {
            ui.label(widgets::text(icons::CIRCLE_CHECK, 15.0, 400.0, t.accent));
            ui.label(widgets::text(words, 13.0, 450.0, t.text));
        });
    }
    widgets::switch(ui, &t, tr("Also add characters to scenes that only mention them"), named);
    let on = read.rows.iter().any(|r| r.on) || read.scenes > 0 || *named;
    let mut out = None;
    buttons(ui, |ui| {
        let add = ui.add_enabled_ui(on, |ui| widgets::primary(ui, &t, icons::CHECK, tr("Add to the book")));
        if add.inner.clicked() {
            out = Some(true);
        }
        if widgets::secondary(ui, &t, "", tr("Cancel")).clicked() {
            out = Some(false);
        }
    });
    out
}

fn show(ui: &mut Ui, t: &Theme, row: &mut Row) {
    let frame = widgets::card(t).inner_margin(Margin::symmetric(14, 10));
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.horizontal(|ui| {
            let found = &mut row.found;
            let r = ui.checkbox(&mut row.on, "");
            r.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, row.on, &found.name));
            let place = found.kind == SheetKind::Place;
            let what = if place { tr("Place##in the story") } else { tr("Character##person in the story") };
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if found.sheet.is_none() {
                    let icon = if place { icons::MAP_PIN } else { icons::USERS };
                    let other = tr("Change it to the other: a character or a place");
                    if widgets::quiet(ui, t, icon, what).on_hover_text(other).clicked() {
                        found.kind = if place { SheetKind::Character } else { SheetKind::Place };
                    }
                    let times = count!(found.times, "{n} time##in the text", "{n} times##in the text");
                    ui.label(widgets::text(times, 12.0, 400.0, t.muted));
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(Label::new(widgets::title(&found.name, 16.0, t.text)).truncate());
                });
            });
        });
        ui.indent("facts", |ui| {
            let found = &mut row.found;
            if !found.says.is_empty() {
                says(ui, t, &found.says);
            }
            let person = found.kind == SheetKind::Character;
            let mut drop = None;
            for (i, fact) in found.facts.iter().enumerate().filter(|_| person) {
                let Fact { about, value, says: sentence, .. } = fact;
                if line(ui, t, &format!("{}: {value}", fact_name(*about)), sentence) {
                    drop = Some(i);
                }
            }
            if let Some(i) = drop.take() {
                found.facts.remove(i);
            }
            for (i, kin) in found.kin.iter().enumerate().filter(|_| person) {
                let words = tr!("{word}: {name}##a relative and who it is", word = kin.word, name = kin.name);
                if line(ui, t, &words, &kin.says) {
                    drop = Some(i);
                }
            }
            if let Some(i) = drop {
                found.kin.remove(i);
            }
        });
    });
}

fn says(ui: &mut Ui, t: &Theme, sentence: &str) {
    let words = widgets::text(sentence, 12.5, 400.0, t.muted).family(crate::theme::serif()).italics();
    ui.add(Label::new(words).wrap());
}

/// A fact with its sentence. Returns whether she takes it out.
fn line(ui: &mut Ui, t: &Theme, words: &str, sentence: &str) -> bool {
    ui.add_space(4.0);
    let row = ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        let out = widgets::icon_button(ui, t, icons::X, tr("Leave this out"), false).clicked();
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            ui.add(Label::new(widgets::text(words, 13.0, 550.0, t.text)).wrap());
            says(ui, t, sentence);
        });
        out
    });
    row.inner
}

fn finished(ui: &mut Ui, cx: &mut Cx, done: Done) -> bool {
    let t = cx.theme;
    let lines = [
        (icons::USERS, done.characters, count!(done.characters, "{n} character", "{n} characters")),
        (icons::MAP_PIN, done.places, count!(done.places, "{n} place", "{n} places")),
        (
            icons::PEN_LINE,
            done.facts,
            count!(done.facts, "{n} fact##about a character", "{n} facts##about characters"),
        ),
        (icons::FILE_TEXT, done.scenes, count!(done.scenes, "{n} scene completed", "{n} scenes completed")),
    ];
    widgets::card(&t).show(ui, |ui| {
        ui.set_width(ui.available_width());
        for (icon, _, words) in lines.into_iter().filter(|l| l.1 > 0) {
            ui.horizontal(|ui| {
                ui.label(widgets::text(icon, 16.0, 400.0, t.accent));
                ui.label(widgets::text(words, 14.0, 500.0, t.text));
            });
        }
    });
    let hint = tr("From now on, scenes are completed while you write. One undo takes all of this back.");
    ui.label(widgets::text(hint, 12.5, 400.0, t.muted));
    let mut stays = true;
    buttons(ui, |ui| {
        if widgets::primary(ui, &t, icons::USERS, tr("Look at the characters")).clicked() {
            cx.nav.view = crate::cx::View::World;
            stays = false;
        }
        if widgets::secondary(ui, &t, "", tr("Close")).clicked() {
            stays = false;
        }
    });
    stays
}
