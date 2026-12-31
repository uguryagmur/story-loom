//! The corkboard: scenes as cards, grouped by chapter, part and book.

use super::{
    card::{self, Face},
    desk::{self, Desk},
    fields::{self, Field, Look, Set},
    layout::{Block, GAP, Gap, Grid, STRIP, card_target, chapter_target, layout, place_of, takes_cards},
    pinned,
};
use crate::tree::{self, Row};
use crate::{
    cx::Cx,
    i18n::{count, tr},
    icons,
    theme::Theme,
    views::write::volume::length,
    widgets,
};
use eframe::egui::*;
use loom_core::{Book, Language, Node, NodeId, NodeKind};
use std::collections::HashMap;

pub const INSET: f32 = 24.0;
const SETTLE: f64 = 0.16;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Size {
    Small,
    #[default]
    Medium,
    Large,
}
impl Size {
    /// The least width, and the height.
    pub fn card(self) -> Vec2 {
        match self {
            Size::Small => vec2(180.0, 104.0),
            Size::Medium => vec2(230.0, 168.0),
            Size::Large => vec2(320.0, 226.0),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ColorBy {
    #[default]
    Status,
    Label,
    Plotline,
    Pov,
}
impl ColorBy {
    pub const ALL: [ColorBy; 4] = [Self::Status, Self::Label, Self::Plotline, Self::Pov];
    pub fn name(self) -> &'static str {
        match self {
            Self::Status => tr("Status##of a scene"),
            Self::Label => tr("Label##coloured mark for scenes"),
            Self::Plotline => tr("Plotline"),
            Self::Pov => tr("Point of view"),
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Status => icons::CIRCLE_DOT,
            Self::Label => icons::TAG,
            Self::Plotline => icons::ROUTE,
            Self::Pov => icons::EYE,
        }
    }
    fn colors(self, book: &Book, t: &Theme, n: &Node) -> Vec<Color32> {
        let set = match self {
            Self::Status => return vec![widgets::status_color(t, n.status)],
            Self::Label => Set::Labels,
            Self::Plotline => Set::Plotlines,
            Self::Pov => Set::Pov,
        };
        set.of(book, n).iter().map(|(_, c)| t.tint(*c)).collect()
    }
}

#[derive(Default)]
pub struct Cards {
    pub size: Size,
    pub color: ColorBy,
    /// Where the cards were when one was dropped, and when: they glide to their new places.
    settle: Option<(HashMap<NodeId, Pos2>, f64)>,
    /// Where the card in the hand would land.
    gap: Option<Gap>,
}

impl Cards {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, desk: &mut Desk, rows: &[Row]) {
        let area = ui.available_rect_before_wrap();
        let grid = Grid::new(area.width() - 2.0 * INSET, self.size);
        let (blocks, height) = layout(rows, &grid);
        if desk.listen(ui, area, tr("Cards##view of the board")) {
            arrows(ui, cx, desk, rows, &blocks, &grid);
        }
        let scroll = ScrollArea::vertical().id_salt("cards").auto_shrink([false, false]);
        scroll.show_viewport(ui, |ui, view| {
            ui.set_height(height);
            let origin = ui.max_rect().min + vec2(INSET, 0.0);
            let offset = origin.to_vec2();
            if std::mem::take(&mut desk.reveal)
                && let Some(r) = cx.nav.node.and_then(|id| place_of(rows, &blocks, &grid, id))
            {
                let place = r.translate(offset).expand(GAP);
                ui.scroll_to_rect(place.with_min_y(place.top() - pinned::HEIGHT), None);
            }
            let settling = self.settling(ui);
            // An input that is not drawn would lose the keyboard.
            let edited = desk.edit.map(|e| e.id);
            let shown = |b: &Block| {
                (b.bottom >= view.top() && b.top <= view.bottom())
                    || b.head.is_some_and(|i| Some(rows[i].id) == edited)
            };
            for (n, b) in blocks.iter().enumerate().filter(|(_, b)| shown(b)) {
                self.heading(ui, cx, desk, rows, b, origin, grid.card.x * grid.columns as f32);
                if !takes_cards(b, rows) {
                    continue;
                }
                for (slot, i) in b.cards.iter().enumerate() {
                    let mut rect = grid.at(b, slot);
                    if let (Some((old, _)), Some(how)) = (&self.settle, settling)
                        && let Some(from) = old.get(&rows[*i].id)
                    {
                        rect = Rect::from_min_size(from.lerp(rect.min, how), rect.size());
                    }
                    if rect.bottom() >= view.top() && rect.top() <= view.bottom() {
                        let push = self.gap.map_or(0.0, |gap| gap.push(n, slot, &grid));
                        let id = Id::unique(("board-aside", rows[*i].id));
                        let push = ui.ctx().animate_value_with_time(id, push, 0.15);
                        let rect = rect.translate(vec2(push, 0.0));
                        self.card(ui, cx, desk, &rows[*i], rect.translate(offset));
                    }
                }
                add_scene(ui, cx, desk, rows, b, &grid, offset);
            }
            self.end(ui, cx, desk, pos2(origin.x, origin.y + height - 48.0));
            self.edited(ui, cx, desk, rows, &blocks, &grid, offset);
            pinned::heading(ui, cx, desk, rows, &blocks, area, view.top());
            self.drag(ui, cx, desk, rows, &blocks, &grid, area, origin, height);
        });
    }

    /// How far the cards have moved to their new places, while they do.
    fn settling(&mut self, ui: &Ui) -> Option<f32> {
        let since = self.settle.as_ref()?.1;
        let how = ((ui.input(|i| i.time) - since) / SETTLE) as f32;
        if how >= 1.0 {
            self.settle = None;
            return None;
        }
        ui.ctx().request_repaint();
        Some(emath::easing::cubic_out(how.max(0.0)))
    }

    pub(super) fn react(
        &self,
        ui: &Ui,
        cx: &mut Cx,
        desk: &mut Desk,
        r: &Row,
        resp: &Response,
        field: Field,
    ) {
        desk.clicked(ui, cx, resp, r.id, field);
        if resp.drag_started_by(PointerButton::Primary) {
            desk.drag = Some(r.id);
        }
        if resp.secondary_clicked() {
            desk.select(cx, r.id);
        }
        Popup::context_menu(resp).show(|ui| desk.menu(ui, cx, r));
    }

    fn card(&self, ui: &mut Ui, cx: &mut Cx, desk: &mut Desk, r: &Row, rect: Rect) {
        let Some(node) = cx.book.get(r.id).cloned() else { return };
        let t = cx.theme;
        let resp = ui.interact(rect, Id::unique(("board-card", r.id)), Sense::CLICK | Sense::DRAG);
        let selected = cx.nav.node == Some(r.id);
        resp.widget_info(|| {
            let mut info =
                WidgetInfo::selected(Role::ListItem, true, selected, tree::name(cx.book, r.id, None));
            info.current_text_value = Some(card::spoken(cx.book, &node));
            info
        });
        let hover = ui.ctx().animate_bool(resp.id, resp.hovered() && desk.drag.is_none());
        let face = Face {
            id: r.id,
            node: &node,
            words: cx.counts.words(cx.book, r.id),
            colors: self.color.colors(cx.book, &t, &node),
            size: self.size,
            selected,
            hover,
        };
        let parts = if desk.drag == Some(r.id) {
            let mut faint = ui.new_child(UiBuilder::new().max_rect(rect));
            faint.set_opacity(0.35);
            card::paint(&faint, cx.book, &t, rect, &face)
        } else {
            card::paint(ui, cx.book, &t, rect, &face)
        };
        if resp.hovered() && parts.marks.is_positive() {
            let marks = ui.interact(parts.marks, resp.id.with("marks"), Sense::hover());
            marks.on_hover_ui(|ui| _ = ui.label(card::marks_text(cx.book, &node)));
        }
        let below = resp.interact_pointer_pos().is_some_and(|p| p.y > parts.title_end);
        self.react(ui, cx, desk, r, &resp, if below { Field::Synopsis } else { Field::Title });
    }

    /// The card that is being edited, above its neighbours and large enough to write in.
    #[allow(clippy::too_many_arguments)]
    fn edited(
        &self,
        ui: &mut Ui,
        cx: &mut Cx,
        desk: &mut Desk,
        rows: &[Row],
        blocks: &[Block],
        grid: &Grid,
        offset: Vec2,
    ) {
        let Some(edit) = desk.edit else { return };
        let id = edit.id;
        let Some(node) = cx.book.get(id).cloned().filter(|n| n.kind == NodeKind::Scene) else { return };
        let Some(place) = place_of(rows, blocks, grid, id) else {
            if !edit.focus {
                desk.finish_edit(cx); // otherwise it was added in this frame and shows in the next
            }
            return;
        };
        let t = cx.theme;
        let least = vec2(260.0_f32.min(ui.available_width() - 2.0 * INSET), 176.0);
        let mut rect = Rect::from_min_size(place.min + offset, place.size().max(least));
        let over = (rect.right() - (ui.max_rect().right() - INSET / 2.0)).max(0.0);
        rect = rect.translate(vec2(-over, 0.0));
        if edit.focus {
            ui.scroll_to_rect(rect.expand(GAP), None);
        }
        ui.interact(rect, Id::unique("board-editing"), Sense::CLICK | Sense::DRAG);
        ui.painter().add(t.shadow(20).as_shape(rect, 10));
        card::back(ui, &t, rect, &self.color.colors(cx.book, &t, &node), true, 0.0);
        let mut inner = ui.new_child(
            UiBuilder::new().scope_id(Id::unique(("board-edit", id))).max_rect(card::inside(rect)),
        );
        inner.spacing_mut().item_spacing.y = 8.0;
        inner.shrink_clip_rect(rect);
        let look = || Look::Card(15.5, tree::stand_in(NodeKind::Scene, None));
        let title = fields::input(&mut inner, cx, desk, id, Field::Title, look());
        let scroll = ScrollArea::vertical().id_salt("synopsis").auto_shrink([false, false]);
        let synopsis =
            scroll.show(&mut inner, |ui| fields::input(ui, cx, desk, id, Field::Synopsis, look())).inner;
        if !title.has_focus() && !synopsis.has_focus() {
            desk.finish_edit(cx);
        }
    }

    /// Below the last chapter.
    fn end(&self, ui: &mut Ui, cx: &mut Cx, desk: &mut Desk, at: Pos2) {
        let place = Rect::from_min_size(at - vec2(10.0, 8.0), vec2(320.0, 32.0));
        let row = Layout::left_to_right(Align::Center);
        let mut over =
            ui.new_child(UiBuilder::new().scope_id(Id::unique("board-end")).max_rect(place).layout(row));
        if widgets::quiet(&mut over, &cx.theme, icons::PLUS, tr("Add chapter")).clicked() {
            desk.add_after(cx, None, NodeKind::Chapter);
        }
        if cx.book.is_series()
            && widgets::quiet(&mut over, &cx.theme, icons::BOOK_PLUS, tr("New book")).clicked()
        {
            desk.add_after(cx, None, NodeKind::Volume);
        }
    }

    // --- dragging --------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn drag(
        &mut self,
        ui: &Ui,
        cx: &mut Cx,
        desk: &mut Desk,
        rows: &[Row],
        blocks: &[Block],
        grid: &Grid,
        area: Rect,
        origin: Pos2,
        height: f32,
    ) {
        self.gap = None;
        let Some((id, pointer, released)) = desk.dragged(ui, area) else { return };
        let Some(row) = tree::find(rows, id).map(|i| rows[i]) else { return };
        let t = cx.theme;
        let p = pos2(0.0, 0.0) + (pointer - origin);
        let width = grid.step().x * grid.columns as f32 - GAP;
        let target = if !area.expand(16.0).contains(pointer) {
            None
        } else if row.kind == NodeKind::Scene {
            card_target(rows, blocks, grid, id, p)
        } else {
            chapter_target(rows, blocks, id, p.y, height - 48.0, width)
        };
        let target = target.filter(|t| !t.stays);
        if released {
            if let Some(to) = target {
                let old = blocks.iter().flat_map(|b| b.cards.iter().enumerate().map(move |c| (b, c)));
                let old = old.map(|(b, (slot, i))| (rows[*i].id, grid.at(b, slot).min)).collect();
                self.settle = Some((old, ui.input(|i| i.time)));
                desk.move_to(cx, id, to.parent, to.index);
            }
            return;
        }
        if let Some(to) = target {
            self.gap = to.gap;
            let line = to.line.map(|p| origin + p.to_vec2());
            ui.painter().line_segment(line, Stroke::new(3.0, t.accent));
            for end in line {
                ui.painter().circle_filled(end, 4.0, t.accent);
            }
        }
        let node = cx.book.get(id).cloned().unwrap_or_default();
        if row.kind != NodeKind::Scene {
            return desk::ghost(ui.ctx(), &t, pointer, tree::name(cx.book, id, row.number));
        }
        let face = Face {
            id,
            node: &node,
            words: cx.counts.words(cx.book, id),
            colors: self.color.colors(cx.book, &t, &node),
            size: self.size,
            selected: false,
            hover: 1.0,
        };
        let rect = Rect::from_min_size(pointer - vec2(grid.card.x * 0.5, 20.0), grid.card);
        let layer = LayerId::new(Order::Tooltip, Id::unique("board-drag"));
        let over = Ui::new(
            ui.ctx().clone(),
            Id::unique("board-drag"),
            UiBuilder::new().layer_id(layer).max_rect(rect),
        );
        // It lies nearer to the eye than the others: larger, with a deeper shadow.
        over.painter().add(t.shadow(36).as_shape(rect.translate(vec2(0.0, 4.0)), 10));
        card::paint(&over, cx.book, &t, rect, &face);
        const LIFT: f32 = 1.04;
        let nearer = emath::TSTransform::new(pointer.to_vec2() * (1.0 - LIFT), LIFT);
        ui.ctx().transform_layer_shapes(layer, nearer);
    }
}

