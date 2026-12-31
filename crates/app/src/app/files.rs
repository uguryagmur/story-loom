//! Opening, creating, saving and closing book files. Slow work runs in `jobs`.

use super::{
    Action, App,
    jobs::{self, Done, Fresh, Job, Ready, Source},
    names,
    prompts::{Answer, Prompt, explain},
};
use crate::{
    clock,
    cx::Command,
    dialogs::{Dialog, Dialogs, import::Import, password::Request},
    i18n::tr,
    prefs::{Prefs, books_dir, data_dir, file_name},
    sample,
    session::Session,
    theme::Theme,
    views::{Views, home::new_book::NewBook},
};
use eframe::egui::*;
use loom_core::store::{Backups, Saver, StoreError};
use std::path::{Path, PathBuf};

/// Where things are on this computer.
#[derive(Clone, Debug)]
pub struct Places {
    /// Settings and backups; `None` keeps neither.
    pub data: Option<PathBuf>,
    /// The folder for new books.
    pub books: PathBuf,
}
impl Places {
    pub fn system() -> Self {
        Self { data: Some(data_dir()), books: books_dir() }
    }
    pub fn nowhere() -> Self {
        Self { data: None, books: std::env::temp_dir().join("StoryLoom") }
    }
    pub fn backups(&self) -> Option<Backups> {
        self.data.as_ref().map(|d| Backups { dir: d.join("backups") })
    }
}

/// Dropped files that are offered for import. Plain text can be anything: it is imported only
/// when the author asks for it.
const MANUSCRIPTS: [&str; 4] = ["docx", "xlsx", "md", "markdown"];

/// What the author is asked to choose with the dialog of the system.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    Book,
    /// A folder for a book, starting from this one.
    Folder(PathBuf),
}

pub fn ask_system(pick: Pick) -> Option<PathBuf> {
    match pick {
        Pick::Book => rfd::FileDialog::new()
            .set_title(tr("Open a book"))
            .add_filter(tr("StoryLoom books"), &["loom"])
            .pick_file(),
        Pick::Folder(from) => {
            let start = from.ancestors().find(|p| p.is_dir()).unwrap_or(&from).to_owned();
            rfd::FileDialog::new()
                .set_title(tr("Choose a folder for the book"))
                .set_directory(start)
                .pick_folder()
        }
    }
}

/// What comes after the open book is saved and closed.
pub enum Then {
    Home,
    Exit,
    /// A new book, with the manuscript to import into it.
    Show(Box<Ready>, Option<PathBuf>),
}

impl App {
    pub(super) fn act(&mut self, ctx: &Context, action: Action) {
        match action {
            Action::Open(path) => self.open(ctx, path),
            Action::Pick => {
                if let Some(path) = (self.pick)(Pick::Book) {
                    self.open(ctx, path);
                }
            }
            Action::New { import } => self.prompt = Some(self.new_book(import)),
            Action::Sample => {
                let mut book = sample::book();
                book.uid.clear();
                self.create(
                    ctx,
                    Fresh { book, folder: self.places.books.clone(), password: None, import: false },
                );
            }
            Action::Show(path) => {
                if let Err(e) = names::show_in_folder(&path) {
                    self.say(ctx, format!("{} {e}", tr("The folder could not be opened:")));
                }
            }
            Action::Versions(path) => {
                let open = self.session.as_ref().filter(|s| s.path.as_ref() == Some(&path));
                let known = self.prefs.recent(&path);
                let uid = open.map(|s| s.book.uid.clone()).or(known.map(|r| r.uid.clone()));
                let list = self.places.backups().zip(uid).map(|(b, uid)| b.list(&uid));
                if let Some(recent) = self.prefs.recent_mut(&path) {
                    recent.rescued = false;
                }
                self.dialogs.open = None;
                self.prompt = Some(Prompt::Versions { path, list: list.unwrap_or_default() });
            }
            Action::Forget(path) => {
                self.prefs.recent.retain(|r| r.path != path);
                self.say(
                    ctx,
                    tr("Removed from the list. The file and its earlier versions are still there."),
                );
            }
            Action::Settings => self.commands.push(Command::Settings),
            Action::Shortcuts => self.commands.push(Command::Shortcuts),
        }
    }

