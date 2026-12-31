//! Find and replace in the whole book: a panel on the right, so that the page stays visible.

mod list;
mod replace;
mod results;

use crate::{
    cx::{Cx, View},
    editor::Editor,
    i18n::{count, tr},
    icons,
    views::publish::books::{shelf, spine},
    widgets::{self, number, text},
};
use eframe::egui::*;
use loom_core::{Pos, TextRef, find::Query};
use results::{Results, Scope, Source};
use std::ops::Range;

/// Seconds without typing before the book is searched.
const PAUSE: f64 = 0.2;

#[derive(Default)]
pub struct Find {
    query: Query,
    /// Search notes and sheets, too.
    more: bool,
    /// Only in the current book of a series.
    one: bool,
    with: String,
    replacing: bool,
    results: Results,
    /// The match the author went to last.
    at: Option<usize>,
    /// What `results` are for.
    searched: Option<(Query, Scope, u64)>,
    typed: Option<f64>,
    opened: bool,
    query_field: Option<Id>,
    with_field: Option<Id>,
    /// The match to select again if the view moved the cursor when it changed scenes.
    going: Option<(TextRef, Range<Pos>)>,
    /// A field that keeps the keyboard for some frames although the editor asks for it.
    hold: Option<(Id, u8)>,
    /// Bring the current match into view in the list.
    reveal: bool,
    /// Asking before replacing everywhere.
    ask: bool,
}

const LAST: &str = "last search";

