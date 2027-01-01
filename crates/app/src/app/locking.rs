//! Adding, changing and removing the password of the open book, and what else has to follow.

use super::{
    App,
    jobs::{self, Done, Job},
    prompts::{Prompt, explain},
};
use crate::{
    dialogs::{Dialog, password::Request},
    i18n::tr,
};
use eframe::egui::Context;
use loom_core::store::{Key, StoreError};

/// A password that was set, changed or removed but is not in the file yet.
pub struct NewKey {
    /// The first revision that is saved with it.
    pub revision: u64,
    /// What the file still has.
    pub before: Option<Key>,
}

impl App {
    pub(super) fn change_password(&mut self, ctx: &Context, request: Request) {
        // The password of a copy for an editor is the author's.
        let Some(s) = self.session.as_ref().filter(|s| s.book.editorial.is_none()) else { return };
        let key = s.key.clone();
        let job = Job::start(ctx, None, move || Done::Key(request.key(key.as_ref())));
        self.jobs.push(job.for_key());
    }
    pub(super) fn key_is_coming(&self) -> bool {
        self.jobs.iter().any(|j| j.key)
    }
    pub(super) fn key_is_ready(&mut self, result: Result<Option<Key>, StoreError>) {
        let asked = matches!(self.dialogs.open, Some(Dialog::Password(_)));
        let Some(s) = &mut self.session else { return };
        if !asked && self.leaving.is_none() {
            return; // she has cancelled it
        }
        match result {
            Ok(key) => {
                let before = self.new_key.take().map_or_else(|| s.key.clone(), |n| n.before);
                self.new_key = Some(NewKey { revision: s.set_key(key), before });
                if asked {
                    self.dialogs.open = None;
                }
                // The list must forget the title at once.
                self.remember();
            }
            Err(e) => {
                let error = match e {
                    StoreError::WrongPassword => tr("The old password is not right.").into(),
                    e => explain(&e).1,
                };
                if let Some(Dialog::Password(d)) = &mut self.dialogs.open {
                    (d.waiting, d.error) = (false, Some(error));
                } else {
                    let head = tr("The password was not changed").into();
                    self.leaving = None;
                    self.prompt = Some(Prompt::Message { head, body: error });
                }
            }
        }
    }
    /// The book is on disk with its new password: the backups may follow. Returns what to say.
    pub(super) fn password_is_saved(&mut self, ctx: &Context) -> &'static str {
        self.new_key = None;
        let Some(s) = self.session.as_ref().filter(|s| s.key.is_some()) else {
            return tr("The password is removed. Earlier versions still open only with the old password.");
        };
        if let Some(path) = s.path.clone() {
            let uid = s.book.uid.clone();
            let listed = self.prefs.recent.iter().filter(|r| r.uid == uid).map(|r| r.path.clone()).collect();
            let look = move || Done::Readable(jobs::readable_copies(&path, &uid, listed));
            self.jobs.push(Job::start(ctx, None, look).harmless());
        }
        if let Some(work) = self.encrypt_backups() {
            self.jobs.push(Job::start(ctx, None, work));
        }
        tr("The book is protected with the new password.")
    }
    pub(super) fn encrypt_backups(&self) -> Option<impl FnOnce() -> Done + Send + 'static> {
        let s = self.session.as_ref()?;
        let (backups, key, uid) = (self.places.backups()?, s.key.clone()?, s.book.uid.clone());
        Some(move || Done::Encrypted(backups.encrypt_all(&uid, &key)))
    }
}