    fn new_book(&self, import: bool) -> Prompt {
        let folder = self.places.books.clone();
        Prompt::New(Box::new(NewBook::new(&self.prefs.author, self.prefs.language, folder, import)))
    }

    // --- opening ---------------------------------------------------------------------------

    pub fn open(&mut self, ctx: &Context, path: PathBuf) {
        let path = std::path::absolute(&path).unwrap_or(path);
        if self.session.as_ref().is_some_and(|s| s.path.as_ref() == Some(&path)) {
            return self.say(ctx, tr("This book is open already."));
        }
        self.start_opening(ctx, Source::book(path), None);
    }
    fn start_opening(
        &mut self,
        ctx: &Context,
        source: Source,
        password: Option<crate::dialogs::password::Secret>,
    ) {
        if !self.waiting() {
            let job = Job::start(ctx, Some(tr("Opening the book…")), move || jobs::open(source, password));
            self.jobs.push(job.harmless());
        }
    }
    fn create(&mut self, ctx: &Context, fresh: Fresh) {
        if !self.waiting() {
            self.jobs.push(Job::start(ctx, Some(tr("Making the book…")), move || jobs::create(fresh)));
        }
    }
    /// Whether something runs that the author waits for. Only one such thing at a time.
    pub(super) fn waiting(&self) -> bool {
        self.jobs.iter().any(|j| j.waiting.is_some())
    }

    /// Puts a book on the screen. No other book is open any more.
    fn show(&mut self, ctx: &Context, ready: Ready, manuscript: Option<PathBuf>) {
        let Ready { file, book, import, copy } = ready;
        let path = file.path().to_owned();
        self.prefs.opened(&path, clock::now());
        let notify = {
            let ctx = ctx.clone();
            move || ctx.request_repaint()
        };
        let mut session = Session::open(book, file, self.places.backups(), notify);
        if let Some(recent) = self.prefs.recent(&path) {
            session.nav.view = recent.view;
            session.nav.node = recent.node.filter(|n| session.book.get(*n).is_some()).or(session.nav.node);
            if recent.rescued {
                let message = tr(
                    "The last changes could not be saved in this file. Look under Settings, Safety, Earlier versions.",
                );
                self.say(ctx, message);
            }
        }
        self.session = Some(session);
        // Nothing of the last book may stay on the screen.
        (self.views, self.dialogs) = (Views::default(), Dialogs::default());
        (self.prompt, self.undecided, self.new_key) = (None, false, None);
        self.remember();
        if copy {
            let name = file_name(&path);
            self.say(ctx, format!("{} “{name}”", tr("This is a separate copy:")));
        }
        if let Some(path) = manuscript {
            let mut import = Import::default();
            import.read(ctx, vec![path]);
            self.dialogs.open = Some(Dialog::Import(import));
        } else if import {
            self.commands.push(Command::Import);
        }
        ctx.request_repaint();
    }

    /// Keeps in the list of books what the first screen shows.
    fn remember(&mut self) {
        let Some(s) = &self.session else { return };
        let Some(recent) = s.path.as_deref().and_then(|p| self.prefs.recent_mut(p)) else { return };
        names::describe(recent, s);
        recent.uid.clone_from(&s.book.uid);
        (recent.view, recent.node) = (s.nav.view, s.nav.node);
    }

    // --- closing ---------------------------------------------------------------------------

    /// Saves the open book and goes on with `then` once everything is on disk.
    pub(super) fn leave(&mut self, ctx: &Context, then: Then) {
        self.leaving = Some(then);
        (self.prompt, self.dialogs.open) = (None, None);
        if let Some(s) = &mut self.session {
            s.save_now();
        }
        self.go_on(ctx);
    }
    fn go_on(&mut self, ctx: &Context) {
        let Some(then) = self.leaving.take() else { return };
        if let Some(s) = self.session.as_mut().filter(|s| s.unsaved() && s.saver.is_some()) {
            if s.problem.is_none() {
                s.save_now();
            }
            self.leaving = Some(then);
            return;
        }
        self.remember();
        match then {
            // The book stays until the window is gone.
            Then::Exit => ctx.send_viewport_cmd(ViewportCommand::Close),
            Then::Home => self.close(ctx),
            Then::Show(ready, manuscript) => {
                self.close(ctx);
                self.show(ctx, *ready, manuscript);
            }
        }
    }
    fn close(&mut self, ctx: &Context) {
        self.session = None;
        (self.views, self.dialogs) = (Views::default(), Dialogs::default());
        (self.prompt, self.undecided) = (None, false);
        self.look_for_missing(ctx);
    }
    fn look_for_missing(&mut self, ctx: &Context) {
        self.jobs.push(Job::start(ctx, None, jobs::missing(&self.prefs)).harmless());
    }

