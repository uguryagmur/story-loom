//! The line below the text: how long everything is, and today's writing.

use super::{count, volume::Length};
use crate::tree::{self, Row};
use crate::{clock, cx::Cx, i18n::tr, widgets};
use eframe::egui::*;
use loom_core::{Language, NodeKind};

/// `all` are the words of all books.
pub fn ui(ui: &mut Ui, cx: &mut Cx, rows: &[Row], all: usize) {
    let t = cx.theme;
    let series = cx.book.is_series();
    let room = ui.available_width();
    let wide = room > if series { 760.0 } else { 540.0 };
    let quiet = |s: String| widgets::text(s, 12.0, 450.0, t.muted);
    let selected = cx.nav.node.and_then(|id| tree::find(rows, id));
    ui.horizontal(|ui| {
        ui.set_min_height(20.0);
        ui.spacing_mut().item_spacing.x = 14.0;
        if let Some(i) = selected.filter(|i| rows[*i].kind == NodeKind::Scene) {
            let n = cx.counts.words(cx.book, rows[i].id);
            ui.label(quiet(format!("{} {}", tr("Scene"), widgets::number(n))));
        }
        let chapter = selected.and_then(|i| tree::around(rows, i, NodeKind::Chapter));
        if let Some(i) = chapter.filter(|_| wide) {
            let n = cx.counts.words(cx.book, rows[i].id);
            ui.label(quiet(format!("{} {}", tr("Chapter"), widgets::number(n))));
        }
        let volume = cx.volume();
        let length = Length::of(cx, volume);
        ui.label(quiet(format!("{} {}", tr("Book"), length.spoken())));
        if let Some(part) = length.part().filter(|_| room > 600.0) {
            widgets::progress(ui, &t, part, 64.0);
        }
        if series {
            ui.label(quiet(format!("{} {}", tr("All books"), widgets::number(all)))).on_hover_text(format!(
                "{}: {}",
                tr("The whole series"),
                count(all)
            ));
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if wide {
                let language = match cx.book.language {
                    Language::Turkish => "Türkçe",
                    Language::EnglishUs => "English (US)",
                    Language::EnglishUk => "English (UK)",
                };
                ui.label(quiet(language.into()));
            }
            let written = cx.book.days.get(&clock::today()).map_or(0, |d| d.net.max(0)) as usize;
            match cx.book.goals.daily_words.filter(|g| *g > 0) {
                Some(goal) => {
                    if !series || wide {
                        widgets::progress(ui, &t, written as f32 / goal as f32, 64.0);
                    }
                    let goal = widgets::number(goal as usize);
                    let of = format!("{} {} {} {goal}", tr("Today"), widgets::number(written), tr("of"));
                    ui.label(quiet(of));
                }
                None => _ = ui.label(quiet(format!("{} {}", tr("Today"), widgets::number(written)))),
            }
        });
    });
}
