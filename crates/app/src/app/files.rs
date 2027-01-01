//! Opening, creating, saving and closing book files. Slow work runs in `jobs`.

use super::{
    Action, App,
    closing::Then,
    editorial::ENDING,
    jobs::{self, Done, Fresh, Job, Ready, Source},
    names,
    prompts::{Answer, Prompt, explain, sentences},
    versions,
};
use crate::{
    clock,
    cx::Command,
    dialogs::{
        Dialog, Dialogs,
        import::{ENDINGS, Import},
    },
    editor::place,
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

/// What the author is asked to choose with the dialog of the system.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    Book,
    /// The copy that an editor has sent back.
    Edited,
    /// A folder for a book, starting from this one.
    Folder(PathBuf),
}

pub fn ask_system(pick: Pick) -> Option<PathBuf> {
    match pick {
        Pick::Book => rfd::FileDialog::new()
            .set_title(tr("Open a book"))
            .add_filter(tr("StoryLoom books"), &["loom", ENDING])
            .pick_file(),
        Pick::Edited => rfd::FileDialog::new()
            .set_title(tr("Choose the copy your editor has sent back"))
            .add_filter(tr("Copies for an editor"), &[ENDING])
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
                    self.say(ctx, tr!("The folder could not be opened: {error}", error = e));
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
        if self.waiting() || self.leaving.is_some() {
            self.next = Some(path);
            return;
        }
        let path = std::path::absolute(&path).unwrap_or(path);
        // The same file can have several names: through a link, or spelled another way.
        let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_owned());
        let open = self.session.as_ref().and_then(|s| s.path.as_deref());
        if open.is_some_and(|open| open == path || real(open) == real(&path)) {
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
            let known = self.prefs.recent.iter().map(|r| (r.path.clone(), r.uid.clone())).collect();
            let work = move || jobs::open(source, password, known);
            let job = Job::start(ctx, Some(tr("Opening the book…")), work);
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
    pub(super) fn show(&mut self, ctx: &Context, ready: Ready, manuscript: Option<PathBuf>) {
        let Ready { mut file, book, import, copy } = ready;
        file.other_version = names::other("{book}", "{when}");
        let path = file.path().to_owned();
        self.prefs.opened(&path, clock::now());
        let notify = {
            let ctx = ctx.clone();
            move || ctx.request_repaint()
        };
        let mut session = Session::open(book, file, self.places.backups(), notify);
        let mut kept = None;
        if let Some(recent) = self.prefs.recent_mut(&path) {
            session.nav.view = recent.view;
            session.nav.node = recent.node.filter(|n| session.book.get(*n).is_some()).or(session.nav.node);
            let rescued = std::mem::take(&mut recent.rescued);
            kept = self.places.backups().and_then(|b| versions::kept(&b, &session.book.uid, &path, rescued));
        }
        self.session = Some(session);
        // Nothing of the last book may stay on the screen.
        (self.views, self.dialogs) = (Views::default(), Dialogs::default());
        place::forget(ctx);
        (self.prompt, self.undecided, self.new_key) = (None, false, None);
        self.prompt = kept.map(|version| Prompt::Kept { path: path.clone(), version });
        self.remember();
        // A crash may have come before all of them had the password.
        if let Some(work) = self.encrypt_backups() {
            self.jobs.push(Job::start(ctx, None, work));
        }
        if copy {
            self.say(ctx, tr!("This is a separate copy: “{name}”", name = file_name(&path)));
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

    /// Keeps in the list of books what the first screen shows. Of a book with a password it
    /// tells nothing, whatever file it is in.
    pub(super) fn remember(&mut self) {
        let Some(s) = &self.session else { return };
        if s.key.is_some() {
            for copy in self.prefs.recent.iter_mut().filter(|r| r.uid == s.book.uid) {
                (copy.title, copy.author, copy.words, copy.colors) = Default::default();
            }
        }
        let Some(recent) = s.path.as_deref().and_then(|p| self.prefs.recent_mut(p)) else { return };
        names::describe(recent, s);
        recent.uid.clone_from(&s.book.uid);
        (recent.view, recent.node) = (s.nav.view, s.nav.node);
    }

    // --- every frame -----------------------------------------------------------------------

    /// Before anything is shown: closing the window, losing the focus, dropped files.
    pub(super) fn watch_window(&mut self, ctx: &Context) {
        let (closing, away, back) = ctx.input(|i| {
            let focus = |on| i.events.contains(&Event::WindowFocused(on));
            (i.viewport().close_requested(), focus(false), focus(true))
        });
        if closing {
            self.settle();
        }
        let unsaved = self.session.as_ref().is_some_and(|s| s.unsaved() && s.saver.is_some());
        if closing && (unsaved || self.key_is_coming()) {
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
        let edited = dropped.iter().find(|p| has(p, ENDING));
        if let Some(path) = edited.filter(|_| {
            self.prompt.is_none() && self.session.as_ref().is_some_and(|s| s.book.editorial.is_none())
        }) {
            self.commands.push(Command::BringIn(Some(path.clone())));
            ctx.input_mut(|i| i.raw.dropped_files.clear());
        } else if let Some(path) = dropped.iter().find(|p| has(p, "loom") || has(p, ENDING)) {
            self.open(ctx, path.clone());
        } else if let Some(first) = dropped.first() {
            let known = |p: &PathBuf| ENDINGS.iter().any(|end| has(p, end));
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
        if self.is_copy() {
            return;
        }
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
                    // What waits for the end of it gets its turn.
                    ctx.request_repaint();
                    match done {
                        Some(done) => self.finished(ctx, done),
                        None => self.say(ctx, tr("Something went wrong. Please try it again.")),
                    }
                }
            }
        }
        if self.prompt.is_none() && self.leaving.is_none() && !self.waiting() {
            if !self.notices.is_empty() {
                self.prompt = Some(self.notices.remove(0));
            } else if let Some(path) = self.next.take() {
                self.open(ctx, path);
            }
        }
        let Some(s) = &mut self.session else { return };
        let news = s.tick(now);
        if let Some(wait) = s.next_look(now) {
            ctx.request_repaint_after_secs(wait.max(0.0) as f32);
        }
        if news.saved {
            self.undecided = false;
            if self.new_key.as_ref().is_some_and(|n| s.saved >= n.revision) {
                let message = self.password_is_saved(ctx);
                self.say(ctx, message);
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
        if let Some(path) = self.session.as_ref().and_then(|s| s.path.clone()).filter(|_| news.was_gone) {
            self.notices.push(Prompt::Files {
                head: tr("The file of this book was gone"),
                body: tr(
                    "It was renamed, moved or deleted while the book was open. The book is safe: it is saved here now, and StoryLoom goes on with this file. If you have renamed or moved the old one, it does not get what you write from now on.",
                ),
                paths: vec![path],
            });
            ctx.request_repaint();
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
            Done::Opened(_, Ok(ready)) => match Self::refusal(&ready.book) {
                Some(why) => self.prompt = Some(why),
                None => self.leave(ctx, Then::Show(ready, None)),
            },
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
            Done::Moved(revision, Ok(mut file)) => {
                let Some(s) = &mut self.session else { return };
                let path = file.path().to_owned();
                file.other_version = names::other("{book}", "{when}");
                let ctx2 = ctx.clone();
                let saver = Saver::new(file, self.places.backups(), move || ctx2.request_repaint());
                s.move_to(path.clone(), saver, revision);
                let password = self.new_key.as_ref().is_some_and(|n| revision >= n.revision);
                self.prefs.opened(&path, clock::now());
                (self.prompt, self.undecided) = (None, false);
                self.remember();
                let mut message = tr!("The book is now saved in {place}.", place = names::spoken(&path));
                if password {
                    message = sentences(&message, self.password_is_saved(ctx));
                }
                self.say(ctx, message);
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
                self.say(ctx, tr!("Your version is kept as “{name}”.", name = file_name(&mine)));
            }
            Done::SetAside(Err(e)) => self.prompt = Some(Prompt::Changed { error: Some(explain(&e).1) }),
            Done::Key(result) => self.key_is_ready(result),
            Done::Encrypted(Ok(())) => {}
            Done::Encrypted(Err(e)) => {
                let body = sentences(
                    tr(
                        "The book itself is protected, but some of its older backups can still be read without the password. StoryLoom tries again whenever the book is opened. You can also delete the old backups yourself; Settings, Safety shows where they are."
                    ),
                    &explain(&e).1,
                );
                let head = tr("Not all backups are protected").into();
                self.notices.push(Prompt::Message { head, body });
            }
            Done::Readable(paths) if paths.is_empty() => {}
            Done::Readable(paths) => self.notices.push(Prompt::Files {
                head: tr("Some copies can still be read"),
                body: tr(
                    "The book is protected now, but these files with the same book, or an earlier state of it, open without the password. StoryLoom does not touch them. Delete the ones you do not need any more.",
                ),
                paths,
            }),
            Done::Missing(paths) => self.missing = paths,
        }
    }

    // --- questions -------------------------------------------------------------------------

    pub(super) fn show_prompt(&mut self, ctx: &Context, t: &Theme) {
        let Some(mut prompt) = self.prompt.take() else { return };
        let facts = super::prompts::Facts {
            problem: self.session.as_ref().and_then(|s| s.problem.as_ref()),
            leaving: self.leaving.is_some(),
            saving: self.session.as_ref().is_some_and(Session::is_saving),
            new_password: self
                .new_key
                .as_ref()
                .map(|_| self.session.as_ref().is_some_and(|s| s.key.is_some())),
            path: self.session.as_ref().and_then(|s| s.path.as_deref()),
            waiting: self.waiting(),
            copy: self.is_copy(),
        };
        let answer = prompt.ui(ctx, t, &facts);
        // "Keep mine" may have failed before she decided to decide later.
        let undecided = matches!(prompt, Prompt::Changed { .. });
        if !matches!(answer, Answer::Close) {
            self.prompt = Some(prompt);
        } else if let Prompt::Kept { path, .. } = &prompt
            && self.is_copy()
            && let Some(recent) = self.prefs.recent_mut(path)
        {
            // An editor has no list of earlier versions, so she is asked again the next time.
            recent.rescued = true;
        }
        match answer {
            Answer::Stay => {}
            // Without an answer the book stays open.
            Answer::Close => {
                self.leaving = None;
                if let Some(s) = self.session.as_ref().filter(|_| undecided) {
                    s.discard_saves();
                }
            }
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
        let Some(s) = self.session.as_ref().filter(|s| s.book.editorial.is_none()) else { return };
        let Some(folder) = (self.pick)(Pick::Folder(self.places.books.clone())) else { return };
        let (mut book, key, revision) = (s.book.clone(), s.key.clone(), s.revision);
        let name = s.path.as_deref().map_or_else(|| names::file_for(&book), file_name);
        self.jobs.push(Job::start(ctx, Some(tr("Saving…")), move || {
            Done::Moved(revision, names::create(&folder, &name, &mut book, key))
        }));
    }
    fn set_mine_aside(&mut self, ctx: &Context) {
        let Some((s, path)) = self.session.as_ref().and_then(|s| Some((s, s.path.clone()?))) else { return };
        // To keep hers may have been tried before. It must not happen behind her back now.
        s.discard_saves();
        let (mut book, key) = (s.book.clone(), s.key.clone());
        book.uid.clear();
        let when = names::stamp(&clock::now());
        self.jobs.push(Job::start(ctx, Some(tr("Saving…")), move || {
            let name = names::mine(&file_name(&path), &when);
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
        let result = self.prefs.save(dir, &self.stored);
        self.stored = Prefs::clone(&self.prefs);
        self.changed = None;
        if let Err(e) = result {
            self.say(ctx, tr!("The settings could not be saved: {error}", error = e));
        }
    }
}
