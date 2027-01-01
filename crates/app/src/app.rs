//! The window: navigation rail, top bar and the current view. What happens to book files is in
//! `files`, the questions about them are in `prompts`.

pub(crate) mod bars;
mod closing;
pub mod editorial;
mod files;
mod filling;
mod jobs;
pub(crate) mod keys;
mod locking;
pub mod names;
mod prompts;
mod versions;

pub use files::{Pick, Places};
pub use jobs::{Fresh, Source};
pub use prompts::{Answer, explain, sentences};
pub use versions::{date_and_time, days_ago};

use crate::{
    cx::{Command, Cx, View},
    dialogs::{
        Dialog, Dialogs,
        settings::{On, Shell},
    },
    editor::place,
    guard::Guard,
    i18n::{self, tr},
    prefs::Prefs,
    session::Session,
    theme::{self, Theme, ThemeKind},
    views::{Views, home},
    widgets,
};
use closing::Then;
use eframe::egui::*;
use jobs::Job;
use locking::NewKey;
use loom_core::{Book, NodeId, Place, TextRef};
use prompts::Prompt;
use std::{
    collections::BTreeSet,
    fs,
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    path::PathBuf,
    thread,
};

pub struct App {
    pub prefs: Prefs,
    pub session: Option<Session>,
    pub views: Views,
    dialogs: Dialogs,
    commands: Vec<Command>,
    toast: Option<(String, f64)>,
    applied: Option<(ThemeKind, f32)>,
    guard: Guard,

    places: Places,
    /// Asks for a file or folder with the dialog of the system. Tests answer themselves.
    pub pick: Box<dyn FnMut(Pick) -> Option<PathBuf>>,
    prompt: Option<Prompt>,
    /// What she has to know once nothing else is asked.
    notices: Vec<Prompt>,
    /// A book that was handed over while another one was being opened.
    next: Option<PathBuf>,
    jobs: Vec<Job>,
    /// What comes after the open book is saved and closed.
    leaving: Option<Then>,
    /// Since when.
    left: f64,
    /// A password that is not in the file yet; then the backups get it, too.
    new_key: Option<NewKey>,
    /// She was asked about a version from outside and has not decided.
    undecided: bool,
    /// Books of the list whose files are gone.
    missing: BTreeSet<PathBuf>,
    /// The settings as they are on disk, and when they were first seen to differ.
    stored: Prefs,
    changed: Option<f64>,
    filling: filling::Filling,
    /// The system was asked to leave the window out of pictures of the screen.
    hidden: bool,
}

impl App {
    /// Without a place on this computer: no settings and no backups are written.
    pub fn new(ctx: &Context, prefs: Prefs, session: Option<Session>) -> Self {
        Self { session, ..Self::start(ctx, prefs, Places::nowhere(), Guard::Unavailable) }
    }
    pub fn start(ctx: &Context, prefs: Prefs, places: Places, guard: Guard) -> Self {
        if let Some(language) = prefs.interface {
            i18n::set(language);
        }
        theme::install_fonts(ctx);
        if let Some(file) = std::env::var_os("STORYLOOM_CHECK") {
            // The tests of the packages look there whether the dictionaries came along.
            thread::spawn(move || fs::write(file, loom_spell::survey()));
        }
        let look = Job::start(ctx, None, jobs::missing(&prefs)).harmless();
        Self {
            stored: prefs.clone(),
            prefs,
            session: None,
            views: Views::default(),
            dialogs: Dialogs::default(),
            commands: vec![],
            toast: None,
            applied: None,
            guard,
            places,
            pick: Box::new(files::ask_system),
            prompt: None,
            notices: vec![],
            next: None,
            jobs: vec![look],
            leaving: None,
            left: 0.0,
            new_key: None,
            undecided: false,
            missing: BTreeSet::new(),
            changed: None,
            filling: Default::default(),
            hidden: false,
        }
    }

