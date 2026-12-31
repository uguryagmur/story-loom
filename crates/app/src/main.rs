#![cfg_attr(windows, windows_subsystem = "windows")]

use eframe::egui::ViewportBuilder;
use storyloom::{
    app::{App, Places},
    guard,
    prefs::{Prefs, data_dir},
};

fn main() -> eframe::Result {
    // First of all, before any thread starts.
    let guard = guard::block_network();
    let prefs = Prefs::load(&data_dir());
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("StoryLoom")
            .with_app_id("storyloom")
            .with_inner_size(prefs.window.unwrap_or([1280.0, 820.0]))
            .with_maximized(prefs.maximized)
            .with_min_inner_size([820.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "StoryLoom",
        options,
        Box::new(|cc| {
            let mut app = App::start(&cc.egui_ctx, prefs, Places::system(), guard);
            if let Some(book) = std::env::args_os().nth(1) {
                app.open(&cc.egui_ctx, book.into());
            }
            Ok(Box::new(app))
        }),
    )
}
