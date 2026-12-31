//! Replacing one match, those of a scene, or all of them.

use super::{Find, enter};
use crate::{
    cx::{Cx, View},
    editor::Editor,
    i18n::tr,
    widgets::{self, number},
};
use eframe::egui::*;
use loom_core::{NodeId, Para, TextRef, find};

impl Find {
    pub(super) fn replace_ui(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) {
        let t = cx.theme;
        let enter = enter(ui, self.with_field).1;
        let field = widgets::field(ui, tr("Replace with"), tr("Replace with"), &mut self.with).id;
        self.with_field = Some(field);
        let scene = self.scene(cx, editor);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add_enabled_ui(self.results.count > 0, |ui| {
                let this = widgets::secondary(ui, &t, "", tr("Replace"));
                if this.on_hover_text(tr("Replace this match and go to the next one")).clicked() || enter {
                    self.replace_this(ui, cx, editor);
                    self.keep_keyboard(ui, enter.then_some(field));
                }
            });
            ui.add_enabled_ui(scene.is_some(), |ui| {
                let here = widgets::secondary(ui, &t, "", tr("In this scene"));
                let here = here.on_hover_text(tr("Replace every match in this scene"));
                if let Some(id) = scene.filter(|_| here.clicked()) {
                    self.replace_in(cx, &[id]);
                }
            });
            ui.add_enabled_ui(self.results.in_scenes().1 > 0, |ui| {
                if widgets::secondary(ui, &t, "", tr("All…")).clicked() {
                    self.refresh(cx, editor);
                    self.ask = true;
                }
            });
        });
    }

    /// The scene the author is in, if there is something to replace.
    fn scene(&self, cx: &Cx, editor: &Editor) -> Option<NodeId> {
        let at = editor.selection().map(|s| s.0).filter(|_| cx.nav.view == View::Write);
        let id = match at {
            Some(TextRef::Scene(id)) => id,
            _ => cx.nav.node?,
        };
        (self.results.hits_in(id) > 0).then_some(id)
    }

    /// Replaces the selected match; without one, goes to the next.
    fn replace_this(&mut self, ui: &Ui, cx: &mut Cx, editor: &mut Editor) {
        self.refresh(cx, editor);
        let hit = self.current(editor).and_then(|i| self.results.get(i));
        let Some((at @ TextRef::Scene(_), range)) = hit else {
            return self.step(ui, cx, editor, true, None);
        };
        let with = self.with.clone();
        let end = cx.edit("replace", |b| {
            let text = b.text_mut(at)?;
            let para = text.para(range.start.para);
            let byte = range.start.byte;
            let format = para.marks.iter().find(|m| m.start <= byte && byte < m.end).map(|m| m.format);
            let mut new = Para::default();
            new.push(&with, format.unwrap_or_default());
            Some(text.replace(range, &vec![new].into()))
        });
        let Some(end) = end else { return };
        self.refresh(cx, editor);
        editor.select(at, end..end);
        if let Some(next) = self.results.from(at, &(end..end), true) {
            self.go(cx, editor, next);
        }
    }

    fn replace_in(&mut self, cx: &mut Cx, scenes: &[NodeId]) {
        let count = cx.edit("replace", |b| find::replace_all(b, scenes, &self.query, &self.with));
        cx.say(match count {
            1 => tr("Replaced 1 match.").to_owned(),
            n => format!("{} {} {}", tr("Replaced"), number(n), tr("matches.")),
        });
    }

    pub(super) fn confirm(&mut self, ctx: &Context, cx: &mut Cx) {
        let (scenes, count) = self.results.in_scenes();
        let places = if count == 1 { tr("match") } else { tr("matches") };
        let inside = if scenes.len() == 1 { tr("scene") } else { tr("scenes") };
        // So that a word is not changed in another book by mistake.
        let of = match self.results.books().as_slice() {
            [] => String::new(),
            [one] => format!(" {} “{}”", tr("of"), one.name),
            all => format!(" {} {} {}", tr("in"), all.len(), tr("books")),
        };
        let (verb, action, what) = if self.with.is_empty() {
            let what = format!("“{}” {}", self.query.text, tr("will be taken out of"));
            (tr("Remove"), tr("Remove all"), what)
        } else {
            let what = format!("“{}” {} “{}” {}", self.query.text, tr("becomes"), self.with, tr("in"));
            (tr("Replace"), tr("Replace all"), what)
        };
        let head = format!("{verb} {} {places}?", number(count));
        let undo = tr("You can undo this in one step.");
        let body = format!("{what} {} {inside}{of}. {undo}", number(scenes.len()));
        let answer = widgets::confirm(ctx, &cx.theme, "replace all", &head, &body, action);
        if answer == Some(true) {
            self.replace_in(cx, &scenes);
        }
        self.ask = answer.is_none();
    }
}
