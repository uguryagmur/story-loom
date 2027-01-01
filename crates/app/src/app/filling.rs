//! Puts characters and places into the scene she is writing, as soon as its text makes it certain.

use super::{App, look_at};
use crate::i18n::tr;
use eframe::egui::Context;
use loom_core::{TextRef, cast::Names};
use std::time::Duration;

/// Seconds between two looks at the text. Shorter than the pause that ends a run of typing, so that
/// one undo takes back the words together with what they have filled in.
const PAUSE: f64 = 0.6;

#[derive(Default)]
pub struct Filling {
    /// The revision that was read last, and when.
    read: u64,
    at: f64,
}

impl App {
    pub(super) fn fill_in(&mut self, ctx: &Context) {
        let Some(s) = self.session.as_mut().filter(|s| s.revision != self.filling.read) else { return };
        let label = s.history.undo_label().filter(|l| *l == "typing");
        // After an undo she may want the redo, which a change would take away.
        let writes = label.is_some() && s.history.redo_label().is_none() && self.prefs.editor.fill_in;
        let now = ctx.input(|i| i.time);
        let wait = PAUSE - (now - self.filling.at);
        if writes && (0.0..=PAUSE).contains(&wait) {
            return ctx.request_repaint_after(Duration::from_secs_f64(wait.max(0.01)));
        }
        self.filling = Filling { read: s.revision, at: now };
        let place = self.views.write.editor.place();
        let (Some(label), true, Some((TextRef::Scene(id), _))) = (label, writes, place) else { return };
        let names = Names::new(&s.book);
        let missing = s.book.get(id).map(|n| names.missing(n)).unwrap_or_default();
        if missing.is_empty() {
            return;
        }
        let who = missing.iter().filter_map(|m| s.book.sheets.get(m)).map(|s| s.name.clone()).collect();
        let mut cx = look_at(s, &mut self.prefs, &mut self.commands);
        cx.edit_run(label, place, |b| names.fill(b.node_mut(id)));
        self.filling.read = s.revision;
        let words = tr!("Now in this scene: {names}", names = crate::widgets::list(who));
        self.say(ctx, words);
    }
}