    /// Closes although the last changes cannot be saved. They go to the earlier versions.
    fn close_anyway(&mut self, ctx: &Context) {
        match self.rescue() {
            Ok(()) => {
                // What is left to save is safe elsewhere.
                if let Some(s) = &mut self.session {
                    s.saved = s.revision;
                }
                self.go_on(ctx);
                self.say(ctx, tr("The last changes are kept among the earlier versions of the book."));
            }
            Err(e) => {
                let text = format!("{} {}", tr("A copy could not be made either."), explain(&e).1);
                self.prompt = Some(Prompt::NotSaved { error: Some(text) });
            }
        }
    }
    fn rescue(&mut self) -> Result<(), StoreError> {
        let (Some(s), Some(backups)) = (&self.session, self.places.backups()) else {
            return Err(std::io::Error::other(tr("There is no folder for backups.")).into());
        };
        jobs::rescue(&backups, &s.book, s.key.clone(), &clock::now())?;
        if let Some(recent) = s.path.as_deref().and_then(|p| self.prefs.recent_mut(p)) {
            recent.rescued = true;
        }
        Ok(())
    }

    /// The program ends, whether the author closed the window or the system asks for it.
    pub fn exit(&mut self) {
        self.remember();
        let pending_key = self.new_key.take().and_then(|_| self.encrypt_backups());
        if let Some(mut s) = self.session.take() {
            s.save_now();
            let result = s.saver.take().map_or(Ok(()), Saver::finish);
            if result.is_err() && s.unsaved() {
                self.session = Some(s);
                // Nobody is there any more to be told if this fails, too.
                _ = self.rescue();
            }
        }
        if let Some(work) = pending_key {
            work();
        }
        std::mem::take(&mut self.jobs).into_iter().for_each(Job::finish);
        if let Some(dir) = &self.places.data {
            _ = self.prefs.save(dir);
        }
    }

    // --- every frame -----------------------------------------------------------------------