pub fn scene_count(scenes: usize) -> String {
    count!(scenes, "{n} scene", "{n} scenes")
}
/// "5 scenes  ·  1,200 words"
pub fn sums(language: Language, scenes: usize, words: usize) -> String {
    format!("{}  ·  {}", scene_count(scenes), length(language, words))
}

/// The place for a new card after the last one of a chapter.
fn add_scene(ui: &mut Ui, cx: &mut Cx, desk: &mut Desk, rows: &[Row], b: &Block, grid: &Grid, offset: Vec2) {
    let t = cx.theme;
    let n = b.cards.len();
    let full = n > 0 && n.is_multiple_of(grid.columns);
    let rect = if full {
        let at = pos2(0.0, b.bottom - STRIP);
        Rect::from_min_size(at, vec2(grid.card.x, STRIP))
    } else {
        grid.at(b, n)
    };
    let rect = rect.translate(offset);
    if !ui.is_rect_visible(rect) {
        return;
    }
    let chapter = b.head.map(|h| tree::name(cx.book, rows[h].id, rows[h].number));
    let name = chapter.map_or(tr("Add scene").into(), |c| tr!("Add a scene to {chapter}", chapter = c));
    let r = ui.interact(
        rect,
        Id::unique(("board-add", b.parent, b.cards.first().map(|c| rows[*c].id))),
        Sense::click(),
    );
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
    let on = r.hovered() || r.has_focus();
    if on {
        ui.painter().rect_filled(rect, 10.0, t.hover);
    }
    if !full || r.has_focus() {
        let edge = rect.shrink(0.5);
        let line = Stroke::new(1.0, if r.has_focus() { t.accent } else { t.line });
        ui.painter().rect_stroke(edge, 10.0, line, StrokeKind::Inside);
    }
    let text = format!("{}  {}", icons::PLUS, tr("Add scene"));
    let color = if on { t.text } else { t.muted };
    let text = widgets::line(ui, widgets::text(text, 12.5, 500.0, color), rect.width() - 16.0);
    let x = if full { rect.left() + 4.0 } else { rect.center().x - text.size().x / 2.0 };
    widgets::paint_line(ui, x, rect.center().y, text);
    if r.clicked() {
        let after = b.cards.last().map(|c| rows[*c].index + 1);
        let index = after.filter(|_| b.head.is_none()).unwrap_or(usize::MAX);
        desk.add(cx, b.parent, index, NodeKind::Scene);
    }
}

