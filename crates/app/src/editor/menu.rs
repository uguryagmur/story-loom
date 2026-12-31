//! The menu of the right mouse button, and spelling.

use super::{
    Action, Cursor, Editor, NOTE_KEY, SIGN, edit,
    flow::At,
    inner::{Leave, around},
    table,
};
use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::{Button, Key, KeyboardShortcut, Modifiers, Response, RichText, Ui, ViewportCommand};
use loom_core::{Highlight, Inner, ParaKind, Part, Pos, Style, TextRef, lang};
use std::{collections::HashSet, ops::Range, sync::Arc};

/// The misspelled word the menu was opened on.
pub struct Word {
    text: TextRef,
    range: Range<Pos>,
    word: String,
    suggestions: Vec<String>,
}

fn item(ui: &mut Ui, cx: &Cx, icon: &str, label: &str, key: Option<KeyboardShortcut>) -> bool {
    let t = &cx.theme;
    let color = if ui.is_enabled() { t.text } else { t.faint };
    let mut b =
        Button::new((widgets::text(icon, 14.0, 400.0, t.muted), widgets::text(label, 13.5, 400.0, color)))
            .min_size(eframe::egui::vec2(210.0, 28.0));
    if let Some(key) = key {
        b = b.shortcut_text(widgets::text(ui.ctx().format_shortcut(&key), 12.0, 400.0, t.faint));
    }
    let r = ui.add(b);
    let enabled = ui.is_enabled();
    r.widget_info(|| eframe::egui::WidgetInfo::labeled(eframe::egui::Role::Button, enabled, label));
    if r.clicked() {
        ui.close();
    }
    r.clicked()
}

fn submenu(cx: &Cx, icon: &str, label: &str) -> (RichText, RichText) {
    let t = &cx.theme;
    (widgets::text(icon, 14.0, 400.0, t.muted), widgets::text(label, 13.5, 400.0, t.text))
}

fn spell(cx: &Cx, known: &HashSet<String>, text: &str) -> Arc<[Range<usize>]> {
    let accept = |w: &str| {
        let w = lang::lower(cx.book.language, w);
        // Endings of names follow an apostrophe: “Ela’nın”, “Ela’s”.
        known.contains(&w) || w.split(['\'', '’']).next().is_some_and(|stem| known.contains(stem))
    };
    cx.speller.misspelled(text, &accept).into()
}

impl Editor {
    /// Remembers the misspelled word at a position for the menu.
    pub(super) fn open_menu(&mut self, cx: &mut Cx, text: TextRef, pos: Pos) {
        self.menu = self.flow.find(text).filter(|_| cx.prefs.editor.spelling).and_then(|i| {
            let words = self.misspelled(cx, At { text: i, para: pos.para });
            let r = words.iter().find(|r| r.start <= pos.byte && pos.byte <= r.end)?.clone();
            let word = cx.book.text(text)?.paras().get(pos.para)?.text.get(r.clone())?.to_owned();
            let suggestions = cx.speller.suggest(&word, 5);
            let range = Pos::new(pos.para, r.start)..Pos::new(pos.para, r.end);
            Some(Word { text, range, word, suggestions })
        });
    }

    pub(super) fn misspelled(&mut self, cx: &Cx, at: At) -> Arc<[Range<usize>]> {
        let known = &self.known;
        let Some(slot) = self.flow.slot(at) else { return Arc::default() };
        slot.misspelled.get_or_insert_with(|| spell(cx, known, &slot.para.text)).clone()
    }

    /// The misspelled words of a paragraph in a cell that is not being written.
    pub(super) fn misspelled_in_cell(
        &mut self,
        cx: &Cx,
        at: At,
        cell: (usize, usize, usize),
        text: &str,
    ) -> Arc<[Range<usize>]> {
        if text.is_empty() || !cx.prefs.editor.spelling {
            return Arc::default();
        }
        let known = &self.known;
        let Some(slot) = self.flow.slot(at) else { return Arc::default() };
        slot.in_cells.entry(cell).or_insert_with(|| spell(cx, known, text)).clone()
    }

