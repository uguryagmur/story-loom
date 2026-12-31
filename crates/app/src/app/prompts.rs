//! Questions about book files, in plain words and each with a way on.

use super::{
    Action, App,
    jobs::{Fresh, Source},
    keys, names,
};
use crate::{
    clock,
    dialogs::{
        buttons,
        password::{Secret, secret_field},
        question,
    },
    i18n::tr,
    icons,
    prefs::file_name,
    theme::Theme,
    views::home::new_book::NewBook,
    widgets,
};
use eframe::egui::*;
use loom_core::store::{Backup, StoreError};
use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
};

/// Seconds after which waiting is worth a word.
const PATIENCE: f64 = 0.25;

pub enum Prompt {
    New(Box<NewBook>),
    Password {
        source: Source,
        value: Secret,
        show: bool,
        wrong: bool,
        opened: bool,
    },
    CannotOpen {
        source: Source,
        error: StoreError,
    },
    /// `error` says why the last way out did not work.
    NotSaved {
        error: Option<String>,
    },
    Changed {
        error: Option<String>,
    },
    Versions {
        path: PathBuf,
        list: Vec<Backup>,
    },
    Message {
        head: String,
        body: String,
    },
    Shortcuts,
}

pub enum Answer {
    Stay,
    Close,
    Do(Action),
    Open(Source, Option<Secret>),
    /// Asks for the folder of the new book.
    Folder,
    Create(Box<Fresh>),
    TryAgain,
    SaveAs,
    CloseAnyway,
    KeepMine,
    TakeOther,
}

/// What the questions need to know about the open book.
pub struct Facts<'a> {
    pub problem: Option<&'a StoreError>,
    pub leaving: bool,
    pub path: Option<&'a Path>,
    pub waiting: bool,
}

/// An error as a heading and a text that says what to do.
pub fn explain(error: &StoreError) -> (String, String) {
    let (head, body) = match error {
        StoreError::NeedsPassword => (tr("This book has a password"), tr("Type its password to open it.")),
        StoreError::WrongPassword => (tr("The password is not right"), tr("Try it again.")),
        StoreError::Damaged(what) => {
            let body = tr(
                "Something outside StoryLoom has changed or cut off the file. It was left as it is. An earlier version is most likely fine.",
            );
            return (tr("This book is damaged").into(), format!("{body} ({what})"));
        }
        StoreError::TooNew => (
            tr("This book needs a newer StoryLoom"),
            tr(
                "It was saved with a newer version than the one on this computer. The file was not changed. Install the newer version here, too, to open it.",
            ),
        ),
        StoreError::NotABook => (
            tr("This is not a StoryLoom book"),
            tr("Books of StoryLoom end in “.loom”. A Word or text file can be brought into a new book."),
        ),
        StoreError::ChangedOutside => (
            tr("The file was changed elsewhere"),
            tr("Another program or computer has saved a different version of this book."),
        ),
        StoreError::AlreadyOpen => (
            tr("This book is already open"),
            tr(
                "Another StoryLoom window has it. Two windows would write over each other, so a book opens only once. Close it there, then try again.",
            ),
        ),
        StoreError::Io(e) => match e.kind() {
            ErrorKind::NotFound => (
                tr("The file is not there"),
                tr("It was moved, renamed or deleted, or its disk is not connected."),
            ),
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => (
                tr("The disk is full"),
                tr("Free some space on the disk, or save the book in another place."),
            ),
            ErrorKind::TimedOut => (
                tr("The disk does not answer"),
                tr(
                    "It may be asleep, busy or no longer connected. Connect it again, or save the book in another place.",
                ),
            ),
            ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => (
                tr("StoryLoom may not use this folder"),
                tr(
                    "The system does not allow it to read or write there. Choose another folder, or allow it in the settings of the system.",
                ),
            ),
            _ => return (tr("The file cannot be used").into(), format!("{} {e}", tr("The system says:"))),
        },
    };
    (head.into(), body.into())
}

/// Heading and text of a question.
fn words(ui: &mut Ui, t: &Theme, head: &str, body: &str) {
    ui.label(widgets::title(head, 20.0, t.text));
    ui.label(widgets::text(body, 13.5, 400.0, t.muted));
}
fn note(ui: &mut Ui, t: &Theme, error: Option<&String>) {
    if let Some(error) = error {
        ui.label(widgets::text(error, 13.0, 500.0, t.danger));
    }
}
/// The name of a file on a line of its own.
fn file_line(ui: &mut Ui, t: &Theme, path: &Path) {
    let line = widgets::text(format!("{}  {}", icons::BOOK_OPEN, names::spoken(path)), 12.5, 500.0, t.text);
    ui.add(Label::new(line).truncate()).on_hover_text(path.display().to_string());
}

