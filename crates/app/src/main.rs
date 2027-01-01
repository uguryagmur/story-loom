#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(target_os = "macos")]
mod mac_open;

// Named in Cargo.toml only to choose its features for this system.
#[cfg(any(target_os = "macos", windows))]
use wgpu as _;

use eframe::egui::{Context, IconData, Ui, ViewportBuilder, ViewportCommand};
use loom_core::Language;
use std::{
    ffi::OsString,
    path::PathBuf,
    sync::{Mutex, PoisonError},
};
use storyloom::{
    app::{App, Places, editorial},
    guard, i18n,
    prefs::{Prefs, data_dir},
};

static INBOX: Inbox = Inbox::new();

fn main() -> eframe::Result {
    // First of all, before any thread starts.
    let guard = guard::block_network();
    editorial::keep_crashes_quiet();
    if let Some(book) = book_named(std::env::args_os()) {
        INBOX.deliver(book);
    }
    #[cfg(target_os = "macos")]
    mac_open::listen();
    let mut prefs = Prefs::load(&data_dir());
    choose_language(&mut prefs, sys_locale::get_locales());
    i18n::set(prefs.interface_language());
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("StoryLoom")
            .with_app_id("storyloom")
            .with_icon(icon())
            .with_inner_size(prefs.window.unwrap_or([1280.0, 820.0]))
            .with_maximized(prefs.maximized)
            .with_min_inner_size([820.0, 560.0]),
        ..Default::default()
    };
    let result = eframe::run_native(
        "StoryLoom",
        options,
        Box::new(|cc| {
            INBOX.attach(&cc.egui_ctx);
            let app = App::start(&cc.egui_ctx, prefs, Places::system(), guard);
            Ok(Box::new(Window { app, inbox: &INBOX }))
        }),
    );
    // What a program prints when it ends is seen by nobody there.
    #[cfg(any(target_os = "macos", windows))]
    if let Err(e) = &result {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("StoryLoom")
            .set_description(no_window(e))
            .show();
    }
    result
}

/// The book on the command line. The Finder can add a number of its own to an app that was
/// downloaded: `-psn_0_12345`.
fn book_named(arguments: impl Iterator<Item = OsString>) -> Option<PathBuf> {
    arguments.skip(1).find(|a| !a.to_string_lossy().starts_with("-psn_")).map(PathBuf::from)
}

/// At the first start the menus speak the first language of the system that they know.
fn choose_language(prefs: &mut Prefs, system: impl Iterator<Item = String>) {
    if prefs.interface.is_none() {
        prefs.interface = system.filter_map(|name| Language::from_locale(&name)).next();
    }
}

#[cfg(any(target_os = "macos", windows, test))]
fn no_window(error: &eframe::Error) -> String {
    let text = i18n::tr(
        "StoryLoom could not open its window. Your books are not affected. Please pass this on to the person who gave you StoryLoom: {error}",
    );
    i18n::fill(text, &[("error", error)])
}

/// For the title bar and the taskbar. On macOS the one of the app bundle stays, which has the
/// shape of the Dock.
fn icon() -> IconData {
    if cfg!(target_os = "macos") {
        return IconData::default();
    }
    eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/brand/icon.png"))
        .expect("the icon is a PNG file")
}

/// Books that the system hands over: on the command line, and on macOS at any time, even
/// before there is a window.
struct Inbox(Mutex<(Vec<PathBuf>, Option<Context>)>);

impl Inbox {
    const fn new() -> Self {
        Self(Mutex::new((vec![], None)))
    }
    fn deliver(&self, book: PathBuf) {
        let window = {
            let mut inbox = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            inbox.0.push(book);
            inbox.1.clone()
        };
        if let Some(window) = window {
            window.send_viewport_cmd(ViewportCommand::Minimized(false));
            window.send_viewport_cmd(ViewportCommand::Focus);
            window.request_repaint();
        }
    }
    /// From now on the window wakes up for a book.
    fn attach(&self, window: &Context) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).1 = Some(window.clone());
    }
    /// The window shows one book, so of several only the last one counts.
    fn take(&self) -> Option<PathBuf> {
        std::mem::take(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner).0).pop()
    }
}

struct Window {
    app: App,
    inbox: &'static Inbox,
}
impl eframe::App for Window {
    /// Also called while the window is minimised.
    fn logic(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        if let Some(book) = self.inbox.take() {
            self.app.or_save(|app| app.open(ctx, book));
        }
    }
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        eframe::App::ui(&mut self.app, ui, frame);
    }
    #[cfg(target_os = "linux")]
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.app.on_exit(gl);
    }
    #[cfg(not(target_os = "linux"))]
    fn on_exit(&mut self) {
        self.app.on_exit();
    }
}

