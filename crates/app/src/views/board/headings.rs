//! The headings between the cards: chapters, parts, and the books of a series.

use super::{
    cards::{Cards, INSET, scene_count, sums},
    desk::Desk,
    fields::{self, Field, Look},
    layout::{BOOK, Block, CHAPTER, PART},
};
use crate::tree::{self, Row};
use crate::views::write::volume::{self, Length};
use crate::{cx::Cx, i18n::tr, icons, theme::mix, widgets};
use eframe::egui::*;
use loom_core::NodeKind;

impl Cards {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn heading(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        desk: &mut Desk,
        rows: &[Row],
        b: &Block,
        origin: Pos2,
        width: f32,
    ) {
        let t = cx.theme;
        let width = width.max(ui.available_width() - 2.0 * INSET);
        if b.outside {
            let y = origin.y + b.top + PART - 18.0;
            let text =
                widgets::line(ui, widgets::text(tr("Outside of the parts"), 12.0, 600.0, t.muted), width);
            let x = widgets::paint_line(ui, origin.x, y, text);
            ui.painter().hline(x + 12.0..=origin.x + width, y, Stroke::new(1.0, t.line));
        }
        let y = origin.y + b.cards_top - CHAPTER / 2.0;
        let Some(head) = b.head else {
            let text = widgets::text(tr("Without a chapter"), 13.0, 600.0, t.muted);
            widgets::paint_line(ui, origin.x, y, widgets::line(ui, text, width));
            return;
        };
        let r = &rows[head];
        if r.kind == NodeKind::Volume {
            let place = Rect::from_min_size(pos2(origin.x, origin.y + b.top), vec2(width, BOOK));
            return self.book(ui, cx, desk, rows, head, place);
        }
        let node = cx.book.get(r.id).cloned().unwrap_or_default();
        let part = r.kind == NodeKind::Part;
        let height = if part { PART } else { CHAPTER };
        let line = Rect::from_min_size(pos2(origin.x, origin.y + b.cards_top - height), vec2(width, height));
        let body = line.shrink2(vec2(0.0, if part { 7.0 } else { 4.0 })).expand2(vec2(8.0, 0.0));
        let resp = ui.interact(body, Id::unique(("board-card", r.id)), Sense::CLICK | Sense::DRAG);
        let selected = cx.nav.node == Some(r.id);
        let name = tree::name(cx.book, r.id, r.number);
        resp.widget_info(|| WidgetInfo::selected(Role::Heading, true, selected, &name));
        let hover = ui.ctx().animate_bool(resp.id, resp.hovered() && desk.drag.is_none());
        if selected {
            ui.painter().rect_filled(body, 8.0, t.selection.gamma_multiply(0.6));
        } else if hover > 0.0 {
            ui.painter().rect_filled(body, 8.0, t.hover.gamma_multiply(hover));
        }
        let y = body.center().y;
        let grip = t.faint.gamma_multiply(hover);
        let at = pos2(body.left() - 7.0, y);
        ui.painter().text(at, Align2::CENTER_CENTER, icons::GRIP_VERTICAL, FontId::proportional(13.0), grip);

        let mut right = body.right() - 8.0;
        if part {
            right = add_chapter(ui, cx, desk, r, &name, body.with_max_x(right)) - 8.0;
        }
        let inside = rows[head..tree::branch(rows, head).end].iter().filter(|r| r.kind == NodeKind::Scene);
        let words: usize = inside.map(|r| cx.counts.words(cx.book, r.id)).sum();
        let scenes = b.cards.len();
        let counts = match (part, words) {
            (true, 0) => String::new(),
            (true, w) => volume::length(cx.book.language, w),
            (false, 0) => scene_count(scenes),
            (false, w) => sums(cx.book.language, scenes, w),
        };
        let counts = widgets::line(ui, widgets::text(counts, 12.0, 450.0, t.muted), body.width() * 0.4);
        right -= counts.size().x;
        widgets::paint_line(ui, right, y, counts);

        let size = if part { 21.0 } else { 16.5 };
        let mut x = body.left() + 8.0;
        if let Some(n) = r.number.filter(|_| !node.title.is_empty()) {
            let n = widgets::line(ui, widgets::title(n.to_string(), size, t.faint), 60.0);
            x = widgets::paint_line(ui, x, y, n) + 10.0;
        }
        if desk.edit.is_some_and(|e| e.id == r.id) {
            let place = Rect::from_min_max(pos2(x, y - size * 0.72), pos2(right - 12.0, body.bottom()));
            edit_title(ui, cx, desk, r, place, size);
        } else {
            let color = if node.exclude { t.muted } else { t.text };
            widgets::paint_line(
                ui,
                x,
                y,
                widgets::line(ui, widgets::title(name, size, color), right - x - 12.0),
            );
        }
        self.react(ui, cx, desk, r, &resp, Field::Title);
    }