impl Prompt {
    pub fn password(source: Source, wrong: bool) -> Self {
        Self::Password { source, value: Secret::default(), show: false, wrong, opened: false }
    }
    pub fn for_problem(problem: Option<&StoreError>) -> Self {
        match problem {
            Some(StoreError::ChangedOutside) => Self::Changed { error: None },
            _ => Self::NotSaved { error: None },
        }
    }

    pub fn ui(&mut self, ctx: &Context, t: &Theme, facts: &Facts) -> Answer {
        match self {
            Self::New(form) => form.ui(ctx, t, facts.waiting),
            Self::Shortcuts => {
                if keys::sheet(ctx, t) {
                    Answer::Stay
                } else {
                    Answer::Close
                }
            }
            Self::Versions { path, list } => versions(ctx, t, path, list),
            _ => {
                let mut answer = Answer::Stay;
                let width = if matches!(self, Self::Changed { .. }) { 500.0 } else { 460.0 };
                let shown = question(ctx, "file-question", width, |ui| match self {
                    Self::Password { source, value, show, wrong, opened } => {
                        answer = password(ui, t, source, value, show, *wrong, opened, facts.waiting);
                    }
                    Self::CannotOpen { source, error } => answer = cannot_open(ui, t, source, error),
                    Self::NotSaved { error } => answer = not_saved(ui, t, facts, error.as_ref()),
                    Self::Changed { error } => answer = changed(ui, t, facts, error.as_ref()),
                    Self::Message { head, body } => {
                        words(ui, t, head, body);
                        buttons(ui, |ui| {
                            if widgets::primary(ui, t, "", tr("OK")).clicked() {
                                answer = Answer::Close;
                            }
                        });
                    }
                    Self::New(_) | Self::Shortcuts | Self::Versions { .. } => {}
                });
                if shown.is_none() { Answer::Close } else { answer }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn password(
    ui: &mut Ui,
    t: &Theme,
    source: &Source,
    value: &mut Secret,
    show: &mut bool,
    wrong: bool,
    opened: &mut bool,
    waiting: bool,
) -> Answer {
    let mut answer = Answer::Stay;
    let name = source.copy.as_ref().map_or_else(|| file_name(&source.path), |c| c.1.clone());
    let body = if source.copy.is_some() {
        tr("Type the password this version was saved with. It may be an older one.")
    } else {
        tr("This book is protected. Type its password to open it.")
    };
    words(ui, t, &name, body);
    ui.add_space(4.0);
    let field =
        ui.add_enabled_ui(!waiting, |ui| secret_field(ui, t, tr("Password"), tr("Password"), value, show));
    if !std::mem::replace(opened, true) {
        field.inner.request_focus();
    }
    if wrong && value.is_empty() && !waiting {
        let hint = tr(
            "That was not the right password. Look at capital letters and the keyboard language, then try again.",
        );
        ui.label(widgets::text(hint, 13.0, 500.0, t.danger));
    }
    let enter = ui.input(|i| i.key_pressed(Key::Enter));
    buttons(ui, |ui| {
        let ready = !value.is_empty() && !waiting;
        let open = ui.add_enabled_ui(ready, |ui| widgets::primary(ui, t, icons::LOCK_OPEN, tr("Open"))).inner;
        if ready && (open.clicked() || enter) {
            answer = Answer::Open(source.clone(), Some(std::mem::take(value)));
        }
        if widgets::secondary(ui, t, "", tr("Cancel")).clicked() {
            answer = Answer::Close;
        }
        if waiting {
            ui.add(Spinner::new().size(16.0).color(t.accent));
        }
    });
    answer
}

fn cannot_open(ui: &mut Ui, t: &Theme, source: &Source, error: &StoreError) -> Answer {
    let mut answer = Answer::Stay;
    let (head, body) = explain(error);
    words(ui, t, &head, &body);
    file_line(ui, t, &source.path);
    let path = || source.path.clone();
    let gone = matches!(error, StoreError::Io(e) if e.kind() == ErrorKind::NotFound);
    buttons(ui, |ui| {
        let versions = |ui: &mut Ui, main: bool| {
            let show = if main { widgets::primary } else { widgets::secondary };
            source.copy.is_none() && show(ui, t, icons::HISTORY, tr("Earlier versions…")).clicked()
        };
        match error {
            StoreError::Damaged(_) => {
                if versions(ui, true) {
                    answer = Answer::Do(Action::Versions(path()));
                }
                if widgets::secondary(ui, t, "", tr("Show in folder")).clicked() {
                    answer = Answer::Do(Action::Show(path()));
                }
            }
            StoreError::NotABook => {
                if widgets::primary(ui, t, "", tr("Open another file…")).clicked() {
                    answer = Answer::Do(Action::Pick);
                }
                if widgets::secondary(ui, t, "", tr("Start from a Word file…")).clicked() {
                    answer = Answer::Do(Action::New { import: true });
                }
            }
            StoreError::TooNew => {
                if versions(ui, true) {
                    answer = Answer::Do(Action::Versions(path()));
                }
            }
            _ if gone => {
                if widgets::primary(ui, t, "", tr("Look for the file…")).clicked() {
                    answer = Answer::Do(Action::Pick);
                }
                if versions(ui, false) {
                    answer = Answer::Do(Action::Versions(path()));
                }
            }
            _ => {
                if widgets::primary(ui, t, "", tr("Try again")).clicked() {
                    answer = Answer::Open(source.clone(), None);
                }
            }
        }
        if widgets::secondary(ui, t, "", tr("Cancel")).clicked() {
            answer = Answer::Close;
        }
    });
    answer
}

fn not_saved(ui: &mut Ui, t: &Theme, facts: &Facts, error: Option<&String>) -> Answer {
    let mut answer = Answer::Stay;
    let head = tr("Your last changes are not saved yet");
    let (why, what) = facts.problem.map(explain).unwrap_or_default();
    words(ui, t, head, &format!("{why}. {what}"));
    if let Some(path) = facts.path {
        file_line(ui, t, path);
    }
    let calm = if facts.leaving {
        tr("If you close anyway, StoryLoom keeps your changes among the earlier versions of this book.")
    } else {
        tr("Nothing is lost: your text is still here, and StoryLoom tries again every few seconds.")
    };
    ui.label(widgets::text(calm, 13.5, 400.0, t.muted));
    note(ui, t, error);
    buttons(ui, |ui| {
        if widgets::primary(ui, t, "", tr("Try again")).clicked() {
            answer = Answer::TryAgain;
        }
        if widgets::secondary(ui, t, "", tr("Save as…")).clicked() {
            answer = Answer::SaveAs;
        }
        if facts.leaving && widgets::secondary(ui, t, "", tr("Close anyway")).clicked() {
            answer = Answer::CloseAnyway;
        }
        if widgets::secondary(ui, t, "", tr("Back to the book")).clicked() {
            answer = Answer::Close;
        }
    });
    answer
}

fn changed(ui: &mut Ui, t: &Theme, facts: &Facts, error: Option<&String>) -> Answer {
    let mut answer = Answer::Stay;
    let body = tr(
        "Another program or computer has saved a different version of this book, for example through a shared folder. Which one do you want to go on with? Both are kept.",
    );
    words(ui, t, tr("There are two versions of this book"), body);
    if let Some(path) = facts.path {
        file_line(ui, t, path);
    }
    note(ui, t, error);
    ui.add_space(6.0);
    let choice = |ui: &mut Ui, icon: &str, name: &str, what: &str| {
        let r = big_choice(ui, t, icon, name, what);
        r.clicked() && !facts.waiting
    };
    if choice(ui, icons::PEN_LINE, tr("Keep mine"), tr("The other version becomes a copy next to it.")) {
        answer = Answer::KeepMine;
    }
    if choice(ui, icons::DOWNLOAD, tr("Open the other version"), tr("Mine becomes a copy next to it.")) {
        answer = Answer::TakeOther;
    }
    buttons(ui, |ui| {
        if widgets::quiet(ui, t, "", tr("Decide later")).clicked() {
            answer = Answer::Close;
        }
    });
    answer
}

/// A button over the whole width that explains itself.
pub fn big_choice(ui: &mut Ui, t: &Theme, icon: &str, name: &str, what: &str) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::click());
    let active = r.hovered() || r.has_focus();
    let line = Stroke::new(1.0, if active { t.accent } else { t.line });
    ui.painter().rect(rect, 10.0, if active { t.hover } else { t.raised }, line, StrokeKind::Inside);
    let center = pos2(rect.left() + 28.0, rect.center().y);
    ui.painter().text(center, Align2::CENTER_CENTER, icon, FontId::proportional(19.0), t.accent);
    let room = rect.width() - 72.0;
    let head = widgets::line(ui, widgets::text(name, 14.0, 600.0, t.text), room);
    widgets::paint_line(ui, rect.left() + 56.0, rect.top() + 21.0, head);
    let body = widgets::line(ui, widgets::text(what, 12.5, 400.0, t.muted), room);
    widgets::paint_line(ui, rect.left() + 56.0, rect.top() + 39.0, body);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    r.on_hover_cursor(CursorIcon::PointingHand)
}

fn versions(ctx: &Context, t: &Theme, path: &Path, list: &[Backup]) -> Answer {
    let mut answer = Answer::Stay;
    let shown = question(ctx, "versions", 520.0, |ui| {
        let name = file_name(path);
        ui.horizontal(|ui| {
            ui.label(widgets::title(tr("Earlier versions"), 20.0, t.text));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, t, icons::X, tr("Close"), false).clicked() {
                    answer = Answer::Close;
                }
            });
        });
        let body = tr("A version opens as a copy next to the book. The book itself is not changed.");
        ui.label(widgets::text(body, 13.5, 400.0, t.muted));
        ui.add_space(6.0);
        if list.is_empty() {
            ui.add_space(12.0);
            let none = tr(
                "There are none on this computer yet. StoryLoom keeps the first one when a book is opened.",
            );
            ui.label(widgets::text(none, 13.5, 400.0, t.text));
            ui.add_space(12.0);
            return;
        }
        let height = (ctx.content_rect().height() - 260.0).clamp(120.0, 380.0);
        ScrollArea::vertical().max_height(height).show_rows(ui, 44.0, list.len(), |ui, rows| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut day = rows.start.checked_sub(1).map(|i| &list[i].created[..10]);
            for version in &list[rows] {
                let date = &version.created[..10];
                let first = day.replace(date) != Some(date);
                if version_line(ui, t, version, first) {
                    let when = version.created.replace('T', " ").replace(':', "");
                    let copy = format!("{name} ({} {when})", tr("version"));
                    let folder = path.parent().unwrap_or(Path::new(".")).to_owned();
                    let source = Source { path: version.path.clone(), copy: Some((folder, copy)) };
                    answer = Answer::Open(source, None);
                }
            }
        });
    });
    if shown.is_none() { Answer::Close } else { answer }
}

