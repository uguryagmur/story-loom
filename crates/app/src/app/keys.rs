//! Shortcuts that work everywhere, and the sheet that lists all of them.

use super::{App, bars::VIEWS};
use crate::{
    cx::{Command, View},
    dialogs::question,
    i18n::tr,
    icons,
    theme::Theme,
    widgets,
};
use eframe::egui::*;

const CMD: Modifiers = Modifiers::COMMAND;
const CMD_SHIFT: Modifiers = Modifiers::COMMAND.plus(Modifiers::SHIFT);
const CMD_ALT: Modifiers = Modifiers::COMMAND.plus(Modifiers::ALT);
const fn key(modifiers: Modifiers, key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(modifiers, key)
}

pub const VIEW_KEYS: [KeyboardShortcut; 9] = [
    key(CMD, Key::Num1),
    key(CMD, Key::Num2),
    key(CMD, Key::Num3),
    key(CMD, Key::Num4),
    key(CMD, Key::Num5),
    key(CMD, Key::Num6),
    key(CMD, Key::Num7),
    key(CMD, Key::Num8),
    key(CMD, Key::Num9),
];
pub const FIND: KeyboardShortcut = key(CMD, Key::F);
pub const FOCUS: KeyboardShortcut = key(CMD_SHIFT, Key::F);
pub const SETTINGS: KeyboardShortcut = key(CMD, Key::Comma);
pub const UNDO: KeyboardShortcut = key(CMD, Key::Z);
pub const REDO: KeyboardShortcut = key(CMD_SHIFT, Key::Z);
/// The size of the page. Cmd + and Cmd - are for everything in the window.
pub const ZOOM_IN: KeyboardShortcut = key(CMD_ALT, Key::Plus);
pub const ZOOM_OUT: KeyboardShortcut = key(CMD_ALT, Key::Minus);
const PALETTE: KeyboardShortcut = key(CMD, Key::K);
const SAVE: KeyboardShortcut = key(CMD, Key::S);
const OPEN: KeyboardShortcut = key(CMD, Key::O);
const NEW: KeyboardShortcut = key(CMD, Key::N);
const HELP: KeyboardShortcut = key(CMD, Key::Slash);

/// Takes the key press if exactly these keys are down: Cmd+Alt+1 is not Cmd+1.
fn pressed(ctx: &Context, shortcut: KeyboardShortcut) -> bool {
    ctx.input_mut(|i| {
        let at = i.events.iter().position(|e| {
            matches!(e, Event::Key { key, pressed: true, modifiers, .. }
                if *key == shortcut.logical_key && modifiers.matches_exact(shortcut.modifiers))
        });
        at.map(|at| i.events.remove(at)).is_some()
    })
}

/// The steps by which the page is to become larger or smaller. On many keyboards the plus needs
/// Shift, and without it the key is an equals sign. Takes every press, also when a held key gives
/// several at once: egui would size the whole window with the others.
fn zooms(ctx: &Context) -> Vec<bool> {
    let shift = CMD_ALT.plus(Modifiers::SHIFT);
    let larger = [ZOOM_IN, key(shift, Key::Plus), key(CMD_ALT, Key::Equals), key(shift, Key::Equals)];
    let mut steps = vec![];
    while larger.into_iter().any(|k| pressed(ctx, k)) {
        steps.push(true);
    }
    while pressed(ctx, ZOOM_OUT) {
        steps.push(false);
    }
    steps
}

impl App {
    fn dialog_open(&self, ctx: &Context) -> bool {
        self.prompt.is_some() || ctx.memory(|m| m.top_modal_layer().is_some())
    }

    /// Shortcuts that no view or field may have.
    pub(super) fn keys_before(&mut self, ctx: &Context) {
        if pressed(ctx, SAVE) {
            self.commands.push(Command::SaveNow);
        }
        if self.dialog_open(ctx) {
            return;
        }
        for (shortcut, command) in
            [(SETTINGS, Command::Settings), (OPEN, Command::OpenBook), (HELP, Command::Shortcuts)]
        {
            if pressed(ctx, shortcut) {
                self.commands.push(command);
            }
        }
        // On many keyboards the slash needs Shift.
        if pressed(ctx, key(CMD_SHIFT, Key::Slash)) || pressed(ctx, key(CMD_SHIFT, Key::Questionmark)) {
            self.commands.push(Command::Shortcuts);
        }
        let Some(session) = &mut self.session else { return };
        if pressed(ctx, FIND) {
            self.commands.push(Command::Find);
        }
        if pressed(ctx, PALETTE) {
            self.commands.push(Command::Palette);
        }
        let nav = &mut session.nav;
        if nav.view == View::Write {
            zooms(ctx).into_iter().for_each(|larger| self.prefs.editor.step_zoom(larger));
        }
        if pressed(ctx, FOCUS) {
            nav.focus = !(nav.focus && nav.view == View::Write);
            nav.view = View::Write;
        }
        for (shortcut, (view, ..)) in VIEW_KEYS.into_iter().zip(VIEWS) {
            if pressed(ctx, shortcut) {
                nav.focus &= view == View::Write;
                nav.view = view;
            }
        }
    }

    /// Shortcuts that a view or field may have used already.
    pub(super) fn keys_after(&mut self, ctx: &Context) {
        if self.dialog_open(ctx) {
            return;
        }
        if pressed(ctx, NEW) {
            self.commands.push(Command::NewBook);
        }
        // Text fields undo by themselves, and the editors ask for it with a command.
        let typing = ctx.text_edit_focused();
        let asked = self.commands.iter().any(|c| matches!(c, Command::Undo | Command::Redo));
        if !typing && !asked && self.session.is_some() {
            if pressed(ctx, REDO) || (!cfg!(target_os = "macos") && pressed(ctx, key(CMD, Key::Y))) {
                self.commands.push(Command::Redo);
            } else if pressed(ctx, UNDO) {
                self.commands.push(Command::Undo);
            }
        }
        let question = |e: &Event| matches!(e, Event::Text(s) if s == "?");
        // Whatever takes text asks the system for its input method; a focused list does not.
        let writing = ctx.output(|o| o.ime.is_some());
        if !writing && ctx.input(|i| i.events.iter().any(question)) {
            self.commands.push(Command::Shortcuts);
        }
    }
}