    pub(super) fn context_menu(&mut self, cx: &mut Cx, r: &Response) {
        // The press that opened a cell was still on the page.
        if let Some(child) = &mut self.inner {
            return child.editor.context_menu(cx, r);
        }
        r.context_menu(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            let menu = self.menu.take();
            if let Some(m) = &menu {
                for s in &m.suggestions {
                    if item(ui, cx, icons::SPELL_CHECK, s, None) {
                        self.correct_word(cx, m, s);
                    }
                }
                if m.suggestions.is_empty() {
                    ui.add_enabled_ui(false, |ui| {
                        item(ui, cx, icons::SPELL_CHECK, tr("No suggestions"), None)
                    });
                }
                if item(ui, cx, icons::BOOK_OPEN, tr("Add to dictionary"), None) {
                    let word = m.word.clone();
                    cx.edit("add to dictionary", |b| b.dictionary.insert(word));
                    self.wants_focus = true;
                }
                ui.separator();
            }
            self.menu = menu;

            if let Some(change) = self.change_at(cx) {
                let keep = tr("Keep this change##of an editor");
                if item(ui, cx, icons::CHECK, keep, None) {
                    self.settle_change(cx, &change, true);
                }
                let back = tr("Take this change back##of an editor");
                if item(ui, cx, icons::UNDO_2, back, None) {
                    self.settle_change(cx, &change, false);
                }
                ui.separator();
            }

            let key = |key| Some(KeyboardShortcut::new(Modifiers::COMMAND, key));
            let selected = self.cursor.is_some_and(|c| !c.is_empty());
            ui.add_enabled_ui(selected, |ui| {
                if item(ui, cx, icons::SCISSORS, tr("Cut"), key(Key::X)) {
                    self.copy(ui, cx, true);
                    self.wants_focus = true;
                }
                if item(ui, cx, icons::COPY, tr("Copy"), key(Key::C)) {
                    self.copy(ui, cx, false);
                    self.wants_focus = true;
                }
            });
            if item(ui, cx, icons::CLIPBOARD, tr("Paste"), key(Key::V)) {
                self.wants_focus = true;
                r.request_focus();
                ui.ctx().send_viewport_cmd(ViewportCommand::RequestPaste);
            }
            ui.separator();

            if let Some((text, Inner { para, part: Part::Cell(row, column) })) =
                self.cursor.and_then(|c| around(c.text))
                && let Some(table) = cx.book.text(text).and_then(|t| t.paras().get(para)?.table.clone())
            {
                ui.menu_button(submenu(cx, icons::TABLE_2, tr("Table")), |ui| {
                    let rtl = cx.book.language.rtl();
                    if let Some(change) = table::menu(ui, cx, &table, (row, column), rtl) {
                        self.leave = Some(Leave::Table(change));
                        ui.close();
                    }
                });
            }

            let mut action = None;
            let can_note = self.can(Action::Footnote) && self.owner.is_none();
            let mut choose = |ui: &mut Ui, icon, label, key, a| {
                if item(ui, cx, icon, label, key) {
                    action = Some(a);
                }
            };
            choose(ui, icons::BOLD, tr("Bold"), key(Key::B), Action::Toggle(Style::BOLD));
            choose(ui, icons::ITALIC, tr("Italic"), key(Key::I), Action::Toggle(Style::ITALIC));
            choose(ui, icons::UNDERLINE, tr("Underline"), key(Key::U), Action::Toggle(Style::UNDERLINE));
            ui.menu_button(submenu(cx, icons::PILCROW, tr("Paragraph")), |ui| {
                let key = |key| Some(KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::ALT, key));
                let kind = Action::Kind;
                choose(ui, icons::PILCROW, tr("Body text"), key(Key::Num0), kind(ParaKind::Body));
                choose(ui, icons::HEADING_1, tr("Heading 1"), key(Key::Num1), kind(ParaKind::Heading(1)));
                choose(ui, icons::HEADING_2, tr("Heading 2"), key(Key::Num2), kind(ParaKind::Heading(2)));
                choose(ui, icons::HEADING_3, tr("Heading 3"), key(Key::Num3), kind(ParaKind::Heading(3)));
                choose(ui, icons::QUOTE, tr("Quote"), None, kind(ParaKind::Quote));
                choose(ui, icons::LIST, tr("Bulleted list"), None, kind(ParaKind::Bullet));
                choose(ui, icons::LIST_ORDERED, tr("Numbered list"), None, kind(ParaKind::Numbered));
                if can_note {
                    choose(ui, icons::SEPARATOR_HORIZONTAL, tr("Scene break"), None, Action::SceneBreak);
                }
            });
            ui.menu_button(submenu(cx, icons::HIGHLIGHTER, tr("Highlight")), |ui| {
                for (label, color) in [
                    (tr("Yellow"), Highlight::Yellow),
                    (tr("Green"), Highlight::Green),
                    (tr("Blue"), Highlight::Blue),
                    (tr("Pink"), Highlight::Pink),
                ] {
                    choose(ui, icons::HIGHLIGHTER, label, None, Action::Highlight(Some(color)));
                }
                choose(ui, icons::X, tr("No highlight"), None, Action::Highlight(None));
            });
            choose(ui, icons::TYPE, tr("Clear formatting"), None, Action::ClearFormat);
            ui.separator();
            choose(ui, icons::MESSAGE_SQUARE_PLUS, tr("Comment"), None, Action::Comment);
            if can_note {
                choose(ui, SIGN, tr("Footnote##button that adds one"), Some(NOTE_KEY), Action::Footnote);
            }
            if let Some(action) = action {
                self.apply(cx, action);
            }
        });
    }

    fn correct_word(&mut self, cx: &mut Cx, m: &Word, new: &str) {
        self.put(Cursor::at(m.text, m.range.start), super::Reveal::Near);
        self.edit(cx, "spelling", false, |t, _| {
            let format = t.para(m.range.start.para).typing_format(m.range.end.byte);
            edit::insert(t, m.range.clone(), new, format)
        });
        self.wants_focus = true;
    }
}
