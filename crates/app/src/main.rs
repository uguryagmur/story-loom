#![cfg_attr(windows, windows_subsystem = "windows")]

use eframe::egui::ViewportBuilder;
use storyloom::{app::App, guard, prefs::Prefs};

fn main() -> eframe::Result {
    // First of all, before any thread starts.
    guard::block_network();
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("StoryLoom")
            .with_app_id("storyloom")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([820.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "StoryLoom",
        options,
        Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx, Prefs::load(), None)))),
    )
}
