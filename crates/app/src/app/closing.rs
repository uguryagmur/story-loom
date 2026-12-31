//! Leaving a book: everything typed is saved first, and if that is impossible, kept elsewhere.

use super::{
    App,
    jobs::{self, Done, Job, Ready},
    look_at,
    prompts::{Prompt, explain, sentences},
};
use crate::{clock, dialogs::Dialogs, editor::place, i18n::tr, views::Views};
use eframe::egui::*;
use loom_core::store::StoreError;
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    time::Duration,
};

/// How long the end of the program waits for the last save. Then the text is kept elsewhere.
const LAST_WAIT: Duration = Duration::from_secs(10);

/// What comes after the open book is saved and closed.
pub enum Then {
    Home,
    Exit,
    /// A new book, with the manuscript to import into it.
    Show(Box<Ready>, Option<PathBuf>),
}

impl App {
    /// Saves the open book and goes on with `then` once everything is on disk.
    pub(super) fn leave(&mut self, ctx: &Context, then: Then) {
        self.settle();
        self.leaving = Some(then);
        self.left = ctx.input(|i| i.time);
        (self.prompt, self.dialogs.open) = (None, None);
        if let Some(s) = &mut self.session {
            // A disk that did not answer before will not do so now.
            if s.unsaved() && s.is_silent() {
                self.prompt = Some(Prompt::for_problem(s.problem.as_ref()));
            }
            s.save_now();
        }
        self.go_on(ctx);
    }
    /// What is typed but not finished yet, such as a title in the binder, goes into the book.
    pub(super) fn settle(&mut self) {
        let Some(session) = &mut self.session else { return };
        self.views.write.settle(&mut look_at(session, &mut self.prefs, &mut self.commands));
        session.count(session.history.undo_label());
    }
    pub(super) fn go_on(&mut self, ctx: &Context) {
        // A password that is just being set belongs to this book, not to the next.
        if self.key_is_coming() {
            return;
        }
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
    pub(super) fn close(&mut self, ctx: &Context) {
        if let Some(mut s) = self.session.take() {
            s.let_go();
        }
        (self.views, self.dialogs) = (Views::default(), Dialogs::default());
        place::forget(ctx);
        (self.prompt, self.undecided, self.new_key) = (None, false, None);
        self.look_for_missing(ctx);
    }
    pub(super) fn look_for_missing(&mut self, ctx: &Context) {
        self.jobs.push(Job::start(ctx, None, jobs::missing(&self.prefs)).harmless());
    }

    /// Closes although the last changes cannot be saved. They go to the earlier versions.
    pub(super) fn close_anyway(&mut self, ctx: &Context) {
        let new_password = self.new_key.is_some();
        match self.rescue() {
            Ok(()) => {
                // What is left to save is safe elsewhere, and the file stays as it was.
                if let Some(s) = &mut self.session {
                    s.saved = s.revision;
                    s.abandon();
                }
                self.go_on(ctx);
                let kept = tr("The last changes are kept among the earlier versions of the book.");
                if new_password {
                    self.say(ctx, sentences(kept, tr("The password was not changed.")));
                } else {
                    self.say(ctx, kept);
                }
            }
            Err(e) => {
                let text = sentences(tr("A copy could not be made either."), &explain(&e).1);
                self.prompt = Some(Prompt::NotSaved { error: Some(text) });
            }
        }
    }
    fn rescue(&mut self) -> Result<(), StoreError> {
        let (Some(s), Some(backups)) = (&mut self.session, self.places.backups()) else {
            return Err(std::io::Error::other(tr("There is no folder for backups.")).into());
        };
        let now = clock::now().parse().unwrap_or_else(|_| jiff::Zoned::now().datetime());
        // While the file has a password, so have the changes, even if it was to be removed.
        let old = self.new_key.as_ref().and_then(|n| n.before.clone());
        backups.keep_unsaved(&s.book, s.key.clone().or(old), now)?;
        if let Some(new) = self.new_key.take() {
            s.key = new.before;
        }
        let path = s.path.clone();
        self.remember();
        if let Some(recent) = path.and_then(|p| self.prefs.recent_mut(&p)) {
            recent.rescued = true;
        }
        Ok(())
    }

    /// The program ends, whether the author closed the window or the system asks for it. Before the
    /// book is on its way to the disk, nothing that breaks may stop this.
    pub fn exit(&mut self) {
        if !survives(|| self.settle()) {
            self.go_back_to_a_sound_book();
        }
        let (keys, jobs) = std::mem::take(&mut self.jobs).into_iter().partition(|j: &Job| j.key);
        self.jobs = jobs;
        for job in keys {
            if let Some(Done::Key(result)) = job.finish() {
                survives(|| self.key_is_ready(result));
            }
        }
        survives(|| self.remember());
        let mut protect = self.new_key.as_ref().and_then(|_| self.encrypt_backups());
        if let Some(mut s) = self.session.take() {
            s.save_now();
            // Waiting for a disk that does not answer would keep the program from ending.
            let silent = s.is_silent();
            s.let_go();
            let result = s.saver.take().map_or(Ok(()), |s| s.finish_within(LAST_WAIT));
            if (silent || result.is_err()) && s.unsaved() {
                self.session = Some(s);
                // Nobody is there any more to be told if this fails, too.
                _ = self.rescue();
                protect = None;
            }
        }
        if let Some(work) = protect {
            work();
        }
        std::mem::take(&mut self.jobs).into_iter().for_each(|job| _ = job.finish());
        if let Some(dir) = &self.places.data {
            _ = self.prefs.save(dir, &self.stored);
        }
    }

    /// Something in the program is broken and it is about to end. The text is saved first.
    pub fn save_after_a_crash(&mut self) {
        self.go_back_to_a_sound_book();
        self.exit();
    }
    /// If the book itself is broken, it goes back to the last change after which it was sound.
    fn go_back_to_a_sound_book(&mut self) {
        while let Some(s) = &mut self.session {
            if survives(|| s.book.check()) {
                break;
            }
            s.revision += 1;
            if s.history.undo(&mut s.book, None).is_none() {
                self.session = None; // the file is better than this
            }
        }
    }
}

fn survives(work: impl FnOnce()) -> bool {
    catch_unwind(AssertUnwindSafe(work)).is_ok()
}