impl Find {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) -> bool {
        let first = !std::mem::replace(&mut self.opened, true);
        if first && let Some((query, more, one)) = ui.data(|d| d.get_temp(Id::unique(LAST))) {
            (self.query, self.more, self.one) = (query, more, one);
        }
        if let Some((at, range)) = self.going.take()
            && editor.selection() != Some((at, range.clone()))
        {
            editor.select(at, range);
        }
        if let Some((id, _)) = self.hold {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let t = cx.theme;
        let open = widgets::side(&t, Panel::right("find"), 340.0)
            .show(ui, |ui| self.panel(ui, cx, editor, first))
            .inner;
        if let Some((id, frames)) = self.hold.take() {
            // The field has read the keys; the editor must not type them over the match.
            ui.input_mut(|i| i.events.retain(|e| !is_typing(e)));
            self.hold = (frames > 0).then(|| (id, frames - 1));
            ui.ctx().request_repaint();
        }
        if self.ask {
            self.confirm(ui.ctx(), cx);
            return true;
        }
        let busy = Popup::is_any_open(ui.ctx()) || ui.memory(|m| m.top_modal_layer().is_some());
        if open && (busy || !ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))) {
            return true;
        }
        if cx.nav.view == View::Write
            && let Some((at, range)) = editor.selection()
        {
            editor.select(at, range); // go on writing there
        }
        false
    }

    fn panel(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor, first: bool) -> bool {
        let t = cx.theme;
        let (mut open, mut turned) = (true, false);
        ui.horizontal(|ui| {
            let kinds = [(false, tr("Find##verb")), (true, tr("Replace##verb"))];
            let width = ui.available_width() - 38.0;
            ui.allocate_ui(vec2(width, 34.0), |ui| {
                turned = widgets::tabs(ui, &t, &mut self.replacing, &kinds);
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                open = !widgets::icon_button(ui, &t, icons::X, tr("Close"), false).clicked();
            });
        });
        ui.add_space(4.0);

        let (back, on) = enter(ui, self.query_field);
        let hint = match (cx.book.is_series(), self.one) {
            (false, _) => tr("Find in the book"),
            (true, true) => tr("Find in this book"),
            (true, false) => tr("Find in all books"),
        };
        let field = widgets::search(ui, &t, hint, hint, &mut self.query.text);
        self.query_field = Some(field.id);
        if first {
            field.request_focus();
            select_all(ui, field.id, &self.query.text);
        }
        if field.changed() {
            self.typed = Some(ui.input(|i| i.time));
        }
        if cx.book.is_series() {
            ui.horizontal(|ui| {
                let scopes = [(true, "", tr("This book")), (false, "", tr("All books"))];
                if widgets::choice(ui, &t, tr("Where to search"), &mut self.one, &scopes) {
                    field.request_focus();
                }
                if self.one {
                    let now = cx.volume();
                    if let Some(book) = shelf(cx.book).into_iter().find(|b| b.id == now) {
                        let (rect, r) = ui.allocate_exact_size(vec2(17.0, 26.0), Sense::hover());
                        spine(ui, ui.painter(), &t, rect.left(), rect.center().y, &book);
                        r.on_hover_text(&book.name);
                        ui.add(Label::new(text(book.name, 12.5, 600.0, t.muted)).truncate());
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let q = &mut self.query;
            for (on, icon, name) in [
                (&mut q.match_case, icons::CASE_SENSITIVE, tr("Match capital letters")),
                (&mut q.whole_word, icons::WHOLE_WORD, tr("Whole words only")),
                (&mut self.more, icons::NOTEBOOK_PEN, tr("Search notes and sheets, too")),
            ] {
                let r = widgets::icon_button(ui, &t, icon, name, *on);
                if r.clicked() {
                    *on = !*on;
                    field.request_focus();
                }
            }
            self.search(ui, cx, editor, back || on);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| self.stepper(ui, cx, editor));
        });
        let [f3, g] = [Key::F3, Key::G].map(|key| {
            let m = if key == Key::G { Modifiers::COMMAND } else { Modifiers::NONE };
            ui.input_mut(|i| (i.consume_key(m | Modifiers::SHIFT, key), i.consume_key(m, key)))
        });
        let in_field = field.has_focus().then_some(field.id);
        if back || f3.0 || g.0 {
            self.step(ui, cx, editor, false, in_field);
        } else if on || f3.1 || g.1 {
            self.step(ui, cx, editor, true, in_field);
        }
        if self.replacing {
            self.replace_ui(ui, cx, editor);
        }
        if turned {
            // To what is still to be typed.
            let next = self.with_field.filter(|_| self.replacing && !self.query.text.is_empty());
            ui.memory_mut(|m| m.request_focus(next.unwrap_or(field.id)));
        }
        ui.add_space(2.0);
        self.list(ui, cx, editor);
        open
    }

    /// Brings the results up to date: at once after a change of the book, after a short pause
    /// while the author types what to look for.
    fn search(&mut self, ui: &Ui, cx: &mut Cx, editor: &mut Editor, now: bool) {
        if let Some(typed) = self.typed.filter(|_| !now) {
            let wait = PAUSE - (ui.input(|i| i.time) - typed);
            if wait > 0.0 {
                return ui.ctx().request_repaint_after_secs(wait as f32);
            }
        }
        self.typed = None;
        self.refresh(cx, editor);
        ui.data_mut(|d| d.insert_temp(Id::unique(LAST), (self.query.clone(), self.more, self.one)));
    }
    fn refresh(&mut self, cx: &mut Cx, editor: &mut Editor) {
        let only = (self.one && cx.book.is_series()).then(|| cx.volume());
        let scope = Scope { only, more: self.more };
        let wanted = (self.query.clone(), scope, *cx.revision);
        if self.searched.as_ref() == Some(&wanted) {
            return;
        }
        let current = self.at.and_then(|i| self.results.get(i));
        if self.searched.as_ref().is_none_or(|s| s.0 != self.query) {
            self.results = Results::default();
        }
        self.results.update(cx.book, &self.query, scope);
        self.at = current.and_then(|(at, range)| self.results.index_of(at, &range));
        self.searched = Some(wanted);
        editor.found.clear();
        for s in &self.results.texts {
            if let Source::Scene(id, _) = s.source {
                editor.found.extend(s.hits.iter().map(|h| (TextRef::Scene(id), h.clone())));
            }
        }
    }

    /// The match that is selected in the editor or was opened last, if it still is.
    fn current(&self, editor: &Editor) -> Option<usize> {
        let i = self.at?;
        let hit = self.results.get(i)?;
        (!matches!(hit.0, TextRef::Scene(_)) || editor.selection() == Some(hit)).then_some(i)
    }

    fn stepper(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) {
        let t = cx.theme;
        let key = |m| Some(KeyboardShortcut::new(m, Key::G));
        ui.add_enabled_ui(self.results.count > 0, |ui| {
            let next = key(Modifiers::COMMAND);
            if widgets::tool(ui, &t, icons::CHEVRON_DOWN, tr("Next match"), next, false).clicked() {
                self.step(ui, cx, editor, true, None);
            }
            let previous = key(Modifiers::COMMAND | Modifiers::SHIFT);
            if widgets::tool(ui, &t, icons::CHEVRON_UP, tr("Previous match"), previous, false).clicked() {
                self.step(ui, cx, editor, false, None);
            }
        });
        if self.query.text.is_empty() || self.typed.is_some() {
            return;
        }
        let count = self.results.count;
        let label = match self.current(editor) {
            Some(i) => tr!("{at} of {all}##matches", at = number(i + 1), all = number(count)),
            None => count!(count, "{n} match##found", "{n} matches##found"),
        };
        ui.label(text(label, 12.0, 500.0, t.muted));
    }

    fn step(&mut self, ui: &Ui, cx: &mut Cx, editor: &mut Editor, forward: bool, field: Option<Id>) {
        self.refresh(cx, editor);
        let next = match (self.current(editor), editor.selection()) {
            (Some(i), _) => self.results.around(if forward { i + 1 } else { i + self.results.count - 1 }),
            (None, Some((at, range))) if cx.nav.view == View::Write => {
                self.results.from(at, &range, forward).or(self.results.around(0))
            }
            _ => self.results.around(0),
        };
        if let Some(i) = next {
            self.go(cx, editor, i);
            self.keep_keyboard(ui, field);
        }
    }
    fn keep_keyboard(&mut self, ui: &Ui, field: Option<Id>) {
        self.hold = field.map(|id| (id, 2));
        ui.ctx().request_repaint();
    }

    fn go(&mut self, cx: &mut Cx, editor: &mut Editor, i: usize) {
        let Some((at, range)) = self.results.get(i) else { return };
        (self.at, self.reveal) = (Some(i), true);
        match at {
            TextRef::Sheet(id) => (cx.nav.sheet, cx.nav.view) = (Some(id), View::World),
            TextRef::Notes(id) => (cx.nav.node, cx.nav.view) = (Some(id), View::Write),
            TextRef::Scene(id) => {
                (cx.nav.node, cx.nav.view) = (Some(id), View::Write);
                editor.select(at, range.clone());
                self.going = Some((at, range));
            }
            _ => {}
        }
    }
}

/// Takes Shift+Enter and Enter from a field that has the keyboard, so that it keeps it.
fn enter(ui: &Ui, field: Option<Id>) -> (bool, bool) {
    if !field.is_some_and(|id| ui.memory(|m| m.has_focus(id))) {
        return (false, false);
    }
    ui.input_mut(|i| {
        (i.consume_key(Modifiers::SHIFT, Key::Enter), i.consume_key(Modifiers::NONE, Key::Enter))
    })
}

fn select_all(ui: &Ui, field: Id, value: &str) {
    let mut state = text_edit::TextEditState::load(ui.ctx(), field).unwrap_or_default();
    state.cursor.set_char_range(Some(text_selection::CCursorRange::select_all_str(value)));
    state.store(ui.ctx(), field);
}

fn is_typing(e: &Event) -> bool {
    matches!(
        e,
        Event::Text(_) | Event::Key { .. } | Event::Paste(_) | Event::Cut | Event::Copy | Event::Ime(_)
    )
}
