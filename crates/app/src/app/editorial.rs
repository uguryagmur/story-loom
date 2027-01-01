//! What is different while the copy of a book for an editor is open: what she may do, and that the
//! words do not leave the window.
//!
//! This keeps honest people honest, and it makes taking the text hard for others. It cannot make
//! it impossible: a camera in front of the screen sees what she sees, a changed StoryLoom or another
//! program with the password does what its maker wants, and programs with special rights can read
//! the memory. Newer ways of macOS to take pictures of the screen may not respect the wish of a
//! window to be left out.

use super::{App, Prompt, bars::SaveState, look_at};
use crate::{
    cx::{Command, View},
    i18n::tr,
    theme::Theme,
    views::editorial::{File, Wish},
};
use eframe::egui::{CentralPanel, Context, Event, Frame, Key, Modifiers, Ui, ViewportCommand};
use loom_core::{Book, Editorial};
use std::{
    panic,
    sync::atomic::{AtomicBool, Ordering},
};

/// The ending of these files.
pub const ENDING: &str = "loomedit";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    Mac,
    Windows,
    /// Linux and others, where no window can ask to be left out of pictures of the screen.
    Other,
}
impl System {
    pub fn here() -> Self {
        match std::env::consts::OS {
            "macos" => Self::Mac,
            "windows" => Self::Windows,
            _ => Self::Other,
        }
    }
    /// Whether the copy opens here. Where pictures of the screen cannot be prevented, the author
    /// must have allowed it.
    pub fn opens(self, copy: &Editorial) -> bool {
        self != Self::Other || copy.any_system
    }
}

/// Everything a command can do in a copy for an editor. What is not named here does nothing.
pub fn may_run(command: &Command) -> bool {
    matches!(command, Command::Undo | Command::Redo | Command::SaveNow | Command::CloseBook | Command::Say(_))
}

/// The keys of a copy for an editor. Letters come as text besides; what is not named here does
/// nothing.
fn may_press(key: Key, m: Modifiers) -> bool {
    use Key::*;
    match key {
        ArrowLeft | ArrowRight | ArrowUp | ArrowDown | Home | End | PageUp | PageDown => true,
        Enter | Tab | Backspace | Delete | Escape | Space => true,
        // The size of the page.
        Plus | Minus | Equals if m.command && m.alt => true,
        // All, undo, redo, save, and the size of everything.
        A | Z | Y | S | Plus | Minus | Equals | Num0 if m.command => !m.alt,
        // Every text field of a Mac has these for moving and deleting.
        A | B | D | E | F | H | N | P => m.ctrl && !m.command && !m.alt,
        _ => false,
    }
}
fn may_happen(event: &Event) -> bool {
    match event {
        Event::Copy | Event::Cut => false,
        Event::Key { key, modifiers, pressed: true, .. } => may_press(*key, *modifiers),
        _ => true,
    }
}

static COPY_IS_OPEN: AtomicBool = AtomicBool::new(false);

/// What a program says when it breaks can have words of the text in it, and systems keep that in
/// their logs. While a copy for an editor is open, only the place in the program is told.
pub fn keep_crashes_quiet() {
    let usual = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if COPY_IS_OPEN.load(Ordering::Relaxed) {
            eprintln!("StoryLoom broke at {}", info.location().map(ToString::to_string).unwrap_or_default());
        } else {
            usual(info);
        }
    }));
}