    /// Some systems end the program at once when something in `work` breaks, and what was typed
    /// since the last save would be gone.
    pub fn or_save(&mut self, work: impl FnOnce(&mut Self)) {
        if let Err(panic) = catch_unwind(AssertUnwindSafe(|| work(self))) {
            self.save_after_a_crash();
            resume_unwind(panic);
        }
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let t = Theme::of(self.prefs.theme);
        self.apply_language(&ctx);
        // The language of the book comes first: it decides how shared characters look.
        let book = self.session.as_ref().map(|s| s.book.language);
        crate::fonts::install(&ctx, &book.into_iter().chain([crate::i18n::language()]).collect::<Vec<_>>());
        self.apply_look(&ctx, &t);
        self.watch_window(&ctx);
        let copy = self.is_copy();
        self.close_keys(&ctx);
        self.keys_before(&ctx);
        match self.session {
            Some(_) if copy => self.editorial(ui, &t),
            Some(_) => self.book(ui, &t),
            None => self.home(ui, &t),
        }
        self.keys_after(&ctx);
        if let Some(s) = &mut self.session {
            s.count(s.history.undo_label());
        }
        self.fill_in(&ctx);
        self.run_commands(&ctx);
        self.look_after_files(&ctx);
        self.show_prompt(&ctx, &t);
        self.show_waiting(&ctx, &t);
        self.show_toast(&ctx, &t);
        self.apply_language(&ctx);
        self.store_prefs(&ctx);
        self.close_ways_out(&ctx, copy);
    }

    /// A new language of the menus takes effect in the next frame.
    fn apply_language(&mut self, ctx: &Context) {
        // A new book starts in it.
        self.prefs.language = i18n::language();
        let Some(language) = self.prefs.interface.filter(|l| *l != i18n::language()) else { return };
        i18n::set(language);
        // The other screens keep names in the old language until the book changes.
        let write = std::mem::take(&mut self.views.write);
        self.views = Views::default();
        self.views.write = write;
        ctx.request_repaint();
    }

    fn apply_look(&mut self, ctx: &Context, t: &Theme) {
        let zoom = ctx.zoom_factor();
        let (kind, scale) = self.applied.unwrap_or((t.kind, 1.0));
        if self.applied.is_none() || kind != t.kind {
            t.apply(ctx);
        }
        if self.prefs.scale != scale {
            self.prefs.scale =
                if self.prefs.scale.is_finite() { self.prefs.scale.clamp(0.6, 2.5) } else { 1.0 };
            ctx.set_zoom_factor(self.prefs.scale);
        } else if self.applied.is_some() && zoom != scale && ctx.options(|o| o.zoom_with_keyboard) {
            // Cmd + and Cmd - are handled by egui itself.
            self.prefs.scale = zoom;
        }
        self.applied = Some((t.kind, self.prefs.scale));
    }

    fn home(&mut self, ui: &mut Ui, t: &Theme) {
        let ctx = ui.ctx().clone();
        let action = CentralPanel::no_frame()
            .frame(Frame::new().fill(t.bg))
            .show(ui, |ui| home::ui(ui, t, &self.prefs, &self.missing))
            .inner;
        if let Some(action) = action {
            self.act(&ctx, action);
        }
        if let Some(Dialog::Settings(d)) = &mut self.dialogs.open {
            let backups = self.places.backups().map(|b| b.dir);
            let shell = Shell { backups: backups.as_deref(), guard: Some(self.guard), ..Shell::default() };
            let mut on = On::Home { prefs: &mut self.prefs, commands: &mut self.commands };
            if !d.ui(&ctx, &mut on, &shell) {
                self.dialogs.open = None;
            }
        }
    }

