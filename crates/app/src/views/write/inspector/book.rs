//! What belongs to a whole book of a series.

use super::{goal, include, long_field};
use crate::{
    clock,
    cx::Cx,
    i18n::{count, tr},
    icons, tree,
    views::{progress::date, write::volume},
    widgets,
};
use eframe::egui::*;
use loom_core::{Info, NodeId, progress};

pub fn ui(ui: &mut Ui, cx: &mut Cx, id: NodeId) {
    let t = cx.theme;
    ui.spacing_mut().item_spacing.y = 5.0;
    ui.add_space(6.0);
    let scenes = volume::scenes(cx.book.scenes_in(id).len());
    let words = volume::length(cx.book.language, cx.counts.words(cx.book, id));
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(9.0, 24.0), Sense::hover());
        volume::spine(ui.painter(), &t, rect, t.tint(tree::color_of(cx.book, id)));
        ui.add(Label::new(widgets::text(format!("{words}  ·  {scenes}"), 13.0, 550.0, t.text)).truncate());
    });

    let mut line = |ui: &mut Ui, name, undo, hint, get: fn(&mut Info) -> &mut String| {
        widgets::section(ui, &t, name);
        let mut value = get(&mut cx.book.volume(id).info.clone()).clone();
        let r = widgets::field(ui, name, hint, &mut value);
        if r.changed() {
            cx.edit_run(undo, None, |b| *get(&mut b.volume_mut(id).info) = value);
        }
        if r.lost_focus() {
            cx.history.end_run();
        }
    };
    line(ui, tr("Title##of a book, chapter or scene"), "book title", tr("Untitled book"), |i| &mut i.title);
    line(ui, tr("Subtitle"), "subtitle", tr("Only if it has one"), |i| &mut i.subtitle);
    line(ui, tr("Author##of a book"), "author", tr("Your name or pen name"), |i| &mut i.author);

    widgets::section(ui, &t, tr("Colour"));
    let mut color = tree::color_of(cx.book, id);
    if widgets::colors(ui, &t, &mut color) {
        cx.edit("colour of the book", |b| b.volume_mut(id).color = Some(color));
    }
    widgets::section(ui, &t, tr("Synopsis"));
    long_field(ui, cx, "synopsis", tr("Synopsis"), tr("What this book is about"), 3, |b| {
        &mut b.node_mut(id).synopsis
    });
    goal(ui, cx, id);
    widgets::section(ui, &t, tr("Deadline"));
    let deadline = cx.book.volume(id).deadline.clone();
    if let Some(day) = date::field(ui, &t, tr("Deadline"), deadline.as_deref()) {
        cx.edit("deadline", |b| b.volume_mut(id).deadline = day);
    }
    let written = cx.counts.words(cx.book, id);
    if let Some(words) = progress::words_per_day(cx.book, id, &clock::today(), written).filter(|w| *w > 0) {
        let pace = match cx.book.language.counts_characters() {
            true => count!(
                words as usize,
                "{n} character a day until then##length of a text",
                "{n} characters a day until then##length of a text"
            ),
            false => count!(words as usize, "{n} word a day until then", "{n} words a day until then"),
        };
        ui.label(widgets::text(pace, 11.5, 400.0, t.muted));
    }
    include(ui, cx, id);
    ui.add_space(8.0);
    if widgets::secondary(ui, &t, icons::BOOK_UP, tr("Publishing details")).clicked() {
        volume::publish(cx, id);
    }
}
