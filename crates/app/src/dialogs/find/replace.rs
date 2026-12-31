//! Replacing one match, those of a scene, or all of them.

use super::{Find, enter};
use crate::{
    cx::{Cx, View},
    editor::{Editor, remarks::scene_of},
    i18n::{count, tr},
    widgets,
};
use eframe::egui::*;
use loom_core::{NodeId, find};

impl Find {
    pub(super) fn replace_ui(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) {
        let t = cx.theme;
        let enter = enter(ui, self.with_field).1;
        let field = widgets::field(ui, tr("Replace with"), tr("Replace with"), &mut self.with).id;
        self.with_field = Some(field);
        let scene = self.scene(cx, editor);
        // Side by side, closer where the words are long, or one below the other.
        let labels = [tr("Replace##verb"), tr("In this scene"), tr("All…##replace every match")];
        let width =
            |l: &str| widgets::line(ui, widgets::text(l, 13.5, 500.0, t.text), f32::INFINITY).size().x;
        let words = labels.iter().map(|l| width(l)).sum::<f32>() + 3.0 * 8.0;
        let room = (ui.available_width() - words) / 6.0;
        let padding = ui.spacing().button_padding.x.min(room);
        let fits = padding >= 6.0;
        let row = if fits { Layout::left_to_right(Align::Center) } else { Layout::top_down(Align::Min) };
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 34.0), row, |ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            if fits {
                ui.spacing_mut().button_padding.x = padding;
            }
            ui.add_enabled_ui(self.results.count > 0, |ui| {
                let this = widgets::secondary(ui, &t, "", labels[0]);
                if this.on_hover_text(tr("Replace this match and go to the next one")).clicked() || enter {
                    self.replace_this(ui, cx, editor);
                    self.keep_keyboard(ui, enter.then_some(field));
                }
            });
            ui.add_enabled_ui(scene.is_some(), |ui| {
                let here = widgets::secondary(ui, &t, "", labels[1]);
                let here = here.on_hover_text(tr("Replace every match in this scene"));
                if let Some(id) = scene.filter(|_| here.clicked()) {
                    self.replace_in(cx, &[id]);
                }
            });
            ui.add_enabled_ui(self.results.in_scenes().1 > 0, |ui| {
                if widgets::secondary(ui, &t, "", labels[2]).clicked() {
                    self.refresh(cx, editor);
                    self.ask = true;
                }
            });
        });
    }

    /// The scene the author is in, if there is something to replace.
    fn scene(&self, cx: &Cx, editor: &Editor) -> Option<NodeId> {
        let at = editor.selection().map(|s| s.0).filter(|_| cx.nav.view == View::Write);
        let id = at.and_then(scene_of).or(cx.nav.node)?;
        (self.results.hits_in(id) > 0).then_some(id)
    }

    /// Replaces the selected match; without one, goes to the next.
    fn replace_this(&mut self, ui: &Ui, cx: &mut Cx, editor: &mut Editor) {
        self.refresh(cx, editor);
        let hit = self.current(editor).and_then(|i| self.results.get(i));
        let Some((at, range)) = hit.filter(|h| scene_of(h.0).is_some()) else {
            return self.step(ui, cx, editor, true, None);
        };
        let with = self.with.clone();
        let end = cx.edit("replace", |b| Some(find::replace_one(b.text_mut(at)?, &range, &with)));
        let Some(end) = end else { return };
        self.refresh(cx, editor);
        editor.select(at, end..end);
        if let Some(next) = self.results.from(at, &(end..end), true) {
            self.go(cx, editor, next);
        }
    }

    fn replace_in(&mut self, cx: &mut Cx, scenes: &[NodeId]) {
        let count = cx.edit("replace", |b| find::replace_all(b, scenes, &self.query, &self.with));
        cx.say(count!(count, "Replaced {n} match.", "Replaced {n} matches."));
    }

    pub(super) fn confirm(&mut self, ctx: &Context, cx: &mut Cx) {
        let (scenes, count) = self.results.in_scenes();
        let (n, word) = (scenes.len(), &self.query.text);
        let (action, head, what) = if self.with.is_empty() {
            let what = count!(
                n,
                "“{word}” will be taken out of {n} scene.",
                "“{word}” will be taken out of {n} scenes.",
                word = word
            );
            (tr("Remove all"), count!(count, "Remove {n} match?", "Remove {n} matches?"), what)
        } else {
            let what = count!(
                n,
                "“{word}” becomes “{new}” in {n} scene.",
                "“{word}” becomes “{new}” in {n} scenes.",
                word = word,
                new = self.with
            );
            (tr("Replace all"), count!(count, "Replace {n} match?", "Replace {n} matches?"), what)
        };
        // So that a word is not changed in another book by mistake.
        let place = match self.results.books().as_slice() {
            [] => None,
            [one] => Some(tr!("All of it is in “{book}”.", book = one.name)),
            all => {
                Some(count!(all.len(), "All of it is in {n} book.", "This is in {n} books of the series."))
            }
        };
        let undo = tr("You can undo this in one step.").to_owned();
        let body = [Some(what), place, Some(undo)].into_iter().flatten().collect::<Vec<_>>().join(" ");
        let answer = widgets::confirm(ctx, &cx.theme, "replace all", &head, &body, action);
        if answer == Some(true) {
            self.replace_in(cx, &scenes);
        }
        self.ask = answer.is_none();
    }
}
