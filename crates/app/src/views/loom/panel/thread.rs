//! A character, place or plotline and its way through the series.

use super::{TOP, bar_row, facts::Facts, section, title, way_row};
use crate::tree;
use crate::{
    cx::Cx,
    i18n::{count, msg, tr},
    icons, theme,
    views::loom::{LoomView, card, layer::Target},
    widgets,
};
use eframe::egui::*;
use loom_core::story::{Story, ThreadId};
use std::rc::Rc;

/// Shorter absences are nothing to think about.
const AWAY: usize = 3;
const PORTRAIT: f32 = 56.0;

impl LoomView {
    pub(super) fn thread(&mut self, ui: &mut Ui, cx: &mut Cx, story: &Rc<Story>, id: ThreadId) {
        let t = cx.theme;
        let facts = self.facts(story, Target::Thread(id));
        let (Some(thread), Facts::Thread(facts)) = (story.thread(id), &*facts) else { return };
        head(ui, cx, id, t.tint(thread.color));
        let (Some(first), Some(last)) = (facts.first, facts.last) else {
            ui.add_space(6.0);
            ui.label(widgets::text(tr("Not in any of these scenes yet."), 13.0, 400.0, t.muted));
            return;
        };

        let scenes = count!(thread.scenes.len(), "{n} scene", "{n} scenes");
        let inside = facts.books.iter().filter(|b| b.2 > 0).count();
        let line = if facts.books.len() > 1 {
            count!(
                inside,
                "{scenes} in {n} book",
                "{scenes} in {n} books##12 scenes in 3 books",
                scenes = scenes
            )
        } else {
            scenes
        };
        section(ui, &t, &line);
        ui.spacing_mut().item_spacing.y = 0.0;
        if facts.books.len() > 1 {
            for (book, nth, here, all) in &facts.books {
                let color = t.tint(tree::color_of(cx.book, *book));
                let name = cx.book.title_of(*book).to_owned();
                let part = *here as f32 / *all as f32;
                let r = bar_row(ui, &t, color, Some(nth + 1), &name, *here, part);
                let hint = count!(
                    *all,
                    "{here} of {n} scene",
                    "{here} of {n} scenes",
                    here = widgets::number(*here)
                );
                if r.on_hover_text(hint).clicked() {
                    self.close_up(cx, Target::Node(*book));
                }
            }
            ui.add_space(4.0);
        }
        let ends = [tr("First##scene"), tr("Last##scene")];
        let indent = card::column(ui, &ends, 11.5);
        for (label, at) in ends.into_iter().zip([first, last]) {
            let scene = story.scenes[at].id;
            let sign = widgets::text(label, 11.5, 500.0, t.muted);
            if way_row(ui, &t, sign, indent, &card::scene_name(cx.book, scene), "").clicked() {
                self.follow_to(cx, scene);
            }
        }
        ui.spacing_mut().item_spacing.y = 5.0;
        if let Some((from, to)) = facts.away.filter(|(from, to)| to - from > AWAY) {
            ui.add_space(4.0);
            let after = card::scene_name(cx.book, story.scenes[from].id);
            let line = card::away(to - from - 1, &after);
            if absence(ui, cx, &line).clicked() {
                self.close_up_on(&(from..to + 1));
            }
        }
        let heading = match id {
            ThreadId::Character(_) => tr("Meets most"),
            ThreadId::Place(_) => tr("Who is here most"),
            ThreadId::Plotline(_) => tr("Who carries it"),
        };
        let with = facts.with.iter().take(TOP).copied().collect();
        self.tally(ui, cx, story, heading, &with);
        if let ThreadId::Plotline(line) = id
            && let Some(mut color) = cx.book.plotlines.get(&line).map(|p| p.color)
        {
            section(ui, &t, tr("Colour of the plotline"));
            if widgets::colors(ui, &t, &mut color) {
                cx.edit("colour##undo", |b| {
                    if let Some(p) = b.plotlines.get_mut(&line) {
                        p.color = color;
                    }
                });
            }
        }
    }
}

/// Portrait, name and the line about someone, both changed in place.
fn head(ui: &mut Ui, cx: &mut Cx, id: ThreadId, color: Color32) {
    let (ThreadId::Character(sheet) | ThreadId::Place(sheet)) = id else {
        let ThreadId::Plotline(line) = id else { return };
        ui.horizontal_top(|ui| {
            let (dot, _) = ui.allocate_exact_size(vec2(12.0, 28.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 5.5, color);
            title(ui, cx, msg!("name##undo"), tr("Without a name"), |b| {
                b.plotlines.get_mut(&line).map(|p| &mut p.name)
            });
        });
        return;
    };
    let Some(s) = cx.book.sheets.get(&sheet).cloned() else { return };
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(PORTRAIT), Sense::hover());
        let picture = s.image.and_then(|i| cx.images.get(ui.ctx(), cx.book, i, 256));
        if let Some(picture) = picture {
            // The middle of the picture, whatever its shape.
            let size = picture.resolution_vec2();
            let part = Vec2::splat(size.min_elem()) / size;
            let uv = Rect::from_center_size(pos2(0.5, 0.5), part);
            Image::new(&picture).uv(uv).corner_radius(14).paint_at(ui, rect);
        } else {
            ui.painter().rect_filled(rect, 14.0, theme::mix(cx.theme.raised, color, 0.2));
            let first = s.name.trim().chars().next().map(String::from);
            let sign = first.unwrap_or_else(|| card::icon_of(id).into());
            let font = FontId::new(26.0, theme::serif());
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, sign, font, color);
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add_space(3.0);
            title(ui, cx, msg!("name##undo"), tr("Without a name"), |b| {
                b.sheet_mut(sheet).map(|s| &mut s.name)
            });
            tagline(ui, cx, &s.tagline, sheet);
        });
    });
}

fn tagline(ui: &mut Ui, cx: &mut Cx, now: &str, sheet: loom_core::SheetId) {
    let (t, mut value) = (cx.theme, now.to_owned());
    let r = widgets::input(ui, &mut value, Some(FontId::proportional(12.5)), false, |edit| {
        edit.hint_text(widgets::text(tr("One line about it"), 12.5, 400.0, t.faint))
            .text_color(t.muted)
            .desired_width(f32::INFINITY)
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
    });
    r.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, tr("Tagline")));
    super::changed(cx, &r, msg!("tagline##undo"), value, |b| b.sheet_mut(sheet).map(|s| &mut s.tagline));
}

/// The longest absence, set apart because it is worth a thought.
fn absence(ui: &mut Ui, cx: &Cx, line: &str) -> Response {
    let t = cx.theme;
    let text =
        card::lines(ui.painter(), widgets::text(line, 12.5, 500.0, t.text), ui.available_width() - 44.0, 3);
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), text.size().y + 16.0), Sense::click());
    let how = if r.hovered() { 0.24 } else { 0.14 };
    ui.painter().rect_filled(rect, 9.0, theme::mix(t.panel, t.accent, how));
    let at = pos2(rect.left() + 17.0, rect.center().y);
    ui.painter().text(at, Align2::CENTER_CENTER, icons::CLOCK, FontId::proportional(14.0), t.accent);
    ui.painter().galley(rect.min + vec2(33.0, 8.0), text, t.text);
    r.widget_info(|| WidgetInfo::labeled(Role::Link, true, line));
    r.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tr("Show this stretch"))
}
