//! The list of parts, chapters and scenes that were found.

use super::{Act, Item, Plan, ROW, Rename, Row};
use crate::{
    i18n::tr,
    icons,
    theme::{Theme, serif},
    widgets,
};
use eframe::egui::*;
use loom_core::{Book, NodeId, NodeKind};

impl Plan {
    pub(super) fn row(&mut self, ui: &mut Ui, t: &Theme, row: &Row) -> Option<Act> {
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
        let y = rect.center().y;
        let (item, part) = match row {
            Row::Part(i) => (*i, true),
            Row::Chapter(i, _) => (*i, false),
            Row::Scene(i, s) => {
                let c = &self.chapters[*i];
                let scene = &c.scenes[*s];
                let color = if c.keep { t.muted } else { t.faint };
                let words = widgets::text(widgets::number(scene.words), 11.5, 400.0, t.faint);
                let words = widgets::line(ui, words, 80.0);
                let end = rect.right() - 12.0;
                let room = end - words.size().x - 16.0 - rect.left() - 44.0;
                widgets::paint_line(ui, end - words.size().x, y, words);
                let start = RichText::new(&scene.start).font(FontId::new(13.5, serif())).color(color);
                widgets::paint_line(ui, rect.left() + 44.0, y, widgets::line(ui, start, room));
                ui.painter().circle_filled(pos2(rect.left() + 32.0, y), 2.0, t.faint);
                return None;
            }
        };
        if r.hovered() {
            ui.painter().rect_filled(rect, 7.0, t.hover);
        }
        let mut act = None;
        let left = rect.left() + if part { 8.0 } else { 14.0 };
        let buttons = Rect::from_min_max(pos2(rect.right() - 104.0, rect.top()), rect.right_bottom());
        if self.rename.as_ref().is_some_and(|n| n.item == item && n.part == part) {
            let place = Rect::from_min_max(pos2(left - 6.0, rect.top()), pos2(buttons.left(), rect.bottom()));
            self.rename(&mut ui.new_child(UiBuilder::new().max_rect(place)));
            return None;
        }
        let c = &self.chapters[item];
        let name = if part { c.part.clone().unwrap_or_default() } else { c.title.clone() };
        let color = if c.keep || part { t.text } else { t.faint };
        let mut x = left;
        let number = match row {
            Row::Part(_) => Some(tr("Part##of a book").to_owned()),
            Row::Chapter(_, number) => number.clone(),
            Row::Scene(..) => None,
        };
        let shown = match (&number, name.is_empty()) {
            (Some(n), true) => n.clone(),
            (None, true) => tr("Chapter without a title").into(),
            _ => name,
        };
        if let Some(n) = number.filter(|n| *n != shown) {
            let color = if part { t.accent } else { t.muted };
            x = widgets::paint_line(ui, x, y, widgets::line(ui, widgets::text(n, 12.0, 500.0, color), 100.0));
            x += 10.0;
        }
        let title = if part {
            widgets::title(&shown, 15.5, color)
        } else {
            widgets::text(&shown, 13.5, 600.0, color)
        };
        let title = if c.keep || part { title } else { title.strikethrough() };
        widgets::paint_line(ui, x, y, widgets::line(ui, title, buttons.left() - 8.0 - x));
        r.widget_info(|| WidgetInfo::labeled(Role::Row, true, &shown));
        if r.double_clicked() {
            act = Some(Act::Rename { item, part });
        }
        let place = UiBuilder::new().max_rect(buttons).layout(Layout::right_to_left(Align::Center));
        let ui = &mut ui.new_child(place);
        ui.spacing_mut().item_spacing.x = 2.0;
        if !part {
            let (icon, hint) = if c.keep {
                (icons::EYE, tr("Leave this chapter out"))
            } else {
                (icons::EYE_OFF, tr("Take this chapter in again"))
            };
            if widgets::icon_button(ui, t, icon, hint, false).clicked() {
                act = Some(Act::Keep(item));
            }
            ui.add_enabled_ui(self.can_join(item), |ui| {
                let hint = tr("Join with the chapter before");
                if widgets::icon_button(ui, t, icons::ARROW_UP, hint, false).clicked() {
                    act = Some(Act::Join(item));
                }
            });
        }
        if widgets::icon_button(ui, t, icons::PENCIL, tr("Rename"), false).clicked() {
            act = Some(Act::Rename { item, part });
        }
        act
    }

    pub(super) fn rename(&mut self, ui: &mut Ui) {
        let Some(rename) = &mut self.rename else { return };
        let r = widgets::field(ui, tr("New title"), tr("Without a title"), &mut rename.value);
        if std::mem::take(&mut rename.fresh) {
            r.request_focus();
            return;
        }
        if r.lost_focus() || !r.has_focus() {
            let Some(Rename { item, part, value, .. }) = self.rename.take() else { return };
            let value = value.trim().to_owned();
            let c = &mut self.chapters[item];
            let old = if part { c.part.clone().unwrap_or_default() } else { c.title.clone() };
            if value != old {
                if part {
                    c.part = Some(value);
                } else {
                    c.title = value;
                }
                self.touch();
            }
        }
    }
}

/// The lines of the preview. Chapters go on counting after those of the book they go into.
pub fn rows(chapters: &[Item], book: &Book, after: Option<NodeId>) -> Vec<Row> {
    // The book decides which chapters count: "Prologue" does not.
    let mut probe = Book::new("", "", book.language);
    let place = probe.children(probe.first())[0];
    let mut counts = |title: &str| {
        probe.node_mut(place).title = title.into();
        probe.is_numbered(place)
    };
    let chapter = |id: &NodeId| book.node(*id).kind == NodeKind::Chapter && book.is_numbered(*id);
    let there = after.map_or(vec![], |v| book.walk_in(v));
    let mut number = there.iter().filter(|(_, id)| chapter(id)).count();
    let mut out = vec![];
    for (i, c) in chapters.iter().enumerate() {
        if c.part.is_some() {
            out.push(Row::Part(i));
        }
        let label = (c.keep && counts(&c.title)).then(|| {
            number += 1;
            tr!("Chapter {n}", n = number)
        });
        out.push(Row::Chapter(i, label));
        if c.keep {
            out.extend((0..c.scenes.len()).map(|s| Row::Scene(i, s)));
        }
    }
    out
}
