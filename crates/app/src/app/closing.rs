//! Leaving a book: everything typed is saved first, and if that is impossible, kept elsewhere.

use super::{
    App,
    jobs::{self, Job, Ready},
    look_at,
    prompts::{Prompt, explain},
};
use crate::{dialogs::Dialogs, editor::place, i18n::tr, views::Views};
use eframe::egui::*;
use loom_core::store::{Saver, StoreError};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
};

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
        (self.prompt, self.undecided) = (None, false);
        self.look_for_missing(ctx);
    }
    pub(super) fn look_for_missing(&mut self, ctx: &Context) {
        self.jobs.push(Job::start(ctx, None, jobs::missing(&self.prefs)).harmless());
    }

    /// Closes although the last changes cannot be saved. They go to the earlier versions.
    pub(super) fn close_anyway(&mut self, ctx: &Context) {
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
        jobs::rescue(&backups, &s.book, s.key.clone(), &crate::clock::now())?;
        if let Some(recent) = s.path.as_deref().and_then(|p| self.prefs.recent_mut(p)) {
            recent.rescued = true;
        }
        Ok(())
    }

    /// The program ends, whether the author closed the window or the system asks for it.
    pub fn exit(&mut self) {
        self.settle();
        self.remember();
        let pending_key = self.new_key.take().and_then(|_| self.encrypt_backups());
        if let Some(mut s) = self.session.take() {
            s.save_now();
            // Waiting for a disk that does not answer would keep the program from ending.
            let silent = s.is_silent();
            s.let_go();
            let result = s.saver.take().map_or(Ok(()), Saver::finish);
            if (silent || result.is_err()) && s.unsaved() {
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

    /// Something in the program is broken and it is about to end. The text is saved first. If the
    /// book itself is broken, it goes back to the last change after which it was sound.
    pub(super) fn save_after_a_crash(&mut self) {
        while let Some(s) = &mut self.session {
            if catch_unwind(AssertUnwindSafe(|| s.book.check())).is_ok() {
                break;
            }
            s.revision += 1;
            if s.history.undo(&mut s.book, None).is_none() {
                self.session = None; // the file is better than this
            }
        }
        self.exit();
    }
}