    /// Before anything is shown: closing the window, losing the focus, dropped files.
    pub(super) fn watch_window(&mut self, ctx: &Context) {
        let (closing, away, back) = ctx.input(|i| {
            let focus = |on| i.events.contains(&Event::WindowFocused(on));
            (i.viewport().close_requested(), focus(false), focus(true))
        });
        if closing && self.session.as_ref().is_some_and(|s| s.unsaved() && s.saver.is_some()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.leave(ctx, Then::Exit);
        }
        if away {
            if let Some(s) = &mut self.session {
                s.save_now();
            }
            self.changed = self.changed.map(|_| f64::NEG_INFINITY);
        }
        if back && self.session.is_none() {
            self.look_for_missing(ctx);
        }

        let dropped =
            ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_owned()).collect::<Vec<_>>());
        let has = |p: &Path, end: &str| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(end));
        if let Some(path) = dropped.iter().find(|p| has(p, "loom")) {
            self.open(ctx, path.clone());
        } else if let Some(first) = dropped.first() {
            let known = |p: &PathBuf| MANUSCRIPTS.iter().any(|end| has(p, end));
            if known(first) {
                self.offer_import(ctx, dropped.iter().filter(|p| known(p)).cloned().collect());
            } else if self.session.is_none() {
                self.open(ctx, first.clone());
            }
        }

        let (rect, maximized) = ctx.input(|i| (i.viewport().inner_rect, i.viewport().maximized));
        self.prefs.maximized = maximized.unwrap_or(self.prefs.maximized);
        if let Some(size) = rect.map(|r| r.size() * ctx.zoom_factor()).filter(|_| maximized != Some(true)) {
            self.prefs.window = Some([size.x.round(), size.y.round()]);
        }
    }

    /// Manuscripts were dropped on the window: they go into the open project, or the first one
    /// into a new one.
    fn offer_import(&mut self, ctx: &Context, mut paths: Vec<PathBuf>) {
        // The screens take what is dropped for a picture.
        ctx.input_mut(|i| i.raw.dropped_files.clear());
        match (&mut self.prompt, &mut self.dialogs.open) {
            (Some(Prompt::New(form)), _) => form.take_file(paths.swap_remove(0)),
            (Some(_), _) | (None, Some(Dialog::Password(_))) => {}
            (None, Some(Dialog::Import(import))) => import.read(ctx, paths),
            (None, open) if self.session.is_some() => {
                let mut import = Import::default();
                import.read(ctx, paths);
                *open = Some(Dialog::Import(import));
            }
            _ => {
                let mut prompt = self.new_book(true);
                if let Prompt::New(form) = &mut prompt {
                    form.take_file(paths.swap_remove(0));
                }
                self.prompt = Some(prompt);
            }
        }
    }

    /// Collects what the background has done and saves when it is time.
    pub(super) fn look_after_files(&mut self, ctx: &Context) {
        let now = ctx.input(|i| i.time);
        let mut i = 0;
        while i < self.jobs.len() {
            match self.jobs[i].poll() {
                None => i += 1,
                Some(done) => {
                    self.jobs.remove(i);
                    match done {
                        Some(done) => self.finished(ctx, done),
                        None => self.say(ctx, tr("Something went wrong. Please try it again.")),
                    }
                }
            }
        }
        let Some(s) = &mut self.session else { return };
        let news = s.tick(now);
        if let Some(wait) = s.next_save(now) {
            ctx.request_repaint_after_secs(wait.max(0.0) as f32);
        }
        if news.saved {
            self.undecided = false;
            if self.new_key.is_some_and(|r| s.saved >= r) {
                self.new_key = None;
                self.password_is_saved(ctx);
            }
            self.remember();
            match self.prompt {
                Some(Prompt::NotSaved { .. }) => self.prompt = None,
                Some(Prompt::Changed { .. }) => {
                    self.prompt = None;
                    self.say(ctx, tr("Your version is saved. The other one is kept next to it."));
                }
                _ => {}
            }
        }
        if news.failed {
            self.save_failed();
        }
        if news.no_backup {
            self.say(
                ctx,
                tr("The book is saved, but a backup could not be made. Settings, Safety says why."),
            );
        }
        self.go_on(ctx);
    }

    fn save_failed(&mut self) {
        let Some(problem) = self.session.as_ref().and_then(|s| s.problem.as_ref()) else { return };
        let changed = matches!(problem, StoreError::ChangedOutside);
        match &mut self.prompt {
            Some(Prompt::NotSaved { error }) => *error = Some(tr("It did not work this time either.").into()),
            Some(Prompt::Changed { error }) => *error = Some(explain(problem).1),
            Some(_) => {}
            None => {
                // The top bar shows every failure; a question comes only when one is needed.
                let ask = self.leaving.is_some() || (changed && !self.undecided);
                self.undecided |= changed;
                self.prompt = ask.then(|| Prompt::for_problem(Some(problem)));
            }
        }
    }

    fn finished(&mut self, ctx: &Context, done: Done) {
        match done {
            Done::Opened(_, Ok(ready)) => self.leave(ctx, Then::Show(ready, None)),
            Done::Created(Ok(ready)) => {
                let form = if let Some(Prompt::New(form)) = &mut self.prompt { Some(form) } else { None };
                let manuscript = form.and_then(|f| f.file.take());
                self.leave(ctx, Then::Show(ready, manuscript));
            }
            Done::Opened(source, Err(e)) => {
                self.prompt = Some(match e {
                    StoreError::NeedsPassword => Prompt::password(source, false),
                    StoreError::WrongPassword => Prompt::password(source, true),
                    error => Prompt::CannotOpen { source, error },
                });
            }
            Done::Created(Err(e)) => {
                let (head, body) = explain(&e);
                match &mut self.prompt {
                    Some(Prompt::New(form)) => form.error = Some(body),
                    prompt => *prompt = Some(Prompt::Message { head, body }),
                }
            }
            Done::Moved(revision, Ok(file)) => {
                let Some(s) = &mut self.session else { return };
                let path = file.path().to_owned();
                let ctx2 = ctx.clone();
                let saver = Saver::new(file, self.places.backups(), move || ctx2.request_repaint());
                s.move_to(path.clone(), saver, revision);
                self.prefs.opened(&path, clock::now());
                (self.prompt, self.undecided) = (None, false);
                self.remember();
                self.say(ctx, format!("{} {}", tr("The book is now saved in"), names::spoken(&path)));
            }
            Done::Moved(_, Err(e)) => self.prompt = Some(Prompt::NotSaved { error: Some(explain(&e).1) }),
            Done::SetAside(Ok(mine)) => {
                let Some(theirs) = self.session.as_ref().and_then(|s| s.path.clone()) else { return };
                self.prefs.opened(&mine, clock::now());
                if let Some((s, recent)) = self.session.as_ref().zip(self.prefs.recent_mut(&mine)) {
                    names::describe(recent, s);
                }
                self.leaving = None;
                self.close(ctx);
                self.start_opening(ctx, Source::book(theirs), None);
                self.say(ctx, format!("{} “{}”", tr("Your version is kept as"), file_name(&mine)));
            }
            Done::SetAside(Err(e)) => self.prompt = Some(Prompt::Changed { error: Some(explain(&e).1) }),
            Done::Key(result) => self.key_is_ready(result),
            Done::Encrypted(Ok(())) => {}
            Done::Encrypted(Err(e)) => {
                let body = format!(
                    "{} {}",
                    tr(
                        "The book itself is protected, but some of its older backups can still be read without the password. Remove the password and set it again to try once more, or delete the old backups yourself; Settings, Safety shows where they are."
                    ),
                    explain(&e).1
                );
                let head = tr("Not all backups are protected").into();
                self.prompt = Some(Prompt::Message { head, body });
            }
            Done::Missing(paths) => self.missing = paths,
        }
    }

    // --- password --------------------------------------------------------------------------

    pub(super) fn change_password(&mut self, ctx: &Context, request: Request) {
        let Some(s) = &self.session else { return };
        let (key, Request { old, new }) = (s.key.clone(), request);
        self.jobs.push(Job::start(ctx, None, move || jobs::change_key(key, old, new)));
    }
    fn key_is_ready(&mut self, result: Result<Option<loom_core::store::Key>, StoreError>) {
        let Some(s) = &mut self.session else { return };
        match result {
            Ok(key) => {
                self.new_key = Some(s.set_key(key));
                if matches!(self.dialogs.open, Some(Dialog::Password(_))) {
                    self.dialogs.open = None;
                }
                // The list must forget the title at once.
                self.remember();
            }
            Err(e) => {
                if let Some(Dialog::Password(d)) = &mut self.dialogs.open {
                    d.waiting = false;
                    d.error = Some(match e {
                        StoreError::WrongPassword => tr("The old password is not right.").into(),
                        e => explain(&e).1,
                    });
                }
            }
        }
    }
    /// The book is on disk with its new password: the backups may follow.
    fn password_is_saved(&mut self, ctx: &Context) {
        match self.encrypt_backups() {
            Some(work) => {
                self.jobs.push(Job::start(ctx, None, work));
                self.say(ctx, tr("The book is protected with the new password."));
            }
            None if self.session.as_ref().is_some_and(|s| s.key.is_none()) => {
                let message =
                    tr("The password is removed. Earlier versions still open only with the old password.");
                self.say(ctx, message);
            }
            None => self.say(ctx, tr("The book is protected with the new password.")),
        }
    }
    fn encrypt_backups(&self) -> Option<impl FnOnce() -> Done + Send + 'static> {
        let s = self.session.as_ref()?;
        let (backups, key, uid) = (self.places.backups()?, s.key.clone()?, s.book.uid.clone());
        Some(move || Done::Encrypted(backups.encrypt_all(&uid, &key)))
    }

    // --- questions -------------------------------------------------------------------------

    pub(super) fn show_prompt(&mut self, ctx: &Context, t: &Theme) {
        let Some(mut prompt) = self.prompt.take() else { return };
        let facts = super::prompts::Facts {
            problem: self.session.as_ref().and_then(|s| s.problem.as_ref()),
            leaving: self.leaving.is_some(),
            path: self.session.as_ref().and_then(|s| s.path.as_deref()),
            waiting: self.waiting(),
        };
        let answer = prompt.ui(ctx, t, &facts);
        if !matches!(answer, Answer::Close) {
            self.prompt = Some(prompt);
        }
        match answer {
            Answer::Stay => {}
            // Without an answer the book stays open.
            Answer::Close => self.leaving = None,
            Answer::Do(action) => {
                (self.prompt, self.leaving) = (None, None);
                self.act(ctx, action);
            }
            Answer::Open(mut source, password) => {
                // The disk with the book may be gone, but its versions are not.
                if let Some((folder, _)) = source.copy.as_mut().filter(|(folder, _)| !folder.is_dir()) {
                    folder.clone_from(&self.places.books);
                }
                // The question for a password stays until the password is right.
                if !matches!(self.prompt, Some(Prompt::Password { .. })) {
                    self.prompt = None;
                }
                self.start_opening(ctx, source, password);
            }
            Answer::Folder => {
                if let Some(Prompt::New(form)) = &mut self.prompt
                    && let Some(folder) = (self.pick)(Pick::Folder(form.folder.clone()))
                {
                    form.folder = folder;
                }
            }
            Answer::Create(fresh) => {
                let book = &fresh.book;
                self.prefs.author.clone_from(&book.volume(book.first()).info.author);
                self.prefs.language = fresh.book.language;
                self.create(ctx, *fresh);
            }
            Answer::TryAgain => {
                if let Some(s) = &mut self.session {
                    s.save_now();
                }
            }
            Answer::SaveAs => self.save_as(ctx),
            Answer::CloseAnyway => self.close_anyway(ctx),
            Answer::KeepMine => {
                if let Some(s) = &mut self.session {
                    s.save_over();
                }
            }
            Answer::TakeOther => self.set_mine_aside(ctx),
        }
        ctx.request_repaint();
    }

    fn save_as(&mut self, ctx: &Context) {
        let Some(s) = &self.session else { return };
        let Some(folder) = (self.pick)(Pick::Folder(self.places.books.clone())) else { return };
        let (mut book, key, revision) = (s.book.clone(), s.key.clone(), s.revision);
        let name = s.path.as_deref().map_or_else(|| names::file_for(&book), file_name);
        self.jobs.push(Job::start(ctx, Some(tr("Saving…")), move || {
            Done::Moved(revision, names::create(&folder, &name, &mut book, key))
        }));
    }
    fn set_mine_aside(&mut self, ctx: &Context) {
        let Some((s, path)) = self.session.as_ref().and_then(|s| Some((s, s.path.clone()?))) else { return };
        let (mut book, key) = (s.book.clone(), s.key.clone());
        book.uid.clear();
        let when = clock::now().replace('T', " ").replace(':', "");
        self.jobs.push(Job::start(ctx, Some(tr("Saving…")), move || {
            let name = format!("{} ({} {when})", file_name(&path), tr("my version"));
            let folder = path.parent().unwrap_or(Path::new("."));
            Done::SetAside(names::create(folder, &name, &mut book, key).map(|f| f.path().to_owned()))
        }));
    }

    pub(super) fn store_prefs(&mut self, ctx: &Context) {
        let Some(dir) = &self.places.data else { return };
        if self.prefs == self.stored {
            self.changed = None;
            return;
        }
        let now = ctx.input(|i| i.time);
        let since = *self.changed.get_or_insert(now);
        if now - since < 1.0 {
            return ctx.request_repaint_after_secs((1.0 - (now - since)) as f32);
        }
        let result = self.prefs.save(dir);
        self.stored = Prefs::clone(&self.prefs);
        self.changed = None;
        if let Err(e) = result {
            self.say(ctx, format!("{} {e}", tr("The settings could not be saved:")));
        }
    }
}