/// Date, time and size of a version. The date stands only at the first one of a day.
fn version_line(ui: &mut Ui, t: &Theme, version: &Backup, first: bool) -> bool {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width() - 12.0, 44.0), Sense::hover());
    let y = rect.center().y;
    if first {
        ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, t.line));
        let date = widgets::line(ui, widgets::text(day_name(&version.created), 13.5, 600.0, t.text), 180.0);
        widgets::paint_line(ui, rect.left() + 4.0, y, date);
    }
    let time = version.created.get(11..).unwrap_or_default();
    widgets::paint_line(
        ui,
        rect.left() + 190.0,
        y,
        widgets::line(ui, widgets::text(time, 13.5, 450.0, t.text), 60.0),
    );
    let size = widgets::line(ui, widgets::text(size(version.bytes), 12.5, 400.0, t.muted), 80.0);
    widgets::paint_line(ui, rect.left() + 260.0, y, size);
    let button = rect.with_min_x(rect.right() - 90.0);
    let builder =
        UiBuilder::new().max_rect(button).layout(Layout::right_to_left(Align::Center)).id_salt(&version.path);
    ui.scope_builder(builder, |ui| {
        let name = format!("{} {} {time}", tr("Open"), clock::spoken(&version.created));
        widgets::quiet_named(ui, t, "", tr("Open"), &name, None).clicked()
    })
    .inner
}