impl Drop for Window {
    /// What breaks outside of the screens, such as the graphics, takes the window down with it.
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.app.save_after_a_crash();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::App as _;
    use egui_kittest::Harness;
    use loom_core::{Book, store::BookFile};
    use std::time::{Duration, Instant};
    use storyloom::session::Session;

    #[test]
    fn books_from_outside_open_before_and_after_the_window_is_there() {
        let dir = tempfile::tempdir().unwrap();
        let [first, second] = ["Kış Güneşi", "Işık"].map(|name| {
            let path = dir.path().join(format!("{name}.loom"));
            BookFile::create(&path, &mut Book::new(name, "", Language::Turkish), None, false).unwrap();
            path
        });
        let inbox: &'static Inbox = Box::leak(Box::new(Inbox::new()));
        inbox.deliver(first.clone());

        let mut h = Harness::new_ui_state(
            |ui, window: &mut Option<Window>| {
                let window = window.get_or_insert_with(|| {
                    inbox.attach(ui.ctx());
                    Window { app: App::new(ui.ctx(), Prefs::default(), None), inbox }
                });
                let mut frame = eframe::Frame::_new_kittest();
                window.logic(ui.ctx(), &mut frame);
                window.ui(ui, &mut frame);
            },
            None,
        );
        let mut until_open = |path: &PathBuf| {
            let start = Instant::now();
            let open = |w: &Option<Window>| w.as_ref()?.app.session.as_ref()?.path.clone();
            while open(h.state()).as_ref() != Some(path) {
                assert!(start.elapsed() < Duration::from_secs(20), "{} does not open", path.display());
                h.step();
            }
        };
        until_open(&first);
        inbox.deliver(second.clone());
        until_open(&second);
    }

    #[test]
    fn a_crash_of_the_graphics_saves_what_was_typed_a_moment_ago() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Kış.loom");
        let mut book = Book::new("Kış", "", Language::Turkish);
        let file = BookFile::create(&path, &mut book, None, false).unwrap();
        let session = Session::open(book, file, None, || ());
        let app = App::new(&Context::default(), Prefs::default(), Some(session));
        let inbox: &'static Inbox = Box::leak(Box::new(Inbox::new()));
        let mut window = Window { app, inbox };
        let crash = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            let session = window.app.session.as_mut().unwrap();
            let scene = session.book.scenes()[0];
            session.book.node_mut(scene).text = "Kar yağdı.".into();
            session.revision += 1;
            panic!("the graphics are broken");
        }));
        assert!(crash.is_err());
        let book = BookFile::open(&path, None).unwrap().1;
        assert_eq!(book.node(book.scenes()[0]).text.plain(), "Kar yağdı.");
    }

    #[test]
    fn a_book_from_outside_wakes_the_window_up() {
        let inbox = Inbox::new();
        let ctx = Context::default();
        inbox.attach(&ctx);
        for _ in 0..4 {
            ctx.run_ui(Default::default(), |_| {}).textures_delta.clear();
        }
        assert!(!ctx.has_requested_repaint());
        inbox.deliver("Kış.loom".into());
        assert!(ctx.has_requested_repaint());
        assert_eq!(inbox.take(), Some("Kış.loom".into()));
        assert_eq!(inbox.take(), None);
    }

    #[test]
    fn the_number_of_the_finder_is_no_book() {
        let named = |arguments: &[&str]| book_named(arguments.iter().map(OsString::from));
        assert_eq!(named(&["storyloom"]), None);
        assert_eq!(named(&["storyloom", "-psn_0_12345"]), None);
        for arguments in [&["storyloom", "Kış.loom"][..], &["storyloom", "-psn_0_12345", "Kış.loom"]] {
            assert_eq!(named(arguments), Some("Kış.loom".into()));
        }
    }

    #[test]
    fn the_first_start_takes_the_language_of_the_system() {
        let chosen = |now, system: &[&str]| {
            let mut prefs = Prefs { interface: now, ..Prefs::default() };
            choose_language(&mut prefs, system.iter().map(|s| s.to_string()));
            prefs.interface
        };
        assert_eq!(chosen(None, &["tr-TR", "en-US"]), Some(Language::Turkish));
        assert_eq!(chosen(None, &["eo", "de_AT.UTF-8"]), Some(Language::German), "the next one it knows");
        assert_eq!(chosen(None, &["C"]), None);
        assert_eq!(chosen(Some(Language::Finnish), &["tr-TR"]), Some(Language::Finnish), "her own choice");
    }

    #[test]
    fn a_window_that_does_not_open_gives_words_to_pass_on() {
        let text = no_window(&eframe::Error::AppCreation("no graphics".into()));
        assert!(text.contains("could not open its window") && text.contains("no graphics"));
    }

    #[test]
    fn the_icon_can_be_read() {
        assert_eq!(icon().is_empty(), cfg!(target_os = "macos"));
    }
}
