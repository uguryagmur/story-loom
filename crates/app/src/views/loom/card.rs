//! The small card beside the mouse: what is there, in a few words.

use super::layer::Target;
use crate::{cx::Cx, i18n::tr, tree, widgets};
use eframe::egui::*;
use loom_core::story::Story;

pub fn show(ui: &mut Ui, cx: &mut Cx, story: &Story, target: Target) {
    let t = cx.theme;
    ui.set_max_width(280.0);
    ui.spacing_mut().item_spacing.y = 3.0;
    match target {
        Target::Node(id) => {
            let Some(n) = cx.book.get(id).cloned() else { return };
            let titles = tree::titles(cx.book);
            let name = titles.get(&id).map(|t| t.name.clone()).unwrap_or_default();
            ui.label(widgets::title(name, 15.0, t.text));
            if !n.synopsis.is_empty() {
                ui.label(widgets::text(&n.synopsis, 12.5, 400.0, t.muted));
            }
            let words = widgets::number(cx.counts.words(cx.book, id));
            ui.label(widgets::text(format!("{words} {}", tr("words")), 12.0, 500.0, t.muted));
        }
        Target::Thread(id) | Target::Crossing(id, _) => {
            let Some(thread) = story.thread(id) else { return };
            ui.label(widgets::text(&thread.name, 13.5, 600.0, t.tint(thread.color)));
            let line = if let Target::Crossing(_, scene) = target {
                format!("{} “{}”", tr("Click to add"), tree::name(cx.book, scene, None))
            } else {
                format!("{} {}", widgets::number(thread.scenes.len()), tr("scenes"))
            };
            ui.label(widgets::text(line, 12.0, 500.0, t.muted));
        }
        Target::Note(id) => {
            let Some(n) = cx.book.notes.get(&id) else { return };
            ui.label(widgets::text(&n.title, 13.5, 600.0, t.text));
            ui.label(widgets::text(&n.text, 12.5, 400.0, t.muted));
        }
        Target::Link(id) => {
            let Some(l) = cx.book.links.iter().find(|l| l.id == id) else { return };
            let [from, to] = [l.from, l.to].map(|s| tree::name(cx.book, s, None));
            ui.label(widgets::text(format!("{from}  →  {to}"), 13.0, 600.0, t.text));
            ui.label(widgets::text(&l.note, 12.5, 400.0, t.muted));
        }
    }
}
