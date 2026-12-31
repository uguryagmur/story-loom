//! The window: navigation rail, top bar and the current view. What happens to book files is in
//! `files`, the questions about them are in `prompts`.

mod bars;
mod files;
mod jobs;
mod keys;
pub mod names;
mod prompts;

pub use files::{Pick, Places};
pub use jobs::{Fresh, Source};
pub use prompts::{Answer, day_name, explain};

use crate::{
    cx::{Command, Cx, View},
    dialogs::{
        Dialog, Dialogs,
        settings::{On, Shell},
    },
    guard::Guard,
    prefs::Prefs,
    session::Session,
    theme::{self, Theme, ThemeKind},
    views::{Views, home},
    widgets,
};
use eframe::egui::*;
use files::Then;
use jobs::Job;
use loom_core::TextRef;
use prompts::Prompt;
use std::{collections::BTreeSet, path::PathBuf};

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
    jobs: Vec<Job>,
    /// What comes after the open book is saved and closed.
    leaving: Option<Then>,
    /// The first revision that is saved with a new password; then the backups get it, too.
    new_key: Option<u64>,
    /// She was asked about a version from outside and has not decided.
    undecided: bool,
    /// Books of the list whose files are gone.
    missing: BTreeSet<PathBuf>,
    /// The settings as they are on disk, and when they were first seen to differ.
    stored: Prefs,
    changed: Option<f64>,
}

impl App {
    /// Without a place on this computer: no settings and no backups are written.
    pub fn new(ctx: &Context, prefs: Prefs, session: Option<Session>) -> Self {
        Self { session, ..Self::start(ctx, prefs, Places::nowhere(), Guard::Unavailable) }
    }
    pub fn start(ctx: &Context, prefs: Prefs, places: Places, guard: Guard) -> Self {
        theme::install_fonts(ctx);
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
            jobs: vec![look],
            leaving: None,
            new_key: None,
            undecided: false,
            missing: BTreeSet::new(),
            changed: None,
        }
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let t = Theme::of(self.prefs.theme);
        self.apply_look(&ctx, &t);
        self.watch_window(&ctx);
        self.keys_before(&ctx);
        match self.session {
            Some(_) => self.book(ui, &t),
            None => self.home(ui, &t),
        }
        self.keys_after(&ctx);
        if let Some(s) = &mut self.session {
            s.count(s.history.undo_label());
        }
        self.run_commands(&ctx);
        self.look_after_files(&ctx);
        self.show_prompt(&ctx, &t);
        self.show_waiting(&ctx, &t);
        self.show_toast(&ctx, &t);
        self.store_prefs(&ctx);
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
        let backup_problem = session.backup_problem.clone();
        let path = session.path.clone();
        let shell = Shell {
            path: path.as_deref(),
            locked: session.key.is_some(),
            backups: backups.as_deref(),
            backup_problem: backup_problem.as_deref(),
            guard: Some(self.guard),
        };
        let mut cx = Cx {
            book: &mut session.book,
            history: &mut session.history,
            revision: &mut session.revision,
            counts: &mut session.counts,
            images: &mut session.images,
            speller: &session.speller,
            prefs: &mut self.prefs,
            theme: *t,
            nav: &mut session.nav,
            commands: &mut self.commands,
        };
        if !cx.nav.focus {
            bars::rail(ui, &mut cx);
            if bars::top(ui, &mut cx, &state) {
                self.prompt = Some(Prompt::for_problem(session.problem.as_ref()));
            }
        }
        self.dialogs.panel(ui, &mut cx, &mut self.views.write.editor);
        CentralPanel::no_frame().frame(Frame::new().fill(t.bg)).show(ui, |ui| self.views.ui(ui, &mut cx));
        self.dialogs.ui(&ctx, &mut cx, &shell);
        // The language can also change by undo.
        if session.speller.language() != session.book.language {
            session.speller = loom_spell::Speller::new(session.book.language);
            ctx.request_repaint();
        }
        if let Some(request) = self.dialogs.request.take() {
            self.change_password(&ctx, request);
        }
    }

    fn run_commands(&mut self, ctx: &Context) {
        for command in std::mem::take(&mut self.commands) {
            ctx.request_repaint();
            if (self.session.is_some() || command == Command::Settings) && self.dialogs.run(&command) {
                continue;
            }
            match (command, &mut self.session) {
                (Command::Say(s), _) => self.say(ctx, s),
                (Command::NewBook, _) => self.act(ctx, Action::New { import: false }),
                (Command::OpenBook, _) => self.act(ctx, Action::Pick),
                (Command::Shortcuts, _) => self.prompt = Some(Prompt::Shortcuts),
                (Command::CloseBook, Some(_)) => self.leave(ctx, Then::Home),
                (Command::SaveNow, Some(s)) => {
                    self.undecided = false;
                    if s.unsaved() {
                        s.save_now();
                    } else {
                        self.say(ctx, crate::i18n::tr("Everything is saved."));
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
                (Command::Undo, Some(_)) => self.step_back(false),
                (Command::Redo, Some(_)) => self.step_back(true),
                (Command::Write(id), Some(s)) => (s.nav.node, s.nav.view) = (Some(id), View::Write),
                (Command::OpenSheet(id), Some(s)) => (s.nav.sheet, s.nav.view) = (Some(id), View::World),
                _ => {}
            }
        }
    }

    /// Undo and redo. The cursor goes back to where the change was.
    fn step_back(&mut self, redo: bool) {
        let Some(s) = &mut self.session else { return };
        let editor = &mut self.views.write.editor;
        let label = if redo { s.history.redo_label() } else { s.history.undo_label() };
        let here = editor.place();
        let place = if redo { s.history.redo(&mut s.book, here) } else { s.history.undo(&mut s.book, here) };
        let Some(place) = place else { return };
        s.revision += 1;
        s.count(label);
        // Notes and other pages have editors of their own, which keep their cursor.
        if let Some((TextRef::Scene(id), _)) = place {
            let elsewhere = here.is_none_or(|(text, _)| text != TextRef::Scene(id));
            if elsewhere && s.nav.view == View::Write && s.book.get(id).is_some() && s.book.is_live(id) {
                s.nav.node = Some(id);
            }
            editor.restore(place);
        }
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

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        App::ui(self, ui);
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