/// All shortcuts, in groups. Returns whether the sheet stays open.
pub fn sheet(ctx: &Context, t: &Theme) -> bool {
    let mut stays = true;
    let groups: [(&str, &[(&str, KeyboardShortcut)]); 5] = [
        (
            tr("Everywhere##heading above shortcuts that work on every screen"),
            &[
                (tr("Find and replace"), FIND),
                (tr("Go anywhere, do anything"), PALETTE),
                (tr("Save now"), SAVE),
                (tr("Undo"), UNDO),
                (tr("Redo"), REDO),
                (tr("Open a book"), OPEN),
                (tr("New book, on the first screen"), NEW),
                (tr("Settings"), SETTINGS),
                (tr("This sheet"), HELP),
            ],
        ),
        (
            tr("Screens##heading above the shortcuts of the screens"),
            &[
                (tr(VIEWS[0].2), VIEW_KEYS[0]),
                (tr(VIEWS[1].2), VIEW_KEYS[1]),
                (tr(VIEWS[2].2), VIEW_KEYS[2]),
                (tr(VIEWS[3].2), VIEW_KEYS[3]),
                (tr(VIEWS[4].2), VIEW_KEYS[4]),
                (tr(VIEWS[5].2), VIEW_KEYS[5]),
                (tr(VIEWS[6].2), VIEW_KEYS[6]),
                (tr(VIEWS[7].2), VIEW_KEYS[7]),
                (tr(VIEWS[8].2), VIEW_KEYS[8]),
            ],
        ),
        (
            tr("Writing##heading above shortcuts"),
            &[
                (tr("New scene"), NEW),
                (tr("New chapter"), key(CMD_SHIFT, Key::N)),
                (tr("Next scene"), key(CMD_ALT, Key::ArrowDown)),
                (tr("Previous scene"), key(CMD_ALT, Key::ArrowUp)),
                (tr("Focus mode"), FOCUS),
                (tr("Larger text"), ZOOM_IN),
                (tr("Smaller text"), ZOOM_OUT),
                (tr("Chapters and scenes"), key(CMD, Key::Backslash)),
                (tr("Details of the scene"), key(CMD_SHIFT, Key::I)),
            ],
        ),
        (
            tr("Playing the story"),
            &[
                (tr("Play and pause"), key(Modifiers::NONE, Key::Space)),
                (tr("Next scene"), key(Modifiers::NONE, Key::ArrowRight)),
                (tr("Previous scene"), key(Modifiers::NONE, Key::ArrowLeft)),
            ],
        ),
        (
            tr("Text##heading above shortcuts for bold, italic …"),
            &[
                (tr("Bold"), key(CMD, Key::B)),
                (tr("Italic"), key(CMD, Key::I)),
                (tr("Underline"), key(CMD, Key::U)),
                (tr("Heading##paragraph style"), key(CMD_ALT, Key::Num1)),
                (tr("Body text"), key(CMD_ALT, Key::Num0)),
                (tr("Footnote"), crate::editor::NOTE_KEY),
            ],
        ),
    ];
    let shown = question(ctx, "shortcuts", 680.0, |ui| {
        ui.horizontal(|ui| {
            ui.label(widgets::title(tr("Shortcuts##keys"), 22.0, t.text));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                stays = !widgets::icon_button(ui, t, icons::X, tr("Close"), false).clicked();
            });
        });
        ui.columns(2, |columns| {
            columns.iter_mut().for_each(|c| c.spacing_mut().item_spacing.y = 3.0);
            for (name, lines) in &groups {
                // Below the shorter column, so that all fit into the window without scrolling.
                let shorter = usize::from(columns[1].min_rect().height() < columns[0].min_rect().height());
                let ui = &mut columns[shorter];
                ui.add_space(8.0);
                widgets::section(ui, t, name);
                for (label, shortcut) in *lines {
                    line(ui, t, label, *shortcut);
                }
            }
        });
    });
    stays && shown.is_some()
}

fn line(ui: &mut Ui, t: &Theme, label: &str, shortcut: KeyboardShortcut) {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width() - 16.0, 25.0), Sense::hover());
    let space = tr("Space##the key");
    let keys = [("Comma", ","), ("Backslash", "\\"), ("Slash", "/"), ("Space", space)]
        .iter()
        .fold(widgets::keys(ui.ctx(), &shortcut), |s, (name, sign)| s.replace(name, sign));
    let keys = widgets::line(ui, widgets::text(keys, 12.0, 500.0, t.muted), 200.0);
    let cap = Rect::from_center_size(
        pos2(rect.right() - keys.size().x / 2.0 - 8.0, rect.center().y),
        vec2(keys.size().x + 16.0, 21.0),
    );
    ui.painter().rect(cap, 6.0, t.hover, Stroke::new(1.0, t.line), StrokeKind::Inside);
    widgets::paint_line(ui, cap.left() + 8.0, cap.center().y, keys);
    let shown = widgets::line(ui, widgets::text(label, 13.0, 450.0, t.text), cap.left() - rect.left() - 8.0);
    if shown.elided {
        r.on_hover_text(label);
    }
    widgets::paint_line(ui, rect.left(), rect.center().y, shown);
}