/// Left and right go through the scenes in order, up and down to the nearest card.
fn arrows(ui: &Ui, cx: &mut Cx, desk: &mut Desk, rows: &[Row], blocks: &[Block], grid: &Grid) {
    let press = |k| ui.input_mut(|i| i.consume_key(Modifiers::NONE, k));
    let (left, right) = (press(Key::ArrowLeft), press(Key::ArrowRight));
    let (up, down) = (press(Key::ArrowUp), press(Key::ArrowDown));
    if !(left || right || up || down) {
        return;
    }
    let cards: Vec<(usize, Rect)> = blocks
        .iter()
        .flat_map(|b| b.cards.iter().enumerate().map(|(slot, i)| (*i, grid.at(b, slot))))
        .collect();
    let here = cx.nav.node.and_then(|id| Some((tree::find(rows, id)?, place_of(rows, blocks, grid, id)?)));
    let next = match here {
        None => cards.first(),
        Some((at, _)) if right => cards.iter().find(|c| c.0 > at),
        Some((at, _)) if left => cards.iter().rfind(|c| c.0 < at),
        Some((_, r)) => {
            let beyond =
                |c: &&(usize, Rect)| if down { c.1.top() > r.top() + 1.0 } else { c.1.top() < r.top() - 1.0 };
            let far = |c: &(usize, Rect)| ((c.1.top() - r.top()).abs(), (c.1.left() - r.left()).abs());
            cards
                .iter()
                .filter(beyond)
                .min_by(|a, b| far(a).partial_cmp(&far(b)).unwrap_or(std::cmp::Ordering::Equal))
        }
    };
    if let Some((i, _)) = next {
        cx.nav.node = Some(rows[*i].id);
        desk.reveal = true;
    }
}