    /// A book over the whole width, in its colour.
    fn book(&self, ui: &mut Ui, cx: &mut Cx, desk: &mut Desk, rows: &[Row], head: usize, place: Rect) {
        let t = cx.theme;
        let r = &rows[head];
        let color = tree::color_of(cx.book, r.id);
        let body = Rect::from_min_max(place.min + vec2(-8.0, 12.0), place.max + vec2(8.0, -6.0));
        let resp = ui.interact(body, Id::unique(("board-card", r.id)), Sense::CLICK | Sense::DRAG);
        let selected = cx.nav.node == Some(r.id);
        let name = tree::name(cx.book, r.id, r.number);
        resp.widget_info(|| WidgetInfo::selected(Role::Heading, true, selected, &name));
        let hover = ui.ctx().animate_bool(resp.id, resp.hovered() && desk.drag.is_none());
        let line = if selected {
            Stroke::new(2.0, t.accent)
        } else {
            Stroke::new(1.0, mix(t.wash(color), t.tint(color), 0.25 + 0.35 * hover))
        };
        ui.painter().rect(body, 12.0, t.wash(color), line, StrokeKind::Inside);
        let y = body.center().y;
        let back = Rect::from_center_size(pos2(body.left() + 24.0, y), vec2(14.0, body.height() - 24.0));
        volume::spine(ui.painter(), &t, back, t.tint(color));

        let right = add_chapter(ui, cx, desk, r, &name, body.with_max_x(body.right() - 8.0)) - 12.0;
        let shown = tree::scenes(rows, tree::branch(rows, head));
        let mut length = Length::of(cx, r.id);
        // While a filter hides scenes, the goal of the whole book says nothing.
        if shown.len() < cx.book.scenes_in(r.id).len() {
            let words = shown.iter().map(|s| cx.counts.words(cx.book, *s)).sum();
            length = Length { words, goal: None };
        }
        let facts = format!("{}  ·  {}", scene_count(shown.len()), length.spoken(cx.book.language));
        let facts = widgets::line(ui, widgets::text(facts, 12.5, 500.0, t.text), body.width() * 0.4);
        let wide = facts.size().x;
        let part = length.part();
        widgets::paint_line(ui, right - wide, if part.is_some() { y - 7.0 } else { y }, facts);
        if let Some(part) = part {
            let bar = Rect::from_min_size(pos2(right - wide, y + 8.0), vec2(wide, 5.0));
            let done = bar.with_max_x(bar.left() + bar.width() * part.clamp(0.0, 1.0));
            ui.painter().rect_filled(bar, 2.5, mix(t.wash(color), t.tint(color), 0.25));
            ui.painter().rect_filled(done, 2.5, if part >= 1.0 { t.good } else { t.tint(color) });
        }

        let (left, end) = (back.right() + 14.0, right - wide - 16.0);
        let titled = !cx.book.title_of(r.id).trim().is_empty();
        let mut title_y = y;
        if let Some(n) = r.number.filter(|_| titled) {
            let n = widgets::text(tree::stand_in(NodeKind::Volume, Some(n)), 12.0, 600.0, t.tint(color));
            widgets::paint_line(ui, left, y - 17.0, widgets::line(ui, n, end - left));
            title_y += 8.0;
        }
        const SIZE: f32 = 25.0;
        if desk.edit.is_some_and(|e| e.id == r.id) {
            let place = Rect::from_min_max(pos2(left, title_y - SIZE * 0.72), pos2(end, body.bottom()));
            edit_title(ui, cx, desk, r, place, SIZE);
        } else {
            let color = if titled && !cx.book.node(r.id).exclude { t.text } else { t.muted };
            let title = widgets::line(ui, widgets::title(name, SIZE, color), end - left);
            widgets::paint_line(ui, left, title_y, title);
        }
        self.react(ui, cx, desk, r, &resp, Field::Title);
    }
}

fn edit_title(ui: &mut Ui, cx: &mut Cx, desk: &mut Desk, r: &Row, place: Rect, size: f32) {
    let mut over = ui.new_child(UiBuilder::new().scope_id(Id::unique(("board-title", r.id))).max_rect(place));
    let look = Look::Card(size, tree::stand_in(r.kind, r.number));
    let input = fields::input(&mut over, cx, desk, r.id, Field::Title, look);
    if !input.has_focus() {
        desk.finish_edit(cx);
    }
}

/// The button at the end of `body`. Returns where it starts.
fn add_chapter(ui: &mut Ui, cx: &mut Cx, desk: &mut Desk, r: &Row, name: &str, body: Rect) -> f32 {
    let place = body.with_min_x(body.right() - 180.0);
    let mut over = ui.new_child(
        UiBuilder::new()
            .scope_id(Id::unique(("board-add-chapter", r.id)))
            .max_rect(place)
            .layout(Layout::right_to_left(Align::Center)),
    );
    let label = tr!("Add a chapter to {name}", name = name);
    if widgets::quiet_named(
        &mut over,
        &cx.theme,
        icons::PLUS,
        tr("Chapter##button that adds one"),
        &label,
        None,
    )
    .clicked()
    {
        desk.add(cx, r.id, usize::MAX, NodeKind::Chapter);
    }
    over.min_rect().left()
}
