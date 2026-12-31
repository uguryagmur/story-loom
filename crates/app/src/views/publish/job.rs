//! Slow work beside the window, so that it never freezes.

use crate::i18n;
use eframe::egui::Context;
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::mpsc::{Receiver, TryRecvError, channel},
    thread,
};

/// Work on a thread of its own. Dropping it forgets the result.
pub struct Job<T>(Receiver<Option<T>>);

/// The work ended with a panic. Nothing outside its thread was touched.
#[derive(Debug, PartialEq)]
pub struct Crashed;

impl<T: Send + 'static> Job<T> {
    pub fn start(ctx: &Context, work: impl FnOnce() -> T + Send + 'static) -> Self {
        let (tx, rx) = channel();
        let (ctx, language) = (ctx.clone(), i18n::language());
        thread::spawn(move || {
            i18n::set(language);
            _ = tx.send(catch_unwind(AssertUnwindSafe(work)).ok());
            ctx.request_repaint();
        });
        Self(rx)
    }
    /// The result, once. `None` while the work goes on.
    pub fn poll(&self) -> Option<Result<T, Crashed>> {
        match self.0.try_recv() {
            Ok(result) => Some(result.ok_or(Crashed)),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(Crashed)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait<T: Send + 'static>(job: &Job<T>) -> Result<T, Crashed> {
        loop {
            if let Some(result) = job.poll() {
                return result;
            }
            thread::yield_now();
        }
    }

    #[test]
    fn messages_from_the_thread_are_in_the_language_of_the_menus() {
        i18n::set(loom_core::Language::Finnish);
        let job = Job::start(&Context::default(), i18n::language);
        assert_eq!(wait(&job), Ok(loom_core::Language::Finnish));
    }

    #[test]
    fn a_crash_is_an_answer_too() {
        let ctx = Context::default();
        assert_eq!(wait(&Job::start(&ctx, || 7)), Ok(7));
        assert_eq!(wait(&Job::<u8>::start(&ctx, || std::panic::resume_unwind(Box::new(())))), Err(Crashed));
    }
}