impl App {
    pub(super) fn is_copy(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.book.editorial.is_some())
    }

    /// Before anything reads the keyboard.
    pub(super) fn close_keys(&self, ctx: &Context) {
        if self.is_copy() {
            ctx.input_mut(|i| i.events.retain(may_happen));
        }
    }
    /// After everything is drawn: nothing goes to the clipboard or to another program, and the
    /// system leaves the window out of pictures of the screen. `was` tells whether a copy was open
    /// when this frame began; its last picture is still on the screen then.
    pub(super) fn close_ways_out(&mut self, ctx: &Context, was: bool) {
        let is = self.is_copy();
        if was || is {
            ctx.output_mut(|o| o.commands.clear());
        }
        if (was || is) != self.hidden {
            self.hidden = was || is;
            ctx.send_viewport_cmd(ViewportCommand::ContentProtected(self.hidden));
            COPY_IS_OPEN.store(self.hidden, Ordering::Relaxed);
            ctx.request_repaint();
        } else if was != is {
            ctx.request_repaint();
        }
    }

    /// Why this copy does not open here.
    pub(super) fn refusal(book: &Book) -> Option<Prompt> {
        book.editorial.as_ref().filter(|copy| !System::here().opens(copy)).map(|_| Prompt::Message {
            head: tr("This copy does not open on this system").into(),
            body: tr(
                "The author has protected it against pictures of the screen. Only macOS and Windows can do that. Open it there, or ask the author for a copy that is allowed on every system; she can choose that when she makes it.",
            )
            .into(),
        })
    }

    /// The only screen of such a book.
    pub(super) fn editorial(&mut self, ui: &mut Ui, t: &Theme) {
        let Some(session) = &mut self.session else { return };
        let ctx = ui.ctx().clone();
        let state = SaveState::of(session);
        let path = session.path.clone();
        let file = File { path: path.as_deref(), state: &state, safe: !session.unsaved() };
        session.nav.view = View::Write;
        let mut cx = look_at(session, &mut self.prefs, &mut self.commands);
        let editor = &mut self.views.write.editor;
        let screen = &mut self.views.editorial;
        let wish = CentralPanel::no_frame()
            .frame(Frame::new().fill(t.bg))
            .show(ui, |ui| screen.ui(ui, &mut cx, editor, &file))
            .inner;
        let window = ctx.clone();
        if session.spell(move || window.request_repaint()) {
            ctx.request_repaint();
        }
        match wish {
            None => {}
            Some(Wish::Finish) => {
                self.settle();
                if let Some(s) = &mut self.session {
                    s.save_now();
                }
            }
            Some(Wish::WhyNotSaved) => {
                let problem = self.session.as_ref().and_then(|s| s.problem.as_ref());
                self.prompt = Some(Prompt::for_problem(problem));
            }
            Some(Wish::ShowFile(path)) => self.act(&ctx, super::Action::Show(path)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{prefs::Prefs, session::Session};
    use loom_core::{Language, SheetKind};

    #[test]
    fn only_where_pictures_can_be_prevented_or_with_leave_of_the_author() {
        let strict = Editorial::default();
        let open = Editorial { any_system: true, ..Editorial::default() };
        assert!(System::Mac.opens(&strict) && System::Windows.opens(&strict));
        assert!(!System::Other.opens(&strict));
        assert!([System::Mac, System::Windows, System::Other].iter().all(|s| s.opens(&open)));
    }

    #[test]
    fn keys_that_nobody_allowed_do_nothing() {
        let (none, cmd) = (Modifiers::NONE, Modifiers::COMMAND);
        let allowed = |m: Modifiers| Key::ALL.iter().copied().filter(|k| may_press(*k, m)).count();
        assert_eq!(allowed(none), 14);
        assert_eq!(allowed(cmd), 14 + 8);
        for key in [Key::C, Key::X, Key::P, Key::F, Key::K, Key::O, Key::N, Key::Comma, Key::Num1] {
            assert!(!may_press(key, cmd), "{key:?}");
        }
    }

    #[test]
    fn commands_that_nobody_allowed_change_and_open_nothing() {
        let mut book = Book::new("Fener", "", Language::Turkish);
        let sheet = book.add_sheet(SheetKind::Character, "Ela");
        let scene = book.scenes()[0];
        let commands = || {
            vec![
                Command::Write(scene),
                Command::OpenSheet(sheet),
                Command::Import,
                Command::Names,
                Command::Find,
                Command::Palette,
                Command::Settings,
                Command::Password,
                Command::Snapshots(None),
                Command::Versions,
                Command::Shortcuts,
                Command::NewBook,
                Command::OpenBook,
            ]
        };
        let ctx = Context::default();
        let run = |book: &Book, command: Command| {
            let session = Session::new(book.clone(), None, None);
            let mut app = App::new(&ctx, Prefs::default(), Some(session));
            app.pick = Box::new(|_| None);
            app.commands.push(command);
            app.run_commands(&ctx);
            app
        };
        let copy = book.for_editor(book.first(), "Deniz", true);
        for command in commands() {
            let app = run(&copy, command.clone());
            let s = app.session.as_ref().expect("the copy stays open");
            assert!(s.book == copy && s.nav.node == Session::new(copy.clone(), None, None).nav.node);
            assert!(app.dialogs.open.is_none() && app.prompt.is_none() && app.next.is_none());
        }
        // The same command does something in a book of one's own.
        assert!(run(&book, Command::Palette).dialogs.open.is_some());
        assert!(run(&book, Command::Shortcuts).prompt.is_some());
    }
}
