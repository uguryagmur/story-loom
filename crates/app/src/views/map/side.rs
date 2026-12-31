//! The list of what is not on this map yet, to drag it there.

use super::{Hand, MapView, scene_name, sheet_name};
use crate::{cx::Cx, i18n::tr, icons, views::publish::books::spine, widgets};
use eframe::egui::*;
use loom_core::{NodeId, PinTarget, lang};

const ROW: f32 = 30.0;

#[derive(Clone, Copy)]
enum Row {
    Head(&'static str, usize),
    /// The first stretch of the story in a book of the series, and how many scenes follow.
    Book(usize, usize),
    Item(PinTarget, Option<usize>),
}

impl MapView {
    pub(super) fn side_list(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        ui.add_space(2.0);
        ui.label(widgets::title(tr("Not on the map yet"), 16.0, t.text));
        if self.stage.loose_places.is_empty() && self.stage.loose_scenes.is_empty() {
            let text = tr("Everything has its spot. Double-click the map to add a new place.");
            ui.label(widgets::text(text, 12.5, 400.0, t.muted));
            return;
        }
        let text = tr("Drag onto the map, or click one and then the map.");
        ui.label(widgets::text(text, 12.5, 400.0, t.muted));
        widgets::search(ui, &t, tr("Search places and scenes"), tr("Search##verb"), &mut self.query);
        let rows = self.rows(cx);
        if rows.is_empty() {
            ui.add_space(12.0);
            let text = widgets::text(tr("Nothing here has that name."), 13.0, 400.0, t.muted);
            ui.vertical_centered(|ui| ui.label(text));
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        ScrollArea::vertical().id_salt("loose").auto_shrink([false, false]).show_rows(
            ui,
            ROW,
            rows.len(),
            |ui, range| rows[range].iter().for_each(|r| self.row(ui, cx, *r)),
        );
    }

    fn rows(&self, cx: &Cx) -> Vec<Row> {
        let language = cx.book.language;
        let wanted = lang::lower(language, self.query.trim());
        let fits = |name: &str| wanted.is_empty() || lang::lower(language, name).contains(&wanted);
        let places = self.stage.loose_places.iter().filter(|id| fits(sheet_name(cx.book, **id)));
        let places: Vec<Row> = places.map(|id| Row::Item(PinTarget::Place(*id), None)).collect();
        let scenes = self.stage.loose_scenes.iter().map(|i| (*i, self.stage.order[*i]));
        let scenes = scenes.filter(|(_, id)| fits(scene_name(cx.book, *id)));
        let mut scenes: Vec<(usize, NodeId)> = scenes.collect();
        // Told out of order, the story comes back to a book; the list names each only once.
        let line = &self.stage.line;
        scenes.sort_by_key(|(i, _)| line.book_at(*i).map(|b| b.number));
        let scenes = scenes.into_iter().map(|(i, id)| Row::Item(PinTarget::Scene(id), Some(i)));
        let scenes: Vec<Row> = scenes.collect();
        let mut out = vec![];
        for (name, mut group) in [(tr("Places##in the story"), places), (tr("Scenes"), scenes)] {
            if !group.is_empty() {
                out.push(Row::Head(name, group.len()));
                out.append(&mut group);
            }
        }
        if line.books.len() < 2 {
            return out;
        }
        let of = |row: &Row| match row {
            Row::Item(_, Some(i)) => {
                line.book_at(*i).and_then(|b| line.books.iter().position(|s| s.book.id == b.id))
            }
            _ => None,
        };
        let mut grouped = vec![];
        for group in out.chunk_by(|a, b| of(a) == of(b)) {
            grouped.extend(group.first().and_then(of).map(|book| Row::Book(book, group.len())));
            grouped.extend_from_slice(group);
        }
        grouped
    }

    fn row(&mut self, ui: &mut Ui, cx: &mut Cx, row: Row) {
        let t = cx.theme;
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
        let (x, y) = (rect.left(), rect.center().y);
        let (target, index) = match row {
            Row::Head(name, count) => {
                let y = y + 3.0;
                let name = widgets::line(ui, widgets::text(name, 11.5, 600.0, t.muted), 120.0);
                widgets::paint_line(ui, x + 2.0, y, name);
                let count =
                    widgets::line(ui, widgets::text(widgets::number(count), 11.5, 450.0, t.muted), 60.0);
                widgets::paint_line(ui, rect.right() - 8.0 - count.size().x, y, count);
                return;
            }
            Row::Book(at, count) => {
                let Some(stretch) = self.stage.line.books.get(at) else { return };
                let after = spine(ui, ui.painter(), &t, x + 7.0, y, &stretch.book) + 8.0;
                let count =
                    widgets::line(ui, widgets::text(widgets::number(count), 11.5, 450.0, t.muted), 60.0);
                let right = rect.right() - 8.0 - count.size().x;
                widgets::paint_line(ui, right, y, count);
                let name = widgets::text(&stretch.book.name, 12.5, 600.0, t.text);
                widgets::paint_line(ui, after, y, widgets::line(ui, name, right - after - 6.0));
                let r = ui.interact(rect, Id::unique(("map-book", at)), Sense::hover());
                r.widget_info(|| WidgetInfo::labeled(Role::Heading, true, &stretch.book.name));
                return;
            }
            Row::Item(target, index) => (target, index),
        };
        let (name, sign) = match target {
            PinTarget::Scene(id) => (scene_name(cx.book, id).to_owned(), t.muted),
            PinTarget::Place(id) => {
                let color = cx.book.sheets.get(&id).map(|s| t.tint(s.color));
                (sheet_name(cx.book, id).to_owned(), color.unwrap_or(t.muted))
            }
        };
        let id = Id::unique(("map-loose", target_key(target)));
        let r = ui.interact(rect, id, Sense::CLICK | Sense::DRAG);
        let on = self.hand == Some(Hand::Click(target));
        r.widget_info(|| WidgetInfo::selected(Role::ListItem, true, on, &name));
        let dragged = matches!(self.hand, Some(Hand::Drag { target: d, .. }) if d == target);
        if on || dragged || r.hovered() {
            let fill = if on || dragged { t.selection } else { t.hover };
            ui.painter().rect_filled(rect.shrink2(vec2(0.0, 1.0)), 7.0, fill);
        }
        let sign = match index {
            Some(i) => widgets::text((i + 1).to_string(), 11.5, 500.0, sign),
            None => widgets::text(icons::MAP_PIN, 14.0, 400.0, sign),
        };
        let sign = widgets::line(ui, sign, 30.0);
        widgets::paint_line(ui, x + 16.0 - sign.size().x / 2.0, y, sign);
        let line = widgets::line(ui, widgets::text(&name, 13.0, 450.0, t.text), rect.width() - 40.0);
        let cut = line.elided;
        widgets::paint_line(ui, x + 32.0, y, line);

        if r.clicked() {
            self.hand = (!on).then_some(Hand::Click(target));
        }
        if r.drag_started_by(PointerButton::Primary) {
            self.hand = Some(Hand::Drag { target, grab: Vec2::ZERO, pinned: false });
        }
        let r = r.on_hover_cursor(CursorIcon::Grab);
        if cut && self.hand.is_none() {
            r.on_hover_text(name);
        }
    }
}

/// Something to make ids from.
pub fn target_key(target: PinTarget) -> (bool, u64) {
    match target {
        PinTarget::Scene(id) => (true, id.0),
        PinTarget::Place(id) => (false, id.0),
    }
}