    fn book(&mut self, ui: &mut Ui, t: &Theme) {
        let Some(session) = &mut self.session else { return };
        let ctx = ui.ctx().clone();
        let state = bars::SaveState::of(session);
        let backups = self.places.backups().map(|b| b.dir);
        let backup_problem = session.backup_problem.as_ref().map(bars::short);
        let path = session.path.clone();
        let shell = Shell {
            path: path.as_deref(),
            locked: session.key.is_some(),
            backups: backups.as_deref(),
            backup_problem: backup_problem.as_deref(),
            guard: Some(self.guard),
        };
        let mut ask = false;
        let mut cx = look_at(session, &mut self.prefs, &mut self.commands);
        if !cx.nav.focus {
            bars::rail(ui, &mut cx);
            ask = bars::top(ui, &mut cx, &state);
        }
        self.dialogs.panel(ui, &mut cx, &mut self.views.write.editor);
        CentralPanel::no_frame().frame(Frame::new().fill(t.bg)).show(ui, |ui| self.views.ui(ui, &mut cx));
        if std::mem::take(&mut self.views.write.needs_room)
            && matches!(self.dialogs.open, Some(Dialog::Find(_)))
        {
            self.views.write.editor.found.clear();
            self.dialogs.open = None;
        }
        self.dialogs.ui(&ctx, &mut cx, &shell);
        if ask {
            self.prompt = Some(Prompt::for_problem(session.problem.as_ref()));
        }
        let window = ctx.clone();
        if session.spell(move || window.request_repaint()) {
            ctx.request_repaint();
        }
        if let Some(request) = self.dialogs.request.take() {
            self.change_password(&ctx, request);
        }
    }

    fn run_commands(&mut self, ctx: &Context) {
        for command in std::mem::take(&mut self.commands) {
            ctx.request_repaint();
            if self.is_copy() && !editorial::may_run(&command) {
                continue;
            }
            if (self.session.is_some() || command == Command::Settings) && self.dialogs.run(&command) {
                continue;
            }
            match (command, &mut self.session) {
                (Command::Say(s), _) => self.say(ctx, s),
                (Command::BringIn(_), Some(_)) => {
                    if let Some(path) = (self.pick)(Pick::Edited) {
                        self.commands.push(Command::BringIn(Some(path)));
                    }
                }
                (Command::Changes, Some(s)) => {
                    (s.nav.view, s.nav.focus) = (View::Write, false);
                    self.views.write.show_changes();
                }
                (Command::NewBook, _) => self.act(ctx, Action::New { import: false }),
                (Command::OpenBook, _) => self.act(ctx, Action::Pick),
                (Command::Shortcuts, _) => self.prompt = Some(Prompt::Shortcuts),
                (Command::CloseBook, Some(_)) => self.leave(ctx, Then::Home),
                (Command::SaveNow, Some(s)) => {
                    self.undecided = false;
                    if s.unsaved() {
                        s.save_now();
                    } else {
                        self.say(ctx, tr("Everything is saved."));
                    }
                }
                (Command::Password, Some(s)) => {
                    let dialog = crate::dialogs::password::Password::new(s.key.is_some());
                    self.dialogs.open = Some(Dialog::Password(dialog));
                }
                (Command::Versions, Some(s)) => {
                    if let Some(path) = s.path.clone() {
                        self.act(ctx, Action::Versions(path));
                    }
                }
                (Command::Undo, Some(_)) => self.step_back(ctx, false),
                (Command::Redo, Some(_)) => self.step_back(ctx, true),
                (Command::Write(id), Some(s)) => (s.nav.node, s.nav.view) = (Some(id), View::Write),
                (Command::OpenSheet(id), Some(s)) => (s.nav.sheet, s.nav.view) = (Some(id), View::World),
                _ => {}
            }
        }
    }