/// "Today", "Yesterday" or the date.
pub fn day_name(when: &str) -> String {
    let day = |s: &str| s.get(..10)?.parse::<jiff::civil::Date>().ok();
    match day(&clock::today()).zip(day(when)) {
        Some((today, day)) if today == day => tr("Today").into(),
        Some((today, day)) if today.yesterday().ok() == Some(day) => tr("Yesterday").into(),
        _ => clock::spoken(when),
    }
}

fn size(bytes: u64) -> String {
    if bytes < 1_000_000 {
        format!("{} KB", bytes.div_ceil(1000))
    } else {
        format!("{:.1} MB", bytes as f64 / 1e6)
    }
}

impl App {
    /// A word when something takes longer, and nothing else can be clicked meanwhile.
    pub(super) fn show_waiting(&mut self, ctx: &Context, t: &Theme) {
        let now = ctx.input(|i| i.time);
        let job = self.jobs.iter().find_map(|j| Some((j.waiting?, j.since)));
        let job = job.or(self.leaving.as_ref().map(|_| (tr("Saving…"), self.left)));
        let Some((text, since)) = job.filter(|_| self.prompt.is_none()) else { return };
        if now - since < PATIENCE {
            return ctx.request_repaint_after_secs((PATIENCE - (now - since)) as f32);
        }
        let frame = Frame::window(&ctx.global_style()).inner_margin(Margin::symmetric(28, 20));
        Modal::new(Id::unique("waiting")).frame(frame).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                ui.add(Spinner::new().size(20.0).color(t.accent));
                ui.label(widgets::text(text, 14.0, 500.0, t.text));
            });
        });
    }
}