    /// Undo and redo. The cursor goes back to where the change was, in whichever editor.
    fn step_back(&mut self, ctx: &Context, redo: bool) {
        let Some(s) = &mut self.session else { return };
        let editor = &mut self.views.write.editor;
        let label = if redo { s.history.redo_label() } else { s.history.undo_label() };
        let here = place::last_place(ctx).or(editor.place());
        let before = s.book.clone();
        let place = if redo { s.history.redo(&mut s.book, here) } else { s.history.undo(&mut s.book, here) };
        let Some(place) = place else { return };
        s.revision += 1;
        s.count_step(label);
        // Before a redo the cursor may have been anywhere.
        let Some(place) = (if redo { changed(&before, &s.book, place) } else { place }) else { return };
        let there = |id| s.book.get(id).is_some() && s.book.is_live(id);
        match (s.nav.view, place.0) {
            (View::Write, TextRef::Scene(id) | TextRef::Notes(id)) if there(id) => {
                let notes = matches!(place.0, TextRef::Notes(_));
                if notes || here.is_none_or(|(text, _)| text != place.0) {
                    s.nav.node = Some(id);
                }
                if notes {
                    self.views.write.show_notes();
                }
            }
            (View::World, TextRef::Sheet(id)) if s.book.sheets.contains_key(&id) => s.nav.sheet = Some(id),
            (View::Write | View::World, _) => {}
            // The cursor waits there until she writes again.
            _ => return editor.restore(Some(place)),
        }
        place::go_back_to(ctx, place);
    }

    fn say(&mut self, ctx: &Context, message: impl Into<String>) {
        self.toast = Some((message.into(), ctx.input(|i| i.time)));
    }

    fn show_toast(&mut self, ctx: &Context, t: &Theme) {
        let now = ctx.input(|i| i.time);
        let Some((message, since)) = &self.toast else { return };
        // Longer messages stay longer.
        let stay = 4.0 + message.chars().count() as f64 / 25.0;
        if now - since > stay {
            self.toast = None;
            return;
        }
        Area::new(Id::unique("toast"))
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -40.0))
            .order(Order::Foreground)
            .show(ctx, |ui| {
                ui.set_max_width(520.0);
                Frame::new()
                    .fill(t.text)
                    .corner_radius(10)
                    .inner_margin(Margin::symmetric(16, 10))
                    .shadow(t.shadow(16))
                    .show(ui, |ui| {
                        ui.label(widgets::text(message, 13.5, 500.0, t.raised));
                    });
            });
        ctx.request_repaint_after_secs((stay - (now - since)).max(0.05) as f32);
    }
}

/// Where a text changed: the one she was in, or else the first scene.
fn changed(old: &Book, new: &Book, place: Place) -> Place {
    let end = |at| Some((at, place::end_of_change(old.text(at)?, new.text(at)?)?));
    let same = |id: &NodeId| old.get(*id).zip(new.get(*id)).is_some_and(|(a, b)| std::ptr::eq(a, b));
    place.and_then(|(at, _)| end(at)).or_else(|| {
        let scenes = new.scenes().into_iter().filter(|id| !same(id));
        scenes.flat_map(|id| [TextRef::Scene(id), TextRef::Notes(id)]).find_map(end)
    })
}

/// What the author chose on the first screen or in a question about a file.
#[derive(Debug, PartialEq)]
pub enum Action {
    Open(PathBuf),
    /// Asks which book to open.
    Pick,
    New {
        import: bool,
    },
    Sample,
    Show(PathBuf),
    Versions(PathBuf),
    Forget(PathBuf),
    Settings,
    Shortcuts,
}

/// What the screens work with.
fn look_at<'a>(s: &'a mut Session, prefs: &'a mut Prefs, commands: &'a mut Vec<Command>) -> Cx<'a> {
    Cx {
        book: &mut s.book,
        history: &mut s.history,
        revision: &mut s.revision,
        counts: &mut s.counts,
        images: &mut s.images,
        speller: &s.speller,
        theme: Theme::of(prefs.theme),
        prefs,
        nav: &mut s.nav,
        commands,
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.or_save(|app| App::ui(app, ui));
    }
    #[cfg(target_os = "linux")]
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.exit();
    }
    #[cfg(not(target_os = "linux"))]
    fn on_exit(&mut self) {
        self.exit();
    }
}
